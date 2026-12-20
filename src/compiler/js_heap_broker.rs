// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-heap-broker-inl.h, src/compiler/js-heap-broker.cc, src/compiler/js-heap-broker.h

use crate::instance_types;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_CanonicalHandlesMap, unique_ptr_PersistentHandles};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_UnparkedScope_0};
use crate::lib::__ostream::basic_ostream::{
    endl_i8_char_traits_i8, op_shl, op_shl_StdoutStream_AccessMode_0, op_shl_StdoutStream_Brief_0,
    op_shl_StdoutStream_MapRef_0, op_shl_StdoutStream_NameRef_0, op_shl_StdoutStream_i32_0,
    op_shl_StdoutStream_string_0, op_shl_StdoutStream_void_ptr_0, op_shl_i8_array_ref, op_shl_i8_ptr_ref,
};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_iterator_41b7};
use crate::lib::__utility::pair::{pair, pair_const_MapRef_ZoneVector_MapRef};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_MapRef_3bac};
use crate::lib::span::span_DirectHandle_Map;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_7a4cb, __Cr_op_eq_T_T_95895, unordered_map_FeedbackSource_0edb, unordered_map_e2e3,
};
use crate::opaque::__value_type_MapRef_ZoneVector_MapRef;
use crate::src::base::bit_field::{
    BitField_bool_30_1, BitField_u32_0_12, BitField_u32_12_18, base_kShift_185f4, base_kShift_46c08, base_kShift_ef6c2,
};
use crate::src::base::flags::{Flags, base_op_or_T_T_bc933};
use crate::src::base::hashing::Hasher;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_870b5, base_CmpNEImpl_T_T_425_d23ed};
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::small_vector::base_kInlineSize_b0ac7;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::{
    KeyedAccessLoadMode, KeyedAccessStoreMode, PtrComprCageBase, SpeculationMode, TypeOfFeedback,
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
    ObjectBoilerplateDescriptionRef, ObjectData, ObjectRef, OptionalRef, OptionalRef_ArrowOperatorHelper,
    PropertyCellRef, RegExpBoilerplateDescriptionRef, ScopeInfoRef, ScriptContextTableRef, SharedFunctionInfoRef,
    StringRef, SymbolRef, TemplateObjectDescriptionRef, WeakHomomorphicFixedArrayRef, access_mode, op_eq_T,
};
use crate::src::compiler::processed_feedback::{
    BinaryOperationFeedback, CallFeedback, CompareOperationFeedback, ElementAccessFeedback, ForInFeedback,
    GlobalAccessFeedback, HomomorphicPropertyAccessFeedback, InstanceOfFeedback, InsufficientFeedback,
    JumpLoopFeedback, KeyedAccessMode, LiteralFeedback, MegaDOMPropertyAccessFeedback, NamedAccessFeedback,
    ProcessedFeedback, ProcessedFeedback_Kind, ProxyFeedback, RegExpLiteralFeedback, TemplateObjectFeedback,
    TypeOfOpFeedback,
};
use crate::src::compiler::refs_map::{AddressMatcher, RefsMap};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle, MapHandles};
use crate::src::handles::maybe_handles::MaybeObjectDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::{ParkedMutexGuardIf, UnparkedScope};
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::InterceptorInfo;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, TryCast_HeapObject_FieldType_Tagged, TryCast_HeapObject_HeapObject_Tagged,
    TryCast_HeapObject_Object_Tagged, TryCast_HeapObject_Smi_Tagged, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_TryCast_T_Tagged_HeapObject_ptr_281_30717,
    internal_TryCast_T_Tagged_HeapObject_ptr_281_58e51, internal_TryCast_T_Tagged_HeapObject_ptr_281_6120f,
    internal_TryCast_T_Tagged_Smi_ptr_281_1e5a9,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind};
use crate::src::objects::contexts::{Context, ContextCell, NativeContext, ScriptContextTable};
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{NameDictionary, NumberDictionary};
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, ElementsKind, FLOAT16_ELEMENTS, FLOAT32_ELEMENTS, FLOAT64_ELEMENTS,
    GetInitialFastElementsKind, INT16_ELEMENTS, INT32_ELEMENTS, INT8_ELEMENTS, IsFastElementsKind,
    RAB_GSAB_BIGINT64_ELEMENTS, RAB_GSAB_BIGUINT64_ELEMENTS, RAB_GSAB_FLOAT16_ELEMENTS, RAB_GSAB_FLOAT32_ELEMENTS,
    RAB_GSAB_FLOAT64_ELEMENTS, RAB_GSAB_INT16_ELEMENTS, RAB_GSAB_INT32_ELEMENTS, RAB_GSAB_INT8_ELEMENTS,
    RAB_GSAB_UINT16_ELEMENTS, RAB_GSAB_UINT32_ELEMENTS, RAB_GSAB_UINT8_CLAMPED_ELEMENTS, RAB_GSAB_UINT8_ELEMENTS,
    UINT16_ELEMENTS, UINT32_ELEMENTS, UINT8_CLAMPED_ELEMENTS, UINT8_ELEMENTS,
};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{
    ClosureFeedbackCellArray, FeedbackMetadata, FeedbackNexus, FeedbackSlotKind, FeedbackVector,
    IsDefineKeyedOwnICKind, IsDefineKeyedOwnPropertyInLiteralKind, IsKeyedHasICKind, IsKeyedLoadICKind,
    IsKeyedStoreICKind, IsStoreInArrayLiteralICKind, NexusConfig, feedback_slot_kind,
};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{ArrayList, FixedArray, WeakArrayList, WeakFixedArray, WeakHomomorphicFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::RegisteredSymbolTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, IsJSFunction_Tagged_HeapObject, IsPropertyCell};
use crate::src::objects::hole::{
    ArgumentsMarker, BasicBlockCountersMarker, ExceptionHole, HashTableHole, OptimizedOut, PromiseHole,
    PropertyCellHole, SelfReferenceMarker, StaleRegister, TdzHole, TerminationException, TheHole, UninitializedHole,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject};
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, RegExpBoilerplateDescription,
};
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::{IsHeapObject, IsSmi_Tagged_Object};
use crate::src::objects::objects::{Brief, Object};
use crate::src::objects::oddball::{False, Null, True, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Object, Tagged_Smi, internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::type_hints::{
    BinaryOperationHint, CompareOperationHint, ForInHint, binary_operation_hint, compare_operation_hint, for_in_hint,
};
use crate::src::objects::union::{JSCallable, MaybeObject, Union_JSReceiver_Map_Tuple2_TheHole};
use crate::src::roots::roots::RootIndex;
use crate::src::utils::address_map::RootIndexMap;
use crate::src::utils::identity_map::internal_IdentityMap_77165;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::wasm_objects::WasmNull;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{
    ZoneMap_MapRef_ZoneVector_MapRef, ZoneUnorderedMap_0fd0, ZoneUnorderedMap_FeedbackSource_7de8, ZoneVector,
};

impl JSHeapBroker {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn FindRootIndex(this: *mut Self, object: HeapObjectRef) -> __Cr_optional_15d95<u16> {
        let mut raw_obj = HeapObjectRef::object(&raw const object).internal_op_deref_const_34859();
        let known_in_ro_space = TaggedImpl::<1, usize>::IsInMainCageBase(&raw mut raw_obj.base)
            && raw_obj.base.ptr() as u32 <= crate::static_roots::LastAllocatedRoot;
        // No root constant is a JSReceiver, and no JSReceiver is in RO space.
        if !known_in_ro_space && ObjectRef::IsJSReceiver(&raw const object.base) {
            return __Cr_optional_15d95::<u16>::__Cr_new_35b25();
        }
        let mut root_index: RootIndex = 0;
        if RootIndexMap::Lookup(&raw const (*this).root_index_map_, raw_obj, &raw mut root_index) {
            return __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index);
        }
        __Cr_optional_15d95::<u16>::__Cr_new_35b25()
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
        (*this).target_native_context_ = OptionalRef::<NativeContextRef>::new();
        (*this).refs_ = Zone::New_RefsMap(
            Self::zone(this),
            Self::kMinimalRefsBucketCount,
            rt::zeroed!(AddressMatcher),
            Self::zone(this),
        );
        RootIndexMap::ctor(&raw mut (*this).root_index_map_, isolate);
        (*this).mode_ = Self::kDisabled;
        (*this).tracing_enabled_ = tracing_enabled;
        (*this).code_kind_ = code_kind;
        (*this).ph_ = unique_ptr_PersistentHandles::new_157();
        (*this).local_isolate_ = std::ptr::null_mut::<LocalIsolate>();
        (*this).trace_indentation_ = 0;
        (*this).js_function_cache_worklist_ = std::ptr::null_mut::<JSFunctionData>();
        (*this).is_draining_js_function_cache_worklist_ = false;
        ZoneUnorderedMap_FeedbackSource_7de8::ctor_Zone_ptr(&raw mut (*this).feedback_, Self::zone(this), 0);
        ZoneUnorderedMap_0fd0::ctor_Zone_ptr(&raw mut (*this).property_access_infos_, Self::zone(this), 0);
        (*this).undefined_value_ = OptionalRef::<HeapObjectRef>::new();
        (*this).the_hole_value_ = OptionalRef::<HeapObjectRef>::new();
        (*this).null_value_ = OptionalRef::<HeapObjectRef>::new();
        (*this).true_value_ = OptionalRef::<HeapObjectRef>::new();
        (*this).false_value_ = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).prototype_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).name_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).length_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).byte_array_map_ = OptionalRef::<MapRef>::new();
        (*this).fixed_array_map_ = OptionalRef::<MapRef>::new();
        (*this).fixed_cow_array_map_ = OptionalRef::<MapRef>::new();
        (*this).fixed_double_array_map_ = OptionalRef::<MapRef>::new();
        (*this).hash_table_map_ = OptionalRef::<MapRef>::new();
        (*this).symbol_map_ = OptionalRef::<MapRef>::new();
        (*this).seq_one_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).internalized_one_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).shared_function_info_map_ = OptionalRef::<MapRef>::new();
        (*this).cell_map_ = OptionalRef::<MapRef>::new();
        (*this).global_property_cell_map_ = OptionalRef::<MapRef>::new();
        (*this).heap_number_map_ = OptionalRef::<MapRef>::new();
        (*this).transition_array_map_ = OptionalRef::<MapRef>::new();
        (*this).property_array_map_ = OptionalRef::<MapRef>::new();
        (*this).weak_fixed_array_map_ = OptionalRef::<MapRef>::new();
        (*this).empty_enum_cache_ = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_scope_info_ = OptionalRef::<ScopeInfoRef>::new();
        (*this).empty_property_array_ = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_fixed_array_ = OptionalRef::<FixedArrayRef>::new();
        (*this).empty_descriptor_array_ = OptionalRef::<DescriptorArrayRef>::new();
        (*this).empty_weak_array_list_ = OptionalRef::<HeapObjectRef>::new();
        (*this).invalid_prototype_validity_cell_ = OptionalRef::<CellRef>::new();
        (*this).many_closures_cell_ = OptionalRef::<FeedbackCellRef>::new();
        (*this).arguments_marker_ = OptionalRef::<HeapObjectRef>::new();
        (*this).exception_ = OptionalRef::<HeapObjectRef>::new();
        (*this).hash_table_hole_value_ = OptionalRef::<HeapObjectRef>::new();
        (*this).optimized_out_ = OptionalRef::<HeapObjectRef>::new();
        (*this).promise_hole_value_ = OptionalRef::<HeapObjectRef>::new();
        (*this).property_cell_hole_value_ = OptionalRef::<HeapObjectRef>::new();
        (*this).stale_register_ = OptionalRef::<HeapObjectRef>::new();
        (*this).termination_exception_ = OptionalRef::<HeapObjectRef>::new();
        (*this).tdz_hole_value_ = OptionalRef::<HeapObjectRef>::new();
        (*this).uninitialized_value_ = OptionalRef::<HeapObjectRef>::new();
        (*this).meta_map_ = OptionalRef::<MapRef>::new();
        (*this).weak_homomorphic_fixed_array_map_ = OptionalRef::<MapRef>::new();
        (*this).free_space_map_ = OptionalRef::<MapRef>::new();
        (*this).one_pointer_filler_map_ = OptionalRef::<MapRef>::new();
        (*this).two_pointer_filler_map_ = OptionalRef::<MapRef>::new();
        (*this).accessor_info_map_ = OptionalRef::<MapRef>::new();
        (*this).array_list_map_ = OptionalRef::<MapRef>::new();
        (*this).bigint_map_ = OptionalRef::<MapRef>::new();
        (*this).closure_feedback_cell_array_map_ = OptionalRef::<MapRef>::new();
        (*this).context_cell_map_ = OptionalRef::<MapRef>::new();
        (*this).coverage_info_map_ = OptionalRef::<MapRef>::new();
        (*this).dictionary_template_info_map_ = OptionalRef::<MapRef>::new();
        (*this).double_string_cache_map_ = OptionalRef::<MapRef>::new();
        (*this).feedback_metadata_map_ = OptionalRef::<MapRef>::new();
        (*this).feedback_vector_map_ = OptionalRef::<MapRef>::new();
        (*this).foreign_map_ = OptionalRef::<MapRef>::new();
        (*this).hash_seed_wrapper_map_ = OptionalRef::<MapRef>::new();
        (*this).function_template_info_map_ = OptionalRef::<MapRef>::new();
        (*this).global_dictionary_map_ = OptionalRef::<MapRef>::new();
        (*this).interceptor_info_map_ = OptionalRef::<MapRef>::new();
        (*this).many_closures_cell_map_ = OptionalRef::<MapRef>::new();
        (*this).mega_dom_handler_map_ = OptionalRef::<MapRef>::new();
        (*this).module_info_map_ = OptionalRef::<MapRef>::new();
        (*this).name_dictionary_map_ = OptionalRef::<MapRef>::new();
        (*this).name_to_index_hash_table_map_ = OptionalRef::<MapRef>::new();
        (*this).no_closures_cell_map_ = OptionalRef::<MapRef>::new();
        (*this).number_dictionary_map_ = OptionalRef::<MapRef>::new();
        (*this).object_boilerplate_description_map_ = OptionalRef::<MapRef>::new();
        (*this).object_template_info_map_ = OptionalRef::<MapRef>::new();
        (*this).one_closure_cell_map_ = OptionalRef::<MapRef>::new();
        (*this).ordered_hash_map_map_ = OptionalRef::<MapRef>::new();
        (*this).ordered_hash_set_map_ = OptionalRef::<MapRef>::new();
        (*this).ordered_name_dictionary_map_ = OptionalRef::<MapRef>::new();
        (*this).preparse_data_map_ = OptionalRef::<MapRef>::new();
        (*this).regexp_match_info_map_ = OptionalRef::<MapRef>::new();
        (*this).registered_symbol_table_map_ = OptionalRef::<MapRef>::new();
        (*this).scope_info_map_ = OptionalRef::<MapRef>::new();
        (*this).script_context_table_map_ = OptionalRef::<MapRef>::new();
        (*this).sloppy_arguments_elements_map_ = OptionalRef::<MapRef>::new();
        (*this).simple_name_dictionary_map_ = OptionalRef::<MapRef>::new();
        (*this).simple_number_dictionary_map_ = OptionalRef::<MapRef>::new();
        (*this).small_ordered_hash_map_map_ = OptionalRef::<MapRef>::new();
        (*this).small_ordered_hash_set_map_ = OptionalRef::<MapRef>::new();
        (*this).small_ordered_name_dictionary_map_ = OptionalRef::<MapRef>::new();
        (*this).source_text_module_map_ = OptionalRef::<MapRef>::new();
        (*this).swiss_name_dictionary_map_ = OptionalRef::<MapRef>::new();
        (*this).synthetic_module_map_ = OptionalRef::<MapRef>::new();
        (*this).wasm_func_ref_map_ = OptionalRef::<MapRef>::new();
        (*this).wasm_null_map_ = OptionalRef::<MapRef>::new();
        (*this).wasm_resume_data_map_ = OptionalRef::<MapRef>::new();
        (*this).wasm_continuation_object_map_ = OptionalRef::<MapRef>::new();
        (*this).wasm_stack_object_map_ = OptionalRef::<MapRef>::new();
        (*this).wasm_type_info_map_ = OptionalRef::<MapRef>::new();
        (*this).weak_array_list_map_ = OptionalRef::<MapRef>::new();
        (*this).ephemeron_hash_table_map_ = OptionalRef::<MapRef>::new();
        (*this).embedder_data_array_map_ = OptionalRef::<MapRef>::new();
        (*this).weak_cell_map_ = OptionalRef::<MapRef>::new();
        (*this).uninitialized_heap_number_map_ = OptionalRef::<MapRef>::new();
        (*this).atom_regexp_data_map_ = OptionalRef::<MapRef>::new();
        (*this).code_map_ = OptionalRef::<MapRef>::new();
        (*this).debug_info_map_ = OptionalRef::<MapRef>::new();
        (*this).instruction_stream_map_ = OptionalRef::<MapRef>::new();
        (*this).interpreter_data_map_ = OptionalRef::<MapRef>::new();
        (*this).ir_regexp_data_map_ = OptionalRef::<MapRef>::new();
        (*this).protected_fixed_array_map_ = OptionalRef::<MapRef>::new();
        (*this).protected_weak_fixed_array_map_ = OptionalRef::<MapRef>::new();
        (*this).regexp_data_map_ = OptionalRef::<MapRef>::new();
        (*this).shared_function_info_wrapper_map_ = OptionalRef::<MapRef>::new();
        (*this).trusted_foreign_map_ = OptionalRef::<MapRef>::new();
        (*this).trusted_weak_fixed_array_map_ = OptionalRef::<MapRef>::new();
        (*this).wasm_capi_function_data_map_ = OptionalRef::<MapRef>::new();
        (*this).wasm_dispatch_table_map_ = OptionalRef::<MapRef>::new();
        (*this).wasm_dispatch_table_for_imports_map_ = OptionalRef::<MapRef>::new();
        (*this).wasm_exported_function_data_map_ = OptionalRef::<MapRef>::new();
        (*this).wasm_import_data_map_ = OptionalRef::<MapRef>::new();
        (*this).wasm_internal_function_map_ = OptionalRef::<MapRef>::new();
        (*this).wasm_suspender_object_map_ = OptionalRef::<MapRef>::new();
        (*this).wasm_trusted_instance_data_map_ = OptionalRef::<MapRef>::new();
        (*this).bytecode_array_map_ = OptionalRef::<MapRef>::new();
        (*this).trusted_byte_array_map_ = OptionalRef::<MapRef>::new();
        (*this).trusted_fixed_array_map_ = OptionalRef::<MapRef>::new();
        (*this).uncompiled_data_without_preparse_data_map_ = OptionalRef::<MapRef>::new();
        (*this).uncompiled_data_with_preparse_data_map_ = OptionalRef::<MapRef>::new();
        (*this).uncompiled_data_without_preparse_data_with_job_map_ = OptionalRef::<MapRef>::new();
        (*this).uncompiled_data_with_preparse_data_and_job_map_ = OptionalRef::<MapRef>::new();
        (*this).seq_two_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).cons_two_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).cons_one_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).thin_two_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).thin_one_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).sliced_two_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).sliced_one_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).external_two_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).external_one_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).internalized_two_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).external_internalized_two_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).external_internalized_one_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).uncached_external_internalized_two_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).uncached_external_internalized_one_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).uncached_external_two_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).uncached_external_one_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).shared_seq_one_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).shared_seq_two_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).shared_external_one_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).shared_external_two_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).shared_uncached_external_one_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).shared_uncached_external_two_byte_string_map_ = OptionalRef::<MapRef>::new();
        (*this).undefined_map_ = OptionalRef::<MapRef>::new();
        (*this).null_map_ = OptionalRef::<MapRef>::new();
        (*this).boolean_map_ = OptionalRef::<MapRef>::new();
        (*this).hole_map_ = OptionalRef::<MapRef>::new();
        (*this).descriptor_array_map_ = OptionalRef::<MapRef>::new();
        (*this).on_heap_basic_block_profiler_data_map_ = OptionalRef::<MapRef>::new();
        (*this).turbofan_bitset_type_map_ = OptionalRef::<MapRef>::new();
        (*this).turbofan_union_type_map_ = OptionalRef::<MapRef>::new();
        (*this).turbofan_range_type_map_ = OptionalRef::<MapRef>::new();
        (*this).turbofan_heap_constant_type_map_ = OptionalRef::<MapRef>::new();
        (*this).turbofan_other_number_constant_type_map_ = OptionalRef::<MapRef>::new();
        (*this).turboshaft_word32range_type_map_ = OptionalRef::<MapRef>::new();
        (*this).turboshaft_word32set_type_map_ = OptionalRef::<MapRef>::new();
        (*this).turboshaft_word64range_type_map_ = OptionalRef::<MapRef>::new();
        (*this).turboshaft_word64set_type_map_ = OptionalRef::<MapRef>::new();
        (*this).turboshaft_float64range_type_map_ = OptionalRef::<MapRef>::new();
        (*this).turboshaft_float64set_type_map_ = OptionalRef::<MapRef>::new();
        (*this).sort_state_map_ = OptionalRef::<MapRef>::new();
        (*this).wasm_fast_api_call_data_map_ = OptionalRef::<MapRef>::new();
        (*this).wasm_string_view_iter_map_ = OptionalRef::<MapRef>::new();
        (*this).empty_byte_array_ = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_object_boilerplate_description_ = OptionalRef::<ObjectBoilerplateDescriptionRef>::new();
        (*this).empty_array_boilerplate_description_ = OptionalRef::<ArrayBoilerplateDescriptionRef>::new();
        (*this).empty_closure_feedback_cell_array_ = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_slow_element_dictionary_ = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_ordered_hash_map_ = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_ordered_hash_set_ = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_feedback_metadata_ = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_property_dictionary_ = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_ordered_property_dictionary_ = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_swiss_property_dictionary_ = OptionalRef::<HeapObjectRef>::new();
        (*this).noop_named_interceptor_info_ = OptionalRef::<HeapObjectRef>::new();
        (*this).noop_indexed_interceptor_info_ = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_array_list_ = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_weak_fixed_array_ = OptionalRef::<HeapObjectRef>::new();
        (*this).nan_value_ = OptionalRef::<HeapNumberRef>::new();
        (*this).undefined_nan_value_ = OptionalRef::<HeapNumberRef>::new();
        (*this).hole_nan_value_ = OptionalRef::<HeapNumberRef>::new();
        (*this).infinity_value_ = OptionalRef::<HeapNumberRef>::new();
        (*this).minus_zero_value_ = OptionalRef::<HeapNumberRef>::new();
        (*this).minus_infinity_value_ = OptionalRef::<HeapNumberRef>::new();
        (*this).max_safe_integer_ = OptionalRef::<HeapNumberRef>::new();
        (*this).max_uint_32_ = OptionalRef::<HeapNumberRef>::new();
        (*this).smi_min_value_ = OptionalRef::<HeapNumberRef>::new();
        (*this).smi_max_value_plus_one_ = OptionalRef::<HeapNumberRef>::new();
        (*this).self_reference_marker_ = OptionalRef::<HeapObjectRef>::new();
        (*this).basic_block_counters_marker_ = OptionalRef::<HeapObjectRef>::new();
        (*this).global_this_binding_scope_info_ = OptionalRef::<ScopeInfoRef>::new();
        (*this).empty_function_scope_info_ = OptionalRef::<ScopeInfoRef>::new();
        (*this).native_scope_info_ = OptionalRef::<ScopeInfoRef>::new();
        (*this).shadow_realm_scope_info_ = OptionalRef::<ScopeInfoRef>::new();
        (*this).empty_symbol_table_ = OptionalRef::<HeapObjectRef>::new();
        (*this).undefined_context_cell_ = OptionalRef::<ContextCellRef>::new();
        (*this).hash_seed_ = OptionalRef::<HeapObjectRef>::new();
        (*this).preallocated_number_string_table_ = OptionalRef::<FixedArrayRef>::new();
        (*this).wasm_null_ = OptionalRef::<HeapObjectRef>::new();
        (*this).enumerable_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).configurable_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).value_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).writable_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).adoptText_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).approximatelySign_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).baseName_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).accounting_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).breakType_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).calendars_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).cardinal_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).caseFirst_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ceil_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).compare_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).collation_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).collations_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).compact_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).compactDisplay_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).currency_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).currencyDisplay_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).currencySign_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dateStyle_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dateTimeField_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dayPeriod_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).daysDisplay_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).decimal_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dialect_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).digital_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).endRange_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).engineering_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).exceptZero_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).expand_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).exponentInteger_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).exponentMinusSign_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).exponentSeparator_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).fallback_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).first_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).firstDay_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).firstDayOfWeek_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).floor_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).format_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).formatMatcher_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).fraction_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).fractionalDigits_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).fractionalSecond_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).full_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).granularity_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).grapheme_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).group_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).h11_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).h12_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).h23_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).h24_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).halfCeil_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).halfEven_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).halfExpand_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).halfFloor_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).halfTrunc_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).hour12_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).hourCycle_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).hourCycles_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).hoursDisplay_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ideo_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ignorePunctuation_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Invalid_Date_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).integer_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).isWordLike_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).kana_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).language_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).languageDisplay_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).lessPrecision_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).letter_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).list_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).literal_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).locale_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).localeMatcher_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).loose_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).lower_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ltr_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).maximumFractionDigits_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).maximumSignificantDigits_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).microsecondsDisplay_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).millisecondsDisplay_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).min2_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).minimalDays_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).minimumFractionDigits_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).minimumIntegerDigits_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).minimumSignificantDigits_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).minus_0_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).minusSign_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).minutesDisplay_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).monthsDisplay_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).morePrecision_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).nan_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).nanosecondsDisplay_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).narrowSymbol_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).negative_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).never_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).none_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).notation_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).normal_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).numberingSystem_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).numberingSystems_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).numeric_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ordinal_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).percentSign_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).plusSign_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).quarter_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).region_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).relatedYear_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).roundingPriority_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).rtl_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).scientific_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).secondsDisplay_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).segment_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).SegmentIterator_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Segments_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).sensitivity_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).sep_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).shared_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).signDisplay_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).standard_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).startRange_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).strict_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).stripIfInteger_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).style_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).term_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).textInfo_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).timeStyle_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).timeZones_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).trailingZeroDisplay_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).trunc_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).two_digit_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).type_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).unknown_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).upper_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).usage_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).useGrouping_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).unitDisplay_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).variants_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).weekday_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).weekend_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).weeksDisplay_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).weekInfo_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).yearName_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).yearsDisplay_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_nul_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_soh_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_stx_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_etx_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_eot_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_enq_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_ack_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_bel_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_bs_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_ht_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_lf_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_vt_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_ff_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_cr_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_so_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_si_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_dle_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_dc1_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_dc2_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_dc3_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_dc4_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_nak_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_syn_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_etb_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_can_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_em_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_sub_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_esc_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_fs_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_gs_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_rs_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_us_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).space_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).exclamation_mark_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).double_quotes_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).hash_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dollar_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).percent_sign_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ampersand_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).single_quote_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).open_parenthesis_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).close_parenthesis_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).asterisk_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).plus_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).comma_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).minus_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).slash_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).zero_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).one_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).two_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).three_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).four_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).five_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).six_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).seven_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).eight_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).nine_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).colon_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).semicolon_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).less_than_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).equals_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).greater_than_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).question_mark_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).at_sign_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).A_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).B_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).C_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).D_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).E_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).F_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).G_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).H_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).I_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).J_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).K_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).L_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).M_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).N_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).O_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).P_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Q_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).R_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).S_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).T_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).U_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).V_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).W_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).X_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Y_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Z_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).open_bracket_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).backslash_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).close_bracket_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).caret_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).underscore_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).backtick_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).a_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).b_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).c_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).d_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).e_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).f_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).g_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).h_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).i_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).j_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).k_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).l_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).m_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).n_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).o_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).p_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).q_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).r_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).s_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).t_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).u_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).v_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).w_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).x_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).y_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).z_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).open_brace_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).pipe_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).close_brace_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).tilde_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_del_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_80_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_81_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_82_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_83_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_84_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_85_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_86_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_87_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_88_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_89_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_8a_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_8b_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_8c_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_8d_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_8e_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_8f_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_90_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_91_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_92_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_93_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_94_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_95_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_96_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_97_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_98_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_99_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_9a_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_9b_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_9c_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_9d_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_9e_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_9f_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_a0_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_a1_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_a2_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_a3_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_a4_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_a5_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_a6_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_a7_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_a8_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_a9_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_aa_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ab_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ac_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ad_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ae_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_af_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_b0_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_b1_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_b2_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_b3_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_b4_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_b5_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_b6_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_b7_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_b8_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_b9_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ba_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_bb_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_bc_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_bd_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_be_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_bf_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_c0_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_c1_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_c2_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_c3_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_c4_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_c5_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_c6_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_c7_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_c8_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_c9_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ca_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_cb_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_cc_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_cd_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ce_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_cf_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_d0_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_d1_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_d2_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_d3_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_d4_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_d5_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_d6_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_d7_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_d8_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_d9_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_da_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_db_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_dc_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_dd_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_de_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_df_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_e0_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_e1_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_e2_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_e3_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_e4_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_e5_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_e6_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_e7_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_e8_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_e9_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ea_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_eb_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ec_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ed_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ee_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ef_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_f0_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_f1_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_f2_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_f3_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_f4_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_f5_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_f6_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_f7_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_f8_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_f9_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_fa_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_fb_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_fc_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_fd_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_fe_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ff_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).add_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).AggregateError_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).alphabet_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).always_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).anonymous_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).apply_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Arguments_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).arguments_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).arguments_to_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Array_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).array_to_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ArrayBuffer_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ArrayIterator_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).as_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).assert_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).async_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).auto_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).BigInt64Array_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).BigInt_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).bigint_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).BigUint64Array_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).bind_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).blank_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Boolean_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).boolean_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).boolean_to_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).bound__string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).buffer_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).byte_length_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).byte_offset_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).calendar_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).calendarId_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).calendarName_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).callee_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).caller_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).cause_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).character_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).code_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).column_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).CompileError_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).computed_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).conjunction_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).console_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).constrain_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).construct_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).current_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Date_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).date_to_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dateAdd_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dateFromFields_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dateUntil_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).day_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dayOfWeek_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dayOfYear_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).days_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).daysInMonth_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).daysInWeek_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).daysInYear_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).default_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).defer_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Deferred_Module_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).defineProperty_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).deleteProperty_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).detached_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).direction_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).disambiguation_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).disjunction_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).disposed_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).done_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_brand_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_catch_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_default_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_for_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_generator_object_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_home_object_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_new_target_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_repl_result_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_result_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_static_home_object_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_switch_tag_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_this_function_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).dotAll_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).element_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).epochMilliseconds_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).epochNanoseconds_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).era_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).eraYear_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Error_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).error_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).error_to_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).errors_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).eval_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).EvalError_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).exception_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).exec_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).false_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).fields_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).FinalizationRegistry_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).flags_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Float16Array_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Float32Array_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Float64Array_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).fractionalSecondDigits_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).from_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).function_native_code_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Function_prototype_apply_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Function_prototype_call_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Function_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).function_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).function_to_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Generator_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).get_space_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).get_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).getOffsetNanosecondsFor_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).getOwnPropertyDescriptor_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).getPossibleInstantsFor_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).getPrototypeOf_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).getTimeZoneTransition_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).global_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).globalThis_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).groups_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).growable_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).has_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).hasIndices_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).hour_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).hours_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).hoursInDay_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).id_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ignoreCase_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).illegal_access_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).illegal_argument_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).immutable_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).index_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).indices_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Infinity_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).infinity_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).inLeapYear_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).input_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).instance_members_initializer_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Int16Array_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Int32Array_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Int8Array_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).isExtensible_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).iso8601_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).isoDay_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).isoHour_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).isoMicrosecond_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).isoMillisecond_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).isoMinute_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).isoMonth_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).isoNanosecond_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).isoSecond_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).isoYear_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Iterator_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).jsMemoryEstimate_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).jsMemoryRange_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).keys_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).largestUnit_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).last_chunk_handling_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).lastIndex_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).let_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).line_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).linear_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).LinkError_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).long_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Map_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).MapIterator_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).max_byte_length_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).medium_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).mergeFields_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).message_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).meta_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).microsecond_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).microseconds_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).millisecond_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).milliseconds_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).minus_Infinity_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).minute_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).minutes_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Module_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).month_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).monthCode_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).monthDayFromFields_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).months_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).monthsInYear_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).multiline_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).NaN_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).nanosecond_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).nanoseconds_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).narrow_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).native_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).NFC_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).NFD_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).NFKC_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).NFKD_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).not_equal_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).null_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).null_to_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Number_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).number_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).number_to_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Object_prototype_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Object_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).object_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).object_to_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).offset_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).offsetNanoseconds_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ok_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).other_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).overflow_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ownKeys_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).percent_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).plainDate_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).plainTime_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).position_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).preventExtensions_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).private_constructor_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Promise_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).promise_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).proto_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).proxy_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Proxy_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).query_colon_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).RangeError_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).raw_json_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).raw_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).read_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ReferenceError_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ReflectGet_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ReflectHas_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).RegExp_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).regexp_to_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).reject_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).relativeTo_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).resizable_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ResizableArrayBuffer_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).return_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).revoke_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).roundingIncrement_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).roundingMode_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).RuntimeError_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Script_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).script_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).second_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).seconds_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).sentence_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).set_space_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Set_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).set_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).SetIterator_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).setPrototypeOf_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ShadowRealm_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).SharedArrayBuffer_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).short_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).sign_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).size_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).smallestUnit_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).source_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).sourceText_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).stack_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).stackTraceLimit_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).static_initializer_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).sticky_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).String_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).string_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).string_to_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).suppressed_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).SuppressedError_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).SuspendError_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Symbol_iterator_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Symbol_match_all_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Symbol_replace_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).symbol_species_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Symbol_species_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Symbol_split_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Symbol_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).symbol_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).SyntaxError_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).target_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).this_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).throw_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).timed_out_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).timeZone_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).timeZoneId_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).timeZoneName_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).toJSON_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).toString_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).total_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).true_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).TypedArrayLength_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).TypeError_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Uint16Array_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Uint32Array_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Uint8Array_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).Uint8ClampedArray_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).undefined_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).undefined_to_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).unicode_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).unicodeSets_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).unit_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).URIError_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).UTC_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).WeakMap_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).WeakRef_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).WeakSet_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).WebAssemblyException_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).WebAssemblyModule_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).week_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).weekOfYear_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).weeks_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).with_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).word_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).written_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).year_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).yearMonthFromFields_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).yearOfWeek_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).years_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).not_mapped_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).uninitialized_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).megamorphic_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).elements_transition_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).mega_dom_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).array_buffer_wasm_memory_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).call_site_info_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).class_fields_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).class_positions_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).detached_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).error_end_pos_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).error_message_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).error_script_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).error_stack_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).error_start_pos_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).frozen_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).interpreter_trampoline_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).native_context_index_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).nonextensible_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).promise_debug_message_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).promise_forwarding_handler_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).promise_handled_by_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).promise_awaited_by_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).regexp_result_regexp_input_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).regexp_result_regexp_last_index_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).sealed_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).template_literal_function_literal_id_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).template_literal_slot_id_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).wasm_cross_instance_call_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).wasm_exception_tag_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).wasm_exception_values_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).wasm_uncatchable_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).wasm_debug_proxy_cache_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).wasm_debug_proxy_names_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).async_iterator_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).intl_fallback_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).match_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).search_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).unscopables_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).dispose_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).async_dispose_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).has_instance_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).to_string_tag_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).promise_fulfill_reaction_job_task_map_ = OptionalRef::<MapRef>::new();
        (*this).promise_reject_reaction_job_task_map_ = OptionalRef::<MapRef>::new();
        (*this).async_resume_task_map_ = OptionalRef::<MapRef>::new();
        (*this).callable_task_map_ = OptionalRef::<MapRef>::new();
        (*this).callback_task_map_ = OptionalRef::<MapRef>::new();
        (*this).promise_resolve_thenable_job_task_map_ = OptionalRef::<MapRef>::new();
        (*this).access_check_info_map_ = OptionalRef::<MapRef>::new();
        (*this).accessor_pair_map_ = OptionalRef::<MapRef>::new();
        (*this).aliased_arguments_entry_map_ = OptionalRef::<MapRef>::new();
        (*this).array_boilerplate_description_map_ = OptionalRef::<MapRef>::new();
        (*this).async_generator_request_map_ = OptionalRef::<MapRef>::new();
        (*this).break_point_map_ = OptionalRef::<MapRef>::new();
        (*this).break_point_info_map_ = OptionalRef::<MapRef>::new();
        (*this).bytecode_wrapper_map_ = OptionalRef::<MapRef>::new();
        (*this).call_site_info_map_ = OptionalRef::<MapRef>::new();
        (*this).class_boilerplate_map_ = OptionalRef::<MapRef>::new();
        (*this).class_positions_map_ = OptionalRef::<MapRef>::new();
        (*this).code_wrapper_map_ = OptionalRef::<MapRef>::new();
        (*this).debug_script_scope_info_map_ = OptionalRef::<MapRef>::new();
        (*this).enum_cache_map_ = OptionalRef::<MapRef>::new();
        (*this).error_stack_data_map_ = OptionalRef::<MapRef>::new();
        (*this).for_in_enumerator_holder_map_ = OptionalRef::<MapRef>::new();
        (*this).function_template_rare_data_map_ = OptionalRef::<MapRef>::new();
        (*this).module_request_map_ = OptionalRef::<MapRef>::new();
        (*this).promise_capability_map_ = OptionalRef::<MapRef>::new();
        (*this).promise_reaction_map_ = OptionalRef::<MapRef>::new();
        (*this).property_descriptor_object_map_ = OptionalRef::<MapRef>::new();
        (*this).prototype_info_map_ = OptionalRef::<MapRef>::new();
        (*this).prototype_shared_closure_info_map_ = OptionalRef::<MapRef>::new();
        (*this).regexp_boilerplate_description_map_ = OptionalRef::<MapRef>::new();
        (*this).regexp_data_wrapper_map_ = OptionalRef::<MapRef>::new();
        (*this).script_map_ = OptionalRef::<MapRef>::new();
        (*this).script_or_module_map_ = OptionalRef::<MapRef>::new();
        (*this).module_info_entry_map_ = OptionalRef::<MapRef>::new();
        (*this).stack_frame_info_map_ = OptionalRef::<MapRef>::new();
        (*this).stack_trace_info_map_ = OptionalRef::<MapRef>::new();
        (*this).template_object_description_map_ = OptionalRef::<MapRef>::new();
        (*this).tuple2_map_ = OptionalRef::<MapRef>::new();
        (*this).wasm_exception_tag_map_ = OptionalRef::<MapRef>::new();
        (*this).allocation_site_map_ = OptionalRef::<MapRef>::new();
        (*this).constructor_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).next_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).resolve_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).then_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).valueOf_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).iterator_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).match_all_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).replace_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).species_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).split_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).to_primitive_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).is_concat_spreadable_symbol_ = OptionalRef::<SymbolRef>::new();
        (*this).load_handler1_map_ = OptionalRef::<MapRef>::new();
        (*this).load_handler2_map_ = OptionalRef::<MapRef>::new();
        (*this).load_handler3_map_ = OptionalRef::<MapRef>::new();
        (*this).load_handler4_map_ = OptionalRef::<MapRef>::new();
        (*this).load_handler5_map_ = OptionalRef::<MapRef>::new();
        (*this).store_handler0_map_ = OptionalRef::<MapRef>::new();
        (*this).store_handler1_map_ = OptionalRef::<MapRef>::new();
        (*this).store_handler2_map_ = OptionalRef::<MapRef>::new();
        (*this).store_handler3_map_ = OptionalRef::<MapRef>::new();
        (*this).external_map_ = OptionalRef::<MapRef>::new();
        (*this).message_object_map_ = OptionalRef::<MapRef>::new();
        (*this).cpp_heap_external_map_ = OptionalRef::<MapRef>::new();
        (*this).cpp_gc_managed_base_map_ = OptionalRef::<MapRef>::new();
        (*this).dependencies_ = std::ptr::null_mut::<CompilationDependencies>();
        (*this).map_updater_mutex_depth_ = 0;
        (*this).boilerplate_migration_mutex_depth_ = 0;
        if Self::tracing_enabled(this) && (*v8_flags.p()).trace_heap_broker_verbose.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                op_shl::<StdoutStream>(
                    op_shl_i8_array_ref::<StdoutStream, 25>(
                        op_shl_StdoutStream_string_0(t_1.live(), {
                            Self::Trace(t_2.p(), this);
                            t_2.live()
                        }),
                        c"Constructing heap broker".as_ptr() as *const [i8; 25],
                    ),
                    b'\n' as i8,
                );
            }
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        ZoneUnorderedMap_0fd0::internal_dtor_9126b(&raw mut (*this).property_access_infos_);
        ZoneUnorderedMap_FeedbackSource_7de8::internal_dtor_01029(&raw mut (*this).feedback_);
        unique_ptr_PersistentHandles::__Cr_dtor_6d1e6(&raw mut (*this).ph_);
    }

    pub unsafe fn Trace(ret: *mut string, this: *const Self) {
        rt::local!(oss, ostringstream);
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

    /// Remember the local isolate and initialize its local heap with the
    /// persistent and canonical handles provided by {info}.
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

    /// Forget about the local isolate and pass the persistent and canonical
    /// handles provided back to {info}. {info} is responsible for disposing of
    /// them.
    pub unsafe fn DetachLocalIsolate(this: *mut Self, info: *mut OptimizedCompilationInfo) {
        let mut ph = LocalHeap::DetachPersistentHandles(LocalIsolate::heap((*this).local_isolate_));
        let _ph = rt::guard(&raw mut ph);
        (*this).local_isolate_ = std::ptr::null_mut::<LocalIsolate>();
        OptimizedCompilationInfo::set_persistent_handles(info, unique_ptr_PersistentHandles::new(&raw mut ph));
    }

    pub unsafe fn StopSerializing(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_870b5((*this).mode_, Self::kSerializing);
        rt::check!(_cmp, V8_Fatal, c"mode_ == kSerializing");
        if Self::tracing_enabled(this) && (*v8_flags.p()).trace_heap_broker_verbose.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                op_shl::<StdoutStream>(
                    op_shl_i8_array_ref::<StdoutStream, 23>(
                        op_shl_StdoutStream_string_0(t_1.live(), {
                            Self::Trace(t_2.p(), this);
                            t_2.live()
                        }),
                        c"Stopping serialization".as_ptr() as *const [i8; 23],
                    ),
                    b'\n' as i8,
                );
            }
        }
        (*this).mode_ = Self::kSerialized;
    }

    pub unsafe fn Retire(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_870b5((*this).mode_, Self::kSerialized);
        rt::check!(_cmp, V8_Fatal, c"mode_ == kSerialized");
        if Self::tracing_enabled(this) && (*v8_flags.p()).trace_heap_broker_verbose.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                op_shl::<StdoutStream>(
                    op_shl_i8_array_ref::<StdoutStream, 9>(
                        op_shl_StdoutStream_string_0(t_1.live(), {
                            Self::Trace(t_2.p(), this);
                            t_2.live()
                        }),
                        c"Retiring".as_ptr() as *const [i8; 9],
                    ),
                    b'\n' as i8,
                );
            }
        }
        (*this).mode_ = Self::kRetired;
    }

    pub unsafe fn SetTargetNativeContextRef(this: *mut Self, native_context: DirectHandle<NativeContext>) {
        (*this).target_native_context_ = OptionalRef::<NativeContextRef>::new_NativeContextRef(MakeRef_NativeContext(
            this,
            native_context.internal_op_deref_const_6bcd5(),
        ));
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

    /// Never returns nullptr.
    pub unsafe fn GetOrCreateData(this: *mut Self, object: Handle<Object>, flags: Flags<u32, u32>) -> *mut ObjectData {
        let return_value = Self::TryGetOrCreateData(this, object, base_op_or_T_T_bc933(flags, kCrashOnError));
        return_value
    }

    pub unsafe fn AllocatePersistentHandle(this: *mut Self, object: Tagged_Object) -> *mut usize {
        Handle::<Object>::new_Tagged_Object_Isolate_ptr(object, Self::isolate(this)).base.location()
    }

    pub unsafe fn StackHasOverflowed(this: *const Self) -> bool {
        if !(*this).local_isolate_.is_null() {
            StackLimitCheck::HasOverflowed_LocalIsolate_ptr((*this).local_isolate_)
        } else {
            StackLimitCheck::new((*this).isolate_).HasOverflowed()
        }
    }

    /// If this returns false, the object is guaranteed to be fully initialized and
    /// thus safe to read from a memory safety perspective. The converse does not
    /// necessarily hold.
    pub unsafe fn ObjectMayBeUninitialized_DirectHandle_Object(
        this: *const Self,
        object: DirectHandle<Object>,
    ) -> bool {
        Self::ObjectMayBeUninitialized(this, object.internal_op_deref_const_1a7e3())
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
        (*this).A_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_A_string_fef4f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitAccessCheckInfoMap(this: *mut Self) {
        (*this).access_check_info_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_access_check_info_map_7f434(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitAccessorInfoMap(this: *mut Self) {
        (*this).accessor_info_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_accessor_info_map_79870(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitAccessorPairMap(this: *mut Self) {
        (*this).accessor_pair_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_accessor_pair_map_b6a56(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitAggregateError_string(this: *mut Self) {
        (*this).AggregateError_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_AggregateError_string_54716(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitAliasedArgumentsEntryMap(this: *mut Self) {
        (*this).aliased_arguments_entry_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_aliased_arguments_entry_map_9a8d2(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitAllocationSiteMap(this: *mut Self) {
        (*this).allocation_site_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_allocation_site_map_b807e(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitArgumentsMarker(this: *mut Self) {
        (*this).arguments_marker_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<ArgumentsMarker>(
                this,
                FactoryBase::<Factory>::internal_arguments_marker_9d954(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitArguments_string(this: *mut Self) {
        (*this).Arguments_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Arguments_string_04072(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitArrayBoilerplateDescriptionMap(this: *mut Self) {
        (*this).array_boilerplate_description_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_array_boilerplate_description_map_e82e8(Isolate::factory(Self::isolate(
                this,
            ))
                as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn InitArrayBuffer_string(this: *mut Self) {
        (*this).ArrayBuffer_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ArrayBuffer_string_fc4b8(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitArrayIterator_string(this: *mut Self) {
        (*this).ArrayIterator_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ArrayIterator_string_21a82(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitArrayListMap(this: *mut Self) {
        (*this).array_list_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_array_list_map_3f776(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitArray_string(this: *mut Self) {
        (*this).Array_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Array_string_64996(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitAsyncGeneratorRequestMap(this: *mut Self) {
        (*this).async_generator_request_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_async_generator_request_map_bb579(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitAsyncResumeTaskMap(this: *mut Self) {
        (*this).async_resume_task_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_async_resume_task_map_c0be9(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitAtomRegExpDataMap(this: *mut Self) {
        (*this).atom_regexp_data_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_atom_regexp_data_map_ea5b6(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitB_string(this: *mut Self) {
        (*this).B_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_B_string_5732d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitBasicBlockCountersMarker(this: *mut Self) {
        (*this).basic_block_counters_marker_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<BasicBlockCountersMarker>(
                this,
                FactoryBase::<Factory>::internal_basic_block_counters_marker_4b8b7(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn InitBigInt64Array_string(this: *mut Self) {
        (*this).BigInt64Array_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_BigInt64Array_string_40b89(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitBigIntMap(this: *mut Self) {
        (*this).bigint_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_bigint_map_37d76(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitBigInt_string(this: *mut Self) {
        (*this).BigInt_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_BigInt_string_e2e96(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitBigUint64Array_string(this: *mut Self) {
        (*this).BigUint64Array_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_BigUint64Array_string_8a9f9(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitBooleanMap(this: *mut Self) {
        (*this).boolean_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_boolean_map_177c2(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitBoolean_string(this: *mut Self) {
        (*this).Boolean_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Boolean_string_049a8(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitBreakPointInfoMap(this: *mut Self) {
        (*this).break_point_info_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_break_point_info_map_6fa77(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitBreakPointMap(this: *mut Self) {
        (*this).break_point_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_break_point_map_8c206(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitByteArrayMap(this: *mut Self) {
        (*this).byte_array_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_byte_array_map_5b66c(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitBytecodeArrayMap(this: *mut Self) {
        (*this).bytecode_array_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_bytecode_array_map_49089(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitBytecodeWrapperMap(this: *mut Self) {
        (*this).bytecode_wrapper_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_bytecode_wrapper_map_d50e5(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitC_string(this: *mut Self) {
        (*this).C_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_C_string_e6124(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitCallSiteInfoMap(this: *mut Self) {
        (*this).call_site_info_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_call_site_info_map_624d6(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitCallableTaskMap(this: *mut Self) {
        (*this).callable_task_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_callable_task_map_74054(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitCallbackTaskMap(this: *mut Self) {
        (*this).callback_task_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_callback_task_map_17e16(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitCellMap(this: *mut Self) {
        (*this).cell_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_cell_map_80b55(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitClassBoilerplateMap(this: *mut Self) {
        (*this).class_boilerplate_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_class_boilerplate_map_36681(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitClassPositionsMap(this: *mut Self) {
        (*this).class_positions_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_class_positions_map_ad58f(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitClosureFeedbackCellArrayMap(this: *mut Self) {
        (*this).closure_feedback_cell_array_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_closure_feedback_cell_array_map_be1d6(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            ),
        ));
    }

    pub unsafe fn InitCodeMap(this: *mut Self) {
        (*this).code_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_code_map_f4ee3(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitCodeWrapperMap(this: *mut Self) {
        (*this).code_wrapper_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_code_wrapper_map_12ce0(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitCompileError_string(this: *mut Self) {
        (*this).CompileError_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_CompileError_string_b82aa(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitConsOneByteStringMap(this: *mut Self) {
        (*this).cons_one_byte_string_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_cons_one_byte_string_map_182af(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitConsTwoByteStringMap(this: *mut Self) {
        (*this).cons_two_byte_string_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_cons_two_byte_string_map_523e7(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitContextCellMap(this: *mut Self) {
        (*this).context_cell_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_context_cell_map_06705(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitCoverageInfoMap(this: *mut Self) {
        (*this).coverage_info_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_coverage_info_map_81e7a(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitCppGCManagedBaseMap(this: *mut Self) {
        (*this).cpp_gc_managed_base_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_cpp_gc_managed_base_map_38486(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitCppHeapExternalMap(this: *mut Self) {
        (*this).cpp_heap_external_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_cpp_heap_external_map_86b41(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitD_string(this: *mut Self) {
        (*this).D_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_D_string_4ca6d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitDate_string(this: *mut Self) {
        (*this).Date_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Date_string_04ab6(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitDebugInfoMap(this: *mut Self) {
        (*this).debug_info_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_debug_info_map_22590(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitDebugScriptScopeInfoMap(this: *mut Self) {
        (*this).debug_script_scope_info_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_debug_script_scope_info_map_b9080(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitDeferred_Module_string(this: *mut Self) {
        (*this).Deferred_Module_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Deferred_Module_string_dc29f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitDescriptorArrayMap(this: *mut Self) {
        (*this).descriptor_array_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_descriptor_array_map_c06bd(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitDictionaryTemplateInfoMap(this: *mut Self) {
        (*this).dictionary_template_info_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_dictionary_template_info_map_0a6e1(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitDoubleStringCacheMap(this: *mut Self) {
        (*this).double_string_cache_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_double_string_cache_map_babf3(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitE_string(this: *mut Self) {
        (*this).E_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_E_string_1c958(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitEmbedderDataArrayMap(this: *mut Self) {
        (*this).embedder_data_array_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_embedder_data_array_map_69fbd(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitEmptyArrayBoilerplateDescription(this: *mut Self) {
        (*this).empty_array_boilerplate_description_ =
            OptionalRef::<ArrayBoilerplateDescriptionRef>::new_ArrayBoilerplateDescriptionRef(
                MakeRefAssumeMemoryFence_ArrayBoilerplateDescription(
                    this,
                    FactoryBase::<Factory>::internal_empty_array_boilerplate_description_8d682(Isolate::factory(
                        Self::isolate(this),
                    )
                        as *mut FactoryBase<Factory>),
                ),
            );
    }

    pub unsafe fn InitEmptyArrayList(this: *mut Self) {
        (*this).empty_array_list_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<ArrayList>(
                this,
                FactoryBase::<Factory>::internal_empty_array_list_96edf(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitEmptyByteArray(this: *mut Self) {
        (*this).empty_byte_array_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<ByteArray>(
                this,
                FactoryBase::<Factory>::internal_empty_byte_array_cd95e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitEmptyClosureFeedbackCellArray(this: *mut Self) {
        (*this).empty_closure_feedback_cell_array_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<ClosureFeedbackCellArray>(
                this,
                FactoryBase::<Factory>::internal_empty_closure_feedback_cell_array_7eff7(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn InitEmptyDescriptorArray(this: *mut Self) {
        (*this).empty_descriptor_array_ =
            OptionalRef::<DescriptorArrayRef>::new_DescriptorArrayRef(MakeRefAssumeMemoryFence_DescriptorArray(
                this,
                FactoryBase::<Factory>::internal_empty_descriptor_array_f51e2(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitEmptyEnumCache(this: *mut Self) {
        (*this).empty_enum_cache_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<EnumCache>(
                this,
                FactoryBase::<Factory>::internal_empty_enum_cache_9d199(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitEmptyFeedbackMetadata(this: *mut Self) {
        (*this).empty_feedback_metadata_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<FeedbackMetadata>(
                this,
                FactoryBase::<Factory>::internal_empty_feedback_metadata_f2138(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitEmptyFixedArray(this: *mut Self) {
        (*this).empty_fixed_array_ =
            OptionalRef::<FixedArrayRef>::new_FixedArrayRef(MakeRefAssumeMemoryFence_FixedArray(
                this,
                FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitEmptyFunctionScopeInfo(this: *mut Self) {
        (*this).empty_function_scope_info_ =
            OptionalRef::<ScopeInfoRef>::new_ScopeInfoRef(MakeRefAssumeMemoryFence_ScopeInfo(
                this,
                FactoryBase::<Factory>::internal_empty_function_scope_info_39287(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitEmptyObjectBoilerplateDescription(this: *mut Self) {
        (*this).empty_object_boilerplate_description_ =
            OptionalRef::<ObjectBoilerplateDescriptionRef>::new_ObjectBoilerplateDescriptionRef(
                MakeRefAssumeMemoryFence_ObjectBoilerplateDescription(
                    this,
                    FactoryBase::<Factory>::internal_empty_object_boilerplate_description_6aae4(Isolate::factory(
                        Self::isolate(this),
                    )
                        as *mut FactoryBase<Factory>),
                ),
            );
    }

    pub unsafe fn InitEmptyOrderedHashMap(this: *mut Self) {
        (*this).empty_ordered_hash_map_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<OrderedHashMap>(
                this,
                FactoryBase::<Factory>::internal_empty_ordered_hash_map_51a6d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitEmptyOrderedHashSet(this: *mut Self) {
        (*this).empty_ordered_hash_set_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<OrderedHashSet>(
                this,
                FactoryBase::<Factory>::internal_empty_ordered_hash_set_327ed(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitEmptyOrderedPropertyDictionary(this: *mut Self) {
        (*this).empty_ordered_property_dictionary_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<OrderedNameDictionary>(
                this,
                FactoryBase::<Factory>::internal_empty_ordered_property_dictionary_8b6e8(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn InitEmptyPropertyArray(this: *mut Self) {
        (*this).empty_property_array_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<PropertyArray>(
                this,
                FactoryBase::<Factory>::internal_empty_property_array_3d890(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitEmptyPropertyDictionary(this: *mut Self) {
        (*this).empty_property_dictionary_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<NameDictionary>(
                this,
                FactoryBase::<Factory>::internal_empty_property_dictionary_ff794(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitEmptyScopeInfo(this: *mut Self) {
        (*this).empty_scope_info_ = OptionalRef::<ScopeInfoRef>::new_ScopeInfoRef(MakeRefAssumeMemoryFence_ScopeInfo(
            this,
            FactoryBase::<Factory>::internal_empty_scope_info_362dc(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitEmptySlowElementDictionary(this: *mut Self) {
        (*this).empty_slow_element_dictionary_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<NumberDictionary>(
                this,
                FactoryBase::<Factory>::internal_empty_slow_element_dictionary_1b9e8(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn InitEmptySwissPropertyDictionary(this: *mut Self) {
        (*this).empty_swiss_property_dictionary_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<SwissNameDictionary>(
                this,
                FactoryBase::<Factory>::internal_empty_swiss_property_dictionary_71390(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn InitEmptySymbolTable(this: *mut Self) {
        (*this).empty_symbol_table_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<RegisteredSymbolTable>(
                this,
                FactoryBase::<Factory>::internal_empty_symbol_table_1d8ae(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitEmptyWeakArrayList(this: *mut Self) {
        (*this).empty_weak_array_list_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<WeakArrayList>(
                this,
                FactoryBase::<Factory>::internal_empty_weak_array_list_ac521(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitEmptyWeakFixedArray(this: *mut Self) {
        (*this).empty_weak_fixed_array_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<WeakFixedArray>(
                this,
                FactoryBase::<Factory>::internal_empty_weak_fixed_array_c9857(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitEnumCacheMap(this: *mut Self) {
        (*this).enum_cache_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_enum_cache_map_210cb(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitEphemeronHashTableMap(this: *mut Self) {
        (*this).ephemeron_hash_table_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_ephemeron_hash_table_map_4d0a8(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitErrorStackDataMap(this: *mut Self) {
        (*this).error_stack_data_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_error_stack_data_map_415b9(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitError_string(this: *mut Self) {
        (*this).Error_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Error_string_3405c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitEvalError_string(this: *mut Self) {
        (*this).EvalError_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_EvalError_string_ee36f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitException(this: *mut Self) {
        (*this).exception_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<ExceptionHole>(
                this,
                FactoryBase::<Factory>::internal_exception_429a6(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitExternalInternalizedOneByteStringMap(this: *mut Self) {
        (*this).external_internalized_one_byte_string_map_ =
            OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase::<Factory>::internal_external_internalized_one_byte_string_map_316f8(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn InitExternalInternalizedTwoByteStringMap(this: *mut Self) {
        (*this).external_internalized_two_byte_string_map_ =
            OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase::<Factory>::internal_external_internalized_two_byte_string_map_5b39f(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn InitExternalMap(this: *mut Self) {
        (*this).external_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_external_map_cca78(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitExternalOneByteStringMap(this: *mut Self) {
        (*this).external_one_byte_string_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_external_one_byte_string_map_aab7b(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitExternalTwoByteStringMap(this: *mut Self) {
        (*this).external_two_byte_string_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_external_two_byte_string_map_906d9(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitF_string(this: *mut Self) {
        (*this).F_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_F_string_c82c6(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitFalseValue(this: *mut Self) {
        (*this).false_value_ = OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<False>(
            this,
            FactoryBase::<Factory>::internal_false_value_4ebcb(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitFeedbackMetadataArrayMap(this: *mut Self) {
        (*this).feedback_metadata_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_feedback_metadata_map_a61ad(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitFeedbackVectorMap(this: *mut Self) {
        (*this).feedback_vector_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_feedback_vector_map_57e18(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitFinalizationRegistry_string(this: *mut Self) {
        (*this).FinalizationRegistry_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_FinalizationRegistry_string_97d8a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ),
        );
    }

    pub unsafe fn InitFixedArrayMap(this: *mut Self) {
        (*this).fixed_array_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_fixed_array_map_3c2a8(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitFixedCOWArrayMap(this: *mut Self) {
        (*this).fixed_cow_array_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_fixed_cow_array_map_90923(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitFixedDoubleArrayMap(this: *mut Self) {
        (*this).fixed_double_array_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_fixed_double_array_map_4c8de(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitFloat16Array_string(this: *mut Self) {
        (*this).Float16Array_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Float16Array_string_96588(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitFloat32Array_string(this: *mut Self) {
        (*this).Float32Array_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Float32Array_string_6ba0b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitFloat64Array_string(this: *mut Self) {
        (*this).Float64Array_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Float64Array_string_81e3b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitForInEnumeratorHolderMap(this: *mut Self) {
        (*this).for_in_enumerator_holder_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_for_in_enumerator_holder_map_becdd(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitForeignMap(this: *mut Self) {
        (*this).foreign_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_foreign_map_f97b3(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitFreeSpaceMap(this: *mut Self) {
        (*this).free_space_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_free_space_map_07df7(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitFunctionTemplateInfoMap(this: *mut Self) {
        (*this).function_template_info_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_function_template_info_map_bbe49(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitFunctionTemplateRareDataMap(this: *mut Self) {
        (*this).function_template_rare_data_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_function_template_rare_data_map_1f786(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            ),
        ));
    }

    pub unsafe fn InitFunction_prototype_apply_string(this: *mut Self) {
        (*this).Function_prototype_apply_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Function_prototype_apply_string_750fe(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ),
        );
    }

    pub unsafe fn InitFunction_prototype_call_string(this: *mut Self) {
        (*this).Function_prototype_call_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Function_prototype_call_string_dbc62(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ),
        );
    }

    pub unsafe fn InitFunction_string(this: *mut Self) {
        (*this).Function_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Function_string_4b453(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitG_string(this: *mut Self) {
        (*this).G_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_G_string_36ae7(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitGenerator_string(this: *mut Self) {
        (*this).Generator_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Generator_string_c62bc(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitGlobalDictionaryMap(this: *mut Self) {
        (*this).global_dictionary_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_global_dictionary_map_da054(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitGlobalPropertyCellMap(this: *mut Self) {
        (*this).global_property_cell_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_global_property_cell_map_feb44(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitGlobalThisBindingScopeInfo(this: *mut Self) {
        (*this).global_this_binding_scope_info_ =
            OptionalRef::<ScopeInfoRef>::new_ScopeInfoRef(MakeRefAssumeMemoryFence_ScopeInfo(
                this,
                FactoryBase::<Factory>::internal_global_this_binding_scope_info_9a825(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn InitH_string(this: *mut Self) {
        (*this).H_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_H_string_39897(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitHashSeed(this: *mut Self) {
        (*this).hash_seed_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<HashSeedWrapper>(
                this,
                FactoryBase::<Factory>::internal_hash_seed_bfbbd(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitHashSeedWrapperMap(this: *mut Self) {
        (*this).hash_seed_wrapper_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_hash_seed_wrapper_map_81c0c(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitHashTableHoleValue(this: *mut Self) {
        (*this).hash_table_hole_value_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<HashTableHole>(
                this,
                FactoryBase::<Factory>::internal_hash_table_hole_value_ee685(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitHashTableMap(this: *mut Self) {
        (*this).hash_table_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_hash_table_map_5d6d9(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitHeapNumberMap(this: *mut Self) {
        (*this).heap_number_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_heap_number_map_285fb(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitHoleMap(this: *mut Self) {
        (*this).hole_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_hole_map_787b3(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitHoleNanValue(this: *mut Self) {
        (*this).hole_nan_value_ = OptionalRef::<HeapNumberRef>::new_HeapNumberRef(MakeRefAssumeMemoryFence_HeapNumber(
            this,
            FactoryBase::<Factory>::internal_hole_nan_value_cc261(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitI_string(this: *mut Self) {
        (*this).I_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_I_string_f364d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitInfinityValue(this: *mut Self) {
        (*this).infinity_value_ = OptionalRef::<HeapNumberRef>::new_HeapNumberRef(MakeRefAssumeMemoryFence_HeapNumber(
            this,
            FactoryBase::<Factory>::internal_infinity_value_ce223(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitInfinity_string(this: *mut Self) {
        (*this).Infinity_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Infinity_string_26a46(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitInstructionStreamMap(this: *mut Self) {
        (*this).instruction_stream_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_instruction_stream_map_49ebe(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitInt16Array_string(this: *mut Self) {
        (*this).Int16Array_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Int16Array_string_2c93e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitInt32Array_string(this: *mut Self) {
        (*this).Int32Array_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Int32Array_string_438fa(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitInt8Array_string(this: *mut Self) {
        (*this).Int8Array_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Int8Array_string_85547(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitInterceptorInfoMap(this: *mut Self) {
        (*this).interceptor_info_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_interceptor_info_map_0306f(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitInternalizedOneByteStringMap(this: *mut Self) {
        (*this).internalized_one_byte_string_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_internalized_one_byte_string_map_f9911(Isolate::factory(Self::isolate(
                this,
            ))
                as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn InitInternalizedTwoByteStringMap(this: *mut Self) {
        (*this).internalized_two_byte_string_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_internalized_two_byte_string_map_0df2d(Isolate::factory(Self::isolate(
                this,
            ))
                as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn InitInterpreterDataMap(this: *mut Self) {
        (*this).interpreter_data_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_interpreter_data_map_65283(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitInvalidPrototypeValidityCell(this: *mut Self) {
        (*this).invalid_prototype_validity_cell_ = OptionalRef::<CellRef>::new_CellRef(MakeRefAssumeMemoryFence_Cell(
            this,
            FactoryBase::<Factory>::internal_invalid_prototype_validity_cell_2d215(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            ),
        ));
    }

    pub unsafe fn InitInvalid_Date_string(this: *mut Self) {
        (*this).Invalid_Date_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Invalid_Date_string_ad282(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitIrRegExpDataMap(this: *mut Self) {
        (*this).ir_regexp_data_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_ir_regexp_data_map_56739(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitIterator_string(this: *mut Self) {
        (*this).Iterator_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Iterator_string_6aaec(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitJSMessageObjectMap(this: *mut Self) {
        (*this).message_object_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_message_object_map_a2d11(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitJ_string(this: *mut Self) {
        (*this).J_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_J_string_ccf3f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitK_string(this: *mut Self) {
        (*this).K_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_K_string_5a7d6(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitL_string(this: *mut Self) {
        (*this).L_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_L_string_3d086(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitLinkError_string(this: *mut Self) {
        (*this).LinkError_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_LinkError_string_fbf32(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitLoadHandler1Map(this: *mut Self) {
        (*this).load_handler1_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_load_handler1_map_2fc60(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitLoadHandler2Map(this: *mut Self) {
        (*this).load_handler2_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_load_handler2_map_2e7dc(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitLoadHandler3Map(this: *mut Self) {
        (*this).load_handler3_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_load_handler3_map_35ec6(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitLoadHandler4Map(this: *mut Self) {
        (*this).load_handler4_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_load_handler4_map_9b006(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitLoadHandler5Map(this: *mut Self) {
        (*this).load_handler5_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_load_handler5_map_25098(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitM_string(this: *mut Self) {
        (*this).M_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_M_string_9ccc6(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitManyClosuresCell(this: *mut Self) {
        (*this).many_closures_cell_ =
            OptionalRef::<FeedbackCellRef>::new_FeedbackCellRef(MakeRefAssumeMemoryFence_FeedbackCell(
                this,
                FactoryBase::<Factory>::internal_many_closures_cell_60126(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitManyClosuresCellMap(this: *mut Self) {
        (*this).many_closures_cell_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_many_closures_cell_map_2f877(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitMapIterator_string(this: *mut Self) {
        (*this).MapIterator_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_MapIterator_string_b6979(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitMap_string(this: *mut Self) {
        (*this).Map_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Map_string_7e09c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitMaxSafeInteger(this: *mut Self) {
        (*this).max_safe_integer_ =
            OptionalRef::<HeapNumberRef>::new_HeapNumberRef(MakeRefAssumeMemoryFence_HeapNumber(
                this,
                FactoryBase::<Factory>::internal_max_safe_integer_358c3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitMaxUInt32(this: *mut Self) {
        (*this).max_uint_32_ = OptionalRef::<HeapNumberRef>::new_HeapNumberRef(MakeRefAssumeMemoryFence_HeapNumber(
            this,
            FactoryBase::<Factory>::internal_max_uint_32_0dd3e(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitMegaDomHandlerMap(this: *mut Self) {
        (*this).mega_dom_handler_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_mega_dom_handler_map_f67b7(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitMetaMap(this: *mut Self) {
        (*this).meta_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_meta_map_46546(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitMinusInfinityValue(this: *mut Self) {
        (*this).minus_infinity_value_ =
            OptionalRef::<HeapNumberRef>::new_HeapNumberRef(MakeRefAssumeMemoryFence_HeapNumber(
                this,
                FactoryBase::<Factory>::internal_minus_infinity_value_f8bf7(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitMinusZeroValue(this: *mut Self) {
        (*this).minus_zero_value_ =
            OptionalRef::<HeapNumberRef>::new_HeapNumberRef(MakeRefAssumeMemoryFence_HeapNumber(
                this,
                FactoryBase::<Factory>::internal_minus_zero_value_52427(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitModuleInfoMap(this: *mut Self) {
        (*this).module_info_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_module_info_map_deeb2(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitModuleRequestMap(this: *mut Self) {
        (*this).module_request_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_module_request_map_af6c5(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitModule_string(this: *mut Self) {
        (*this).Module_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Module_string_59f15(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitNFC_string(this: *mut Self) {
        (*this).NFC_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_NFC_string_376b6(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitNFD_string(this: *mut Self) {
        (*this).NFD_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_NFD_string_1c192(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitNFKC_string(this: *mut Self) {
        (*this).NFKC_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_NFKC_string_7aab6(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitNFKD_string(this: *mut Self) {
        (*this).NFKD_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_NFKD_string_7cf27(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitN_string(this: *mut Self) {
        (*this).N_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_N_string_dc9d1(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitNaN_string(this: *mut Self) {
        (*this).NaN_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_NaN_string_18e0c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitNameDictionaryMap(this: *mut Self) {
        (*this).name_dictionary_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_name_dictionary_map_65fcf(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitNameToIndexHashTableMap(this: *mut Self) {
        (*this).name_to_index_hash_table_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_name_to_index_hash_table_map_66edc(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitNanValue(this: *mut Self) {
        (*this).nan_value_ = OptionalRef::<HeapNumberRef>::new_HeapNumberRef(MakeRefAssumeMemoryFence_HeapNumber(
            this,
            FactoryBase::<Factory>::internal_nan_value_cf2f3(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitNativeScopeInfo(this: *mut Self) {
        (*this).native_scope_info_ = OptionalRef::<ScopeInfoRef>::new_ScopeInfoRef(MakeRefAssumeMemoryFence_ScopeInfo(
            this,
            FactoryBase::<Factory>::internal_native_scope_info_cb281(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitNoClosuresCellMap(this: *mut Self) {
        (*this).no_closures_cell_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_no_closures_cell_map_b30ab(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitNoOpIndexedInterceptorInfo(this: *mut Self) {
        (*this).noop_indexed_interceptor_info_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<InterceptorInfo>(
                this,
                FactoryBase::<Factory>::internal_noop_indexed_interceptor_info_b37dc(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn InitNoOpNamedInterceptorInfo(this: *mut Self) {
        (*this).noop_named_interceptor_info_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<InterceptorInfo>(
                this,
                FactoryBase::<Factory>::internal_noop_named_interceptor_info_399e9(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn InitNullMap(this: *mut Self) {
        (*this).null_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_null_map_b3ca1(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitNullValue(this: *mut Self) {
        (*this).null_value_ = OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<Null>(
            this,
            FactoryBase::<Factory>::internal_null_value_df4cf(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitNumberDictionaryMap(this: *mut Self) {
        (*this).number_dictionary_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_number_dictionary_map_981fe(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitNumber_string(this: *mut Self) {
        (*this).Number_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Number_string_0815f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitO_string(this: *mut Self) {
        (*this).O_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_O_string_e8bb2(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitObjectBoilerplateDescriptionMap(this: *mut Self) {
        (*this).object_boilerplate_description_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_object_boilerplate_description_map_ba196(Isolate::factory(Self::isolate(
                this,
            ))
                as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn InitObjectTemplateInfoMap(this: *mut Self) {
        (*this).object_template_info_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_object_template_info_map_b7379(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitObject_prototype_string(this: *mut Self) {
        (*this).Object_prototype_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Object_prototype_string_cbbeb(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitObject_string(this: *mut Self) {
        (*this).Object_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Object_string_c9f9a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitOnHeapBasicBlockProfilerDataMap(this: *mut Self) {
        (*this).on_heap_basic_block_profiler_data_map_ =
            OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase::<Factory>::internal_on_heap_basic_block_profiler_data_map_1c374(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn InitOneClosureCellMap(this: *mut Self) {
        (*this).one_closure_cell_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_one_closure_cell_map_5818c(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitOnePointerFillerMap(this: *mut Self) {
        (*this).one_pointer_filler_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_one_pointer_filler_map_54636(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitOptimizedOut(this: *mut Self) {
        (*this).optimized_out_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<OptimizedOut>(
                this,
                FactoryBase::<Factory>::internal_optimized_out_aef14(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitOrderedHashMapMap(this: *mut Self) {
        (*this).ordered_hash_map_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_ordered_hash_map_map_8959f(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitOrderedHashSetMap(this: *mut Self) {
        (*this).ordered_hash_set_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_ordered_hash_set_map_c3ca9(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitOrderedNameDictionaryMap(this: *mut Self) {
        (*this).ordered_name_dictionary_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_ordered_name_dictionary_map_66d3f(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitP_string(this: *mut Self) {
        (*this).P_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_P_string_b5daf(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitPreallocatedNumberStringTable(this: *mut Self) {
        (*this).preallocated_number_string_table_ =
            OptionalRef::<FixedArrayRef>::new_FixedArrayRef(MakeRefAssumeMemoryFence_FixedArray(
                this,
                FactoryBase::<Factory>::internal_preallocated_number_string_table_fa576(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn InitPreparseDataMap(this: *mut Self) {
        (*this).preparse_data_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_preparse_data_map_30d73(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitPromiseCapabilityMap(this: *mut Self) {
        (*this).promise_capability_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_promise_capability_map_6a5b6(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitPromiseFulfillReactionJobTaskMap(this: *mut Self) {
        (*this).promise_fulfill_reaction_job_task_map_ =
            OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase::<Factory>::internal_promise_fulfill_reaction_job_task_map_cea33(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn InitPromiseHoleValue(this: *mut Self) {
        (*this).promise_hole_value_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<PromiseHole>(
                this,
                FactoryBase::<Factory>::internal_promise_hole_value_874c4(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitPromiseReactionMap(this: *mut Self) {
        (*this).promise_reaction_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_promise_reaction_map_faa40(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitPromiseRejectReactionJobTaskMap(this: *mut Self) {
        (*this).promise_reject_reaction_job_task_map_ =
            OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase::<Factory>::internal_promise_reject_reaction_job_task_map_ef150(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn InitPromiseResolveThenableJobTaskMap(this: *mut Self) {
        (*this).promise_resolve_thenable_job_task_map_ =
            OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase::<Factory>::internal_promise_resolve_thenable_job_task_map_37098(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn InitPromise_string(this: *mut Self) {
        (*this).Promise_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Promise_string_1bab7(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitPropertyArrayMap(this: *mut Self) {
        (*this).property_array_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_property_array_map_d84ab(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitPropertyCellHoleValue(this: *mut Self) {
        (*this).property_cell_hole_value_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<PropertyCellHole>(
                this,
                FactoryBase::<Factory>::internal_property_cell_hole_value_befc0(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitPropertyDescriptorObjectMap(this: *mut Self) {
        (*this).property_descriptor_object_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_property_descriptor_object_map_40e52(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            ),
        ));
    }

    pub unsafe fn InitProtectedFixedArrayMap(this: *mut Self) {
        (*this).protected_fixed_array_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_protected_fixed_array_map_225bc(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitProtectedWeakFixedArrayMap(this: *mut Self) {
        (*this).protected_weak_fixed_array_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_protected_weak_fixed_array_map_e1d6c(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            ),
        ));
    }

    pub unsafe fn InitPrototypeInfoMap(this: *mut Self) {
        (*this).prototype_info_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_prototype_info_map_92f0f(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitPrototypeSharedClosureInfoMap(this: *mut Self) {
        (*this).prototype_shared_closure_info_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_prototype_shared_closure_info_map_3495e(Isolate::factory(Self::isolate(
                this,
            ))
                as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn InitProxy_string(this: *mut Self) {
        (*this).Proxy_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Proxy_string_452b7(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitQ_string(this: *mut Self) {
        (*this).Q_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Q_string_cdbca(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitR_string(this: *mut Self) {
        (*this).R_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_R_string_98db7(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitRangeError_string(this: *mut Self) {
        (*this).RangeError_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_RangeError_string_2f8dd(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitReferenceError_string(this: *mut Self) {
        (*this).ReferenceError_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ReferenceError_string_c4f8b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitReflectGet_string(this: *mut Self) {
        (*this).ReflectGet_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ReflectGet_string_49451(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitReflectHas_string(this: *mut Self) {
        (*this).ReflectHas_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ReflectHas_string_099cb(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitRegExpBoilerplateDescriptionMap(this: *mut Self) {
        (*this).regexp_boilerplate_description_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_regexp_boilerplate_description_map_1bf29(Isolate::factory(Self::isolate(
                this,
            ))
                as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn InitRegExpDataMap(this: *mut Self) {
        (*this).regexp_data_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_regexp_data_map_f1324(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitRegExpDataWrapperMap(this: *mut Self) {
        (*this).regexp_data_wrapper_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_regexp_data_wrapper_map_0eb3a(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitRegExpMatchInfoMap(this: *mut Self) {
        (*this).regexp_match_info_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_regexp_match_info_map_f3ebf(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitRegExp_string(this: *mut Self) {
        (*this).RegExp_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_RegExp_string_9308a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitRegisteredSymbolTableMap(this: *mut Self) {
        (*this).registered_symbol_table_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_registered_symbol_table_map_80e04(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitResizableArrayBuffer_string(this: *mut Self) {
        (*this).ResizableArrayBuffer_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ResizableArrayBuffer_string_7131c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ),
        );
    }

    pub unsafe fn InitRuntimeError_string(this: *mut Self) {
        (*this).RuntimeError_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_RuntimeError_string_82075(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitS_string(this: *mut Self) {
        (*this).S_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_S_string_0048c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitScopeInfoMap(this: *mut Self) {
        (*this).scope_info_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_scope_info_map_9feae(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitScriptContextTableMap(this: *mut Self) {
        (*this).script_context_table_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_script_context_table_map_c63b6(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitScriptMap(this: *mut Self) {
        (*this).script_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_script_map_9595c(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitScriptOrModuleMap(this: *mut Self) {
        (*this).script_or_module_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_script_or_module_map_a117e(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitScript_string(this: *mut Self) {
        (*this).Script_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Script_string_4a391(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitSegmentIterator_string(this: *mut Self) {
        (*this).SegmentIterator_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_SegmentIterator_string_9b943(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitSegments_string(this: *mut Self) {
        (*this).Segments_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Segments_string_4bcc0(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitSelfReferenceMarker(this: *mut Self) {
        (*this).self_reference_marker_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<SelfReferenceMarker>(
                this,
                FactoryBase::<Factory>::internal_self_reference_marker_19a64(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitSeqOneByteStringMap(this: *mut Self) {
        (*this).seq_one_byte_string_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_seq_one_byte_string_map_c9bca(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitSeqTwoByteStringMap(this: *mut Self) {
        (*this).seq_two_byte_string_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_seq_two_byte_string_map_9a0f4(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitSetIterator_string(this: *mut Self) {
        (*this).SetIterator_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_SetIterator_string_0ae86(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitSet_string(this: *mut Self) {
        (*this).Set_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Set_string_a9856(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitShadowRealmScopeInfo(this: *mut Self) {
        (*this).shadow_realm_scope_info_ =
            OptionalRef::<ScopeInfoRef>::new_ScopeInfoRef(MakeRefAssumeMemoryFence_ScopeInfo(
                this,
                FactoryBase::<Factory>::internal_shadow_realm_scope_info_391d9(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitShadowRealm_string(this: *mut Self) {
        (*this).ShadowRealm_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ShadowRealm_string_2b354(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitSharedArrayBuffer_string(this: *mut Self) {
        (*this).SharedArrayBuffer_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_SharedArrayBuffer_string_663d6(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitSharedExternalOneByteStringMap(this: *mut Self) {
        (*this).shared_external_one_byte_string_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_shared_external_one_byte_string_map_da7a1(Isolate::factory(Self::isolate(
                this,
            ))
                as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn InitSharedExternalTwoByteStringMap(this: *mut Self) {
        (*this).shared_external_two_byte_string_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_shared_external_two_byte_string_map_ea7f9(Isolate::factory(Self::isolate(
                this,
            ))
                as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn InitSharedFunctionInfoMap(this: *mut Self) {
        (*this).shared_function_info_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_shared_function_info_map_c1917(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitSharedFunctionInfoWrapperMap(this: *mut Self) {
        (*this).shared_function_info_wrapper_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_shared_function_info_wrapper_map_0cc27(Isolate::factory(Self::isolate(
                this,
            ))
                as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn InitSharedSeqOneByteStringMap(this: *mut Self) {
        (*this).shared_seq_one_byte_string_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_shared_seq_one_byte_string_map_ba00c(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            ),
        ));
    }

    pub unsafe fn InitSharedSeqTwoByteStringMap(this: *mut Self) {
        (*this).shared_seq_two_byte_string_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_shared_seq_two_byte_string_map_31194(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            ),
        ));
    }

    pub unsafe fn InitSharedUncachedExternalOneByteStringMap(this: *mut Self) {
        (*this).shared_uncached_external_one_byte_string_map_ =
            OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase::<Factory>::internal_shared_uncached_external_one_byte_string_map_c7c62(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn InitSharedUncachedExternalTwoByteStringMap(this: *mut Self) {
        (*this).shared_uncached_external_two_byte_string_map_ =
            OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase::<Factory>::internal_shared_uncached_external_two_byte_string_map_6a2c4(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn InitSimpleNameDictionaryMap(this: *mut Self) {
        (*this).simple_name_dictionary_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_simple_name_dictionary_map_e75a3(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitSimpleNumberDictionaryMap(this: *mut Self) {
        (*this).simple_number_dictionary_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_simple_number_dictionary_map_bd931(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitSlicedOneByteStringMap(this: *mut Self) {
        (*this).sliced_one_byte_string_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_sliced_one_byte_string_map_ee55a(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitSlicedTwoByteStringMap(this: *mut Self) {
        (*this).sliced_two_byte_string_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_sliced_two_byte_string_map_0659c(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitSloppyArgumentsElementsMap(this: *mut Self) {
        (*this).sloppy_arguments_elements_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_sloppy_arguments_elements_map_c43bb(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitSmallOrderedHashMapMap(this: *mut Self) {
        (*this).small_ordered_hash_map_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_small_ordered_hash_map_map_2a7b5(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitSmallOrderedHashSetMap(this: *mut Self) {
        (*this).small_ordered_hash_set_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_small_ordered_hash_set_map_1b22a(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitSmallOrderedNameDictionaryMap(this: *mut Self) {
        (*this).small_ordered_name_dictionary_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_small_ordered_name_dictionary_map_8643f(Isolate::factory(Self::isolate(
                this,
            ))
                as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn InitSmiMaxValuePlusOne(this: *mut Self) {
        (*this).smi_max_value_plus_one_ =
            OptionalRef::<HeapNumberRef>::new_HeapNumberRef(MakeRefAssumeMemoryFence_HeapNumber(
                this,
                FactoryBase::<Factory>::internal_smi_max_value_plus_one_90937(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitSmiMinValue(this: *mut Self) {
        (*this).smi_min_value_ = OptionalRef::<HeapNumberRef>::new_HeapNumberRef(MakeRefAssumeMemoryFence_HeapNumber(
            this,
            FactoryBase::<Factory>::internal_smi_min_value_067ef(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitSortStateMap(this: *mut Self) {
        (*this).sort_state_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_sort_state_map_18e97(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitSourceTextModuleInfoEntryMap(this: *mut Self) {
        (*this).module_info_entry_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_module_info_entry_map_f74a7(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitSourceTextModuleMap(this: *mut Self) {
        (*this).source_text_module_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_source_text_module_map_4bb2f(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitStackFrameInfoMap(this: *mut Self) {
        (*this).stack_frame_info_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_stack_frame_info_map_9369e(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitStackTraceInfoMap(this: *mut Self) {
        (*this).stack_trace_info_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_stack_trace_info_map_00c84(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitStaleRegister(this: *mut Self) {
        (*this).stale_register_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<StaleRegister>(
                this,
                FactoryBase::<Factory>::internal_stale_register_98bc0(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitStoreHandler0Map(this: *mut Self) {
        (*this).store_handler0_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_store_handler0_map_49739(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitStoreHandler1Map(this: *mut Self) {
        (*this).store_handler1_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_store_handler1_map_8fefe(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitStoreHandler2Map(this: *mut Self) {
        (*this).store_handler2_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_store_handler2_map_38dc7(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitStoreHandler3Map(this: *mut Self) {
        (*this).store_handler3_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_store_handler3_map_447eb(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitString_string(this: *mut Self) {
        (*this).String_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_String_string_2b98b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitSuppressedError_string(this: *mut Self) {
        (*this).SuppressedError_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_SuppressedError_string_288bd(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitSuspendError_string(this: *mut Self) {
        (*this).SuspendError_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_SuspendError_string_c823c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitSwissNameDictionaryMap(this: *mut Self) {
        (*this).swiss_name_dictionary_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_swiss_name_dictionary_map_311b0(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitSymbolMap(this: *mut Self) {
        (*this).symbol_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_symbol_map_ef026(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitSymbol_iterator_string(this: *mut Self) {
        (*this).Symbol_iterator_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Symbol_iterator_string_ef6c4(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitSymbol_match_all_string(this: *mut Self) {
        (*this).Symbol_match_all_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Symbol_match_all_string_7aa3d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitSymbol_replace_string(this: *mut Self) {
        (*this).Symbol_replace_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Symbol_replace_string_e00e9(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitSymbol_species_string(this: *mut Self) {
        (*this).Symbol_species_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Symbol_species_string_ca8ac(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitSymbol_split_string(this: *mut Self) {
        (*this).Symbol_split_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Symbol_split_string_2c46b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitSymbol_string(this: *mut Self) {
        (*this).Symbol_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Symbol_string_797b6(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitSyntaxError_string(this: *mut Self) {
        (*this).SyntaxError_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_SyntaxError_string_16524(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitSyntheticModuleMap(this: *mut Self) {
        (*this).synthetic_module_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_synthetic_module_map_005bd(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitT_string(this: *mut Self) {
        (*this).T_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_T_string_beb55(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitTdzHoleValue(this: *mut Self) {
        (*this).tdz_hole_value_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<TdzHole>(
                this,
                FactoryBase::<Factory>::internal_tdz_hole_value_5b974(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitTemplateObjectDescriptionMap(this: *mut Self) {
        (*this).template_object_description_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_template_object_description_map_9fbad(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            ),
        ));
    }

    pub unsafe fn InitTerminationException(this: *mut Self) {
        (*this).termination_exception_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<TerminationException>(
                this,
                FactoryBase::<Factory>::internal_termination_exception_f5fc8(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitTheHoleValue(this: *mut Self) {
        (*this).the_hole_value_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<TheHole>(
                this,
                FactoryBase::<Factory>::internal_the_hole_value_53af7(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitThinOneByteStringMap(this: *mut Self) {
        (*this).thin_one_byte_string_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_thin_one_byte_string_map_cb686(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitThinTwoByteStringMap(this: *mut Self) {
        (*this).thin_two_byte_string_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_thin_two_byte_string_map_cff2a(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitTransitionArrayMap(this: *mut Self) {
        (*this).transition_array_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_transition_array_map_9f3a2(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitTrueValue(this: *mut Self) {
        (*this).true_value_ = OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<True>(
            this,
            FactoryBase::<Factory>::internal_true_value_175bd(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitTrustedByteArrayMap(this: *mut Self) {
        (*this).trusted_byte_array_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_trusted_byte_array_map_e4edf(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitTrustedFixedArrayMap(this: *mut Self) {
        (*this).trusted_fixed_array_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_trusted_fixed_array_map_04249(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitTrustedForeignMap(this: *mut Self) {
        (*this).trusted_foreign_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_trusted_foreign_map_318df(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitTrustedWeakFixedArrayMap(this: *mut Self) {
        (*this).trusted_weak_fixed_array_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_trusted_weak_fixed_array_map_cb46a(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitTuple2Map(this: *mut Self) {
        (*this).tuple2_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_tuple2_map_fcb26(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitTurbofanBitsetTypeMap(this: *mut Self) {
        (*this).turbofan_bitset_type_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_turbofan_bitset_type_map_b1871(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitTurbofanHeapConstantTypeMap(this: *mut Self) {
        (*this).turbofan_heap_constant_type_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_turbofan_heap_constant_type_map_530b8(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            ),
        ));
    }

    pub unsafe fn InitTurbofanOtherNumberConstantTypeMap(this: *mut Self) {
        (*this).turbofan_other_number_constant_type_map_ =
            OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase::<Factory>::internal_turbofan_other_number_constant_type_map_17022(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn InitTurbofanRangeTypeMap(this: *mut Self) {
        (*this).turbofan_range_type_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_turbofan_range_type_map_83a13(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitTurbofanUnionTypeMap(this: *mut Self) {
        (*this).turbofan_union_type_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_turbofan_union_type_map_84bde(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitTurboshaftFloat64RangeTypeMap(this: *mut Self) {
        (*this).turboshaft_float64range_type_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_turboshaft_float64range_type_map_1345b(Isolate::factory(Self::isolate(
                this,
            ))
                as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn InitTurboshaftFloat64SetTypeMap(this: *mut Self) {
        (*this).turboshaft_float64set_type_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_turboshaft_float64set_type_map_d68e6(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            ),
        ));
    }

    pub unsafe fn InitTurboshaftWord32RangeTypeMap(this: *mut Self) {
        (*this).turboshaft_word32range_type_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_turboshaft_word32range_type_map_0d907(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            ),
        ));
    }

    pub unsafe fn InitTurboshaftWord32SetTypeMap(this: *mut Self) {
        (*this).turboshaft_word32set_type_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_turboshaft_word32set_type_map_f4525(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitTurboshaftWord64RangeTypeMap(this: *mut Self) {
        (*this).turboshaft_word64range_type_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_turboshaft_word64range_type_map_503a4(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            ),
        ));
    }

    pub unsafe fn InitTurboshaftWord64SetTypeMap(this: *mut Self) {
        (*this).turboshaft_word64set_type_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_turboshaft_word64set_type_map_e0b10(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitTwoPointerFillerMap(this: *mut Self) {
        (*this).two_pointer_filler_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_two_pointer_filler_map_47850(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitTypeError_string(this: *mut Self) {
        (*this).TypeError_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_TypeError_string_1767c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitTypedArrayLength_string(this: *mut Self) {
        (*this).TypedArrayLength_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_TypedArrayLength_string_33a26(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitURIError_string(this: *mut Self) {
        (*this).URIError_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_URIError_string_572fc(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitUTC_string(this: *mut Self) {
        (*this).UTC_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_UTC_string_e8e71(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitU_string(this: *mut Self) {
        (*this).U_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_U_string_5dfba(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitUint16Array_string(this: *mut Self) {
        (*this).Uint16Array_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Uint16Array_string_0e5c1(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitUint32Array_string(this: *mut Self) {
        (*this).Uint32Array_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Uint32Array_string_57e3a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitUint8Array_string(this: *mut Self) {
        (*this).Uint8Array_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Uint8Array_string_bf708(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitUint8ClampedArray_string(this: *mut Self) {
        (*this).Uint8ClampedArray_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Uint8ClampedArray_string_5ad84(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitUncachedExternalInternalizedOneByteStringMap(this: *mut Self) {
        (*this).uncached_external_internalized_one_byte_string_map_ =
            OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase::<Factory>::internal_uncached_external_internalized_one_byte_string_map_6e763(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn InitUncachedExternalInternalizedTwoByteStringMap(this: *mut Self) {
        (*this).uncached_external_internalized_two_byte_string_map_ =
            OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase::<Factory>::internal_uncached_external_internalized_two_byte_string_map_c05dd(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn InitUncachedExternalOneByteStringMap(this: *mut Self) {
        (*this).uncached_external_one_byte_string_map_ =
            OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase::<Factory>::internal_uncached_external_one_byte_string_map_59fbe(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn InitUncachedExternalTwoByteStringMap(this: *mut Self) {
        (*this).uncached_external_two_byte_string_map_ =
            OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase::<Factory>::internal_uncached_external_two_byte_string_map_c1dc8(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn InitUncompiledDataWithPreparseDataAndJobMap(this: *mut Self) {
        (*this).uncompiled_data_with_preparse_data_and_job_map_ =
            OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase::<Factory>::internal_uncompiled_data_with_preparse_data_and_job_map_2454b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn InitUncompiledDataWithPreparseDataMap(this: *mut Self) {
        (*this).uncompiled_data_with_preparse_data_map_ =
            OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase::<Factory>::internal_uncompiled_data_with_preparse_data_map_489e9(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn InitUncompiledDataWithoutPreparseDataMap(this: *mut Self) {
        (*this).uncompiled_data_without_preparse_data_map_ =
            OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase::<Factory>::internal_uncompiled_data_without_preparse_data_map_77ca3(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn InitUncompiledDataWithoutPreparseDataWithJobMap(this: *mut Self) {
        (*this).uncompiled_data_without_preparse_data_with_job_map_ =
            OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
                this,
                FactoryBase::<Factory>::internal_uncompiled_data_without_preparse_data_with_job_map_1a874(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn InitUndefinedContextCell(this: *mut Self) {
        (*this).undefined_context_cell_ =
            OptionalRef::<ContextCellRef>::new_ContextCellRef(MakeRefAssumeMemoryFence_ContextCell(
                this,
                FactoryBase::<Factory>::internal_undefined_context_cell_45a8d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitUndefinedMap(this: *mut Self) {
        (*this).undefined_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_undefined_map_84ac3(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitUndefinedNanValue(this: *mut Self) {
        (*this).undefined_nan_value_ =
            OptionalRef::<HeapNumberRef>::new_HeapNumberRef(MakeRefAssumeMemoryFence_HeapNumber(
                this,
                FactoryBase::<Factory>::internal_undefined_nan_value_37347(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitUndefinedValue(this: *mut Self) {
        (*this).undefined_value_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<Undefined>(
                this,
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitUninitializedHeapNumberMap(this: *mut Self) {
        (*this).uninitialized_heap_number_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_uninitialized_heap_number_map_236bb(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitUninitializedValue(this: *mut Self) {
        (*this).uninitialized_value_ =
            OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<UninitializedHole>(
                this,
                FactoryBase::<Factory>::internal_uninitialized_value_c9595(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn InitV_string(this: *mut Self) {
        (*this).V_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_V_string_13f03(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitW_string(this: *mut Self) {
        (*this).W_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_W_string_28e6a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitWasmCapiFunctionDataMap(this: *mut Self) {
        (*this).wasm_capi_function_data_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_wasm_capi_function_data_map_05f3c(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitWasmContinuationObjectMap(this: *mut Self) {
        (*this).wasm_continuation_object_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_wasm_continuation_object_map_0b04b(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitWasmDispatchTableForImportsMap(this: *mut Self) {
        (*this).wasm_dispatch_table_for_imports_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_wasm_dispatch_table_for_imports_map_e0668(Isolate::factory(Self::isolate(
                this,
            ))
                as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn InitWasmDispatchTableMap(this: *mut Self) {
        (*this).wasm_dispatch_table_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_wasm_dispatch_table_map_d8352(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitWasmExceptionTagMap(this: *mut Self) {
        (*this).wasm_exception_tag_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_wasm_exception_tag_map_4c45d(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitWasmExportedFunctionDataMap(this: *mut Self) {
        (*this).wasm_exported_function_data_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_wasm_exported_function_data_map_d103c(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            ),
        ));
    }

    pub unsafe fn InitWasmFastApiCallDataMap(this: *mut Self) {
        (*this).wasm_fast_api_call_data_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_wasm_fast_api_call_data_map_6f0de(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitWasmFuncRefMap(this: *mut Self) {
        (*this).wasm_func_ref_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_wasm_func_ref_map_eeb8e(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitWasmImportDataMap(this: *mut Self) {
        (*this).wasm_import_data_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_wasm_import_data_map_548c9(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitWasmInternalFunctionMap(this: *mut Self) {
        (*this).wasm_internal_function_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_wasm_internal_function_map_161bd(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitWasmNull(this: *mut Self) {
        (*this).wasm_null_ = OptionalRef::<HeapObjectRef>::new_HeapObjectRef(MakeRefAssumeMemoryFence_680::<WasmNull>(
            this,
            FactoryBase::<Factory>::internal_wasm_null_b62c8(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitWasmNullMap(this: *mut Self) {
        (*this).wasm_null_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_wasm_null_map_72af0(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitWasmResumeDataMap(this: *mut Self) {
        (*this).wasm_resume_data_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_wasm_resume_data_map_e4400(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitWasmStackObjectMap(this: *mut Self) {
        (*this).wasm_stack_object_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_wasm_stack_object_map_461d7(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitWasmStringViewIterMap(this: *mut Self) {
        (*this).wasm_string_view_iter_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_wasm_string_view_iter_map_ed326(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitWasmSuspenderObjectMap(this: *mut Self) {
        (*this).wasm_suspender_object_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_wasm_suspender_object_map_6f01e(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitWasmTrustedInstanceDataMap(this: *mut Self) {
        (*this).wasm_trusted_instance_data_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_wasm_trusted_instance_data_map_c2f4b(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            ),
        ));
    }

    pub unsafe fn InitWasmTypeInfoMap(this: *mut Self) {
        (*this).wasm_type_info_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_wasm_type_info_map_006e2(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitWeakArrayListMap(this: *mut Self) {
        (*this).weak_array_list_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_weak_array_list_map_2c39b(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitWeakCellMap(this: *mut Self) {
        (*this).weak_cell_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_weak_cell_map_bc5c5(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitWeakFixedArrayMap(this: *mut Self) {
        (*this).weak_fixed_array_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_weak_fixed_array_map_f38d9(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitWeakHomomorphicFixedArrayMap(this: *mut Self) {
        (*this).weak_homomorphic_fixed_array_map_ = OptionalRef::<MapRef>::new_MapRef(MakeRefAssumeMemoryFence_Map(
            this,
            FactoryBase::<Factory>::internal_weak_homomorphic_fixed_array_map_9759e(Isolate::factory(Self::isolate(
                this,
            ))
                as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn InitWeakMap_string(this: *mut Self) {
        (*this).WeakMap_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_WeakMap_string_a0855(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitWeakRef_string(this: *mut Self) {
        (*this).WeakRef_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_WeakRef_string_4ca72(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitWeakSet_string(this: *mut Self) {
        (*this).WeakSet_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_WeakSet_string_869ba(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitWebAssemblyException_string(this: *mut Self) {
        (*this).WebAssemblyException_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_WebAssemblyException_string_c1a40(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ),
        );
    }

    pub unsafe fn InitWebAssemblyModule_string(this: *mut Self) {
        (*this).WebAssemblyModule_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_WebAssemblyModule_string_76269(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitX_string(this: *mut Self) {
        (*this).X_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_X_string_22a0d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitY_string(this: *mut Self) {
        (*this).Y_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Y_string_69603(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitZ_string(this: *mut Self) {
        (*this).Z_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_Z_string_18003(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inita_string(this: *mut Self) {
        (*this).a_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_a_string_e7fb5(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initaccounting_string(this: *mut Self) {
        (*this).accounting_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_accounting_string_b2783(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initadd_string(this: *mut Self) {
        (*this).add_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_add_string_56ef9(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitadoptText_string(this: *mut Self) {
        (*this).adoptText_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_adoptText_string_b17e3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initalphabet_string(this: *mut Self) {
        (*this).alphabet_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_alphabet_string_11d1e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initalways_string(this: *mut Self) {
        (*this).always_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_always_string_57900(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initampersand_string(this: *mut Self) {
        (*this).ampersand_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ampersand_string_65a08(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initanonymous_string(this: *mut Self) {
        (*this).anonymous_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_anonymous_string_3dda5(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initapply_string(this: *mut Self) {
        (*this).apply_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_apply_string_395c1(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitapproximatelySign_string(this: *mut Self) {
        (*this).approximatelySign_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_approximatelySign_string_70d82(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initarguments_string(this: *mut Self) {
        (*this).arguments_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_arguments_string_77a9c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initarguments_to_string(this: *mut Self) {
        (*this).arguments_to_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_arguments_to_string_6fb22(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initarray_buffer_wasm_memory_symbol(this: *mut Self) {
        (*this).array_buffer_wasm_memory_symbol_ =
            OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
                this,
                FactoryBase::<Factory>::internal_array_buffer_wasm_memory_symbol_5cf2d(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn Initarray_to_string(this: *mut Self) {
        (*this).array_to_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_array_to_string_cb08d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initas_string(this: *mut Self) {
        (*this).as_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_as_string_cc12c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_ack_string(this: *mut Self) {
        (*this).ascii_ack_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_ack_string_14d6b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_bel_string(this: *mut Self) {
        (*this).ascii_bel_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_bel_string_843bd(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_bs_string(this: *mut Self) {
        (*this).ascii_bs_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_bs_string_ab6e1(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_can_string(this: *mut Self) {
        (*this).ascii_can_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_can_string_61918(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_cr_string(this: *mut Self) {
        (*this).ascii_cr_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_cr_string_bb265(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_dc1_string(this: *mut Self) {
        (*this).ascii_dc1_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_dc1_string_e3f79(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_dc2_string(this: *mut Self) {
        (*this).ascii_dc2_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_dc2_string_a9f40(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_dc3_string(this: *mut Self) {
        (*this).ascii_dc3_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_dc3_string_f6e6c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_dc4_string(this: *mut Self) {
        (*this).ascii_dc4_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_dc4_string_e57ff(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_del_string(this: *mut Self) {
        (*this).ascii_del_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_del_string_785eb(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_dle_string(this: *mut Self) {
        (*this).ascii_dle_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_dle_string_d0563(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_em_string(this: *mut Self) {
        (*this).ascii_em_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_em_string_08cd3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_enq_string(this: *mut Self) {
        (*this).ascii_enq_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_enq_string_4c91b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_eot_string(this: *mut Self) {
        (*this).ascii_eot_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_eot_string_1eb11(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_esc_string(this: *mut Self) {
        (*this).ascii_esc_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_esc_string_21c3e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_etb_string(this: *mut Self) {
        (*this).ascii_etb_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_etb_string_c2aa0(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_etx_string(this: *mut Self) {
        (*this).ascii_etx_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_etx_string_b7c03(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_ff_string(this: *mut Self) {
        (*this).ascii_ff_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_ff_string_28591(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_fs_string(this: *mut Self) {
        (*this).ascii_fs_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_fs_string_89714(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_gs_string(this: *mut Self) {
        (*this).ascii_gs_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_gs_string_df81b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_ht_string(this: *mut Self) {
        (*this).ascii_ht_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_ht_string_5ee4b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_lf_string(this: *mut Self) {
        (*this).ascii_lf_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_lf_string_38b84(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_nak_string(this: *mut Self) {
        (*this).ascii_nak_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_nak_string_5f014(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_nul_string(this: *mut Self) {
        (*this).ascii_nul_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_nul_string_041d6(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_rs_string(this: *mut Self) {
        (*this).ascii_rs_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_rs_string_8836b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_si_string(this: *mut Self) {
        (*this).ascii_si_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_si_string_60cf1(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_so_string(this: *mut Self) {
        (*this).ascii_so_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_so_string_eeffa(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_soh_string(this: *mut Self) {
        (*this).ascii_soh_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_soh_string_852ef(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_stx_string(this: *mut Self) {
        (*this).ascii_stx_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_stx_string_062ee(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_sub_string(this: *mut Self) {
        (*this).ascii_sub_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_sub_string_ad184(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_syn_string(this: *mut Self) {
        (*this).ascii_syn_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_syn_string_107ab(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_us_string(this: *mut Self) {
        (*this).ascii_us_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_us_string_1784c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initascii_vt_string(this: *mut Self) {
        (*this).ascii_vt_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ascii_vt_string_3f3aa(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initassert_string(this: *mut Self) {
        (*this).assert_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_assert_string_8a10f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initasterisk_string(this: *mut Self) {
        (*this).asterisk_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_asterisk_string_a3a42(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initasync_dispose_symbol(this: *mut Self) {
        (*this).async_dispose_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_async_dispose_symbol_1c5c8(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initasync_iterator_symbol(this: *mut Self) {
        (*this).async_iterator_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_async_iterator_symbol_2dd71(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initasync_string(this: *mut Self) {
        (*this).async_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_async_string_c34ca(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initat_sign_string(this: *mut Self) {
        (*this).at_sign_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_at_sign_string_1dcd1(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initauto_string(this: *mut Self) {
        (*this).auto_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_auto_string_dedf1(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initb_string(this: *mut Self) {
        (*this).b_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_b_string_90f7d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initbackslash_string(this: *mut Self) {
        (*this).backslash_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_backslash_string_ff766(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initbacktick_string(this: *mut Self) {
        (*this).backtick_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_backtick_string_e97cb(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitbaseName_string(this: *mut Self) {
        (*this).baseName_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_baseName_string_20b8c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initbigint_string(this: *mut Self) {
        (*this).bigint_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_bigint_string_b7610(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initbind_string(this: *mut Self) {
        (*this).bind_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_bind_string_6f433(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initblank_string(this: *mut Self) {
        (*this).blank_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_blank_string_17db2(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initboolean_string(this: *mut Self) {
        (*this).boolean_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_boolean_string_33210(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initboolean_to_string(this: *mut Self) {
        (*this).boolean_to_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_boolean_to_string_357ab(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initbound__string(this: *mut Self) {
        (*this).bound__string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_bound__string_5dccb(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitbreakType_string(this: *mut Self) {
        (*this).breakType_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_breakType_string_8b70a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initbuffer_string(this: *mut Self) {
        (*this).buffer_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_buffer_string_9c30f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initbyte_length_string(this: *mut Self) {
        (*this).byte_length_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_byte_length_string_a9b59(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initbyte_offset_string(this: *mut Self) {
        (*this).byte_offset_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_byte_offset_string_2a75f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initc_string(this: *mut Self) {
        (*this).c_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_c_string_a5e4a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitcalendarId_string(this: *mut Self) {
        (*this).calendarId_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_calendarId_string_e47e1(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitcalendarName_string(this: *mut Self) {
        (*this).calendarName_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_calendarName_string_7d624(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initcalendar_string(this: *mut Self) {
        (*this).calendar_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_calendar_string_5021e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initcalendars_string(this: *mut Self) {
        (*this).calendars_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_calendars_string_6c44b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initcall_site_info_symbol(this: *mut Self) {
        (*this).call_site_info_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initcallee_string(this: *mut Self) {
        (*this).callee_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_callee_string_0d67c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initcaller_string(this: *mut Self) {
        (*this).caller_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_caller_string_31640(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initcardinal_string(this: *mut Self) {
        (*this).cardinal_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_cardinal_string_7c3bb(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initcaret_string(this: *mut Self) {
        (*this).caret_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_caret_string_f46fa(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitcaseFirst_string(this: *mut Self) {
        (*this).caseFirst_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_caseFirst_string_6d28e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initcause_string(this: *mut Self) {
        (*this).cause_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_cause_string_76742(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initceil_string(this: *mut Self) {
        (*this).ceil_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ceil_string_75666(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initcharacter_string(this: *mut Self) {
        (*this).character_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_character_string_54e8f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initclass_fields_symbol(this: *mut Self) {
        (*this).class_fields_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_class_fields_symbol_0dead(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initclass_positions_symbol(this: *mut Self) {
        (*this).class_positions_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_class_positions_symbol_6dc81(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initclose_brace_string(this: *mut Self) {
        (*this).close_brace_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_close_brace_string_65f3f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initclose_bracket_string(this: *mut Self) {
        (*this).close_bracket_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_close_bracket_string_aee4a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initclose_parenthesis_string(this: *mut Self) {
        (*this).close_parenthesis_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_close_parenthesis_string_3ef18(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initcode_string(this: *mut Self) {
        (*this).code_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_code_string_03576(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initcollation_string(this: *mut Self) {
        (*this).collation_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_collation_string_98683(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initcollations_string(this: *mut Self) {
        (*this).collations_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_collations_string_ef90d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initcolon_string(this: *mut Self) {
        (*this).colon_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_colon_string_df115(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initcolumn_string(this: *mut Self) {
        (*this).column_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_column_string_be5c6(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initcomma_string(this: *mut Self) {
        (*this).comma_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_comma_string_51c85(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitcompactDisplay_string(this: *mut Self) {
        (*this).compactDisplay_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_compactDisplay_string_1f4ca(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initcompact_string(this: *mut Self) {
        (*this).compact_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_compact_string_8fa1e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initcompare_string(this: *mut Self) {
        (*this).compare_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_compare_string_7caa4(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initcomputed_string(this: *mut Self) {
        (*this).computed_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_computed_string_bc1be(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initconfigurable_string(this: *mut Self) {
        (*this).configurable_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_configurable_string_a048c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initconjunction_string(this: *mut Self) {
        (*this).conjunction_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_conjunction_string_d1fd7(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initconsole_string(this: *mut Self) {
        (*this).console_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_console_string_a5cce(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initconstrain_string(this: *mut Self) {
        (*this).constrain_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_constrain_string_d7f6c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initconstruct_string(this: *mut Self) {
        (*this).construct_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_construct_string_3d7fb(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initconstructor_string(this: *mut Self) {
        (*this).constructor_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_constructor_string_80644(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitcurrencyDisplay_string(this: *mut Self) {
        (*this).currencyDisplay_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_currencyDisplay_string_be617(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitcurrencySign_string(this: *mut Self) {
        (*this).currencySign_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_currencySign_string_484b1(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initcurrency_string(this: *mut Self) {
        (*this).currency_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_currency_string_438f5(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initcurrent_string(this: *mut Self) {
        (*this).current_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_current_string_8b412(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initd_string(this: *mut Self) {
        (*this).d_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_d_string_62227(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitdateAdd_string(this: *mut Self) {
        (*this).dateAdd_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dateAdd_string_3a9dc(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitdateFromFields_string(this: *mut Self) {
        (*this).dateFromFields_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dateFromFields_string_b6ea7(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitdateStyle_string(this: *mut Self) {
        (*this).dateStyle_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dateStyle_string_37316(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitdateTimeField_string(this: *mut Self) {
        (*this).dateTimeField_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dateTimeField_string_cd8c9(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitdateUntil_string(this: *mut Self) {
        (*this).dateUntil_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dateUntil_string_f0112(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdate_to_string(this: *mut Self) {
        (*this).date_to_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_date_to_string_0c2fd(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitdayOfWeek_string(this: *mut Self) {
        (*this).dayOfWeek_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dayOfWeek_string_07d4c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitdayOfYear_string(this: *mut Self) {
        (*this).dayOfYear_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dayOfYear_string_04ba6(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitdayPeriod_string(this: *mut Self) {
        (*this).dayPeriod_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dayPeriod_string_074bf(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initday_string(this: *mut Self) {
        (*this).day_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_day_string_54940(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitdaysDisplay_string(this: *mut Self) {
        (*this).daysDisplay_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_daysDisplay_string_e621d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitdaysInMonth_string(this: *mut Self) {
        (*this).daysInMonth_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_daysInMonth_string_de194(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitdaysInWeek_string(this: *mut Self) {
        (*this).daysInWeek_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_daysInWeek_string_db5bc(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitdaysInYear_string(this: *mut Self) {
        (*this).daysInYear_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_daysInYear_string_f27b9(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdays_string(this: *mut Self) {
        (*this).days_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_days_string_df867(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdecimal_string(this: *mut Self) {
        (*this).decimal_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_decimal_string_727dd(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdefault_string(this: *mut Self) {
        (*this).default_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_default_string_79294(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdefer_string(this: *mut Self) {
        (*this).defer_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_defer_string_b17dd(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitdefineProperty_string(this: *mut Self) {
        (*this).defineProperty_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_defineProperty_string_fbea1(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitdeleteProperty_string(this: *mut Self) {
        (*this).deleteProperty_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_deleteProperty_string_e0464(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdetached_string(this: *mut Self) {
        (*this).detached_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_detached_string_c57e4(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdetached_symbol(this: *mut Self) {
        (*this).detached_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_detached_symbol_92270(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initdialect_string(this: *mut Self) {
        (*this).dialect_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dialect_string_e58af(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdigital_string(this: *mut Self) {
        (*this).digital_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_digital_string_de6b4(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdirection_string(this: *mut Self) {
        (*this).direction_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_direction_string_d3c21(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdisambiguation_string(this: *mut Self) {
        (*this).disambiguation_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_disambiguation_string_18351(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdisjunction_string(this: *mut Self) {
        (*this).disjunction_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_disjunction_string_33cf5(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdispose_symbol(this: *mut Self) {
        (*this).dispose_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_dispose_symbol_1d9dd(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initdisposed_string(this: *mut Self) {
        (*this).disposed_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_disposed_string_4865c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdollar_string(this: *mut Self) {
        (*this).dollar_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dollar_string_af2da(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdone_string(this: *mut Self) {
        (*this).done_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_done_string_15b91(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitdotAll_string(this: *mut Self) {
        (*this).dotAll_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dotAll_string_85696(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdot_brand_string(this: *mut Self) {
        (*this).dot_brand_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dot_brand_string_34211(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdot_catch_string(this: *mut Self) {
        (*this).dot_catch_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dot_catch_string_f0500(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdot_default_string(this: *mut Self) {
        (*this).dot_default_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dot_default_string_0253c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdot_for_string(this: *mut Self) {
        (*this).dot_for_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dot_for_string_5bc70(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdot_generator_object_string(this: *mut Self) {
        (*this).dot_generator_object_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dot_generator_object_string_b33bb(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ),
        );
    }

    pub unsafe fn Initdot_home_object_string(this: *mut Self) {
        (*this).dot_home_object_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dot_home_object_string_ae9a2(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdot_new_target_string(this: *mut Self) {
        (*this).dot_new_target_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dot_new_target_string_ea579(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdot_repl_result_string(this: *mut Self) {
        (*this).dot_repl_result_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dot_repl_result_string_a487d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdot_result_string(this: *mut Self) {
        (*this).dot_result_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dot_result_string_a73f8(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdot_static_home_object_string(this: *mut Self) {
        (*this).dot_static_home_object_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dot_static_home_object_string_34e5a(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ),
        );
    }

    pub unsafe fn Initdot_string(this: *mut Self) {
        (*this).dot_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dot_string_fcc67(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdot_switch_tag_string(this: *mut Self) {
        (*this).dot_switch_tag_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dot_switch_tag_string_0c716(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdot_this_function_string(this: *mut Self) {
        (*this).dot_this_function_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_dot_this_function_string_d80dc(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initdouble_quotes_string(this: *mut Self) {
        (*this).double_quotes_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_double_quotes_string_7e388(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inite_string(this: *mut Self) {
        (*this).e_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_e_string_c71f5(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initeight_string(this: *mut Self) {
        (*this).eight_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_eight_string_2e52b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initelement_string(this: *mut Self) {
        (*this).element_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_element_string_0193b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initelements_transition_symbol(this: *mut Self) {
        (*this).elements_transition_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_elements_transition_symbol_eefed(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initempty_string(this: *mut Self) {
        (*this).empty_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitendRange_string(this: *mut Self) {
        (*this).endRange_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_endRange_string_e6bba(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initengineering_string(this: *mut Self) {
        (*this).engineering_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_engineering_string_00e32(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initenumerable_string(this: *mut Self) {
        (*this).enumerable_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_enumerable_string_7d458(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitepochMilliseconds_string(this: *mut Self) {
        (*this).epochMilliseconds_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_epochMilliseconds_string_783f6(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitepochNanoseconds_string(this: *mut Self) {
        (*this).epochNanoseconds_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_epochNanoseconds_string_22206(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initequals_string(this: *mut Self) {
        (*this).equals_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_equals_string_9d867(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn IniteraYear_string(this: *mut Self) {
        (*this).eraYear_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_eraYear_string_17ba0(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initera_string(this: *mut Self) {
        (*this).era_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_era_string_cc8dc(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initerror_end_pos_symbol(this: *mut Self) {
        (*this).error_end_pos_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_error_end_pos_symbol_f4b16(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initerror_message_symbol(this: *mut Self) {
        (*this).error_message_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_error_message_symbol_7e9aa(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initerror_script_symbol(this: *mut Self) {
        (*this).error_script_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_error_script_symbol_5c5ca(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initerror_stack_symbol(this: *mut Self) {
        (*this).error_stack_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_error_stack_symbol_b1c15(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initerror_start_pos_symbol(this: *mut Self) {
        (*this).error_start_pos_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_error_start_pos_symbol_1613e(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initerror_string(this: *mut Self) {
        (*this).error_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_error_string_08943(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initerror_to_string(this: *mut Self) {
        (*this).error_to_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_error_to_string_fd363(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initerrors_string(this: *mut Self) {
        (*this).errors_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_errors_string_d629d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initeval_string(this: *mut Self) {
        (*this).eval_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_eval_string_f7f3e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitexceptZero_string(this: *mut Self) {
        (*this).exceptZero_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_exceptZero_string_0502d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initexception_string(this: *mut Self) {
        (*this).exception_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_exception_string_a5fc8(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initexclamation_mark_string(this: *mut Self) {
        (*this).exclamation_mark_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_exclamation_mark_string_2d5aa(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initexec_string(this: *mut Self) {
        (*this).exec_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_exec_string_d5d45(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initexpand_string(this: *mut Self) {
        (*this).expand_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_expand_string_b88b4(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitexponentInteger_string(this: *mut Self) {
        (*this).exponentInteger_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_exponentInteger_string_7f338(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitexponentMinusSign_string(this: *mut Self) {
        (*this).exponentMinusSign_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_exponentMinusSign_string_b4725(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitexponentSeparator_string(this: *mut Self) {
        (*this).exponentSeparator_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_exponentSeparator_string_57939(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initf_string(this: *mut Self) {
        (*this).f_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_f_string_f1b75(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initfallback_string(this: *mut Self) {
        (*this).fallback_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_fallback_string_617fd(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initfalse_string(this: *mut Self) {
        (*this).false_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_false_string_6386e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initfields_string(this: *mut Self) {
        (*this).fields_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_fields_string_e9de5(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitfirstDayOfWeek_string(this: *mut Self) {
        (*this).firstDayOfWeek_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_firstDayOfWeek_string_8aacc(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitfirstDay_string(this: *mut Self) {
        (*this).firstDay_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_firstDay_string_ca691(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initfirst_string(this: *mut Self) {
        (*this).first_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_first_string_b6c94(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initfive_string(this: *mut Self) {
        (*this).five_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_five_string_d4039(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initflags_string(this: *mut Self) {
        (*this).flags_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_flags_string_815e3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initfloor_string(this: *mut Self) {
        (*this).floor_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_floor_string_a3a1c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitformatMatcher_string(this: *mut Self) {
        (*this).formatMatcher_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_formatMatcher_string_1c51d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initformat_string(this: *mut Self) {
        (*this).format_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_format_string_b5bcf(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initfour_string(this: *mut Self) {
        (*this).four_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_four_string_2f9d9(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initfraction_string(this: *mut Self) {
        (*this).fraction_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_fraction_string_3338f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitfractionalDigits_string(this: *mut Self) {
        (*this).fractionalDigits_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_fractionalDigits_string_70245(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitfractionalSecondDigits_string(this: *mut Self) {
        (*this).fractionalSecondDigits_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_fractionalSecondDigits_string_d6a1e(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ),
        );
    }

    pub unsafe fn InitfractionalSecond_string(this: *mut Self) {
        (*this).fractionalSecond_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_fractionalSecond_string_e347c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initfrom_string(this: *mut Self) {
        (*this).from_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_from_string_10300(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initfrozen_symbol(this: *mut Self) {
        (*this).frozen_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_frozen_symbol_15c70(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initfull_string(this: *mut Self) {
        (*this).full_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_full_string_56d97(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initfunction_native_code_string(this: *mut Self) {
        (*this).function_native_code_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_function_native_code_string_4ef1a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ),
        );
    }

    pub unsafe fn Initfunction_string(this: *mut Self) {
        (*this).function_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_function_string_db112(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initfunction_to_string(this: *mut Self) {
        (*this).function_to_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_function_to_string_3510c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initg_string(this: *mut Self) {
        (*this).g_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_g_string_720f5(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitgetOffsetNanosecondsFor_string(this: *mut Self) {
        (*this).getOffsetNanosecondsFor_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_getOffsetNanosecondsFor_string_75ba9(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ),
        );
    }

    pub unsafe fn InitgetOwnPropertyDescriptor_string(this: *mut Self) {
        (*this).getOwnPropertyDescriptor_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_getOwnPropertyDescriptor_string_20338(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ),
        );
    }

    pub unsafe fn InitgetPossibleInstantsFor_string(this: *mut Self) {
        (*this).getPossibleInstantsFor_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_getPossibleInstantsFor_string_ae4dd(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ),
        );
    }

    pub unsafe fn InitgetPrototypeOf_string(this: *mut Self) {
        (*this).getPrototypeOf_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_getPrototypeOf_string_7a467(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitgetTimeZoneTransition_string(this: *mut Self) {
        (*this).getTimeZoneTransition_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_getTimeZoneTransition_string_d3867(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ),
        );
    }

    pub unsafe fn Initget_space_string(this: *mut Self) {
        (*this).get_space_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_get_space_string_5a2d0(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initget_string(this: *mut Self) {
        (*this).get_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_get_string_1626c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitglobalThis_string(this: *mut Self) {
        (*this).globalThis_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_globalThis_string_776b8(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initglobal_string(this: *mut Self) {
        (*this).global_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_global_string_f544e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initgranularity_string(this: *mut Self) {
        (*this).granularity_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_granularity_string_e8529(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initgrapheme_string(this: *mut Self) {
        (*this).grapheme_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_grapheme_string_fd668(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initgreater_than_string(this: *mut Self) {
        (*this).greater_than_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_greater_than_string_670f4(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initgroup_string(this: *mut Self) {
        (*this).group_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_group_string_5b5e7(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initgroups_string(this: *mut Self) {
        (*this).groups_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_groups_string_a853d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initgrowable_string(this: *mut Self) {
        (*this).growable_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_growable_string_acf2b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inith11_string(this: *mut Self) {
        (*this).h11_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_h11_string_46b94(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inith12_string(this: *mut Self) {
        (*this).h12_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_h12_string_f20c4(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inith23_string(this: *mut Self) {
        (*this).h23_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_h23_string_1f92c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inith24_string(this: *mut Self) {
        (*this).h24_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_h24_string_78921(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inith_string(this: *mut Self) {
        (*this).h_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_h_string_5ef19(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InithalfCeil_string(this: *mut Self) {
        (*this).halfCeil_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_halfCeil_string_f08ef(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InithalfEven_string(this: *mut Self) {
        (*this).halfEven_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_halfEven_string_735b0(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InithalfExpand_string(this: *mut Self) {
        (*this).halfExpand_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_halfExpand_string_56f88(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InithalfFloor_string(this: *mut Self) {
        (*this).halfFloor_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_halfFloor_string_41292(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InithalfTrunc_string(this: *mut Self) {
        (*this).halfTrunc_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_halfTrunc_string_35295(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InithasIndices_string(this: *mut Self) {
        (*this).hasIndices_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_hasIndices_string_d623f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inithas_instance_symbol(this: *mut Self) {
        (*this).has_instance_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_has_instance_symbol_7e968(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Inithas_string(this: *mut Self) {
        (*this).has_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_has_string_46bde(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inithash_string(this: *mut Self) {
        (*this).hash_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_hash_string_94a7e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inithour12_string(this: *mut Self) {
        (*this).hour12_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_hour12_string_d3c1c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InithourCycle_string(this: *mut Self) {
        (*this).hourCycle_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_hourCycle_string_56e31(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InithourCycles_string(this: *mut Self) {
        (*this).hourCycles_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_hourCycles_string_0fc2e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inithour_string(this: *mut Self) {
        (*this).hour_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_hour_string_6be09(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InithoursDisplay_string(this: *mut Self) {
        (*this).hoursDisplay_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_hoursDisplay_string_81e4c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InithoursInDay_string(this: *mut Self) {
        (*this).hoursInDay_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_hoursInDay_string_29250(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inithours_string(this: *mut Self) {
        (*this).hours_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_hours_string_be513(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initi_string(this: *mut Self) {
        (*this).i_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_i_string_b574a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initid_string(this: *mut Self) {
        (*this).id_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_id_string_bb20c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initideo_string(this: *mut Self) {
        (*this).ideo_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ideo_string_9ea10(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitignoreCase_string(this: *mut Self) {
        (*this).ignoreCase_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ignoreCase_string_0165e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitignorePunctuation_string(this: *mut Self) {
        (*this).ignorePunctuation_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ignorePunctuation_string_832ba(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initillegal_access_string(this: *mut Self) {
        (*this).illegal_access_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_illegal_access_string_2a736(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initillegal_argument_string(this: *mut Self) {
        (*this).illegal_argument_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_illegal_argument_string_c6d68(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initimmutable_string(this: *mut Self) {
        (*this).immutable_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_immutable_string_8710c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitinLeapYear_string(this: *mut Self) {
        (*this).inLeapYear_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_inLeapYear_string_14f05(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initindex_string(this: *mut Self) {
        (*this).index_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_index_string_841b6(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initindices_string(this: *mut Self) {
        (*this).indices_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_indices_string_152b2(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initinfinity_string(this: *mut Self) {
        (*this).infinity_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_infinity_string_447c9(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initinput_string(this: *mut Self) {
        (*this).input_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_input_string_e9aa9(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initinstance_members_initializer_string(this: *mut Self) {
        (*this).instance_members_initializer_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_instance_members_initializer_string_0a292(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ),
        );
    }

    pub unsafe fn Initinteger_string(this: *mut Self) {
        (*this).integer_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_integer_string_911eb(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initinterpreter_trampoline_symbol(this: *mut Self) {
        (*this).interpreter_trampoline_symbol_ =
            OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
                this,
                FactoryBase::<Factory>::internal_interpreter_trampoline_symbol_0f875(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn Initintl_fallback_symbol(this: *mut Self) {
        (*this).intl_fallback_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_intl_fallback_symbol_4596a(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitisExtensible_string(this: *mut Self) {
        (*this).isExtensible_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_isExtensible_string_993ea(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitisWordLike_string(this: *mut Self) {
        (*this).isWordLike_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_isWordLike_string_403b3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initis_concat_spreadable_symbol(this: *mut Self) {
        (*this).is_concat_spreadable_symbol_ =
            OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
                this,
                FactoryBase::<Factory>::internal_is_concat_spreadable_symbol_0148b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn Initiso8601_string(this: *mut Self) {
        (*this).iso8601_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_iso8601_string_3b1fe(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitisoDay_string(this: *mut Self) {
        (*this).isoDay_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_isoDay_string_296fe(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitisoHour_string(this: *mut Self) {
        (*this).isoHour_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_isoHour_string_85a81(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitisoMicrosecond_string(this: *mut Self) {
        (*this).isoMicrosecond_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_isoMicrosecond_string_c84a0(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitisoMillisecond_string(this: *mut Self) {
        (*this).isoMillisecond_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_isoMillisecond_string_aabee(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitisoMinute_string(this: *mut Self) {
        (*this).isoMinute_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_isoMinute_string_12b3a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitisoMonth_string(this: *mut Self) {
        (*this).isoMonth_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_isoMonth_string_75d1d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitisoNanosecond_string(this: *mut Self) {
        (*this).isoNanosecond_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_isoNanosecond_string_8ca93(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitisoSecond_string(this: *mut Self) {
        (*this).isoSecond_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_isoSecond_string_1b9e5(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitisoYear_string(this: *mut Self) {
        (*this).isoYear_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_isoYear_string_34b1f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inititerator_symbol(this: *mut Self) {
        (*this).iterator_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_iterator_symbol_b0d00(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initj_string(this: *mut Self) {
        (*this).j_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_j_string_e3ca4(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitjsMemoryEstimate_string(this: *mut Self) {
        (*this).jsMemoryEstimate_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_jsMemoryEstimate_string_fa66e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitjsMemoryRange_string(this: *mut Self) {
        (*this).jsMemoryRange_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_jsMemoryRange_string_66d31(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initk_string(this: *mut Self) {
        (*this).k_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_k_string_2d64d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initkana_string(this: *mut Self) {
        (*this).kana_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_kana_string_af6d5(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initkeys_string(this: *mut Self) {
        (*this).keys_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_keys_string_dff93(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initl_string(this: *mut Self) {
        (*this).l_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_l_string_0cad1(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitlanguageDisplay_string(this: *mut Self) {
        (*this).languageDisplay_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_languageDisplay_string_f92fd(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlanguage_string(this: *mut Self) {
        (*this).language_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_language_string_08fbf(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitlargestUnit_string(this: *mut Self) {
        (*this).largestUnit_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_largestUnit_string_c4109(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitlastIndex_string(this: *mut Self) {
        (*this).lastIndex_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_lastIndex_string_c2485(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlast_chunk_handling_string(this: *mut Self) {
        (*this).last_chunk_handling_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_last_chunk_handling_string_cb7a6(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_80_string(this: *mut Self) {
        (*this).latin1_80_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_80_string_6e843(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_81_string(this: *mut Self) {
        (*this).latin1_81_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_81_string_70417(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_82_string(this: *mut Self) {
        (*this).latin1_82_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_82_string_18c69(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_83_string(this: *mut Self) {
        (*this).latin1_83_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_83_string_fa44b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_84_string(this: *mut Self) {
        (*this).latin1_84_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_84_string_e9d9d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_85_string(this: *mut Self) {
        (*this).latin1_85_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_85_string_5d0a1(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_86_string(this: *mut Self) {
        (*this).latin1_86_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_86_string_c6340(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_87_string(this: *mut Self) {
        (*this).latin1_87_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_87_string_b5d17(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_88_string(this: *mut Self) {
        (*this).latin1_88_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_88_string_b4b3e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_89_string(this: *mut Self) {
        (*this).latin1_89_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_89_string_6a4a9(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_8a_string(this: *mut Self) {
        (*this).latin1_8a_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_8a_string_502bd(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_8b_string(this: *mut Self) {
        (*this).latin1_8b_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_8b_string_6b30c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_8c_string(this: *mut Self) {
        (*this).latin1_8c_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_8c_string_2edb3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_8d_string(this: *mut Self) {
        (*this).latin1_8d_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_8d_string_18433(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_8e_string(this: *mut Self) {
        (*this).latin1_8e_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_8e_string_0ce8d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_8f_string(this: *mut Self) {
        (*this).latin1_8f_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_8f_string_fbbae(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_90_string(this: *mut Self) {
        (*this).latin1_90_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_90_string_393db(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_91_string(this: *mut Self) {
        (*this).latin1_91_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_91_string_c82f3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_92_string(this: *mut Self) {
        (*this).latin1_92_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_92_string_86255(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_93_string(this: *mut Self) {
        (*this).latin1_93_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_93_string_84a4f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_94_string(this: *mut Self) {
        (*this).latin1_94_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_94_string_c3dfe(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_95_string(this: *mut Self) {
        (*this).latin1_95_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_95_string_3d9cf(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_96_string(this: *mut Self) {
        (*this).latin1_96_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_96_string_fb4ab(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_97_string(this: *mut Self) {
        (*this).latin1_97_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_97_string_bc523(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_98_string(this: *mut Self) {
        (*this).latin1_98_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_98_string_ebff4(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_99_string(this: *mut Self) {
        (*this).latin1_99_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_99_string_60981(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_9a_string(this: *mut Self) {
        (*this).latin1_9a_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_9a_string_28583(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_9b_string(this: *mut Self) {
        (*this).latin1_9b_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_9b_string_4e0e8(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_9c_string(this: *mut Self) {
        (*this).latin1_9c_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_9c_string_932ef(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_9d_string(this: *mut Self) {
        (*this).latin1_9d_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_9d_string_33cfe(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_9e_string(this: *mut Self) {
        (*this).latin1_9e_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_9e_string_9b2e1(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_9f_string(this: *mut Self) {
        (*this).latin1_9f_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_9f_string_c3b2c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_a0_string(this: *mut Self) {
        (*this).latin1_a0_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_a0_string_38a9a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_a1_string(this: *mut Self) {
        (*this).latin1_a1_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_a1_string_cb6f4(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_a2_string(this: *mut Self) {
        (*this).latin1_a2_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_a2_string_dd3f2(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_a3_string(this: *mut Self) {
        (*this).latin1_a3_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_a3_string_1f62c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_a4_string(this: *mut Self) {
        (*this).latin1_a4_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_a4_string_07fcb(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_a5_string(this: *mut Self) {
        (*this).latin1_a5_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_a5_string_56298(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_a6_string(this: *mut Self) {
        (*this).latin1_a6_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_a6_string_1e143(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_a7_string(this: *mut Self) {
        (*this).latin1_a7_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_a7_string_9d060(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_a8_string(this: *mut Self) {
        (*this).latin1_a8_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_a8_string_73973(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_a9_string(this: *mut Self) {
        (*this).latin1_a9_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_a9_string_63963(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_aa_string(this: *mut Self) {
        (*this).latin1_aa_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_aa_string_2f020(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_ab_string(this: *mut Self) {
        (*this).latin1_ab_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_ab_string_4f536(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_ac_string(this: *mut Self) {
        (*this).latin1_ac_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_ac_string_5bc43(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_ad_string(this: *mut Self) {
        (*this).latin1_ad_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_ad_string_33458(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_ae_string(this: *mut Self) {
        (*this).latin1_ae_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_ae_string_2600e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_af_string(this: *mut Self) {
        (*this).latin1_af_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_af_string_0f110(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_b0_string(this: *mut Self) {
        (*this).latin1_b0_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_b0_string_3cdee(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_b1_string(this: *mut Self) {
        (*this).latin1_b1_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_b1_string_37c9b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_b2_string(this: *mut Self) {
        (*this).latin1_b2_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_b2_string_d18c3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_b3_string(this: *mut Self) {
        (*this).latin1_b3_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_b3_string_3fa10(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_b4_string(this: *mut Self) {
        (*this).latin1_b4_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_b4_string_fe265(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_b5_string(this: *mut Self) {
        (*this).latin1_b5_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_b5_string_ae50a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_b6_string(this: *mut Self) {
        (*this).latin1_b6_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_b6_string_e8e8c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_b7_string(this: *mut Self) {
        (*this).latin1_b7_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_b7_string_605c0(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_b8_string(this: *mut Self) {
        (*this).latin1_b8_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_b8_string_0c43b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_b9_string(this: *mut Self) {
        (*this).latin1_b9_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_b9_string_f1f93(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_ba_string(this: *mut Self) {
        (*this).latin1_ba_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_ba_string_41d73(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_bb_string(this: *mut Self) {
        (*this).latin1_bb_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_bb_string_cda83(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_bc_string(this: *mut Self) {
        (*this).latin1_bc_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_bc_string_f9a3f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_bd_string(this: *mut Self) {
        (*this).latin1_bd_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_bd_string_dfd96(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_be_string(this: *mut Self) {
        (*this).latin1_be_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_be_string_6c95c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_bf_string(this: *mut Self) {
        (*this).latin1_bf_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_bf_string_61818(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_c0_string(this: *mut Self) {
        (*this).latin1_c0_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_c0_string_6d46c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_c1_string(this: *mut Self) {
        (*this).latin1_c1_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_c1_string_228ee(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_c2_string(this: *mut Self) {
        (*this).latin1_c2_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_c2_string_14773(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_c3_string(this: *mut Self) {
        (*this).latin1_c3_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_c3_string_9a41e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_c4_string(this: *mut Self) {
        (*this).latin1_c4_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_c4_string_02621(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_c5_string(this: *mut Self) {
        (*this).latin1_c5_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_c5_string_955af(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_c6_string(this: *mut Self) {
        (*this).latin1_c6_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_c6_string_41ce0(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_c7_string(this: *mut Self) {
        (*this).latin1_c7_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_c7_string_e05bf(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_c8_string(this: *mut Self) {
        (*this).latin1_c8_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_c8_string_3c5ad(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_c9_string(this: *mut Self) {
        (*this).latin1_c9_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_c9_string_e3926(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_ca_string(this: *mut Self) {
        (*this).latin1_ca_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_ca_string_a4123(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_cb_string(this: *mut Self) {
        (*this).latin1_cb_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_cb_string_112c1(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_cc_string(this: *mut Self) {
        (*this).latin1_cc_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_cc_string_ef962(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_cd_string(this: *mut Self) {
        (*this).latin1_cd_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_cd_string_0dcd3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_ce_string(this: *mut Self) {
        (*this).latin1_ce_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_ce_string_67e38(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_cf_string(this: *mut Self) {
        (*this).latin1_cf_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_cf_string_e560b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_d0_string(this: *mut Self) {
        (*this).latin1_d0_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_d0_string_72d01(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_d1_string(this: *mut Self) {
        (*this).latin1_d1_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_d1_string_2ab09(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_d2_string(this: *mut Self) {
        (*this).latin1_d2_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_d2_string_ebef3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_d3_string(this: *mut Self) {
        (*this).latin1_d3_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_d3_string_9fa9d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_d4_string(this: *mut Self) {
        (*this).latin1_d4_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_d4_string_0b448(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_d5_string(this: *mut Self) {
        (*this).latin1_d5_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_d5_string_35004(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_d6_string(this: *mut Self) {
        (*this).latin1_d6_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_d6_string_6bc91(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_d7_string(this: *mut Self) {
        (*this).latin1_d7_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_d7_string_cd9f5(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_d8_string(this: *mut Self) {
        (*this).latin1_d8_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_d8_string_9c82b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_d9_string(this: *mut Self) {
        (*this).latin1_d9_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_d9_string_49d2a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_da_string(this: *mut Self) {
        (*this).latin1_da_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_da_string_b3a3a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_db_string(this: *mut Self) {
        (*this).latin1_db_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_db_string_82f6c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_dc_string(this: *mut Self) {
        (*this).latin1_dc_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_dc_string_295d2(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_dd_string(this: *mut Self) {
        (*this).latin1_dd_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_dd_string_1108e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_de_string(this: *mut Self) {
        (*this).latin1_de_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_de_string_7e7c3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_df_string(this: *mut Self) {
        (*this).latin1_df_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_df_string_cb296(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_e0_string(this: *mut Self) {
        (*this).latin1_e0_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_e0_string_c6d65(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_e1_string(this: *mut Self) {
        (*this).latin1_e1_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_e1_string_33619(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_e2_string(this: *mut Self) {
        (*this).latin1_e2_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_e2_string_aec66(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_e3_string(this: *mut Self) {
        (*this).latin1_e3_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_e3_string_04aa2(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_e4_string(this: *mut Self) {
        (*this).latin1_e4_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_e4_string_a3bb3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_e5_string(this: *mut Self) {
        (*this).latin1_e5_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_e5_string_1a465(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_e6_string(this: *mut Self) {
        (*this).latin1_e6_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_e6_string_c9d78(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_e7_string(this: *mut Self) {
        (*this).latin1_e7_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_e7_string_f2b15(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_e8_string(this: *mut Self) {
        (*this).latin1_e8_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_e8_string_1b7df(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_e9_string(this: *mut Self) {
        (*this).latin1_e9_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_e9_string_7769f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_ea_string(this: *mut Self) {
        (*this).latin1_ea_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_ea_string_ae4fa(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_eb_string(this: *mut Self) {
        (*this).latin1_eb_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_eb_string_90fb5(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_ec_string(this: *mut Self) {
        (*this).latin1_ec_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_ec_string_5d9c7(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_ed_string(this: *mut Self) {
        (*this).latin1_ed_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_ed_string_288b5(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_ee_string(this: *mut Self) {
        (*this).latin1_ee_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_ee_string_7a5f2(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_ef_string(this: *mut Self) {
        (*this).latin1_ef_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_ef_string_7efc3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_f0_string(this: *mut Self) {
        (*this).latin1_f0_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_f0_string_8b573(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_f1_string(this: *mut Self) {
        (*this).latin1_f1_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_f1_string_698bd(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_f2_string(this: *mut Self) {
        (*this).latin1_f2_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_f2_string_d0f64(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_f3_string(this: *mut Self) {
        (*this).latin1_f3_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_f3_string_d3ab3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_f4_string(this: *mut Self) {
        (*this).latin1_f4_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_f4_string_614f5(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_f5_string(this: *mut Self) {
        (*this).latin1_f5_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_f5_string_e22dd(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_f6_string(this: *mut Self) {
        (*this).latin1_f6_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_f6_string_59baf(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_f7_string(this: *mut Self) {
        (*this).latin1_f7_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_f7_string_66a88(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_f8_string(this: *mut Self) {
        (*this).latin1_f8_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_f8_string_f9c22(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_f9_string(this: *mut Self) {
        (*this).latin1_f9_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_f9_string_da755(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_fa_string(this: *mut Self) {
        (*this).latin1_fa_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_fa_string_7eb94(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_fb_string(this: *mut Self) {
        (*this).latin1_fb_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_fb_string_b93d8(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_fc_string(this: *mut Self) {
        (*this).latin1_fc_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_fc_string_897b6(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_fd_string(this: *mut Self) {
        (*this).latin1_fd_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_fd_string_77340(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_fe_string(this: *mut Self) {
        (*this).latin1_fe_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_fe_string_c1105(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlatin1_ff_string(this: *mut Self) {
        (*this).latin1_ff_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_latin1_ff_string_ee168(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlength_string(this: *mut Self) {
        (*this).length_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_length_string_e82f3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitlessPrecision_string(this: *mut Self) {
        (*this).lessPrecision_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_lessPrecision_string_2f1bd(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initless_than_string(this: *mut Self) {
        (*this).less_than_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_less_than_string_86738(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlet_string(this: *mut Self) {
        (*this).let_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_let_string_f0b18(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initletter_string(this: *mut Self) {
        (*this).letter_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_letter_string_54e8f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initline_string(this: *mut Self) {
        (*this).line_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_line_string_952cb(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlinear_string(this: *mut Self) {
        (*this).linear_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_linear_string_181d1(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlist_string(this: *mut Self) {
        (*this).list_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_list_string_b92b3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initliteral_string(this: *mut Self) {
        (*this).literal_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_literal_string_b2953(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitlocaleMatcher_string(this: *mut Self) {
        (*this).localeMatcher_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_localeMatcher_string_1d40f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlocale_string(this: *mut Self) {
        (*this).locale_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_locale_string_a0be2(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlong_string(this: *mut Self) {
        (*this).long_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_long_string_3756f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initloose_string(this: *mut Self) {
        (*this).loose_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_loose_string_98a67(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initlower_string(this: *mut Self) {
        (*this).lower_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_lower_string_36195(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initltr_string(this: *mut Self) {
        (*this).ltr_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ltr_string_64457(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initm_string(this: *mut Self) {
        (*this).m_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_m_string_667e0(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initmatch_all_symbol(this: *mut Self) {
        (*this).match_all_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_match_all_symbol_56dbd(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initmatch_symbol(this: *mut Self) {
        (*this).match_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_match_symbol_2f430(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initmax_byte_length_string(this: *mut Self) {
        (*this).max_byte_length_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_max_byte_length_string_1ddc4(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitmaximumFractionDigits_string(this: *mut Self) {
        (*this).maximumFractionDigits_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_maximumFractionDigits_string_1a20c(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ),
        );
    }

    pub unsafe fn InitmaximumSignificantDigits_string(this: *mut Self) {
        (*this).maximumSignificantDigits_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_maximumSignificantDigits_string_3bb93(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ),
        );
    }

    pub unsafe fn Initmedium_string(this: *mut Self) {
        (*this).medium_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_medium_string_24834(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initmega_dom_symbol(this: *mut Self) {
        (*this).mega_dom_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_mega_dom_symbol_04395(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initmegamorphic_symbol(this: *mut Self) {
        (*this).megamorphic_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_megamorphic_symbol_7fd30(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitmergeFields_string(this: *mut Self) {
        (*this).mergeFields_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_mergeFields_string_ca072(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initmessage_string(this: *mut Self) {
        (*this).message_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_message_string_ed18c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initmeta_string(this: *mut Self) {
        (*this).meta_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_meta_string_76010(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initmicrosecond_string(this: *mut Self) {
        (*this).microsecond_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_microsecond_string_15577(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitmicrosecondsDisplay_string(this: *mut Self) {
        (*this).microsecondsDisplay_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_microsecondsDisplay_string_164ec(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ),
        );
    }

    pub unsafe fn Initmicroseconds_string(this: *mut Self) {
        (*this).microseconds_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_microseconds_string_d94e2(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initmillisecond_string(this: *mut Self) {
        (*this).millisecond_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_millisecond_string_c8b1f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitmillisecondsDisplay_string(this: *mut Self) {
        (*this).millisecondsDisplay_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_millisecondsDisplay_string_890cb(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ),
        );
    }

    pub unsafe fn Initmilliseconds_string(this: *mut Self) {
        (*this).milliseconds_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_milliseconds_string_ad944(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initmin2_string(this: *mut Self) {
        (*this).min2_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_min2_string_57610(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitminimalDays_string(this: *mut Self) {
        (*this).minimalDays_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_minimalDays_string_58225(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitminimumFractionDigits_string(this: *mut Self) {
        (*this).minimumFractionDigits_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_minimumFractionDigits_string_17217(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ),
        );
    }

    pub unsafe fn InitminimumIntegerDigits_string(this: *mut Self) {
        (*this).minimumIntegerDigits_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_minimumIntegerDigits_string_77b8c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ),
        );
    }

    pub unsafe fn InitminimumSignificantDigits_string(this: *mut Self) {
        (*this).minimumSignificantDigits_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_minimumSignificantDigits_string_a9bf0(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ),
        );
    }

    pub unsafe fn InitminusSign_string(this: *mut Self) {
        (*this).minusSign_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_minusSign_string_165bb(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initminus_0(this: *mut Self) {
        (*this).minus_0_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_minus_0_d60c1(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initminus_Infinity_string(this: *mut Self) {
        (*this).minus_Infinity_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_minus_Infinity_string_39979(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initminus_string(this: *mut Self) {
        (*this).minus_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_minus_string_0a48f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initminute_string(this: *mut Self) {
        (*this).minute_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_minute_string_4bf42(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitminutesDisplay_string(this: *mut Self) {
        (*this).minutesDisplay_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_minutesDisplay_string_3b6bc(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initminutes_string(this: *mut Self) {
        (*this).minutes_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_minutes_string_76c04(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitmonthCode_string(this: *mut Self) {
        (*this).monthCode_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_monthCode_string_a8c1a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitmonthDayFromFields_string(this: *mut Self) {
        (*this).monthDayFromFields_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_monthDayFromFields_string_bf26b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initmonth_string(this: *mut Self) {
        (*this).month_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_month_string_0cbf7(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitmonthsDisplay_string(this: *mut Self) {
        (*this).monthsDisplay_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_monthsDisplay_string_04c17(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitmonthsInYear_string(this: *mut Self) {
        (*this).monthsInYear_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_monthsInYear_string_40b41(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initmonths_string(this: *mut Self) {
        (*this).months_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_months_string_69e10(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitmorePrecision_string(this: *mut Self) {
        (*this).morePrecision_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_morePrecision_string_9a79e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initmultiline_string(this: *mut Self) {
        (*this).multiline_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_multiline_string_0be1e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initn_string(this: *mut Self) {
        (*this).n_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_n_string_a76dc(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initname_string(this: *mut Self) {
        (*this).name_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_name_string_1aaa9(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initnan_string(this: *mut Self) {
        (*this).nan_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_nan_string_8dfe1(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initnanosecond_string(this: *mut Self) {
        (*this).nanosecond_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_nanosecond_string_65a72(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitnanosecondsDisplay_string(this: *mut Self) {
        (*this).nanosecondsDisplay_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_nanosecondsDisplay_string_727c7(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initnanoseconds_string(this: *mut Self) {
        (*this).nanoseconds_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_nanoseconds_string_a0ec9(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitnarrowSymbol_string(this: *mut Self) {
        (*this).narrowSymbol_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_narrowSymbol_string_b3d3c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initnarrow_string(this: *mut Self) {
        (*this).narrow_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_narrow_string_dcee5(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initnative_context_index_symbol(this: *mut Self) {
        (*this).native_context_index_symbol_ =
            OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
                this,
                FactoryBase::<Factory>::internal_native_context_index_symbol_23346(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn Initnative_string(this: *mut Self) {
        (*this).native_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_native_string_73bbe(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initnegative_string(this: *mut Self) {
        (*this).negative_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_negative_string_3498d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initnever_string(this: *mut Self) {
        (*this).never_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_never_string_4bad4(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initnext_string(this: *mut Self) {
        (*this).next_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_next_string_57aa9(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initnine_string(this: *mut Self) {
        (*this).nine_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_nine_string_817ac(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initnone_string(this: *mut Self) {
        (*this).none_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_none_string_ffb67(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initnonextensible_symbol(this: *mut Self) {
        (*this).nonextensible_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_nonextensible_symbol_86afb(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initnormal_string(this: *mut Self) {
        (*this).normal_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_normal_string_f6e74(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initnot_equal_string(this: *mut Self) {
        (*this).not_equal_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_not_equal_string_30f45(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initnot_mapped_symbol(this: *mut Self) {
        (*this).not_mapped_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_not_mapped_symbol_21577(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initnotation_string(this: *mut Self) {
        (*this).notation_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_notation_string_43281(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initnull_string(this: *mut Self) {
        (*this).null_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_null_string_26a5c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initnull_to_string(this: *mut Self) {
        (*this).null_to_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_null_to_string_fa274(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initnumber_string(this: *mut Self) {
        (*this).number_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_number_string_71e69(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initnumber_to_string(this: *mut Self) {
        (*this).number_to_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_number_to_string_da110(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitnumberingSystem_string(this: *mut Self) {
        (*this).numberingSystem_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_numberingSystem_string_b1c4d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitnumberingSystems_string(this: *mut Self) {
        (*this).numberingSystems_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_numberingSystems_string_5d2c4(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initnumeric_string(this: *mut Self) {
        (*this).numeric_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_numeric_string_fa658(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inito_string(this: *mut Self) {
        (*this).o_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_o_string_9629e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initobject_string(this: *mut Self) {
        (*this).object_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_object_string_4e092(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initobject_to_string(this: *mut Self) {
        (*this).object_to_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_object_to_string_8d34a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitoffsetNanoseconds_string(this: *mut Self) {
        (*this).offsetNanoseconds_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_offsetNanoseconds_string_db35b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initoffset_string(this: *mut Self) {
        (*this).offset_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_offset_string_8084e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initok_string(this: *mut Self) {
        (*this).ok_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ok_string_79ff6(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initone_string(this: *mut Self) {
        (*this).one_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_one_string_4ef42(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initopen_brace_string(this: *mut Self) {
        (*this).open_brace_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_open_brace_string_f7462(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initopen_bracket_string(this: *mut Self) {
        (*this).open_bracket_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_open_bracket_string_93e33(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initopen_parenthesis_string(this: *mut Self) {
        (*this).open_parenthesis_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_open_parenthesis_string_09511(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initordinal_string(this: *mut Self) {
        (*this).ordinal_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ordinal_string_05f36(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initother_string(this: *mut Self) {
        (*this).other_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_other_string_a5fa3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initoverflow_string(this: *mut Self) {
        (*this).overflow_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_overflow_string_55345(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitownKeys_string(this: *mut Self) {
        (*this).ownKeys_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_ownKeys_string_8202b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initp_string(this: *mut Self) {
        (*this).p_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_p_string_7a9de(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitpercentSign_string(this: *mut Self) {
        (*this).percentSign_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_percentSign_string_f56cb(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initpercent_sign_string(this: *mut Self) {
        (*this).percent_sign_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_percent_sign_string_3164e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initpercent_string(this: *mut Self) {
        (*this).percent_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_percent_string_60eea(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initpipe_string(this: *mut Self) {
        (*this).pipe_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_pipe_string_84b52(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitplainDate_string(this: *mut Self) {
        (*this).plainDate_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_plainDate_string_70414(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitplainTime_string(this: *mut Self) {
        (*this).plainTime_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_plainTime_string_e74bb(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitplusSign_string(this: *mut Self) {
        (*this).plusSign_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_plusSign_string_3daaa(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initplus_string(this: *mut Self) {
        (*this).plus_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_plus_string_6c6ad(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initposition_string(this: *mut Self) {
        (*this).position_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_position_string_afb88(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitpreventExtensions_string(this: *mut Self) {
        (*this).preventExtensions_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_preventExtensions_string_520df(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initprivate_constructor_string(this: *mut Self) {
        (*this).private_constructor_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_private_constructor_string_6da2d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ),
        );
    }

    pub unsafe fn Initpromise_awaited_by_symbol(this: *mut Self) {
        (*this).promise_awaited_by_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_promise_awaited_by_symbol_16c22(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initpromise_debug_message_symbol(this: *mut Self) {
        (*this).promise_debug_message_symbol_ =
            OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
                this,
                FactoryBase::<Factory>::internal_promise_debug_message_symbol_e0c70(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn Initpromise_forwarding_handler_symbol(this: *mut Self) {
        (*this).promise_forwarding_handler_symbol_ =
            OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
                this,
                FactoryBase::<Factory>::internal_promise_forwarding_handler_symbol_3ab2a(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn Initpromise_handled_by_symbol(this: *mut Self) {
        (*this).promise_handled_by_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_promise_handled_by_symbol_0eee2(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initpromise_string(this: *mut Self) {
        (*this).promise_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_promise_string_96aea(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initproto_string(this: *mut Self) {
        (*this).proto_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_proto_string_4fbf2(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initprototype_string(this: *mut Self) {
        (*this).prototype_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_prototype_string_dca74(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initproxy_string(this: *mut Self) {
        (*this).proxy_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_proxy_string_9e5cd(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initq_string(this: *mut Self) {
        (*this).q_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_q_string_07a05(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initquarter_string(this: *mut Self) {
        (*this).quarter_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_quarter_string_2cbfc(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initquery_colon_string(this: *mut Self) {
        (*this).query_colon_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_query_colon_string_97e00(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initquestion_mark_string(this: *mut Self) {
        (*this).question_mark_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_question_mark_string_7f689(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initr_string(this: *mut Self) {
        (*this).r_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_r_string_a22c9(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initraw_json_string(this: *mut Self) {
        (*this).raw_json_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_raw_json_string_6f3d8(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initraw_string(this: *mut Self) {
        (*this).raw_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_raw_string_df318(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initread_string(this: *mut Self) {
        (*this).read_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_read_string_726c4(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initregexp_result_regexp_input_symbol(this: *mut Self) {
        (*this).regexp_result_regexp_input_symbol_ =
            OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
                this,
                FactoryBase::<Factory>::internal_regexp_result_regexp_input_symbol_0151d(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn Initregexp_result_regexp_last_index_symbol(this: *mut Self) {
        (*this).regexp_result_regexp_last_index_symbol_ =
            OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
                this,
                FactoryBase::<Factory>::internal_regexp_result_regexp_last_index_symbol_f0479(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn Initregexp_to_string(this: *mut Self) {
        (*this).regexp_to_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_regexp_to_string_9fce1(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initregion_string(this: *mut Self) {
        (*this).region_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_region_string_d445c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initreject_string(this: *mut Self) {
        (*this).reject_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_reject_string_e55ae(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitrelatedYear_string(this: *mut Self) {
        (*this).relatedYear_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_relatedYear_string_804db(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitrelativeTo_string(this: *mut Self) {
        (*this).relativeTo_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_relativeTo_string_13f1d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initreplace_symbol(this: *mut Self) {
        (*this).replace_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_replace_symbol_86ad2(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initresizable_string(this: *mut Self) {
        (*this).resizable_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_resizable_string_b4c26(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initresolve_string(this: *mut Self) {
        (*this).resolve_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_resolve_string_31170(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initreturn_string(this: *mut Self) {
        (*this).return_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_return_string_2a925(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initrevoke_string(this: *mut Self) {
        (*this).revoke_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_revoke_string_0dc99(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitroundingIncrement_string(this: *mut Self) {
        (*this).roundingIncrement_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_roundingIncrement_string_07407(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitroundingMode_string(this: *mut Self) {
        (*this).roundingMode_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_roundingMode_string_e1a70(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitroundingPriority_string(this: *mut Self) {
        (*this).roundingPriority_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_roundingPriority_string_917c2(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initrtl_string(this: *mut Self) {
        (*this).rtl_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_rtl_string_bbb2b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inits_string(this: *mut Self) {
        (*this).s_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_s_string_5c125(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initscientific_string(this: *mut Self) {
        (*this).scientific_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_scientific_string_278f5(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initscript_string(this: *mut Self) {
        (*this).script_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_script_string_09231(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initsealed_symbol(this: *mut Self) {
        (*this).sealed_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_sealed_symbol_699b0(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initsearch_symbol(this: *mut Self) {
        (*this).search_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_search_symbol_1cf57(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initsecond_string(this: *mut Self) {
        (*this).second_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_second_string_a125c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitsecondsDisplay_string(this: *mut Self) {
        (*this).secondsDisplay_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_secondsDisplay_string_437b8(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initseconds_string(this: *mut Self) {
        (*this).seconds_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_seconds_string_f6e82(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initsegment_string(this: *mut Self) {
        (*this).segment_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_segment_string_00eab(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initsemicolon_string(this: *mut Self) {
        (*this).semicolon_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_semicolon_string_258ed(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initsensitivity_string(this: *mut Self) {
        (*this).sensitivity_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_sensitivity_string_825f1(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initsentence_string(this: *mut Self) {
        (*this).sentence_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_sentence_string_8b8f2(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initsep_string(this: *mut Self) {
        (*this).sep_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_sep_string_042b3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitsetPrototypeOf_string(this: *mut Self) {
        (*this).setPrototypeOf_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_setPrototypeOf_string_c94f9(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initset_space_string(this: *mut Self) {
        (*this).set_space_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_set_space_string_02701(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initset_string(this: *mut Self) {
        (*this).set_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_set_string_62e8c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initseven_string(this: *mut Self) {
        (*this).seven_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_seven_string_a2962(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initshared_string(this: *mut Self) {
        (*this).shared_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_shared_string_aab38(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initshort_string(this: *mut Self) {
        (*this).short_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_short_string_8b845(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitsignDisplay_string(this: *mut Self) {
        (*this).signDisplay_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_signDisplay_string_5569a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initsign_string(this: *mut Self) {
        (*this).sign_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_sign_string_9e086(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initsingle_quote_string(this: *mut Self) {
        (*this).single_quote_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_single_quote_string_64033(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initsix_string(this: *mut Self) {
        (*this).six_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_six_string_c33ae(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initsize_string(this: *mut Self) {
        (*this).size_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_size_string_f6fe5(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initslash_string(this: *mut Self) {
        (*this).slash_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_slash_string_de840(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitsmallestUnit_string(this: *mut Self) {
        (*this).smallestUnit_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_smallestUnit_string_65b2e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitsourceText_string(this: *mut Self) {
        (*this).sourceText_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_sourceText_string_10a13(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initsource_string(this: *mut Self) {
        (*this).source_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_source_string_897fb(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initspace_string(this: *mut Self) {
        (*this).space_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_space_string_5ec71(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initspecies_symbol(this: *mut Self) {
        (*this).species_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_species_symbol_4b425(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initsplit_symbol(this: *mut Self) {
        (*this).split_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_split_symbol_ba870(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitstackTraceLimit_string(this: *mut Self) {
        (*this).stackTraceLimit_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_stackTraceLimit_string_bc1f9(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initstack_string(this: *mut Self) {
        (*this).stack_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_stack_string_9ad1f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initstandard_string(this: *mut Self) {
        (*this).standard_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_standard_string_a77fc(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitstartRange_string(this: *mut Self) {
        (*this).startRange_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_startRange_string_bb1cf(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initstatic_initializer_string(this: *mut Self) {
        (*this).static_initializer_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_static_initializer_string_77982(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initsticky_string(this: *mut Self) {
        (*this).sticky_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_sticky_string_b1c0e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initstrict_string(this: *mut Self) {
        (*this).strict_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_strict_string_b780d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initstring_string(this: *mut Self) {
        (*this).string_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_string_string_0c1bb(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initstring_to_string(this: *mut Self) {
        (*this).string_to_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_string_to_string_fc609(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitstripIfInteger_string(this: *mut Self) {
        (*this).stripIfInteger_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_stripIfInteger_string_34521(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initstyle_string(this: *mut Self) {
        (*this).style_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_style_string_b38fd(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initsuppressed_string(this: *mut Self) {
        (*this).suppressed_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_suppressed_string_a1418(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initsymbol_species_string(this: *mut Self) {
        (*this).symbol_species_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_symbol_species_string_cb86f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initsymbol_string(this: *mut Self) {
        (*this).symbol_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_symbol_string_f9de5(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initt_string(this: *mut Self) {
        (*this).t_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_t_string_a0eb3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inittarget_string(this: *mut Self) {
        (*this).target_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_target_string_1ad4a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inittemplate_literal_function_literal_id_symbol(this: *mut Self) {
        (*this).template_literal_function_literal_id_symbol_ =
            OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
                this,
                FactoryBase::<Factory>::internal_template_literal_function_literal_id_symbol_5b798(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn Inittemplate_literal_slot_id_symbol(this: *mut Self) {
        (*this).template_literal_slot_id_symbol_ =
            OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
                this,
                FactoryBase::<Factory>::internal_template_literal_slot_id_symbol_01492(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn Initterm_string(this: *mut Self) {
        (*this).term_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_term_string_d10dc(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InittextInfo_string(this: *mut Self) {
        (*this).textInfo_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_textInfo_string_0a0fa(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initthen_string(this: *mut Self) {
        (*this).then_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_then_string_ccb1b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initthis_string(this: *mut Self) {
        (*this).this_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_this_string_85240(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initthree_string(this: *mut Self) {
        (*this).three_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_three_string_c5ccd(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initthrow_string(this: *mut Self) {
        (*this).throw_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_throw_string_820bb(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inittilde_string(this: *mut Self) {
        (*this).tilde_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_tilde_string_844e3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InittimeStyle_string(this: *mut Self) {
        (*this).timeStyle_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_timeStyle_string_c998f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InittimeZoneId_string(this: *mut Self) {
        (*this).timeZoneId_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_timeZoneId_string_9a211(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InittimeZoneName_string(this: *mut Self) {
        (*this).timeZoneName_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_timeZoneName_string_dd3a8(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InittimeZone_string(this: *mut Self) {
        (*this).timeZone_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_timeZone_string_6e79c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InittimeZones_string(this: *mut Self) {
        (*this).timeZones_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_timeZones_string_5f4ea(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inittimed_out_string(this: *mut Self) {
        (*this).timed_out_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_timed_out_string_cb737(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InittoJSON_string(this: *mut Self) {
        (*this).toJSON_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_toJSON_string_e22c6(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InittoString_string(this: *mut Self) {
        (*this).toString_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_toString_string_ccdce(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initto_primitive_symbol(this: *mut Self) {
        (*this).to_primitive_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_to_primitive_symbol_d6d95(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initto_string_tag_symbol(this: *mut Self) {
        (*this).to_string_tag_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_to_string_tag_symbol_4730a(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Inittotal_string(this: *mut Self) {
        (*this).total_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_total_string_6e95b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InittrailingZeroDisplay_string(this: *mut Self) {
        (*this).trailingZeroDisplay_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_trailingZeroDisplay_string_d5786(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ),
        );
    }

    pub unsafe fn Inittrue_string(this: *mut Self) {
        (*this).true_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_true_string_f8266(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inittrunc_string(this: *mut Self) {
        (*this).trunc_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_trunc_string_17564(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inittwo_digit_string(this: *mut Self) {
        (*this).two_digit_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_two_digit_string_98f1e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inittwo_string(this: *mut Self) {
        (*this).two_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_two_string_6d1fa(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inittype_string(this: *mut Self) {
        (*this).type_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_type_string_1a9bb(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initu_string(this: *mut Self) {
        (*this).u_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_u_string_9ad6c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initundefined_string(this: *mut Self) {
        (*this).undefined_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_undefined_string_21d3e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initundefined_to_string(this: *mut Self) {
        (*this).undefined_to_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_undefined_to_string_bf278(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initunderscore_string(this: *mut Self) {
        (*this).underscore_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_underscore_string_b0822(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitunicodeSets_string(this: *mut Self) {
        (*this).unicodeSets_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_unicodeSets_string_3034d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initunicode_string(this: *mut Self) {
        (*this).unicode_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_unicode_string_5a446(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inituninitialized_symbol(this: *mut Self) {
        (*this).uninitialized_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_uninitialized_symbol_c3e11(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitunitDisplay_string(this: *mut Self) {
        (*this).unitDisplay_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_unitDisplay_string_be5a0(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initunit_string(this: *mut Self) {
        (*this).unit_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_unit_string_039e9(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initunknown_string(this: *mut Self) {
        (*this).unknown_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_unknown_string_46548(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initunscopables_symbol(this: *mut Self) {
        (*this).unscopables_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_unscopables_symbol_9c9d0(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initupper_string(this: *mut Self) {
        (*this).upper_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_upper_string_ee9e7(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initusage_string(this: *mut Self) {
        (*this).usage_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_usage_string_0f926(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InituseGrouping_string(this: *mut Self) {
        (*this).useGrouping_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_useGrouping_string_4266a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initv_string(this: *mut Self) {
        (*this).v_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_v_string_e4a8e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitvalueOf_string(this: *mut Self) {
        (*this).valueOf_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_valueOf_string_2e04c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initvalue_string(this: *mut Self) {
        (*this).value_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_value_string_cbbd6(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initvariants_string(this: *mut Self) {
        (*this).variants_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_variants_string_0408c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initw_string(this: *mut Self) {
        (*this).w_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_w_string_e284d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initwasm_cross_instance_call_symbol(this: *mut Self) {
        (*this).wasm_cross_instance_call_symbol_ =
            OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
                this,
                FactoryBase::<Factory>::internal_wasm_cross_instance_call_symbol_9e489(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn Initwasm_debug_proxy_cache_symbol(this: *mut Self) {
        (*this).wasm_debug_proxy_cache_symbol_ =
            OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
                this,
                FactoryBase::<Factory>::internal_wasm_debug_proxy_cache_symbol_a22b8(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn Initwasm_debug_proxy_names_symbol(this: *mut Self) {
        (*this).wasm_debug_proxy_names_symbol_ =
            OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
                this,
                FactoryBase::<Factory>::internal_wasm_debug_proxy_names_symbol_17de0(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn Initwasm_exception_tag_symbol(this: *mut Self) {
        (*this).wasm_exception_tag_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_wasm_exception_tag_symbol_08f39(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn Initwasm_exception_values_symbol(this: *mut Self) {
        (*this).wasm_exception_values_symbol_ =
            OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
                this,
                FactoryBase::<Factory>::internal_wasm_exception_values_symbol_d2964(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn Initwasm_uncatchable_symbol(this: *mut Self) {
        (*this).wasm_uncatchable_symbol_ = OptionalRef::<SymbolRef>::new_SymbolRef(MakeRefAssumeMemoryFence_Symbol(
            this,
            FactoryBase::<Factory>::internal_wasm_uncatchable_symbol_f4265(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn InitweekInfo_string(this: *mut Self) {
        (*this).weekInfo_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_weekInfo_string_47b0e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitweekOfYear_string(this: *mut Self) {
        (*this).weekOfYear_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_weekOfYear_string_881ef(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initweek_string(this: *mut Self) {
        (*this).week_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_week_string_1a312(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initweekday_string(this: *mut Self) {
        (*this).weekday_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_weekday_string_6de1e(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initweekend_string(this: *mut Self) {
        (*this).weekend_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_weekend_string_a578b(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InitweeksDisplay_string(this: *mut Self) {
        (*this).weeksDisplay_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_weeksDisplay_string_b0163(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initweeks_string(this: *mut Self) {
        (*this).weeks_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_weeks_string_f341a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initwith_string(this: *mut Self) {
        (*this).with_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_with_string_c8bb2(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initword_string(this: *mut Self) {
        (*this).word_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_word_string_1e275(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initwritable_string(this: *mut Self) {
        (*this).writable_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_writable_string_3c86d(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initwritten_string(this: *mut Self) {
        (*this).written_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_written_string_158a3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initx_string(this: *mut Self) {
        (*this).x_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_x_string_11a1f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inity_string(this: *mut Self) {
        (*this).y_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_y_string_a1b3f(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InityearMonthFromFields_string(this: *mut Self) {
        (*this).yearMonthFromFields_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_yearMonthFromFields_string_c5ce3(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ),
        );
    }

    pub unsafe fn InityearName_string(this: *mut Self) {
        (*this).yearName_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_yearName_string_a20f8(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InityearOfWeek_string(this: *mut Self) {
        (*this).yearOfWeek_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_yearOfWeek_string_6e804(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inityear_string(this: *mut Self) {
        (*this).year_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_year_string_1c3df(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn InityearsDisplay_string(this: *mut Self) {
        (*this).yearsDisplay_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_yearsDisplay_string_ac8eb(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Inityears_string(this: *mut Self) {
        (*this).years_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_years_string_9a6de(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initz_string(this: *mut Self) {
        (*this).z_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_z_string_99558(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
    }

    pub unsafe fn Initzero_string(this: *mut Self) {
        (*this).zero_string_ = OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef(
            MakeRefAssumeMemoryFence_InternalizedString(
                this,
                FactoryBase::<Factory>::internal_zero_string_c9166(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
        );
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

    pub unsafe fn transition_groups(this: *const Self) -> *const ZoneVector<ZoneVector<MapRef>> {
        &raw const (*this).transition_groups_
    }

    /// Refine {this} by trying to restrict it to the maps in {inferred_maps}. A
    /// transition group's target is kept iff it is in {inferred_maps} or if more
    /// than one of its sources is in {inferred_maps}. Here's an (unrealistic)
    /// example showing all the possible situations:
    ///
    /// inferred_maps = [a0, a2, c1, c2, d1, e0, e1]
    ///
    /// Groups before:                     Groups after:
    /// [a0, a1, a2]                       [a0, a2]
    /// [b0]
    /// [c0, c1, c2, c3]                   [c0, c1, c2]
    /// [d0, d1]                           [d1]
    /// [e0, e1]                           [e0, e1]
    ///
    pub unsafe fn Refine_ZoneVector_MapRef_ref(
        this: *const Self,
        broker: *mut JSHeapBroker,
        inferred_maps: *const ZoneVector<MapRef>,
    ) -> *const Self {
        if ZoneVector::<MapRef>::empty(inferred_maps) {
            return Zone::New_ElementAccessFeedback(
                JSHeapBroker::zone(broker),
                JSHeapBroker::zone(broker),
                &Self::keyed_mode(this),
                (*(this as *const ProcessedFeedback)).slot_kind(),
            );
        }
        let inferred = ZoneCompactSet::<MapRef>::new_const_MapRef_ptr_a2c6(
            ZoneVector::<MapRef>::begin_const(inferred_maps),
            ZoneVector::<MapRef>::end_const(inferred_maps),
            JSHeapBroker::zone(broker),
        );
        Self::Refine_ZoneCompactSet_MapRef_ref(this, broker, &raw const inferred, false)
    }

    pub unsafe fn Refine(this: *const Self, broker: *mut JSHeapBroker, name: NameRef) -> *const NamedAccessFeedback {
        // Allow swapping megamorphic elements accesses for named accesses when the
        // key is know to be a known name.
        rt::check!(
            ZoneVector::<ZoneVector<MapRef>>::empty(&raw const (*this).transition_groups_),
            V8_Fatal,
            c"transition_groups_.empty()"
        );
        let maps = ZoneVector::<MapRef>::new(JSHeapBroker::zone(broker));
        Zone::New_NamedAccessFeedback(
            JSHeapBroker::zone(broker),
            broker,
            name,
            &raw const maps,
            (*(this as *const ProcessedFeedback)).slot_kind(),
            false,
        )
    }

    pub unsafe fn Refine_ZoneCompactSet_MapRef_ref(
        this: *const Self,
        broker: *mut JSHeapBroker,
        inferred_maps: *const ZoneCompactSet<MapRef>,
        always_keep_group_target: bool,
    ) -> *const Self {
        let refined_feedback = Zone::New_ElementAccessFeedback(
            JSHeapBroker::zone(broker),
            JSHeapBroker::zone(broker),
            &Self::keyed_mode(this),
            (*(this as *const ProcessedFeedback)).slot_kind(),
        );
        if (*inferred_maps).size::<ObjectData>() == 0 {
            return refined_feedback;
        }
        let range_1 = Self::transition_groups(this);
        for group in rt::each(
            ZoneVector::<ZoneVector<MapRef>>::begin_const(range_1),
            ZoneVector::<ZoneVector<MapRef>>::end_const(range_1),
        ) {
            let mut new_group = ZoneVector::<MapRef>::new(JSHeapBroker::zone(broker));
            let mut i: usize = 1;
            while i < ZoneVector::<MapRef>::size(group) {
                let source = *ZoneVector::<MapRef>::op_index_const(group, i);
                if ZoneCompactSet::<MapRef>::contains_MapRef(inferred_maps, source) {
                    ZoneVector::<MapRef>::internal_push_back_T_8c5cf(&raw mut new_group, &raw const source);
                }
                i = i.wrapping_add(1);
            }
            let target = *ZoneVector::<MapRef>::front_const(group);
            let keep_target = always_keep_group_target
                || ZoneCompactSet::<MapRef>::contains_MapRef(inferred_maps, target)
                || ZoneVector::<MapRef>::size(&raw const new_group) > 1;
            if keep_target {
                ZoneVector::<MapRef>::internal_push_back_T_8c5cf(&raw mut new_group, &raw const target);
                // The target must be at the front, the order of sources doesn't matter.
                __Cr_swap_T_T_41_4e003::<MapRef>(
                    ZoneVector::<MapRef>::op_index(&raw mut new_group, 0),
                    ZoneVector::<MapRef>::op_index(
                        &raw mut new_group,
                        ZoneVector::<MapRef>::size(&raw const new_group).wrapping_sub(1),
                    ),
                );
            }
            if !ZoneVector::<MapRef>::empty(&raw const new_group) {
                ZoneVector::<ZoneVector<MapRef>>::push_back_ZoneVector_MapRef_ref(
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
        (*this).cell_or_context_ = OptionalRef::<ObjectRef>::new_PropertyCellRef(cell);
        (*this).index_and_immutable_ = 0;
    }

    /// Megamorphic
    pub unsafe fn ctor(this: *mut Self, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::ctor(this as *mut ProcessedFeedback, ProcessedFeedback::kGlobalAccess, slot_kind);
        (*this).cell_or_context_ = OptionalRef::<ObjectRef>::new();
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
        (*this).cell_or_context_ = OptionalRef::<ObjectRef>::new_ContextRef(script_context);
        (*this).index_and_immutable_ = (BitField_u32_12_18::base_encode_u32_83011::<
            { BitField_u32_12_18::base_kMax_d61d0 },
            { base_kShift_46c08 },
        >(slot_index as u32)
            | BitField_bool_30_1::base_encode_bool_2f93b::<{ base_kShift_ef6c2 }>(immutable))
            as i32;
    }

    pub unsafe fn IsMegamorphic(this: *const Self) -> bool { !(*this).cell_or_context_.has_value() }

    pub unsafe fn IsPropertyCell(this: *const Self) -> bool {
        (*this).cell_or_context_.has_value()
            && ObjectRef::IsPropertyCell(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                &mut (*this).cell_or_context_.compiler_op_arrow_const_e4f7d(),
            ))
    }

    pub unsafe fn IsScriptContextSlot(this: *const Self) -> bool {
        (*this).cell_or_context_.has_value()
            && ObjectRef::IsContext(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                &mut (*this).cell_or_context_.compiler_op_arrow_const_e4f7d(),
            ))
    }

    pub unsafe fn property_cell(this: *const Self) -> PropertyCellRef {
        rt::check!(Self::IsPropertyCell(this), V8_Fatal, c"IsPropertyCell()");
        ObjectRef::AsPropertyCell(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
            &mut (*this).cell_or_context_.compiler_op_arrow_const_e4f7d(),
        ))
    }

    pub unsafe fn script_context(this: *const Self) -> ContextRef {
        rt::check!(Self::IsScriptContextSlot(this), V8_Fatal, c"IsScriptContextSlot()");
        ObjectRef::AsContext(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
            &mut (*this).cell_or_context_.compiler_op_arrow_const_e4f7d(),
        ))
    }

    pub unsafe fn slot_index(this: *const Self) -> i32 {
        BitField_u32_12_18::base_decode_u32_f0a0f::<{ BitField_u32_12_18::base_kMask_70702 }, { base_kShift_46c08 }>(
            (*this).index_and_immutable_ as u32,
        ) as i32
    }

    pub unsafe fn immutable(this: *const Self) -> bool {
        BitField_bool_30_1::base_decode_u32_37bc9::<{ BitField_bool_30_1::base_kMask_4f662 }>(
            (*this).index_and_immutable_ as u32,
        )
    }

    pub unsafe fn GetConstantHint(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        if Self::IsPropertyCell(this) {
            let cell_cached = PropertyCellRef::Cache(&Self::property_cell(this), broker);
            // Can't fail on the main thread.
            rt::check!(cell_cached, V8_Fatal, c"cell_cached");
            OptionalRef::<ObjectRef>::new_ObjectRef(PropertyCellRef::value(&Self::property_cell(this), broker))
        } else if Self::IsScriptContextSlot(this) && Self::immutable(this) {
            ContextRef::get(&Self::script_context(this), broker, Self::slot_index(this))
        } else {
            OptionalRef::<ObjectRef>::new_nullopt_t(nullopt)
        }
    }
}

impl KeyedAccessMode {
    pub unsafe fn FromNexus(nexus: *const FeedbackNexus) -> Self {
        let kind = FeedbackNexus::kind(nexus);
        let kStringKeysUnsupported = false;
        if IsKeyedLoadICKind(kind) {
            let string_keys = FeedbackNexus::GetKeyType(nexus) == ic_check_type::kProperty;
            return {
                rt::local!(v_1, Self);
                Self::ctor(v_1, access_mode::kLoad, FeedbackNexus::GetKeyedAccessLoadMode(nexus), string_keys);
                *v_1
            };
        }
        if IsKeyedHasICKind(kind) {
            return {
                rt::local!(v_2, Self);
                Self::ctor(
                    v_2,
                    access_mode::kHas,
                    FeedbackNexus::GetKeyedAccessLoadMode(nexus),
                    kStringKeysUnsupported,
                );
                *v_2
            };
        }
        if IsDefineKeyedOwnICKind(kind) {
            return {
                rt::local!(v_3, Self);
                Self::ctor_KeyedAccessStoreMode(
                    v_3,
                    access_mode::kDefine,
                    FeedbackNexus::GetKeyedAccessStoreMode(nexus),
                    kStringKeysUnsupported,
                );
                *v_3
            };
        }
        if IsKeyedStoreICKind(kind) {
            let string_keys = FeedbackNexus::GetKeyType(nexus) == ic_check_type::kProperty;
            return {
                rt::local!(v_4, Self);
                Self::ctor_KeyedAccessStoreMode(
                    v_4,
                    access_mode::kStore,
                    FeedbackNexus::GetKeyedAccessStoreMode(nexus),
                    string_keys,
                );
                *v_4
            };
        }
        if IsStoreInArrayLiteralICKind(kind) || IsDefineKeyedOwnPropertyInLiteralKind(kind) {
            return {
                rt::local!(v_5, Self);
                Self::ctor_KeyedAccessStoreMode(
                    v_5,
                    access_mode::kStoreInLiteral,
                    FeedbackNexus::GetKeyedAccessStoreMode(nexus),
                    kStringKeysUnsupported,
                );
                *v_5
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
        (*this).transition_groups_ = ZoneVector::<ZoneVector<MapRef>>::new(zone);
    }

    pub unsafe fn HasOnlyStringMaps(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let range_1 = Self::transition_groups(this);
        for group in rt::each(
            ZoneVector::<ZoneVector<MapRef>>::begin_const(range_1),
            ZoneVector::<ZoneVector<MapRef>>::end_const(range_1),
        ) {
            for map in rt::values(ZoneVector::<MapRef>::begin_const(group), ZoneVector::<MapRef>::end_const(group)) {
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
        maps: *const ZoneVector<MapRef>,
        slot_kind: FeedbackSlotKind,
        has_deprecated_map_without_migration_target: bool,
    ) {
        Self::ctor_ZoneVector_OptionalObjectRef_ref(
            this,
            broker,
            name,
            maps,
            &ZoneVector::<OptionalRef<ObjectRef>>::new(JSHeapBroker::zone(broker)),
            slot_kind,
            has_deprecated_map_without_migration_target,
        );
    }

    pub unsafe fn ctor_ZoneVector_OptionalObjectRef_ref(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        mut name: NameRef,
        maps: *const ZoneVector<MapRef>,
        handlers: *const ZoneVector<OptionalRef<ObjectRef>>,
        slot_kind: FeedbackSlotKind,
        has_deprecated_map_without_migration_target: bool,
    ) {
        ProcessedFeedback::ctor(this as *mut ProcessedFeedback, ProcessedFeedback::kNamedAccess, slot_kind);
        (*this).name_ = NameRef::UnpackIfThin(&raw mut name, broker);
        ZoneVector::<MapRef>::internal_ctor_T_c54d3(&raw mut (*this).maps_, maps);
        ZoneVector::<OptionalRef<ObjectRef>>::internal_ctor_T_c54d3(&raw mut (*this).handlers_, handlers);
        (*this).has_deprecated_map_without_migration_target_ = has_deprecated_map_without_migration_target;
    }
}

impl JSHeapBroker {
    pub unsafe fn SetFeedback(this: *mut Self, source: *const FeedbackSource, feedback: *const ProcessedFeedback) {
        rt::check!((*source).IsValid(), V8_Fatal, c"source.IsValid()");
        let insertion = unordered_map_FeedbackSource_0edb::insert_pair_cfb2_ref(
            &raw mut (*this).feedback_.base,
            &mut pair::<FeedbackSource, *const ProcessedFeedback>::__Cr_new_T_T_155_a811d(*source, feedback),
        );
        rt::check!(insertion.second, V8_Fatal, c"insertion.second");
    }

    pub unsafe fn HasFeedback(this: *const Self, source: *const FeedbackSource) -> bool {
        !__Cr_op_eq_T_T_7a4cb::<FeedbackSource, *const ProcessedFeedback>(
            unordered_map_FeedbackSource_0edb::find_FeedbackSource_ref(&raw const (*this).feedback_.base, source),
            unordered_map_FeedbackSource_0edb::end_const(&raw const (*this).feedback_.base),
        )
    }

    pub unsafe fn GetFeedback(this: *const Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        let it = unordered_map_FeedbackSource_0edb::find_FeedbackSource_ref(&raw const (*this).feedback_.base, source);
        let _cmp = base_CmpNEImpl_T_T_425_d23ed::<FeedbackSource, *const ProcessedFeedback>(
            it,
            unordered_map_FeedbackSource_0edb::end_const(&raw const (*this).feedback_.base),
        );
        rt::check!(_cmp, V8_Fatal, c"it != feedback_.end()");
        (*it.op_arrow()).second
    }

    pub unsafe fn GetFeedbackSlotKind(this: *const Self, source: *const FeedbackSource) -> FeedbackSlotKind {
        if Self::HasFeedback(this, source) {
            return (*Self::GetFeedback(this, source)).slot_kind();
        }
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        FeedbackNexus::kind(nexus)
    }

    pub unsafe fn FeedbackIsInsufficient(this: *const Self, source: *const FeedbackSource) -> bool {
        if Self::HasFeedback(this, source) {
            return (*Self::GetFeedback(this, source)).IsInsufficient();
        }
        {
            rt::local!(t_1, FeedbackNexus);
            let mut t_2 = rt::room!(NexusConfig);
            FeedbackNexus::ctor_Handle_FeedbackVector(t_1, (*source).vector, (*source).slot, {
                t_2 = Self::feedback_nexus_config(this);
                &raw const t_2
            });
            FeedbackNexus::IsUninitialized(t_1)
        }
    }

    pub unsafe fn NewInsufficientFeedback(this: *const Self, kind: FeedbackSlotKind) -> *const ProcessedFeedback {
        Zone::New_InsufficientFeedback(Self::zone(this), kind) as *const ProcessedFeedback
    }

    pub unsafe fn ReadFeedbackForPropertyAccess(
        this: *mut Self,
        source: *const FeedbackSource,
        mode: AccessMode,
        static_name: OptionalRef<NameRef>,
        allow_homomorphic: bool,
    ) -> *const ProcessedFeedback {
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        let kind = FeedbackNexus::kind(nexus);
        if FeedbackNexus::IsUninitialized(nexus) {
            return Self::NewInsufficientFeedback(this, kind);
        }
        let mut maps = ZoneVector::<MapRef>::new(Self::zone(this));
        let mut handlers = ZoneVector::<OptionalRef<ObjectRef>>::new(Self::zone(this));
        let mut has_deprecated_map_without_migration_target = false;
        FeedbackNexus::IterateMapsWithUnclearedHandler_Lambda(
            nexus,
            JSHeapBroker_ReadFeedbackForPropertyAccess_Lambda {
                this_: this,
                maps: &raw mut maps,
                handlers: &raw mut handlers,
                has_deprecated_map_without_migration_target: &raw mut has_deprecated_map_without_migration_target,
            },
        );
        let name: OptionalRef<NameRef> =
            if static_name.has_value() { static_name } else { Self::GetNameFeedback(this, nexus) };
        if FeedbackNexus::ic_state(nexus) == inline_cache_state::MEGADOM {
            let maybe_handler = FeedbackNexus::ExtractMegaDOMHandler(nexus);
            if maybe_handler.is_null() {
                return Self::NewInsufficientFeedback(this, kind);
            }
            let mut handler =
                DirectHandle::<MegaDomHandler>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    Object,
                    MegaDomHandler,
                >(
                    maybe_handler.object(),
                    SourceLocation::CurrentIfDebug(),
                ));
            if MegaDomHandler::accessor(handler.op_arrow().internal_op_arrow_const_e867b().op_arrow(), kAcquireLoad)
                .base
                .IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
            {
                return Self::NewInsufficientFeedback(this, kind);
            }
            let info = MakeRefAssumeMemoryFence_FunctionTemplateInfo(
                this,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateInfo>(
                    MegaDomHandler::accessor(
                        handler.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        kAcquireLoad,
                    )
                    .base
                    .GetHeapObject::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            return Zone::New_MegaDOMPropertyAccessFeedback(Self::zone(this), info, kind) as *const ProcessedFeedback;
        }
        if allow_homomorphic && FeedbackNexus::ic_state(nexus) == inline_cache_state::HOMOMORPHIC {
            let mut handler = Tagged_Smi::new();
            if !internal_TryCast_T_Tagged_Smi_ptr_281_1e5a9::<MaybeObject>(
                FeedbackNexus::GetFeedbackExtra(nexus),
                &raw mut handler,
            ) {
                return Self::NewInsufficientFeedback(this, kind);
            }
            let mut feedback_object = Tagged_HeapObject::new();
            if !FeedbackNexus::GetFeedback(nexus)
                .base
                .GetHeapObjectIfStrong::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                    &raw mut feedback_object,
                )
            {
                return Self::NewInsufficientFeedback(this, kind);
            }
            let homomorphic_array = MakeRefAssumeMemoryFence_WeakHomomorphicFixedArray(
                this,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WeakHomomorphicFixedArray>(
                    feedback_object,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            return Zone::New_271c(
                Self::zone(this),
                static_name.compiler_op_deref_const_4b7e1(),
                homomorphic_array,
                handler,
                kind,
            ) as *const ProcessedFeedback;
        }
        // If no maps were found for a non-megamorphic access, then our maps died
        // and we should soft-deopt.
        if ZoneVector::<MapRef>::empty(&raw const maps)
            && FeedbackNexus::ic_state(nexus) != inline_cache_state::MEGAMORPHIC
            && FeedbackNexus::ic_state(nexus) != inline_cache_state::HOMOMORPHIC
        {
            return Self::NewInsufficientFeedback(this, kind);
        }
        if name.has_value() {
            // We rely on this invariant in JSGenericLowering.
            if mode == access_mode::kLoad
                && ZoneVector::<MapRef>::size(&raw const maps) == 1
                && MapRef::instance_type(ZoneVector::<MapRef>::op_index(&raw mut maps, 0))
                    == instance_types::JS_PROXY_TYPE
                && (*ZoneVector::<OptionalRef<ObjectRef>>::op_index(&raw mut handlers, 0)).has_value()
                && ObjectRef::IsDataHandler(
                    &(*ZoneVector::<OptionalRef<ObjectRef>>::op_index(&raw mut handlers, 0))
                        .compiler_value_const_89a8a(),
                )
            {
                let data_handler = ObjectRef::AsDataHandler(
                    &(*ZoneVector::<OptionalRef<ObjectRef>>::op_index(&raw mut handlers, 0))
                        .compiler_value_const_89a8a(),
                );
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
                        && ObjectRef::IsMap(&target_map_obj.compiler_value_const_89a8a())
                        && handler_map_obj.has_value()
                        && ObjectRef::IsMap(&handler_map_obj.compiler_value_const_89a8a())
                        && trap_method.has_value()
                        && ObjectRef::IsJSFunction(&trap_method.compiler_value_const_89a8a())
                        && smi_handler.has_value()
                        && ObjectRef::IsSmi(&smi_handler.compiler_value_const_89a8a())
                    {
                        let target_map = ObjectRef::AsMap(&target_map_obj.compiler_value_const_89a8a());
                        let handler_map = ObjectRef::AsMap(&handler_map_obj.compiler_value_const_89a8a());
                        if !MapRef::is_deprecated(&raw const target_map)
                            && !MapRef::is_deprecated(&raw const handler_map)
                        {
                            let count_obj = DataHandlerRef::data(
                                &raw const data_handler,
                                this,
                                LoadHandler::kProxyCounterDataIndex,
                            );
                            let count = ObjectRef::AsSmi(&count_obj.compiler_value_const_89a8a());
                            let invocation_count = FeedbackVector::invocation_count_RelaxedLoadTag(
                                FeedbackNexus::vector(nexus).op_arrow(),
                                kRelaxedLoad,
                            );
                            let frequency = count as f32 / invocation_count.max(1) as f32;
                            let this_1 = Self::zone(this);
                            let mut t_6 = name.compiler_op_arrow_const_68060();
                            let a_2 = NameRef::UnpackIfThin(
                                OptionalRef_ArrowOperatorHelper::<NameRef>::op_arrow(&raw mut t_6),
                                this,
                            );
                            let p_3 = ZoneVector::<MapRef>::op_index(&raw mut maps, 0);
                            let a_4 = trap_method.compiler_op_deref_const_636c6();
                            let a_5 = ObjectRef::AsSmi(&smi_handler.compiler_value_const_89a8a());
                            return Zone::New_ProxyFeedback(
                                this_1,
                                a_2,
                                *p_3,
                                target_map,
                                handler_map,
                                a_4,
                                a_5,
                                frequency,
                                kind,
                            ) as *const ProcessedFeedback;
                        }
                    }
                }
            }
            Zone::New_NamedAccessFeedback_ZoneVector_OptionalObjectRef_ref(
                Self::zone(this),
                this,
                name.compiler_op_deref_const_4b7e1(),
                &raw const maps,
                &raw const handlers,
                kind,
                has_deprecated_map_without_migration_target,
            ) as *const ProcessedFeedback
        } else if FeedbackNexus::GetKeyType(nexus) == ic_check_type::kElement
            && !ZoneVector::<MapRef>::empty(&raw const maps)
        {
            Self::ProcessFeedbackMapsForElementAccess(this, &raw mut maps, &KeyedAccessMode::FromNexus(nexus), kind)
                as *const ProcessedFeedback
        } else if FeedbackNexus::IsOneMapManyNames(nexus) && ZoneVector::<MapRef>::size(&raw const maps) == 1 {
            Self::ProcessFeedbackMapsForKeyedPropertyAccess(
                this,
                &raw mut maps,
                &KeyedAccessMode::FromNexus(nexus),
                kind,
            ) as *const ProcessedFeedback
        } else {
            // No actionable feedback.
            // TODO(neis): Using ElementAccessFeedback here is kind of an abuse.
            Zone::New_ElementAccessFeedback(
                Self::zone(this),
                Self::zone(this),
                &KeyedAccessMode::FromNexus(nexus),
                kind,
            ) as *const ProcessedFeedback
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSHeapBroker_ReadFeedbackForPropertyAccess_Lambda {
    pub this_: *mut JSHeapBroker,
    pub maps: *mut ZoneVector<MapRef>,
    pub handlers: *mut ZoneVector<OptionalRef<ObjectRef>>,
    pub has_deprecated_map_without_migration_target: *mut bool,
}

impl JSHeapBroker_ReadFeedbackForPropertyAccess_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, map_handle: DirectHandle<Map>, handler_obj: MaybeObjectDirectHandle) {
        let maybe_map_ref = TryMakeRef_Map_Tagged_Map(
            (*this).this_,
            map_handle.internal_op_deref_const_6bcd5(),
            Flags::<u32, u32>::base_new_fa6b1(),
        );
        if !maybe_map_ref.has_value() {
            return;
        }
        let mut map = maybe_map_ref.compiler_value_const_c8d05();
        // May change concurrently at any time - must be guarded by a
        // dependency if non-deprecation is important.
        if MapRef::is_deprecated(&raw const map) {
            // TODO(ishell): support fast map updating if we enable it.
            rt::check!(!FlagValues::fast_map_update.to_bool(), V8_Fatal, c"!v8_flags.fast_map_update");
            let mut maybe_map = MapUpdater::TryUpdateNoLock(
                JSHeapBroker::isolate((*this).this_),
                MapRef::object(&raw const map).internal_op_deref_const_a21ff(),
                concurrency_mode::kConcurrent,
            );
            if maybe_map.base.base.base.base.base.__Cr_has_value_const_bef97() {
                let maybe_updated_ref = TryMakeRef_Map_Tagged_Map(
                    (*this).this_,
                    *__Cr_optional_15d95::<internal_Tagged_c3d49<Map, Tagged_HeapObject>>::__Cr_value_f7c19(
                        &raw mut maybe_map,
                    ),
                    Flags::<u32, u32>::base_new_fa6b1(),
                );
                if !maybe_updated_ref.has_value() {
                    return;
                }
                map = maybe_updated_ref.compiler_value_const_c8d05();
            } else {
                // Couldn't update the deprecated map.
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
        ZoneVector::<MapRef>::internal_push_back_T_8c5cf((*this).maps, &raw const map);
        let mut handler = OptionalRef::<ObjectRef>::new();
        if !handler_obj.is_null() {
            handler = TryMakeRef_Object_Tagged_Object(
                (*this).this_,
                handler_obj.object().internal_op_deref_const_1a7e3(),
                Flags::<u32, u32>::base_new_fa6b1(),
            );
        }
        ZoneVector::<OptionalRef<ObjectRef>>::internal_push_back_T_8c5cf((*this).handlers, &raw const handler);
    }
}

impl JSHeapBroker {
    pub unsafe fn ReadFeedbackForGlobalAccess(
        this: *mut Self,
        broker: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(nexus));
        }
        if FeedbackNexus::ic_state(nexus) != inline_cache_state::MONOMORPHIC
            || FeedbackNexus::GetFeedback(nexus)
                .base
                .IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
        {
            return Zone::New_GlobalAccessFeedback(Self::zone(this), FeedbackNexus::kind(nexus))
                as *const ProcessedFeedback;
        }
        let feedback_value = Self::CanonicalPersistentHandle_Object_Tagged_Object(
            this,
            FeedbackNexus::GetFeedback(nexus)
                .base
                .GetHeapObjectOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
        );
        if IsSmi_Tagged_Object(feedback_value.internal_op_deref_const_2e33d()) {
            // The wanted name belongs to a script-scope variable and the feedback
            // tells us where to find its value.
            let number: i32 =
                rt::f64_to_i32(Object::NumberValue_Tagged_Object(feedback_value.internal_op_deref_const_2e33d()));
            let script_context_index = BitField_u32_0_12::base_decode_u32_f0a0f::<
                { BitField_u32_0_12::base_kMask_4fe2a },
                { base_kShift_185f4 },
            >(number as u32);
            let context_slot_index = BitField_u32_12_18::base_decode_u32_f0a0f::<
                { BitField_u32_12_18::base_kMask_70702 },
                { base_kShift_46c08 },
            >(number as u32) as i32;
            let context = MakeRefAssumeMemoryFence_Context(
                this,
                ScriptContextTable::get_AcquireLoadTag(
                    ScriptContextTableRef::object(&NativeContextRef::script_context_table(
                        &Self::target_native_context(this),
                        broker,
                    ))
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                    script_context_index,
                    kAcquireLoad,
                ),
            );
            let contents = ContextRef::get(&raw const context, broker, context_slot_index);
            if contents.has_value() {
                rt::check!(
                    !ObjectRef::IsTdzHole(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                        &mut contents.compiler_op_arrow_const_e4f7d()
                    )),
                    V8_Fatal,
                    c"!contents->IsTdzHole()"
                );
            }
            // Lexical script-context const slots can be mutated via the debugger.
            let immutable =
                BitField_bool_30_1::base_decode_u32_37bc9::<{ BitField_bool_30_1::base_kMask_4f662 }>(number as u32)
                    && !Isolate::is_context_slot_not_assigned_unreliable(Self::isolate(this));
            return Zone::New_GlobalAccessFeedback_ContextRef(
                Self::zone(this),
                context,
                context_slot_index,
                immutable,
                FeedbackNexus::kind(nexus),
            ) as *const ProcessedFeedback;
        }
        rt::check!(
            IsPropertyCell(feedback_value.internal_op_deref_const_2e33d()),
            V8_Fatal,
            c"IsPropertyCell(*feedback_value)"
        );
        // The wanted name belongs (or did belong) to a property on the global
        // object and the feedback is the cell holding its value.
        Zone::New_GlobalAccessFeedback_PropertyCellRef(
            Self::zone(this),
            MakeRefAssumeMemoryFence_PropertyCell(
                this,
                internal_Cast_T_SourceLocation_520_d4b93::<Object, PropertyCell>(
                    feedback_value,
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
            FeedbackNexus::kind(nexus),
        ) as *const ProcessedFeedback
    }

    pub unsafe fn ReadFeedbackForBinaryOperation(
        this: *const Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(nexus));
        }
        let hint = FeedbackNexus::GetBinaryOperationFeedback(nexus);
        Zone::New_BinaryOperationFeedback(Self::zone(this), hint, FeedbackNexus::kind(nexus))
            as *const ProcessedFeedback
    }

    pub unsafe fn ReadFeedbackForTypeOf(this: *const Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(nexus));
        }
        Zone::New_TypeOfOpFeedback(
            Self::zone(this),
            FeedbackNexus::GetTypeOfFeedback(nexus),
            FeedbackNexus::kind(nexus),
        ) as *const ProcessedFeedback
    }

    pub unsafe fn ReadFeedbackForCompareOperation(
        this: *const Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(nexus));
        }
        let hint = FeedbackNexus::GetCompareOperationFeedback(nexus);
        Zone::New_CompareOperationFeedback(Self::zone(this), hint, FeedbackNexus::kind(nexus))
            as *const ProcessedFeedback
    }

    pub unsafe fn ReadFeedbackForForIn(this: *const Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(nexus));
        }
        let hint = FeedbackNexus::GetForInFeedback(nexus);
        Zone::New_ForInFeedback(Self::zone(this), hint, FeedbackNexus::kind(nexus)) as *const ProcessedFeedback
    }

    pub unsafe fn ReadFeedbackForInstanceOf(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(nexus));
        }
        let mut optional_constructor = OptionalRef::<JSObjectRef>::new();
        let maybe_constructor = FeedbackNexus::GetConstructorFeedback(nexus);
        let mut constructor = DirectHandle::<JSObject>::new();
        if maybe_constructor.internal_ToHandle_T_const_282_87837(&raw mut constructor) {
            // Written by generated code so this needs TryMakeRef.
            optional_constructor = TryMakeRef_JSObject_Tagged_JSObject(
                this,
                constructor.internal_op_deref_const_6bcd5(),
                Flags::<u32, u32>::base_new_fa6b1(),
            );
        }
        Zone::New_InstanceOfFeedback(Self::zone(this), optional_constructor, FeedbackNexus::kind(nexus))
            as *const ProcessedFeedback
    }

    pub unsafe fn ReadFeedbackForJumpLoop(this: *mut Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(nexus));
        }
        let mode = FeedbackNexus::GetSpeculationMode(nexus);
        Zone::New_JumpLoopFeedback(Self::zone(this), mode, FeedbackNexus::kind(nexus)) as *const ProcessedFeedback
    }

    /// Bottleneck FeedbackNexus access here, for storage in the broker
    /// or on-the-fly usage elsewhere in the compiler.
    pub unsafe fn ReadFeedbackForArrayOrObjectLiteral(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(nexus));
        }
        let mut object = Tagged_HeapObject::new();
        if !FeedbackNexus::GetFeedback(nexus)
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut object,
            )
        {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(nexus));
        }
        // Written by generated code so this needs TryMakeRef.
        let site = TryMakeRef_AllocationSite(
            this,
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<AllocationSite>(
                object,
                SourceLocation::CurrentIfDebug(),
            ),
            Flags::<u32, u32>::base_new_fa6b1(),
        );
        if !site.has_value() {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(nexus));
        }
        Zone::New_LiteralFeedback(Self::zone(this), site.compiler_op_deref_const_b68fa(), FeedbackNexus::kind(nexus))
            as *const ProcessedFeedback
    }

    pub unsafe fn ReadFeedbackForRegExpLiteral(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(nexus));
        }
        let mut object = Tagged_HeapObject::new();
        if !FeedbackNexus::GetFeedback(nexus)
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut object,
            )
        {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(nexus));
        }
        let boilerplate = MakeRefAssumeMemoryFence_RegExpBoilerplateDescription(
            this,
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<RegExpBoilerplateDescription>(
                object,
                SourceLocation::CurrentIfDebug(),
            ),
        );
        Zone::New_RegExpLiteralFeedback(Self::zone(this), boilerplate, FeedbackNexus::kind(nexus))
            as *const ProcessedFeedback
    }

    pub unsafe fn ReadFeedbackForTemplateObject(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(nexus));
        }
        let mut object = Tagged_HeapObject::new();
        if !FeedbackNexus::GetFeedback(nexus)
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut object,
            )
        {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(nexus));
        }
        // Written by generated code so this needs TryMakeRef.
        let array = TryMakeRef_JSArray(
            this,
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSArray>(
                object,
                SourceLocation::CurrentIfDebug(),
            ),
            Flags::<u32, u32>::base_new_fa6b1(),
        );
        if !array.has_value() {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(nexus));
        }
        Zone::New_TemplateObjectFeedback(
            Self::zone(this),
            array.compiler_op_deref_const_c27e1(),
            FeedbackNexus::kind(nexus),
        ) as *const ProcessedFeedback
    }

    pub unsafe fn ReadFeedbackForCall(this: *mut Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor_Handle_FeedbackVector(
            nexus,
            (*source).vector,
            (*source).slot,
            &Self::feedback_nexus_config(this),
        );
        if FeedbackNexus::IsUninitialized(nexus) {
            return Self::NewInsufficientFeedback(this, FeedbackNexus::kind(nexus));
        }
        let mut target_ref = OptionalRef::<HeapObjectRef>::new();
        let maybe_target = FeedbackNexus::GetFeedback(nexus);
        let mut target_object = Tagged_HeapObject::new();
        // Eval mutates the context on the function, so block specializing for
        // these functions to avoid accidentally inlining the context as a
        // constant.
        if maybe_target
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut target_object,
            )
            && (!IsJSFunction_Tagged_HeapObject(target_object)
                || SharedFunctionInfo::function_literal_id(
                    JSFunction::shared(
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSFunction>(
                            target_object,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    )
                    .op_arrow(),
                    kRelaxedLoad,
                ) != 0)
        {
            target_ref =
                TryMakeRef_HeapObject_Tagged_HeapObject(this, target_object, Flags::<u32, u32>::base_new_fa6b1());
        }
        let frequency = FeedbackNexus::ComputeCallFrequency(nexus);
        let mode = FeedbackNexus::GetSpeculationMode(nexus);
        let mut content = call_feedback_content::kTarget;
        if target_ref.has_value()
            && MapRef::is_callable(&HeapObjectRef::map(
                OptionalRef_ArrowOperatorHelper::<HeapObjectRef>::op_arrow(
                    &mut target_ref.compiler_op_arrow_const_7a341(),
                ),
                this,
            ))
        {
            content = FeedbackNexus::GetCallFeedbackContent(nexus);
        }
        Zone::New_CallFeedback(Self::zone(this), target_ref, frequency, mode, content, FeedbackNexus::kind(nexus))
            as *const ProcessedFeedback
    }

    /// Binary, comparison and for-in hints can be fully expressed via
    /// an enum. Insufficient feedback is signaled by <Hint enum>::kNone.
    pub unsafe fn GetFeedbackForBinaryOperation(this: *mut Self, source: *const FeedbackSource) -> BinaryOperationHint {
        let feedback = Self::ProcessFeedbackForBinaryOperation(this, source);
        if (*feedback).IsInsufficient() {
            binary_operation_hint::kNone
        } else {
            (*ProcessedFeedback::AsBinaryOperation(feedback)).base.value()
        }
    }

    pub unsafe fn GetFeedbackForTypeOf(this: *mut Self, source: *const FeedbackSource) -> TypeOfFeedback_Result_ {
        let feedback = Self::ProcessFeedbackForTypeOf(this, source);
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
        let feedback = Self::ProcessFeedbackForCompareOperation(this, source);
        if (*feedback).IsInsufficient() {
            compare_operation_hint::kNone
        } else {
            (*ProcessedFeedback::AsCompareOperation(feedback)).base.value()
        }
    }

    pub unsafe fn GetFeedbackForForIn(this: *mut Self, source: *const FeedbackSource) -> ForInHint {
        let feedback = Self::ProcessFeedbackForForIn(this, source);
        if (*feedback).IsInsufficient() {
            for_in_hint::kNone
        } else {
            (*ProcessedFeedback::AsForIn(feedback)).base.value()
        }
    }

    pub unsafe fn GetFeedbackForJumpLoop(this: *mut Self, source: *const FeedbackSource) -> SpeculationMode {
        let feedback = Self::ProcessFeedbackForJumpLoop(this, source);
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
        let feedback = Self::ReadFeedbackForArrayOrObjectLiteral(this, source);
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
        let feedback = Self::ReadFeedbackForRegExpLiteral(this, source);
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
        let feedback = Self::ReadFeedbackForTemplateObject(this, source);
        Self::SetFeedback(this, source, feedback);
        feedback
    }

    pub unsafe fn ProcessFeedbackForTypeOf(this: *mut Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        if Self::HasFeedback(this, source) {
            return Self::GetFeedback(this, source);
        }
        let feedback = Self::ReadFeedbackForTypeOf(this, source);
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
        let feedback = Self::ReadFeedbackForBinaryOperation(this, source);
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
        let feedback = Self::ReadFeedbackForCompareOperation(this, source);
        Self::SetFeedback(this, source, feedback);
        feedback
    }

    pub unsafe fn ProcessFeedbackForForIn(this: *mut Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        if Self::HasFeedback(this, source) {
            return Self::GetFeedback(this, source);
        }
        let feedback = Self::ReadFeedbackForForIn(this, source);
        Self::SetFeedback(this, source, feedback);
        feedback
    }

    pub unsafe fn GetFeedbackForPropertyAccess(
        this: *mut Self,
        source: *const FeedbackSource,
        mode: AccessMode,
        static_name: OptionalRef<NameRef>,
        allow_homomorphic: bool,
    ) -> *const ProcessedFeedback {
        if Self::HasFeedback(this, source) {
            return Self::GetFeedback(this, source);
        }
        let feedback = Self::ReadFeedbackForPropertyAccess(this, source, mode, static_name, allow_homomorphic);
        Self::SetFeedback(this, source, feedback);
        feedback
    }

    pub unsafe fn GetFeedbackForInstanceOf(this: *mut Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        if Self::HasFeedback(this, source) {
            return Self::GetFeedback(this, source);
        }
        let feedback = Self::ReadFeedbackForInstanceOf(this, source);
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
        let feedback = Self::ReadFeedbackForJumpLoop(this, source);
        Self::SetFeedback(this, source, feedback);
        feedback
    }

    pub unsafe fn GetFeedbackForCall(this: *mut Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        if Self::HasFeedback(this, source) {
            let feedback = Self::GetFeedback(this, source);
            if (*feedback).kind() == ProcessedFeedback::kProxy {
                let proxy = ProcessedFeedback::AsProxy(feedback);
                return Zone::New_CallFeedback(
                    Self::zone(this),
                    OptionalRef::<HeapObjectRef>::new_HeapObjectRef(ObjectRef::AsHeapObject(
                        &ProxyFeedback::trap_method(proxy),
                    )),
                    ProxyFeedback::frequency(proxy),
                    speculation_mode::kDisallowSpeculation,
                    call_feedback_content::kTarget,
                    feedback_slot_kind::kCall,
                ) as *const ProcessedFeedback;
            }
            return feedback;
        }
        let feedback = Self::ReadFeedbackForCall(this, source);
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
        let feedback = Self::ReadFeedbackForGlobalAccess(this, this, source);
        Self::SetFeedback(this, source, feedback);
        feedback
    }

    pub unsafe fn ProcessFeedbackMapsForKeyedPropertyAccess(
        this: *mut Self,
        maps: *mut ZoneVector<MapRef>,
        keyed_mode: *const KeyedAccessMode,
        slot_kind: FeedbackSlotKind,
    ) -> *const ElementAccessFeedback {
        let result = Zone::New_ElementAccessFeedback(Self::zone(this), Self::zone(this), keyed_mode, slot_kind);
        ElementAccessFeedback::AddGroup(
            result,
            &mut ZoneVector::<MapRef>::new_usize_T_Zone_ptr(
                1,
                *ZoneVector::<MapRef>::op_index(maps, 0),
                Self::zone(this),
            ),
        );
        result
    }

    pub unsafe fn ProcessFeedbackMapsForElementAccess(
        this: *mut Self,
        maps: *mut ZoneVector<MapRef>,
        keyed_mode: *const KeyedAccessMode,
        slot_kind: FeedbackSlotKind,
    ) -> *const ElementAccessFeedback {
        // Collect possible transition targets.
        rt::local!(possible_transition_targets, MapHandles);
        MapHandles::ctor::<Isolate, { base_kInlineSize_b0ac7 }>(possible_transition_targets, Self::isolate(this));
        let _possible_transition_targets = rt::guard(possible_transition_targets);
        MapHandles::reserve(possible_transition_targets, ZoneVector::<MapRef>::size(maps));
        for map in rt::each(ZoneVector::<MapRef>::begin(maps), ZoneVector::<MapRef>::end(maps)) {
            if MapRef::CanInlineElementAccess(map)
                && IsFastElementsKind(MapRef::elements_kind(map))
                && GetInitialFastElementsKind() != MapRef::elements_kind(map)
            {
                MapHandles::push_back(
                    possible_transition_targets,
                    DirectHandle::<Map>::internal_new_T_674_f08ef(MapRef::object(map)),
                );
            }
        }
        rt::local!(transition_groups, ZoneMap_MapRef_ZoneVector_MapRef);
        ZoneMap_MapRef_ZoneVector_MapRef::ctor(transition_groups, Self::zone(this));
        let _transition_groups = rt::guard(transition_groups);
        // Separate the actual receiver maps and the possible transition sources.
        for map in rt::values(ZoneVector::<MapRef>::begin(maps), ZoneVector::<MapRef>::end(maps)) {
            let mut transition_target = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
            // Don't generate elements kind transitions from stable maps.
            if !MapRef::is_stable(&raw const map) {
                // The lock is needed for UnusedPropertyFields (called deep inside
                // FindElementsKindTransitionedMap).
                rt::local!(mumd_scope, JSHeapBroker_MapUpdaterGuardIfNeeded);
                JSHeapBroker_MapUpdaterGuardIfNeeded::ctor(mumd_scope, this);
                let _mumd_scope = rt::guard(mumd_scope);
                transition_target = Map::FindElementsKindTransitionedMap(
                    MapRef::object(&raw const map).internal_op_arrow_const_e867b().op_arrow(),
                    Self::isolate(this),
                    span_DirectHandle_Map::new_MapHandles_ref(possible_transition_targets),
                    concurrency_mode::kConcurrent,
                );
            }
            if transition_target.base.is_null() {
                let mut group = ZoneVector::<MapRef>::new_usize_T_Zone_ptr(1, map, Self::zone(this));
                {
                    rt::local!(t_1, pair_const_MapRef_ZoneVector_MapRef);
                    pair_const_MapRef_ZoneVector_MapRef::ctor_MapRef_ref_5f96(t_1, map, &raw mut group);
                    map_MapRef_3bac::insert_pair_const_MapRef_ZoneVector_MapRef_ref(
                        transition_groups as *mut map_MapRef_3bac,
                        t_1,
                    );
                }
            } else {
                let target = MakeRefAssumeMemoryFence_Map_Tagged_Map(this, transition_target);
                let mut new_group = ZoneVector::<MapRef>::new_usize_T_Zone_ptr(1, target, Self::zone(this));
                let actual_group: *mut ZoneVector<MapRef> = {
                    rt::local!(t_2, pair_const_MapRef_ZoneVector_MapRef);
                    pair_const_MapRef_ZoneVector_MapRef::ctor_MapRef_ref_5f96(t_2, target, &raw mut new_group);
                    &raw mut (*__map_iterator::<__tree_iterator_41b7>::__Cr_op_arrow_const_f7497(
                        &map_MapRef_3bac::insert_pair_const_MapRef_ZoneVector_MapRef_ref(
                            transition_groups as *mut map_MapRef_3bac,
                            t_2,
                        )
                        .first,
                    ))
                    .second
                };
                ZoneVector::<MapRef>::internal_push_back_T_8c5cf(actual_group, &raw const map);
            }
        }
        let result = Zone::New_ElementAccessFeedback(Self::zone(this), Self::zone(this), keyed_mode, slot_kind);
        let mut begin_3 = map_MapRef_3bac::begin(transition_groups as *mut map_MapRef_3bac);
        let end_3 = map_MapRef_3bac::end(transition_groups as *mut map_MapRef_3bac);
        while __Cr_op_ne_T_T_c0603::<
            MapRef,
            ZoneVector<MapRef>,
            __Cr___tree_node_c55ed<__value_type_MapRef_ZoneVector_MapRef, pair_const_MapRef_ZoneVector_MapRef>,
        >(begin_3, end_3)
        {
            let entry = __map_iterator::<__tree_iterator_41b7>::__Cr_op_deref_const_c8ca7(&raw const begin_3);
            ElementAccessFeedback::AddGroup(result, &raw mut (*entry).second);
            __map_iterator::<__tree_iterator_41b7>::op_inc(&raw mut begin_3);
        }
        rt::check!(
            !ZoneVector::<ZoneVector<MapRef>>::empty(ElementAccessFeedback::transition_groups(result)),
            V8_Fatal,
            c"!result->transition_groups().empty()"
        );
        result
    }
}

impl ElementAccessFeedback {
    pub unsafe fn AddGroup(this: *mut Self, group: *mut ZoneVector<MapRef>) {
        rt::check!(!ZoneVector::<MapRef>::empty(group), V8_Fatal, c"!group.empty()");
        ZoneVector::<ZoneVector<MapRef>>::push_back_ZoneVector_MapRef_ref(&raw mut (*this).transition_groups_, group);
    }
}

impl JSHeapBroker {
    pub unsafe fn GetNameFeedback(this: *mut Self, nexus: *const FeedbackNexus) -> OptionalRef<NameRef> {
        let raw_name = FeedbackNexus::GetName(nexus);
        if raw_name.base.is_null() {
            return OptionalRef::<NameRef>::new_nullopt_t(nullopt);
        }
        OptionalRef::<NameRef>::new_NameRef(MakeRefAssumeMemoryFence_Name_Tagged_Name(this, raw_name))
    }

    pub unsafe fn GetPropertyAccessInfo(
        ret: *mut PropertyAccessInfo,
        this: *mut Self,
        map: MapRef,
        name: NameRef,
        access_mode: AccessMode,
        handler: OptionalRef<ObjectRef>,
    ) {
        // Only include handler in the cache key for dictionary map loads.
        // For everything else, the handler doesn't affect the resulting
        // PropertyAccessInfo, and including it would cause a cache explosion.
        let cache_handler: OptionalRef<ObjectRef> =
            if MapRef::is_dictionary_map(&raw const map) && access_mode == access_mode::kLoad {
                handler
            } else {
                OptionalRef::<ObjectRef>::new_nullopt_t(nullopt)
            };
        let mut target = PropertyAccessTarget { map, name, mode: access_mode, handler: cache_handler };
        let it = unordered_map_e2e3::find_PropertyAccessTarget_ref(
            &raw mut (*this).property_access_infos_.base,
            &raw const target,
        );
        if !__Cr_op_eq_T_T_95895::<PropertyAccessTarget, PropertyAccessInfo>(
            it,
            unordered_map_e2e3::end(&raw mut (*this).property_access_infos_.base),
        ) {
            PropertyAccessInfo::compiler_ctor_PropertyAccessInfo_ref_68478(ret, &raw const (*it.op_arrow()).second);
            return;
        }
        rt::local!(factory, AccessInfoFactory);
        AccessInfoFactory::ctor(factory, this, Self::zone(this));
        AccessInfoFactory::ComputePropertyAccessInfo(ret, factory, map, name, access_mode, handler);
        if Self::tracing_enabled(this) && (*v8_flags.p()).trace_heap_broker_verbose.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                op_shl::<StdoutStream>(
                    op_shl_StdoutStream_MapRef_0(
                        op_shl_i8_array_ref::<StdoutStream, 9>(
                            op_shl_StdoutStream_NameRef_0(
                                op_shl_i8_array_ref::<StdoutStream, 14>(
                                    op_shl_StdoutStream_AccessMode_0(
                                        op_shl_i8_array_ref::<StdoutStream, 32>(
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
                );
            }
        }
        {
            rt::local!(t_3, pair<PropertyAccessTarget, PropertyAccessInfo>);
            pair::<PropertyAccessTarget, PropertyAccessInfo>::ctor_33e1(t_3, &raw mut target, ret);
            unordered_map_e2e3::insert_pair_454e_ref(&raw mut (*this).property_access_infos_.base, t_3);
        }
    }
}

impl ProcessedFeedback {
    pub unsafe fn AsTypeOf(this: *const Self) -> *const TypeOfOpFeedback {
        let _cmp = base_CmpEQImpl_T_T_424_870b5(Self::kTypeOf, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kTypeOf == kind()");
        this as *const TypeOfOpFeedback
    }

    pub unsafe fn AsBinaryOperation(this: *const Self) -> *const BinaryOperationFeedback {
        let _cmp = base_CmpEQImpl_T_T_424_870b5(Self::kBinaryOperation, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kBinaryOperation == kind()");
        this as *const BinaryOperationFeedback
    }

    pub unsafe fn AsCall(this: *const Self) -> *const CallFeedback {
        let _cmp = base_CmpEQImpl_T_T_424_870b5(Self::kCall, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kCall == kind()");
        this as *const CallFeedback
    }

    pub unsafe fn AsCompareOperation(this: *const Self) -> *const CompareOperationFeedback {
        let _cmp = base_CmpEQImpl_T_T_424_870b5(Self::kCompareOperation, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kCompareOperation == kind()");
        this as *const CompareOperationFeedback
    }

    pub unsafe fn AsElementAccess(this: *const Self) -> *const ElementAccessFeedback {
        let _cmp = base_CmpEQImpl_T_T_424_870b5(Self::kElementAccess, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kElementAccess == kind()");
        this as *const ElementAccessFeedback
    }

    pub unsafe fn AsForIn(this: *const Self) -> *const ForInFeedback {
        let _cmp = base_CmpEQImpl_T_T_424_870b5(Self::kForIn, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kForIn == kind()");
        this as *const ForInFeedback
    }

    pub unsafe fn AsGlobalAccess(this: *const Self) -> *const GlobalAccessFeedback {
        let _cmp = base_CmpEQImpl_T_T_424_870b5(Self::kGlobalAccess, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kGlobalAccess == kind()");
        this as *const GlobalAccessFeedback
    }

    pub unsafe fn AsInstanceOf(this: *const Self) -> *const InstanceOfFeedback {
        let _cmp = base_CmpEQImpl_T_T_424_870b5(Self::kInstanceOf, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kInstanceOf == kind()");
        this as *const InstanceOfFeedback
    }

    pub unsafe fn AsJumpLoop(this: *const Self) -> *const JumpLoopFeedback {
        let _cmp = base_CmpEQImpl_T_T_424_870b5(Self::kJumpLoop, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kJumpLoop == kind()");
        this as *const JumpLoopFeedback
    }

    pub unsafe fn AsNamedAccess(this: *const Self) -> *const NamedAccessFeedback {
        let _cmp = base_CmpEQImpl_T_T_424_870b5(Self::kNamedAccess, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kNamedAccess == kind()");
        this as *const NamedAccessFeedback
    }

    pub unsafe fn AsProxy(this: *const Self) -> *const ProxyFeedback {
        let _cmp = base_CmpEQImpl_T_T_424_870b5(Self::kProxy, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kProxy == kind()");
        this as *const ProxyFeedback
    }

    pub unsafe fn AsHomomorphicPropertyAccess(this: *const Self) -> *const HomomorphicPropertyAccessFeedback {
        let _cmp = base_CmpEQImpl_T_T_424_870b5(Self::kHomomorphicPropertyAccess, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kHomomorphicPropertyAccess == kind()");
        this as *const HomomorphicPropertyAccessFeedback
    }

    pub unsafe fn AsMegaDOMPropertyAccess(this: *const Self) -> *const MegaDOMPropertyAccessFeedback {
        let _cmp = base_CmpEQImpl_T_T_424_870b5(Self::kMegaDOMPropertyAccess, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kMegaDOMPropertyAccess == kind()");
        this as *const MegaDOMPropertyAccessFeedback
    }

    pub unsafe fn AsLiteral(this: *const Self) -> *const LiteralFeedback {
        let _cmp = base_CmpEQImpl_T_T_424_870b5(Self::kLiteral, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kLiteral == kind()");
        this as *const LiteralFeedback
    }

    pub unsafe fn AsRegExpLiteral(this: *const Self) -> *const RegExpLiteralFeedback {
        let _cmp = base_CmpEQImpl_T_T_424_870b5(Self::kRegExpLiteral, (*this).kind());
        rt::check!(_cmp, V8_Fatal, c"kRegExpLiteral == kind()");
        this as *const RegExpLiteralFeedback
    }

    pub unsafe fn AsTemplateObject(this: *const Self) -> *const TemplateObjectFeedback {
        let _cmp = base_CmpEQImpl_T_T_424_870b5(Self::kTemplateObject, (*this).kind());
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
    pub handler: OptionalRef<ObjectRef>,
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
                ObjectRef::object(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                    &mut (*pair).handler.compiler_op_arrow_const_e4f7d(),
                ))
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
            && op_eq_T::<ObjectRef>((*lhs).handler, (*rhs).handler)
    }
}

pub type GetOrCreateDataFlag = u32;
/// If set, a failure to create the data object results in a crash.
pub const kCrashOnError: GetOrCreateDataFlag = 1 << 0;
/// If set, data construction assumes that the given object is protected by
/// a memory fence (e.g. acquire-release) and thus fields required for
/// construction (like Object::map) are safe to read. The protection can
/// extend to some other situations as well.
pub const kAssumeMemoryFence: GetOrCreateDataFlag = 1 << 1;

#[inline]
pub unsafe fn op_or(lhs: GetOrCreateDataFlag, rhs: GetOrCreateDataFlag) -> Flags<u32, u32> {
    base_op_or_T_T_bc933(Flags::<u32, u32>::base_new_T_a7beb(lhs), rhs)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSHeapBroker {
    pub isolate_: *mut Isolate,
    pub cage_base_: PtrComprCageBase,
    pub zone_: *mut Zone,
    pub target_native_context_: OptionalRef<NativeContextRef>,
    pub refs_: *mut RefsMap,
    pub root_index_map_: RootIndexMap,
    pub mode_: JSHeapBroker_BrokerMode,
    pub tracing_enabled_: bool,
    pub code_kind_: CodeKind,
    pub ph_: unique_ptr_PersistentHandles,
    pub local_isolate_: *mut LocalIsolate,
    /// The CanonicalHandlesMap is owned by the compilation info.
    pub canonical_handles_: *mut internal_IdentityMap_77165<*mut usize>,
    pub trace_indentation_: u32,
    pub js_function_cache_worklist_: *mut JSFunctionData,
    pub is_draining_js_function_cache_worklist_: bool,
    pub feedback_: ZoneUnorderedMap_FeedbackSource_7de8,
    pub property_access_infos_: ZoneUnorderedMap_0fd0,
    pub undefined_value_: OptionalRef<HeapObjectRef>,
    pub the_hole_value_: OptionalRef<HeapObjectRef>,
    pub null_value_: OptionalRef<HeapObjectRef>,
    pub true_value_: OptionalRef<HeapObjectRef>,
    pub false_value_: OptionalRef<HeapObjectRef>,
    pub empty_string_: OptionalRef<InternalizedStringRef>,
    pub prototype_string_: OptionalRef<InternalizedStringRef>,
    pub name_string_: OptionalRef<InternalizedStringRef>,
    pub length_string_: OptionalRef<InternalizedStringRef>,
    pub byte_array_map_: OptionalRef<MapRef>,
    pub fixed_array_map_: OptionalRef<MapRef>,
    pub fixed_cow_array_map_: OptionalRef<MapRef>,
    pub fixed_double_array_map_: OptionalRef<MapRef>,
    pub hash_table_map_: OptionalRef<MapRef>,
    pub symbol_map_: OptionalRef<MapRef>,
    pub seq_one_byte_string_map_: OptionalRef<MapRef>,
    pub internalized_one_byte_string_map_: OptionalRef<MapRef>,
    pub shared_function_info_map_: OptionalRef<MapRef>,
    pub cell_map_: OptionalRef<MapRef>,
    pub global_property_cell_map_: OptionalRef<MapRef>,
    pub heap_number_map_: OptionalRef<MapRef>,
    pub transition_array_map_: OptionalRef<MapRef>,
    pub property_array_map_: OptionalRef<MapRef>,
    pub weak_fixed_array_map_: OptionalRef<MapRef>,
    pub empty_enum_cache_: OptionalRef<HeapObjectRef>,
    pub empty_scope_info_: OptionalRef<ScopeInfoRef>,
    pub empty_property_array_: OptionalRef<HeapObjectRef>,
    pub empty_fixed_array_: OptionalRef<FixedArrayRef>,
    pub empty_descriptor_array_: OptionalRef<DescriptorArrayRef>,
    pub empty_weak_array_list_: OptionalRef<HeapObjectRef>,
    pub invalid_prototype_validity_cell_: OptionalRef<CellRef>,
    pub many_closures_cell_: OptionalRef<FeedbackCellRef>,
    pub arguments_marker_: OptionalRef<HeapObjectRef>,
    pub exception_: OptionalRef<HeapObjectRef>,
    pub hash_table_hole_value_: OptionalRef<HeapObjectRef>,
    pub optimized_out_: OptionalRef<HeapObjectRef>,
    pub promise_hole_value_: OptionalRef<HeapObjectRef>,
    pub property_cell_hole_value_: OptionalRef<HeapObjectRef>,
    pub stale_register_: OptionalRef<HeapObjectRef>,
    pub termination_exception_: OptionalRef<HeapObjectRef>,
    pub tdz_hole_value_: OptionalRef<HeapObjectRef>,
    pub uninitialized_value_: OptionalRef<HeapObjectRef>,
    pub meta_map_: OptionalRef<MapRef>,
    pub weak_homomorphic_fixed_array_map_: OptionalRef<MapRef>,
    pub free_space_map_: OptionalRef<MapRef>,
    pub one_pointer_filler_map_: OptionalRef<MapRef>,
    pub two_pointer_filler_map_: OptionalRef<MapRef>,
    pub accessor_info_map_: OptionalRef<MapRef>,
    pub array_list_map_: OptionalRef<MapRef>,
    pub bigint_map_: OptionalRef<MapRef>,
    pub closure_feedback_cell_array_map_: OptionalRef<MapRef>,
    pub context_cell_map_: OptionalRef<MapRef>,
    pub coverage_info_map_: OptionalRef<MapRef>,
    pub dictionary_template_info_map_: OptionalRef<MapRef>,
    pub double_string_cache_map_: OptionalRef<MapRef>,
    pub feedback_metadata_map_: OptionalRef<MapRef>,
    pub feedback_vector_map_: OptionalRef<MapRef>,
    pub foreign_map_: OptionalRef<MapRef>,
    pub hash_seed_wrapper_map_: OptionalRef<MapRef>,
    pub function_template_info_map_: OptionalRef<MapRef>,
    pub global_dictionary_map_: OptionalRef<MapRef>,
    pub interceptor_info_map_: OptionalRef<MapRef>,
    pub many_closures_cell_map_: OptionalRef<MapRef>,
    pub mega_dom_handler_map_: OptionalRef<MapRef>,
    pub module_info_map_: OptionalRef<MapRef>,
    pub name_dictionary_map_: OptionalRef<MapRef>,
    pub name_to_index_hash_table_map_: OptionalRef<MapRef>,
    pub no_closures_cell_map_: OptionalRef<MapRef>,
    pub number_dictionary_map_: OptionalRef<MapRef>,
    pub object_boilerplate_description_map_: OptionalRef<MapRef>,
    pub object_template_info_map_: OptionalRef<MapRef>,
    pub one_closure_cell_map_: OptionalRef<MapRef>,
    pub ordered_hash_map_map_: OptionalRef<MapRef>,
    pub ordered_hash_set_map_: OptionalRef<MapRef>,
    pub ordered_name_dictionary_map_: OptionalRef<MapRef>,
    pub preparse_data_map_: OptionalRef<MapRef>,
    pub regexp_match_info_map_: OptionalRef<MapRef>,
    pub registered_symbol_table_map_: OptionalRef<MapRef>,
    pub scope_info_map_: OptionalRef<MapRef>,
    pub script_context_table_map_: OptionalRef<MapRef>,
    pub sloppy_arguments_elements_map_: OptionalRef<MapRef>,
    pub simple_name_dictionary_map_: OptionalRef<MapRef>,
    pub simple_number_dictionary_map_: OptionalRef<MapRef>,
    pub small_ordered_hash_map_map_: OptionalRef<MapRef>,
    pub small_ordered_hash_set_map_: OptionalRef<MapRef>,
    pub small_ordered_name_dictionary_map_: OptionalRef<MapRef>,
    pub source_text_module_map_: OptionalRef<MapRef>,
    pub swiss_name_dictionary_map_: OptionalRef<MapRef>,
    pub synthetic_module_map_: OptionalRef<MapRef>,
    pub wasm_func_ref_map_: OptionalRef<MapRef>,
    pub wasm_null_map_: OptionalRef<MapRef>,
    pub wasm_resume_data_map_: OptionalRef<MapRef>,
    pub wasm_continuation_object_map_: OptionalRef<MapRef>,
    pub wasm_stack_object_map_: OptionalRef<MapRef>,
    pub wasm_type_info_map_: OptionalRef<MapRef>,
    pub weak_array_list_map_: OptionalRef<MapRef>,
    pub ephemeron_hash_table_map_: OptionalRef<MapRef>,
    pub embedder_data_array_map_: OptionalRef<MapRef>,
    pub weak_cell_map_: OptionalRef<MapRef>,
    pub uninitialized_heap_number_map_: OptionalRef<MapRef>,
    pub atom_regexp_data_map_: OptionalRef<MapRef>,
    pub code_map_: OptionalRef<MapRef>,
    pub debug_info_map_: OptionalRef<MapRef>,
    pub instruction_stream_map_: OptionalRef<MapRef>,
    pub interpreter_data_map_: OptionalRef<MapRef>,
    pub ir_regexp_data_map_: OptionalRef<MapRef>,
    pub protected_fixed_array_map_: OptionalRef<MapRef>,
    pub protected_weak_fixed_array_map_: OptionalRef<MapRef>,
    pub regexp_data_map_: OptionalRef<MapRef>,
    pub shared_function_info_wrapper_map_: OptionalRef<MapRef>,
    pub trusted_foreign_map_: OptionalRef<MapRef>,
    pub trusted_weak_fixed_array_map_: OptionalRef<MapRef>,
    pub wasm_capi_function_data_map_: OptionalRef<MapRef>,
    pub wasm_dispatch_table_map_: OptionalRef<MapRef>,
    pub wasm_dispatch_table_for_imports_map_: OptionalRef<MapRef>,
    pub wasm_exported_function_data_map_: OptionalRef<MapRef>,
    pub wasm_import_data_map_: OptionalRef<MapRef>,
    pub wasm_internal_function_map_: OptionalRef<MapRef>,
    pub wasm_suspender_object_map_: OptionalRef<MapRef>,
    pub wasm_trusted_instance_data_map_: OptionalRef<MapRef>,
    pub bytecode_array_map_: OptionalRef<MapRef>,
    pub trusted_byte_array_map_: OptionalRef<MapRef>,
    pub trusted_fixed_array_map_: OptionalRef<MapRef>,
    pub uncompiled_data_without_preparse_data_map_: OptionalRef<MapRef>,
    pub uncompiled_data_with_preparse_data_map_: OptionalRef<MapRef>,
    pub uncompiled_data_without_preparse_data_with_job_map_: OptionalRef<MapRef>,
    pub uncompiled_data_with_preparse_data_and_job_map_: OptionalRef<MapRef>,
    pub seq_two_byte_string_map_: OptionalRef<MapRef>,
    pub cons_two_byte_string_map_: OptionalRef<MapRef>,
    pub cons_one_byte_string_map_: OptionalRef<MapRef>,
    pub thin_two_byte_string_map_: OptionalRef<MapRef>,
    pub thin_one_byte_string_map_: OptionalRef<MapRef>,
    pub sliced_two_byte_string_map_: OptionalRef<MapRef>,
    pub sliced_one_byte_string_map_: OptionalRef<MapRef>,
    pub external_two_byte_string_map_: OptionalRef<MapRef>,
    pub external_one_byte_string_map_: OptionalRef<MapRef>,
    pub internalized_two_byte_string_map_: OptionalRef<MapRef>,
    pub external_internalized_two_byte_string_map_: OptionalRef<MapRef>,
    pub external_internalized_one_byte_string_map_: OptionalRef<MapRef>,
    pub uncached_external_internalized_two_byte_string_map_: OptionalRef<MapRef>,
    pub uncached_external_internalized_one_byte_string_map_: OptionalRef<MapRef>,
    pub uncached_external_two_byte_string_map_: OptionalRef<MapRef>,
    pub uncached_external_one_byte_string_map_: OptionalRef<MapRef>,
    pub shared_seq_one_byte_string_map_: OptionalRef<MapRef>,
    pub shared_seq_two_byte_string_map_: OptionalRef<MapRef>,
    pub shared_external_one_byte_string_map_: OptionalRef<MapRef>,
    pub shared_external_two_byte_string_map_: OptionalRef<MapRef>,
    pub shared_uncached_external_one_byte_string_map_: OptionalRef<MapRef>,
    pub shared_uncached_external_two_byte_string_map_: OptionalRef<MapRef>,
    pub undefined_map_: OptionalRef<MapRef>,
    pub null_map_: OptionalRef<MapRef>,
    pub boolean_map_: OptionalRef<MapRef>,
    pub hole_map_: OptionalRef<MapRef>,
    pub descriptor_array_map_: OptionalRef<MapRef>,
    pub on_heap_basic_block_profiler_data_map_: OptionalRef<MapRef>,
    pub turbofan_bitset_type_map_: OptionalRef<MapRef>,
    pub turbofan_union_type_map_: OptionalRef<MapRef>,
    pub turbofan_range_type_map_: OptionalRef<MapRef>,
    pub turbofan_heap_constant_type_map_: OptionalRef<MapRef>,
    pub turbofan_other_number_constant_type_map_: OptionalRef<MapRef>,
    pub turboshaft_word32range_type_map_: OptionalRef<MapRef>,
    pub turboshaft_word32set_type_map_: OptionalRef<MapRef>,
    pub turboshaft_word64range_type_map_: OptionalRef<MapRef>,
    pub turboshaft_word64set_type_map_: OptionalRef<MapRef>,
    pub turboshaft_float64range_type_map_: OptionalRef<MapRef>,
    pub turboshaft_float64set_type_map_: OptionalRef<MapRef>,
    pub sort_state_map_: OptionalRef<MapRef>,
    pub wasm_fast_api_call_data_map_: OptionalRef<MapRef>,
    pub wasm_string_view_iter_map_: OptionalRef<MapRef>,
    pub empty_byte_array_: OptionalRef<HeapObjectRef>,
    pub empty_object_boilerplate_description_: OptionalRef<ObjectBoilerplateDescriptionRef>,
    pub empty_array_boilerplate_description_: OptionalRef<ArrayBoilerplateDescriptionRef>,
    pub empty_closure_feedback_cell_array_: OptionalRef<HeapObjectRef>,
    pub empty_slow_element_dictionary_: OptionalRef<HeapObjectRef>,
    pub empty_ordered_hash_map_: OptionalRef<HeapObjectRef>,
    pub empty_ordered_hash_set_: OptionalRef<HeapObjectRef>,
    pub empty_feedback_metadata_: OptionalRef<HeapObjectRef>,
    pub empty_property_dictionary_: OptionalRef<HeapObjectRef>,
    pub empty_ordered_property_dictionary_: OptionalRef<HeapObjectRef>,
    pub empty_swiss_property_dictionary_: OptionalRef<HeapObjectRef>,
    pub noop_named_interceptor_info_: OptionalRef<HeapObjectRef>,
    pub noop_indexed_interceptor_info_: OptionalRef<HeapObjectRef>,
    pub empty_array_list_: OptionalRef<HeapObjectRef>,
    pub empty_weak_fixed_array_: OptionalRef<HeapObjectRef>,
    pub nan_value_: OptionalRef<HeapNumberRef>,
    pub undefined_nan_value_: OptionalRef<HeapNumberRef>,
    pub hole_nan_value_: OptionalRef<HeapNumberRef>,
    pub infinity_value_: OptionalRef<HeapNumberRef>,
    pub minus_zero_value_: OptionalRef<HeapNumberRef>,
    pub minus_infinity_value_: OptionalRef<HeapNumberRef>,
    pub max_safe_integer_: OptionalRef<HeapNumberRef>,
    pub max_uint_32_: OptionalRef<HeapNumberRef>,
    pub smi_min_value_: OptionalRef<HeapNumberRef>,
    pub smi_max_value_plus_one_: OptionalRef<HeapNumberRef>,
    pub self_reference_marker_: OptionalRef<HeapObjectRef>,
    pub basic_block_counters_marker_: OptionalRef<HeapObjectRef>,
    pub global_this_binding_scope_info_: OptionalRef<ScopeInfoRef>,
    pub empty_function_scope_info_: OptionalRef<ScopeInfoRef>,
    pub native_scope_info_: OptionalRef<ScopeInfoRef>,
    pub shadow_realm_scope_info_: OptionalRef<ScopeInfoRef>,
    pub empty_symbol_table_: OptionalRef<HeapObjectRef>,
    pub undefined_context_cell_: OptionalRef<ContextCellRef>,
    pub hash_seed_: OptionalRef<HeapObjectRef>,
    pub preallocated_number_string_table_: OptionalRef<FixedArrayRef>,
    pub wasm_null_: OptionalRef<HeapObjectRef>,
    pub enumerable_string_: OptionalRef<InternalizedStringRef>,
    pub configurable_string_: OptionalRef<InternalizedStringRef>,
    pub value_string_: OptionalRef<InternalizedStringRef>,
    pub writable_string_: OptionalRef<InternalizedStringRef>,
    pub adoptText_string_: OptionalRef<InternalizedStringRef>,
    pub approximatelySign_string_: OptionalRef<InternalizedStringRef>,
    pub baseName_string_: OptionalRef<InternalizedStringRef>,
    pub accounting_string_: OptionalRef<InternalizedStringRef>,
    pub breakType_string_: OptionalRef<InternalizedStringRef>,
    pub calendars_string_: OptionalRef<InternalizedStringRef>,
    pub cardinal_string_: OptionalRef<InternalizedStringRef>,
    pub caseFirst_string_: OptionalRef<InternalizedStringRef>,
    pub ceil_string_: OptionalRef<InternalizedStringRef>,
    pub compare_string_: OptionalRef<InternalizedStringRef>,
    pub collation_string_: OptionalRef<InternalizedStringRef>,
    pub collations_string_: OptionalRef<InternalizedStringRef>,
    pub compact_string_: OptionalRef<InternalizedStringRef>,
    pub compactDisplay_string_: OptionalRef<InternalizedStringRef>,
    pub currency_string_: OptionalRef<InternalizedStringRef>,
    pub currencyDisplay_string_: OptionalRef<InternalizedStringRef>,
    pub currencySign_string_: OptionalRef<InternalizedStringRef>,
    pub dateStyle_string_: OptionalRef<InternalizedStringRef>,
    pub dateTimeField_string_: OptionalRef<InternalizedStringRef>,
    pub dayPeriod_string_: OptionalRef<InternalizedStringRef>,
    pub daysDisplay_string_: OptionalRef<InternalizedStringRef>,
    pub decimal_string_: OptionalRef<InternalizedStringRef>,
    pub dialect_string_: OptionalRef<InternalizedStringRef>,
    pub digital_string_: OptionalRef<InternalizedStringRef>,
    pub endRange_string_: OptionalRef<InternalizedStringRef>,
    pub engineering_string_: OptionalRef<InternalizedStringRef>,
    pub exceptZero_string_: OptionalRef<InternalizedStringRef>,
    pub expand_string_: OptionalRef<InternalizedStringRef>,
    pub exponentInteger_string_: OptionalRef<InternalizedStringRef>,
    pub exponentMinusSign_string_: OptionalRef<InternalizedStringRef>,
    pub exponentSeparator_string_: OptionalRef<InternalizedStringRef>,
    pub fallback_string_: OptionalRef<InternalizedStringRef>,
    pub first_string_: OptionalRef<InternalizedStringRef>,
    pub firstDay_string_: OptionalRef<InternalizedStringRef>,
    pub firstDayOfWeek_string_: OptionalRef<InternalizedStringRef>,
    pub floor_string_: OptionalRef<InternalizedStringRef>,
    pub format_string_: OptionalRef<InternalizedStringRef>,
    pub formatMatcher_string_: OptionalRef<InternalizedStringRef>,
    pub fraction_string_: OptionalRef<InternalizedStringRef>,
    pub fractionalDigits_string_: OptionalRef<InternalizedStringRef>,
    pub fractionalSecond_string_: OptionalRef<InternalizedStringRef>,
    pub full_string_: OptionalRef<InternalizedStringRef>,
    pub granularity_string_: OptionalRef<InternalizedStringRef>,
    pub grapheme_string_: OptionalRef<InternalizedStringRef>,
    pub group_string_: OptionalRef<InternalizedStringRef>,
    pub h11_string_: OptionalRef<InternalizedStringRef>,
    pub h12_string_: OptionalRef<InternalizedStringRef>,
    pub h23_string_: OptionalRef<InternalizedStringRef>,
    pub h24_string_: OptionalRef<InternalizedStringRef>,
    pub halfCeil_string_: OptionalRef<InternalizedStringRef>,
    pub halfEven_string_: OptionalRef<InternalizedStringRef>,
    pub halfExpand_string_: OptionalRef<InternalizedStringRef>,
    pub halfFloor_string_: OptionalRef<InternalizedStringRef>,
    pub halfTrunc_string_: OptionalRef<InternalizedStringRef>,
    pub hour12_string_: OptionalRef<InternalizedStringRef>,
    pub hourCycle_string_: OptionalRef<InternalizedStringRef>,
    pub hourCycles_string_: OptionalRef<InternalizedStringRef>,
    pub hoursDisplay_string_: OptionalRef<InternalizedStringRef>,
    pub ideo_string_: OptionalRef<InternalizedStringRef>,
    pub ignorePunctuation_string_: OptionalRef<InternalizedStringRef>,
    pub Invalid_Date_string_: OptionalRef<InternalizedStringRef>,
    pub integer_string_: OptionalRef<InternalizedStringRef>,
    pub isWordLike_string_: OptionalRef<InternalizedStringRef>,
    pub kana_string_: OptionalRef<InternalizedStringRef>,
    pub language_string_: OptionalRef<InternalizedStringRef>,
    pub languageDisplay_string_: OptionalRef<InternalizedStringRef>,
    pub lessPrecision_string_: OptionalRef<InternalizedStringRef>,
    pub letter_string_: OptionalRef<InternalizedStringRef>,
    pub list_string_: OptionalRef<InternalizedStringRef>,
    pub literal_string_: OptionalRef<InternalizedStringRef>,
    pub locale_string_: OptionalRef<InternalizedStringRef>,
    pub localeMatcher_string_: OptionalRef<InternalizedStringRef>,
    pub loose_string_: OptionalRef<InternalizedStringRef>,
    pub lower_string_: OptionalRef<InternalizedStringRef>,
    pub ltr_string_: OptionalRef<InternalizedStringRef>,
    pub maximumFractionDigits_string_: OptionalRef<InternalizedStringRef>,
    pub maximumSignificantDigits_string_: OptionalRef<InternalizedStringRef>,
    pub microsecondsDisplay_string_: OptionalRef<InternalizedStringRef>,
    pub millisecondsDisplay_string_: OptionalRef<InternalizedStringRef>,
    pub min2_string_: OptionalRef<InternalizedStringRef>,
    pub minimalDays_string_: OptionalRef<InternalizedStringRef>,
    pub minimumFractionDigits_string_: OptionalRef<InternalizedStringRef>,
    pub minimumIntegerDigits_string_: OptionalRef<InternalizedStringRef>,
    pub minimumSignificantDigits_string_: OptionalRef<InternalizedStringRef>,
    pub minus_0_: OptionalRef<InternalizedStringRef>,
    pub minusSign_string_: OptionalRef<InternalizedStringRef>,
    pub minutesDisplay_string_: OptionalRef<InternalizedStringRef>,
    pub monthsDisplay_string_: OptionalRef<InternalizedStringRef>,
    pub morePrecision_string_: OptionalRef<InternalizedStringRef>,
    pub nan_string_: OptionalRef<InternalizedStringRef>,
    pub nanosecondsDisplay_string_: OptionalRef<InternalizedStringRef>,
    pub narrowSymbol_string_: OptionalRef<InternalizedStringRef>,
    pub negative_string_: OptionalRef<InternalizedStringRef>,
    pub never_string_: OptionalRef<InternalizedStringRef>,
    pub none_string_: OptionalRef<InternalizedStringRef>,
    pub notation_string_: OptionalRef<InternalizedStringRef>,
    pub normal_string_: OptionalRef<InternalizedStringRef>,
    pub numberingSystem_string_: OptionalRef<InternalizedStringRef>,
    pub numberingSystems_string_: OptionalRef<InternalizedStringRef>,
    pub numeric_string_: OptionalRef<InternalizedStringRef>,
    pub ordinal_string_: OptionalRef<InternalizedStringRef>,
    pub percentSign_string_: OptionalRef<InternalizedStringRef>,
    pub plusSign_string_: OptionalRef<InternalizedStringRef>,
    pub quarter_string_: OptionalRef<InternalizedStringRef>,
    pub region_string_: OptionalRef<InternalizedStringRef>,
    pub relatedYear_string_: OptionalRef<InternalizedStringRef>,
    pub roundingPriority_string_: OptionalRef<InternalizedStringRef>,
    pub rtl_string_: OptionalRef<InternalizedStringRef>,
    pub scientific_string_: OptionalRef<InternalizedStringRef>,
    pub secondsDisplay_string_: OptionalRef<InternalizedStringRef>,
    pub segment_string_: OptionalRef<InternalizedStringRef>,
    pub SegmentIterator_string_: OptionalRef<InternalizedStringRef>,
    pub Segments_string_: OptionalRef<InternalizedStringRef>,
    pub sensitivity_string_: OptionalRef<InternalizedStringRef>,
    pub sep_string_: OptionalRef<InternalizedStringRef>,
    pub shared_string_: OptionalRef<InternalizedStringRef>,
    pub signDisplay_string_: OptionalRef<InternalizedStringRef>,
    pub standard_string_: OptionalRef<InternalizedStringRef>,
    pub startRange_string_: OptionalRef<InternalizedStringRef>,
    pub strict_string_: OptionalRef<InternalizedStringRef>,
    pub stripIfInteger_string_: OptionalRef<InternalizedStringRef>,
    pub style_string_: OptionalRef<InternalizedStringRef>,
    pub term_string_: OptionalRef<InternalizedStringRef>,
    pub textInfo_string_: OptionalRef<InternalizedStringRef>,
    pub timeStyle_string_: OptionalRef<InternalizedStringRef>,
    pub timeZones_string_: OptionalRef<InternalizedStringRef>,
    pub trailingZeroDisplay_string_: OptionalRef<InternalizedStringRef>,
    pub trunc_string_: OptionalRef<InternalizedStringRef>,
    pub two_digit_string_: OptionalRef<InternalizedStringRef>,
    pub type_string_: OptionalRef<InternalizedStringRef>,
    pub unknown_string_: OptionalRef<InternalizedStringRef>,
    pub upper_string_: OptionalRef<InternalizedStringRef>,
    pub usage_string_: OptionalRef<InternalizedStringRef>,
    pub useGrouping_string_: OptionalRef<InternalizedStringRef>,
    pub unitDisplay_string_: OptionalRef<InternalizedStringRef>,
    pub variants_string_: OptionalRef<InternalizedStringRef>,
    pub weekday_string_: OptionalRef<InternalizedStringRef>,
    pub weekend_string_: OptionalRef<InternalizedStringRef>,
    pub weeksDisplay_string_: OptionalRef<InternalizedStringRef>,
    pub weekInfo_string_: OptionalRef<InternalizedStringRef>,
    pub yearName_string_: OptionalRef<InternalizedStringRef>,
    pub yearsDisplay_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_nul_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_soh_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_stx_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_etx_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_eot_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_enq_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_ack_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_bel_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_bs_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_ht_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_lf_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_vt_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_ff_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_cr_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_so_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_si_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_dle_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_dc1_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_dc2_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_dc3_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_dc4_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_nak_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_syn_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_etb_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_can_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_em_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_sub_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_esc_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_fs_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_gs_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_rs_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_us_string_: OptionalRef<InternalizedStringRef>,
    pub space_string_: OptionalRef<InternalizedStringRef>,
    pub exclamation_mark_string_: OptionalRef<InternalizedStringRef>,
    pub double_quotes_string_: OptionalRef<InternalizedStringRef>,
    pub hash_string_: OptionalRef<InternalizedStringRef>,
    pub dollar_string_: OptionalRef<InternalizedStringRef>,
    pub percent_sign_string_: OptionalRef<InternalizedStringRef>,
    pub ampersand_string_: OptionalRef<InternalizedStringRef>,
    pub single_quote_string_: OptionalRef<InternalizedStringRef>,
    pub open_parenthesis_string_: OptionalRef<InternalizedStringRef>,
    pub close_parenthesis_string_: OptionalRef<InternalizedStringRef>,
    pub asterisk_string_: OptionalRef<InternalizedStringRef>,
    pub plus_string_: OptionalRef<InternalizedStringRef>,
    pub comma_string_: OptionalRef<InternalizedStringRef>,
    pub minus_string_: OptionalRef<InternalizedStringRef>,
    pub dot_string_: OptionalRef<InternalizedStringRef>,
    pub slash_string_: OptionalRef<InternalizedStringRef>,
    pub zero_string_: OptionalRef<InternalizedStringRef>,
    pub one_string_: OptionalRef<InternalizedStringRef>,
    pub two_string_: OptionalRef<InternalizedStringRef>,
    pub three_string_: OptionalRef<InternalizedStringRef>,
    pub four_string_: OptionalRef<InternalizedStringRef>,
    pub five_string_: OptionalRef<InternalizedStringRef>,
    pub six_string_: OptionalRef<InternalizedStringRef>,
    pub seven_string_: OptionalRef<InternalizedStringRef>,
    pub eight_string_: OptionalRef<InternalizedStringRef>,
    pub nine_string_: OptionalRef<InternalizedStringRef>,
    pub colon_string_: OptionalRef<InternalizedStringRef>,
    pub semicolon_string_: OptionalRef<InternalizedStringRef>,
    pub less_than_string_: OptionalRef<InternalizedStringRef>,
    pub equals_string_: OptionalRef<InternalizedStringRef>,
    pub greater_than_string_: OptionalRef<InternalizedStringRef>,
    pub question_mark_string_: OptionalRef<InternalizedStringRef>,
    pub at_sign_string_: OptionalRef<InternalizedStringRef>,
    pub A_string_: OptionalRef<InternalizedStringRef>,
    pub B_string_: OptionalRef<InternalizedStringRef>,
    pub C_string_: OptionalRef<InternalizedStringRef>,
    pub D_string_: OptionalRef<InternalizedStringRef>,
    pub E_string_: OptionalRef<InternalizedStringRef>,
    pub F_string_: OptionalRef<InternalizedStringRef>,
    pub G_string_: OptionalRef<InternalizedStringRef>,
    pub H_string_: OptionalRef<InternalizedStringRef>,
    pub I_string_: OptionalRef<InternalizedStringRef>,
    pub J_string_: OptionalRef<InternalizedStringRef>,
    pub K_string_: OptionalRef<InternalizedStringRef>,
    pub L_string_: OptionalRef<InternalizedStringRef>,
    pub M_string_: OptionalRef<InternalizedStringRef>,
    pub N_string_: OptionalRef<InternalizedStringRef>,
    pub O_string_: OptionalRef<InternalizedStringRef>,
    pub P_string_: OptionalRef<InternalizedStringRef>,
    pub Q_string_: OptionalRef<InternalizedStringRef>,
    pub R_string_: OptionalRef<InternalizedStringRef>,
    pub S_string_: OptionalRef<InternalizedStringRef>,
    pub T_string_: OptionalRef<InternalizedStringRef>,
    pub U_string_: OptionalRef<InternalizedStringRef>,
    pub V_string_: OptionalRef<InternalizedStringRef>,
    pub W_string_: OptionalRef<InternalizedStringRef>,
    pub X_string_: OptionalRef<InternalizedStringRef>,
    pub Y_string_: OptionalRef<InternalizedStringRef>,
    pub Z_string_: OptionalRef<InternalizedStringRef>,
    pub open_bracket_string_: OptionalRef<InternalizedStringRef>,
    pub backslash_string_: OptionalRef<InternalizedStringRef>,
    pub close_bracket_string_: OptionalRef<InternalizedStringRef>,
    pub caret_string_: OptionalRef<InternalizedStringRef>,
    pub underscore_string_: OptionalRef<InternalizedStringRef>,
    pub backtick_string_: OptionalRef<InternalizedStringRef>,
    pub a_string_: OptionalRef<InternalizedStringRef>,
    pub b_string_: OptionalRef<InternalizedStringRef>,
    pub c_string_: OptionalRef<InternalizedStringRef>,
    pub d_string_: OptionalRef<InternalizedStringRef>,
    pub e_string_: OptionalRef<InternalizedStringRef>,
    pub f_string_: OptionalRef<InternalizedStringRef>,
    pub g_string_: OptionalRef<InternalizedStringRef>,
    pub h_string_: OptionalRef<InternalizedStringRef>,
    pub i_string_: OptionalRef<InternalizedStringRef>,
    pub j_string_: OptionalRef<InternalizedStringRef>,
    pub k_string_: OptionalRef<InternalizedStringRef>,
    pub l_string_: OptionalRef<InternalizedStringRef>,
    pub m_string_: OptionalRef<InternalizedStringRef>,
    pub n_string_: OptionalRef<InternalizedStringRef>,
    pub o_string_: OptionalRef<InternalizedStringRef>,
    pub p_string_: OptionalRef<InternalizedStringRef>,
    pub q_string_: OptionalRef<InternalizedStringRef>,
    pub r_string_: OptionalRef<InternalizedStringRef>,
    pub s_string_: OptionalRef<InternalizedStringRef>,
    pub t_string_: OptionalRef<InternalizedStringRef>,
    pub u_string_: OptionalRef<InternalizedStringRef>,
    pub v_string_: OptionalRef<InternalizedStringRef>,
    pub w_string_: OptionalRef<InternalizedStringRef>,
    pub x_string_: OptionalRef<InternalizedStringRef>,
    pub y_string_: OptionalRef<InternalizedStringRef>,
    pub z_string_: OptionalRef<InternalizedStringRef>,
    pub open_brace_string_: OptionalRef<InternalizedStringRef>,
    pub pipe_string_: OptionalRef<InternalizedStringRef>,
    pub close_brace_string_: OptionalRef<InternalizedStringRef>,
    pub tilde_string_: OptionalRef<InternalizedStringRef>,
    pub ascii_del_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_80_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_81_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_82_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_83_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_84_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_85_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_86_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_87_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_88_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_89_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_8a_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_8b_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_8c_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_8d_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_8e_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_8f_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_90_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_91_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_92_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_93_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_94_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_95_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_96_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_97_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_98_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_99_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_9a_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_9b_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_9c_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_9d_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_9e_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_9f_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_a0_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_a1_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_a2_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_a3_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_a4_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_a5_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_a6_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_a7_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_a8_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_a9_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_aa_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_ab_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_ac_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_ad_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_ae_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_af_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_b0_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_b1_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_b2_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_b3_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_b4_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_b5_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_b6_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_b7_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_b8_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_b9_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_ba_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_bb_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_bc_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_bd_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_be_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_bf_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_c0_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_c1_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_c2_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_c3_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_c4_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_c5_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_c6_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_c7_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_c8_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_c9_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_ca_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_cb_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_cc_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_cd_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_ce_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_cf_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_d0_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_d1_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_d2_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_d3_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_d4_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_d5_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_d6_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_d7_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_d8_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_d9_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_da_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_db_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_dc_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_dd_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_de_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_df_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_e0_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_e1_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_e2_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_e3_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_e4_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_e5_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_e6_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_e7_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_e8_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_e9_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_ea_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_eb_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_ec_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_ed_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_ee_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_ef_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_f0_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_f1_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_f2_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_f3_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_f4_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_f5_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_f6_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_f7_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_f8_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_f9_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_fa_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_fb_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_fc_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_fd_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_fe_string_: OptionalRef<InternalizedStringRef>,
    pub latin1_ff_string_: OptionalRef<InternalizedStringRef>,
    pub add_string_: OptionalRef<InternalizedStringRef>,
    pub AggregateError_string_: OptionalRef<InternalizedStringRef>,
    pub alphabet_string_: OptionalRef<InternalizedStringRef>,
    pub always_string_: OptionalRef<InternalizedStringRef>,
    pub anonymous_string_: OptionalRef<InternalizedStringRef>,
    pub apply_string_: OptionalRef<InternalizedStringRef>,
    pub Arguments_string_: OptionalRef<InternalizedStringRef>,
    pub arguments_string_: OptionalRef<InternalizedStringRef>,
    pub arguments_to_string_: OptionalRef<InternalizedStringRef>,
    pub Array_string_: OptionalRef<InternalizedStringRef>,
    pub array_to_string_: OptionalRef<InternalizedStringRef>,
    pub ArrayBuffer_string_: OptionalRef<InternalizedStringRef>,
    pub ArrayIterator_string_: OptionalRef<InternalizedStringRef>,
    pub as_string_: OptionalRef<InternalizedStringRef>,
    pub assert_string_: OptionalRef<InternalizedStringRef>,
    pub async_string_: OptionalRef<InternalizedStringRef>,
    pub auto_string_: OptionalRef<InternalizedStringRef>,
    pub BigInt64Array_string_: OptionalRef<InternalizedStringRef>,
    pub BigInt_string_: OptionalRef<InternalizedStringRef>,
    pub bigint_string_: OptionalRef<InternalizedStringRef>,
    pub BigUint64Array_string_: OptionalRef<InternalizedStringRef>,
    pub bind_string_: OptionalRef<InternalizedStringRef>,
    pub blank_string_: OptionalRef<InternalizedStringRef>,
    pub Boolean_string_: OptionalRef<InternalizedStringRef>,
    pub boolean_string_: OptionalRef<InternalizedStringRef>,
    pub boolean_to_string_: OptionalRef<InternalizedStringRef>,
    pub bound__string_: OptionalRef<InternalizedStringRef>,
    pub buffer_string_: OptionalRef<InternalizedStringRef>,
    pub byte_length_string_: OptionalRef<InternalizedStringRef>,
    pub byte_offset_string_: OptionalRef<InternalizedStringRef>,
    pub calendar_string_: OptionalRef<InternalizedStringRef>,
    pub calendarId_string_: OptionalRef<InternalizedStringRef>,
    pub calendarName_string_: OptionalRef<InternalizedStringRef>,
    pub callee_string_: OptionalRef<InternalizedStringRef>,
    pub caller_string_: OptionalRef<InternalizedStringRef>,
    pub cause_string_: OptionalRef<InternalizedStringRef>,
    pub character_string_: OptionalRef<InternalizedStringRef>,
    pub code_string_: OptionalRef<InternalizedStringRef>,
    pub column_string_: OptionalRef<InternalizedStringRef>,
    pub CompileError_string_: OptionalRef<InternalizedStringRef>,
    pub computed_string_: OptionalRef<InternalizedStringRef>,
    pub conjunction_string_: OptionalRef<InternalizedStringRef>,
    pub console_string_: OptionalRef<InternalizedStringRef>,
    pub constrain_string_: OptionalRef<InternalizedStringRef>,
    pub construct_string_: OptionalRef<InternalizedStringRef>,
    pub current_string_: OptionalRef<InternalizedStringRef>,
    pub Date_string_: OptionalRef<InternalizedStringRef>,
    pub date_to_string_: OptionalRef<InternalizedStringRef>,
    pub dateAdd_string_: OptionalRef<InternalizedStringRef>,
    pub dateFromFields_string_: OptionalRef<InternalizedStringRef>,
    pub dateUntil_string_: OptionalRef<InternalizedStringRef>,
    pub day_string_: OptionalRef<InternalizedStringRef>,
    pub dayOfWeek_string_: OptionalRef<InternalizedStringRef>,
    pub dayOfYear_string_: OptionalRef<InternalizedStringRef>,
    pub days_string_: OptionalRef<InternalizedStringRef>,
    pub daysInMonth_string_: OptionalRef<InternalizedStringRef>,
    pub daysInWeek_string_: OptionalRef<InternalizedStringRef>,
    pub daysInYear_string_: OptionalRef<InternalizedStringRef>,
    pub default_string_: OptionalRef<InternalizedStringRef>,
    pub defer_string_: OptionalRef<InternalizedStringRef>,
    pub Deferred_Module_string_: OptionalRef<InternalizedStringRef>,
    pub defineProperty_string_: OptionalRef<InternalizedStringRef>,
    pub deleteProperty_string_: OptionalRef<InternalizedStringRef>,
    pub detached_string_: OptionalRef<InternalizedStringRef>,
    pub direction_string_: OptionalRef<InternalizedStringRef>,
    pub disambiguation_string_: OptionalRef<InternalizedStringRef>,
    pub disjunction_string_: OptionalRef<InternalizedStringRef>,
    pub disposed_string_: OptionalRef<InternalizedStringRef>,
    pub done_string_: OptionalRef<InternalizedStringRef>,
    pub dot_brand_string_: OptionalRef<InternalizedStringRef>,
    pub dot_catch_string_: OptionalRef<InternalizedStringRef>,
    pub dot_default_string_: OptionalRef<InternalizedStringRef>,
    pub dot_for_string_: OptionalRef<InternalizedStringRef>,
    pub dot_generator_object_string_: OptionalRef<InternalizedStringRef>,
    pub dot_home_object_string_: OptionalRef<InternalizedStringRef>,
    pub dot_new_target_string_: OptionalRef<InternalizedStringRef>,
    pub dot_repl_result_string_: OptionalRef<InternalizedStringRef>,
    pub dot_result_string_: OptionalRef<InternalizedStringRef>,
    pub dot_static_home_object_string_: OptionalRef<InternalizedStringRef>,
    pub dot_switch_tag_string_: OptionalRef<InternalizedStringRef>,
    pub dot_this_function_string_: OptionalRef<InternalizedStringRef>,
    pub dotAll_string_: OptionalRef<InternalizedStringRef>,
    pub element_string_: OptionalRef<InternalizedStringRef>,
    pub epochMilliseconds_string_: OptionalRef<InternalizedStringRef>,
    pub epochNanoseconds_string_: OptionalRef<InternalizedStringRef>,
    pub era_string_: OptionalRef<InternalizedStringRef>,
    pub eraYear_string_: OptionalRef<InternalizedStringRef>,
    pub Error_string_: OptionalRef<InternalizedStringRef>,
    pub error_string_: OptionalRef<InternalizedStringRef>,
    pub error_to_string_: OptionalRef<InternalizedStringRef>,
    pub errors_string_: OptionalRef<InternalizedStringRef>,
    pub eval_string_: OptionalRef<InternalizedStringRef>,
    pub EvalError_string_: OptionalRef<InternalizedStringRef>,
    pub exception_string_: OptionalRef<InternalizedStringRef>,
    pub exec_string_: OptionalRef<InternalizedStringRef>,
    pub false_string_: OptionalRef<InternalizedStringRef>,
    pub fields_string_: OptionalRef<InternalizedStringRef>,
    pub FinalizationRegistry_string_: OptionalRef<InternalizedStringRef>,
    pub flags_string_: OptionalRef<InternalizedStringRef>,
    pub Float16Array_string_: OptionalRef<InternalizedStringRef>,
    pub Float32Array_string_: OptionalRef<InternalizedStringRef>,
    pub Float64Array_string_: OptionalRef<InternalizedStringRef>,
    pub fractionalSecondDigits_string_: OptionalRef<InternalizedStringRef>,
    pub from_string_: OptionalRef<InternalizedStringRef>,
    pub function_native_code_string_: OptionalRef<InternalizedStringRef>,
    pub Function_prototype_apply_string_: OptionalRef<InternalizedStringRef>,
    pub Function_prototype_call_string_: OptionalRef<InternalizedStringRef>,
    pub Function_string_: OptionalRef<InternalizedStringRef>,
    pub function_string_: OptionalRef<InternalizedStringRef>,
    pub function_to_string_: OptionalRef<InternalizedStringRef>,
    pub Generator_string_: OptionalRef<InternalizedStringRef>,
    pub get_space_string_: OptionalRef<InternalizedStringRef>,
    pub get_string_: OptionalRef<InternalizedStringRef>,
    pub getOffsetNanosecondsFor_string_: OptionalRef<InternalizedStringRef>,
    pub getOwnPropertyDescriptor_string_: OptionalRef<InternalizedStringRef>,
    pub getPossibleInstantsFor_string_: OptionalRef<InternalizedStringRef>,
    pub getPrototypeOf_string_: OptionalRef<InternalizedStringRef>,
    pub getTimeZoneTransition_string_: OptionalRef<InternalizedStringRef>,
    pub global_string_: OptionalRef<InternalizedStringRef>,
    pub globalThis_string_: OptionalRef<InternalizedStringRef>,
    pub groups_string_: OptionalRef<InternalizedStringRef>,
    pub growable_string_: OptionalRef<InternalizedStringRef>,
    pub has_string_: OptionalRef<InternalizedStringRef>,
    pub hasIndices_string_: OptionalRef<InternalizedStringRef>,
    pub hour_string_: OptionalRef<InternalizedStringRef>,
    pub hours_string_: OptionalRef<InternalizedStringRef>,
    pub hoursInDay_string_: OptionalRef<InternalizedStringRef>,
    pub id_string_: OptionalRef<InternalizedStringRef>,
    pub ignoreCase_string_: OptionalRef<InternalizedStringRef>,
    pub illegal_access_string_: OptionalRef<InternalizedStringRef>,
    pub illegal_argument_string_: OptionalRef<InternalizedStringRef>,
    pub immutable_string_: OptionalRef<InternalizedStringRef>,
    pub index_string_: OptionalRef<InternalizedStringRef>,
    pub indices_string_: OptionalRef<InternalizedStringRef>,
    pub Infinity_string_: OptionalRef<InternalizedStringRef>,
    pub infinity_string_: OptionalRef<InternalizedStringRef>,
    pub inLeapYear_string_: OptionalRef<InternalizedStringRef>,
    pub input_string_: OptionalRef<InternalizedStringRef>,
    pub instance_members_initializer_string_: OptionalRef<InternalizedStringRef>,
    pub Int16Array_string_: OptionalRef<InternalizedStringRef>,
    pub Int32Array_string_: OptionalRef<InternalizedStringRef>,
    pub Int8Array_string_: OptionalRef<InternalizedStringRef>,
    pub isExtensible_string_: OptionalRef<InternalizedStringRef>,
    pub iso8601_string_: OptionalRef<InternalizedStringRef>,
    pub isoDay_string_: OptionalRef<InternalizedStringRef>,
    pub isoHour_string_: OptionalRef<InternalizedStringRef>,
    pub isoMicrosecond_string_: OptionalRef<InternalizedStringRef>,
    pub isoMillisecond_string_: OptionalRef<InternalizedStringRef>,
    pub isoMinute_string_: OptionalRef<InternalizedStringRef>,
    pub isoMonth_string_: OptionalRef<InternalizedStringRef>,
    pub isoNanosecond_string_: OptionalRef<InternalizedStringRef>,
    pub isoSecond_string_: OptionalRef<InternalizedStringRef>,
    pub isoYear_string_: OptionalRef<InternalizedStringRef>,
    pub Iterator_string_: OptionalRef<InternalizedStringRef>,
    pub jsMemoryEstimate_string_: OptionalRef<InternalizedStringRef>,
    pub jsMemoryRange_string_: OptionalRef<InternalizedStringRef>,
    pub keys_string_: OptionalRef<InternalizedStringRef>,
    pub largestUnit_string_: OptionalRef<InternalizedStringRef>,
    pub last_chunk_handling_string_: OptionalRef<InternalizedStringRef>,
    pub lastIndex_string_: OptionalRef<InternalizedStringRef>,
    pub let_string_: OptionalRef<InternalizedStringRef>,
    pub line_string_: OptionalRef<InternalizedStringRef>,
    pub linear_string_: OptionalRef<InternalizedStringRef>,
    pub LinkError_string_: OptionalRef<InternalizedStringRef>,
    pub long_string_: OptionalRef<InternalizedStringRef>,
    pub Map_string_: OptionalRef<InternalizedStringRef>,
    pub MapIterator_string_: OptionalRef<InternalizedStringRef>,
    pub max_byte_length_string_: OptionalRef<InternalizedStringRef>,
    pub medium_string_: OptionalRef<InternalizedStringRef>,
    pub mergeFields_string_: OptionalRef<InternalizedStringRef>,
    pub message_string_: OptionalRef<InternalizedStringRef>,
    pub meta_string_: OptionalRef<InternalizedStringRef>,
    pub microsecond_string_: OptionalRef<InternalizedStringRef>,
    pub microseconds_string_: OptionalRef<InternalizedStringRef>,
    pub millisecond_string_: OptionalRef<InternalizedStringRef>,
    pub milliseconds_string_: OptionalRef<InternalizedStringRef>,
    pub minus_Infinity_string_: OptionalRef<InternalizedStringRef>,
    pub minute_string_: OptionalRef<InternalizedStringRef>,
    pub minutes_string_: OptionalRef<InternalizedStringRef>,
    pub Module_string_: OptionalRef<InternalizedStringRef>,
    pub month_string_: OptionalRef<InternalizedStringRef>,
    pub monthCode_string_: OptionalRef<InternalizedStringRef>,
    pub monthDayFromFields_string_: OptionalRef<InternalizedStringRef>,
    pub months_string_: OptionalRef<InternalizedStringRef>,
    pub monthsInYear_string_: OptionalRef<InternalizedStringRef>,
    pub multiline_string_: OptionalRef<InternalizedStringRef>,
    pub NaN_string_: OptionalRef<InternalizedStringRef>,
    pub nanosecond_string_: OptionalRef<InternalizedStringRef>,
    pub nanoseconds_string_: OptionalRef<InternalizedStringRef>,
    pub narrow_string_: OptionalRef<InternalizedStringRef>,
    pub native_string_: OptionalRef<InternalizedStringRef>,
    pub NFC_string_: OptionalRef<InternalizedStringRef>,
    pub NFD_string_: OptionalRef<InternalizedStringRef>,
    pub NFKC_string_: OptionalRef<InternalizedStringRef>,
    pub NFKD_string_: OptionalRef<InternalizedStringRef>,
    pub not_equal_string_: OptionalRef<InternalizedStringRef>,
    pub null_string_: OptionalRef<InternalizedStringRef>,
    pub null_to_string_: OptionalRef<InternalizedStringRef>,
    pub Number_string_: OptionalRef<InternalizedStringRef>,
    pub number_string_: OptionalRef<InternalizedStringRef>,
    pub number_to_string_: OptionalRef<InternalizedStringRef>,
    pub Object_prototype_string_: OptionalRef<InternalizedStringRef>,
    pub Object_string_: OptionalRef<InternalizedStringRef>,
    pub object_string_: OptionalRef<InternalizedStringRef>,
    pub object_to_string_: OptionalRef<InternalizedStringRef>,
    pub offset_string_: OptionalRef<InternalizedStringRef>,
    pub offsetNanoseconds_string_: OptionalRef<InternalizedStringRef>,
    pub ok_string_: OptionalRef<InternalizedStringRef>,
    pub other_string_: OptionalRef<InternalizedStringRef>,
    pub overflow_string_: OptionalRef<InternalizedStringRef>,
    pub ownKeys_string_: OptionalRef<InternalizedStringRef>,
    pub percent_string_: OptionalRef<InternalizedStringRef>,
    pub plainDate_string_: OptionalRef<InternalizedStringRef>,
    pub plainTime_string_: OptionalRef<InternalizedStringRef>,
    pub position_string_: OptionalRef<InternalizedStringRef>,
    pub preventExtensions_string_: OptionalRef<InternalizedStringRef>,
    pub private_constructor_string_: OptionalRef<InternalizedStringRef>,
    pub Promise_string_: OptionalRef<InternalizedStringRef>,
    pub promise_string_: OptionalRef<InternalizedStringRef>,
    pub proto_string_: OptionalRef<InternalizedStringRef>,
    pub proxy_string_: OptionalRef<InternalizedStringRef>,
    pub Proxy_string_: OptionalRef<InternalizedStringRef>,
    pub query_colon_string_: OptionalRef<InternalizedStringRef>,
    pub RangeError_string_: OptionalRef<InternalizedStringRef>,
    pub raw_json_string_: OptionalRef<InternalizedStringRef>,
    pub raw_string_: OptionalRef<InternalizedStringRef>,
    pub read_string_: OptionalRef<InternalizedStringRef>,
    pub ReferenceError_string_: OptionalRef<InternalizedStringRef>,
    pub ReflectGet_string_: OptionalRef<InternalizedStringRef>,
    pub ReflectHas_string_: OptionalRef<InternalizedStringRef>,
    pub RegExp_string_: OptionalRef<InternalizedStringRef>,
    pub regexp_to_string_: OptionalRef<InternalizedStringRef>,
    pub reject_string_: OptionalRef<InternalizedStringRef>,
    pub relativeTo_string_: OptionalRef<InternalizedStringRef>,
    pub resizable_string_: OptionalRef<InternalizedStringRef>,
    pub ResizableArrayBuffer_string_: OptionalRef<InternalizedStringRef>,
    pub return_string_: OptionalRef<InternalizedStringRef>,
    pub revoke_string_: OptionalRef<InternalizedStringRef>,
    pub roundingIncrement_string_: OptionalRef<InternalizedStringRef>,
    pub roundingMode_string_: OptionalRef<InternalizedStringRef>,
    pub RuntimeError_string_: OptionalRef<InternalizedStringRef>,
    pub Script_string_: OptionalRef<InternalizedStringRef>,
    pub script_string_: OptionalRef<InternalizedStringRef>,
    pub second_string_: OptionalRef<InternalizedStringRef>,
    pub seconds_string_: OptionalRef<InternalizedStringRef>,
    pub sentence_string_: OptionalRef<InternalizedStringRef>,
    pub set_space_string_: OptionalRef<InternalizedStringRef>,
    pub Set_string_: OptionalRef<InternalizedStringRef>,
    pub set_string_: OptionalRef<InternalizedStringRef>,
    pub SetIterator_string_: OptionalRef<InternalizedStringRef>,
    pub setPrototypeOf_string_: OptionalRef<InternalizedStringRef>,
    pub ShadowRealm_string_: OptionalRef<InternalizedStringRef>,
    pub SharedArrayBuffer_string_: OptionalRef<InternalizedStringRef>,
    pub short_string_: OptionalRef<InternalizedStringRef>,
    pub sign_string_: OptionalRef<InternalizedStringRef>,
    pub size_string_: OptionalRef<InternalizedStringRef>,
    pub smallestUnit_string_: OptionalRef<InternalizedStringRef>,
    pub source_string_: OptionalRef<InternalizedStringRef>,
    pub sourceText_string_: OptionalRef<InternalizedStringRef>,
    pub stack_string_: OptionalRef<InternalizedStringRef>,
    pub stackTraceLimit_string_: OptionalRef<InternalizedStringRef>,
    pub static_initializer_string_: OptionalRef<InternalizedStringRef>,
    pub sticky_string_: OptionalRef<InternalizedStringRef>,
    pub String_string_: OptionalRef<InternalizedStringRef>,
    pub string_string_: OptionalRef<InternalizedStringRef>,
    pub string_to_string_: OptionalRef<InternalizedStringRef>,
    pub suppressed_string_: OptionalRef<InternalizedStringRef>,
    pub SuppressedError_string_: OptionalRef<InternalizedStringRef>,
    pub SuspendError_string_: OptionalRef<InternalizedStringRef>,
    pub Symbol_iterator_string_: OptionalRef<InternalizedStringRef>,
    pub Symbol_match_all_string_: OptionalRef<InternalizedStringRef>,
    pub Symbol_replace_string_: OptionalRef<InternalizedStringRef>,
    pub symbol_species_string_: OptionalRef<InternalizedStringRef>,
    pub Symbol_species_string_: OptionalRef<InternalizedStringRef>,
    pub Symbol_split_string_: OptionalRef<InternalizedStringRef>,
    pub Symbol_string_: OptionalRef<InternalizedStringRef>,
    pub symbol_string_: OptionalRef<InternalizedStringRef>,
    pub SyntaxError_string_: OptionalRef<InternalizedStringRef>,
    pub target_string_: OptionalRef<InternalizedStringRef>,
    pub this_string_: OptionalRef<InternalizedStringRef>,
    pub throw_string_: OptionalRef<InternalizedStringRef>,
    pub timed_out_string_: OptionalRef<InternalizedStringRef>,
    pub timeZone_string_: OptionalRef<InternalizedStringRef>,
    pub timeZoneId_string_: OptionalRef<InternalizedStringRef>,
    pub timeZoneName_string_: OptionalRef<InternalizedStringRef>,
    pub toJSON_string_: OptionalRef<InternalizedStringRef>,
    pub toString_string_: OptionalRef<InternalizedStringRef>,
    pub total_string_: OptionalRef<InternalizedStringRef>,
    pub true_string_: OptionalRef<InternalizedStringRef>,
    pub TypedArrayLength_string_: OptionalRef<InternalizedStringRef>,
    pub TypeError_string_: OptionalRef<InternalizedStringRef>,
    pub Uint16Array_string_: OptionalRef<InternalizedStringRef>,
    pub Uint32Array_string_: OptionalRef<InternalizedStringRef>,
    pub Uint8Array_string_: OptionalRef<InternalizedStringRef>,
    pub Uint8ClampedArray_string_: OptionalRef<InternalizedStringRef>,
    pub undefined_string_: OptionalRef<InternalizedStringRef>,
    pub undefined_to_string_: OptionalRef<InternalizedStringRef>,
    pub unicode_string_: OptionalRef<InternalizedStringRef>,
    pub unicodeSets_string_: OptionalRef<InternalizedStringRef>,
    pub unit_string_: OptionalRef<InternalizedStringRef>,
    pub URIError_string_: OptionalRef<InternalizedStringRef>,
    pub UTC_string_: OptionalRef<InternalizedStringRef>,
    pub WeakMap_string_: OptionalRef<InternalizedStringRef>,
    pub WeakRef_string_: OptionalRef<InternalizedStringRef>,
    pub WeakSet_string_: OptionalRef<InternalizedStringRef>,
    pub WebAssemblyException_string_: OptionalRef<InternalizedStringRef>,
    pub WebAssemblyModule_string_: OptionalRef<InternalizedStringRef>,
    pub week_string_: OptionalRef<InternalizedStringRef>,
    pub weekOfYear_string_: OptionalRef<InternalizedStringRef>,
    pub weeks_string_: OptionalRef<InternalizedStringRef>,
    pub with_string_: OptionalRef<InternalizedStringRef>,
    pub word_string_: OptionalRef<InternalizedStringRef>,
    pub written_string_: OptionalRef<InternalizedStringRef>,
    pub year_string_: OptionalRef<InternalizedStringRef>,
    pub yearMonthFromFields_string_: OptionalRef<InternalizedStringRef>,
    pub yearOfWeek_string_: OptionalRef<InternalizedStringRef>,
    pub years_string_: OptionalRef<InternalizedStringRef>,
    pub not_mapped_symbol_: OptionalRef<SymbolRef>,
    pub uninitialized_symbol_: OptionalRef<SymbolRef>,
    pub megamorphic_symbol_: OptionalRef<SymbolRef>,
    pub elements_transition_symbol_: OptionalRef<SymbolRef>,
    pub mega_dom_symbol_: OptionalRef<SymbolRef>,
    pub array_buffer_wasm_memory_symbol_: OptionalRef<SymbolRef>,
    pub call_site_info_symbol_: OptionalRef<SymbolRef>,
    pub class_fields_symbol_: OptionalRef<SymbolRef>,
    pub class_positions_symbol_: OptionalRef<SymbolRef>,
    pub detached_symbol_: OptionalRef<SymbolRef>,
    pub error_end_pos_symbol_: OptionalRef<SymbolRef>,
    pub error_message_symbol_: OptionalRef<SymbolRef>,
    pub error_script_symbol_: OptionalRef<SymbolRef>,
    pub error_stack_symbol_: OptionalRef<SymbolRef>,
    pub error_start_pos_symbol_: OptionalRef<SymbolRef>,
    pub frozen_symbol_: OptionalRef<SymbolRef>,
    pub interpreter_trampoline_symbol_: OptionalRef<SymbolRef>,
    pub native_context_index_symbol_: OptionalRef<SymbolRef>,
    pub nonextensible_symbol_: OptionalRef<SymbolRef>,
    pub promise_debug_message_symbol_: OptionalRef<SymbolRef>,
    pub promise_forwarding_handler_symbol_: OptionalRef<SymbolRef>,
    pub promise_handled_by_symbol_: OptionalRef<SymbolRef>,
    pub promise_awaited_by_symbol_: OptionalRef<SymbolRef>,
    pub regexp_result_regexp_input_symbol_: OptionalRef<SymbolRef>,
    pub regexp_result_regexp_last_index_symbol_: OptionalRef<SymbolRef>,
    pub sealed_symbol_: OptionalRef<SymbolRef>,
    pub template_literal_function_literal_id_symbol_: OptionalRef<SymbolRef>,
    pub template_literal_slot_id_symbol_: OptionalRef<SymbolRef>,
    pub wasm_cross_instance_call_symbol_: OptionalRef<SymbolRef>,
    pub wasm_exception_tag_symbol_: OptionalRef<SymbolRef>,
    pub wasm_exception_values_symbol_: OptionalRef<SymbolRef>,
    pub wasm_uncatchable_symbol_: OptionalRef<SymbolRef>,
    pub wasm_debug_proxy_cache_symbol_: OptionalRef<SymbolRef>,
    pub wasm_debug_proxy_names_symbol_: OptionalRef<SymbolRef>,
    pub async_iterator_symbol_: OptionalRef<SymbolRef>,
    pub intl_fallback_symbol_: OptionalRef<SymbolRef>,
    pub match_symbol_: OptionalRef<SymbolRef>,
    pub search_symbol_: OptionalRef<SymbolRef>,
    pub unscopables_symbol_: OptionalRef<SymbolRef>,
    pub dispose_symbol_: OptionalRef<SymbolRef>,
    pub async_dispose_symbol_: OptionalRef<SymbolRef>,
    pub has_instance_symbol_: OptionalRef<SymbolRef>,
    pub to_string_tag_symbol_: OptionalRef<SymbolRef>,
    pub promise_fulfill_reaction_job_task_map_: OptionalRef<MapRef>,
    pub promise_reject_reaction_job_task_map_: OptionalRef<MapRef>,
    pub async_resume_task_map_: OptionalRef<MapRef>,
    pub callable_task_map_: OptionalRef<MapRef>,
    pub callback_task_map_: OptionalRef<MapRef>,
    pub promise_resolve_thenable_job_task_map_: OptionalRef<MapRef>,
    pub access_check_info_map_: OptionalRef<MapRef>,
    pub accessor_pair_map_: OptionalRef<MapRef>,
    pub aliased_arguments_entry_map_: OptionalRef<MapRef>,
    pub array_boilerplate_description_map_: OptionalRef<MapRef>,
    pub async_generator_request_map_: OptionalRef<MapRef>,
    pub break_point_map_: OptionalRef<MapRef>,
    pub break_point_info_map_: OptionalRef<MapRef>,
    pub bytecode_wrapper_map_: OptionalRef<MapRef>,
    pub call_site_info_map_: OptionalRef<MapRef>,
    pub class_boilerplate_map_: OptionalRef<MapRef>,
    pub class_positions_map_: OptionalRef<MapRef>,
    pub code_wrapper_map_: OptionalRef<MapRef>,
    pub debug_script_scope_info_map_: OptionalRef<MapRef>,
    pub enum_cache_map_: OptionalRef<MapRef>,
    pub error_stack_data_map_: OptionalRef<MapRef>,
    pub for_in_enumerator_holder_map_: OptionalRef<MapRef>,
    pub function_template_rare_data_map_: OptionalRef<MapRef>,
    pub module_request_map_: OptionalRef<MapRef>,
    pub promise_capability_map_: OptionalRef<MapRef>,
    pub promise_reaction_map_: OptionalRef<MapRef>,
    pub property_descriptor_object_map_: OptionalRef<MapRef>,
    pub prototype_info_map_: OptionalRef<MapRef>,
    pub prototype_shared_closure_info_map_: OptionalRef<MapRef>,
    pub regexp_boilerplate_description_map_: OptionalRef<MapRef>,
    pub regexp_data_wrapper_map_: OptionalRef<MapRef>,
    pub script_map_: OptionalRef<MapRef>,
    pub script_or_module_map_: OptionalRef<MapRef>,
    pub module_info_entry_map_: OptionalRef<MapRef>,
    pub stack_frame_info_map_: OptionalRef<MapRef>,
    pub stack_trace_info_map_: OptionalRef<MapRef>,
    pub template_object_description_map_: OptionalRef<MapRef>,
    pub tuple2_map_: OptionalRef<MapRef>,
    pub wasm_exception_tag_map_: OptionalRef<MapRef>,
    pub allocation_site_map_: OptionalRef<MapRef>,
    pub constructor_string_: OptionalRef<InternalizedStringRef>,
    pub next_string_: OptionalRef<InternalizedStringRef>,
    pub resolve_string_: OptionalRef<InternalizedStringRef>,
    pub then_string_: OptionalRef<InternalizedStringRef>,
    pub valueOf_string_: OptionalRef<InternalizedStringRef>,
    pub iterator_symbol_: OptionalRef<SymbolRef>,
    pub match_all_symbol_: OptionalRef<SymbolRef>,
    pub replace_symbol_: OptionalRef<SymbolRef>,
    pub species_symbol_: OptionalRef<SymbolRef>,
    pub split_symbol_: OptionalRef<SymbolRef>,
    pub to_primitive_symbol_: OptionalRef<SymbolRef>,
    pub is_concat_spreadable_symbol_: OptionalRef<SymbolRef>,
    pub load_handler1_map_: OptionalRef<MapRef>,
    pub load_handler2_map_: OptionalRef<MapRef>,
    pub load_handler3_map_: OptionalRef<MapRef>,
    pub load_handler4_map_: OptionalRef<MapRef>,
    pub load_handler5_map_: OptionalRef<MapRef>,
    pub store_handler0_map_: OptionalRef<MapRef>,
    pub store_handler1_map_: OptionalRef<MapRef>,
    pub store_handler2_map_: OptionalRef<MapRef>,
    pub store_handler3_map_: OptionalRef<MapRef>,
    pub external_map_: OptionalRef<MapRef>,
    pub message_object_map_: OptionalRef<MapRef>,
    pub cpp_heap_external_map_: OptionalRef<MapRef>,
    pub cpp_gc_managed_base_map_: OptionalRef<MapRef>,
    pub dependencies_: *mut CompilationDependencies,
    /// The MapUpdater mutex is used in recursive patterns; for example,
    /// ComputePropertyAccessInfo may call itself recursively. Thus we need to
    /// emulate a recursive mutex, which we do by checking if this heap broker
    /// instance already holds the mutex when a lock is requested. This field
    /// holds the locking depth, i.e. how many times the mutex has been
    /// recursively locked. Only the outermost locker actually locks underneath.
    pub map_updater_mutex_depth_: i32,
    /// Likewise for boilerplate migrations.
    pub boilerplate_migration_mutex_depth_: i32,
}

impl JSHeapBroker {
    /// For use only in tests, sets default values for some arguments. Avoids
    /// churn when new flags are added.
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

    /// The compilation target's native context. We need the setter because at
    /// broker construction time we don't yet have the canonical handle.
    #[inline]
    pub unsafe fn target_native_context(this: *const Self) -> NativeContextRef {
        (*this).target_native_context_.compiler_value_const_e8b33()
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

    /// Attaches the canonical handles map from the compilation info to the broker.
    /// Ownership of the map remains in the compilation info.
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
        Self::set_canonical_handles(this, std::ptr::null_mut::<internal_IdentityMap_77165<*mut usize>>());
        {
            let mut canonical_handles = OptimizedCompilationInfo::DetachCanonicalHandles(info);
            let _canonical_handles = rt::guard(&raw mut canonical_handles);
            if canonical_handles.to_bool() {
                internal_IdentityMap_77165::<*mut usize>::Clear(canonical_handles.op_arrow());
            }
        }
    }

    #[inline]
    pub unsafe fn DetachCanonicalHandles_MaglevCompilationInfo(this: *mut Self, info: *mut MaglevCompilationInfo) {
        Self::set_canonical_handles(this, std::ptr::null_mut::<internal_IdentityMap_77165<*mut usize>>());
        {
            let mut canonical_handles = MaglevCompilationInfo::DetachCanonicalHandles(info);
            let _canonical_handles = rt::guard(&raw mut canonical_handles);
            if canonical_handles.to_bool() {
                internal_IdentityMap_77165::<*mut usize>::Clear(canonical_handles.op_arrow());
            }
        }
    }

    #[inline]
    pub unsafe fn GetOrCreateData_HeapObject(
        this: *mut Self,
        object: Tagged_HeapObject,
        flags: Flags<u32, u32>,
    ) -> *mut ObjectData {
        Self::GetOrCreateData(
            this,
            Handle::<Object>::new_T_172::<HeapObject>(Self::CanonicalPersistentHandle_HeapObject_Tagged_HeapObject(
                this, object,
            )),
            flags,
        )
    }

    #[inline]
    pub unsafe fn GetOrCreateData_Map(
        this: *mut Self,
        object: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        flags: Flags<u32, u32>,
    ) -> *mut ObjectData {
        Self::GetOrCreateData(
            this,
            Handle::<Object>::new_T_172::<Map>(Self::compiler_CanonicalPersistentHandle_T_293_084a3::<Map>(
                this, object,
            )),
            flags,
        )
    }

    #[inline]
    pub unsafe fn GetOrCreateData_Object(
        this: *mut Self,
        object: Tagged_Object,
        flags: Flags<u32, u32>,
    ) -> *mut ObjectData {
        Self::GetOrCreateData(this, Self::CanonicalPersistentHandle_Object_Tagged_Object(this, object), flags)
    }

    #[inline]
    pub unsafe fn GetOrCreateData_eb42(
        this: *mut Self,
        object: internal_Tagged_351e1<Union_JSReceiver_Map_Tuple2_TheHole, Tagged_HeapObject>,
        flags: Flags<u32, u32>,
    ) -> *mut ObjectData {
        Self::GetOrCreateData(
            this,
            Handle::<Object>::new_T_172::<Union_JSReceiver_Map_Tuple2_TheHole>(
                Self::compiler_CanonicalPersistentHandle_T_293_9c983::<Union_JSReceiver_Map_Tuple2_TheHole>(
                    this, object,
                ),
            ),
            flags,
        )
    }

    #[inline]
    pub unsafe fn compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045<T: Copy>(
        this: *mut Self,
        object: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        flags: Flags<u32, u32>,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle::<Object>::new_T_172::<T>(Self::compiler_CanonicalPersistentHandle_T_293_084a3::<T>(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_8bad7<T: Copy>(
        this: *mut Self,
        object: internal_Tagged_351e1<T, Tagged_HeapObject>,
        flags: Flags<u32, u32>,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle::<Object>::new_T_172::<T>(Self::compiler_CanonicalPersistentHandle_T_293_9c983::<T>(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_8e20b<T: Copy>(
        this: *mut Self,
        object: internal_Tagged_351e1<T, Tagged_Object>,
        flags: Flags<u32, u32>,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle::<Object>::new_T_172::<T>(Self::compiler_CanonicalPersistentHandle_T_293_76f19::<T>(this, object)),
            flags,
        )
    }

    /// Return the corresponding canonical persistent handle for {object}. Create
    /// one if it does not exist.
    /// If a local isolate is attached, we can create the persistent handle through
    /// it. This commonly happens during the Execute phase.
    /// If we don't, that means we are calling this method from serialization. If
    /// that happens, we should be inside a persistent handle scope. Then, we would
    /// just use the regular handle creation.
    #[inline]
    pub unsafe fn compiler_CanonicalPersistentHandle_T_293_084a3<T: Copy>(
        this: *mut Self,
        object: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    ) -> Handle<T> {
        let mut heap_object = Tagged_HeapObject::new();
        if internal_TryCast_T_Tagged_HeapObject_ptr_281_30717::<T>(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle::<T>::new_usize_ptr(Isolate::root_handle((*this).isolate_, root_index).base.location());
            }
        }
        let find_result = internal_IdentityMap_77165::<*mut usize>::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle::<T>::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::internal_NewPersistentHandle_T_91_692fb::<T>(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle::<T>::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn compiler_CanonicalPersistentHandle_T_293_9c983<T: Copy>(
        this: *mut Self,
        object: internal_Tagged_351e1<T, Tagged_HeapObject>,
    ) -> Handle<T> {
        let mut heap_object = Tagged_HeapObject::new();
        if internal_TryCast_T_Tagged_HeapObject_ptr_281_6120f::<T>(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle::<T>::new_usize_ptr(Isolate::root_handle((*this).isolate_, root_index).base.location());
            }
        }
        let find_result = internal_IdentityMap_77165::<*mut usize>::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if find_result.already_exists {
            return Handle::<T>::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::internal_NewPersistentHandle_T_91_781e1::<T>(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry =
                Self::AllocatePersistentHandle(this, Tagged_Object::new_TaggedImpl_1_usize(object.base.base));
        }
        Handle::<T>::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn compiler_CanonicalPersistentHandle_T_293_76f19<T: Copy>(
        this: *mut Self,
        object: internal_Tagged_351e1<T, Tagged_Object>,
    ) -> Handle<T> {
        let mut heap_object = Tagged_HeapObject::new();
        if internal_TryCast_T_Tagged_HeapObject_ptr_281_58e51::<T>(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle::<T>::new_usize_ptr(Isolate::root_handle((*this).isolate_, root_index).base.location());
            }
        }
        let find_result =
            internal_IdentityMap_77165::<*mut usize>::FindOrInsert((*this).canonical_handles_, object.base);
        if find_result.already_exists {
            return Handle::<T>::new_usize_ptr(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::internal_NewPersistentHandle_T_91_824f5::<T>(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry = Self::AllocatePersistentHandle(this, object.base);
        }
        Handle::<T>::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_325<T: Copy>(this: *mut Self, object: Handle<T>) -> Handle<T> {
        if object.base.is_null() {
            // Can't deref a null handle.
            return object;
        }
        Self::compiler_CanonicalPersistentHandle_T_293_084a3::<T>(this, object.internal_op_deref_const_a21ff())
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_HeapObject(
        this: *mut Self,
        object: Tagged_HeapObject,
        flags: Flags<u32, u32>,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle::<Object>::new_T_172::<HeapObject>(Self::CanonicalPersistentHandle_HeapObject_Tagged_HeapObject(
                this, object,
            )),
            flags,
        )
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_Object(
        this: *mut Self,
        object: Tagged_Object,
        flags: Flags<u32, u32>,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(this, Self::CanonicalPersistentHandle_Object_Tagged_Object(this, object), flags)
    }

    #[inline]
    pub unsafe fn TryGetOrCreateData_Smi(
        this: *mut Self,
        object: Tagged_Smi,
        flags: Flags<u32, u32>,
    ) -> *mut ObjectData {
        Self::TryGetOrCreateData(
            this,
            Handle::<Object>::new_T_172::<Smi>(Self::CanonicalPersistentHandle_Smi(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn IsMainThread(this: *const Self) -> bool {
        Self::local_isolate(this).is_null() || LocalIsolate::is_main_thread(Self::local_isolate(this))
    }

    #[inline]
    pub unsafe fn local_isolate(this: *const Self) -> *mut LocalIsolate { (*this).local_isolate_ }

    /// TODO(jgruber): Consider always having local_isolate_ set to a real value.
    /// This seems not entirely trivial since we currently reset local_isolate_ to
    /// nullptr at some point in the JSHeapBroker lifecycle.
    #[inline]
    pub unsafe fn local_isolate_or_isolate(this: *const Self) -> *mut LocalIsolate {
        if !Self::local_isolate(this).is_null() {
            Self::local_isolate(this)
        } else {
            Isolate::AsLocalIsolate(Self::isolate(this))
        }
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_FieldType(
        this: *mut Self,
        object: internal_Tagged_c3d49<FieldType, Tagged_Object>,
    ) -> Handle<FieldType> {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_FieldType_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle::<FieldType>::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result =
            internal_IdentityMap_77165::<*mut usize>::FindOrInsert((*this).canonical_handles_, object.base);
        if find_result.already_exists {
            return Handle::<FieldType>::new_usize_ptr(*find_result.entry);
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
        Handle::<FieldType>::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_HeapObject_Tagged_HeapObject(
        this: *mut Self,
        object: Tagged_HeapObject,
    ) -> Handle<HeapObject> {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_HeapObject_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle::<HeapObject>::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = internal_IdentityMap_77165::<*mut usize>::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base),
        );
        if find_result.already_exists {
            return Handle::<HeapObject>::new_usize_ptr(*find_result.entry);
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
        Handle::<HeapObject>::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_Object_Tagged_Object(
        this: *mut Self,
        object: Tagged_Object,
    ) -> Handle<Object> {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_Object_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle::<Object>::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = internal_IdentityMap_77165::<*mut usize>::FindOrInsert((*this).canonical_handles_, object);
        if find_result.already_exists {
            return Handle::<Object>::new_usize_ptr(*find_result.entry);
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
        Handle::<Object>::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_Smi(this: *mut Self, object: Tagged_Smi) -> Handle<Smi> {
        let mut heap_object = Tagged_HeapObject::new();
        if TryCast_HeapObject_Smi_Tagged(object, &raw mut heap_object) {
            let mut root_index: RootIndex = 0;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::Lookup(&raw const (*this).root_index_map_, heap_object, &raw mut root_index) {
                return Handle::<Smi>::new_usize_ptr(
                    Isolate::root_handle((*this).isolate_, root_index).base.location(),
                );
            }
        }
        let find_result = internal_IdentityMap_77165::<*mut usize>::FindOrInsert(
            (*this).canonical_handles_,
            Tagged_Object::new_TaggedImpl_1_usize(object.base),
        );
        if find_result.already_exists {
            return Handle::<Smi>::new_usize_ptr(*find_result.entry);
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
        Handle::<Smi>::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_HeapObject(
        this: *mut Self,
        object: Handle<HeapObject>,
    ) -> Handle<HeapObject> {
        if object.base.is_null() {
            // Can't deref a null handle.
            return object;
        }
        Self::CanonicalPersistentHandle_HeapObject_Tagged_HeapObject(this, object.internal_op_deref_const_34859())
    }

    #[inline]
    pub unsafe fn CanonicalPersistentHandle_Object(this: *mut Self, object: Handle<Object>) -> Handle<Object> {
        if object.base.is_null() {
            // Can't deref a null handle.
            return object;
        }
        Self::CanonicalPersistentHandle_Object_Tagged_Object(this, object.internal_op_deref_const_2e33d())
    }
}

/// Locks {mutex} through the duration of this scope iff it is the first
/// occurrence. This is done to have a recursive shared lock on {mutex}.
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
    pub unsafe fn set_canonical_handles(
        this: *mut Self,
        canonical_handles: *mut internal_IdentityMap_77165<*mut usize>,
    ) {
        (*this).canonical_handles_ = canonical_handles;
    }

    pub const kMinimalRefsBucketCount: u32 = 8;

    pub const kInitialRefsBucketCount: u32 = 16;
}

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
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                op_shl::<StdoutStream>(
                    op_shl_StdoutStream_void_ptr_0(
                        op_shl_i8_array_ref::<StdoutStream, 5>(
                            op_shl_i8_ptr_ref::<StdoutStream>(
                                op_shl_i8_array_ref::<StdoutStream, 9>(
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
                );
            }
        }
        JSHeapBroker::IncrementTracingIndentation(this.broker_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSHeapBroker::DecrementTracingIndentation((*this).broker_); }
}

/// Scope that unparks the LocalHeap, if:
///   a) We have a JSHeapBroker,
///   b) Said JSHeapBroker has a LocalIsolate and thus a LocalHeap,
///   c) Said LocalHeap has been parked and
///   d) The given condition evaluates to true.
/// Used, for example, when printing the graph with --trace-turbo with a
/// previously parked LocalHeap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnparkedScopeIfNeeded {
    pub unparked_scope: __Cr_optional_695cf<UnparkedScope, __optional_move_base_UnparkedScope_0>,
}

impl rt::Destroy for UnparkedScopeIfNeeded {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnparkedScopeIfNeeded) { UnparkedScopeIfNeeded::dtor(this) }
}

impl UnparkedScopeIfNeeded {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<UnparkedScope, __optional_move_base_UnparkedScope_0>::__Cr_dtor_cf899(
            &raw mut (*this).unparked_scope,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, broker: *mut JSHeapBroker, extra_condition: bool) {
        (*this).unparked_scope =
            __Cr_optional_695cf::<UnparkedScope, __optional_move_base_UnparkedScope_0>::__Cr_new_5e35f();
        if !broker.is_null() && extra_condition {
            let local_isolate = JSHeapBroker::local_isolate(broker);
            if !local_isolate.is_null() && LocalHeap::IsParked(LocalIsolate::heap(local_isolate)) {
                __Cr_optional_695cf::<UnparkedScope, __optional_move_base_UnparkedScope_0>::emplace_LocalHeap_ptr_ref_467(&raw mut (*this).unparked_scope, &mut LocalIsolate::heap(local_isolate));
            }
        }
    }

    #[inline]
    pub unsafe fn ctor_LocalIsolate_ptr(this: *mut Self, local_isolate: *mut LocalIsolate, extra_condition: bool) {
        (*this).unparked_scope =
            __Cr_optional_695cf::<UnparkedScope, __optional_move_base_UnparkedScope_0>::__Cr_new_5e35f();
        if extra_condition && !local_isolate.is_null() && LocalHeap::IsParked(LocalIsolate::heap(local_isolate)) {
            __Cr_optional_695cf::<UnparkedScope, __optional_move_base_UnparkedScope_0>::emplace_LocalHeap_ptr_ref_467(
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
        Self::new(
            broker,
            make_unique_T_712::<internal_IdentityMap_77165<*mut usize>>(
                internal_IdentityMap_77165::<*mut usize>::internal_new_Heap_ptr_ZoneAllocationPolicy_f0d16(
                    Isolate::heap(isolate),
                    ZoneAllocationPolicy::new_Zone_ptr(zone),
                ),
            ),
        )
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
        JSHeapBroker::set_canonical_handles(
            (*this).broker_,
            std::ptr::null_mut::<internal_IdentityMap_77165<*mut usize>>(),
        );
        unique_ptr_CanonicalHandlesMap::__Cr_dtor_6edbe(&raw mut (*this).canonical_handles_);
    }
}

pub unsafe fn TryMakeRefFromData_AllocationSite(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<AllocationSiteRef> {
    if data.is_null() {
        return OptionalRef::<AllocationSiteRef>::new();
    }
    OptionalRef::<AllocationSiteRef>::new_AllocationSiteRef({
        rt::local!(v_1, AllocationSiteRef);
        AllocationSiteRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn compiler_TryMakeRefFromData_JSHeapBroker_ptr_ObjectData_ptr_616_30283(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<HeapObjectRef> {
    if data.is_null() {
        return OptionalRef::<HeapObjectRef>::new();
    }
    OptionalRef::<HeapObjectRef>::new_HeapObjectRef({
        rt::local!(v_1, HeapObjectRef);
        HeapObjectRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_ArrayBoilerplateDescription(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<ArrayBoilerplateDescriptionRef> {
    if data.is_null() {
        return OptionalRef::<ArrayBoilerplateDescriptionRef>::new();
    }
    OptionalRef::<ArrayBoilerplateDescriptionRef>::new_ArrayBoilerplateDescriptionRef({
        rt::local!(v_1, ArrayBoilerplateDescriptionRef);
        ArrayBoilerplateDescriptionRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_BytecodeArray(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<BytecodeArrayRef> {
    if data.is_null() {
        return OptionalRef::<BytecodeArrayRef>::new();
    }
    OptionalRef::<BytecodeArrayRef>::new_BytecodeArrayRef({
        rt::local!(v_1, BytecodeArrayRef);
        BytecodeArrayRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_Cell(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalRef<CellRef> {
    if data.is_null() {
        return OptionalRef::<CellRef>::new();
    }
    OptionalRef::<CellRef>::new_CellRef({
        rt::local!(v_1, CellRef);
        CellRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_Code(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalRef<CodeRef> {
    if data.is_null() {
        return OptionalRef::<CodeRef>::new();
    }
    OptionalRef::<CodeRef>::new_CodeRef({
        rt::local!(v_1, CodeRef);
        CodeRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_Context(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalRef<ContextRef> {
    if data.is_null() {
        return OptionalRef::<ContextRef>::new();
    }
    OptionalRef::<ContextRef>::new_ContextRef({
        rt::local!(v_1, ContextRef);
        ContextRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_ContextCell(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<ContextCellRef> {
    if data.is_null() {
        return OptionalRef::<ContextCellRef>::new();
    }
    OptionalRef::<ContextCellRef>::new_ContextCellRef({
        rt::local!(v_1, ContextCellRef);
        ContextCellRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_DescriptorArray(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<DescriptorArrayRef> {
    if data.is_null() {
        return OptionalRef::<DescriptorArrayRef>::new();
    }
    OptionalRef::<DescriptorArrayRef>::new_DescriptorArrayRef({
        rt::local!(v_1, DescriptorArrayRef);
        DescriptorArrayRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_FeedbackCell(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<FeedbackCellRef> {
    if data.is_null() {
        return OptionalRef::<FeedbackCellRef>::new();
    }
    OptionalRef::<FeedbackCellRef>::new_FeedbackCellRef({
        rt::local!(v_1, FeedbackCellRef);
        FeedbackCellRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_FixedArray(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<FixedArrayRef> {
    if data.is_null() {
        return OptionalRef::<FixedArrayRef>::new();
    }
    OptionalRef::<FixedArrayRef>::new_FixedArrayRef({
        rt::local!(v_1, FixedArrayRef);
        FixedArrayRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_FixedArrayBase(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<FixedArrayBaseRef> {
    if data.is_null() {
        return OptionalRef::<FixedArrayBaseRef>::new();
    }
    OptionalRef::<FixedArrayBaseRef>::new_FixedArrayBaseRef({
        rt::local!(v_1, FixedArrayBaseRef);
        FixedArrayBaseRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_FunctionTemplateInfo(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<FunctionTemplateInfoRef> {
    if data.is_null() {
        return OptionalRef::<FunctionTemplateInfoRef>::new();
    }
    OptionalRef::<FunctionTemplateInfoRef>::new_FunctionTemplateInfoRef({
        rt::local!(v_1, FunctionTemplateInfoRef);
        FunctionTemplateInfoRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_HeapNumber(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<HeapNumberRef> {
    if data.is_null() {
        return OptionalRef::<HeapNumberRef>::new();
    }
    OptionalRef::<HeapNumberRef>::new_HeapNumberRef({
        rt::local!(v_1, HeapNumberRef);
        HeapNumberRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_InternalizedString(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<InternalizedStringRef> {
    if data.is_null() {
        return OptionalRef::<InternalizedStringRef>::new();
    }
    OptionalRef::<InternalizedStringRef>::new_InternalizedStringRef({
        rt::local!(v_1, InternalizedStringRef);
        InternalizedStringRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_JSArray(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalRef<JSArrayRef> {
    if data.is_null() {
        return OptionalRef::<JSArrayRef>::new();
    }
    OptionalRef::<JSArrayRef>::new_JSArrayRef({
        rt::local!(v_1, JSArrayRef);
        JSArrayRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_JSFunction(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<JSFunctionRef> {
    if data.is_null() {
        return OptionalRef::<JSFunctionRef>::new();
    }
    OptionalRef::<JSFunctionRef>::new_JSFunctionRef({
        rt::local!(v_1, JSFunctionRef);
        JSFunctionRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_JSGlobalObject(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<JSGlobalObjectRef> {
    if data.is_null() {
        return OptionalRef::<JSGlobalObjectRef>::new();
    }
    OptionalRef::<JSGlobalObjectRef>::new_JSGlobalObjectRef({
        rt::local!(v_1, JSGlobalObjectRef);
        JSGlobalObjectRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_JSGlobalProxy(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<JSGlobalProxyRef> {
    if data.is_null() {
        return OptionalRef::<JSGlobalProxyRef>::new();
    }
    OptionalRef::<JSGlobalProxyRef>::new_JSGlobalProxyRef({
        rt::local!(v_1, JSGlobalProxyRef);
        JSGlobalProxyRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_JSObject(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<JSObjectRef> {
    if data.is_null() {
        return OptionalRef::<JSObjectRef>::new();
    }
    OptionalRef::<JSObjectRef>::new_JSObjectRef({
        rt::local!(v_1, JSObjectRef);
        JSObjectRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_Map(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalRef<MapRef> {
    if data.is_null() {
        return OptionalRef::<MapRef>::new();
    }
    OptionalRef::<MapRef>::new_MapRef({
        rt::local!(v_1, MapRef);
        MapRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_Name(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalRef<NameRef> {
    if data.is_null() {
        return OptionalRef::<NameRef>::new();
    }
    OptionalRef::<NameRef>::new_NameRef({
        rt::local!(v_1, NameRef);
        NameRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_NativeContext(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<NativeContextRef> {
    if data.is_null() {
        return OptionalRef::<NativeContextRef>::new();
    }
    OptionalRef::<NativeContextRef>::new_NativeContextRef({
        rt::local!(v_1, NativeContextRef);
        NativeContextRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn compiler_TryMakeRefFromData_JSHeapBroker_ptr_ObjectData_ptr_616_cd4b3(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<ObjectRef> {
    if data.is_null() {
        return OptionalRef::<ObjectRef>::new();
    }
    OptionalRef::<ObjectRef>::new_ObjectRef(ObjectRef::new(data, true))
}

pub unsafe fn TryMakeRefFromData_ObjectBoilerplateDescription(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<ObjectBoilerplateDescriptionRef> {
    if data.is_null() {
        return OptionalRef::<ObjectBoilerplateDescriptionRef>::new();
    }
    OptionalRef::<ObjectBoilerplateDescriptionRef>::new_ObjectBoilerplateDescriptionRef({
        rt::local!(v_1, ObjectBoilerplateDescriptionRef);
        ObjectBoilerplateDescriptionRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_PropertyCell(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<PropertyCellRef> {
    if data.is_null() {
        return OptionalRef::<PropertyCellRef>::new();
    }
    OptionalRef::<PropertyCellRef>::new_PropertyCellRef({
        rt::local!(v_1, PropertyCellRef);
        PropertyCellRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_RegExpBoilerplateDescription(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<RegExpBoilerplateDescriptionRef> {
    if data.is_null() {
        return OptionalRef::<RegExpBoilerplateDescriptionRef>::new();
    }
    OptionalRef::<RegExpBoilerplateDescriptionRef>::new_RegExpBoilerplateDescriptionRef({
        rt::local!(v_1, RegExpBoilerplateDescriptionRef);
        RegExpBoilerplateDescriptionRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_ScopeInfo(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<ScopeInfoRef> {
    if data.is_null() {
        return OptionalRef::<ScopeInfoRef>::new();
    }
    OptionalRef::<ScopeInfoRef>::new_ScopeInfoRef({
        rt::local!(v_1, ScopeInfoRef);
        ScopeInfoRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_ScriptContextTable(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<ScriptContextTableRef> {
    if data.is_null() {
        return OptionalRef::<ScriptContextTableRef>::new();
    }
    OptionalRef::<ScriptContextTableRef>::new_ScriptContextTableRef({
        rt::local!(v_1, ScriptContextTableRef);
        ScriptContextTableRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_SharedFunctionInfo(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<SharedFunctionInfoRef> {
    if data.is_null() {
        return OptionalRef::<SharedFunctionInfoRef>::new();
    }
    OptionalRef::<SharedFunctionInfoRef>::new_SharedFunctionInfoRef({
        rt::local!(v_1, SharedFunctionInfoRef);
        SharedFunctionInfoRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_String_(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalRef<StringRef> {
    if data.is_null() {
        return OptionalRef::<StringRef>::new();
    }
    OptionalRef::<StringRef>::new_StringRef({
        rt::local!(v_1, StringRef);
        StringRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_Symbol(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalRef<SymbolRef> {
    if data.is_null() {
        return OptionalRef::<SymbolRef>::new();
    }
    OptionalRef::<SymbolRef>::new_SymbolRef({
        rt::local!(v_1, SymbolRef);
        SymbolRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_TemplateObjectDescription(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<TemplateObjectDescriptionRef> {
    if data.is_null() {
        return OptionalRef::<TemplateObjectDescriptionRef>::new();
    }
    OptionalRef::<TemplateObjectDescriptionRef>::new_TemplateObjectDescriptionRef({
        rt::local!(v_1, TemplateObjectDescriptionRef);
        TemplateObjectDescriptionRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_JSCallable(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<JSReceiverRef> {
    if data.is_null() {
        return OptionalRef::<JSReceiverRef>::new();
    }
    OptionalRef::<JSReceiverRef>::new_JSReceiverRef({
        rt::local!(v_1, JSReceiverRef);
        JSReceiverRef::ctor(v_1, data, true);
        *v_1
    })
}

pub unsafe fn TryMakeRefFromData_WeakHomomorphicFixedArray(
    broker: *mut JSHeapBroker,
    data: *mut ObjectData,
) -> OptionalRef<WeakHomomorphicFixedArrayRef> {
    if data.is_null() {
        return OptionalRef::<WeakHomomorphicFixedArrayRef>::new();
    }
    OptionalRef::<WeakHomomorphicFixedArrayRef>::new_WeakHomomorphicFixedArrayRef({
        rt::local!(v_1, WeakHomomorphicFixedArrayRef);
        WeakHomomorphicFixedArrayRef::ctor(v_1, data, true);
        *v_1
    })
}

/// Usage:
///
///  OptionalFooRef ref = TryMakeRef(broker, o);
///  if (!ref.has_value()) return {};  // bailout
///
/// or
///
///  FooRef ref = MakeRef(broker, o);
pub unsafe fn TryMakeRef_AllocationSite(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<AllocationSite, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<AllocationSiteRef> {
    let data = JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<AllocationSite>(
        broker, object, flags,
    );
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_AllocationSite(broker, data)
}

pub unsafe fn TryMakeRef_BytecodeArray_Tagged_BytecodeArray(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<BytecodeArrayRef> {
    let data = JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<BytecodeArray>(
        broker, object, flags,
    );
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_BytecodeArray(broker, data)
}

pub unsafe fn TryMakeRef_Cell_Tagged_Cell(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<Cell, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<CellRef> {
    let data =
        JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<Cell>(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_Cell(broker, data)
}

pub unsafe fn TryMakeRef_ClosureFeedbackCellArray(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<ClosureFeedbackCellArray, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<HeapObjectRef> {
    let data = JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<ClosureFeedbackCellArray>(
        broker, object, flags,
    );
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    compiler_TryMakeRefFromData_JSHeapBroker_ptr_ObjectData_ptr_616_30283(broker, data)
}

pub unsafe fn TryMakeRef_Code(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<CodeRef> {
    let data =
        JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<Code>(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_Code(broker, data)
}

pub unsafe fn TryMakeRef_Context_Tagged_Context(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<Context, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<ContextRef> {
    let data =
        JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<Context>(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_Context(broker, data)
}

pub unsafe fn TryMakeRef_DescriptorArray_Tagged_DescriptorArray(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<DescriptorArrayRef> {
    let data = JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<DescriptorArray>(
        broker, object, flags,
    );
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_DescriptorArray(broker, data)
}

pub unsafe fn TryMakeRef_FeedbackCell_Tagged_FeedbackCell(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<FeedbackCell, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<FeedbackCellRef> {
    let data = JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<FeedbackCell>(
        broker, object, flags,
    );
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_FeedbackCell(broker, data)
}

pub unsafe fn TryMakeRef_FixedArray_Tagged_FixedArray(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<FixedArrayRef> {
    let data =
        JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<FixedArray>(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_FixedArray(broker, data)
}

pub unsafe fn TryMakeRef_FixedArrayBase(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<FixedArrayBase, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<FixedArrayBaseRef> {
    let data = JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<FixedArrayBase>(
        broker, object, flags,
    );
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_FixedArrayBase(broker, data)
}

pub unsafe fn TryMakeRef_FunctionTemplateInfo(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<FunctionTemplateInfo, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<FunctionTemplateInfoRef> {
    let data = JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<FunctionTemplateInfo>(
        broker, object, flags,
    );
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_FunctionTemplateInfo(broker, data)
}

pub unsafe fn TryMakeRef_HeapObject_Tagged_HeapObject(
    broker: *mut JSHeapBroker,
    object: Tagged_HeapObject,
    flags: Flags<u32, u32>,
) -> OptionalRef<HeapObjectRef> {
    let data = JSHeapBroker::TryGetOrCreateData_HeapObject(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    compiler_TryMakeRefFromData_JSHeapBroker_ptr_ObjectData_ptr_616_30283(broker, data)
}

pub unsafe fn TryMakeRef_InternalizedString_Tagged_InternalizedString(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<InternalizedStringRef> {
    let data = JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<InternalizedString>(
        broker, object, flags,
    );
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_InternalizedString(broker, data)
}

pub unsafe fn TryMakeRef_JSArray(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<JSArray, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<JSArrayRef> {
    let data =
        JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<JSArray>(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_JSArray(broker, data)
}

pub unsafe fn TryMakeRef_JSFunction_Tagged_JSFunction(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<JSFunctionRef> {
    let data =
        JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<JSFunction>(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_JSFunction(broker, data)
}

pub unsafe fn TryMakeRef_JSGlobalObject(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<JSGlobalObject, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<JSGlobalObjectRef> {
    let data = JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<JSGlobalObject>(
        broker, object, flags,
    );
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_JSGlobalObject(broker, data)
}

pub unsafe fn TryMakeRef_JSGlobalProxy(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<JSGlobalProxy, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<JSGlobalProxyRef> {
    let data = JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<JSGlobalProxy>(
        broker, object, flags,
    );
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_JSGlobalProxy(broker, data)
}

pub unsafe fn TryMakeRef_JSObject_Tagged_JSObject(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<JSObjectRef> {
    let data =
        JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<JSObject>(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_JSObject(broker, data)
}

pub unsafe fn TryMakeRef_Map_Tagged_Map(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<MapRef> {
    let data = JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<Map>(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_Map(broker, data)
}

pub unsafe fn TryMakeRef_Name_Tagged_Name(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<NameRef> {
    let data =
        JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<Name>(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_Name(broker, data)
}

pub unsafe fn TryMakeRef_NativeContext(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<NativeContextRef> {
    let data = JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<NativeContext>(
        broker, object, flags,
    );
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_NativeContext(broker, data)
}

pub unsafe fn TryMakeRef_Object_Tagged_Object(
    broker: *mut JSHeapBroker,
    object: Tagged_Object,
    flags: Flags<u32, u32>,
) -> OptionalRef<ObjectRef> {
    let data = JSHeapBroker::TryGetOrCreateData_Object(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    compiler_TryMakeRefFromData_JSHeapBroker_ptr_ObjectData_ptr_616_cd4b3(broker, data)
}

pub unsafe fn TryMakeRef_PropertyCell_Tagged_PropertyCell(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<PropertyCellRef> {
    let data = JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<PropertyCell>(
        broker, object, flags,
    );
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_PropertyCell(broker, data)
}

pub unsafe fn TryMakeRef_RegExpBoilerplateDescription(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<RegExpBoilerplateDescription, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<RegExpBoilerplateDescriptionRef> {
    let data = JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<RegExpBoilerplateDescription>(
        broker, object, flags,
    );
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_RegExpBoilerplateDescription(broker, data)
}

pub unsafe fn TryMakeRef_ScopeInfo_Tagged_ScopeInfo(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<ScopeInfoRef> {
    let data =
        JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<ScopeInfo>(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_ScopeInfo(broker, data)
}

pub unsafe fn TryMakeRef_ScriptContextTable(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<ScriptContextTable, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<ScriptContextTableRef> {
    let data = JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<ScriptContextTable>(
        broker, object, flags,
    );
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_ScriptContextTable(broker, data)
}

pub unsafe fn TryMakeRef_SharedFunctionInfo_Tagged_SharedFunctionInfo(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<SharedFunctionInfoRef> {
    let data = JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<SharedFunctionInfo>(
        broker, object, flags,
    );
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_SharedFunctionInfo(broker, data)
}

pub unsafe fn TryMakeRef_Smi(
    broker: *mut JSHeapBroker,
    object: Tagged_Smi,
    flags: Flags<u32, u32>,
) -> OptionalRef<ObjectRef> {
    let data = JSHeapBroker::TryGetOrCreateData_Smi(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    compiler_TryMakeRefFromData_JSHeapBroker_ptr_ObjectData_ptr_616_cd4b3(broker, data)
}

pub unsafe fn TryMakeRef_String__Tagged_String_(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<StringRef> {
    let data =
        JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<String_>(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_String_(broker, data)
}

pub unsafe fn TryMakeRef_JSCallable(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_351e1<JSCallable, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<JSReceiverRef> {
    let data =
        JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_8bad7::<JSCallable>(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_JSCallable(broker, data)
}

pub unsafe fn compiler_TryMakeRef_JSHeapBroker_ptr_T_GetOrCreateDataFlags_633_1b8eb<T: Copy>(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_351e1<T, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<ObjectRef> {
    let data = JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_8bad7::<T>(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    compiler_TryMakeRefFromData_JSHeapBroker_ptr_ObjectData_ptr_616_cd4b3(broker, data)
}

pub unsafe fn compiler_TryMakeRef_JSHeapBroker_ptr_T_GetOrCreateDataFlags_633_d1013<T: Copy>(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_351e1<T, Tagged_Object>,
    flags: Flags<u32, u32>,
) -> OptionalRef<ObjectRef> {
    let data = JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_8e20b::<T>(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    compiler_TryMakeRefFromData_JSHeapBroker_ptr_ObjectData_ptr_616_cd4b3(broker, data)
}

pub unsafe fn TryMakeRef_WeakHomomorphicFixedArray(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<WeakHomomorphicFixedArray, Tagged_HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<WeakHomomorphicFixedArrayRef> {
    let data = JSHeapBroker::compiler_TryGetOrCreateData_T_GetOrCreateDataFlags_206_ef045::<WeakHomomorphicFixedArray>(
        broker, object, flags,
    );
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            639,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_WeakHomomorphicFixedArray(broker, data)
}

pub unsafe fn TryMakeRef_645<T: Copy>(
    broker: *mut JSHeapBroker,
    object: Handle<T>,
    flags: Flags<u32, u32>,
) -> OptionalRef<HeapObjectRef> {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle::<Object>::new_T_172::<T>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    compiler_TryMakeRefFromData_JSHeapBroker_ptr_ObjectData_ptr_616_30283(broker, data)
}

pub unsafe fn TryMakeRef_ArrayBoilerplateDescription(
    broker: *mut JSHeapBroker,
    object: Handle<ArrayBoilerplateDescription>,
    flags: Flags<u32, u32>,
) -> OptionalRef<ArrayBoilerplateDescriptionRef> {
    let data = JSHeapBroker::TryGetOrCreateData(
        broker,
        Handle::<Object>::new_T_172::<ArrayBoilerplateDescription>(object),
        flags,
    );
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_ArrayBoilerplateDescription(broker, data)
}

pub unsafe fn TryMakeRef_BytecodeArray(
    broker: *mut JSHeapBroker,
    object: Handle<BytecodeArray>,
    flags: Flags<u32, u32>,
) -> OptionalRef<BytecodeArrayRef> {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle::<Object>::new_T_172::<BytecodeArray>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_BytecodeArray(broker, data)
}

pub unsafe fn TryMakeRef_Cell(
    broker: *mut JSHeapBroker,
    object: Handle<Cell>,
    flags: Flags<u32, u32>,
) -> OptionalRef<CellRef> {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle::<Object>::new_T_172::<Cell>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_Cell(broker, data)
}

pub unsafe fn TryMakeRef_Context(
    broker: *mut JSHeapBroker,
    object: Handle<Context>,
    flags: Flags<u32, u32>,
) -> OptionalRef<ContextRef> {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle::<Object>::new_T_172::<Context>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_Context(broker, data)
}

pub unsafe fn TryMakeRef_ContextCell(
    broker: *mut JSHeapBroker,
    object: Handle<ContextCell>,
    flags: Flags<u32, u32>,
) -> OptionalRef<ContextCellRef> {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle::<Object>::new_T_172::<ContextCell>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_ContextCell(broker, data)
}

pub unsafe fn TryMakeRef_DescriptorArray(
    broker: *mut JSHeapBroker,
    object: Handle<DescriptorArray>,
    flags: Flags<u32, u32>,
) -> OptionalRef<DescriptorArrayRef> {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle::<Object>::new_T_172::<DescriptorArray>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_DescriptorArray(broker, data)
}

pub unsafe fn TryMakeRef_FeedbackCell(
    broker: *mut JSHeapBroker,
    object: Handle<FeedbackCell>,
    flags: Flags<u32, u32>,
) -> OptionalRef<FeedbackCellRef> {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle::<Object>::new_T_172::<FeedbackCell>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_FeedbackCell(broker, data)
}

pub unsafe fn TryMakeRef_FixedArray(
    broker: *mut JSHeapBroker,
    object: Handle<FixedArray>,
    flags: Flags<u32, u32>,
) -> OptionalRef<FixedArrayRef> {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle::<Object>::new_T_172::<FixedArray>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_FixedArray(broker, data)
}

pub unsafe fn TryMakeRef_HeapNumber(
    broker: *mut JSHeapBroker,
    object: Handle<HeapNumber>,
    flags: Flags<u32, u32>,
) -> OptionalRef<HeapNumberRef> {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle::<Object>::new_T_172::<HeapNumber>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_HeapNumber(broker, data)
}

pub unsafe fn TryMakeRef_HeapObject(
    broker: *mut JSHeapBroker,
    object: Handle<HeapObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<HeapObjectRef> {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle::<Object>::new_T_172::<HeapObject>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_34859().base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    compiler_TryMakeRefFromData_JSHeapBroker_ptr_ObjectData_ptr_616_30283(broker, data)
}

pub unsafe fn TryMakeRef_InternalizedString(
    broker: *mut JSHeapBroker,
    object: Handle<InternalizedString>,
    flags: Flags<u32, u32>,
) -> OptionalRef<InternalizedStringRef> {
    let data =
        JSHeapBroker::TryGetOrCreateData(broker, Handle::<Object>::new_T_172::<InternalizedString>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_InternalizedString(broker, data)
}

pub unsafe fn TryMakeRef_JSFunction(
    broker: *mut JSHeapBroker,
    object: Handle<JSFunction>,
    flags: Flags<u32, u32>,
) -> OptionalRef<JSFunctionRef> {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle::<Object>::new_T_172::<JSFunction>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_JSFunction(broker, data)
}

pub unsafe fn TryMakeRef_JSObject(
    broker: *mut JSHeapBroker,
    object: Handle<JSObject>,
    flags: Flags<u32, u32>,
) -> OptionalRef<JSObjectRef> {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle::<Object>::new_T_172::<JSObject>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_JSObject(broker, data)
}

pub unsafe fn TryMakeRef_Map(
    broker: *mut JSHeapBroker,
    object: Handle<Map>,
    flags: Flags<u32, u32>,
) -> OptionalRef<MapRef> {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle::<Object>::new_T_172::<Map>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_Map(broker, data)
}

pub unsafe fn TryMakeRef_Name(
    broker: *mut JSHeapBroker,
    object: Handle<Name>,
    flags: Flags<u32, u32>,
) -> OptionalRef<NameRef> {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle::<Object>::new_T_172::<Name>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_Name(broker, data)
}

pub unsafe fn TryMakeRef_Object(
    broker: *mut JSHeapBroker,
    object: Handle<Object>,
    flags: Flags<u32, u32>,
) -> OptionalRef<ObjectRef> {
    let data = JSHeapBroker::TryGetOrCreateData(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_2e33d().base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    compiler_TryMakeRefFromData_JSHeapBroker_ptr_ObjectData_ptr_616_cd4b3(broker, data)
}

pub unsafe fn TryMakeRef_ObjectBoilerplateDescription(
    broker: *mut JSHeapBroker,
    object: Handle<ObjectBoilerplateDescription>,
    flags: Flags<u32, u32>,
) -> OptionalRef<ObjectBoilerplateDescriptionRef> {
    let data = JSHeapBroker::TryGetOrCreateData(
        broker,
        Handle::<Object>::new_T_172::<ObjectBoilerplateDescription>(object),
        flags,
    );
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_ObjectBoilerplateDescription(broker, data)
}

pub unsafe fn TryMakeRef_PropertyCell(
    broker: *mut JSHeapBroker,
    object: Handle<PropertyCell>,
    flags: Flags<u32, u32>,
) -> OptionalRef<PropertyCellRef> {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle::<Object>::new_T_172::<PropertyCell>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_PropertyCell(broker, data)
}

pub unsafe fn TryMakeRef_ScopeInfo(
    broker: *mut JSHeapBroker,
    object: Handle<ScopeInfo>,
    flags: Flags<u32, u32>,
) -> OptionalRef<ScopeInfoRef> {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle::<Object>::new_T_172::<ScopeInfo>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_ScopeInfo(broker, data)
}

pub unsafe fn TryMakeRef_SharedFunctionInfo(
    broker: *mut JSHeapBroker,
    object: Handle<SharedFunctionInfo>,
    flags: Flags<u32, u32>,
) -> OptionalRef<SharedFunctionInfoRef> {
    let data =
        JSHeapBroker::TryGetOrCreateData(broker, Handle::<Object>::new_T_172::<SharedFunctionInfo>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_SharedFunctionInfo(broker, data)
}

pub unsafe fn TryMakeRef_String_(
    broker: *mut JSHeapBroker,
    object: Handle<String_>,
    flags: Flags<u32, u32>,
) -> OptionalRef<StringRef> {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle::<Object>::new_T_172::<String_>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_String_(broker, data)
}

pub unsafe fn TryMakeRef_Symbol(
    broker: *mut JSHeapBroker,
    object: Handle<Symbol>,
    flags: Flags<u32, u32>,
) -> OptionalRef<SymbolRef> {
    let data = JSHeapBroker::TryGetOrCreateData(broker, Handle::<Object>::new_T_172::<Symbol>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_Symbol(broker, data)
}

pub unsafe fn TryMakeRef_TemplateObjectDescription(
    broker: *mut JSHeapBroker,
    object: Handle<TemplateObjectDescription>,
    flags: Flags<u32, u32>,
) -> OptionalRef<TemplateObjectDescriptionRef> {
    let data = JSHeapBroker::TryGetOrCreateData(
        broker,
        Handle::<Object>::new_T_172::<TemplateObjectDescription>(object),
        flags,
    );
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 36>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_Brief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 16>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    c"Missing ".as_ptr() as *const [i8; 9],
                                                ),
                                                c"ObjectData for ".as_ptr() as *const [i8; 16],
                                            ),
                                            &Brief::new::<1>(object.internal_op_deref_const_a21ff().base.base),
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/js-heap-broker.h".as_ptr() as *const [i8; 36],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            652,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }
    TryMakeRefFromData_TemplateObjectDescription(broker, data)
}

pub unsafe fn MakeRef_Context_Tagged_Context(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<Context, Tagged_HeapObject>,
) -> ContextRef {
    TryMakeRef_Context_Tagged_Context(broker, object, Flags::<u32, u32>::base_new_T_a7beb(kCrashOnError))
        .compiler_value_const_d41bc()
}

pub unsafe fn MakeRef_FeedbackCell_Tagged_FeedbackCell(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<FeedbackCell, Tagged_HeapObject>,
) -> FeedbackCellRef {
    TryMakeRef_FeedbackCell_Tagged_FeedbackCell(broker, object, Flags::<u32, u32>::base_new_T_a7beb(kCrashOnError))
        .compiler_value_const_fb2b3()
}

pub unsafe fn MakeRef_HeapObject_Tagged_HeapObject(
    broker: *mut JSHeapBroker,
    object: Tagged_HeapObject,
) -> HeapObjectRef {
    TryMakeRef_HeapObject_Tagged_HeapObject(broker, object, Flags::<u32, u32>::base_new_T_a7beb(kCrashOnError))
        .compiler_value_const_186cd()
}

pub unsafe fn MakeRef_Map_Tagged_Map(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
) -> MapRef {
    TryMakeRef_Map_Tagged_Map(broker, object, Flags::<u32, u32>::base_new_T_a7beb(kCrashOnError))
        .compiler_value_const_c8d05()
}

pub unsafe fn MakeRef_NativeContext(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>,
) -> NativeContextRef {
    TryMakeRef_NativeContext(broker, object, Flags::<u32, u32>::base_new_T_a7beb(kCrashOnError))
        .compiler_value_const_e8b33()
}

pub unsafe fn MakeRef_Object_Tagged_Object(broker: *mut JSHeapBroker, object: Tagged_Object) -> ObjectRef {
    TryMakeRef_Object_Tagged_Object(broker, object, Flags::<u32, u32>::base_new_T_a7beb(kCrashOnError))
        .compiler_value_const_89a8a()
}

pub unsafe fn MakeRef_SharedFunctionInfo_Tagged_SharedFunctionInfo(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
) -> SharedFunctionInfoRef {
    TryMakeRef_SharedFunctionInfo_Tagged_SharedFunctionInfo(
        broker,
        object,
        Flags::<u32, u32>::base_new_T_a7beb(kCrashOnError),
    )
    .compiler_value_const_23901()
}

pub unsafe fn MakeRef_BytecodeArray(broker: *mut JSHeapBroker, object: Handle<BytecodeArray>) -> BytecodeArrayRef {
    TryMakeRef_BytecodeArray(broker, object, Flags::<u32, u32>::base_new_T_a7beb(kCrashOnError))
        .compiler_value_const_fe64a()
}

pub unsafe fn MakeRef_Context(broker: *mut JSHeapBroker, object: Handle<Context>) -> ContextRef {
    TryMakeRef_Context(broker, object, Flags::<u32, u32>::base_new_T_a7beb(kCrashOnError)).compiler_value_const_d41bc()
}

pub unsafe fn MakeRef_FeedbackCell(broker: *mut JSHeapBroker, object: Handle<FeedbackCell>) -> FeedbackCellRef {
    TryMakeRef_FeedbackCell(broker, object, Flags::<u32, u32>::base_new_T_a7beb(kCrashOnError))
        .compiler_value_const_fb2b3()
}

pub unsafe fn MakeRef_FixedArray(broker: *mut JSHeapBroker, object: Handle<FixedArray>) -> FixedArrayRef {
    TryMakeRef_FixedArray(broker, object, Flags::<u32, u32>::base_new_T_a7beb(kCrashOnError))
        .compiler_value_const_286ff()
}

pub unsafe fn MakeRef_HeapNumber(broker: *mut JSHeapBroker, object: Handle<HeapNumber>) -> HeapNumberRef {
    TryMakeRef_HeapNumber(broker, object, Flags::<u32, u32>::base_new_T_a7beb(kCrashOnError))
        .compiler_value_const_ae610()
}

pub unsafe fn MakeRef_HeapObject(broker: *mut JSHeapBroker, object: Handle<HeapObject>) -> HeapObjectRef {
    TryMakeRef_HeapObject(broker, object, Flags::<u32, u32>::base_new_T_a7beb(kCrashOnError))
        .compiler_value_const_186cd()
}

pub unsafe fn MakeRef_JSFunction(broker: *mut JSHeapBroker, object: Handle<JSFunction>) -> JSFunctionRef {
    TryMakeRef_JSFunction(broker, object, Flags::<u32, u32>::base_new_T_a7beb(kCrashOnError))
        .compiler_value_const_ac41e()
}

pub unsafe fn MakeRef_Map(broker: *mut JSHeapBroker, object: Handle<Map>) -> MapRef {
    TryMakeRef_Map(broker, object, Flags::<u32, u32>::base_new_T_a7beb(kCrashOnError)).compiler_value_const_c8d05()
}

pub unsafe fn MakeRef_Object(broker: *mut JSHeapBroker, object: Handle<Object>) -> ObjectRef {
    TryMakeRef_Object(broker, object, Flags::<u32, u32>::base_new_T_a7beb(kCrashOnError)).compiler_value_const_89a8a()
}

pub unsafe fn MakeRef_PropertyCell(broker: *mut JSHeapBroker, object: Handle<PropertyCell>) -> PropertyCellRef {
    TryMakeRef_PropertyCell(broker, object, Flags::<u32, u32>::base_new_T_a7beb(kCrashOnError))
        .compiler_value_const_20ea4()
}

pub unsafe fn MakeRef_SharedFunctionInfo(
    broker: *mut JSHeapBroker,
    object: Handle<SharedFunctionInfo>,
) -> SharedFunctionInfoRef {
    TryMakeRef_SharedFunctionInfo(broker, object, Flags::<u32, u32>::base_new_T_a7beb(kCrashOnError))
        .compiler_value_const_23901()
}

pub unsafe fn MakeRefAssumeMemoryFence_BytecodeArray(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
) -> BytecodeArrayRef {
    TryMakeRef_BytecodeArray_Tagged_BytecodeArray(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .compiler_value_const_fe64a()
}

pub unsafe fn MakeRefAssumeMemoryFence_ClosureFeedbackCellArray(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<ClosureFeedbackCellArray, Tagged_HeapObject>,
) -> HeapObjectRef {
    TryMakeRef_ClosureFeedbackCellArray(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .compiler_value_const_186cd()
}

pub unsafe fn MakeRefAssumeMemoryFence_Context(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<Context, Tagged_HeapObject>,
) -> ContextRef {
    TryMakeRef_Context_Tagged_Context(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .compiler_value_const_d41bc()
}

pub unsafe fn MakeRefAssumeMemoryFence_DescriptorArray_Tagged_DescriptorArray(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject>,
) -> DescriptorArrayRef {
    TryMakeRef_DescriptorArray_Tagged_DescriptorArray(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .compiler_value_const_ac7a4()
}

pub unsafe fn MakeRefAssumeMemoryFence_FeedbackCell_Tagged_FeedbackCell(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<FeedbackCell, Tagged_HeapObject>,
) -> FeedbackCellRef {
    TryMakeRef_FeedbackCell_Tagged_FeedbackCell(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .compiler_value_const_fb2b3()
}

pub unsafe fn MakeRefAssumeMemoryFence_FixedArray_Tagged_FixedArray(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
) -> FixedArrayRef {
    TryMakeRef_FixedArray_Tagged_FixedArray(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .compiler_value_const_286ff()
}

pub unsafe fn MakeRefAssumeMemoryFence_FunctionTemplateInfo(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<FunctionTemplateInfo, Tagged_HeapObject>,
) -> FunctionTemplateInfoRef {
    TryMakeRef_FunctionTemplateInfo(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .compiler_value_const_3c399()
}

pub unsafe fn MakeRefAssumeMemoryFence_HeapObject_Tagged_HeapObject(
    broker: *mut JSHeapBroker,
    object: Tagged_HeapObject,
) -> HeapObjectRef {
    TryMakeRef_HeapObject_Tagged_HeapObject(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .compiler_value_const_186cd()
}

pub unsafe fn MakeRefAssumeMemoryFence_InternalizedString_Tagged_InternalizedString(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject>,
) -> InternalizedStringRef {
    TryMakeRef_InternalizedString_Tagged_InternalizedString(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .compiler_value_const_73e30()
}

pub unsafe fn MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
) -> JSFunctionRef {
    TryMakeRef_JSFunction_Tagged_JSFunction(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .compiler_value_const_ac41e()
}

pub unsafe fn MakeRefAssumeMemoryFence_JSGlobalObject(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<JSGlobalObject, Tagged_HeapObject>,
) -> JSGlobalObjectRef {
    TryMakeRef_JSGlobalObject(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_387f5()
}

pub unsafe fn MakeRefAssumeMemoryFence_JSGlobalProxy(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<JSGlobalProxy, Tagged_HeapObject>,
) -> JSGlobalProxyRef {
    TryMakeRef_JSGlobalProxy(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_30054()
}

pub unsafe fn MakeRefAssumeMemoryFence_JSObject(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
) -> JSObjectRef {
    TryMakeRef_JSObject_Tagged_JSObject(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .compiler_value_const_7dc3a()
}

pub unsafe fn MakeRefAssumeMemoryFence_Map_Tagged_Map(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
) -> MapRef {
    TryMakeRef_Map_Tagged_Map(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_c8d05()
}

pub unsafe fn MakeRefAssumeMemoryFence_Name_Tagged_Name(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
) -> NameRef {
    TryMakeRef_Name_Tagged_Name(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_191ad()
}

pub unsafe fn MakeRefAssumeMemoryFence_NativeContext(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>,
) -> NativeContextRef {
    TryMakeRef_NativeContext(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_e8b33()
}

pub unsafe fn MakeRefAssumeMemoryFence_Object_Tagged_Object(
    broker: *mut JSHeapBroker,
    object: Tagged_Object,
) -> ObjectRef {
    TryMakeRef_Object_Tagged_Object(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .compiler_value_const_89a8a()
}

pub unsafe fn MakeRefAssumeMemoryFence_RegExpBoilerplateDescription(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<RegExpBoilerplateDescription, Tagged_HeapObject>,
) -> RegExpBoilerplateDescriptionRef {
    TryMakeRef_RegExpBoilerplateDescription(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .compiler_value_const_ee333()
}

pub unsafe fn MakeRefAssumeMemoryFence_ScopeInfo_Tagged_ScopeInfo(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>,
) -> ScopeInfoRef {
    TryMakeRef_ScopeInfo_Tagged_ScopeInfo(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .compiler_value_const_3367b()
}

pub unsafe fn MakeRefAssumeMemoryFence_ScriptContextTable(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<ScriptContextTable, Tagged_HeapObject>,
) -> ScriptContextTableRef {
    TryMakeRef_ScriptContextTable(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_38377()
}

pub unsafe fn MakeRefAssumeMemoryFence_SharedFunctionInfo_Tagged_SharedFunctionInfo(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
) -> SharedFunctionInfoRef {
    TryMakeRef_SharedFunctionInfo_Tagged_SharedFunctionInfo(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .compiler_value_const_23901()
}

pub unsafe fn MakeRefAssumeMemoryFence_Smi(broker: *mut JSHeapBroker, object: Tagged_Smi) -> ObjectRef {
    TryMakeRef_Smi(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_89a8a()
}

pub unsafe fn MakeRefAssumeMemoryFence_JSCallable(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_351e1<JSCallable, Tagged_HeapObject>,
) -> JSReceiverRef {
    TryMakeRef_JSCallable(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_77a4d()
}

pub unsafe fn compiler_MakeRefAssumeMemoryFence_JSHeapBroker_ptr_T_672_0684f<T: Copy>(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_351e1<T, Tagged_HeapObject>,
) -> ObjectRef {
    compiler_TryMakeRef_JSHeapBroker_ptr_T_GetOrCreateDataFlags_633_1b8eb::<T>(
        broker,
        object,
        op_or(kAssumeMemoryFence, kCrashOnError),
    )
    .compiler_value_const_89a8a()
}

pub unsafe fn compiler_MakeRefAssumeMemoryFence_JSHeapBroker_ptr_T_672_6f233<T: Copy>(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_351e1<T, Tagged_Object>,
) -> ObjectRef {
    compiler_TryMakeRef_JSHeapBroker_ptr_T_GetOrCreateDataFlags_633_d1013::<T>(
        broker,
        object,
        op_or(kAssumeMemoryFence, kCrashOnError),
    )
    .compiler_value_const_89a8a()
}

pub unsafe fn MakeRefAssumeMemoryFence_WeakHomomorphicFixedArray(
    broker: *mut JSHeapBroker,
    object: internal_Tagged_c3d49<WeakHomomorphicFixedArray, Tagged_HeapObject>,
) -> WeakHomomorphicFixedArrayRef {
    TryMakeRef_WeakHomomorphicFixedArray(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .compiler_value_const_13d38()
}

pub unsafe fn MakeRefAssumeMemoryFence_680<T: Copy>(broker: *mut JSHeapBroker, object: Handle<T>) -> HeapObjectRef {
    TryMakeRef_645::<T>(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_186cd()
}

pub unsafe fn MakeRefAssumeMemoryFence_ArrayBoilerplateDescription(
    broker: *mut JSHeapBroker,
    object: Handle<ArrayBoilerplateDescription>,
) -> ArrayBoilerplateDescriptionRef {
    TryMakeRef_ArrayBoilerplateDescription(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .compiler_value_const_7eaad()
}

pub unsafe fn MakeRefAssumeMemoryFence_Cell(broker: *mut JSHeapBroker, object: Handle<Cell>) -> CellRef {
    TryMakeRef_Cell(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_2d9ee()
}

pub unsafe fn MakeRefAssumeMemoryFence_ContextCell(
    broker: *mut JSHeapBroker,
    object: Handle<ContextCell>,
) -> ContextCellRef {
    TryMakeRef_ContextCell(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_790a0()
}

pub unsafe fn MakeRefAssumeMemoryFence_DescriptorArray(
    broker: *mut JSHeapBroker,
    object: Handle<DescriptorArray>,
) -> DescriptorArrayRef {
    TryMakeRef_DescriptorArray(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_ac7a4()
}

pub unsafe fn MakeRefAssumeMemoryFence_FeedbackCell(
    broker: *mut JSHeapBroker,
    object: Handle<FeedbackCell>,
) -> FeedbackCellRef {
    TryMakeRef_FeedbackCell(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_fb2b3()
}

pub unsafe fn MakeRefAssumeMemoryFence_FixedArray(
    broker: *mut JSHeapBroker,
    object: Handle<FixedArray>,
) -> FixedArrayRef {
    TryMakeRef_FixedArray(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_286ff()
}

pub unsafe fn MakeRefAssumeMemoryFence_HeapNumber(
    broker: *mut JSHeapBroker,
    object: Handle<HeapNumber>,
) -> HeapNumberRef {
    TryMakeRef_HeapNumber(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_ae610()
}

pub unsafe fn MakeRefAssumeMemoryFence_HeapObject(
    broker: *mut JSHeapBroker,
    object: Handle<HeapObject>,
) -> HeapObjectRef {
    TryMakeRef_HeapObject(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_186cd()
}

pub unsafe fn MakeRefAssumeMemoryFence_InternalizedString(
    broker: *mut JSHeapBroker,
    object: Handle<InternalizedString>,
) -> InternalizedStringRef {
    TryMakeRef_InternalizedString(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_73e30()
}

pub unsafe fn MakeRefAssumeMemoryFence_JSFunction(
    broker: *mut JSHeapBroker,
    object: Handle<JSFunction>,
) -> JSFunctionRef {
    TryMakeRef_JSFunction(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_ac41e()
}

pub unsafe fn MakeRefAssumeMemoryFence_Map(broker: *mut JSHeapBroker, object: Handle<Map>) -> MapRef {
    TryMakeRef_Map(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_c8d05()
}

pub unsafe fn MakeRefAssumeMemoryFence_Name(broker: *mut JSHeapBroker, object: Handle<Name>) -> NameRef {
    TryMakeRef_Name(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_191ad()
}

pub unsafe fn MakeRefAssumeMemoryFence_Object(broker: *mut JSHeapBroker, object: Handle<Object>) -> ObjectRef {
    TryMakeRef_Object(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_89a8a()
}

pub unsafe fn MakeRefAssumeMemoryFence_ObjectBoilerplateDescription(
    broker: *mut JSHeapBroker,
    object: Handle<ObjectBoilerplateDescription>,
) -> ObjectBoilerplateDescriptionRef {
    TryMakeRef_ObjectBoilerplateDescription(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .compiler_value_const_aacab()
}

pub unsafe fn MakeRefAssumeMemoryFence_PropertyCell(
    broker: *mut JSHeapBroker,
    object: Handle<PropertyCell>,
) -> PropertyCellRef {
    TryMakeRef_PropertyCell(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_20ea4()
}

pub unsafe fn MakeRefAssumeMemoryFence_ScopeInfo(broker: *mut JSHeapBroker, object: Handle<ScopeInfo>) -> ScopeInfoRef {
    TryMakeRef_ScopeInfo(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_3367b()
}

pub unsafe fn MakeRefAssumeMemoryFence_SharedFunctionInfo(
    broker: *mut JSHeapBroker,
    object: Handle<SharedFunctionInfo>,
) -> SharedFunctionInfoRef {
    TryMakeRef_SharedFunctionInfo(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_23901()
}

pub unsafe fn MakeRefAssumeMemoryFence_String_(broker: *mut JSHeapBroker, object: Handle<String_>) -> StringRef {
    TryMakeRef_String_(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_8ee3a()
}

pub unsafe fn MakeRefAssumeMemoryFence_Symbol(broker: *mut JSHeapBroker, object: Handle<Symbol>) -> SymbolRef {
    TryMakeRef_Symbol(broker, object, op_or(kAssumeMemoryFence, kCrashOnError)).compiler_value_const_d3e93()
}

pub unsafe fn MakeRefAssumeMemoryFence_TemplateObjectDescription(
    broker: *mut JSHeapBroker,
    object: Handle<TemplateObjectDescription>,
) -> TemplateObjectDescriptionRef {
    TryMakeRef_TemplateObjectDescription(broker, object, op_or(kAssumeMemoryFence, kCrashOnError))
        .compiler_value_const_6b778()
}

impl JSHeapBroker {
    #[inline]
    pub unsafe fn BigInt64Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).BigInt64Array_string_.to_bool() {
            Self::InitBigInt64Array_string(this);
        }
        (*this).BigInt64Array_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn BigUint64Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).BigUint64Array_string_.to_bool() {
            Self::InitBigUint64Array_string(this);
        }
        (*this).BigUint64Array_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn Float16Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).Float16Array_string_.to_bool() {
            Self::InitFloat16Array_string(this);
        }
        (*this).Float16Array_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn Float32Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).Float32Array_string_.to_bool() {
            Self::InitFloat32Array_string(this);
        }
        (*this).Float32Array_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn Float64Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).Float64Array_string_.to_bool() {
            Self::InitFloat64Array_string(this);
        }
        (*this).Float64Array_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn Int16Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).Int16Array_string_.to_bool() {
            Self::InitInt16Array_string(this);
        }
        (*this).Int16Array_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn Int32Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).Int32Array_string_.to_bool() {
            Self::InitInt32Array_string(this);
        }
        (*this).Int32Array_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn Int8Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).Int8Array_string_.to_bool() {
            Self::InitInt8Array_string(this);
        }
        (*this).Int8Array_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn NaN_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).NaN_string_.to_bool() {
            Self::InitNaN_string(this);
        }
        (*this).NaN_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn Uint16Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).Uint16Array_string_.to_bool() {
            Self::InitUint16Array_string(this);
        }
        (*this).Uint16Array_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn Uint32Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).Uint32Array_string_.to_bool() {
            Self::InitUint32Array_string(this);
        }
        (*this).Uint32Array_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn Uint8Array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).Uint8Array_string_.to_bool() {
            Self::InitUint8Array_string(this);
        }
        (*this).Uint8Array_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn Uint8ClampedArray_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).Uint8ClampedArray_string_.to_bool() {
            Self::InitUint8ClampedArray_string(this);
        }
        (*this).Uint8ClampedArray_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn async_resume_task_map(this: *mut Self) -> MapRef {
        if !(*this).async_resume_task_map_.to_bool() {
            Self::InitAsyncResumeTaskMap(this);
        }
        (*this).async_resume_task_map_.compiler_value_const_c8d05()
    }

    #[inline]
    pub unsafe fn bigint_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).bigint_string_.to_bool() {
            Self::Initbigint_string(this);
        }
        (*this).bigint_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn boolean_map(this: *mut Self) -> MapRef {
        if !(*this).boolean_map_.to_bool() {
            Self::InitBooleanMap(this);
        }
        (*this).boolean_map_.compiler_value_const_c8d05()
    }

    #[inline]
    pub unsafe fn boolean_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).boolean_string_.to_bool() {
            Self::Initboolean_string(this);
        }
        (*this).boolean_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn done_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).done_string_.to_bool() {
            Self::Initdone_string(this);
        }
        (*this).done_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn eight_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).eight_string_.to_bool() {
            Self::Initeight_string(this);
        }
        (*this).eight_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn empty_fixed_array(this: *mut Self) -> FixedArrayRef {
        if !(*this).empty_fixed_array_.to_bool() {
            Self::InitEmptyFixedArray(this);
        }
        (*this).empty_fixed_array_.compiler_value_const_286ff()
    }

    #[inline]
    pub unsafe fn empty_function_scope_info(this: *mut Self) -> ScopeInfoRef {
        if !(*this).empty_function_scope_info_.to_bool() {
            Self::InitEmptyFunctionScopeInfo(this);
        }
        (*this).empty_function_scope_info_.compiler_value_const_3367b()
    }

    #[inline]
    pub unsafe fn empty_property_array(this: *mut Self) -> HeapObjectRef {
        if !(*this).empty_property_array_.to_bool() {
            Self::InitEmptyPropertyArray(this);
        }
        (*this).empty_property_array_.compiler_value_const_186cd()
    }

    #[inline]
    pub unsafe fn empty_scope_info(this: *mut Self) -> ScopeInfoRef {
        if !(*this).empty_scope_info_.to_bool() {
            Self::InitEmptyScopeInfo(this);
        }
        (*this).empty_scope_info_.compiler_value_const_3367b()
    }

    #[inline]
    pub unsafe fn empty_slow_element_dictionary(this: *mut Self) -> HeapObjectRef {
        if !(*this).empty_slow_element_dictionary_.to_bool() {
            Self::InitEmptySlowElementDictionary(this);
        }
        (*this).empty_slow_element_dictionary_.compiler_value_const_186cd()
    }

    #[inline]
    pub unsafe fn empty_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).empty_string_.to_bool() {
            Self::Initempty_string(this);
        }
        (*this).empty_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn exec_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).exec_string_.to_bool() {
            Self::Initexec_string(this);
        }
        (*this).exec_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn false_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).false_string_.to_bool() {
            Self::Initfalse_string(this);
        }
        (*this).false_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn false_value(this: *mut Self) -> HeapObjectRef {
        if !(*this).false_value_.to_bool() {
            Self::InitFalseValue(this);
        }
        (*this).false_value_.compiler_value_const_186cd()
    }

    #[inline]
    pub unsafe fn five_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).five_string_.to_bool() {
            Self::Initfive_string(this);
        }
        (*this).five_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn fixed_array_map(this: *mut Self) -> MapRef {
        if !(*this).fixed_array_map_.to_bool() {
            Self::InitFixedArrayMap(this);
        }
        (*this).fixed_array_map_.compiler_value_const_c8d05()
    }

    #[inline]
    pub unsafe fn fixed_cow_array_map(this: *mut Self) -> MapRef {
        if !(*this).fixed_cow_array_map_.to_bool() {
            Self::InitFixedCOWArrayMap(this);
        }
        (*this).fixed_cow_array_map_.compiler_value_const_c8d05()
    }

    #[inline]
    pub unsafe fn fixed_double_array_map(this: *mut Self) -> MapRef {
        if !(*this).fixed_double_array_map_.to_bool() {
            Self::InitFixedDoubleArrayMap(this);
        }
        (*this).fixed_double_array_map_.compiler_value_const_c8d05()
    }

    #[inline]
    pub unsafe fn four_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).four_string_.to_bool() {
            Self::Initfour_string(this);
        }
        (*this).four_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn function_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).function_string_.to_bool() {
            Self::Initfunction_string(this);
        }
        (*this).function_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn get_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).get_string_.to_bool() {
            Self::Initget_string(this);
        }
        (*this).get_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn has_instance_symbol(this: *mut Self) -> SymbolRef {
        if !(*this).has_instance_symbol_.to_bool() {
            Self::Inithas_instance_symbol(this);
        }
        (*this).has_instance_symbol_.compiler_value_const_d3e93()
    }

    #[inline]
    pub unsafe fn heap_number_map(this: *mut Self) -> MapRef {
        if !(*this).heap_number_map_.to_bool() {
            Self::InitHeapNumberMap(this);
        }
        (*this).heap_number_map_.compiler_value_const_c8d05()
    }

    #[inline]
    pub unsafe fn infinity_value(this: *mut Self) -> HeapNumberRef {
        if !(*this).infinity_value_.to_bool() {
            Self::InitInfinityValue(this);
        }
        (*this).infinity_value_.compiler_value_const_ae610()
    }

    #[inline]
    pub unsafe fn iterator_symbol(this: *mut Self) -> SymbolRef {
        if !(*this).iterator_symbol_.to_bool() {
            Self::Inititerator_symbol(this);
        }
        (*this).iterator_symbol_.compiler_value_const_d3e93()
    }

    #[inline]
    pub unsafe fn length_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).length_string_.to_bool() {
            Self::Initlength_string(this);
        }
        (*this).length_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn many_closures_cell_map(this: *mut Self) -> MapRef {
        if !(*this).many_closures_cell_map_.to_bool() {
            Self::InitManyClosuresCellMap(this);
        }
        (*this).many_closures_cell_map_.compiler_value_const_c8d05()
    }

    #[inline]
    pub unsafe fn minus_infinity_value(this: *mut Self) -> HeapNumberRef {
        if !(*this).minus_infinity_value_.to_bool() {
            Self::InitMinusInfinityValue(this);
        }
        (*this).minus_infinity_value_.compiler_value_const_ae610()
    }

    #[inline]
    pub unsafe fn name_dictionary_map(this: *mut Self) -> MapRef {
        if !(*this).name_dictionary_map_.to_bool() {
            Self::InitNameDictionaryMap(this);
        }
        (*this).name_dictionary_map_.compiler_value_const_c8d05()
    }

    #[inline]
    pub unsafe fn name_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).name_string_.to_bool() {
            Self::Initname_string(this);
        }
        (*this).name_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn nan_value(this: *mut Self) -> HeapNumberRef {
        if !(*this).nan_value_.to_bool() {
            Self::InitNanValue(this);
        }
        (*this).nan_value_.compiler_value_const_ae610()
    }

    #[inline]
    pub unsafe fn next_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).next_string_.to_bool() {
            Self::Initnext_string(this);
        }
        (*this).next_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn nine_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).nine_string_.to_bool() {
            Self::Initnine_string(this);
        }
        (*this).nine_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn null_map(this: *mut Self) -> MapRef {
        if !(*this).null_map_.to_bool() {
            Self::InitNullMap(this);
        }
        (*this).null_map_.compiler_value_const_c8d05()
    }

    #[inline]
    pub unsafe fn null_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).null_string_.to_bool() {
            Self::Initnull_string(this);
        }
        (*this).null_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn null_value(this: *mut Self) -> HeapObjectRef {
        if !(*this).null_value_.to_bool() {
            Self::InitNullValue(this);
        }
        (*this).null_value_.compiler_value_const_186cd()
    }

    #[inline]
    pub unsafe fn number_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).number_string_.to_bool() {
            Self::Initnumber_string(this);
        }
        (*this).number_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn object_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).object_string_.to_bool() {
            Self::Initobject_string(this);
        }
        (*this).object_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn one_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).one_string_.to_bool() {
            Self::Initone_string(this);
        }
        (*this).one_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn property_array_map(this: *mut Self) -> MapRef {
        if !(*this).property_array_map_.to_bool() {
            Self::InitPropertyArrayMap(this);
        }
        (*this).property_array_map_.compiler_value_const_c8d05()
    }

    #[inline]
    pub unsafe fn prototype_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).prototype_string_.to_bool() {
            Self::Initprototype_string(this);
        }
        (*this).prototype_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn set_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).set_string_.to_bool() {
            Self::Initset_string(this);
        }
        (*this).set_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn seven_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).seven_string_.to_bool() {
            Self::Initseven_string(this);
        }
        (*this).seven_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn six_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).six_string_.to_bool() {
            Self::Initsix_string(this);
        }
        (*this).six_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn sloppy_arguments_elements_map(this: *mut Self) -> MapRef {
        if !(*this).sloppy_arguments_elements_map_.to_bool() {
            Self::InitSloppyArgumentsElementsMap(this);
        }
        (*this).sloppy_arguments_elements_map_.compiler_value_const_c8d05()
    }

    #[inline]
    pub unsafe fn string_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).string_string_.to_bool() {
            Self::Initstring_string(this);
        }
        (*this).string_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn symbol_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).symbol_string_.to_bool() {
            Self::Initsymbol_string(this);
        }
        (*this).symbol_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn the_hole_value(this: *mut Self) -> HeapObjectRef {
        if !(*this).the_hole_value_.to_bool() {
            Self::InitTheHoleValue(this);
        }
        (*this).the_hole_value_.compiler_value_const_186cd()
    }

    #[inline]
    pub unsafe fn then_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).then_string_.to_bool() {
            Self::Initthen_string(this);
        }
        (*this).then_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn three_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).three_string_.to_bool() {
            Self::Initthree_string(this);
        }
        (*this).three_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn true_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).true_string_.to_bool() {
            Self::Inittrue_string(this);
        }
        (*this).true_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn true_value(this: *mut Self) -> HeapObjectRef {
        if !(*this).true_value_.to_bool() {
            Self::InitTrueValue(this);
        }
        (*this).true_value_.compiler_value_const_186cd()
    }

    #[inline]
    pub unsafe fn two_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).two_string_.to_bool() {
            Self::Inittwo_string(this);
        }
        (*this).two_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn undefined_map(this: *mut Self) -> MapRef {
        if !(*this).undefined_map_.to_bool() {
            Self::InitUndefinedMap(this);
        }
        (*this).undefined_map_.compiler_value_const_c8d05()
    }

    #[inline]
    pub unsafe fn undefined_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).undefined_string_.to_bool() {
            Self::Initundefined_string(this);
        }
        (*this).undefined_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn undefined_value(this: *mut Self) -> HeapObjectRef {
        if !(*this).undefined_value_.to_bool() {
            Self::InitUndefinedValue(this);
        }
        (*this).undefined_value_.compiler_value_const_186cd()
    }

    #[inline]
    pub unsafe fn uninitialized_heap_number_map(this: *mut Self) -> MapRef {
        if !(*this).uninitialized_heap_number_map_.to_bool() {
            Self::InitUninitializedHeapNumberMap(this);
        }
        (*this).uninitialized_heap_number_map_.compiler_value_const_c8d05()
    }

    #[inline]
    pub unsafe fn uninitialized_value(this: *mut Self) -> HeapObjectRef {
        if !(*this).uninitialized_value_.to_bool() {
            Self::InitUninitializedValue(this);
        }
        (*this).uninitialized_value_.compiler_value_const_186cd()
    }

    #[inline]
    pub unsafe fn value_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).value_string_.to_bool() {
            Self::Initvalue_string(this);
        }
        (*this).value_string_.compiler_value_const_73e30()
    }

    #[inline]
    pub unsafe fn zero_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).zero_string_.to_bool() {
            Self::Initzero_string(this);
        }
        (*this).zero_string_.compiler_value_const_73e30()
    }
}
