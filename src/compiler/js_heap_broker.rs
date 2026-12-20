// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-heap-broker-inl.h, src/compiler/js-heap-broker.cc, src/compiler/js-heap-broker.h

use std::ptr;
use crate::instance_types;
use crate::include::v8_maybe::Dtor;
use crate::lib::unordered_map;
use crate::lib::map::{MapMapRefZoneVector, __map_iterator, ne};
use crate::lib::memory::{default_delete, make_unique, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalUnparkedScope, optional};
use crate::lib::ostream::{ostream, print_str, shl, shl_2, shl_3, shl_4};
use crate::lib::span::span;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::unordered_map::{UnorderedMapPairZoneAllocator, eq_hash_const_iterator};
use crate::lib::utility::{pair, swap_mut};
use crate::src::base::flags;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_12, BIT_FIELD_SHIFT_30, BitField};
use crate::src::base::flags::Flags;
use crate::src::base::hashing::Hasher;
use crate::src::base::logging::{check, cmp_ne_impl_hash_value_type, unreachable, v8_fatal};
use crate::src::base::platform::mutex::Mutex;
use crate::src::builtins::builtins_intl::Deref;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::{
    ACQUIRE_LOAD, CallFeedbackContent, ConcurrencyMode, HeapObjectReferenceType, IcCheckType, InlineCacheState,
    KeyedAccessLoadMode, KeyedAccessStoreMode, PtrComprCageBase, RELAXED_LOAD, SpeculationMode, TypeOfFeedback,
    TypeOfFeedbackResult,
};
use crate::src::compiler::access_info::{AccessInfoFactory, PropertyAccessInfo};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::{FeedbackSource, FeedbackSourceEqual, FeedbackSourceHash};
use crate::src::compiler::heap_refs::{
    AccessMode, AllocationSiteRef, ArrowOperatorHelper, Construct, ContextRef, DataHandlerRef, FixedArrayRef,
    FunctionTemplateInfoRef, HeapNumberRef, HeapObjectRef, InternalizedStringRef, JSArrayRef, JSFunctionData,
    JSObjectRef, JSReceiverRef, MapRef, NameRef, NativeContextRef, ObjectData, ObjectRef,
    OptionalArrayBoilerplateDescriptionRef, OptionalCellRef, OptionalContextCellRef, OptionalDescriptorArrayRef,
    OptionalFeedbackCellRef, OptionalFixedArrayRef, OptionalHeapNumberRef, OptionalHeapObjectRef,
    OptionalInternalizedStringRef, OptionalJSObjectRef, OptionalJSReceiverRef, OptionalMapRef, OptionalNameRef,
    OptionalNativeContextRef, OptionalObjectBoilerplateDescriptionRef, OptionalObjectRef, OptionalRef,
    OptionalScopeInfoRef, OptionalSymbolRef, PropertyCellRef, RegExpBoilerplateDescriptionRef, ScopeInfoRef,
    ScriptContextTableRef, StringRef, SymbolRef, WeakHomomorphicFixedArrayRef, eq,
};
use crate::src::compiler::processed_feedback::{
    BinaryOperationFeedback, CallFeedback, CompareOperationFeedback, ElementAccessFeedback, ForInFeedback,
    GlobalAccessFeedback, HomomorphicPropertyAccessFeedback, InstanceOfFeedback, InsufficientFeedback,
    JumpLoopFeedback, KeyedAccessMode, LiteralFeedback, MegaDOMPropertyAccessFeedback, NamedAccessFeedback,
    ProcessedFeedback, ProcessedFeedbackKind, ProxyFeedback, RegExpLiteralFeedback, TemplateObjectFeedback,
    TypeOfOpFeedback,
};
use crate::src::compiler::refs_map::{AddressMatcher, RefsMap};
use crate::src::copies::base::logging::{cmp_eq_impl_broker_mode, cmp_eq_impl_processed_feedback_kind};
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::copies::lib::ostream::{endl, shl_map_ref, shl_name_ref, shl_string_2, shl_void};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, MapHandles};
use crate::src::handles::maybe_handles::MaybeObjectDirectHandle;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::ParkedMutexGuardIf;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::{
    CastTraitsHeapObject, cast, try_cast, try_cast_smi, try_cast_tagged, try_cast_tagged_smi, try_cast_tagged_union,
};
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::{Context, NativeContext, ScriptContextTable};
use crate::src::objects::elements_kind::{ElementsKind, get_initial_fast_elements_kind, is_fast_elements_kind};
use crate::src::objects::feedback_vector::{
    FeedbackNexus, FeedbackSlotKind, FeedbackVector, NexusConfig, is_define_keyed_own_ic_kind,
    is_define_keyed_own_property_in_literal_kind, is_keyed_has_ic_kind, is_keyed_load_ic_kind, is_keyed_store_ic_kind,
    is_store_in_array_literal_ic_kind,
};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::WeakHomomorphicFixedArray;
use crate::src::objects::heap_object::{HeapObject, is_js_function_heap_object, is_property_cell};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::literal_objects::RegExpBoilerplateDescription;
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{is_heap_object, is_smi_object};
use crate::src::objects::objects::{Brief, Object};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint, ForInHint};
use crate::src::objects::union::{JSCallable, MaybeObject};
use crate::src::roots::roots::RootIndex;
use crate::src::utils::address_map::RootIndexMap;
use crate::src::utils::identity_map::CanonicalHandlesMap;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::{ConstructWithSlotKind, Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{ZoneMapMapRefZoneVector, ZoneUnorderedMap, ZoneVector};
#[cfg(feature = "dchecks")]
use crate::{
    src::base::thread_id::ThreadId, src::objects::elements_kind::is_typed_array_or_rab_gsab_typed_array_elements_kind,
    src::objects::feedback_vector::is_load_ic_kind,
};

macro_rules! trace_broker_missing {
    ($broker:expr, $object:expr) => {
        if crate::src::compiler::js_heap_broker::JSHeapBroker::tracing_enabled($broker) {
            {
                rt::temp!(t, crate::src::utils::ostreams::StdoutStream);
                rt::temp!(t_2, crate::lib::string::string);
                crate::src::utils::ostreams::StdoutStream::construct(t.p());
                crate::lib::ostream::ostream::shl(
                    crate::lib::ostream::shl(
                        crate::lib::ostream::shl_2(
                            crate::lib::ostream::shl(
                                crate::lib::ostream::shl(
                                    crate::lib::ostream::shl(
                                        crate::lib::ostream::shl_3::<_, *const crate::src::objects::objects::Brief>(
                                            crate::lib::ostream::shl(
                                                crate::lib::ostream::shl(
                                                    crate::src::copies::lib::ostream::shl_string_2(t.live(), {
                                                        crate::src::compiler::js_heap_broker::JSHeapBroker::trace(
                                                            t_2.p(),
                                                            $broker,
                                                        );
                                                        t_2.live()
                                                    }),
                                                    rt::literal(b"Missing \0"),
                                                ),
                                                rt::literal(b"ObjectData for \0"),
                                            ),
                                            &crate::src::objects::objects::Brief::new($object.base),
                                        ),
                                        rt::literal(b" (\0"),
                                    ),
                                    rt::literal(b"../../src/compiler/js-heap-broker.h\0"),
                                ),
                                rt::literal(b":\0"),
                            ),
                            639,
                        ),
                        rt::literal(b")\0"),
                    ) as *mut crate::lib::ostream::ostream,
                    Some(crate::src::copies::lib::ostream::endl),
                );
            }
        }
    };
}
pub(crate) use trace_broker_missing;

macro_rules! trace_broker_missing_2 {
    ($broker:expr, $object:expr) => {
        if crate::src::compiler::js_heap_broker::JSHeapBroker::tracing_enabled($broker) {
            {
                rt::temp!(t, crate::src::utils::ostreams::StdoutStream);
                rt::temp!(t_2, crate::lib::string::string);
                crate::src::utils::ostreams::StdoutStream::construct(t.p());
                crate::lib::ostream::ostream::shl(
                    crate::lib::ostream::shl(
                        crate::lib::ostream::shl_2(
                            crate::lib::ostream::shl(
                                crate::lib::ostream::shl(
                                    crate::lib::ostream::shl(
                                        crate::lib::ostream::shl_3::<_, *const crate::src::objects::objects::Brief>(
                                            crate::lib::ostream::shl(
                                                crate::lib::ostream::shl(
                                                    crate::src::copies::lib::ostream::shl_string_2(t.live(), {
                                                        crate::src::compiler::js_heap_broker::JSHeapBroker::trace(
                                                            t_2.p(),
                                                            $broker,
                                                        );
                                                        t_2.live()
                                                    }),
                                                    rt::literal(b"Missing \0"),
                                                ),
                                                rt::literal(b"ObjectData for \0"),
                                            ),
                                            &crate::src::objects::objects::Brief::new($object.base.base),
                                        ),
                                        rt::literal(b" (\0"),
                                    ),
                                    rt::literal(b"../../src/compiler/js-heap-broker.h\0"),
                                ),
                                rt::literal(b":\0"),
                            ),
                            639,
                        ),
                        rt::literal(b")\0"),
                    ) as *mut crate::lib::ostream::ostream,
                    Some(crate::src::copies::lib::ostream::endl),
                );
            }
        }
    };
}
pub(crate) use trace_broker_missing_2;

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
pub struct PropertyAccessTargetHash {
    pub _empty: u8,
}

impl PropertyAccessTargetHash {
    #[inline]
    pub unsafe fn call(self, pair: *const PropertyAccessTarget) -> usize {
        Hasher::combine_usize_access_mode(
            MapRef::object(&raw const (*pair).map).base.address(),
            &NameRef::object(&raw const (*pair).name).base.address(),
            &raw const (*pair).mode,
            &if (*pair).handler.has_value() {
                ObjectRef::object(ArrowOperatorHelper::arrow(&mut (*pair).handler.arrow_object_ref())).base.address()
            } else {
                0
            },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyAccessTargetEqual {
    pub _empty: u8,
}

impl PropertyAccessTargetEqual {
    #[inline]
    pub unsafe fn call(self, lhs: *const PropertyAccessTarget, rhs: *const PropertyAccessTarget) -> bool {
        ObjectRef::equals(&raw const (*lhs).map.base.base, (*rhs).map.base.base)
            && ObjectRef::equals(&raw const (*lhs).name.base.base, (*rhs).name.base.base)
            && (*lhs).mode == (*rhs).mode
            && eq((*lhs).handler, (*rhs).handler)
    }
}

pub type GetOrCreateDataFlag = u32;
/// If set, a failure to create the data object results in a crash.
pub const CRASH_ON_ERROR: GetOrCreateDataFlag = 1 << 0;
/// If set, data construction assumes that the given object is protected by
/// a memory fence (e.g. acquire-release) and thus fields required for
/// construction (like Object::map) are safe to read. The protection can
/// extend to some other situations as well.
pub const ASSUME_MEMORY_FENCE: GetOrCreateDataFlag = 1 << 1;

#[inline]
pub unsafe fn bitor(lhs: GetOrCreateDataFlag, rhs: GetOrCreateDataFlag) -> Flags<u32, u32, u32> {
    flags::bitor(Flags::from_flag(lhs), rhs)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSHeapBroker {
    pub isolate: *mut Isolate,
    pub cage_base: PtrComprCageBase,
    pub zone: *mut Zone,
    pub target_native_context: OptionalNativeContextRef,
    pub refs: *mut RefsMap,
    pub root_index_map: RootIndexMap,
    pub mode: BrokerMode,
    pub tracing_enabled: bool,
    pub code_kind: CodeKind,
    pub ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub local_isolate: *mut LocalIsolate,
    /// The CanonicalHandlesMap is owned by the compilation info.
    pub canonical_handles: *mut CanonicalHandlesMap,
    pub trace_indentation: u32,
    pub js_function_cache_worklist: *mut JSFunctionData,
    pub is_draining_js_function_cache_worklist: bool,
    pub feedback: ZoneUnorderedMap<FeedbackSource, *const ProcessedFeedback, FeedbackSourceHash, FeedbackSourceEqual>,
    pub property_access_infos:
        ZoneUnorderedMap<PropertyAccessTarget, PropertyAccessInfo, PropertyAccessTargetHash, PropertyAccessTargetEqual>,
    pub undefined_value: OptionalHeapObjectRef,
    pub the_hole_value: OptionalHeapObjectRef,
    pub null_value: OptionalHeapObjectRef,
    pub true_value: OptionalHeapObjectRef,
    pub false_value: OptionalHeapObjectRef,
    pub empty_string: OptionalInternalizedStringRef,
    pub prototype_string: OptionalInternalizedStringRef,
    pub name_string: OptionalInternalizedStringRef,
    pub length_string: OptionalInternalizedStringRef,
    pub byte_array_map: OptionalMapRef,
    pub fixed_array_map: OptionalMapRef,
    pub fixed_cow_array_map: OptionalMapRef,
    pub fixed_double_array_map: OptionalMapRef,
    pub hash_table_map: OptionalMapRef,
    pub symbol_map: OptionalMapRef,
    pub seq_one_byte_string_map: OptionalMapRef,
    pub internalized_one_byte_string_map: OptionalMapRef,
    pub shared_function_info_map: OptionalMapRef,
    pub cell_map: OptionalMapRef,
    pub global_property_cell_map: OptionalMapRef,
    pub heap_number_map: OptionalMapRef,
    pub transition_array_map: OptionalMapRef,
    pub property_array_map: OptionalMapRef,
    pub weak_fixed_array_map: OptionalMapRef,
    pub empty_enum_cache: OptionalHeapObjectRef,
    pub empty_scope_info: OptionalScopeInfoRef,
    pub empty_property_array: OptionalHeapObjectRef,
    pub empty_fixed_array: OptionalFixedArrayRef,
    pub empty_descriptor_array: OptionalDescriptorArrayRef,
    pub empty_weak_array_list: OptionalHeapObjectRef,
    pub invalid_prototype_validity_cell: OptionalCellRef,
    pub many_closures_cell: OptionalFeedbackCellRef,
    pub arguments_marker: OptionalHeapObjectRef,
    pub exception: OptionalHeapObjectRef,
    pub hash_table_hole_value: OptionalHeapObjectRef,
    pub optimized_out: OptionalHeapObjectRef,
    pub promise_hole_value: OptionalHeapObjectRef,
    pub property_cell_hole_value: OptionalHeapObjectRef,
    pub stale_register: OptionalHeapObjectRef,
    pub termination_exception: OptionalHeapObjectRef,
    pub tdz_hole_value: OptionalHeapObjectRef,
    pub uninitialized_value: OptionalHeapObjectRef,
    pub meta_map: OptionalMapRef,
    pub weak_homomorphic_fixed_array_map: OptionalMapRef,
    pub free_space_map: OptionalMapRef,
    pub one_pointer_filler_map: OptionalMapRef,
    pub two_pointer_filler_map: OptionalMapRef,
    pub accessor_info_map: OptionalMapRef,
    pub array_list_map: OptionalMapRef,
    pub bigint_map: OptionalMapRef,
    pub closure_feedback_cell_array_map: OptionalMapRef,
    pub context_cell_map: OptionalMapRef,
    pub coverage_info_map: OptionalMapRef,
    pub dictionary_template_info_map: OptionalMapRef,
    pub double_string_cache_map: OptionalMapRef,
    pub feedback_metadata_map: OptionalMapRef,
    pub feedback_vector_map: OptionalMapRef,
    pub foreign_map: OptionalMapRef,
    pub hash_seed_wrapper_map: OptionalMapRef,
    pub function_template_info_map: OptionalMapRef,
    pub global_dictionary_map: OptionalMapRef,
    pub interceptor_info_map: OptionalMapRef,
    pub many_closures_cell_map: OptionalMapRef,
    pub mega_dom_handler_map: OptionalMapRef,
    pub module_info_map: OptionalMapRef,
    pub name_dictionary_map: OptionalMapRef,
    pub name_to_index_hash_table_map: OptionalMapRef,
    pub no_closures_cell_map: OptionalMapRef,
    pub number_dictionary_map: OptionalMapRef,
    pub object_boilerplate_description_map: OptionalMapRef,
    pub object_template_info_map: OptionalMapRef,
    pub one_closure_cell_map: OptionalMapRef,
    pub ordered_hash_map_map: OptionalMapRef,
    pub ordered_hash_set_map: OptionalMapRef,
    pub ordered_name_dictionary_map: OptionalMapRef,
    pub preparse_data_map: OptionalMapRef,
    pub regexp_match_info_map: OptionalMapRef,
    pub registered_symbol_table_map: OptionalMapRef,
    pub scope_info_map: OptionalMapRef,
    pub script_context_table_map: OptionalMapRef,
    pub sloppy_arguments_elements_map: OptionalMapRef,
    pub simple_name_dictionary_map: OptionalMapRef,
    pub simple_number_dictionary_map: OptionalMapRef,
    pub small_ordered_hash_map_map: OptionalMapRef,
    pub small_ordered_hash_set_map: OptionalMapRef,
    pub small_ordered_name_dictionary_map: OptionalMapRef,
    pub source_text_module_map: OptionalMapRef,
    pub swiss_name_dictionary_map: OptionalMapRef,
    pub synthetic_module_map: OptionalMapRef,
    pub wasm_func_ref_map: OptionalMapRef,
    pub wasm_null_map: OptionalMapRef,
    pub wasm_resume_data_map: OptionalMapRef,
    pub wasm_continuation_object_map: OptionalMapRef,
    pub wasm_stack_object_map: OptionalMapRef,
    pub wasm_type_info_map: OptionalMapRef,
    pub weak_array_list_map: OptionalMapRef,
    pub ephemeron_hash_table_map: OptionalMapRef,
    pub embedder_data_array_map: OptionalMapRef,
    pub weak_cell_map: OptionalMapRef,
    pub uninitialized_heap_number_map: OptionalMapRef,
    pub atom_regexp_data_map: OptionalMapRef,
    pub code_map: OptionalMapRef,
    pub debug_info_map: OptionalMapRef,
    pub instruction_stream_map: OptionalMapRef,
    pub interpreter_data_map: OptionalMapRef,
    pub ir_regexp_data_map: OptionalMapRef,
    pub protected_fixed_array_map: OptionalMapRef,
    pub protected_weak_fixed_array_map: OptionalMapRef,
    pub regexp_data_map: OptionalMapRef,
    pub shared_function_info_wrapper_map: OptionalMapRef,
    pub trusted_foreign_map: OptionalMapRef,
    pub trusted_weak_fixed_array_map: OptionalMapRef,
    pub wasm_capi_function_data_map: OptionalMapRef,
    pub wasm_dispatch_table_map: OptionalMapRef,
    pub wasm_dispatch_table_for_imports_map: OptionalMapRef,
    pub wasm_exported_function_data_map: OptionalMapRef,
    pub wasm_import_data_map: OptionalMapRef,
    pub wasm_internal_function_map: OptionalMapRef,
    pub wasm_suspender_object_map: OptionalMapRef,
    pub wasm_trusted_instance_data_map: OptionalMapRef,
    pub bytecode_array_map: OptionalMapRef,
    pub trusted_byte_array_map: OptionalMapRef,
    pub trusted_fixed_array_map: OptionalMapRef,
    pub uncompiled_data_without_preparse_data_map: OptionalMapRef,
    pub uncompiled_data_with_preparse_data_map: OptionalMapRef,
    pub uncompiled_data_without_preparse_data_with_job_map: OptionalMapRef,
    pub uncompiled_data_with_preparse_data_and_job_map: OptionalMapRef,
    pub seq_two_byte_string_map: OptionalMapRef,
    pub cons_two_byte_string_map: OptionalMapRef,
    pub cons_one_byte_string_map: OptionalMapRef,
    pub thin_two_byte_string_map: OptionalMapRef,
    pub thin_one_byte_string_map: OptionalMapRef,
    pub sliced_two_byte_string_map: OptionalMapRef,
    pub sliced_one_byte_string_map: OptionalMapRef,
    pub external_two_byte_string_map: OptionalMapRef,
    pub external_one_byte_string_map: OptionalMapRef,
    pub internalized_two_byte_string_map: OptionalMapRef,
    pub external_internalized_two_byte_string_map: OptionalMapRef,
    pub external_internalized_one_byte_string_map: OptionalMapRef,
    pub uncached_external_internalized_two_byte_string_map: OptionalMapRef,
    pub uncached_external_internalized_one_byte_string_map: OptionalMapRef,
    pub uncached_external_two_byte_string_map: OptionalMapRef,
    pub uncached_external_one_byte_string_map: OptionalMapRef,
    pub shared_seq_one_byte_string_map: OptionalMapRef,
    pub shared_seq_two_byte_string_map: OptionalMapRef,
    pub shared_external_one_byte_string_map: OptionalMapRef,
    pub shared_external_two_byte_string_map: OptionalMapRef,
    pub shared_uncached_external_one_byte_string_map: OptionalMapRef,
    pub shared_uncached_external_two_byte_string_map: OptionalMapRef,
    pub undefined_map: OptionalMapRef,
    pub null_map: OptionalMapRef,
    pub boolean_map: OptionalMapRef,
    pub hole_map: OptionalMapRef,
    pub descriptor_array_map: OptionalMapRef,
    pub on_heap_basic_block_profiler_data_map: OptionalMapRef,
    pub turbofan_bitset_type_map: OptionalMapRef,
    pub turbofan_union_type_map: OptionalMapRef,
    pub turbofan_range_type_map: OptionalMapRef,
    pub turbofan_heap_constant_type_map: OptionalMapRef,
    pub turbofan_other_number_constant_type_map: OptionalMapRef,
    pub turboshaft_word32range_type_map: OptionalMapRef,
    pub turboshaft_word32set_type_map: OptionalMapRef,
    pub turboshaft_word64range_type_map: OptionalMapRef,
    pub turboshaft_word64set_type_map: OptionalMapRef,
    pub turboshaft_float64range_type_map: OptionalMapRef,
    pub turboshaft_float64set_type_map: OptionalMapRef,
    pub sort_state_map: OptionalMapRef,
    pub wasm_fast_api_call_data_map: OptionalMapRef,
    pub wasm_string_view_iter_map: OptionalMapRef,
    pub empty_byte_array: OptionalHeapObjectRef,
    pub empty_object_boilerplate_description: OptionalObjectBoilerplateDescriptionRef,
    pub empty_array_boilerplate_description: OptionalArrayBoilerplateDescriptionRef,
    pub empty_closure_feedback_cell_array: OptionalHeapObjectRef,
    pub empty_slow_element_dictionary: OptionalHeapObjectRef,
    pub empty_ordered_hash_map: OptionalHeapObjectRef,
    pub empty_ordered_hash_set: OptionalHeapObjectRef,
    pub empty_feedback_metadata: OptionalHeapObjectRef,
    pub empty_property_dictionary: OptionalHeapObjectRef,
    pub empty_ordered_property_dictionary: OptionalHeapObjectRef,
    pub empty_swiss_property_dictionary: OptionalHeapObjectRef,
    pub noop_named_interceptor_info: OptionalHeapObjectRef,
    pub noop_indexed_interceptor_info: OptionalHeapObjectRef,
    pub empty_array_list: OptionalHeapObjectRef,
    pub empty_weak_fixed_array: OptionalHeapObjectRef,
    pub nan_value: OptionalHeapNumberRef,
    pub undefined_nan_value: OptionalHeapNumberRef,
    pub hole_nan_value: OptionalHeapNumberRef,
    pub infinity_value: OptionalHeapNumberRef,
    pub minus_zero_value: OptionalHeapNumberRef,
    pub minus_infinity_value: OptionalHeapNumberRef,
    pub max_safe_integer: OptionalHeapNumberRef,
    pub max_uint_32: OptionalHeapNumberRef,
    pub smi_min_value: OptionalHeapNumberRef,
    pub smi_max_value_plus_one: OptionalHeapNumberRef,
    pub self_reference_marker: OptionalHeapObjectRef,
    pub basic_block_counters_marker: OptionalHeapObjectRef,
    pub global_this_binding_scope_info: OptionalScopeInfoRef,
    pub empty_function_scope_info: OptionalScopeInfoRef,
    pub native_scope_info: OptionalScopeInfoRef,
    pub shadow_realm_scope_info: OptionalScopeInfoRef,
    pub empty_symbol_table: OptionalHeapObjectRef,
    pub undefined_context_cell: OptionalContextCellRef,
    pub hash_seed: OptionalHeapObjectRef,
    pub preallocated_number_string_table: OptionalFixedArrayRef,
    pub wasm_null: OptionalHeapObjectRef,
    pub enumerable_string: OptionalInternalizedStringRef,
    pub configurable_string: OptionalInternalizedStringRef,
    pub value_string: OptionalInternalizedStringRef,
    pub writable_string: OptionalInternalizedStringRef,
    pub adopt_text_string: OptionalInternalizedStringRef,
    pub approximately_sign_string: OptionalInternalizedStringRef,
    pub base_name_string: OptionalInternalizedStringRef,
    pub accounting_string: OptionalInternalizedStringRef,
    pub break_type_string: OptionalInternalizedStringRef,
    pub calendars_string: OptionalInternalizedStringRef,
    pub cardinal_string: OptionalInternalizedStringRef,
    pub case_first_string: OptionalInternalizedStringRef,
    pub ceil_string: OptionalInternalizedStringRef,
    pub compare_string: OptionalInternalizedStringRef,
    pub collation_string: OptionalInternalizedStringRef,
    pub collations_string: OptionalInternalizedStringRef,
    pub compact_string: OptionalInternalizedStringRef,
    pub compact_display_string: OptionalInternalizedStringRef,
    pub currency_string: OptionalInternalizedStringRef,
    pub currency_display_string: OptionalInternalizedStringRef,
    pub currency_sign_string: OptionalInternalizedStringRef,
    pub date_style_string: OptionalInternalizedStringRef,
    pub date_time_field_string: OptionalInternalizedStringRef,
    pub day_period_string: OptionalInternalizedStringRef,
    pub days_display_string: OptionalInternalizedStringRef,
    pub decimal_string: OptionalInternalizedStringRef,
    pub dialect_string: OptionalInternalizedStringRef,
    pub digital_string: OptionalInternalizedStringRef,
    pub end_range_string: OptionalInternalizedStringRef,
    pub engineering_string: OptionalInternalizedStringRef,
    pub except_zero_string: OptionalInternalizedStringRef,
    pub expand_string: OptionalInternalizedStringRef,
    pub exponent_integer_string: OptionalInternalizedStringRef,
    pub exponent_minus_sign_string: OptionalInternalizedStringRef,
    pub exponent_separator_string: OptionalInternalizedStringRef,
    pub fallback_string: OptionalInternalizedStringRef,
    pub first_string: OptionalInternalizedStringRef,
    pub first_day_string: OptionalInternalizedStringRef,
    pub first_day_of_week_string: OptionalInternalizedStringRef,
    pub floor_string: OptionalInternalizedStringRef,
    pub format_string: OptionalInternalizedStringRef,
    pub format_matcher_string: OptionalInternalizedStringRef,
    pub fraction_string: OptionalInternalizedStringRef,
    pub fractional_digits_string: OptionalInternalizedStringRef,
    pub fractional_second_string: OptionalInternalizedStringRef,
    pub full_string: OptionalInternalizedStringRef,
    pub granularity_string: OptionalInternalizedStringRef,
    pub grapheme_string: OptionalInternalizedStringRef,
    pub group_string: OptionalInternalizedStringRef,
    pub h11_string: OptionalInternalizedStringRef,
    pub h12_string: OptionalInternalizedStringRef,
    pub h23_string: OptionalInternalizedStringRef,
    pub h24_string: OptionalInternalizedStringRef,
    pub half_ceil_string: OptionalInternalizedStringRef,
    pub half_even_string: OptionalInternalizedStringRef,
    pub half_expand_string: OptionalInternalizedStringRef,
    pub half_floor_string: OptionalInternalizedStringRef,
    pub half_trunc_string: OptionalInternalizedStringRef,
    pub hour12_string: OptionalInternalizedStringRef,
    pub hour_cycle_string: OptionalInternalizedStringRef,
    pub hour_cycles_string: OptionalInternalizedStringRef,
    pub hours_display_string: OptionalInternalizedStringRef,
    pub ideo_string: OptionalInternalizedStringRef,
    pub ignore_punctuation_string: OptionalInternalizedStringRef,
    pub invalid_date_string: OptionalInternalizedStringRef,
    pub integer_string: OptionalInternalizedStringRef,
    pub is_word_like_string: OptionalInternalizedStringRef,
    pub kana_string: OptionalInternalizedStringRef,
    pub language_string: OptionalInternalizedStringRef,
    pub language_display_string: OptionalInternalizedStringRef,
    pub less_precision_string: OptionalInternalizedStringRef,
    pub letter_string: OptionalInternalizedStringRef,
    pub list_string: OptionalInternalizedStringRef,
    pub literal_string: OptionalInternalizedStringRef,
    pub locale_string: OptionalInternalizedStringRef,
    pub locale_matcher_string: OptionalInternalizedStringRef,
    pub loose_string: OptionalInternalizedStringRef,
    pub lower_string: OptionalInternalizedStringRef,
    pub ltr_string: OptionalInternalizedStringRef,
    pub maximum_fraction_digits_string: OptionalInternalizedStringRef,
    pub maximum_significant_digits_string: OptionalInternalizedStringRef,
    pub microseconds_display_string: OptionalInternalizedStringRef,
    pub milliseconds_display_string: OptionalInternalizedStringRef,
    pub min2_string: OptionalInternalizedStringRef,
    pub minimal_days_string: OptionalInternalizedStringRef,
    pub minimum_fraction_digits_string: OptionalInternalizedStringRef,
    pub minimum_integer_digits_string: OptionalInternalizedStringRef,
    pub minimum_significant_digits_string: OptionalInternalizedStringRef,
    pub minus_0: OptionalInternalizedStringRef,
    pub minus_sign_string: OptionalInternalizedStringRef,
    pub minutes_display_string: OptionalInternalizedStringRef,
    pub months_display_string: OptionalInternalizedStringRef,
    pub more_precision_string: OptionalInternalizedStringRef,
    pub nan_string: OptionalInternalizedStringRef,
    pub nanoseconds_display_string: OptionalInternalizedStringRef,
    pub narrow_symbol_string: OptionalInternalizedStringRef,
    pub negative_string: OptionalInternalizedStringRef,
    pub never_string: OptionalInternalizedStringRef,
    pub none_string: OptionalInternalizedStringRef,
    pub notation_string: OptionalInternalizedStringRef,
    pub normal_string: OptionalInternalizedStringRef,
    pub numbering_system_string: OptionalInternalizedStringRef,
    pub numbering_systems_string: OptionalInternalizedStringRef,
    pub numeric_string: OptionalInternalizedStringRef,
    pub ordinal_string: OptionalInternalizedStringRef,
    pub percent_sign_string: OptionalInternalizedStringRef,
    pub plus_sign_string: OptionalInternalizedStringRef,
    pub quarter_string: OptionalInternalizedStringRef,
    pub region_string: OptionalInternalizedStringRef,
    pub related_year_string: OptionalInternalizedStringRef,
    pub rounding_priority_string: OptionalInternalizedStringRef,
    pub rtl_string: OptionalInternalizedStringRef,
    pub scientific_string: OptionalInternalizedStringRef,
    pub seconds_display_string: OptionalInternalizedStringRef,
    pub segment_string: OptionalInternalizedStringRef,
    pub segment_iterator_string: OptionalInternalizedStringRef,
    pub segments_string: OptionalInternalizedStringRef,
    pub sensitivity_string: OptionalInternalizedStringRef,
    pub sep_string: OptionalInternalizedStringRef,
    pub shared_string: OptionalInternalizedStringRef,
    pub sign_display_string: OptionalInternalizedStringRef,
    pub standard_string: OptionalInternalizedStringRef,
    pub start_range_string: OptionalInternalizedStringRef,
    pub strict_string: OptionalInternalizedStringRef,
    pub strip_if_integer_string: OptionalInternalizedStringRef,
    pub style_string: OptionalInternalizedStringRef,
    pub term_string: OptionalInternalizedStringRef,
    pub text_info_string: OptionalInternalizedStringRef,
    pub time_style_string: OptionalInternalizedStringRef,
    pub time_zones_string: OptionalInternalizedStringRef,
    pub trailing_zero_display_string: OptionalInternalizedStringRef,
    pub trunc_string: OptionalInternalizedStringRef,
    pub two_digit_string: OptionalInternalizedStringRef,
    pub type_string: OptionalInternalizedStringRef,
    pub unknown_string: OptionalInternalizedStringRef,
    pub upper_string: OptionalInternalizedStringRef,
    pub usage_string: OptionalInternalizedStringRef,
    pub use_grouping_string: OptionalInternalizedStringRef,
    pub unit_display_string: OptionalInternalizedStringRef,
    pub variants_string: OptionalInternalizedStringRef,
    pub weekday_string: OptionalInternalizedStringRef,
    pub weekend_string: OptionalInternalizedStringRef,
    pub weeks_display_string: OptionalInternalizedStringRef,
    pub week_info_string: OptionalInternalizedStringRef,
    pub year_name_string: OptionalInternalizedStringRef,
    pub years_display_string: OptionalInternalizedStringRef,
    pub ascii_nul_string: OptionalInternalizedStringRef,
    pub ascii_soh_string: OptionalInternalizedStringRef,
    pub ascii_stx_string: OptionalInternalizedStringRef,
    pub ascii_etx_string: OptionalInternalizedStringRef,
    pub ascii_eot_string: OptionalInternalizedStringRef,
    pub ascii_enq_string: OptionalInternalizedStringRef,
    pub ascii_ack_string: OptionalInternalizedStringRef,
    pub ascii_bel_string: OptionalInternalizedStringRef,
    pub ascii_bs_string: OptionalInternalizedStringRef,
    pub ascii_ht_string: OptionalInternalizedStringRef,
    pub ascii_lf_string: OptionalInternalizedStringRef,
    pub ascii_vt_string: OptionalInternalizedStringRef,
    pub ascii_ff_string: OptionalInternalizedStringRef,
    pub ascii_cr_string: OptionalInternalizedStringRef,
    pub ascii_so_string: OptionalInternalizedStringRef,
    pub ascii_si_string: OptionalInternalizedStringRef,
    pub ascii_dle_string: OptionalInternalizedStringRef,
    pub ascii_dc1_string: OptionalInternalizedStringRef,
    pub ascii_dc2_string: OptionalInternalizedStringRef,
    pub ascii_dc3_string: OptionalInternalizedStringRef,
    pub ascii_dc4_string: OptionalInternalizedStringRef,
    pub ascii_nak_string: OptionalInternalizedStringRef,
    pub ascii_syn_string: OptionalInternalizedStringRef,
    pub ascii_etb_string: OptionalInternalizedStringRef,
    pub ascii_can_string: OptionalInternalizedStringRef,
    pub ascii_em_string: OptionalInternalizedStringRef,
    pub ascii_sub_string: OptionalInternalizedStringRef,
    pub ascii_esc_string: OptionalInternalizedStringRef,
    pub ascii_fs_string: OptionalInternalizedStringRef,
    pub ascii_gs_string: OptionalInternalizedStringRef,
    pub ascii_rs_string: OptionalInternalizedStringRef,
    pub ascii_us_string: OptionalInternalizedStringRef,
    pub space_string: OptionalInternalizedStringRef,
    pub exclamation_mark_string: OptionalInternalizedStringRef,
    pub double_quotes_string: OptionalInternalizedStringRef,
    pub hash_string: OptionalInternalizedStringRef,
    pub dollar_string: OptionalInternalizedStringRef,
    pub percent_sign_string_: OptionalInternalizedStringRef,
    pub ampersand_string: OptionalInternalizedStringRef,
    pub single_quote_string: OptionalInternalizedStringRef,
    pub open_parenthesis_string: OptionalInternalizedStringRef,
    pub close_parenthesis_string: OptionalInternalizedStringRef,
    pub asterisk_string: OptionalInternalizedStringRef,
    pub plus_string: OptionalInternalizedStringRef,
    pub comma_string: OptionalInternalizedStringRef,
    pub minus_string: OptionalInternalizedStringRef,
    pub dot_string: OptionalInternalizedStringRef,
    pub slash_string: OptionalInternalizedStringRef,
    pub zero_string: OptionalInternalizedStringRef,
    pub one_string: OptionalInternalizedStringRef,
    pub two_string: OptionalInternalizedStringRef,
    pub three_string: OptionalInternalizedStringRef,
    pub four_string: OptionalInternalizedStringRef,
    pub five_string: OptionalInternalizedStringRef,
    pub six_string: OptionalInternalizedStringRef,
    pub seven_string: OptionalInternalizedStringRef,
    pub eight_string: OptionalInternalizedStringRef,
    pub nine_string: OptionalInternalizedStringRef,
    pub colon_string: OptionalInternalizedStringRef,
    pub semicolon_string: OptionalInternalizedStringRef,
    pub less_than_string: OptionalInternalizedStringRef,
    pub equals_string: OptionalInternalizedStringRef,
    pub greater_than_string: OptionalInternalizedStringRef,
    pub question_mark_string: OptionalInternalizedStringRef,
    pub at_sign_string: OptionalInternalizedStringRef,
    pub a_string: OptionalInternalizedStringRef,
    pub b_string: OptionalInternalizedStringRef,
    pub c_string: OptionalInternalizedStringRef,
    pub d_string: OptionalInternalizedStringRef,
    pub e_string: OptionalInternalizedStringRef,
    pub f_string: OptionalInternalizedStringRef,
    pub g_string: OptionalInternalizedStringRef,
    pub h_string: OptionalInternalizedStringRef,
    pub i_string: OptionalInternalizedStringRef,
    pub j_string: OptionalInternalizedStringRef,
    pub k_string: OptionalInternalizedStringRef,
    pub l_string: OptionalInternalizedStringRef,
    pub m_string: OptionalInternalizedStringRef,
    pub n_string: OptionalInternalizedStringRef,
    pub o_string: OptionalInternalizedStringRef,
    pub p_string: OptionalInternalizedStringRef,
    pub q_string: OptionalInternalizedStringRef,
    pub r_string: OptionalInternalizedStringRef,
    pub s_string: OptionalInternalizedStringRef,
    pub t_string: OptionalInternalizedStringRef,
    pub u_string: OptionalInternalizedStringRef,
    pub v_string: OptionalInternalizedStringRef,
    pub w_string: OptionalInternalizedStringRef,
    pub x_string: OptionalInternalizedStringRef,
    pub y_string: OptionalInternalizedStringRef,
    pub z_string: OptionalInternalizedStringRef,
    pub open_bracket_string: OptionalInternalizedStringRef,
    pub backslash_string: OptionalInternalizedStringRef,
    pub close_bracket_string: OptionalInternalizedStringRef,
    pub caret_string: OptionalInternalizedStringRef,
    pub underscore_string: OptionalInternalizedStringRef,
    pub backtick_string: OptionalInternalizedStringRef,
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
    pub open_brace_string: OptionalInternalizedStringRef,
    pub pipe_string: OptionalInternalizedStringRef,
    pub close_brace_string: OptionalInternalizedStringRef,
    pub tilde_string: OptionalInternalizedStringRef,
    pub ascii_del_string: OptionalInternalizedStringRef,
    pub latin1_80_string: OptionalInternalizedStringRef,
    pub latin1_81_string: OptionalInternalizedStringRef,
    pub latin1_82_string: OptionalInternalizedStringRef,
    pub latin1_83_string: OptionalInternalizedStringRef,
    pub latin1_84_string: OptionalInternalizedStringRef,
    pub latin1_85_string: OptionalInternalizedStringRef,
    pub latin1_86_string: OptionalInternalizedStringRef,
    pub latin1_87_string: OptionalInternalizedStringRef,
    pub latin1_88_string: OptionalInternalizedStringRef,
    pub latin1_89_string: OptionalInternalizedStringRef,
    pub latin1_8a_string: OptionalInternalizedStringRef,
    pub latin1_8b_string: OptionalInternalizedStringRef,
    pub latin1_8c_string: OptionalInternalizedStringRef,
    pub latin1_8d_string: OptionalInternalizedStringRef,
    pub latin1_8e_string: OptionalInternalizedStringRef,
    pub latin1_8f_string: OptionalInternalizedStringRef,
    pub latin1_90_string: OptionalInternalizedStringRef,
    pub latin1_91_string: OptionalInternalizedStringRef,
    pub latin1_92_string: OptionalInternalizedStringRef,
    pub latin1_93_string: OptionalInternalizedStringRef,
    pub latin1_94_string: OptionalInternalizedStringRef,
    pub latin1_95_string: OptionalInternalizedStringRef,
    pub latin1_96_string: OptionalInternalizedStringRef,
    pub latin1_97_string: OptionalInternalizedStringRef,
    pub latin1_98_string: OptionalInternalizedStringRef,
    pub latin1_99_string: OptionalInternalizedStringRef,
    pub latin1_9a_string: OptionalInternalizedStringRef,
    pub latin1_9b_string: OptionalInternalizedStringRef,
    pub latin1_9c_string: OptionalInternalizedStringRef,
    pub latin1_9d_string: OptionalInternalizedStringRef,
    pub latin1_9e_string: OptionalInternalizedStringRef,
    pub latin1_9f_string: OptionalInternalizedStringRef,
    pub latin1_a0_string: OptionalInternalizedStringRef,
    pub latin1_a1_string: OptionalInternalizedStringRef,
    pub latin1_a2_string: OptionalInternalizedStringRef,
    pub latin1_a3_string: OptionalInternalizedStringRef,
    pub latin1_a4_string: OptionalInternalizedStringRef,
    pub latin1_a5_string: OptionalInternalizedStringRef,
    pub latin1_a6_string: OptionalInternalizedStringRef,
    pub latin1_a7_string: OptionalInternalizedStringRef,
    pub latin1_a8_string: OptionalInternalizedStringRef,
    pub latin1_a9_string: OptionalInternalizedStringRef,
    pub latin1_aa_string: OptionalInternalizedStringRef,
    pub latin1_ab_string: OptionalInternalizedStringRef,
    pub latin1_ac_string: OptionalInternalizedStringRef,
    pub latin1_ad_string: OptionalInternalizedStringRef,
    pub latin1_ae_string: OptionalInternalizedStringRef,
    pub latin1_af_string: OptionalInternalizedStringRef,
    pub latin1_b0_string: OptionalInternalizedStringRef,
    pub latin1_b1_string: OptionalInternalizedStringRef,
    pub latin1_b2_string: OptionalInternalizedStringRef,
    pub latin1_b3_string: OptionalInternalizedStringRef,
    pub latin1_b4_string: OptionalInternalizedStringRef,
    pub latin1_b5_string: OptionalInternalizedStringRef,
    pub latin1_b6_string: OptionalInternalizedStringRef,
    pub latin1_b7_string: OptionalInternalizedStringRef,
    pub latin1_b8_string: OptionalInternalizedStringRef,
    pub latin1_b9_string: OptionalInternalizedStringRef,
    pub latin1_ba_string: OptionalInternalizedStringRef,
    pub latin1_bb_string: OptionalInternalizedStringRef,
    pub latin1_bc_string: OptionalInternalizedStringRef,
    pub latin1_bd_string: OptionalInternalizedStringRef,
    pub latin1_be_string: OptionalInternalizedStringRef,
    pub latin1_bf_string: OptionalInternalizedStringRef,
    pub latin1_c0_string: OptionalInternalizedStringRef,
    pub latin1_c1_string: OptionalInternalizedStringRef,
    pub latin1_c2_string: OptionalInternalizedStringRef,
    pub latin1_c3_string: OptionalInternalizedStringRef,
    pub latin1_c4_string: OptionalInternalizedStringRef,
    pub latin1_c5_string: OptionalInternalizedStringRef,
    pub latin1_c6_string: OptionalInternalizedStringRef,
    pub latin1_c7_string: OptionalInternalizedStringRef,
    pub latin1_c8_string: OptionalInternalizedStringRef,
    pub latin1_c9_string: OptionalInternalizedStringRef,
    pub latin1_ca_string: OptionalInternalizedStringRef,
    pub latin1_cb_string: OptionalInternalizedStringRef,
    pub latin1_cc_string: OptionalInternalizedStringRef,
    pub latin1_cd_string: OptionalInternalizedStringRef,
    pub latin1_ce_string: OptionalInternalizedStringRef,
    pub latin1_cf_string: OptionalInternalizedStringRef,
    pub latin1_d0_string: OptionalInternalizedStringRef,
    pub latin1_d1_string: OptionalInternalizedStringRef,
    pub latin1_d2_string: OptionalInternalizedStringRef,
    pub latin1_d3_string: OptionalInternalizedStringRef,
    pub latin1_d4_string: OptionalInternalizedStringRef,
    pub latin1_d5_string: OptionalInternalizedStringRef,
    pub latin1_d6_string: OptionalInternalizedStringRef,
    pub latin1_d7_string: OptionalInternalizedStringRef,
    pub latin1_d8_string: OptionalInternalizedStringRef,
    pub latin1_d9_string: OptionalInternalizedStringRef,
    pub latin1_da_string: OptionalInternalizedStringRef,
    pub latin1_db_string: OptionalInternalizedStringRef,
    pub latin1_dc_string: OptionalInternalizedStringRef,
    pub latin1_dd_string: OptionalInternalizedStringRef,
    pub latin1_de_string: OptionalInternalizedStringRef,
    pub latin1_df_string: OptionalInternalizedStringRef,
    pub latin1_e0_string: OptionalInternalizedStringRef,
    pub latin1_e1_string: OptionalInternalizedStringRef,
    pub latin1_e2_string: OptionalInternalizedStringRef,
    pub latin1_e3_string: OptionalInternalizedStringRef,
    pub latin1_e4_string: OptionalInternalizedStringRef,
    pub latin1_e5_string: OptionalInternalizedStringRef,
    pub latin1_e6_string: OptionalInternalizedStringRef,
    pub latin1_e7_string: OptionalInternalizedStringRef,
    pub latin1_e8_string: OptionalInternalizedStringRef,
    pub latin1_e9_string: OptionalInternalizedStringRef,
    pub latin1_ea_string: OptionalInternalizedStringRef,
    pub latin1_eb_string: OptionalInternalizedStringRef,
    pub latin1_ec_string: OptionalInternalizedStringRef,
    pub latin1_ed_string: OptionalInternalizedStringRef,
    pub latin1_ee_string: OptionalInternalizedStringRef,
    pub latin1_ef_string: OptionalInternalizedStringRef,
    pub latin1_f0_string: OptionalInternalizedStringRef,
    pub latin1_f1_string: OptionalInternalizedStringRef,
    pub latin1_f2_string: OptionalInternalizedStringRef,
    pub latin1_f3_string: OptionalInternalizedStringRef,
    pub latin1_f4_string: OptionalInternalizedStringRef,
    pub latin1_f5_string: OptionalInternalizedStringRef,
    pub latin1_f6_string: OptionalInternalizedStringRef,
    pub latin1_f7_string: OptionalInternalizedStringRef,
    pub latin1_f8_string: OptionalInternalizedStringRef,
    pub latin1_f9_string: OptionalInternalizedStringRef,
    pub latin1_fa_string: OptionalInternalizedStringRef,
    pub latin1_fb_string: OptionalInternalizedStringRef,
    pub latin1_fc_string: OptionalInternalizedStringRef,
    pub latin1_fd_string: OptionalInternalizedStringRef,
    pub latin1_fe_string: OptionalInternalizedStringRef,
    pub latin1_ff_string: OptionalInternalizedStringRef,
    pub add_string: OptionalInternalizedStringRef,
    pub aggregate_error_string: OptionalInternalizedStringRef,
    pub alphabet_string: OptionalInternalizedStringRef,
    pub always_string: OptionalInternalizedStringRef,
    pub anonymous_string: OptionalInternalizedStringRef,
    pub apply_string: OptionalInternalizedStringRef,
    pub arguments_string: OptionalInternalizedStringRef,
    pub arguments_string_: OptionalInternalizedStringRef,
    pub arguments_to_string: OptionalInternalizedStringRef,
    pub array_string: OptionalInternalizedStringRef,
    pub array_to_string: OptionalInternalizedStringRef,
    pub array_buffer_string: OptionalInternalizedStringRef,
    pub array_iterator_string: OptionalInternalizedStringRef,
    pub as_string: OptionalInternalizedStringRef,
    pub assert_string: OptionalInternalizedStringRef,
    pub async_string: OptionalInternalizedStringRef,
    pub auto_string: OptionalInternalizedStringRef,
    pub bigint64_array_string: OptionalInternalizedStringRef,
    pub bigint_string: OptionalInternalizedStringRef,
    pub bigint_string_: OptionalInternalizedStringRef,
    pub big_uint64_array_string: OptionalInternalizedStringRef,
    pub bind_string: OptionalInternalizedStringRef,
    pub blank_string: OptionalInternalizedStringRef,
    pub boolean_string: OptionalInternalizedStringRef,
    pub boolean_string_: OptionalInternalizedStringRef,
    pub boolean_to_string: OptionalInternalizedStringRef,
    pub bound__string: OptionalInternalizedStringRef,
    pub buffer_string: OptionalInternalizedStringRef,
    pub byte_length_string: OptionalInternalizedStringRef,
    pub byte_offset_string: OptionalInternalizedStringRef,
    pub calendar_string: OptionalInternalizedStringRef,
    pub calendar_id_string: OptionalInternalizedStringRef,
    pub calendar_name_string: OptionalInternalizedStringRef,
    pub callee_string: OptionalInternalizedStringRef,
    pub caller_string: OptionalInternalizedStringRef,
    pub cause_string: OptionalInternalizedStringRef,
    pub character_string: OptionalInternalizedStringRef,
    pub code_string: OptionalInternalizedStringRef,
    pub column_string: OptionalInternalizedStringRef,
    pub compile_error_string: OptionalInternalizedStringRef,
    pub computed_string: OptionalInternalizedStringRef,
    pub conjunction_string: OptionalInternalizedStringRef,
    pub console_string: OptionalInternalizedStringRef,
    pub constrain_string: OptionalInternalizedStringRef,
    pub construct_string: OptionalInternalizedStringRef,
    pub current_string: OptionalInternalizedStringRef,
    pub date_string: OptionalInternalizedStringRef,
    pub date_to_string: OptionalInternalizedStringRef,
    pub date_add_string: OptionalInternalizedStringRef,
    pub date_from_fields_string: OptionalInternalizedStringRef,
    pub date_until_string: OptionalInternalizedStringRef,
    pub day_string: OptionalInternalizedStringRef,
    pub day_of_week_string: OptionalInternalizedStringRef,
    pub day_of_year_string: OptionalInternalizedStringRef,
    pub days_string: OptionalInternalizedStringRef,
    pub days_in_month_string: OptionalInternalizedStringRef,
    pub days_in_week_string: OptionalInternalizedStringRef,
    pub days_in_year_string: OptionalInternalizedStringRef,
    pub default_string: OptionalInternalizedStringRef,
    pub defer_string: OptionalInternalizedStringRef,
    pub deferred_module_string: OptionalInternalizedStringRef,
    pub define_property_string: OptionalInternalizedStringRef,
    pub delete_property_string: OptionalInternalizedStringRef,
    pub detached_string: OptionalInternalizedStringRef,
    pub direction_string: OptionalInternalizedStringRef,
    pub disambiguation_string: OptionalInternalizedStringRef,
    pub disjunction_string: OptionalInternalizedStringRef,
    pub disposed_string: OptionalInternalizedStringRef,
    pub done_string: OptionalInternalizedStringRef,
    pub dot_brand_string: OptionalInternalizedStringRef,
    pub dot_catch_string: OptionalInternalizedStringRef,
    pub dot_default_string: OptionalInternalizedStringRef,
    pub dot_for_string: OptionalInternalizedStringRef,
    pub dot_generator_object_string: OptionalInternalizedStringRef,
    pub dot_home_object_string: OptionalInternalizedStringRef,
    pub dot_new_target_string: OptionalInternalizedStringRef,
    pub dot_repl_result_string: OptionalInternalizedStringRef,
    pub dot_result_string: OptionalInternalizedStringRef,
    pub dot_static_home_object_string: OptionalInternalizedStringRef,
    pub dot_switch_tag_string: OptionalInternalizedStringRef,
    pub dot_this_function_string: OptionalInternalizedStringRef,
    pub dot_all_string: OptionalInternalizedStringRef,
    pub element_string: OptionalInternalizedStringRef,
    pub epoch_milliseconds_string: OptionalInternalizedStringRef,
    pub epoch_nanoseconds_string: OptionalInternalizedStringRef,
    pub era_string: OptionalInternalizedStringRef,
    pub era_year_string: OptionalInternalizedStringRef,
    pub error_string: OptionalInternalizedStringRef,
    pub error_string_: OptionalInternalizedStringRef,
    pub error_to_string: OptionalInternalizedStringRef,
    pub errors_string: OptionalInternalizedStringRef,
    pub eval_string: OptionalInternalizedStringRef,
    pub eval_error_string: OptionalInternalizedStringRef,
    pub exception_string: OptionalInternalizedStringRef,
    pub exec_string: OptionalInternalizedStringRef,
    pub false_string: OptionalInternalizedStringRef,
    pub fields_string: OptionalInternalizedStringRef,
    pub finalization_registry_string: OptionalInternalizedStringRef,
    pub flags_string: OptionalInternalizedStringRef,
    pub float16_array_string: OptionalInternalizedStringRef,
    pub float32_array_string: OptionalInternalizedStringRef,
    pub float64_array_string: OptionalInternalizedStringRef,
    pub fractional_second_digits_string: OptionalInternalizedStringRef,
    pub from_string: OptionalInternalizedStringRef,
    pub function_native_code_string: OptionalInternalizedStringRef,
    pub function_prototype_apply_string: OptionalInternalizedStringRef,
    pub function_prototype_call_string: OptionalInternalizedStringRef,
    pub function_string: OptionalInternalizedStringRef,
    pub function_string_: OptionalInternalizedStringRef,
    pub function_to_string: OptionalInternalizedStringRef,
    pub generator_string: OptionalInternalizedStringRef,
    pub get_space_string: OptionalInternalizedStringRef,
    pub get_string: OptionalInternalizedStringRef,
    pub get_offset_nanoseconds_for_string: OptionalInternalizedStringRef,
    pub get_own_property_descriptor_string: OptionalInternalizedStringRef,
    pub get_possible_instants_for_string: OptionalInternalizedStringRef,
    pub get_prototype_of_string: OptionalInternalizedStringRef,
    pub get_time_zone_transition_string: OptionalInternalizedStringRef,
    pub global_string: OptionalInternalizedStringRef,
    pub global_this_string: OptionalInternalizedStringRef,
    pub groups_string: OptionalInternalizedStringRef,
    pub growable_string: OptionalInternalizedStringRef,
    pub has_string: OptionalInternalizedStringRef,
    pub has_indices_string: OptionalInternalizedStringRef,
    pub hour_string: OptionalInternalizedStringRef,
    pub hours_string: OptionalInternalizedStringRef,
    pub hours_in_day_string: OptionalInternalizedStringRef,
    pub id_string: OptionalInternalizedStringRef,
    pub ignore_case_string: OptionalInternalizedStringRef,
    pub illegal_access_string: OptionalInternalizedStringRef,
    pub illegal_argument_string: OptionalInternalizedStringRef,
    pub immutable_string: OptionalInternalizedStringRef,
    pub index_string: OptionalInternalizedStringRef,
    pub indices_string: OptionalInternalizedStringRef,
    pub infinity_string: OptionalInternalizedStringRef,
    pub infinity_string_: OptionalInternalizedStringRef,
    pub in_leap_year_string: OptionalInternalizedStringRef,
    pub input_string: OptionalInternalizedStringRef,
    pub instance_members_initializer_string: OptionalInternalizedStringRef,
    pub int16_array_string: OptionalInternalizedStringRef,
    pub int32_array_string: OptionalInternalizedStringRef,
    pub int8_array_string: OptionalInternalizedStringRef,
    pub is_extensible_string: OptionalInternalizedStringRef,
    pub iso8601_string: OptionalInternalizedStringRef,
    pub iso_day_string: OptionalInternalizedStringRef,
    pub iso_hour_string: OptionalInternalizedStringRef,
    pub iso_microsecond_string: OptionalInternalizedStringRef,
    pub iso_millisecond_string: OptionalInternalizedStringRef,
    pub iso_minute_string: OptionalInternalizedStringRef,
    pub iso_month_string: OptionalInternalizedStringRef,
    pub iso_nanosecond_string: OptionalInternalizedStringRef,
    pub iso_second_string: OptionalInternalizedStringRef,
    pub iso_year_string: OptionalInternalizedStringRef,
    pub iterator_string: OptionalInternalizedStringRef,
    pub js_memory_estimate_string: OptionalInternalizedStringRef,
    pub js_memory_range_string: OptionalInternalizedStringRef,
    pub keys_string: OptionalInternalizedStringRef,
    pub largest_unit_string: OptionalInternalizedStringRef,
    pub last_chunk_handling_string: OptionalInternalizedStringRef,
    pub last_index_string: OptionalInternalizedStringRef,
    pub let_string: OptionalInternalizedStringRef,
    pub line_string: OptionalInternalizedStringRef,
    pub linear_string: OptionalInternalizedStringRef,
    pub link_error_string: OptionalInternalizedStringRef,
    pub long_string: OptionalInternalizedStringRef,
    pub map_string: OptionalInternalizedStringRef,
    pub map_iterator_string: OptionalInternalizedStringRef,
    pub max_byte_length_string: OptionalInternalizedStringRef,
    pub medium_string: OptionalInternalizedStringRef,
    pub merge_fields_string: OptionalInternalizedStringRef,
    pub message_string: OptionalInternalizedStringRef,
    pub meta_string: OptionalInternalizedStringRef,
    pub microsecond_string: OptionalInternalizedStringRef,
    pub microseconds_string: OptionalInternalizedStringRef,
    pub millisecond_string: OptionalInternalizedStringRef,
    pub milliseconds_string: OptionalInternalizedStringRef,
    pub minus_infinity_string: OptionalInternalizedStringRef,
    pub minute_string: OptionalInternalizedStringRef,
    pub minutes_string: OptionalInternalizedStringRef,
    pub module_string: OptionalInternalizedStringRef,
    pub month_string: OptionalInternalizedStringRef,
    pub month_code_string: OptionalInternalizedStringRef,
    pub month_day_from_fields_string: OptionalInternalizedStringRef,
    pub months_string: OptionalInternalizedStringRef,
    pub months_in_year_string: OptionalInternalizedStringRef,
    pub multiline_string: OptionalInternalizedStringRef,
    pub nan_string_: OptionalInternalizedStringRef,
    pub nanosecond_string: OptionalInternalizedStringRef,
    pub nanoseconds_string: OptionalInternalizedStringRef,
    pub narrow_string: OptionalInternalizedStringRef,
    pub native_string: OptionalInternalizedStringRef,
    pub nfc_string: OptionalInternalizedStringRef,
    pub nfd_string: OptionalInternalizedStringRef,
    pub nfkc_string: OptionalInternalizedStringRef,
    pub nfkd_string: OptionalInternalizedStringRef,
    pub not_equal_string: OptionalInternalizedStringRef,
    pub null_string: OptionalInternalizedStringRef,
    pub null_to_string: OptionalInternalizedStringRef,
    pub number_string: OptionalInternalizedStringRef,
    pub number_string_: OptionalInternalizedStringRef,
    pub number_to_string: OptionalInternalizedStringRef,
    pub object_prototype_string: OptionalInternalizedStringRef,
    pub object_string: OptionalInternalizedStringRef,
    pub object_string_: OptionalInternalizedStringRef,
    pub object_to_string: OptionalInternalizedStringRef,
    pub offset_string: OptionalInternalizedStringRef,
    pub offset_nanoseconds_string: OptionalInternalizedStringRef,
    pub ok_string: OptionalInternalizedStringRef,
    pub other_string: OptionalInternalizedStringRef,
    pub overflow_string: OptionalInternalizedStringRef,
    pub own_keys_string: OptionalInternalizedStringRef,
    pub percent_string: OptionalInternalizedStringRef,
    pub plain_date_string: OptionalInternalizedStringRef,
    pub plain_time_string: OptionalInternalizedStringRef,
    pub position_string: OptionalInternalizedStringRef,
    pub prevent_extensions_string: OptionalInternalizedStringRef,
    pub private_constructor_string: OptionalInternalizedStringRef,
    pub promise_string: OptionalInternalizedStringRef,
    pub promise_string_: OptionalInternalizedStringRef,
    pub proto_string: OptionalInternalizedStringRef,
    pub proxy_string: OptionalInternalizedStringRef,
    pub proxy_string_: OptionalInternalizedStringRef,
    pub query_colon_string: OptionalInternalizedStringRef,
    pub range_error_string: OptionalInternalizedStringRef,
    pub raw_json_string: OptionalInternalizedStringRef,
    pub raw_string: OptionalInternalizedStringRef,
    pub read_string: OptionalInternalizedStringRef,
    pub reference_error_string: OptionalInternalizedStringRef,
    pub reflect_get_string: OptionalInternalizedStringRef,
    pub reflect_has_string: OptionalInternalizedStringRef,
    pub regexp_string: OptionalInternalizedStringRef,
    pub regexp_to_string: OptionalInternalizedStringRef,
    pub reject_string: OptionalInternalizedStringRef,
    pub relative_to_string: OptionalInternalizedStringRef,
    pub resizable_string: OptionalInternalizedStringRef,
    pub resizable_array_buffer_string: OptionalInternalizedStringRef,
    pub return_string: OptionalInternalizedStringRef,
    pub revoke_string: OptionalInternalizedStringRef,
    pub rounding_increment_string: OptionalInternalizedStringRef,
    pub rounding_mode_string: OptionalInternalizedStringRef,
    pub runtime_error_string: OptionalInternalizedStringRef,
    pub script_string: OptionalInternalizedStringRef,
    pub script_string_: OptionalInternalizedStringRef,
    pub second_string: OptionalInternalizedStringRef,
    pub seconds_string: OptionalInternalizedStringRef,
    pub sentence_string: OptionalInternalizedStringRef,
    pub set_space_string: OptionalInternalizedStringRef,
    pub set_string: OptionalInternalizedStringRef,
    pub set_string_: OptionalInternalizedStringRef,
    pub set_iterator_string: OptionalInternalizedStringRef,
    pub set_prototype_of_string: OptionalInternalizedStringRef,
    pub shadow_realm_string: OptionalInternalizedStringRef,
    pub shared_array_buffer_string: OptionalInternalizedStringRef,
    pub short_string: OptionalInternalizedStringRef,
    pub sign_string: OptionalInternalizedStringRef,
    pub size_string: OptionalInternalizedStringRef,
    pub smallest_unit_string: OptionalInternalizedStringRef,
    pub source_string: OptionalInternalizedStringRef,
    pub source_text_string: OptionalInternalizedStringRef,
    pub stack_string: OptionalInternalizedStringRef,
    pub stack_trace_limit_string: OptionalInternalizedStringRef,
    pub static_initializer_string: OptionalInternalizedStringRef,
    pub sticky_string: OptionalInternalizedStringRef,
    pub string_string: OptionalInternalizedStringRef,
    pub string_string_: OptionalInternalizedStringRef,
    pub string_to_string: OptionalInternalizedStringRef,
    pub suppressed_string: OptionalInternalizedStringRef,
    pub suppressed_error_string: OptionalInternalizedStringRef,
    pub suspend_error_string: OptionalInternalizedStringRef,
    pub symbol_iterator_string: OptionalInternalizedStringRef,
    pub symbol_match_all_string: OptionalInternalizedStringRef,
    pub symbol_replace_string: OptionalInternalizedStringRef,
    pub symbol_species_string: OptionalInternalizedStringRef,
    pub symbol_species_string_: OptionalInternalizedStringRef,
    pub symbol_split_string: OptionalInternalizedStringRef,
    pub symbol_string: OptionalInternalizedStringRef,
    pub symbol_string_: OptionalInternalizedStringRef,
    pub syntax_error_string: OptionalInternalizedStringRef,
    pub target_string: OptionalInternalizedStringRef,
    pub this_string: OptionalInternalizedStringRef,
    pub throw_string: OptionalInternalizedStringRef,
    pub timed_out_string: OptionalInternalizedStringRef,
    pub time_zone_string: OptionalInternalizedStringRef,
    pub time_zone_id_string: OptionalInternalizedStringRef,
    pub time_zone_name_string: OptionalInternalizedStringRef,
    pub to_json_string: OptionalInternalizedStringRef,
    pub to_string_string: OptionalInternalizedStringRef,
    pub total_string: OptionalInternalizedStringRef,
    pub true_string: OptionalInternalizedStringRef,
    pub typed_array_length_string: OptionalInternalizedStringRef,
    pub type_error_string: OptionalInternalizedStringRef,
    pub uint16_array_string: OptionalInternalizedStringRef,
    pub uint32_array_string: OptionalInternalizedStringRef,
    pub uint8_array_string: OptionalInternalizedStringRef,
    pub uint8_clamped_array_string: OptionalInternalizedStringRef,
    pub undefined_string: OptionalInternalizedStringRef,
    pub undefined_to_string: OptionalInternalizedStringRef,
    pub unicode_string: OptionalInternalizedStringRef,
    pub unicode_sets_string: OptionalInternalizedStringRef,
    pub unit_string: OptionalInternalizedStringRef,
    pub uri_error_string: OptionalInternalizedStringRef,
    pub utc_string: OptionalInternalizedStringRef,
    pub weak_map_string: OptionalInternalizedStringRef,
    pub weak_ref_string: OptionalInternalizedStringRef,
    pub weak_set_string: OptionalInternalizedStringRef,
    pub web_assembly_exception_string: OptionalInternalizedStringRef,
    pub web_assembly_module_string: OptionalInternalizedStringRef,
    pub week_string: OptionalInternalizedStringRef,
    pub week_of_year_string: OptionalInternalizedStringRef,
    pub weeks_string: OptionalInternalizedStringRef,
    pub with_string: OptionalInternalizedStringRef,
    pub word_string: OptionalInternalizedStringRef,
    pub written_string: OptionalInternalizedStringRef,
    pub year_string: OptionalInternalizedStringRef,
    pub year_month_from_fields_string: OptionalInternalizedStringRef,
    pub year_of_week_string: OptionalInternalizedStringRef,
    pub years_string: OptionalInternalizedStringRef,
    pub not_mapped_symbol: OptionalSymbolRef,
    pub uninitialized_symbol: OptionalSymbolRef,
    pub megamorphic_symbol: OptionalSymbolRef,
    pub elements_transition_symbol: OptionalSymbolRef,
    pub mega_dom_symbol: OptionalSymbolRef,
    pub array_buffer_wasm_memory_symbol: OptionalSymbolRef,
    pub call_site_info_symbol: OptionalSymbolRef,
    pub class_fields_symbol: OptionalSymbolRef,
    pub class_positions_symbol: OptionalSymbolRef,
    pub detached_symbol: OptionalSymbolRef,
    pub error_end_pos_symbol: OptionalSymbolRef,
    pub error_message_symbol: OptionalSymbolRef,
    pub error_script_symbol: OptionalSymbolRef,
    pub error_stack_symbol: OptionalSymbolRef,
    pub error_start_pos_symbol: OptionalSymbolRef,
    pub frozen_symbol: OptionalSymbolRef,
    pub interpreter_trampoline_symbol: OptionalSymbolRef,
    pub native_context_index_symbol: OptionalSymbolRef,
    pub nonextensible_symbol: OptionalSymbolRef,
    pub promise_debug_message_symbol: OptionalSymbolRef,
    pub promise_forwarding_handler_symbol: OptionalSymbolRef,
    pub promise_handled_by_symbol: OptionalSymbolRef,
    pub promise_awaited_by_symbol: OptionalSymbolRef,
    pub regexp_result_regexp_input_symbol: OptionalSymbolRef,
    pub regexp_result_regexp_last_index_symbol: OptionalSymbolRef,
    pub sealed_symbol: OptionalSymbolRef,
    pub template_literal_function_literal_id_symbol: OptionalSymbolRef,
    pub template_literal_slot_id_symbol: OptionalSymbolRef,
    pub wasm_cross_instance_call_symbol: OptionalSymbolRef,
    pub wasm_exception_tag_symbol: OptionalSymbolRef,
    pub wasm_exception_values_symbol: OptionalSymbolRef,
    pub wasm_uncatchable_symbol: OptionalSymbolRef,
    pub wasm_debug_proxy_cache_symbol: OptionalSymbolRef,
    pub wasm_debug_proxy_names_symbol: OptionalSymbolRef,
    pub async_iterator_symbol: OptionalSymbolRef,
    pub intl_fallback_symbol: OptionalSymbolRef,
    pub match_symbol: OptionalSymbolRef,
    pub search_symbol: OptionalSymbolRef,
    pub unscopables_symbol: OptionalSymbolRef,
    pub dispose_symbol: OptionalSymbolRef,
    pub async_dispose_symbol: OptionalSymbolRef,
    pub has_instance_symbol: OptionalSymbolRef,
    pub to_string_tag_symbol: OptionalSymbolRef,
    pub promise_fulfill_reaction_job_task_map: OptionalMapRef,
    pub promise_reject_reaction_job_task_map: OptionalMapRef,
    pub async_resume_task_map: OptionalMapRef,
    pub callable_task_map: OptionalMapRef,
    pub callback_task_map: OptionalMapRef,
    pub promise_resolve_thenable_job_task_map: OptionalMapRef,
    pub access_check_info_map: OptionalMapRef,
    pub accessor_pair_map: OptionalMapRef,
    pub aliased_arguments_entry_map: OptionalMapRef,
    pub array_boilerplate_description_map: OptionalMapRef,
    pub async_generator_request_map: OptionalMapRef,
    pub break_point_map: OptionalMapRef,
    pub break_point_info_map: OptionalMapRef,
    pub bytecode_wrapper_map: OptionalMapRef,
    pub call_site_info_map: OptionalMapRef,
    pub class_boilerplate_map: OptionalMapRef,
    pub class_positions_map: OptionalMapRef,
    pub code_wrapper_map: OptionalMapRef,
    pub debug_script_scope_info_map: OptionalMapRef,
    pub enum_cache_map: OptionalMapRef,
    pub error_stack_data_map: OptionalMapRef,
    pub for_in_enumerator_holder_map: OptionalMapRef,
    pub function_template_rare_data_map: OptionalMapRef,
    pub module_request_map: OptionalMapRef,
    pub promise_capability_map: OptionalMapRef,
    pub promise_reaction_map: OptionalMapRef,
    pub property_descriptor_object_map: OptionalMapRef,
    pub prototype_info_map: OptionalMapRef,
    pub prototype_shared_closure_info_map: OptionalMapRef,
    pub regexp_boilerplate_description_map: OptionalMapRef,
    pub regexp_data_wrapper_map: OptionalMapRef,
    pub script_map: OptionalMapRef,
    pub script_or_module_map: OptionalMapRef,
    pub module_info_entry_map: OptionalMapRef,
    pub stack_frame_info_map: OptionalMapRef,
    pub stack_trace_info_map: OptionalMapRef,
    pub template_object_description_map: OptionalMapRef,
    pub tuple2_map: OptionalMapRef,
    pub wasm_exception_tag_map: OptionalMapRef,
    pub allocation_site_map: OptionalMapRef,
    pub constructor_string: OptionalInternalizedStringRef,
    pub next_string: OptionalInternalizedStringRef,
    pub resolve_string: OptionalInternalizedStringRef,
    pub then_string: OptionalInternalizedStringRef,
    pub value_of_string: OptionalInternalizedStringRef,
    pub iterator_symbol: OptionalSymbolRef,
    pub match_all_symbol: OptionalSymbolRef,
    pub replace_symbol: OptionalSymbolRef,
    pub species_symbol: OptionalSymbolRef,
    pub split_symbol: OptionalSymbolRef,
    pub to_primitive_symbol: OptionalSymbolRef,
    pub is_concat_spreadable_symbol: OptionalSymbolRef,
    pub load_handler1_map: OptionalMapRef,
    pub load_handler2_map: OptionalMapRef,
    pub load_handler3_map: OptionalMapRef,
    pub load_handler4_map: OptionalMapRef,
    pub load_handler5_map: OptionalMapRef,
    pub store_handler0_map: OptionalMapRef,
    pub store_handler1_map: OptionalMapRef,
    pub store_handler2_map: OptionalMapRef,
    pub store_handler3_map: OptionalMapRef,
    pub external_map: OptionalMapRef,
    pub message_object_map: OptionalMapRef,
    pub cpp_heap_external_map: OptionalMapRef,
    pub cpp_gc_managed_base_map: OptionalMapRef,
    pub dependencies: *mut CompilationDependencies,
    /// The MapUpdater mutex is used in recursive patterns; for example,
    /// compute_property_access_info may call itself recursively. Thus we need to
    /// emulate a recursive mutex, which we do by checking if this heap broker
    /// instance already holds the mutex when a lock is requested. This field
    /// holds the locking depth, i.e. how many times the mutex has been
    /// recursively locked. Only the outermost locker actually locks underneath.
    pub map_updater_mutex_depth: i32,
    /// Likewise for boilerplate migrations.
    pub boilerplate_migration_mutex_depth: i32,
}
const _: () = assert!(
    JSHeapBroker::MINIMAL_REFS_BUCKET_COUNT > 0
        && (JSHeapBroker::MINIMAL_REFS_BUCKET_COUNT & (JSHeapBroker::MINIMAL_REFS_BUCKET_COUNT - 1)) == 0
);
const _: () = assert!(
    JSHeapBroker::INITIAL_REFS_BUCKET_COUNT > 0
        && (JSHeapBroker::INITIAL_REFS_BUCKET_COUNT & (JSHeapBroker::INITIAL_REFS_BUCKET_COUNT - 1)) == 0
);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BrokerMode {
    Disabled,
    Serializing,
    Serialized,
    Retired,
}

/// Locks {mutex} through the duration of this scope iff it is the first
/// occurrence. This is done to have a recursive shared lock on {mutex}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecursiveMutexGuardIfNeeded {
    pub mutex_depth_address: *mut i32,
    pub initial_mutex_depth: i32,
    pub mutex_guard: ParkedMutexGuardIf,
}

impl RecursiveMutexGuardIfNeeded {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        rt::dcheck!(*(*this).mutex_depth_address >= 1);
        *(*this).mutex_depth_address = (*(*this).mutex_depth_address).wrapping_sub(1);
        rt::dcheck!((*this).initial_mutex_depth == *(*this).mutex_depth_address);
        ParkedMutexGuardIf::destroy(&raw mut (*this).mutex_guard);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapUpdaterGuardIfNeeded {
    pub base: RecursiveMutexGuardIfNeeded,
}

impl rt::Destroy for MapUpdaterGuardIfNeeded {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapUpdaterGuardIfNeeded) { MapUpdaterGuardIfNeeded::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoilerplateMigrationGuardIfNeeded {
    pub base: RecursiveMutexGuardIfNeeded,
}

impl rt::Destroy for BoilerplateMigrationGuardIfNeeded {
    #[inline(always)]
    unsafe fn destroy(this: *mut BoilerplateMigrationGuardIfNeeded) { BoilerplateMigrationGuardIfNeeded::destroy(this) }
}

impl JSHeapBroker {
    /// For use only in tests, sets default values for some arguments. Avoids
    /// churn when new flags are added.
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, broker_zone: *mut Zone) {
        Self::construct_with_tracing_enabled(
            this,
            isolate,
            broker_zone,
            V8_FLAGS.trace_heap_broker.to_value(),
            CodeKind::TURBOFAN_JS,
        );
    }

    /// The compilation target's native context. We need the setter because at
    /// broker construction time we don't yet have the canonical handle.
    #[inline]
    pub unsafe fn target_native_context(this: *const Self) -> NativeContextRef { (*this).target_native_context.value() }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn tracing_enabled(this: *const Self) -> bool { (*this).tracing_enabled }

    #[inline]
    pub unsafe fn feedback_nexus_config(this: *const Self) -> NexusConfig {
        if Self::is_main_thread(this) {
            NexusConfig::from_main_thread(Self::isolate(this))
        } else {
            NexusConfig::from_background_thread(Self::isolate(this), LocalIsolate::heap_mut(Self::local_isolate(this)))
        }
    }

    #[inline]
    pub unsafe fn mode(this: *const Self) -> BrokerMode { (*this).mode }

    /// Attaches the canonical handles map from the compilation info to the broker.
    /// Ownership of the map remains in the compilation info.
    #[inline]
    pub unsafe fn attach_compilation_info<CompilationInfoT: Copy>(this: *mut Self, info: *mut CompilationInfoT)
    where
        CompilationInfoT: CanonicalHandles,
    {
        Self::set_canonical_handles(this, <CompilationInfoT as CanonicalHandles>::canonical_handles(info));
    }

    #[inline]
    pub unsafe fn detach_canonical_handles<CompilationInfoT: Copy>(this: *mut Self, info: *mut CompilationInfoT)
    where
        CompilationInfoT: DetachCanonicalHandles,
    {
        Self::set_canonical_handles(this, ptr::null_mut());
        {
            rt::scoped!(unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>, canonical_handles = <CompilationInfoT as DetachCanonicalHandles>::detach_canonical_handles(info));
            if canonical_handles.to_bool() {
                CanonicalHandlesMap::clear(canonical_handles.arrow());
            }
        }
    }

    #[inline]
    pub unsafe fn get_or_create_data<T_2: Copy, T: Copy>(
        this: *mut Self,
        object: T,
        flags: Flags<u32, u32, u32>,
    ) -> *mut ObjectData
    where
        Self: CanonicalPersistentHandle<T, T_2>,
    {
        Self::get_or_create_data_object_2(
            this,
            Handle::from_handle(<Self as CanonicalPersistentHandle<T, T_2>>::canonical_persistent_handle(this, object)),
            flags,
        )
    }

    #[inline]
    pub unsafe fn try_get_or_create_data<T_2: Copy, T: Copy>(
        this: *mut Self,
        object: T,
        flags: Flags<u32, u32, u32>,
    ) -> *mut ObjectData
    where
        Self: CanonicalPersistentHandle<T, T_2>,
    {
        Self::try_get_or_create_data_object_2(
            this,
            Handle::from_handle(<Self as CanonicalPersistentHandle<T, T_2>>::canonical_persistent_handle(this, object)),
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
    pub unsafe fn canonical_persistent_handle<T: Copy>(this: *mut Self, object: Tagged<T>) -> Handle<T> {
        // DCHECK_NOT_NULL(canonical_handles);
        let mut heap_object = TaggedHeapObject::new();
        if try_cast_tagged::<HeapObject, _, _, _, CastTraitsHeapObject, _>(object, &raw mut heap_object) {
            let mut root_index = RootIndex::UndefinedValue;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::lookup(&raw const (*this).root_index_map, heap_object, &raw mut root_index) {
                return Handle::with_location(Isolate::root_handle((*this).isolate, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::find_or_insert_tagged(
            (*this).canonical_handles,
            TaggedObject::from_tagged_impl(object.base.base),
        );
        if find_result.already_exists {
            return Handle::with_location(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::new_persistent_handle::<T, _>(LocalIsolate::heap_mut(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::allocate_persistent_handle(this, TaggedObject::from_tagged_impl(object.base.base));
        }
        Handle::with_location(*find_result.entry)
    }

    #[inline]
    pub unsafe fn canonical_persistent_handle_union<T: Copy>(this: *mut Self, object: TaggedUnion<T>) -> Handle<T> {
        // DCHECK_NOT_NULL(canonical_handles);
        let mut heap_object = TaggedHeapObject::new();
        if try_cast_tagged_union::<HeapObject, _, _, _, CastTraitsHeapObject, _>(object, &raw mut heap_object) {
            let mut root_index = RootIndex::UndefinedValue;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::lookup(&raw const (*this).root_index_map, heap_object, &raw mut root_index) {
                return Handle::with_location(Isolate::root_handle((*this).isolate, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::find_or_insert_tagged(
            (*this).canonical_handles,
            TaggedObject::from_tagged_impl(object.base.base),
        );
        if find_result.already_exists {
            return Handle::with_location(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::new_persistent_handle::<T, _>(LocalIsolate::heap_mut(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry =
                Self::allocate_persistent_handle(this, TaggedObject::from_tagged_impl(object.base.base));
        }
        Handle::with_location(*find_result.entry)
    }

    #[inline]
    pub unsafe fn canonical_persistent_handle_union_2<T: Copy>(
        this: *mut Self,
        object: TaggedUnion<T, TaggedObject>,
    ) -> Handle<T> {
        // DCHECK_NOT_NULL(canonical_handles);
        let mut heap_object = TaggedHeapObject::new();
        if try_cast_tagged_union::<HeapObject, _, _, _, CastTraitsHeapObject, _>(object, &raw mut heap_object) {
            let mut root_index = RootIndex::UndefinedValue;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::lookup(&raw const (*this).root_index_map, heap_object, &raw mut root_index) {
                return Handle::with_location(Isolate::root_handle((*this).isolate, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::find_or_insert_tagged((*this).canonical_handles, object.base);
        if find_result.already_exists {
            return Handle::with_location(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::new_persistent_handle(LocalIsolate::heap_mut(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry = Self::allocate_persistent_handle(this, object.base);
        }
        Handle::with_location(*find_result.entry)
    }

    #[inline]
    pub unsafe fn canonical_persistent_handle_handle<T: Copy, U: Copy>(this: *mut Self, object: Handle<T>) -> Handle<T>
    where
        Self: CanonicalPersistentHandle<U, T>,
        Handle<T>: Deref<U>,
    {
        if object.base.is_null() {
            // Can't deref a null handle.
            return object;
        }
        <Self as CanonicalPersistentHandle<U, T>>::canonical_persistent_handle(
            this,
            <Handle<T> as Deref<U>>::deref(object),
        )
    }

    #[inline]
    pub unsafe fn get_or_create_data_object(
        this: *mut Self,
        object: TaggedObject,
        flags: Flags<u32, u32, u32>,
    ) -> *mut ObjectData {
        Self::get_or_create_data_object_2(this, Self::canonical_persistent_handle_object(this, object), flags)
    }

    #[inline]
    pub unsafe fn try_get_or_create_data_object(
        this: *mut Self,
        object: TaggedObject,
        flags: Flags<u32, u32, u32>,
    ) -> *mut ObjectData {
        Self::try_get_or_create_data_object_2(this, Self::canonical_persistent_handle_object(this, object), flags)
    }

    #[inline]
    pub unsafe fn is_main_thread(this: *const Self) -> bool {
        Self::local_isolate(this).is_null() || LocalIsolate::is_main_thread(Self::local_isolate(this))
    }

    #[inline]
    pub unsafe fn local_isolate(this: *const Self) -> *mut LocalIsolate { (*this).local_isolate }

    /// TODO(jgruber): Consider always having local_isolate set to a real value.
    /// This seems not entirely trivial since we currently reset local_isolate to
    /// nullptr at some point in the JSHeapBroker lifecycle.
    #[inline]
    pub unsafe fn local_isolate_or_isolate(this: *const Self) -> *mut LocalIsolate {
        if !Self::local_isolate(this).is_null() {
            Self::local_isolate(this)
        } else {
            Isolate::as_local_isolate(Self::isolate(this))
        }
    }

    #[inline]
    pub unsafe fn canonical_persistent_handle_field_type(
        this: *mut Self,
        object: Tagged<FieldType, TaggedObject>,
    ) -> Handle<FieldType> {
        // DCHECK_NOT_NULL(canonical_handles);
        let mut heap_object = TaggedHeapObject::new();
        if try_cast_tagged::<HeapObject, _, _, _, CastTraitsHeapObject, _>(object, &raw mut heap_object) {
            let mut root_index = RootIndex::UndefinedValue;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::lookup(&raw const (*this).root_index_map, heap_object, &raw mut root_index) {
                return Handle::with_location(Isolate::root_handle((*this).isolate, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::find_or_insert_tagged((*this).canonical_handles, object.base);
        if find_result.already_exists {
            return Handle::with_location(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::new_persistent_handle(LocalIsolate::heap_mut(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry = Self::allocate_persistent_handle(this, object.base);
        }
        Handle::with_location(*find_result.entry)
    }

    #[inline]
    pub unsafe fn canonical_persistent_handle_heap_object(
        this: *mut Self,
        object: TaggedHeapObject,
    ) -> Handle<HeapObject> {
        // DCHECK_NOT_NULL(canonical_handles);
        let mut heap_object = TaggedHeapObject::new();
        if try_cast::<HeapObject, HeapObject, _, _, _, _, _, _, _, _, _>(object, &raw mut heap_object) {
            let mut root_index = RootIndex::UndefinedValue;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::lookup(&raw const (*this).root_index_map, heap_object, &raw mut root_index) {
                return Handle::with_location(Isolate::root_handle((*this).isolate, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::find_or_insert_tagged(
            (*this).canonical_handles,
            TaggedObject::from_tagged_impl(object.base),
        );
        if find_result.already_exists {
            return Handle::with_location(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::new_persistent_handle(LocalIsolate::heap_mut(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry = Self::allocate_persistent_handle(this, TaggedObject::from_tagged_impl(object.base));
        }
        Handle::with_location(*find_result.entry)
    }

    #[inline]
    pub unsafe fn canonical_persistent_handle_object(this: *mut Self, object: TaggedObject) -> Handle<Object> {
        // DCHECK_NOT_NULL(canonical_handles);
        let mut heap_object = TaggedHeapObject::new();
        if try_cast::<HeapObject, Object, _, _, _, _, _, _, _, _, _>(object, &raw mut heap_object) {
            let mut root_index = RootIndex::UndefinedValue;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::lookup(&raw const (*this).root_index_map, heap_object, &raw mut root_index) {
                return Handle::with_location(Isolate::root_handle((*this).isolate, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::find_or_insert_tagged((*this).canonical_handles, object);
        if find_result.already_exists {
            return Handle::with_location(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::new_persistent_handle(LocalIsolate::heap_mut(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry = Self::allocate_persistent_handle(this, object);
        }
        Handle::with_location(*find_result.entry)
    }

    #[inline]
    pub unsafe fn canonical_persistent_handle_smi(this: *mut Self, object: TaggedSmi) -> Handle<Smi> {
        // DCHECK_NOT_NULL(canonical_handles);
        let mut heap_object = TaggedHeapObject::new();
        if try_cast_smi::<HeapObject, _, CastTraitsHeapObject, _>(object, &raw mut heap_object) {
            let mut root_index = RootIndex::UndefinedValue;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if RootIndexMap::lookup(&raw const (*this).root_index_map, heap_object, &raw mut root_index) {
                return Handle::with_location(Isolate::root_handle((*this).isolate, root_index).base.location());
            }
        }
        let find_result = CanonicalHandlesMap::find_or_insert_tagged(
            (*this).canonical_handles,
            TaggedObject::from_tagged_impl(object.base),
        );
        if find_result.already_exists {
            return Handle::with_location(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::new_persistent_handle(LocalIsolate::heap_mut(Self::local_isolate(this)), object)
                    .base
                    .location();
        } else {
            *find_result.entry = Self::allocate_persistent_handle(this, TaggedObject::from_tagged_impl(object.base));
        }
        Handle::with_location(*find_result.entry)
    }
}

impl MapUpdaterGuardIfNeeded {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RecursiveMutexGuardIfNeeded::destroy(this as *mut RecursiveMutexGuardIfNeeded);
    }
}

impl BoilerplateMigrationGuardIfNeeded {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RecursiveMutexGuardIfNeeded::destroy(this as *mut RecursiveMutexGuardIfNeeded);
    }
}

impl JSHeapBroker {
    #[inline]
    pub unsafe fn set_dependencies(this: *mut Self, dependencies: *mut CompilationDependencies) {
        rt::dcheck!(!dependencies.is_null());
        rt::dcheck!((*this).dependencies.is_null());
        (*this).dependencies = dependencies;
    }

    #[inline]
    // DCHECK_NOT_NULL(dependencies);
    pub unsafe fn dependencies(this: *const Self) -> *mut CompilationDependencies { (*this).dependencies }

    #[inline]
    pub unsafe fn set_canonical_handles(this: *mut Self, canonical_handles: *mut CanonicalHandlesMap) {
        (*this).canonical_handles = canonical_handles;
    }

    pub const MINIMAL_REFS_BUCKET_COUNT: u32 = 8;

    pub const INITIAL_REFS_BUCKET_COUNT: u32 = 16;
}

pub trait CanonicalHandles: Sized {
    unsafe fn canonical_handles(this: *mut Self) -> *mut CanonicalHandlesMap;
}

pub trait DetachCanonicalHandles: Sized {
    unsafe fn detach_canonical_handles(
        this: *mut Self,
    ) -> unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>;
}

pub trait CanonicalPersistentHandle<T, T_2>: Sized {
    unsafe fn canonical_persistent_handle(this: *mut JSHeapBroker, object: T) -> Handle<T_2>;
}

impl<T: Copy> CanonicalPersistentHandle<Tagged<T>, T> for JSHeapBroker {
    #[inline(always)]
    unsafe fn canonical_persistent_handle(this: *mut Self, object: Tagged<T>) -> Handle<T> {
        JSHeapBroker::canonical_persistent_handle::<T>(this, object)
    }
}

rt::forward!(JSHeapBroker as CanonicalPersistentHandle<TaggedHeapObject, HeapObject>: canonical_persistent_handle(this: *mut Self, object: TaggedHeapObject) -> Handle<HeapObject> = Self::canonical_persistent_handle_heap_object);
rt::forward!(JSHeapBroker as CanonicalPersistentHandle<TaggedObject, Object>: canonical_persistent_handle(this: *mut Self, object: TaggedObject) -> Handle<Object> = Self::canonical_persistent_handle_object);
rt::forward!(JSHeapBroker as CanonicalPersistentHandle<TaggedSmi, Smi>: canonical_persistent_handle(this: *mut Self, object: TaggedSmi) -> Handle<Smi> = Self::canonical_persistent_handle_smi);

impl<T: Copy> CanonicalPersistentHandle<TaggedUnion<T>, T> for JSHeapBroker {
    #[inline(always)]
    unsafe fn canonical_persistent_handle(this: *mut Self, object: TaggedUnion<T>) -> Handle<T> {
        JSHeapBroker::canonical_persistent_handle_union::<T>(this, object)
    }
}

impl<T: Copy> CanonicalPersistentHandle<TaggedUnion<T, TaggedObject>, T> for JSHeapBroker {
    #[inline(always)]
    unsafe fn canonical_persistent_handle(this: *mut Self, object: TaggedUnion<T, TaggedObject>) -> Handle<T> {
        JSHeapBroker::canonical_persistent_handle_union_2::<T>(this, object)
    }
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
    pub broker: *mut JSHeapBroker,
}

impl TraceScope {
    #[inline]
    pub unsafe fn new(broker: *mut JSHeapBroker, label: *const i8) -> Self {
        Self::with_subject(broker, broker as *mut rt::c_void, label)
    }

    #[inline]
    pub unsafe fn with_data(broker: *mut JSHeapBroker, data: *mut ObjectData, label: *const i8) -> Self {
        Self::with_subject(broker, data as *mut rt::c_void, label)
    }

    #[inline]
    pub unsafe fn with_subject(broker: *mut JSHeapBroker, subject: *mut rt::c_void, label: *const i8) -> Self {
        let this = Self { broker };
        if JSHeapBroker::tracing_enabled(this.broker) && V8_FLAGS.trace_heap_broker_verbose.to_value() {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::construct(t.p());
                shl_4(
                    shl_void(
                        shl(
                            shl_4(
                                shl(
                                    shl_string_2(t.live(), {
                                        JSHeapBroker::trace(t_2.p(), this.broker);
                                        t_2.live()
                                    }),
                                    rt::literal(b"Running \0"),
                                ),
                                label,
                            ),
                            rt::literal(b" on \0"),
                        ),
                        subject,
                    ),
                    b'\n' as i8,
                );
            }
        }
        JSHeapBroker::increment_tracing_indentation(this.broker);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSHeapBroker::decrement_tracing_indentation((*this).broker); }
}

impl rt::Destroy for TraceScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TraceScope) { TraceScope::destroy(this) }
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
    pub unparked_scope: OptionalUnparkedScope,
}

impl UnparkedScopeIfNeeded {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OptionalUnparkedScope::destroy(&raw mut (*this).unparked_scope); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, broker: *mut JSHeapBroker, extra_condition: bool) {
        (*this).unparked_scope = OptionalUnparkedScope::new();
        if !broker.is_null() && extra_condition {
            let local_isolate = JSHeapBroker::local_isolate(broker);
            if !local_isolate.is_null() && LocalHeap::is_parked(LocalIsolate::heap_mut(local_isolate)) {
                OptionalUnparkedScope::emplace_with_arg(
                    &raw mut (*this).unparked_scope,
                    &mut LocalIsolate::heap_mut(local_isolate),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn construct_with_local_isolate(
        this: *mut Self,
        local_isolate: *mut LocalIsolate,
        extra_condition: bool,
    ) {
        (*this).unparked_scope = OptionalUnparkedScope::new();
        if extra_condition && !local_isolate.is_null() && LocalHeap::is_parked(LocalIsolate::heap_mut(local_isolate)) {
            OptionalUnparkedScope::emplace_with_arg(
                &raw mut (*this).unparked_scope,
                &mut LocalIsolate::heap_mut(local_isolate),
            );
        }
    }
}

impl rt::Destroy for UnparkedScopeIfNeeded {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnparkedScopeIfNeeded) { UnparkedScopeIfNeeded::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSHeapBrokerScopeForTesting {
    pub canonical_handles: unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>,
    pub broker: *mut JSHeapBroker,
}

impl JSHeapBrokerScopeForTesting {
    #[inline]
    pub unsafe fn with_isolate(broker: *mut JSHeapBroker, isolate: *mut Isolate, zone: *mut Zone) -> Self {
        Self::new(
            broker,
            make_unique(CanonicalHandlesMap::new(Isolate::heap_mut(isolate), ZoneAllocationPolicy::with_zone(zone))),
        )
    }

    #[inline]
    pub unsafe fn new(
        broker: *mut JSHeapBroker,
        mut canonical_handles: unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>,
    ) -> Self {
        let _canonical_handles = rt::guard(&raw mut canonical_handles);
        let this = Self { canonical_handles: unique_ptr::new_move(&raw mut canonical_handles), broker };
        JSHeapBroker::set_canonical_handles(this.broker, this.canonical_handles.get());
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        JSHeapBroker::set_canonical_handles((*this).broker, ptr::null_mut());
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).canonical_handles);
    }
}

pub trait New<SRef>: Sized {
    unsafe fn new(ref_: SRef) -> Self;
}

pub unsafe fn try_make_ref_from_data<T: Copy>(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalRef<T>
where
    OptionalRef<T>: New<T>,
    T: Construct,
{
    if data.is_null() {
        return OptionalRef::new();
    }
    <OptionalRef<T> as New<T>>::new({
        rt::local!(T, v = <T as Construct>::construct(data, true));
        *v
    })
}

pub unsafe fn try_make_ref_from_data_2(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalObjectRef {
    if data.is_null() {
        return OptionalObjectRef::new();
    }
    OptionalObjectRef::from_ref_object_ref(ObjectRef::new(data))
}

/// Usage:
///
///  OptionalFooRef ref = TryMakeRef(broker, o);
///  if (!ref.has_value()) return {};  // bailout
///
/// or
///
///  FooRef ref = make_ref(broker, o);
pub unsafe fn try_make_ref<T: Copy, U: Copy>(
    broker: *mut JSHeapBroker,
    object: Tagged<T>,
    flags: Flags<u32, u32, u32>,
) -> OptionalRef<U>
where
    OptionalRef<U>: New<U>,
    U: Construct,
{
    let data = JSHeapBroker::try_get_or_create_data::<T, _>(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl(
                        shl_2::<_, i32>(
                            shl(
                                shl(
                                    shl(
                                        shl_3::<_, *const Brief>(
                                            shl(
                                                shl(
                                                    shl_string_2(t.live(), {
                                                        JSHeapBroker::trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    rt::literal(b"Missing \0"),
                                                ),
                                                rt::literal(b"ObjectData for \0"),
                                            ),
                                            &Brief::new(object.base.base),
                                        ),
                                        rt::literal(b" (\0"),
                                    ),
                                    rt::literal(b"../../src/compiler/js-heap-broker.h\0"),
                                ),
                                rt::literal(b":\0"),
                            ),
                            639,
                        ),
                        rt::literal(b")\0"),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
    }
    try_make_ref_from_data(broker, data)
}

pub unsafe fn try_make_ref_heap_object(
    broker: *mut JSHeapBroker,
    object: TaggedHeapObject,
    flags: Flags<u32, u32, u32>,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::try_get_or_create_data::<HeapObject, _>(broker, object, flags);
    if data.is_null() {
        trace_broker_missing!(broker, object);
    }
    try_make_ref_from_data(broker, data)
}

pub unsafe fn try_make_ref_object(
    broker: *mut JSHeapBroker,
    object: TaggedObject,
    flags: Flags<u32, u32, u32>,
) -> OptionalObjectRef {
    let data = JSHeapBroker::try_get_or_create_data_object(broker, object, flags);
    if data.is_null() {
        trace_broker_missing!(broker, object);
    }
    try_make_ref_from_data_2(broker, data)
}

pub unsafe fn try_make_ref_smi(
    broker: *mut JSHeapBroker,
    object: TaggedSmi,
    flags: Flags<u32, u32, u32>,
) -> OptionalObjectRef {
    let data = JSHeapBroker::try_get_or_create_data::<Smi, _>(broker, object, flags);
    if data.is_null() {
        trace_broker_missing!(broker, object);
    }
    try_make_ref_from_data_2(broker, data)
}

pub unsafe fn try_make_ref_js_callable(
    broker: *mut JSHeapBroker,
    object: TaggedUnion<JSCallable>,
    flags: Flags<u32, u32, u32>,
) -> OptionalJSReceiverRef {
    let data = JSHeapBroker::try_get_or_create_data::<JSCallable, _>(broker, object, flags);
    if data.is_null() {
        trace_broker_missing_2!(broker, object);
    }
    try_make_ref_from_data(broker, data)
}

pub unsafe fn try_make_ref_union_2<T: Copy>(
    broker: *mut JSHeapBroker,
    object: TaggedUnion<T>,
    flags: Flags<u32, u32, u32>,
) -> OptionalObjectRef {
    let data = JSHeapBroker::try_get_or_create_data::<T, _>(broker, object, flags);
    if data.is_null() {
        trace_broker_missing_2!(broker, object);
    }
    try_make_ref_from_data_2(broker, data)
}

pub unsafe fn try_make_ref_union<T: Copy>(
    broker: *mut JSHeapBroker,
    object: TaggedUnion<T, TaggedObject>,
    flags: Flags<u32, u32, u32>,
) -> OptionalObjectRef {
    let data = JSHeapBroker::try_get_or_create_data::<T, _>(broker, object, flags);
    if data.is_null() {
        trace_broker_missing_2!(broker, object);
    }
    try_make_ref_from_data_2(broker, data)
}

impl<T: Copy, U: Copy> TryMakeRef<Tagged<T>, U, T> for *mut JSHeapBroker
where
    OptionalRef<U>: New<U>,
    U: Construct,
{
    #[inline(always)]
    unsafe fn try_make_ref(broker: Self, object: Tagged<T>, flags: Flags<u32, u32, u32>) -> OptionalRef<U> {
        try_make_ref::<T, U>(broker, object, flags)
    }
}

rt::forward!(*mut JSHeapBroker as TryMakeRef<TaggedHeapObject, HeapObjectRef, HeapObject>: try_make_ref(broker: Self, object: TaggedHeapObject, flags: Flags<u32, u32, u32>) -> OptionalHeapObjectRef = try_make_ref_heap_object);
rt::forward!(*mut JSHeapBroker as TryMakeRefSmi<TaggedObject, Object>: try_make_ref(broker: Self, object: TaggedObject, flags: Flags<u32, u32, u32>) -> OptionalObjectRef = try_make_ref_object);
rt::forward!(*mut JSHeapBroker as TryMakeRefSmi<TaggedSmi, Smi>: try_make_ref(broker: Self, object: TaggedSmi, flags: Flags<u32, u32, u32>) -> OptionalObjectRef = try_make_ref_smi);
rt::forward!(*mut JSHeapBroker as TryMakeRef<TaggedUnion<JSCallable>, JSReceiverRef, JSCallable>: try_make_ref(broker: Self, object: TaggedUnion<JSCallable>, flags: Flags<u32, u32, u32>) -> OptionalJSReceiverRef = try_make_ref_js_callable);

impl<T: Copy> TryMakeRefSmi<TaggedUnion<T>, T> for *mut JSHeapBroker {
    #[inline(always)]
    unsafe fn try_make_ref(broker: Self, object: TaggedUnion<T>, flags: Flags<u32, u32, u32>) -> OptionalObjectRef {
        try_make_ref_union_2::<T>(broker, object, flags)
    }
}

impl<T: Copy> TryMakeRefSmi<TaggedUnion<T, TaggedObject>, T> for *mut JSHeapBroker {
    #[inline(always)]
    unsafe fn try_make_ref(
        broker: Self,
        object: TaggedUnion<T, TaggedObject>,
        flags: Flags<u32, u32, u32>,
    ) -> OptionalObjectRef {
        try_make_ref_union::<T>(broker, object, flags)
    }
}

pub unsafe fn try_make_ref_handle<T: Copy, U: Copy>(
    broker: *mut JSHeapBroker,
    object: Handle<T>,
    flags: Flags<u32, u32, u32>,
) -> OptionalRef<U>
where
    OptionalRef<U>: New<U>,
    U: Construct,
{
    let data = JSHeapBroker::try_get_or_create_data_object_2(broker, Handle::from_handle(object), flags);
    if data.is_null() {
        // DCHECK_EQ(flags & CRASH_ON_ERROR, 0);
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl(
                        shl_2::<_, i32>(
                            shl(
                                shl(
                                    shl(
                                        shl_3::<_, *const Brief>(
                                            shl(
                                                shl(
                                                    shl_string_2(t.live(), {
                                                        JSHeapBroker::trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    rt::literal(b"Missing \0"),
                                                ),
                                                rt::literal(b"ObjectData for \0"),
                                            ),
                                            &Brief::new(object.deref().base.base),
                                        ),
                                        rt::literal(b" (\0"),
                                    ),
                                    rt::literal(b"../../src/compiler/js-heap-broker.h\0"),
                                ),
                                rt::literal(b":\0"),
                            ),
                            652,
                        ),
                        rt::literal(b")\0"),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
    }
    try_make_ref_from_data(broker, data)
}

pub unsafe fn try_make_ref_handle_heap_object(
    broker: *mut JSHeapBroker,
    object: Handle<HeapObject>,
    flags: Flags<u32, u32, u32>,
) -> OptionalHeapObjectRef {
    let data = JSHeapBroker::try_get_or_create_data_object_2(broker, Handle::from_handle(object), flags);
    if data.is_null() {
        // DCHECK_EQ(flags & CRASH_ON_ERROR, 0);
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl(
                        shl_2(
                            shl(
                                shl(
                                    shl(
                                        shl_3::<_, *const Brief>(
                                            shl(
                                                shl(
                                                    shl_string_2(t.live(), {
                                                        JSHeapBroker::trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    rt::literal(b"Missing \0"),
                                                ),
                                                rt::literal(b"ObjectData for \0"),
                                            ),
                                            &Brief::new(object.deref_heap_object().base),
                                        ),
                                        rt::literal(b" (\0"),
                                    ),
                                    rt::literal(b"../../src/compiler/js-heap-broker.h\0"),
                                ),
                                rt::literal(b":\0"),
                            ),
                            652,
                        ),
                        rt::literal(b")\0"),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
    }
    try_make_ref_from_data(broker, data)
}

pub unsafe fn try_make_ref_handle_object(
    broker: *mut JSHeapBroker,
    object: Handle<Object>,
    flags: Flags<u32, u32, u32>,
) -> OptionalObjectRef {
    let data = JSHeapBroker::try_get_or_create_data_object_2(broker, object, flags);
    if data.is_null() {
        // DCHECK_EQ(flags & CRASH_ON_ERROR, 0);
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl(
                        shl_2(
                            shl(
                                shl(
                                    shl(
                                        shl_3::<_, *const Brief>(
                                            shl(
                                                shl(
                                                    shl_string_2(t.live(), {
                                                        JSHeapBroker::trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    rt::literal(b"Missing \0"),
                                                ),
                                                rt::literal(b"ObjectData for \0"),
                                            ),
                                            &Brief::new(object.deref_object().base),
                                        ),
                                        rt::literal(b" (\0"),
                                    ),
                                    rt::literal(b"../../src/compiler/js-heap-broker.h\0"),
                                ),
                                rt::literal(b":\0"),
                            ),
                            652,
                        ),
                        rt::literal(b")\0"),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
    }
    try_make_ref_from_data_2(broker, data)
}

pub trait TryMakeRef<T, U, T_2>: Sized {
    unsafe fn try_make_ref(broker: *mut JSHeapBroker, object: T, flags: Flags<u32, u32, u32>) -> OptionalRef<U>;
}

pub unsafe fn make_ref<T_2: Copy, T: Copy, U: Copy>(broker: *mut JSHeapBroker, object: T) -> U
where
    *mut JSHeapBroker: TryMakeRef<T, U, T_2>,
    U: Construct,
{
    <*mut JSHeapBroker as TryMakeRef<T, U, T_2>>::try_make_ref(broker, object, Flags::from_flag(CRASH_ON_ERROR)).value()
}

pub unsafe fn make_ref_object(broker: *mut JSHeapBroker, object: TaggedObject) -> ObjectRef {
    try_make_ref_object(broker, object, Flags::from_flag(CRASH_ON_ERROR)).value_object_ref()
}

pub unsafe fn make_ref_handle<T: Copy, U: Copy>(broker: *mut JSHeapBroker, object: Handle<T>) -> U
where
    OptionalRef<U>: New<U>,
    U: Construct,
{
    try_make_ref_handle::<_, U>(broker, object, Flags::from_flag(CRASH_ON_ERROR)).value()
}

pub unsafe fn make_ref_handle_heap_object(broker: *mut JSHeapBroker, object: Handle<HeapObject>) -> HeapObjectRef {
    try_make_ref_handle_heap_object(broker, object, Flags::from_flag(CRASH_ON_ERROR)).value()
}

pub unsafe fn make_ref_handle_object(broker: *mut JSHeapBroker, object: Handle<Object>) -> ObjectRef {
    try_make_ref_handle_object(broker, object, Flags::from_flag(CRASH_ON_ERROR)).value_object_ref()
}

pub trait TryMakeRefSmi<T, T_2>: Sized {
    unsafe fn try_make_ref(broker: *mut JSHeapBroker, object: T, flags: Flags<u32, u32, u32>) -> OptionalObjectRef;
}

pub unsafe fn make_ref_assume_memory_fence<T_2: Copy, T: Copy, U: Copy>(broker: *mut JSHeapBroker, object: T) -> U
where
    *mut JSHeapBroker: TryMakeRef<T, U, T_2>,
    U: Construct,
{
    <*mut JSHeapBroker as TryMakeRef<T, U, T_2>>::try_make_ref(
        broker,
        object,
        bitor(ASSUME_MEMORY_FENCE, CRASH_ON_ERROR),
    )
    .value()
}

pub unsafe fn make_ref_assume_memory_fence_2<T_2: Copy, T: Copy>(broker: *mut JSHeapBroker, object: T) -> ObjectRef
where
    *mut JSHeapBroker: TryMakeRefSmi<T, T_2>,
{
    <*mut JSHeapBroker as TryMakeRefSmi<T, T_2>>::try_make_ref(
        broker,
        object,
        bitor(ASSUME_MEMORY_FENCE, CRASH_ON_ERROR),
    )
    .value_object_ref()
}

pub unsafe fn make_ref_assume_memory_fence_handle<T: Copy, U: Copy>(broker: *mut JSHeapBroker, object: Handle<T>) -> U
where
    OptionalRef<U>: New<U>,
    U: Construct,
{
    try_make_ref_handle::<_, U>(broker, object, bitor(ASSUME_MEMORY_FENCE, CRASH_ON_ERROR)).value()
}

pub unsafe fn make_ref_assume_memory_fence_handle_heap_object(
    broker: *mut JSHeapBroker,
    object: Handle<HeapObject>,
) -> HeapObjectRef {
    try_make_ref_handle_heap_object(broker, object, bitor(ASSUME_MEMORY_FENCE, CRASH_ON_ERROR)).value()
}

pub unsafe fn make_ref_assume_memory_fence_handle_object(
    broker: *mut JSHeapBroker,
    object: Handle<Object>,
) -> ObjectRef {
    try_make_ref_handle_object(broker, object, bitor(ASSUME_MEMORY_FENCE, CRASH_ON_ERROR)).value_object_ref()
}

impl JSHeapBroker {
    #[inline]
    pub unsafe fn bigint64_array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).bigint64_array_string.to_bool() {
            Self::init_bigint64_array_string(this);
        }
        (*this).bigint64_array_string.value()
    }

    #[inline]
    pub unsafe fn big_uint64_array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).big_uint64_array_string.to_bool() {
            Self::init_big_uint64_array_string(this);
        }
        (*this).big_uint64_array_string.value()
    }

    #[inline]
    pub unsafe fn float16_array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).float16_array_string.to_bool() {
            Self::init_float16_array_string(this);
        }
        (*this).float16_array_string.value()
    }

    #[inline]
    pub unsafe fn float32_array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).float32_array_string.to_bool() {
            Self::init_float32_array_string(this);
        }
        (*this).float32_array_string.value()
    }

    #[inline]
    pub unsafe fn float64_array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).float64_array_string.to_bool() {
            Self::init_float64_array_string(this);
        }
        (*this).float64_array_string.value()
    }

    #[inline]
    pub unsafe fn int16_array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).int16_array_string.to_bool() {
            Self::init_int16_array_string(this);
        }
        (*this).int16_array_string.value()
    }

    #[inline]
    pub unsafe fn int32_array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).int32_array_string.to_bool() {
            Self::init_int32_array_string(this);
        }
        (*this).int32_array_string.value()
    }

    #[inline]
    pub unsafe fn int8_array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).int8_array_string.to_bool() {
            Self::init_int8_array_string(this);
        }
        (*this).int8_array_string.value()
    }

    #[inline]
    pub unsafe fn nan_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).nan_string_.to_bool() {
            Self::init_nan_string(this);
        }
        (*this).nan_string_.value()
    }

    #[inline]
    pub unsafe fn uint16_array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).uint16_array_string.to_bool() {
            Self::init_uint16_array_string(this);
        }
        (*this).uint16_array_string.value()
    }

    #[inline]
    pub unsafe fn uint32_array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).uint32_array_string.to_bool() {
            Self::init_uint32_array_string(this);
        }
        (*this).uint32_array_string.value()
    }

    #[inline]
    pub unsafe fn uint8_array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).uint8_array_string.to_bool() {
            Self::init_uint8_array_string(this);
        }
        (*this).uint8_array_string.value()
    }

    #[inline]
    pub unsafe fn uint8_clamped_array_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).uint8_clamped_array_string.to_bool() {
            Self::init_uint8_clamped_array_string(this);
        }
        (*this).uint8_clamped_array_string.value()
    }

    #[inline]
    pub unsafe fn async_resume_task_map(this: *mut Self) -> MapRef {
        if !(*this).async_resume_task_map.to_bool() {
            Self::init_async_resume_task_map(this);
        }
        (*this).async_resume_task_map.value()
    }

    #[inline]
    pub unsafe fn bigint_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).bigint_string_.to_bool() {
            Self::initbigint_string(this);
        }
        (*this).bigint_string_.value()
    }

    #[inline]
    pub unsafe fn boolean_map(this: *mut Self) -> MapRef {
        if !(*this).boolean_map.to_bool() {
            Self::init_boolean_map(this);
        }
        (*this).boolean_map.value()
    }

    #[inline]
    pub unsafe fn boolean_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).boolean_string_.to_bool() {
            Self::initboolean_string(this);
        }
        (*this).boolean_string_.value()
    }

    #[inline]
    pub unsafe fn done_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).done_string.to_bool() {
            Self::initdone_string(this);
        }
        (*this).done_string.value()
    }

    #[inline]
    pub unsafe fn eight_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).eight_string.to_bool() {
            Self::initeight_string(this);
        }
        (*this).eight_string.value()
    }

    #[inline]
    pub unsafe fn empty_fixed_array(this: *mut Self) -> FixedArrayRef {
        if !(*this).empty_fixed_array.to_bool() {
            Self::init_empty_fixed_array(this);
        }
        (*this).empty_fixed_array.value()
    }

    #[inline]
    pub unsafe fn empty_function_scope_info(this: *mut Self) -> ScopeInfoRef {
        if !(*this).empty_function_scope_info.to_bool() {
            Self::init_empty_function_scope_info(this);
        }
        (*this).empty_function_scope_info.value()
    }

    #[inline]
    pub unsafe fn empty_property_array(this: *mut Self) -> HeapObjectRef {
        if !(*this).empty_property_array.to_bool() {
            Self::init_empty_property_array(this);
        }
        (*this).empty_property_array.value()
    }

    #[inline]
    pub unsafe fn empty_scope_info(this: *mut Self) -> ScopeInfoRef {
        if !(*this).empty_scope_info.to_bool() {
            Self::init_empty_scope_info(this);
        }
        (*this).empty_scope_info.value()
    }

    #[inline]
    pub unsafe fn empty_slow_element_dictionary(this: *mut Self) -> HeapObjectRef {
        if !(*this).empty_slow_element_dictionary.to_bool() {
            Self::init_empty_slow_element_dictionary(this);
        }
        (*this).empty_slow_element_dictionary.value()
    }

    #[inline]
    pub unsafe fn empty_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).empty_string.to_bool() {
            Self::initempty_string(this);
        }
        (*this).empty_string.value()
    }

    #[inline]
    pub unsafe fn exec_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).exec_string.to_bool() {
            Self::initexec_string(this);
        }
        (*this).exec_string.value()
    }

    #[inline]
    pub unsafe fn false_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).false_string.to_bool() {
            Self::initfalse_string(this);
        }
        (*this).false_string.value()
    }

    #[inline]
    pub unsafe fn false_value(this: *mut Self) -> HeapObjectRef {
        if !(*this).false_value.to_bool() {
            Self::init_false_value(this);
        }
        (*this).false_value.value()
    }

    #[inline]
    pub unsafe fn five_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).five_string.to_bool() {
            Self::initfive_string(this);
        }
        (*this).five_string.value()
    }

    #[inline]
    pub unsafe fn fixed_array_map(this: *mut Self) -> MapRef {
        if !(*this).fixed_array_map.to_bool() {
            Self::init_fixed_array_map(this);
        }
        (*this).fixed_array_map.value()
    }

    #[inline]
    pub unsafe fn fixed_cow_array_map(this: *mut Self) -> MapRef {
        if !(*this).fixed_cow_array_map.to_bool() {
            Self::init_fixed_cow_array_map(this);
        }
        (*this).fixed_cow_array_map.value()
    }

    #[inline]
    pub unsafe fn fixed_double_array_map(this: *mut Self) -> MapRef {
        if !(*this).fixed_double_array_map.to_bool() {
            Self::init_fixed_double_array_map(this);
        }
        (*this).fixed_double_array_map.value()
    }

    #[inline]
    pub unsafe fn four_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).four_string.to_bool() {
            Self::initfour_string(this);
        }
        (*this).four_string.value()
    }

    #[inline]
    pub unsafe fn function_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).function_string_.to_bool() {
            Self::initfunction_string(this);
        }
        (*this).function_string_.value()
    }

    #[inline]
    pub unsafe fn get_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).get_string.to_bool() {
            Self::initget_string(this);
        }
        (*this).get_string.value()
    }

    #[inline]
    pub unsafe fn has_instance_symbol(this: *mut Self) -> SymbolRef {
        if !(*this).has_instance_symbol.to_bool() {
            Self::inithas_instance_symbol(this);
        }
        (*this).has_instance_symbol.value()
    }

    #[inline]
    pub unsafe fn heap_number_map(this: *mut Self) -> MapRef {
        if !(*this).heap_number_map.to_bool() {
            Self::init_heap_number_map(this);
        }
        (*this).heap_number_map.value()
    }

    #[inline]
    pub unsafe fn infinity_value(this: *mut Self) -> HeapNumberRef {
        if !(*this).infinity_value.to_bool() {
            Self::init_infinity_value(this);
        }
        (*this).infinity_value.value()
    }

    #[inline]
    pub unsafe fn iterator_symbol(this: *mut Self) -> SymbolRef {
        if !(*this).iterator_symbol.to_bool() {
            Self::inititerator_symbol(this);
        }
        (*this).iterator_symbol.value()
    }

    #[inline]
    pub unsafe fn length_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).length_string.to_bool() {
            Self::initlength_string(this);
        }
        (*this).length_string.value()
    }

    #[inline]
    pub unsafe fn many_closures_cell_map(this: *mut Self) -> MapRef {
        if !(*this).many_closures_cell_map.to_bool() {
            Self::init_many_closures_cell_map(this);
        }
        (*this).many_closures_cell_map.value()
    }

    #[inline]
    pub unsafe fn minus_infinity_value(this: *mut Self) -> HeapNumberRef {
        if !(*this).minus_infinity_value.to_bool() {
            Self::init_minus_infinity_value(this);
        }
        (*this).minus_infinity_value.value()
    }

    #[inline]
    pub unsafe fn name_dictionary_map(this: *mut Self) -> MapRef {
        if !(*this).name_dictionary_map.to_bool() {
            Self::init_name_dictionary_map(this);
        }
        (*this).name_dictionary_map.value()
    }

    #[inline]
    pub unsafe fn name_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).name_string.to_bool() {
            Self::initname_string(this);
        }
        (*this).name_string.value()
    }

    #[inline]
    pub unsafe fn nan_value(this: *mut Self) -> HeapNumberRef {
        if !(*this).nan_value.to_bool() {
            Self::init_nan_value(this);
        }
        (*this).nan_value.value()
    }

    #[inline]
    pub unsafe fn next_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).next_string.to_bool() {
            Self::initnext_string(this);
        }
        (*this).next_string.value()
    }

    #[inline]
    pub unsafe fn nine_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).nine_string.to_bool() {
            Self::initnine_string(this);
        }
        (*this).nine_string.value()
    }

    #[inline]
    pub unsafe fn null_map(this: *mut Self) -> MapRef {
        if !(*this).null_map.to_bool() {
            Self::init_null_map(this);
        }
        (*this).null_map.value()
    }

    #[inline]
    pub unsafe fn null_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).null_string.to_bool() {
            Self::initnull_string(this);
        }
        (*this).null_string.value()
    }

    #[inline]
    pub unsafe fn null_value(this: *mut Self) -> HeapObjectRef {
        if !(*this).null_value.to_bool() {
            Self::init_null_value(this);
        }
        (*this).null_value.value()
    }

    #[inline]
    pub unsafe fn number_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).number_string_.to_bool() {
            Self::initnumber_string(this);
        }
        (*this).number_string_.value()
    }

    #[inline]
    pub unsafe fn object_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).object_string_.to_bool() {
            Self::initobject_string(this);
        }
        (*this).object_string_.value()
    }

    #[inline]
    pub unsafe fn one_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).one_string.to_bool() {
            Self::initone_string(this);
        }
        (*this).one_string.value()
    }

    #[inline]
    pub unsafe fn property_array_map(this: *mut Self) -> MapRef {
        if !(*this).property_array_map.to_bool() {
            Self::init_property_array_map(this);
        }
        (*this).property_array_map.value()
    }

    #[inline]
    pub unsafe fn prototype_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).prototype_string.to_bool() {
            Self::initprototype_string(this);
        }
        (*this).prototype_string.value()
    }

    #[inline]
    pub unsafe fn set_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).set_string_.to_bool() {
            Self::initset_string(this);
        }
        (*this).set_string_.value()
    }

    #[inline]
    pub unsafe fn seven_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).seven_string.to_bool() {
            Self::initseven_string(this);
        }
        (*this).seven_string.value()
    }

    #[inline]
    pub unsafe fn six_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).six_string.to_bool() {
            Self::initsix_string(this);
        }
        (*this).six_string.value()
    }

    #[inline]
    pub unsafe fn sloppy_arguments_elements_map(this: *mut Self) -> MapRef {
        if !(*this).sloppy_arguments_elements_map.to_bool() {
            Self::init_sloppy_arguments_elements_map(this);
        }
        (*this).sloppy_arguments_elements_map.value()
    }

    #[inline]
    pub unsafe fn string_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).string_string_.to_bool() {
            Self::initstring_string(this);
        }
        (*this).string_string_.value()
    }

    #[inline]
    pub unsafe fn symbol_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).symbol_string_.to_bool() {
            Self::initsymbol_string(this);
        }
        (*this).symbol_string_.value()
    }

    #[inline]
    pub unsafe fn the_hole_value(this: *mut Self) -> HeapObjectRef {
        if !(*this).the_hole_value.to_bool() {
            Self::init_the_hole_value(this);
        }
        (*this).the_hole_value.value()
    }

    #[inline]
    pub unsafe fn then_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).then_string.to_bool() {
            Self::initthen_string(this);
        }
        (*this).then_string.value()
    }

    #[inline]
    pub unsafe fn three_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).three_string.to_bool() {
            Self::initthree_string(this);
        }
        (*this).three_string.value()
    }

    #[inline]
    pub unsafe fn true_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).true_string.to_bool() {
            Self::inittrue_string(this);
        }
        (*this).true_string.value()
    }

    #[inline]
    pub unsafe fn true_value(this: *mut Self) -> HeapObjectRef {
        if !(*this).true_value.to_bool() {
            Self::init_true_value(this);
        }
        (*this).true_value.value()
    }

    #[inline]
    pub unsafe fn two_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).two_string.to_bool() {
            Self::inittwo_string(this);
        }
        (*this).two_string.value()
    }

    #[inline]
    pub unsafe fn undefined_map(this: *mut Self) -> MapRef {
        if !(*this).undefined_map.to_bool() {
            Self::init_undefined_map(this);
        }
        (*this).undefined_map.value()
    }

    #[inline]
    pub unsafe fn undefined_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).undefined_string.to_bool() {
            Self::initundefined_string(this);
        }
        (*this).undefined_string.value()
    }

    #[inline]
    pub unsafe fn undefined_value(this: *mut Self) -> HeapObjectRef {
        if !(*this).undefined_value.to_bool() {
            Self::init_undefined_value(this);
        }
        (*this).undefined_value.value()
    }

    #[inline]
    pub unsafe fn uninitialized_heap_number_map(this: *mut Self) -> MapRef {
        if !(*this).uninitialized_heap_number_map.to_bool() {
            Self::init_uninitialized_heap_number_map(this);
        }
        (*this).uninitialized_heap_number_map.value()
    }

    #[inline]
    pub unsafe fn uninitialized_value(this: *mut Self) -> HeapObjectRef {
        if !(*this).uninitialized_value.to_bool() {
            Self::init_uninitialized_value(this);
        }
        (*this).uninitialized_value.value()
    }

    #[inline]
    pub unsafe fn value_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).value_string.to_bool() {
            Self::initvalue_string(this);
        }
        (*this).value_string.value()
    }

    #[inline]
    pub unsafe fn zero_string(this: *mut Self) -> InternalizedStringRef {
        if !(*this).zero_string.to_bool() {
            Self::initzero_string(this);
        }
        (*this).zero_string.value()
    }

    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn find_root_index(this: *mut Self, object: HeapObjectRef) -> optional<RootIndex> {
        let mut raw_obj = HeapObjectRef::object(&raw const object).deref_heap_object();
        let known_in_ro_space = TaggedImpl::is_in_main_cage_base(&raw mut raw_obj.base)
            && raw_obj.base.ptr() as u32 <= crate::static_roots::LastAllocatedRoot;
        // No root constant is a JSReceiver, and no JSReceiver is in RO space.
        if !known_in_ro_space && ObjectRef::is_js_receiver(&raw const object.base) {
            return optional::<RootIndex>::new_root_index();
        }
        let mut root_index = RootIndex::UndefinedValue;
        if RootIndexMap::lookup(&raw const (*this).root_index_map, raw_obj, &raw mut root_index) {
            return optional::from_value(root_index);
        }
        optional::<RootIndex>::new_root_index()
    }
}

impl RecursiveMutexGuardIfNeeded {
    #[inline(always)]
    pub unsafe fn construct(
        this: *mut Self,
        local_isolate: *mut LocalIsolate,
        mutex: *mut Mutex,
        mutex_depth_address: *mut i32,
    ) {
        (*this).mutex_depth_address = mutex_depth_address;
        (*this).initial_mutex_depth = *(*this).mutex_depth_address;
        ParkedMutexGuardIf::construct(
            &raw mut (*this).mutex_guard,
            local_isolate,
            mutex,
            (*this).initial_mutex_depth == 0,
        );
        *(*this).mutex_depth_address = (*(*this).mutex_depth_address).wrapping_add(1);
    }
}

impl MapUpdaterGuardIfNeeded {
    #[inline(always)]
    pub unsafe fn construct(this: *mut Self, broker: *mut JSHeapBroker) {
        RecursiveMutexGuardIfNeeded::construct(
            this as *mut RecursiveMutexGuardIfNeeded,
            JSHeapBroker::local_isolate_or_isolate(broker),
            Isolate::map_updater_access(JSHeapBroker::isolate(broker)),
            &raw mut (*broker).map_updater_mutex_depth,
        );
    }
}

impl BoilerplateMigrationGuardIfNeeded {
    #[inline(always)]
    pub unsafe fn construct(this: *mut Self, broker: *mut JSHeapBroker) {
        RecursiveMutexGuardIfNeeded::construct(
            this as *mut RecursiveMutexGuardIfNeeded,
            JSHeapBroker::local_isolate_or_isolate(broker),
            Isolate::boilerplate_migration_access(JSHeapBroker::isolate(broker)),
            &raw mut (*broker).boilerplate_migration_mutex_depth,
        );
    }
}

macro_rules! trace {
    ($broker:expr, $x:expr) => {
        if crate::src::compiler::js_heap_broker::JSHeapBroker::tracing_enabled($broker)
            && crate::src::flags::flags::V8_FLAGS.trace_heap_broker_verbose.to_value()
        {
            {
                rt::temp!(t, crate::src::utils::ostreams::StdoutStream);
                rt::temp!(t_2, crate::lib::string::string);
                crate::src::utils::ostreams::StdoutStream::construct(t.p());
                crate::lib::ostream::shl_4(
                    crate::lib::ostream::shl(
                        crate::src::copies::lib::ostream::shl_string_2(t.live(), {
                            crate::src::compiler::js_heap_broker::JSHeapBroker::trace(t_2.p(), $broker);
                            t_2.live()
                        }),
                        $x,
                    ),
                    b'\n' as i8,
                );
            }
        }
    };
}
pub(crate) use trace;

impl JSHeapBroker {
    pub unsafe fn increment_tracing_indentation(this: *mut Self) {
        (*this).trace_indentation = (*this).trace_indentation.wrapping_add(1);
    }

    pub unsafe fn decrement_tracing_indentation(this: *mut Self) {
        (*this).trace_indentation = (*this).trace_indentation.wrapping_sub(1);
    }

    pub unsafe fn construct_with_tracing_enabled(
        this: *mut Self,
        isolate: *mut Isolate,
        broker_zone: *mut Zone,
        tracing_enabled: bool,
        code_kind: CodeKind,
    ) {
        (*this).isolate = isolate;
        (*this).cage_base = PtrComprCageBase::from_isolate(isolate);
        (*this).zone = broker_zone;
        (*this).target_native_context = OptionalNativeContextRef::new();
        (*this).refs = Zone::make_refs_map(
            Self::zone(this),
            Self::MINIMAL_REFS_BUCKET_COUNT,
            rt::zeroed!(AddressMatcher),
            Self::zone(this),
        );
        RootIndexMap::construct(&raw mut (*this).root_index_map, isolate);
        (*this).mode = BrokerMode::Disabled;
        (*this).tracing_enabled = tracing_enabled;
        (*this).code_kind = code_kind;
        (*this).ph = unique_ptr::new();
        (*this).local_isolate = ptr::null_mut();
        (*this).trace_indentation = 0;
        (*this).js_function_cache_worklist = ptr::null_mut();
        (*this).is_draining_js_function_cache_worklist = false;
        ZoneUnorderedMap::construct(&raw mut (*this).feedback, Self::zone(this), 0);
        ZoneUnorderedMap::construct(&raw mut (*this).property_access_infos, Self::zone(this), 0);
        (*this).undefined_value = OptionalHeapObjectRef::new();
        (*this).the_hole_value = OptionalHeapObjectRef::new();
        (*this).null_value = OptionalHeapObjectRef::new();
        (*this).true_value = OptionalHeapObjectRef::new();
        (*this).false_value = OptionalHeapObjectRef::new();
        (*this).empty_string = OptionalInternalizedStringRef::new();
        (*this).prototype_string = OptionalInternalizedStringRef::new();
        (*this).name_string = OptionalInternalizedStringRef::new();
        (*this).length_string = OptionalInternalizedStringRef::new();
        (*this).byte_array_map = OptionalMapRef::new();
        (*this).fixed_array_map = OptionalMapRef::new();
        (*this).fixed_cow_array_map = OptionalMapRef::new();
        (*this).fixed_double_array_map = OptionalMapRef::new();
        (*this).hash_table_map = OptionalMapRef::new();
        (*this).symbol_map = OptionalMapRef::new();
        (*this).seq_one_byte_string_map = OptionalMapRef::new();
        (*this).internalized_one_byte_string_map = OptionalMapRef::new();
        (*this).shared_function_info_map = OptionalMapRef::new();
        (*this).cell_map = OptionalMapRef::new();
        (*this).global_property_cell_map = OptionalMapRef::new();
        (*this).heap_number_map = OptionalMapRef::new();
        (*this).transition_array_map = OptionalMapRef::new();
        (*this).property_array_map = OptionalMapRef::new();
        (*this).weak_fixed_array_map = OptionalMapRef::new();
        (*this).empty_enum_cache = OptionalHeapObjectRef::new();
        (*this).empty_scope_info = OptionalScopeInfoRef::new();
        (*this).empty_property_array = OptionalHeapObjectRef::new();
        (*this).empty_fixed_array = OptionalFixedArrayRef::new();
        (*this).empty_descriptor_array = OptionalDescriptorArrayRef::new();
        (*this).empty_weak_array_list = OptionalHeapObjectRef::new();
        (*this).invalid_prototype_validity_cell = OptionalCellRef::new();
        (*this).many_closures_cell = OptionalFeedbackCellRef::new();
        (*this).arguments_marker = OptionalHeapObjectRef::new();
        (*this).exception = OptionalHeapObjectRef::new();
        (*this).hash_table_hole_value = OptionalHeapObjectRef::new();
        (*this).optimized_out = OptionalHeapObjectRef::new();
        (*this).promise_hole_value = OptionalHeapObjectRef::new();
        (*this).property_cell_hole_value = OptionalHeapObjectRef::new();
        (*this).stale_register = OptionalHeapObjectRef::new();
        (*this).termination_exception = OptionalHeapObjectRef::new();
        (*this).tdz_hole_value = OptionalHeapObjectRef::new();
        (*this).uninitialized_value = OptionalHeapObjectRef::new();
        (*this).meta_map = OptionalMapRef::new();
        (*this).weak_homomorphic_fixed_array_map = OptionalMapRef::new();
        (*this).free_space_map = OptionalMapRef::new();
        (*this).one_pointer_filler_map = OptionalMapRef::new();
        (*this).two_pointer_filler_map = OptionalMapRef::new();
        (*this).accessor_info_map = OptionalMapRef::new();
        (*this).array_list_map = OptionalMapRef::new();
        (*this).bigint_map = OptionalMapRef::new();
        (*this).closure_feedback_cell_array_map = OptionalMapRef::new();
        (*this).context_cell_map = OptionalMapRef::new();
        (*this).coverage_info_map = OptionalMapRef::new();
        (*this).dictionary_template_info_map = OptionalMapRef::new();
        (*this).double_string_cache_map = OptionalMapRef::new();
        (*this).feedback_metadata_map = OptionalMapRef::new();
        (*this).feedback_vector_map = OptionalMapRef::new();
        (*this).foreign_map = OptionalMapRef::new();
        (*this).hash_seed_wrapper_map = OptionalMapRef::new();
        (*this).function_template_info_map = OptionalMapRef::new();
        (*this).global_dictionary_map = OptionalMapRef::new();
        (*this).interceptor_info_map = OptionalMapRef::new();
        (*this).many_closures_cell_map = OptionalMapRef::new();
        (*this).mega_dom_handler_map = OptionalMapRef::new();
        (*this).module_info_map = OptionalMapRef::new();
        (*this).name_dictionary_map = OptionalMapRef::new();
        (*this).name_to_index_hash_table_map = OptionalMapRef::new();
        (*this).no_closures_cell_map = OptionalMapRef::new();
        (*this).number_dictionary_map = OptionalMapRef::new();
        (*this).object_boilerplate_description_map = OptionalMapRef::new();
        (*this).object_template_info_map = OptionalMapRef::new();
        (*this).one_closure_cell_map = OptionalMapRef::new();
        (*this).ordered_hash_map_map = OptionalMapRef::new();
        (*this).ordered_hash_set_map = OptionalMapRef::new();
        (*this).ordered_name_dictionary_map = OptionalMapRef::new();
        (*this).preparse_data_map = OptionalMapRef::new();
        (*this).regexp_match_info_map = OptionalMapRef::new();
        (*this).registered_symbol_table_map = OptionalMapRef::new();
        (*this).scope_info_map = OptionalMapRef::new();
        (*this).script_context_table_map = OptionalMapRef::new();
        (*this).sloppy_arguments_elements_map = OptionalMapRef::new();
        (*this).simple_name_dictionary_map = OptionalMapRef::new();
        (*this).simple_number_dictionary_map = OptionalMapRef::new();
        (*this).small_ordered_hash_map_map = OptionalMapRef::new();
        (*this).small_ordered_hash_set_map = OptionalMapRef::new();
        (*this).small_ordered_name_dictionary_map = OptionalMapRef::new();
        (*this).source_text_module_map = OptionalMapRef::new();
        (*this).swiss_name_dictionary_map = OptionalMapRef::new();
        (*this).synthetic_module_map = OptionalMapRef::new();
        (*this).wasm_func_ref_map = OptionalMapRef::new();
        (*this).wasm_null_map = OptionalMapRef::new();
        (*this).wasm_resume_data_map = OptionalMapRef::new();
        (*this).wasm_continuation_object_map = OptionalMapRef::new();
        (*this).wasm_stack_object_map = OptionalMapRef::new();
        (*this).wasm_type_info_map = OptionalMapRef::new();
        (*this).weak_array_list_map = OptionalMapRef::new();
        (*this).ephemeron_hash_table_map = OptionalMapRef::new();
        (*this).embedder_data_array_map = OptionalMapRef::new();
        (*this).weak_cell_map = OptionalMapRef::new();
        (*this).uninitialized_heap_number_map = OptionalMapRef::new();
        (*this).atom_regexp_data_map = OptionalMapRef::new();
        (*this).code_map = OptionalMapRef::new();
        (*this).debug_info_map = OptionalMapRef::new();
        (*this).instruction_stream_map = OptionalMapRef::new();
        (*this).interpreter_data_map = OptionalMapRef::new();
        (*this).ir_regexp_data_map = OptionalMapRef::new();
        (*this).protected_fixed_array_map = OptionalMapRef::new();
        (*this).protected_weak_fixed_array_map = OptionalMapRef::new();
        (*this).regexp_data_map = OptionalMapRef::new();
        (*this).shared_function_info_wrapper_map = OptionalMapRef::new();
        (*this).trusted_foreign_map = OptionalMapRef::new();
        (*this).trusted_weak_fixed_array_map = OptionalMapRef::new();
        (*this).wasm_capi_function_data_map = OptionalMapRef::new();
        (*this).wasm_dispatch_table_map = OptionalMapRef::new();
        (*this).wasm_dispatch_table_for_imports_map = OptionalMapRef::new();
        (*this).wasm_exported_function_data_map = OptionalMapRef::new();
        (*this).wasm_import_data_map = OptionalMapRef::new();
        (*this).wasm_internal_function_map = OptionalMapRef::new();
        (*this).wasm_suspender_object_map = OptionalMapRef::new();
        (*this).wasm_trusted_instance_data_map = OptionalMapRef::new();
        (*this).bytecode_array_map = OptionalMapRef::new();
        (*this).trusted_byte_array_map = OptionalMapRef::new();
        (*this).trusted_fixed_array_map = OptionalMapRef::new();
        (*this).uncompiled_data_without_preparse_data_map = OptionalMapRef::new();
        (*this).uncompiled_data_with_preparse_data_map = OptionalMapRef::new();
        (*this).uncompiled_data_without_preparse_data_with_job_map = OptionalMapRef::new();
        (*this).uncompiled_data_with_preparse_data_and_job_map = OptionalMapRef::new();
        (*this).seq_two_byte_string_map = OptionalMapRef::new();
        (*this).cons_two_byte_string_map = OptionalMapRef::new();
        (*this).cons_one_byte_string_map = OptionalMapRef::new();
        (*this).thin_two_byte_string_map = OptionalMapRef::new();
        (*this).thin_one_byte_string_map = OptionalMapRef::new();
        (*this).sliced_two_byte_string_map = OptionalMapRef::new();
        (*this).sliced_one_byte_string_map = OptionalMapRef::new();
        (*this).external_two_byte_string_map = OptionalMapRef::new();
        (*this).external_one_byte_string_map = OptionalMapRef::new();
        (*this).internalized_two_byte_string_map = OptionalMapRef::new();
        (*this).external_internalized_two_byte_string_map = OptionalMapRef::new();
        (*this).external_internalized_one_byte_string_map = OptionalMapRef::new();
        (*this).uncached_external_internalized_two_byte_string_map = OptionalMapRef::new();
        (*this).uncached_external_internalized_one_byte_string_map = OptionalMapRef::new();
        (*this).uncached_external_two_byte_string_map = OptionalMapRef::new();
        (*this).uncached_external_one_byte_string_map = OptionalMapRef::new();
        (*this).shared_seq_one_byte_string_map = OptionalMapRef::new();
        (*this).shared_seq_two_byte_string_map = OptionalMapRef::new();
        (*this).shared_external_one_byte_string_map = OptionalMapRef::new();
        (*this).shared_external_two_byte_string_map = OptionalMapRef::new();
        (*this).shared_uncached_external_one_byte_string_map = OptionalMapRef::new();
        (*this).shared_uncached_external_two_byte_string_map = OptionalMapRef::new();
        (*this).undefined_map = OptionalMapRef::new();
        (*this).null_map = OptionalMapRef::new();
        (*this).boolean_map = OptionalMapRef::new();
        (*this).hole_map = OptionalMapRef::new();
        (*this).descriptor_array_map = OptionalMapRef::new();
        (*this).on_heap_basic_block_profiler_data_map = OptionalMapRef::new();
        (*this).turbofan_bitset_type_map = OptionalMapRef::new();
        (*this).turbofan_union_type_map = OptionalMapRef::new();
        (*this).turbofan_range_type_map = OptionalMapRef::new();
        (*this).turbofan_heap_constant_type_map = OptionalMapRef::new();
        (*this).turbofan_other_number_constant_type_map = OptionalMapRef::new();
        (*this).turboshaft_word32range_type_map = OptionalMapRef::new();
        (*this).turboshaft_word32set_type_map = OptionalMapRef::new();
        (*this).turboshaft_word64range_type_map = OptionalMapRef::new();
        (*this).turboshaft_word64set_type_map = OptionalMapRef::new();
        (*this).turboshaft_float64range_type_map = OptionalMapRef::new();
        (*this).turboshaft_float64set_type_map = OptionalMapRef::new();
        (*this).sort_state_map = OptionalMapRef::new();
        (*this).wasm_fast_api_call_data_map = OptionalMapRef::new();
        (*this).wasm_string_view_iter_map = OptionalMapRef::new();
        (*this).empty_byte_array = OptionalHeapObjectRef::new();
        (*this).empty_object_boilerplate_description = OptionalObjectBoilerplateDescriptionRef::new();
        (*this).empty_array_boilerplate_description = OptionalArrayBoilerplateDescriptionRef::new();
        (*this).empty_closure_feedback_cell_array = OptionalHeapObjectRef::new();
        (*this).empty_slow_element_dictionary = OptionalHeapObjectRef::new();
        (*this).empty_ordered_hash_map = OptionalHeapObjectRef::new();
        (*this).empty_ordered_hash_set = OptionalHeapObjectRef::new();
        (*this).empty_feedback_metadata = OptionalHeapObjectRef::new();
        (*this).empty_property_dictionary = OptionalHeapObjectRef::new();
        (*this).empty_ordered_property_dictionary = OptionalHeapObjectRef::new();
        (*this).empty_swiss_property_dictionary = OptionalHeapObjectRef::new();
        (*this).noop_named_interceptor_info = OptionalHeapObjectRef::new();
        (*this).noop_indexed_interceptor_info = OptionalHeapObjectRef::new();
        (*this).empty_array_list = OptionalHeapObjectRef::new();
        (*this).empty_weak_fixed_array = OptionalHeapObjectRef::new();
        (*this).nan_value = OptionalHeapNumberRef::new();
        (*this).undefined_nan_value = OptionalHeapNumberRef::new();
        (*this).hole_nan_value = OptionalHeapNumberRef::new();
        (*this).infinity_value = OptionalHeapNumberRef::new();
        (*this).minus_zero_value = OptionalHeapNumberRef::new();
        (*this).minus_infinity_value = OptionalHeapNumberRef::new();
        (*this).max_safe_integer = OptionalHeapNumberRef::new();
        (*this).max_uint_32 = OptionalHeapNumberRef::new();
        (*this).smi_min_value = OptionalHeapNumberRef::new();
        (*this).smi_max_value_plus_one = OptionalHeapNumberRef::new();
        (*this).self_reference_marker = OptionalHeapObjectRef::new();
        (*this).basic_block_counters_marker = OptionalHeapObjectRef::new();
        (*this).global_this_binding_scope_info = OptionalScopeInfoRef::new();
        (*this).empty_function_scope_info = OptionalScopeInfoRef::new();
        (*this).native_scope_info = OptionalScopeInfoRef::new();
        (*this).shadow_realm_scope_info = OptionalScopeInfoRef::new();
        (*this).empty_symbol_table = OptionalHeapObjectRef::new();
        (*this).undefined_context_cell = OptionalContextCellRef::new();
        (*this).hash_seed = OptionalHeapObjectRef::new();
        (*this).preallocated_number_string_table = OptionalFixedArrayRef::new();
        (*this).wasm_null = OptionalHeapObjectRef::new();
        (*this).enumerable_string = OptionalInternalizedStringRef::new();
        (*this).configurable_string = OptionalInternalizedStringRef::new();
        (*this).value_string = OptionalInternalizedStringRef::new();
        (*this).writable_string = OptionalInternalizedStringRef::new();
        (*this).adopt_text_string = OptionalInternalizedStringRef::new();
        (*this).approximately_sign_string = OptionalInternalizedStringRef::new();
        (*this).base_name_string = OptionalInternalizedStringRef::new();
        (*this).accounting_string = OptionalInternalizedStringRef::new();
        (*this).break_type_string = OptionalInternalizedStringRef::new();
        (*this).calendars_string = OptionalInternalizedStringRef::new();
        (*this).cardinal_string = OptionalInternalizedStringRef::new();
        (*this).case_first_string = OptionalInternalizedStringRef::new();
        (*this).ceil_string = OptionalInternalizedStringRef::new();
        (*this).compare_string = OptionalInternalizedStringRef::new();
        (*this).collation_string = OptionalInternalizedStringRef::new();
        (*this).collations_string = OptionalInternalizedStringRef::new();
        (*this).compact_string = OptionalInternalizedStringRef::new();
        (*this).compact_display_string = OptionalInternalizedStringRef::new();
        (*this).currency_string = OptionalInternalizedStringRef::new();
        (*this).currency_display_string = OptionalInternalizedStringRef::new();
        (*this).currency_sign_string = OptionalInternalizedStringRef::new();
        (*this).date_style_string = OptionalInternalizedStringRef::new();
        (*this).date_time_field_string = OptionalInternalizedStringRef::new();
        (*this).day_period_string = OptionalInternalizedStringRef::new();
        (*this).days_display_string = OptionalInternalizedStringRef::new();
        (*this).decimal_string = OptionalInternalizedStringRef::new();
        (*this).dialect_string = OptionalInternalizedStringRef::new();
        (*this).digital_string = OptionalInternalizedStringRef::new();
        (*this).end_range_string = OptionalInternalizedStringRef::new();
        (*this).engineering_string = OptionalInternalizedStringRef::new();
        (*this).except_zero_string = OptionalInternalizedStringRef::new();
        (*this).expand_string = OptionalInternalizedStringRef::new();
        (*this).exponent_integer_string = OptionalInternalizedStringRef::new();
        (*this).exponent_minus_sign_string = OptionalInternalizedStringRef::new();
        (*this).exponent_separator_string = OptionalInternalizedStringRef::new();
        (*this).fallback_string = OptionalInternalizedStringRef::new();
        (*this).first_string = OptionalInternalizedStringRef::new();
        (*this).first_day_string = OptionalInternalizedStringRef::new();
        (*this).first_day_of_week_string = OptionalInternalizedStringRef::new();
        (*this).floor_string = OptionalInternalizedStringRef::new();
        (*this).format_string = OptionalInternalizedStringRef::new();
        (*this).format_matcher_string = OptionalInternalizedStringRef::new();
        (*this).fraction_string = OptionalInternalizedStringRef::new();
        (*this).fractional_digits_string = OptionalInternalizedStringRef::new();
        (*this).fractional_second_string = OptionalInternalizedStringRef::new();
        (*this).full_string = OptionalInternalizedStringRef::new();
        (*this).granularity_string = OptionalInternalizedStringRef::new();
        (*this).grapheme_string = OptionalInternalizedStringRef::new();
        (*this).group_string = OptionalInternalizedStringRef::new();
        (*this).h11_string = OptionalInternalizedStringRef::new();
        (*this).h12_string = OptionalInternalizedStringRef::new();
        (*this).h23_string = OptionalInternalizedStringRef::new();
        (*this).h24_string = OptionalInternalizedStringRef::new();
        (*this).half_ceil_string = OptionalInternalizedStringRef::new();
        (*this).half_even_string = OptionalInternalizedStringRef::new();
        (*this).half_expand_string = OptionalInternalizedStringRef::new();
        (*this).half_floor_string = OptionalInternalizedStringRef::new();
        (*this).half_trunc_string = OptionalInternalizedStringRef::new();
        (*this).hour12_string = OptionalInternalizedStringRef::new();
        (*this).hour_cycle_string = OptionalInternalizedStringRef::new();
        (*this).hour_cycles_string = OptionalInternalizedStringRef::new();
        (*this).hours_display_string = OptionalInternalizedStringRef::new();
        (*this).ideo_string = OptionalInternalizedStringRef::new();
        (*this).ignore_punctuation_string = OptionalInternalizedStringRef::new();
        (*this).invalid_date_string = OptionalInternalizedStringRef::new();
        (*this).integer_string = OptionalInternalizedStringRef::new();
        (*this).is_word_like_string = OptionalInternalizedStringRef::new();
        (*this).kana_string = OptionalInternalizedStringRef::new();
        (*this).language_string = OptionalInternalizedStringRef::new();
        (*this).language_display_string = OptionalInternalizedStringRef::new();
        (*this).less_precision_string = OptionalInternalizedStringRef::new();
        (*this).letter_string = OptionalInternalizedStringRef::new();
        (*this).list_string = OptionalInternalizedStringRef::new();
        (*this).literal_string = OptionalInternalizedStringRef::new();
        (*this).locale_string = OptionalInternalizedStringRef::new();
        (*this).locale_matcher_string = OptionalInternalizedStringRef::new();
        (*this).loose_string = OptionalInternalizedStringRef::new();
        (*this).lower_string = OptionalInternalizedStringRef::new();
        (*this).ltr_string = OptionalInternalizedStringRef::new();
        (*this).maximum_fraction_digits_string = OptionalInternalizedStringRef::new();
        (*this).maximum_significant_digits_string = OptionalInternalizedStringRef::new();
        (*this).microseconds_display_string = OptionalInternalizedStringRef::new();
        (*this).milliseconds_display_string = OptionalInternalizedStringRef::new();
        (*this).min2_string = OptionalInternalizedStringRef::new();
        (*this).minimal_days_string = OptionalInternalizedStringRef::new();
        (*this).minimum_fraction_digits_string = OptionalInternalizedStringRef::new();
        (*this).minimum_integer_digits_string = OptionalInternalizedStringRef::new();
        (*this).minimum_significant_digits_string = OptionalInternalizedStringRef::new();
        (*this).minus_0 = OptionalInternalizedStringRef::new();
        (*this).minus_sign_string = OptionalInternalizedStringRef::new();
        (*this).minutes_display_string = OptionalInternalizedStringRef::new();
        (*this).months_display_string = OptionalInternalizedStringRef::new();
        (*this).more_precision_string = OptionalInternalizedStringRef::new();
        (*this).nan_string = OptionalInternalizedStringRef::new();
        (*this).nanoseconds_display_string = OptionalInternalizedStringRef::new();
        (*this).narrow_symbol_string = OptionalInternalizedStringRef::new();
        (*this).negative_string = OptionalInternalizedStringRef::new();
        (*this).never_string = OptionalInternalizedStringRef::new();
        (*this).none_string = OptionalInternalizedStringRef::new();
        (*this).notation_string = OptionalInternalizedStringRef::new();
        (*this).normal_string = OptionalInternalizedStringRef::new();
        (*this).numbering_system_string = OptionalInternalizedStringRef::new();
        (*this).numbering_systems_string = OptionalInternalizedStringRef::new();
        (*this).numeric_string = OptionalInternalizedStringRef::new();
        (*this).ordinal_string = OptionalInternalizedStringRef::new();
        (*this).percent_sign_string = OptionalInternalizedStringRef::new();
        (*this).plus_sign_string = OptionalInternalizedStringRef::new();
        (*this).quarter_string = OptionalInternalizedStringRef::new();
        (*this).region_string = OptionalInternalizedStringRef::new();
        (*this).related_year_string = OptionalInternalizedStringRef::new();
        (*this).rounding_priority_string = OptionalInternalizedStringRef::new();
        (*this).rtl_string = OptionalInternalizedStringRef::new();
        (*this).scientific_string = OptionalInternalizedStringRef::new();
        (*this).seconds_display_string = OptionalInternalizedStringRef::new();
        (*this).segment_string = OptionalInternalizedStringRef::new();
        (*this).segment_iterator_string = OptionalInternalizedStringRef::new();
        (*this).segments_string = OptionalInternalizedStringRef::new();
        (*this).sensitivity_string = OptionalInternalizedStringRef::new();
        (*this).sep_string = OptionalInternalizedStringRef::new();
        (*this).shared_string = OptionalInternalizedStringRef::new();
        (*this).sign_display_string = OptionalInternalizedStringRef::new();
        (*this).standard_string = OptionalInternalizedStringRef::new();
        (*this).start_range_string = OptionalInternalizedStringRef::new();
        (*this).strict_string = OptionalInternalizedStringRef::new();
        (*this).strip_if_integer_string = OptionalInternalizedStringRef::new();
        (*this).style_string = OptionalInternalizedStringRef::new();
        (*this).term_string = OptionalInternalizedStringRef::new();
        (*this).text_info_string = OptionalInternalizedStringRef::new();
        (*this).time_style_string = OptionalInternalizedStringRef::new();
        (*this).time_zones_string = OptionalInternalizedStringRef::new();
        (*this).trailing_zero_display_string = OptionalInternalizedStringRef::new();
        (*this).trunc_string = OptionalInternalizedStringRef::new();
        (*this).two_digit_string = OptionalInternalizedStringRef::new();
        (*this).type_string = OptionalInternalizedStringRef::new();
        (*this).unknown_string = OptionalInternalizedStringRef::new();
        (*this).upper_string = OptionalInternalizedStringRef::new();
        (*this).usage_string = OptionalInternalizedStringRef::new();
        (*this).use_grouping_string = OptionalInternalizedStringRef::new();
        (*this).unit_display_string = OptionalInternalizedStringRef::new();
        (*this).variants_string = OptionalInternalizedStringRef::new();
        (*this).weekday_string = OptionalInternalizedStringRef::new();
        (*this).weekend_string = OptionalInternalizedStringRef::new();
        (*this).weeks_display_string = OptionalInternalizedStringRef::new();
        (*this).week_info_string = OptionalInternalizedStringRef::new();
        (*this).year_name_string = OptionalInternalizedStringRef::new();
        (*this).years_display_string = OptionalInternalizedStringRef::new();
        (*this).ascii_nul_string = OptionalInternalizedStringRef::new();
        (*this).ascii_soh_string = OptionalInternalizedStringRef::new();
        (*this).ascii_stx_string = OptionalInternalizedStringRef::new();
        (*this).ascii_etx_string = OptionalInternalizedStringRef::new();
        (*this).ascii_eot_string = OptionalInternalizedStringRef::new();
        (*this).ascii_enq_string = OptionalInternalizedStringRef::new();
        (*this).ascii_ack_string = OptionalInternalizedStringRef::new();
        (*this).ascii_bel_string = OptionalInternalizedStringRef::new();
        (*this).ascii_bs_string = OptionalInternalizedStringRef::new();
        (*this).ascii_ht_string = OptionalInternalizedStringRef::new();
        (*this).ascii_lf_string = OptionalInternalizedStringRef::new();
        (*this).ascii_vt_string = OptionalInternalizedStringRef::new();
        (*this).ascii_ff_string = OptionalInternalizedStringRef::new();
        (*this).ascii_cr_string = OptionalInternalizedStringRef::new();
        (*this).ascii_so_string = OptionalInternalizedStringRef::new();
        (*this).ascii_si_string = OptionalInternalizedStringRef::new();
        (*this).ascii_dle_string = OptionalInternalizedStringRef::new();
        (*this).ascii_dc1_string = OptionalInternalizedStringRef::new();
        (*this).ascii_dc2_string = OptionalInternalizedStringRef::new();
        (*this).ascii_dc3_string = OptionalInternalizedStringRef::new();
        (*this).ascii_dc4_string = OptionalInternalizedStringRef::new();
        (*this).ascii_nak_string = OptionalInternalizedStringRef::new();
        (*this).ascii_syn_string = OptionalInternalizedStringRef::new();
        (*this).ascii_etb_string = OptionalInternalizedStringRef::new();
        (*this).ascii_can_string = OptionalInternalizedStringRef::new();
        (*this).ascii_em_string = OptionalInternalizedStringRef::new();
        (*this).ascii_sub_string = OptionalInternalizedStringRef::new();
        (*this).ascii_esc_string = OptionalInternalizedStringRef::new();
        (*this).ascii_fs_string = OptionalInternalizedStringRef::new();
        (*this).ascii_gs_string = OptionalInternalizedStringRef::new();
        (*this).ascii_rs_string = OptionalInternalizedStringRef::new();
        (*this).ascii_us_string = OptionalInternalizedStringRef::new();
        (*this).space_string = OptionalInternalizedStringRef::new();
        (*this).exclamation_mark_string = OptionalInternalizedStringRef::new();
        (*this).double_quotes_string = OptionalInternalizedStringRef::new();
        (*this).hash_string = OptionalInternalizedStringRef::new();
        (*this).dollar_string = OptionalInternalizedStringRef::new();
        (*this).percent_sign_string_ = OptionalInternalizedStringRef::new();
        (*this).ampersand_string = OptionalInternalizedStringRef::new();
        (*this).single_quote_string = OptionalInternalizedStringRef::new();
        (*this).open_parenthesis_string = OptionalInternalizedStringRef::new();
        (*this).close_parenthesis_string = OptionalInternalizedStringRef::new();
        (*this).asterisk_string = OptionalInternalizedStringRef::new();
        (*this).plus_string = OptionalInternalizedStringRef::new();
        (*this).comma_string = OptionalInternalizedStringRef::new();
        (*this).minus_string = OptionalInternalizedStringRef::new();
        (*this).dot_string = OptionalInternalizedStringRef::new();
        (*this).slash_string = OptionalInternalizedStringRef::new();
        (*this).zero_string = OptionalInternalizedStringRef::new();
        (*this).one_string = OptionalInternalizedStringRef::new();
        (*this).two_string = OptionalInternalizedStringRef::new();
        (*this).three_string = OptionalInternalizedStringRef::new();
        (*this).four_string = OptionalInternalizedStringRef::new();
        (*this).five_string = OptionalInternalizedStringRef::new();
        (*this).six_string = OptionalInternalizedStringRef::new();
        (*this).seven_string = OptionalInternalizedStringRef::new();
        (*this).eight_string = OptionalInternalizedStringRef::new();
        (*this).nine_string = OptionalInternalizedStringRef::new();
        (*this).colon_string = OptionalInternalizedStringRef::new();
        (*this).semicolon_string = OptionalInternalizedStringRef::new();
        (*this).less_than_string = OptionalInternalizedStringRef::new();
        (*this).equals_string = OptionalInternalizedStringRef::new();
        (*this).greater_than_string = OptionalInternalizedStringRef::new();
        (*this).question_mark_string = OptionalInternalizedStringRef::new();
        (*this).at_sign_string = OptionalInternalizedStringRef::new();
        (*this).a_string = OptionalInternalizedStringRef::new();
        (*this).b_string = OptionalInternalizedStringRef::new();
        (*this).c_string = OptionalInternalizedStringRef::new();
        (*this).d_string = OptionalInternalizedStringRef::new();
        (*this).e_string = OptionalInternalizedStringRef::new();
        (*this).f_string = OptionalInternalizedStringRef::new();
        (*this).g_string = OptionalInternalizedStringRef::new();
        (*this).h_string = OptionalInternalizedStringRef::new();
        (*this).i_string = OptionalInternalizedStringRef::new();
        (*this).j_string = OptionalInternalizedStringRef::new();
        (*this).k_string = OptionalInternalizedStringRef::new();
        (*this).l_string = OptionalInternalizedStringRef::new();
        (*this).m_string = OptionalInternalizedStringRef::new();
        (*this).n_string = OptionalInternalizedStringRef::new();
        (*this).o_string = OptionalInternalizedStringRef::new();
        (*this).p_string = OptionalInternalizedStringRef::new();
        (*this).q_string = OptionalInternalizedStringRef::new();
        (*this).r_string = OptionalInternalizedStringRef::new();
        (*this).s_string = OptionalInternalizedStringRef::new();
        (*this).t_string = OptionalInternalizedStringRef::new();
        (*this).u_string = OptionalInternalizedStringRef::new();
        (*this).v_string = OptionalInternalizedStringRef::new();
        (*this).w_string = OptionalInternalizedStringRef::new();
        (*this).x_string = OptionalInternalizedStringRef::new();
        (*this).y_string = OptionalInternalizedStringRef::new();
        (*this).z_string = OptionalInternalizedStringRef::new();
        (*this).open_bracket_string = OptionalInternalizedStringRef::new();
        (*this).backslash_string = OptionalInternalizedStringRef::new();
        (*this).close_bracket_string = OptionalInternalizedStringRef::new();
        (*this).caret_string = OptionalInternalizedStringRef::new();
        (*this).underscore_string = OptionalInternalizedStringRef::new();
        (*this).backtick_string = OptionalInternalizedStringRef::new();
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
        (*this).open_brace_string = OptionalInternalizedStringRef::new();
        (*this).pipe_string = OptionalInternalizedStringRef::new();
        (*this).close_brace_string = OptionalInternalizedStringRef::new();
        (*this).tilde_string = OptionalInternalizedStringRef::new();
        (*this).ascii_del_string = OptionalInternalizedStringRef::new();
        (*this).latin1_80_string = OptionalInternalizedStringRef::new();
        (*this).latin1_81_string = OptionalInternalizedStringRef::new();
        (*this).latin1_82_string = OptionalInternalizedStringRef::new();
        (*this).latin1_83_string = OptionalInternalizedStringRef::new();
        (*this).latin1_84_string = OptionalInternalizedStringRef::new();
        (*this).latin1_85_string = OptionalInternalizedStringRef::new();
        (*this).latin1_86_string = OptionalInternalizedStringRef::new();
        (*this).latin1_87_string = OptionalInternalizedStringRef::new();
        (*this).latin1_88_string = OptionalInternalizedStringRef::new();
        (*this).latin1_89_string = OptionalInternalizedStringRef::new();
        (*this).latin1_8a_string = OptionalInternalizedStringRef::new();
        (*this).latin1_8b_string = OptionalInternalizedStringRef::new();
        (*this).latin1_8c_string = OptionalInternalizedStringRef::new();
        (*this).latin1_8d_string = OptionalInternalizedStringRef::new();
        (*this).latin1_8e_string = OptionalInternalizedStringRef::new();
        (*this).latin1_8f_string = OptionalInternalizedStringRef::new();
        (*this).latin1_90_string = OptionalInternalizedStringRef::new();
        (*this).latin1_91_string = OptionalInternalizedStringRef::new();
        (*this).latin1_92_string = OptionalInternalizedStringRef::new();
        (*this).latin1_93_string = OptionalInternalizedStringRef::new();
        (*this).latin1_94_string = OptionalInternalizedStringRef::new();
        (*this).latin1_95_string = OptionalInternalizedStringRef::new();
        (*this).latin1_96_string = OptionalInternalizedStringRef::new();
        (*this).latin1_97_string = OptionalInternalizedStringRef::new();
        (*this).latin1_98_string = OptionalInternalizedStringRef::new();
        (*this).latin1_99_string = OptionalInternalizedStringRef::new();
        (*this).latin1_9a_string = OptionalInternalizedStringRef::new();
        (*this).latin1_9b_string = OptionalInternalizedStringRef::new();
        (*this).latin1_9c_string = OptionalInternalizedStringRef::new();
        (*this).latin1_9d_string = OptionalInternalizedStringRef::new();
        (*this).latin1_9e_string = OptionalInternalizedStringRef::new();
        (*this).latin1_9f_string = OptionalInternalizedStringRef::new();
        (*this).latin1_a0_string = OptionalInternalizedStringRef::new();
        (*this).latin1_a1_string = OptionalInternalizedStringRef::new();
        (*this).latin1_a2_string = OptionalInternalizedStringRef::new();
        (*this).latin1_a3_string = OptionalInternalizedStringRef::new();
        (*this).latin1_a4_string = OptionalInternalizedStringRef::new();
        (*this).latin1_a5_string = OptionalInternalizedStringRef::new();
        (*this).latin1_a6_string = OptionalInternalizedStringRef::new();
        (*this).latin1_a7_string = OptionalInternalizedStringRef::new();
        (*this).latin1_a8_string = OptionalInternalizedStringRef::new();
        (*this).latin1_a9_string = OptionalInternalizedStringRef::new();
        (*this).latin1_aa_string = OptionalInternalizedStringRef::new();
        (*this).latin1_ab_string = OptionalInternalizedStringRef::new();
        (*this).latin1_ac_string = OptionalInternalizedStringRef::new();
        (*this).latin1_ad_string = OptionalInternalizedStringRef::new();
        (*this).latin1_ae_string = OptionalInternalizedStringRef::new();
        (*this).latin1_af_string = OptionalInternalizedStringRef::new();
        (*this).latin1_b0_string = OptionalInternalizedStringRef::new();
        (*this).latin1_b1_string = OptionalInternalizedStringRef::new();
        (*this).latin1_b2_string = OptionalInternalizedStringRef::new();
        (*this).latin1_b3_string = OptionalInternalizedStringRef::new();
        (*this).latin1_b4_string = OptionalInternalizedStringRef::new();
        (*this).latin1_b5_string = OptionalInternalizedStringRef::new();
        (*this).latin1_b6_string = OptionalInternalizedStringRef::new();
        (*this).latin1_b7_string = OptionalInternalizedStringRef::new();
        (*this).latin1_b8_string = OptionalInternalizedStringRef::new();
        (*this).latin1_b9_string = OptionalInternalizedStringRef::new();
        (*this).latin1_ba_string = OptionalInternalizedStringRef::new();
        (*this).latin1_bb_string = OptionalInternalizedStringRef::new();
        (*this).latin1_bc_string = OptionalInternalizedStringRef::new();
        (*this).latin1_bd_string = OptionalInternalizedStringRef::new();
        (*this).latin1_be_string = OptionalInternalizedStringRef::new();
        (*this).latin1_bf_string = OptionalInternalizedStringRef::new();
        (*this).latin1_c0_string = OptionalInternalizedStringRef::new();
        (*this).latin1_c1_string = OptionalInternalizedStringRef::new();
        (*this).latin1_c2_string = OptionalInternalizedStringRef::new();
        (*this).latin1_c3_string = OptionalInternalizedStringRef::new();
        (*this).latin1_c4_string = OptionalInternalizedStringRef::new();
        (*this).latin1_c5_string = OptionalInternalizedStringRef::new();
        (*this).latin1_c6_string = OptionalInternalizedStringRef::new();
        (*this).latin1_c7_string = OptionalInternalizedStringRef::new();
        (*this).latin1_c8_string = OptionalInternalizedStringRef::new();
        (*this).latin1_c9_string = OptionalInternalizedStringRef::new();
        (*this).latin1_ca_string = OptionalInternalizedStringRef::new();
        (*this).latin1_cb_string = OptionalInternalizedStringRef::new();
        (*this).latin1_cc_string = OptionalInternalizedStringRef::new();
        (*this).latin1_cd_string = OptionalInternalizedStringRef::new();
        (*this).latin1_ce_string = OptionalInternalizedStringRef::new();
        (*this).latin1_cf_string = OptionalInternalizedStringRef::new();
        (*this).latin1_d0_string = OptionalInternalizedStringRef::new();
        (*this).latin1_d1_string = OptionalInternalizedStringRef::new();
        (*this).latin1_d2_string = OptionalInternalizedStringRef::new();
        (*this).latin1_d3_string = OptionalInternalizedStringRef::new();
        (*this).latin1_d4_string = OptionalInternalizedStringRef::new();
        (*this).latin1_d5_string = OptionalInternalizedStringRef::new();
        (*this).latin1_d6_string = OptionalInternalizedStringRef::new();
        (*this).latin1_d7_string = OptionalInternalizedStringRef::new();
        (*this).latin1_d8_string = OptionalInternalizedStringRef::new();
        (*this).latin1_d9_string = OptionalInternalizedStringRef::new();
        (*this).latin1_da_string = OptionalInternalizedStringRef::new();
        (*this).latin1_db_string = OptionalInternalizedStringRef::new();
        (*this).latin1_dc_string = OptionalInternalizedStringRef::new();
        (*this).latin1_dd_string = OptionalInternalizedStringRef::new();
        (*this).latin1_de_string = OptionalInternalizedStringRef::new();
        (*this).latin1_df_string = OptionalInternalizedStringRef::new();
        (*this).latin1_e0_string = OptionalInternalizedStringRef::new();
        (*this).latin1_e1_string = OptionalInternalizedStringRef::new();
        (*this).latin1_e2_string = OptionalInternalizedStringRef::new();
        (*this).latin1_e3_string = OptionalInternalizedStringRef::new();
        (*this).latin1_e4_string = OptionalInternalizedStringRef::new();
        (*this).latin1_e5_string = OptionalInternalizedStringRef::new();
        (*this).latin1_e6_string = OptionalInternalizedStringRef::new();
        (*this).latin1_e7_string = OptionalInternalizedStringRef::new();
        (*this).latin1_e8_string = OptionalInternalizedStringRef::new();
        (*this).latin1_e9_string = OptionalInternalizedStringRef::new();
        (*this).latin1_ea_string = OptionalInternalizedStringRef::new();
        (*this).latin1_eb_string = OptionalInternalizedStringRef::new();
        (*this).latin1_ec_string = OptionalInternalizedStringRef::new();
        (*this).latin1_ed_string = OptionalInternalizedStringRef::new();
        (*this).latin1_ee_string = OptionalInternalizedStringRef::new();
        (*this).latin1_ef_string = OptionalInternalizedStringRef::new();
        (*this).latin1_f0_string = OptionalInternalizedStringRef::new();
        (*this).latin1_f1_string = OptionalInternalizedStringRef::new();
        (*this).latin1_f2_string = OptionalInternalizedStringRef::new();
        (*this).latin1_f3_string = OptionalInternalizedStringRef::new();
        (*this).latin1_f4_string = OptionalInternalizedStringRef::new();
        (*this).latin1_f5_string = OptionalInternalizedStringRef::new();
        (*this).latin1_f6_string = OptionalInternalizedStringRef::new();
        (*this).latin1_f7_string = OptionalInternalizedStringRef::new();
        (*this).latin1_f8_string = OptionalInternalizedStringRef::new();
        (*this).latin1_f9_string = OptionalInternalizedStringRef::new();
        (*this).latin1_fa_string = OptionalInternalizedStringRef::new();
        (*this).latin1_fb_string = OptionalInternalizedStringRef::new();
        (*this).latin1_fc_string = OptionalInternalizedStringRef::new();
        (*this).latin1_fd_string = OptionalInternalizedStringRef::new();
        (*this).latin1_fe_string = OptionalInternalizedStringRef::new();
        (*this).latin1_ff_string = OptionalInternalizedStringRef::new();
        (*this).add_string = OptionalInternalizedStringRef::new();
        (*this).aggregate_error_string = OptionalInternalizedStringRef::new();
        (*this).alphabet_string = OptionalInternalizedStringRef::new();
        (*this).always_string = OptionalInternalizedStringRef::new();
        (*this).anonymous_string = OptionalInternalizedStringRef::new();
        (*this).apply_string = OptionalInternalizedStringRef::new();
        (*this).arguments_string = OptionalInternalizedStringRef::new();
        (*this).arguments_string_ = OptionalInternalizedStringRef::new();
        (*this).arguments_to_string = OptionalInternalizedStringRef::new();
        (*this).array_string = OptionalInternalizedStringRef::new();
        (*this).array_to_string = OptionalInternalizedStringRef::new();
        (*this).array_buffer_string = OptionalInternalizedStringRef::new();
        (*this).array_iterator_string = OptionalInternalizedStringRef::new();
        (*this).as_string = OptionalInternalizedStringRef::new();
        (*this).assert_string = OptionalInternalizedStringRef::new();
        (*this).async_string = OptionalInternalizedStringRef::new();
        (*this).auto_string = OptionalInternalizedStringRef::new();
        (*this).bigint64_array_string = OptionalInternalizedStringRef::new();
        (*this).bigint_string = OptionalInternalizedStringRef::new();
        (*this).bigint_string_ = OptionalInternalizedStringRef::new();
        (*this).big_uint64_array_string = OptionalInternalizedStringRef::new();
        (*this).bind_string = OptionalInternalizedStringRef::new();
        (*this).blank_string = OptionalInternalizedStringRef::new();
        (*this).boolean_string = OptionalInternalizedStringRef::new();
        (*this).boolean_string_ = OptionalInternalizedStringRef::new();
        (*this).boolean_to_string = OptionalInternalizedStringRef::new();
        (*this).bound__string = OptionalInternalizedStringRef::new();
        (*this).buffer_string = OptionalInternalizedStringRef::new();
        (*this).byte_length_string = OptionalInternalizedStringRef::new();
        (*this).byte_offset_string = OptionalInternalizedStringRef::new();
        (*this).calendar_string = OptionalInternalizedStringRef::new();
        (*this).calendar_id_string = OptionalInternalizedStringRef::new();
        (*this).calendar_name_string = OptionalInternalizedStringRef::new();
        (*this).callee_string = OptionalInternalizedStringRef::new();
        (*this).caller_string = OptionalInternalizedStringRef::new();
        (*this).cause_string = OptionalInternalizedStringRef::new();
        (*this).character_string = OptionalInternalizedStringRef::new();
        (*this).code_string = OptionalInternalizedStringRef::new();
        (*this).column_string = OptionalInternalizedStringRef::new();
        (*this).compile_error_string = OptionalInternalizedStringRef::new();
        (*this).computed_string = OptionalInternalizedStringRef::new();
        (*this).conjunction_string = OptionalInternalizedStringRef::new();
        (*this).console_string = OptionalInternalizedStringRef::new();
        (*this).constrain_string = OptionalInternalizedStringRef::new();
        (*this).construct_string = OptionalInternalizedStringRef::new();
        (*this).current_string = OptionalInternalizedStringRef::new();
        (*this).date_string = OptionalInternalizedStringRef::new();
        (*this).date_to_string = OptionalInternalizedStringRef::new();
        (*this).date_add_string = OptionalInternalizedStringRef::new();
        (*this).date_from_fields_string = OptionalInternalizedStringRef::new();
        (*this).date_until_string = OptionalInternalizedStringRef::new();
        (*this).day_string = OptionalInternalizedStringRef::new();
        (*this).day_of_week_string = OptionalInternalizedStringRef::new();
        (*this).day_of_year_string = OptionalInternalizedStringRef::new();
        (*this).days_string = OptionalInternalizedStringRef::new();
        (*this).days_in_month_string = OptionalInternalizedStringRef::new();
        (*this).days_in_week_string = OptionalInternalizedStringRef::new();
        (*this).days_in_year_string = OptionalInternalizedStringRef::new();
        (*this).default_string = OptionalInternalizedStringRef::new();
        (*this).defer_string = OptionalInternalizedStringRef::new();
        (*this).deferred_module_string = OptionalInternalizedStringRef::new();
        (*this).define_property_string = OptionalInternalizedStringRef::new();
        (*this).delete_property_string = OptionalInternalizedStringRef::new();
        (*this).detached_string = OptionalInternalizedStringRef::new();
        (*this).direction_string = OptionalInternalizedStringRef::new();
        (*this).disambiguation_string = OptionalInternalizedStringRef::new();
        (*this).disjunction_string = OptionalInternalizedStringRef::new();
        (*this).disposed_string = OptionalInternalizedStringRef::new();
        (*this).done_string = OptionalInternalizedStringRef::new();
        (*this).dot_brand_string = OptionalInternalizedStringRef::new();
        (*this).dot_catch_string = OptionalInternalizedStringRef::new();
        (*this).dot_default_string = OptionalInternalizedStringRef::new();
        (*this).dot_for_string = OptionalInternalizedStringRef::new();
        (*this).dot_generator_object_string = OptionalInternalizedStringRef::new();
        (*this).dot_home_object_string = OptionalInternalizedStringRef::new();
        (*this).dot_new_target_string = OptionalInternalizedStringRef::new();
        (*this).dot_repl_result_string = OptionalInternalizedStringRef::new();
        (*this).dot_result_string = OptionalInternalizedStringRef::new();
        (*this).dot_static_home_object_string = OptionalInternalizedStringRef::new();
        (*this).dot_switch_tag_string = OptionalInternalizedStringRef::new();
        (*this).dot_this_function_string = OptionalInternalizedStringRef::new();
        (*this).dot_all_string = OptionalInternalizedStringRef::new();
        (*this).element_string = OptionalInternalizedStringRef::new();
        (*this).epoch_milliseconds_string = OptionalInternalizedStringRef::new();
        (*this).epoch_nanoseconds_string = OptionalInternalizedStringRef::new();
        (*this).era_string = OptionalInternalizedStringRef::new();
        (*this).era_year_string = OptionalInternalizedStringRef::new();
        (*this).error_string = OptionalInternalizedStringRef::new();
        (*this).error_string_ = OptionalInternalizedStringRef::new();
        (*this).error_to_string = OptionalInternalizedStringRef::new();
        (*this).errors_string = OptionalInternalizedStringRef::new();
        (*this).eval_string = OptionalInternalizedStringRef::new();
        (*this).eval_error_string = OptionalInternalizedStringRef::new();
        (*this).exception_string = OptionalInternalizedStringRef::new();
        (*this).exec_string = OptionalInternalizedStringRef::new();
        (*this).false_string = OptionalInternalizedStringRef::new();
        (*this).fields_string = OptionalInternalizedStringRef::new();
        (*this).finalization_registry_string = OptionalInternalizedStringRef::new();
        (*this).flags_string = OptionalInternalizedStringRef::new();
        (*this).float16_array_string = OptionalInternalizedStringRef::new();
        (*this).float32_array_string = OptionalInternalizedStringRef::new();
        (*this).float64_array_string = OptionalInternalizedStringRef::new();
        (*this).fractional_second_digits_string = OptionalInternalizedStringRef::new();
        (*this).from_string = OptionalInternalizedStringRef::new();
        (*this).function_native_code_string = OptionalInternalizedStringRef::new();
        (*this).function_prototype_apply_string = OptionalInternalizedStringRef::new();
        (*this).function_prototype_call_string = OptionalInternalizedStringRef::new();
        (*this).function_string = OptionalInternalizedStringRef::new();
        (*this).function_string_ = OptionalInternalizedStringRef::new();
        (*this).function_to_string = OptionalInternalizedStringRef::new();
        (*this).generator_string = OptionalInternalizedStringRef::new();
        (*this).get_space_string = OptionalInternalizedStringRef::new();
        (*this).get_string = OptionalInternalizedStringRef::new();
        (*this).get_offset_nanoseconds_for_string = OptionalInternalizedStringRef::new();
        (*this).get_own_property_descriptor_string = OptionalInternalizedStringRef::new();
        (*this).get_possible_instants_for_string = OptionalInternalizedStringRef::new();
        (*this).get_prototype_of_string = OptionalInternalizedStringRef::new();
        (*this).get_time_zone_transition_string = OptionalInternalizedStringRef::new();
        (*this).global_string = OptionalInternalizedStringRef::new();
        (*this).global_this_string = OptionalInternalizedStringRef::new();
        (*this).groups_string = OptionalInternalizedStringRef::new();
        (*this).growable_string = OptionalInternalizedStringRef::new();
        (*this).has_string = OptionalInternalizedStringRef::new();
        (*this).has_indices_string = OptionalInternalizedStringRef::new();
        (*this).hour_string = OptionalInternalizedStringRef::new();
        (*this).hours_string = OptionalInternalizedStringRef::new();
        (*this).hours_in_day_string = OptionalInternalizedStringRef::new();
        (*this).id_string = OptionalInternalizedStringRef::new();
        (*this).ignore_case_string = OptionalInternalizedStringRef::new();
        (*this).illegal_access_string = OptionalInternalizedStringRef::new();
        (*this).illegal_argument_string = OptionalInternalizedStringRef::new();
        (*this).immutable_string = OptionalInternalizedStringRef::new();
        (*this).index_string = OptionalInternalizedStringRef::new();
        (*this).indices_string = OptionalInternalizedStringRef::new();
        (*this).infinity_string = OptionalInternalizedStringRef::new();
        (*this).infinity_string_ = OptionalInternalizedStringRef::new();
        (*this).in_leap_year_string = OptionalInternalizedStringRef::new();
        (*this).input_string = OptionalInternalizedStringRef::new();
        (*this).instance_members_initializer_string = OptionalInternalizedStringRef::new();
        (*this).int16_array_string = OptionalInternalizedStringRef::new();
        (*this).int32_array_string = OptionalInternalizedStringRef::new();
        (*this).int8_array_string = OptionalInternalizedStringRef::new();
        (*this).is_extensible_string = OptionalInternalizedStringRef::new();
        (*this).iso8601_string = OptionalInternalizedStringRef::new();
        (*this).iso_day_string = OptionalInternalizedStringRef::new();
        (*this).iso_hour_string = OptionalInternalizedStringRef::new();
        (*this).iso_microsecond_string = OptionalInternalizedStringRef::new();
        (*this).iso_millisecond_string = OptionalInternalizedStringRef::new();
        (*this).iso_minute_string = OptionalInternalizedStringRef::new();
        (*this).iso_month_string = OptionalInternalizedStringRef::new();
        (*this).iso_nanosecond_string = OptionalInternalizedStringRef::new();
        (*this).iso_second_string = OptionalInternalizedStringRef::new();
        (*this).iso_year_string = OptionalInternalizedStringRef::new();
        (*this).iterator_string = OptionalInternalizedStringRef::new();
        (*this).js_memory_estimate_string = OptionalInternalizedStringRef::new();
        (*this).js_memory_range_string = OptionalInternalizedStringRef::new();
        (*this).keys_string = OptionalInternalizedStringRef::new();
        (*this).largest_unit_string = OptionalInternalizedStringRef::new();
        (*this).last_chunk_handling_string = OptionalInternalizedStringRef::new();
        (*this).last_index_string = OptionalInternalizedStringRef::new();
        (*this).let_string = OptionalInternalizedStringRef::new();
        (*this).line_string = OptionalInternalizedStringRef::new();
        (*this).linear_string = OptionalInternalizedStringRef::new();
        (*this).link_error_string = OptionalInternalizedStringRef::new();
        (*this).long_string = OptionalInternalizedStringRef::new();
        (*this).map_string = OptionalInternalizedStringRef::new();
        (*this).map_iterator_string = OptionalInternalizedStringRef::new();
        (*this).max_byte_length_string = OptionalInternalizedStringRef::new();
        (*this).medium_string = OptionalInternalizedStringRef::new();
        (*this).merge_fields_string = OptionalInternalizedStringRef::new();
        (*this).message_string = OptionalInternalizedStringRef::new();
        (*this).meta_string = OptionalInternalizedStringRef::new();
        (*this).microsecond_string = OptionalInternalizedStringRef::new();
        (*this).microseconds_string = OptionalInternalizedStringRef::new();
        (*this).millisecond_string = OptionalInternalizedStringRef::new();
        (*this).milliseconds_string = OptionalInternalizedStringRef::new();
        (*this).minus_infinity_string = OptionalInternalizedStringRef::new();
        (*this).minute_string = OptionalInternalizedStringRef::new();
        (*this).minutes_string = OptionalInternalizedStringRef::new();
        (*this).module_string = OptionalInternalizedStringRef::new();
        (*this).month_string = OptionalInternalizedStringRef::new();
        (*this).month_code_string = OptionalInternalizedStringRef::new();
        (*this).month_day_from_fields_string = OptionalInternalizedStringRef::new();
        (*this).months_string = OptionalInternalizedStringRef::new();
        (*this).months_in_year_string = OptionalInternalizedStringRef::new();
        (*this).multiline_string = OptionalInternalizedStringRef::new();
        (*this).nan_string_ = OptionalInternalizedStringRef::new();
        (*this).nanosecond_string = OptionalInternalizedStringRef::new();
        (*this).nanoseconds_string = OptionalInternalizedStringRef::new();
        (*this).narrow_string = OptionalInternalizedStringRef::new();
        (*this).native_string = OptionalInternalizedStringRef::new();
        (*this).nfc_string = OptionalInternalizedStringRef::new();
        (*this).nfd_string = OptionalInternalizedStringRef::new();
        (*this).nfkc_string = OptionalInternalizedStringRef::new();
        (*this).nfkd_string = OptionalInternalizedStringRef::new();
        (*this).not_equal_string = OptionalInternalizedStringRef::new();
        (*this).null_string = OptionalInternalizedStringRef::new();
        (*this).null_to_string = OptionalInternalizedStringRef::new();
        (*this).number_string = OptionalInternalizedStringRef::new();
        (*this).number_string_ = OptionalInternalizedStringRef::new();
        (*this).number_to_string = OptionalInternalizedStringRef::new();
        (*this).object_prototype_string = OptionalInternalizedStringRef::new();
        (*this).object_string = OptionalInternalizedStringRef::new();
        (*this).object_string_ = OptionalInternalizedStringRef::new();
        (*this).object_to_string = OptionalInternalizedStringRef::new();
        (*this).offset_string = OptionalInternalizedStringRef::new();
        (*this).offset_nanoseconds_string = OptionalInternalizedStringRef::new();
        (*this).ok_string = OptionalInternalizedStringRef::new();
        (*this).other_string = OptionalInternalizedStringRef::new();
        (*this).overflow_string = OptionalInternalizedStringRef::new();
        (*this).own_keys_string = OptionalInternalizedStringRef::new();
        (*this).percent_string = OptionalInternalizedStringRef::new();
        (*this).plain_date_string = OptionalInternalizedStringRef::new();
        (*this).plain_time_string = OptionalInternalizedStringRef::new();
        (*this).position_string = OptionalInternalizedStringRef::new();
        (*this).prevent_extensions_string = OptionalInternalizedStringRef::new();
        (*this).private_constructor_string = OptionalInternalizedStringRef::new();
        (*this).promise_string = OptionalInternalizedStringRef::new();
        (*this).promise_string_ = OptionalInternalizedStringRef::new();
        (*this).proto_string = OptionalInternalizedStringRef::new();
        (*this).proxy_string = OptionalInternalizedStringRef::new();
        (*this).proxy_string_ = OptionalInternalizedStringRef::new();
        (*this).query_colon_string = OptionalInternalizedStringRef::new();
        (*this).range_error_string = OptionalInternalizedStringRef::new();
        (*this).raw_json_string = OptionalInternalizedStringRef::new();
        (*this).raw_string = OptionalInternalizedStringRef::new();
        (*this).read_string = OptionalInternalizedStringRef::new();
        (*this).reference_error_string = OptionalInternalizedStringRef::new();
        (*this).reflect_get_string = OptionalInternalizedStringRef::new();
        (*this).reflect_has_string = OptionalInternalizedStringRef::new();
        (*this).regexp_string = OptionalInternalizedStringRef::new();
        (*this).regexp_to_string = OptionalInternalizedStringRef::new();
        (*this).reject_string = OptionalInternalizedStringRef::new();
        (*this).relative_to_string = OptionalInternalizedStringRef::new();
        (*this).resizable_string = OptionalInternalizedStringRef::new();
        (*this).resizable_array_buffer_string = OptionalInternalizedStringRef::new();
        (*this).return_string = OptionalInternalizedStringRef::new();
        (*this).revoke_string = OptionalInternalizedStringRef::new();
        (*this).rounding_increment_string = OptionalInternalizedStringRef::new();
        (*this).rounding_mode_string = OptionalInternalizedStringRef::new();
        (*this).runtime_error_string = OptionalInternalizedStringRef::new();
        (*this).script_string = OptionalInternalizedStringRef::new();
        (*this).script_string_ = OptionalInternalizedStringRef::new();
        (*this).second_string = OptionalInternalizedStringRef::new();
        (*this).seconds_string = OptionalInternalizedStringRef::new();
        (*this).sentence_string = OptionalInternalizedStringRef::new();
        (*this).set_space_string = OptionalInternalizedStringRef::new();
        (*this).set_string = OptionalInternalizedStringRef::new();
        (*this).set_string_ = OptionalInternalizedStringRef::new();
        (*this).set_iterator_string = OptionalInternalizedStringRef::new();
        (*this).set_prototype_of_string = OptionalInternalizedStringRef::new();
        (*this).shadow_realm_string = OptionalInternalizedStringRef::new();
        (*this).shared_array_buffer_string = OptionalInternalizedStringRef::new();
        (*this).short_string = OptionalInternalizedStringRef::new();
        (*this).sign_string = OptionalInternalizedStringRef::new();
        (*this).size_string = OptionalInternalizedStringRef::new();
        (*this).smallest_unit_string = OptionalInternalizedStringRef::new();
        (*this).source_string = OptionalInternalizedStringRef::new();
        (*this).source_text_string = OptionalInternalizedStringRef::new();
        (*this).stack_string = OptionalInternalizedStringRef::new();
        (*this).stack_trace_limit_string = OptionalInternalizedStringRef::new();
        (*this).static_initializer_string = OptionalInternalizedStringRef::new();
        (*this).sticky_string = OptionalInternalizedStringRef::new();
        (*this).string_string = OptionalInternalizedStringRef::new();
        (*this).string_string_ = OptionalInternalizedStringRef::new();
        (*this).string_to_string = OptionalInternalizedStringRef::new();
        (*this).suppressed_string = OptionalInternalizedStringRef::new();
        (*this).suppressed_error_string = OptionalInternalizedStringRef::new();
        (*this).suspend_error_string = OptionalInternalizedStringRef::new();
        (*this).symbol_iterator_string = OptionalInternalizedStringRef::new();
        (*this).symbol_match_all_string = OptionalInternalizedStringRef::new();
        (*this).symbol_replace_string = OptionalInternalizedStringRef::new();
        (*this).symbol_species_string = OptionalInternalizedStringRef::new();
        (*this).symbol_species_string_ = OptionalInternalizedStringRef::new();
        (*this).symbol_split_string = OptionalInternalizedStringRef::new();
        (*this).symbol_string = OptionalInternalizedStringRef::new();
        (*this).symbol_string_ = OptionalInternalizedStringRef::new();
        (*this).syntax_error_string = OptionalInternalizedStringRef::new();
        (*this).target_string = OptionalInternalizedStringRef::new();
        (*this).this_string = OptionalInternalizedStringRef::new();
        (*this).throw_string = OptionalInternalizedStringRef::new();
        (*this).timed_out_string = OptionalInternalizedStringRef::new();
        (*this).time_zone_string = OptionalInternalizedStringRef::new();
        (*this).time_zone_id_string = OptionalInternalizedStringRef::new();
        (*this).time_zone_name_string = OptionalInternalizedStringRef::new();
        (*this).to_json_string = OptionalInternalizedStringRef::new();
        (*this).to_string_string = OptionalInternalizedStringRef::new();
        (*this).total_string = OptionalInternalizedStringRef::new();
        (*this).true_string = OptionalInternalizedStringRef::new();
        (*this).typed_array_length_string = OptionalInternalizedStringRef::new();
        (*this).type_error_string = OptionalInternalizedStringRef::new();
        (*this).uint16_array_string = OptionalInternalizedStringRef::new();
        (*this).uint32_array_string = OptionalInternalizedStringRef::new();
        (*this).uint8_array_string = OptionalInternalizedStringRef::new();
        (*this).uint8_clamped_array_string = OptionalInternalizedStringRef::new();
        (*this).undefined_string = OptionalInternalizedStringRef::new();
        (*this).undefined_to_string = OptionalInternalizedStringRef::new();
        (*this).unicode_string = OptionalInternalizedStringRef::new();
        (*this).unicode_sets_string = OptionalInternalizedStringRef::new();
        (*this).unit_string = OptionalInternalizedStringRef::new();
        (*this).uri_error_string = OptionalInternalizedStringRef::new();
        (*this).utc_string = OptionalInternalizedStringRef::new();
        (*this).weak_map_string = OptionalInternalizedStringRef::new();
        (*this).weak_ref_string = OptionalInternalizedStringRef::new();
        (*this).weak_set_string = OptionalInternalizedStringRef::new();
        (*this).web_assembly_exception_string = OptionalInternalizedStringRef::new();
        (*this).web_assembly_module_string = OptionalInternalizedStringRef::new();
        (*this).week_string = OptionalInternalizedStringRef::new();
        (*this).week_of_year_string = OptionalInternalizedStringRef::new();
        (*this).weeks_string = OptionalInternalizedStringRef::new();
        (*this).with_string = OptionalInternalizedStringRef::new();
        (*this).word_string = OptionalInternalizedStringRef::new();
        (*this).written_string = OptionalInternalizedStringRef::new();
        (*this).year_string = OptionalInternalizedStringRef::new();
        (*this).year_month_from_fields_string = OptionalInternalizedStringRef::new();
        (*this).year_of_week_string = OptionalInternalizedStringRef::new();
        (*this).years_string = OptionalInternalizedStringRef::new();
        (*this).not_mapped_symbol = OptionalSymbolRef::new();
        (*this).uninitialized_symbol = OptionalSymbolRef::new();
        (*this).megamorphic_symbol = OptionalSymbolRef::new();
        (*this).elements_transition_symbol = OptionalSymbolRef::new();
        (*this).mega_dom_symbol = OptionalSymbolRef::new();
        (*this).array_buffer_wasm_memory_symbol = OptionalSymbolRef::new();
        (*this).call_site_info_symbol = OptionalSymbolRef::new();
        (*this).class_fields_symbol = OptionalSymbolRef::new();
        (*this).class_positions_symbol = OptionalSymbolRef::new();
        (*this).detached_symbol = OptionalSymbolRef::new();
        (*this).error_end_pos_symbol = OptionalSymbolRef::new();
        (*this).error_message_symbol = OptionalSymbolRef::new();
        (*this).error_script_symbol = OptionalSymbolRef::new();
        (*this).error_stack_symbol = OptionalSymbolRef::new();
        (*this).error_start_pos_symbol = OptionalSymbolRef::new();
        (*this).frozen_symbol = OptionalSymbolRef::new();
        (*this).interpreter_trampoline_symbol = OptionalSymbolRef::new();
        (*this).native_context_index_symbol = OptionalSymbolRef::new();
        (*this).nonextensible_symbol = OptionalSymbolRef::new();
        (*this).promise_debug_message_symbol = OptionalSymbolRef::new();
        (*this).promise_forwarding_handler_symbol = OptionalSymbolRef::new();
        (*this).promise_handled_by_symbol = OptionalSymbolRef::new();
        (*this).promise_awaited_by_symbol = OptionalSymbolRef::new();
        (*this).regexp_result_regexp_input_symbol = OptionalSymbolRef::new();
        (*this).regexp_result_regexp_last_index_symbol = OptionalSymbolRef::new();
        (*this).sealed_symbol = OptionalSymbolRef::new();
        (*this).template_literal_function_literal_id_symbol = OptionalSymbolRef::new();
        (*this).template_literal_slot_id_symbol = OptionalSymbolRef::new();
        (*this).wasm_cross_instance_call_symbol = OptionalSymbolRef::new();
        (*this).wasm_exception_tag_symbol = OptionalSymbolRef::new();
        (*this).wasm_exception_values_symbol = OptionalSymbolRef::new();
        (*this).wasm_uncatchable_symbol = OptionalSymbolRef::new();
        (*this).wasm_debug_proxy_cache_symbol = OptionalSymbolRef::new();
        (*this).wasm_debug_proxy_names_symbol = OptionalSymbolRef::new();
        (*this).async_iterator_symbol = OptionalSymbolRef::new();
        (*this).intl_fallback_symbol = OptionalSymbolRef::new();
        (*this).match_symbol = OptionalSymbolRef::new();
        (*this).search_symbol = OptionalSymbolRef::new();
        (*this).unscopables_symbol = OptionalSymbolRef::new();
        (*this).dispose_symbol = OptionalSymbolRef::new();
        (*this).async_dispose_symbol = OptionalSymbolRef::new();
        (*this).has_instance_symbol = OptionalSymbolRef::new();
        (*this).to_string_tag_symbol = OptionalSymbolRef::new();
        (*this).promise_fulfill_reaction_job_task_map = OptionalMapRef::new();
        (*this).promise_reject_reaction_job_task_map = OptionalMapRef::new();
        (*this).async_resume_task_map = OptionalMapRef::new();
        (*this).callable_task_map = OptionalMapRef::new();
        (*this).callback_task_map = OptionalMapRef::new();
        (*this).promise_resolve_thenable_job_task_map = OptionalMapRef::new();
        (*this).access_check_info_map = OptionalMapRef::new();
        (*this).accessor_pair_map = OptionalMapRef::new();
        (*this).aliased_arguments_entry_map = OptionalMapRef::new();
        (*this).array_boilerplate_description_map = OptionalMapRef::new();
        (*this).async_generator_request_map = OptionalMapRef::new();
        (*this).break_point_map = OptionalMapRef::new();
        (*this).break_point_info_map = OptionalMapRef::new();
        (*this).bytecode_wrapper_map = OptionalMapRef::new();
        (*this).call_site_info_map = OptionalMapRef::new();
        (*this).class_boilerplate_map = OptionalMapRef::new();
        (*this).class_positions_map = OptionalMapRef::new();
        (*this).code_wrapper_map = OptionalMapRef::new();
        (*this).debug_script_scope_info_map = OptionalMapRef::new();
        (*this).enum_cache_map = OptionalMapRef::new();
        (*this).error_stack_data_map = OptionalMapRef::new();
        (*this).for_in_enumerator_holder_map = OptionalMapRef::new();
        (*this).function_template_rare_data_map = OptionalMapRef::new();
        (*this).module_request_map = OptionalMapRef::new();
        (*this).promise_capability_map = OptionalMapRef::new();
        (*this).promise_reaction_map = OptionalMapRef::new();
        (*this).property_descriptor_object_map = OptionalMapRef::new();
        (*this).prototype_info_map = OptionalMapRef::new();
        (*this).prototype_shared_closure_info_map = OptionalMapRef::new();
        (*this).regexp_boilerplate_description_map = OptionalMapRef::new();
        (*this).regexp_data_wrapper_map = OptionalMapRef::new();
        (*this).script_map = OptionalMapRef::new();
        (*this).script_or_module_map = OptionalMapRef::new();
        (*this).module_info_entry_map = OptionalMapRef::new();
        (*this).stack_frame_info_map = OptionalMapRef::new();
        (*this).stack_trace_info_map = OptionalMapRef::new();
        (*this).template_object_description_map = OptionalMapRef::new();
        (*this).tuple2_map = OptionalMapRef::new();
        (*this).wasm_exception_tag_map = OptionalMapRef::new();
        (*this).allocation_site_map = OptionalMapRef::new();
        (*this).constructor_string = OptionalInternalizedStringRef::new();
        (*this).next_string = OptionalInternalizedStringRef::new();
        (*this).resolve_string = OptionalInternalizedStringRef::new();
        (*this).then_string = OptionalInternalizedStringRef::new();
        (*this).value_of_string = OptionalInternalizedStringRef::new();
        (*this).iterator_symbol = OptionalSymbolRef::new();
        (*this).match_all_symbol = OptionalSymbolRef::new();
        (*this).replace_symbol = OptionalSymbolRef::new();
        (*this).species_symbol = OptionalSymbolRef::new();
        (*this).split_symbol = OptionalSymbolRef::new();
        (*this).to_primitive_symbol = OptionalSymbolRef::new();
        (*this).is_concat_spreadable_symbol = OptionalSymbolRef::new();
        (*this).load_handler1_map = OptionalMapRef::new();
        (*this).load_handler2_map = OptionalMapRef::new();
        (*this).load_handler3_map = OptionalMapRef::new();
        (*this).load_handler4_map = OptionalMapRef::new();
        (*this).load_handler5_map = OptionalMapRef::new();
        (*this).store_handler0_map = OptionalMapRef::new();
        (*this).store_handler1_map = OptionalMapRef::new();
        (*this).store_handler2_map = OptionalMapRef::new();
        (*this).store_handler3_map = OptionalMapRef::new();
        (*this).external_map = OptionalMapRef::new();
        (*this).message_object_map = OptionalMapRef::new();
        (*this).cpp_heap_external_map = OptionalMapRef::new();
        (*this).cpp_gc_managed_base_map = OptionalMapRef::new();
        (*this).dependencies = ptr::null_mut();
        (*this).map_updater_mutex_depth = 0;
        (*this).boilerplate_migration_mutex_depth = 0;
        trace!(this, rt::literal(b"Constructing heap broker\0"));
    }

    pub unsafe fn destroy(this: *mut Self) {
        rt::dcheck!((*this).local_isolate.is_null());
        rt::dcheck!((*this).js_function_cache_worklist.is_null());
        ZoneUnorderedMap::destroy_2(&raw mut (*this).property_access_infos);
        ZoneUnorderedMap::destroy(&raw mut (*this).feedback);
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::destroy_2::<()>(&raw mut (*this).ph);
    }
}

rt::forward!(JSHeapBroker as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl JSHeapBroker {
    pub unsafe fn trace(ret: *mut string, this: *const Self) {
        rt::object!(oss = ostringstream::construct());
        print_str(
            ostream::shl_void(print_str(oss as *mut ostream, c"[".as_ptr()), this as *const rt::c_void),
            c"] ".as_ptr(),
        );
        let mut i: u32 = 0;
        while i < (*this).trace_indentation.wrapping_mul(2) {
            ostream::put(oss as *mut ostream, b' ' as i8);
            i += 1;
        }
        ostringstream::str(ret, oss);
    }

    /// Remember the local isolate and initialize its local heap with the
    /// persistent and canonical handles provided by {info}.
    pub unsafe fn attach_local_isolate(
        this: *mut Self,
        info: *mut OptimizedCompilationInfo,
        local_isolate: *mut LocalIsolate,
    ) {
        rt::dcheck!((*this).local_isolate.is_null());
        (*this).local_isolate = local_isolate;
        rt::dcheck!(!(*this).local_isolate.is_null());
        LocalHeap::attach_persistent_handles(
            LocalIsolate::heap_mut((*this).local_isolate),
            OptimizedCompilationInfo::detach_persistent_handles(info),
        );
    }

    /// Forget about the local isolate and pass the persistent and canonical
    /// handles provided back to {info}. {info} is responsible for disposing of
    /// them.
    pub unsafe fn detach_local_isolate(this: *mut Self, info: *mut OptimizedCompilationInfo) {
        // DCHECK_NULL(ph);
        rt::dcheck!(!(*this).local_isolate.is_null());
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = LocalHeap::detach_persistent_handles(LocalIsolate::heap_mut((*this).local_isolate)));
        (*this).local_isolate = ptr::null_mut();
        OptimizedCompilationInfo::set_persistent_handles(info, unique_ptr::new_move(&raw mut ph));
    }

    pub unsafe fn stop_serializing(this: *mut Self) {
        let _cmp = cmp_eq_impl_broker_mode((*this).mode, BrokerMode::Serializing);
        rt::check!(_cmp, v8_fatal, c"mode_ == kSerializing");
        trace!(this, rt::literal(b"Stopping serialization\0"));
        (*this).mode = BrokerMode::Serialized;
    }

    pub unsafe fn retire(this: *mut Self) {
        let _cmp = cmp_eq_impl_broker_mode((*this).mode, BrokerMode::Serialized);
        rt::check!(_cmp, v8_fatal, c"mode_ == kSerialized");
        trace!(this, rt::literal(b"Retiring\0"));
        (*this).mode = BrokerMode::Retired;
    }

    pub unsafe fn set_target_native_context_ref(this: *mut Self, native_context: DirectHandle<NativeContext>) {
        // DCHECK(!target_native_context.has_value());
        (*this).target_native_context =
            OptionalNativeContextRef::from_ref_native_context_ref(make_ref::<NativeContext, _, _>(
                this,
                native_context.deref(),
            ));
    }

    pub unsafe fn get_typed_array_string_tag(this: *mut Self, kind: ElementsKind) -> StringRef {
        rt::dcheck!(is_typed_array_or_rab_gsab_typed_array_elements_kind(kind));
        match kind {
            ElementsKind::UINT8_ELEMENTS => Self::uint8_array_string(this).base,
            ElementsKind::INT8_ELEMENTS => Self::int8_array_string(this).base,
            ElementsKind::UINT16_ELEMENTS => Self::uint16_array_string(this).base,
            ElementsKind::INT16_ELEMENTS => Self::int16_array_string(this).base,
            ElementsKind::UINT32_ELEMENTS => Self::uint32_array_string(this).base,
            ElementsKind::INT32_ELEMENTS => Self::int32_array_string(this).base,
            ElementsKind::BIGUINT64_ELEMENTS => Self::big_uint64_array_string(this).base,
            ElementsKind::BIGINT64_ELEMENTS => Self::bigint64_array_string(this).base,
            ElementsKind::UINT8_CLAMPED_ELEMENTS => Self::uint8_clamped_array_string(this).base,
            ElementsKind::FLOAT32_ELEMENTS => Self::float32_array_string(this).base,
            ElementsKind::FLOAT64_ELEMENTS => Self::float64_array_string(this).base,
            ElementsKind::FLOAT16_ELEMENTS => Self::float16_array_string(this).base,
            ElementsKind::RAB_GSAB_UINT8_ELEMENTS => Self::uint8_array_string(this).base,
            ElementsKind::RAB_GSAB_INT8_ELEMENTS => Self::int8_array_string(this).base,
            ElementsKind::RAB_GSAB_UINT16_ELEMENTS => Self::uint16_array_string(this).base,
            ElementsKind::RAB_GSAB_INT16_ELEMENTS => Self::int16_array_string(this).base,
            ElementsKind::RAB_GSAB_UINT32_ELEMENTS => Self::uint32_array_string(this).base,
            ElementsKind::RAB_GSAB_INT32_ELEMENTS => Self::int32_array_string(this).base,
            ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS => Self::big_uint64_array_string(this).base,
            ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS => Self::bigint64_array_string(this).base,
            ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS => Self::uint8_clamped_array_string(this).base,
            ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS => Self::float32_array_string(this).base,
            ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS => Self::float64_array_string(this).base,
            ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS => Self::float16_array_string(this).base,
            _ => unreachable!(),
        }
    }

    /// Never returns nullptr.
    pub unsafe fn get_or_create_data_object_2(
        this: *mut Self,
        object: Handle<Object>,
        flags: Flags<u32, u32, u32>,
    ) -> *mut ObjectData {
        let return_value = Self::try_get_or_create_data_object_2(this, object, flags::bitor(flags, CRASH_ON_ERROR));
        rt::dcheck!(!return_value.is_null());
        return_value
    }

    // DCHECK(PersistentHandlesScope::is_active(isolate()));
    pub unsafe fn allocate_persistent_handle(this: *mut Self, object: TaggedObject) -> *mut usize {
        Handle::<Object>::with_object_object(object, Self::isolate(this)).base.location()
    }

    pub unsafe fn stack_has_overflowed(this: *const Self) -> bool {
        rt::dcheck!(!(*this).local_isolate.is_null() || ThreadId::current().eq(Isolate::thread_id((*this).isolate)));
        if !(*this).local_isolate.is_null() {
            StackLimitCheck::has_overflowed_with_local_isolate((*this).local_isolate)
        } else {
            StackLimitCheck::new((*this).isolate).has_overflowed()
        }
    }

    /// If this returns false, the object is guaranteed to be fully initialized and
    /// thus safe to read from a memory safety perspective. The converse does not
    /// necessarily hold.
    pub unsafe fn object_may_be_uninitialized(this: *const Self, object: DirectHandle<Object>) -> bool {
        Self::object_may_be_uninitialized_tagged(this, object.deref_object())
    }

    pub unsafe fn object_may_be_uninitialized_tagged(this: *const Self, object: TaggedObject) -> bool {
        if !is_heap_object(object) {
            return false;
        }
        Self::object_may_be_uninitialized_heap_object(this, cast::<HeapObject, Object, _, _>(object))
    }

    pub unsafe fn object_may_be_uninitialized_heap_object(this: *const Self, object: TaggedHeapObject) -> bool {
        !Self::is_main_thread(this) && Heap::is_pending_allocation(Isolate::heap_mut(Self::isolate(this)), object)
    }

    pub unsafe fn init_a_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).a_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::a_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_access_check_info_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).access_check_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::access_check_info_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_accessor_info_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).accessor_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::accessor_info_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_accessor_pair_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).accessor_pair_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::accessor_pair_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_aggregate_error_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).aggregate_error_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::aggregate_error_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_aliased_arguments_entry_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).aliased_arguments_entry_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::aliased_arguments_entry_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_allocation_site_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).allocation_site_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::allocation_site_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_arguments_marker(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).arguments_marker =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::arguments_marker::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_arguments_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).arguments_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::arguments_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_array_boilerplate_description_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).array_boilerplate_description_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::array_boilerplate_description_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_array_buffer_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).array_buffer_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::array_buffer_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_array_iterator_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).array_iterator_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::array_iterator_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_array_list_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).array_list_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::array_list_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_array_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::array_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_async_generator_request_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).async_generator_request_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::async_generator_request_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_async_resume_task_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).async_resume_task_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::async_resume_task_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_atom_regexp_data_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).atom_regexp_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::atom_regexp_data_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_b_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).b_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::b_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_basic_block_counters_marker(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).basic_block_counters_marker =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::basic_block_counters_marker::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_bigint64_array_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).bigint64_array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::bigint64_array_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_bigint_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).bigint_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::bigint_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_bigint_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).bigint_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::bigint_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_big_uint64_array_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).big_uint64_array_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::big_uint64_array_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_boolean_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).boolean_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::boolean_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_boolean_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).boolean_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::boolean_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_break_point_info_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).break_point_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::break_point_info_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_break_point_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).break_point_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::break_point_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_byte_array_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).byte_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::byte_array_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_bytecode_array_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).bytecode_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::bytecode_array_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_bytecode_wrapper_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).bytecode_wrapper_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::bytecode_wrapper_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_c_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).c_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::c_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_call_site_info_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).call_site_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::call_site_info_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_callable_task_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).callable_task_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::callable_task_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_callback_task_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).callback_task_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::callback_task_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_cell_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).cell_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::cell_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_class_boilerplate_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).class_boilerplate_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::class_boilerplate_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_class_positions_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).class_positions_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::class_positions_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_closure_feedback_cell_array_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).closure_feedback_cell_array_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::closure_feedback_cell_array_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_code_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).code_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::code_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_code_wrapper_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).code_wrapper_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::code_wrapper_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_compile_error_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).compile_error_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::compile_error_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_cons_one_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).cons_one_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::cons_one_byte_string_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_cons_two_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).cons_two_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::cons_two_byte_string_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_context_cell_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).context_cell_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::context_cell_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_coverage_info_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).coverage_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::coverage_info_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_cpp_gc_managed_base_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).cpp_gc_managed_base_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::cpp_gc_managed_base_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_cpp_heap_external_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).cpp_heap_external_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::cpp_heap_external_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_d_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).d_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::d_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_date_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).date_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::date_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_debug_info_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).debug_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::debug_info_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_debug_script_scope_info_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).debug_script_scope_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::debug_script_scope_info_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_deferred_module_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).deferred_module_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::deferred_module_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_descriptor_array_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).descriptor_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::descriptor_array_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_dictionary_template_info_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).dictionary_template_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::dictionary_template_info_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_double_string_cache_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).double_string_cache_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::double_string_cache_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_e_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).e_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::e_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_embedder_data_array_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).embedder_data_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::embedder_data_array_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_empty_array_boilerplate_description(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_array_boilerplate_description =
            OptionalArrayBoilerplateDescriptionRef::from_ref_array_boilerplate_description_ref(
                make_ref_assume_memory_fence_handle(
                    this,
                    FactoryBase::empty_array_boilerplate_description::<Isolate>(
                        Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                    ),
                ),
            );
    }

    pub unsafe fn init_empty_array_list(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_array_list =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::empty_array_list::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_byte_array(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_byte_array =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::empty_byte_array::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_closure_feedback_cell_array(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_closure_feedback_cell_array =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::empty_closure_feedback_cell_array::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_descriptor_array(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_descriptor_array =
            OptionalDescriptorArrayRef::from_ref_descriptor_array_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::empty_descriptor_array::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_enum_cache(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_enum_cache =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::<Factory>::empty_enum_cache(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_feedback_metadata(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_feedback_metadata =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::empty_feedback_metadata::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_fixed_array(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_fixed_array =
            OptionalFixedArrayRef::from_ref_fixed_array_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::<Factory>::empty_fixed_array(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_function_scope_info(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_function_scope_info =
            OptionalScopeInfoRef::from_ref_scope_info_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::empty_function_scope_info::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_object_boilerplate_description(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_object_boilerplate_description =
            OptionalObjectBoilerplateDescriptionRef::from_ref_object_boilerplate_description_ref(
                make_ref_assume_memory_fence_handle(
                    this,
                    FactoryBase::empty_object_boilerplate_description::<Isolate>(
                        Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                    ),
                ),
            );
    }

    pub unsafe fn init_empty_ordered_hash_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_ordered_hash_map =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::empty_ordered_hash_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_ordered_hash_set(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_ordered_hash_set =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::empty_ordered_hash_set::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_ordered_property_dictionary(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_ordered_property_dictionary =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::empty_ordered_property_dictionary::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_property_array(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_property_array =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::empty_property_array::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_property_dictionary(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_property_dictionary =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::empty_property_dictionary::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_scope_info(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_scope_info = OptionalScopeInfoRef::from_ref_scope_info_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::empty_scope_info::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_empty_slow_element_dictionary(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_slow_element_dictionary =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::empty_slow_element_dictionary::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_swiss_property_dictionary(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_swiss_property_dictionary =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::empty_swiss_property_dictionary::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_symbol_table(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_symbol_table =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::empty_symbol_table::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_weak_array_list(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_weak_array_list =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::empty_weak_array_list::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_weak_fixed_array(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_weak_fixed_array =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::empty_weak_fixed_array::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_enum_cache_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).enum_cache_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::enum_cache_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_ephemeron_hash_table_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ephemeron_hash_table_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ephemeron_hash_table_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_error_stack_data_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).error_stack_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::error_stack_data_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_error_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).error_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::error_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_eval_error_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).eval_error_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::eval_error_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_exception(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).exception = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::exception::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_external_internalized_one_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).external_internalized_one_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::external_internalized_one_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_external_internalized_two_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).external_internalized_two_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::external_internalized_two_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_external_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).external_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::external_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_external_one_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).external_one_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::external_one_byte_string_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_external_two_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).external_two_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::external_two_byte_string_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_f_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).f_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::f_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_false_value(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).false_value = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::false_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_feedback_metadata_array_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).feedback_metadata_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::feedback_metadata_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_feedback_vector_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).feedback_vector_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::feedback_vector_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_finalization_registry_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).finalization_registry_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::finalization_registry_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_fixed_array_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).fixed_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::fixed_array_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_fixed_cow_array_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).fixed_cow_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::fixed_cow_array_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_fixed_double_array_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).fixed_double_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::fixed_double_array_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_float16_array_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).float16_array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::float16_array_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_float32_array_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).float32_array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::float32_array_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_float64_array_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).float64_array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::float64_array_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_for_in_enumerator_holder_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).for_in_enumerator_holder_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::for_in_enumerator_holder_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_foreign_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).foreign_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::foreign_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_free_space_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).free_space_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::free_space_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_function_template_info_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).function_template_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::function_template_info_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_function_template_rare_data_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).function_template_rare_data_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::function_template_rare_data_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_function_prototype_apply_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).function_prototype_apply_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::function_prototype_apply_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_function_prototype_call_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).function_prototype_call_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::function_prototype_call_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_function_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).function_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::function_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_g_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).g_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::g_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_generator_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).generator_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::generator_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_global_dictionary_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).global_dictionary_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::global_dictionary_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_global_property_cell_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).global_property_cell_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::global_property_cell_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_global_this_binding_scope_info(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).global_this_binding_scope_info =
            OptionalScopeInfoRef::from_ref_scope_info_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::global_this_binding_scope_info::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_h_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).h_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::h_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_hash_seed(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).hash_seed = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::hash_seed::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_hash_seed_wrapper_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).hash_seed_wrapper_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::hash_seed_wrapper_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_hash_table_hole_value(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).hash_table_hole_value =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::<Factory>::hash_table_hole_value(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_hash_table_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).hash_table_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::hash_table_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_heap_number_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).heap_number_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::heap_number_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_hole_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).hole_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::hole_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_hole_nan_value(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).hole_nan_value = OptionalHeapNumberRef::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::hole_nan_value::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_i_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).i_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::i_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_infinity_value(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).infinity_value = OptionalHeapNumberRef::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::infinity_value::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_infinity_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).infinity_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::infinity_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_instruction_stream_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).instruction_stream_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::instruction_stream_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_int16_array_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).int16_array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::int16_array_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_int32_array_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).int32_array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::int32_array_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_int8_array_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).int8_array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::int8_array_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_interceptor_info_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).interceptor_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::interceptor_info_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_internalized_one_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).internalized_one_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::internalized_one_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_internalized_two_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).internalized_two_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::internalized_two_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_interpreter_data_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).interpreter_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::interpreter_data_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_invalid_prototype_validity_cell(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).invalid_prototype_validity_cell =
            OptionalCellRef::from_ref_cell_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::invalid_prototype_validity_cell::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_invalid_date_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).invalid_date_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::invalid_date_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_ir_regexp_data_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ir_regexp_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ir_regexp_data_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_iterator_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).iterator_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::iterator_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_js_message_object_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).message_object_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::message_object_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_j_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).j_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::j_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_k_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).k_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::k_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_l_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).l_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::l_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_link_error_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).link_error_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::link_error_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_load_handler1_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).load_handler1_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::load_handler1_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_load_handler2_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).load_handler2_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::load_handler2_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_load_handler3_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).load_handler3_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::load_handler3_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_load_handler4_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).load_handler4_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::load_handler4_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_load_handler5_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).load_handler5_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::load_handler5_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_m_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).m_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::m_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_many_closures_cell(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).many_closures_cell =
            OptionalFeedbackCellRef::from_ref_feedback_cell_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::many_closures_cell::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_many_closures_cell_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).many_closures_cell_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::many_closures_cell_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_map_iterator_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).map_iterator_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::map_iterator_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_map_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).map_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::map_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_max_safe_integer(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).max_safe_integer =
            OptionalHeapNumberRef::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::max_safe_integer::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_max_uint32(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).max_uint_32 = OptionalHeapNumberRef::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::max_uint_32::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_mega_dom_handler_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).mega_dom_handler_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::mega_dom_handler_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_meta_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).meta_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::meta_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_minus_infinity_value(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).minus_infinity_value =
            OptionalHeapNumberRef::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::minus_infinity_value::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_minus_zero_value(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).minus_zero_value =
            OptionalHeapNumberRef::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::minus_zero_value::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_module_info_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).module_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::module_info_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_module_request_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).module_request_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::module_request_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_module_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).module_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::module_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_nfc_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).nfc_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::nfc_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_nfd_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).nfd_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::nfd_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_nfkc_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).nfkc_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::nfkc_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_nfkd_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).nfkd_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::nfkd_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_n_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).n_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::n_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_nan_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).nan_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::nan_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_name_dictionary_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).name_dictionary_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::name_dictionary_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_name_to_index_hash_table_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).name_to_index_hash_table_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::name_to_index_hash_table_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_nan_value(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).nan_value = OptionalHeapNumberRef::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::nan_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_native_scope_info(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).native_scope_info = OptionalScopeInfoRef::from_ref_scope_info_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::native_scope_info::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_no_closures_cell_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).no_closures_cell_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::no_closures_cell_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_no_op_indexed_interceptor_info(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).noop_indexed_interceptor_info =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::noop_indexed_interceptor_info::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_no_op_named_interceptor_info(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).noop_named_interceptor_info =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::noop_named_interceptor_info::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_null_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).null_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::null_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_null_value(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).null_value = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::null_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_number_dictionary_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).number_dictionary_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::number_dictionary_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_number_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).number_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::number_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_o_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).o_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::o_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_object_boilerplate_description_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).object_boilerplate_description_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::object_boilerplate_description_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_object_template_info_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).object_template_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::object_template_info_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_object_prototype_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).object_prototype_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::object_prototype_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_object_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).object_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::object_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_on_heap_basic_block_profiler_data_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).on_heap_basic_block_profiler_data_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::on_heap_basic_block_profiler_data_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_one_closure_cell_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).one_closure_cell_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::one_closure_cell_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_one_pointer_filler_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).one_pointer_filler_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::one_pointer_filler_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_optimized_out(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).optimized_out = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::optimized_out::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_ordered_hash_map_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ordered_hash_map_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ordered_hash_map_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_ordered_hash_set_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ordered_hash_set_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ordered_hash_set_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_ordered_name_dictionary_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ordered_name_dictionary_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ordered_name_dictionary_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_p_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).p_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::p_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_preallocated_number_string_table(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).preallocated_number_string_table =
            OptionalFixedArrayRef::from_ref_fixed_array_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::preallocated_number_string_table::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_preparse_data_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).preparse_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::preparse_data_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_promise_capability_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).promise_capability_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::promise_capability_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_promise_fulfill_reaction_job_task_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).promise_fulfill_reaction_job_task_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::promise_fulfill_reaction_job_task_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_promise_hole_value(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).promise_hole_value =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::promise_hole_value::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_promise_reaction_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).promise_reaction_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::promise_reaction_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_promise_reject_reaction_job_task_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).promise_reject_reaction_job_task_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::promise_reject_reaction_job_task_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_promise_resolve_thenable_job_task_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).promise_resolve_thenable_job_task_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::promise_resolve_thenable_job_task_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_promise_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).promise_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::promise_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_property_array_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).property_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::property_array_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_property_cell_hole_value(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).property_cell_hole_value =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::property_cell_hole_value::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_property_descriptor_object_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).property_descriptor_object_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::property_descriptor_object_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_protected_fixed_array_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).protected_fixed_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::protected_fixed_array_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_protected_weak_fixed_array_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).protected_weak_fixed_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::protected_weak_fixed_array_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_prototype_info_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).prototype_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::prototype_info_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_prototype_shared_closure_info_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).prototype_shared_closure_info_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::prototype_shared_closure_info_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_proxy_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).proxy_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::proxy_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_q_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).q_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::q_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_r_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).r_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::r_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_range_error_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).range_error_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::range_error_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_reference_error_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).reference_error_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::reference_error_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_reflect_get_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).reflect_get_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::reflect_get_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_reflect_has_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).reflect_has_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::reflect_has_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_regexp_boilerplate_description_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).regexp_boilerplate_description_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::regexp_boilerplate_description_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_regexp_data_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).regexp_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::regexp_data_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_regexp_data_wrapper_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).regexp_data_wrapper_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::regexp_data_wrapper_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_regexp_match_info_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).regexp_match_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::regexp_match_info_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_regexp_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).regexp_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::regexp_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_registered_symbol_table_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).registered_symbol_table_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::registered_symbol_table_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_resizable_array_buffer_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).resizable_array_buffer_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::resizable_array_buffer_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_runtime_error_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).runtime_error_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::runtime_error_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_s_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).s_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::s_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_scope_info_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).scope_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::scope_info_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_script_context_table_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).script_context_table_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::script_context_table_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_script_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).script_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::script_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_script_or_module_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).script_or_module_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::script_or_module_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_script_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).script_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::script_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_segment_iterator_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).segment_iterator_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::segment_iterator_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_segments_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).segments_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::segments_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_self_reference_marker(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).self_reference_marker =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::self_reference_marker::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_seq_one_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).seq_one_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::seq_one_byte_string_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_seq_two_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).seq_two_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::seq_two_byte_string_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_set_iterator_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).set_iterator_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::set_iterator_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_set_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).set_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::set_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_shadow_realm_scope_info(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).shadow_realm_scope_info =
            OptionalScopeInfoRef::from_ref_scope_info_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::shadow_realm_scope_info::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_shadow_realm_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).shadow_realm_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::shadow_realm_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_shared_array_buffer_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).shared_array_buffer_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::shared_array_buffer_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_shared_external_one_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).shared_external_one_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::shared_external_one_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_shared_external_two_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).shared_external_two_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::shared_external_two_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_shared_function_info_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).shared_function_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::shared_function_info_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_shared_function_info_wrapper_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).shared_function_info_wrapper_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::shared_function_info_wrapper_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_shared_seq_one_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).shared_seq_one_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::shared_seq_one_byte_string_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_shared_seq_two_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).shared_seq_two_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::shared_seq_two_byte_string_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_shared_uncached_external_one_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).shared_uncached_external_one_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::shared_uncached_external_one_byte_string_map::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_shared_uncached_external_two_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).shared_uncached_external_two_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::shared_uncached_external_two_byte_string_map::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_simple_name_dictionary_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).simple_name_dictionary_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::simple_name_dictionary_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_simple_number_dictionary_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).simple_number_dictionary_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::simple_number_dictionary_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_sliced_one_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).sliced_one_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::sliced_one_byte_string_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_sliced_two_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).sliced_two_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::sliced_two_byte_string_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_sloppy_arguments_elements_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).sloppy_arguments_elements_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::sloppy_arguments_elements_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_small_ordered_hash_map_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).small_ordered_hash_map_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::small_ordered_hash_map_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_small_ordered_hash_set_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).small_ordered_hash_set_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::small_ordered_hash_set_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_small_ordered_name_dictionary_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).small_ordered_name_dictionary_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::small_ordered_name_dictionary_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_smi_max_value_plus_one(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).smi_max_value_plus_one =
            OptionalHeapNumberRef::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::smi_max_value_plus_one::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_smi_min_value(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).smi_min_value = OptionalHeapNumberRef::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::smi_min_value::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_sort_state_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).sort_state_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::sort_state_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_source_text_module_info_entry_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).module_info_entry_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::module_info_entry_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_source_text_module_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).source_text_module_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::source_text_module_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_stack_frame_info_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).stack_frame_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::stack_frame_info_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_stack_trace_info_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).stack_trace_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::stack_trace_info_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_stale_register(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).stale_register = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::stale_register::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_store_handler0_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).store_handler0_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::store_handler0_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_store_handler1_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).store_handler1_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::store_handler1_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_store_handler2_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).store_handler2_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::store_handler2_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_store_handler3_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).store_handler3_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::store_handler3_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_string_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).string_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::string_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_suppressed_error_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).suppressed_error_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::suppressed_error_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_suspend_error_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).suspend_error_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::suspend_error_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_swiss_name_dictionary_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).swiss_name_dictionary_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::swiss_name_dictionary_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_symbol_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).symbol_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::symbol_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_symbol_iterator_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).symbol_iterator_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::symbol_iterator_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_symbol_match_all_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).symbol_match_all_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::symbol_match_all_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_symbol_replace_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).symbol_replace_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::symbol_replace_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_symbol_species_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).symbol_species_string_ =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::symbol_species_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_symbol_split_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).symbol_split_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::symbol_split_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_symbol_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).symbol_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::symbol_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_syntax_error_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).syntax_error_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::syntax_error_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_synthetic_module_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).synthetic_module_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::synthetic_module_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_t_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).t_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::t_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_tdz_hole_value(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).tdz_hole_value = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::tdz_hole_value::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_template_object_description_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).template_object_description_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::template_object_description_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_termination_exception(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).termination_exception =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::termination_exception::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_the_hole_value(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).the_hole_value = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::the_hole_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_thin_one_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).thin_one_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::thin_one_byte_string_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_thin_two_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).thin_two_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::thin_two_byte_string_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_transition_array_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).transition_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::transition_array_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_true_value(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).true_value = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::true_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_trusted_byte_array_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).trusted_byte_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::trusted_byte_array_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_trusted_fixed_array_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).trusted_fixed_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::trusted_fixed_array_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_trusted_foreign_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).trusted_foreign_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::trusted_foreign_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_trusted_weak_fixed_array_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).trusted_weak_fixed_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::trusted_weak_fixed_array_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_tuple2_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).tuple2_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::tuple2_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_turbofan_bitset_type_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).turbofan_bitset_type_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::turbofan_bitset_type_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_turbofan_heap_constant_type_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).turbofan_heap_constant_type_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::turbofan_heap_constant_type_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_turbofan_other_number_constant_type_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).turbofan_other_number_constant_type_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::turbofan_other_number_constant_type_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_turbofan_range_type_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).turbofan_range_type_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::turbofan_range_type_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_turbofan_union_type_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).turbofan_union_type_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::turbofan_union_type_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_turboshaft_float64_range_type_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).turboshaft_float64range_type_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::turboshaft_float64range_type_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_turboshaft_float64_set_type_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).turboshaft_float64set_type_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::turboshaft_float64set_type_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_turboshaft_word32_range_type_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).turboshaft_word32range_type_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::turboshaft_word32range_type_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_turboshaft_word32_set_type_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).turboshaft_word32set_type_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::turboshaft_word32set_type_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_turboshaft_word64_range_type_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).turboshaft_word64range_type_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::turboshaft_word64range_type_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_turboshaft_word64_set_type_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).turboshaft_word64set_type_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::turboshaft_word64set_type_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_two_pointer_filler_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).two_pointer_filler_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::two_pointer_filler_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_type_error_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).type_error_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::type_error_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_typed_array_length_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).typed_array_length_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::typed_array_length_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_uri_error_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).uri_error_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::uri_error_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_utc_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).utc_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::utc_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_u_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).u_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::u_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_uint16_array_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).uint16_array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::uint16_array_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_uint32_array_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).uint32_array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::uint32_array_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_uint8_array_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).uint8_array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::uint8_array_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_uint8_clamped_array_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).uint8_clamped_array_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::uint8_clamped_array_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_uncached_external_internalized_one_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).uncached_external_internalized_one_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::uncached_external_internalized_one_byte_string_map::<Isolate>(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_uncached_external_internalized_two_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).uncached_external_internalized_two_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::uncached_external_internalized_two_byte_string_map::<Isolate>(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_uncached_external_one_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).uncached_external_one_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::uncached_external_one_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_uncached_external_two_byte_string_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).uncached_external_two_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::uncached_external_two_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_uncompiled_data_with_preparse_data_and_job_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).uncompiled_data_with_preparse_data_and_job_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::uncompiled_data_with_preparse_data_and_job_map::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_uncompiled_data_with_preparse_data_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).uncompiled_data_with_preparse_data_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::uncompiled_data_with_preparse_data_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_uncompiled_data_without_preparse_data_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).uncompiled_data_without_preparse_data_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::uncompiled_data_without_preparse_data_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_uncompiled_data_without_preparse_data_with_job_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).uncompiled_data_without_preparse_data_with_job_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::uncompiled_data_without_preparse_data_with_job_map::<Isolate>(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_undefined_context_cell(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).undefined_context_cell =
            OptionalContextCellRef::from_ref_context_cell_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::undefined_context_cell::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_undefined_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).undefined_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::undefined_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_undefined_nan_value(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).undefined_nan_value =
            OptionalHeapNumberRef::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::undefined_nan_value::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_undefined_value(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).undefined_value = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::undefined_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_uninitialized_heap_number_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).uninitialized_heap_number_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::uninitialized_heap_number_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_uninitialized_value(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).uninitialized_value =
            OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::<Factory>::uninitialized_value(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_v_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).v_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::v_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_w_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).w_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::w_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_wasm_capi_function_data_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_capi_function_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::wasm_capi_function_data_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_wasm_continuation_object_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_continuation_object_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::wasm_continuation_object_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_wasm_dispatch_table_for_imports_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_dispatch_table_for_imports_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::wasm_dispatch_table_for_imports_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_wasm_dispatch_table_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_dispatch_table_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::wasm_dispatch_table_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_wasm_exception_tag_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_exception_tag_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::wasm_exception_tag_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_wasm_exported_function_data_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_exported_function_data_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::wasm_exported_function_data_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_wasm_fast_api_call_data_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_fast_api_call_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::wasm_fast_api_call_data_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_wasm_func_ref_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_func_ref_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::wasm_func_ref_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_wasm_import_data_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_import_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::wasm_import_data_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_wasm_internal_function_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_internal_function_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::wasm_internal_function_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_wasm_null(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_null = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::wasm_null(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_wasm_null_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_null_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::wasm_null_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_wasm_resume_data_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_resume_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::wasm_resume_data_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_wasm_stack_object_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_stack_object_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::wasm_stack_object_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_wasm_string_view_iter_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_string_view_iter_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::wasm_string_view_iter_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_wasm_suspender_object_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_suspender_object_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::wasm_suspender_object_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_wasm_trusted_instance_data_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_trusted_instance_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::wasm_trusted_instance_data_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_wasm_type_info_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_type_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::wasm_type_info_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_weak_array_list_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).weak_array_list_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::weak_array_list_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_weak_cell_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).weak_cell_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::weak_cell_map::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_weak_fixed_array_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).weak_fixed_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::weak_fixed_array_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_weak_homomorphic_fixed_array_map(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).weak_homomorphic_fixed_array_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::weak_homomorphic_fixed_array_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_weak_map_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).weak_map_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::weak_map_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_weak_ref_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).weak_ref_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::weak_ref_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_weak_set_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).weak_set_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::weak_set_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_web_assembly_exception_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).web_assembly_exception_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::web_assembly_exception_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_web_assembly_module_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).web_assembly_module_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::web_assembly_module_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_x_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).x_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::x_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_y_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).y_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::y_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_z_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).z_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::z_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inita_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).a_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::a_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initaccounting_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).accounting_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::accounting_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initadd_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).add_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::add_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initadopt_text_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).adopt_text_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::adopt_text_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initalphabet_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).alphabet_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::alphabet_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initalways_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).always_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::always_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initampersand_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ampersand_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ampersand_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initanonymous_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).anonymous_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::anonymous_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initapply_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).apply_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::apply_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initapproximately_sign_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).approximately_sign_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::approximately_sign_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initarguments_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).arguments_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::arguments_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initarguments_to_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).arguments_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::arguments_to_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initarray_buffer_wasm_memory_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).array_buffer_wasm_memory_symbol =
            OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::array_buffer_wasm_memory_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initarray_to_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).array_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::array_to_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initas_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).as_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::as_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_ack_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_ack_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_ack_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_bel_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_bel_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_bel_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_bs_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_bs_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_bs_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_can_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_can_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_can_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_cr_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_cr_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_cr_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_dc1_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_dc1_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_dc1_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_dc2_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_dc2_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_dc2_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_dc3_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_dc3_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_dc3_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_dc4_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_dc4_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_dc4_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_del_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_del_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_del_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_dle_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_dle_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_dle_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_em_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_em_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_em_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_enq_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_enq_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_enq_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_eot_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_eot_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_eot_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_esc_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_esc_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_esc_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_etb_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_etb_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_etb_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_etx_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_etx_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_etx_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_ff_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_ff_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_ff_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_fs_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_fs_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_fs_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_gs_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_gs_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_gs_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_ht_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_ht_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_ht_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_lf_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_lf_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_lf_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_nak_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_nak_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_nak_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_nul_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_nul_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_nul_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_rs_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_rs_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_rs_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_si_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_si_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_si_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_so_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_so_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_so_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_soh_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_soh_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_soh_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_stx_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_stx_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_stx_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_sub_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_sub_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_sub_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_syn_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_syn_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_syn_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_us_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_us_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_us_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initascii_vt_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ascii_vt_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ascii_vt_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initassert_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).assert_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::assert_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initasterisk_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).asterisk_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::asterisk_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initasync_dispose_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).async_dispose_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::async_dispose_symbol::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initasync_iterator_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).async_iterator_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::async_iterator_symbol::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initasync_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).async_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::async_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initat_sign_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).at_sign_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::at_sign_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initauto_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).auto_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::auto_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initb_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).b_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::b_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initbackslash_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).backslash_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::backslash_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initbacktick_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).backtick_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::backtick_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initbase_name_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).base_name_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::base_name_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initbigint_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).bigint_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::bigint_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initbind_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).bind_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::bind_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initblank_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).blank_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::blank_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initboolean_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).boolean_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::boolean_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initboolean_to_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).boolean_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::boolean_to_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initbound_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).bound__string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::bound__string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initbreak_type_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).break_type_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::break_type_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initbuffer_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).buffer_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::buffer_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initbyte_length_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).byte_length_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::byte_length_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initbyte_offset_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).byte_offset_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::byte_offset_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initc_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).c_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::c_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initcalendar_id_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).calendar_id_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::calendar_id_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initcalendar_name_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).calendar_name_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::calendar_name_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initcalendar_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).calendar_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::calendar_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initcalendars_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).calendars_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::calendars_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initcall_site_info_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).call_site_info_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::call_site_info_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initcallee_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).callee_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::callee_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initcaller_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).caller_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::caller_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initcardinal_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).cardinal_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::cardinal_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initcaret_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).caret_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::caret_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initcase_first_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).case_first_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::case_first_string(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initcause_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).cause_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::cause_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initceil_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ceil_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ceil_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initcharacter_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).character_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::character_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initclass_fields_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).class_fields_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::class_fields_symbol::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initclass_positions_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).class_positions_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::class_positions_symbol::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initclose_brace_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).close_brace_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::close_brace_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initclose_bracket_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).close_bracket_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::close_bracket_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initclose_parenthesis_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).close_parenthesis_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::close_parenthesis_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcode_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).code_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::code_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initcollation_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).collation_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::collation_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initcollations_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).collations_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::collations_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initcolon_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).colon_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::colon_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initcolumn_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).column_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::column_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initcomma_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).comma_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::comma_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initcompact_display_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).compact_display_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::compact_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcompact_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).compact_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::compact_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initcompare_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).compare_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::compare_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initcomputed_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).computed_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::computed_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initconfigurable_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).configurable_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::configurable_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initconjunction_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).conjunction_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::conjunction_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initconsole_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).console_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::console_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initconstrain_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).constrain_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::constrain_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initconstruct_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).construct_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::construct_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initconstructor_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).constructor_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::constructor_string(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initcurrency_display_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).currency_display_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::currency_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcurrency_sign_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).currency_sign_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::currency_sign_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initcurrency_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).currency_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::currency_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initcurrent_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).current_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::current_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initd_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).d_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::d_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdate_add_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).date_add_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::date_add_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdate_from_fields_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).date_from_fields_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::date_from_fields_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdate_style_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).date_style_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::date_style_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initdate_time_field_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).date_time_field_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::date_time_field_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdate_until_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).date_until_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::date_until_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initdate_to_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).date_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::date_to_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initday_of_week_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).day_of_week_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::day_of_week_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initday_of_year_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).day_of_year_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::day_of_year_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initday_period_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).day_period_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::day_period_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initday_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).day_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::day_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdays_display_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).days_display_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::days_display_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initdays_in_month_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).days_in_month_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::days_in_month_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initdays_in_week_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).days_in_week_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::days_in_week_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initdays_in_year_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).days_in_year_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::days_in_year_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initdays_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).days_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::days_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdecimal_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).decimal_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::decimal_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdefault_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).default_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::default_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdefer_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).defer_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::defer_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdefine_property_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).define_property_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::define_property_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdelete_property_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).delete_property_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::delete_property_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdetached_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).detached_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::detached_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdetached_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).detached_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::detached_symbol::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdialect_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).dialect_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::dialect_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdigital_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).digital_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::digital_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdirection_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).direction_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::direction_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdisambiguation_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).disambiguation_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::disambiguation_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initdisjunction_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).disjunction_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::disjunction_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initdispose_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).dispose_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::dispose_symbol::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdisposed_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).disposed_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::disposed_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdollar_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).dollar_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::dollar_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdone_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).done_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::done_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdot_all_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).dot_all_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::dot_all_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdot_brand_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).dot_brand_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::dot_brand_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdot_catch_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).dot_catch_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::dot_catch_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdot_default_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).dot_default_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::dot_default_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initdot_for_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).dot_for_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::dot_for_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdot_generator_object_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).dot_generator_object_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::dot_generator_object_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdot_home_object_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).dot_home_object_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::dot_home_object_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdot_new_target_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).dot_new_target_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::dot_new_target_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initdot_repl_result_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).dot_repl_result_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::dot_repl_result_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdot_result_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).dot_result_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::dot_result_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initdot_static_home_object_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).dot_static_home_object_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::dot_static_home_object_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdot_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).dot_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::dot_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initdot_switch_tag_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).dot_switch_tag_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::dot_switch_tag_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initdot_this_function_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).dot_this_function_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::dot_this_function_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdouble_quotes_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).double_quotes_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::double_quotes_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inite_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).e_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::e_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initeight_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).eight_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::eight_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initelement_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).element_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::element_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initelements_transition_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).elements_transition_symbol =
            OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::elements_transition_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initempty_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).empty_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::empty_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initend_range_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).end_range_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::end_range_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initengineering_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).engineering_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::engineering_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initenumerable_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).enumerable_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::enumerable_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initepoch_milliseconds_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).epoch_milliseconds_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::epoch_milliseconds_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initepoch_nanoseconds_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).epoch_nanoseconds_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::epoch_nanoseconds_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initequals_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).equals_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::equals_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initera_year_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).era_year_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::era_year_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initera_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).era_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::era_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initerror_end_pos_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).error_end_pos_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::error_end_pos_symbol::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initerror_message_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).error_message_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::error_message_symbol::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initerror_script_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).error_script_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::error_script_symbol::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initerror_stack_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).error_stack_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::error_stack_symbol::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initerror_start_pos_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).error_start_pos_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::error_start_pos_symbol::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initerror_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).error_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::error_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initerror_to_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).error_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::error_to_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initerrors_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).errors_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::errors_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initeval_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).eval_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::eval_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initexcept_zero_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).except_zero_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::except_zero_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initexception_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).exception_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::exception_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initexclamation_mark_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).exclamation_mark_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::exclamation_mark_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initexec_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).exec_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::exec_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initexpand_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).expand_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::expand_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initexponent_integer_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).exponent_integer_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::exponent_integer_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initexponent_minus_sign_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).exponent_minus_sign_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::exponent_minus_sign_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initexponent_separator_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).exponent_separator_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::exponent_separator_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initf_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).f_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::f_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initfallback_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).fallback_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::fallback_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initfalse_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).false_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::false_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initfields_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).fields_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::fields_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initfirst_day_of_week_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).first_day_of_week_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::<Factory>::first_day_of_week_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initfirst_day_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).first_day_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::first_day_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initfirst_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).first_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::first_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initfive_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).five_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::five_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initflags_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).flags_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::flags_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initfloor_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).floor_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::floor_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initformat_matcher_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).format_matcher_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::format_matcher_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initformat_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).format_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::format_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initfour_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).four_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::four_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initfraction_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).fraction_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::fraction_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initfractional_digits_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).fractional_digits_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::fractional_digits_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initfractional_second_digits_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).fractional_second_digits_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::fractional_second_digits_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initfractional_second_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).fractional_second_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::fractional_second_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initfrom_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).from_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::from_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initfrozen_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).frozen_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::frozen_symbol::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initfull_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).full_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::full_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initfunction_native_code_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).function_native_code_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::function_native_code_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initfunction_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).function_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::function_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initfunction_to_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).function_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::function_to_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initg_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).g_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::g_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initget_offset_nanoseconds_for_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).get_offset_nanoseconds_for_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::get_offset_nanoseconds_for_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initget_own_property_descriptor_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).get_own_property_descriptor_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::get_own_property_descriptor_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initget_possible_instants_for_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).get_possible_instants_for_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::get_possible_instants_for_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initget_prototype_of_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).get_prototype_of_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::get_prototype_of_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initget_time_zone_transition_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).get_time_zone_transition_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::get_time_zone_transition_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initget_space_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).get_space_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::get_space_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initget_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).get_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::get_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initglobal_this_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).global_this_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::global_this_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initglobal_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).global_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::global_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initgranularity_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).granularity_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::granularity_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initgrapheme_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).grapheme_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::grapheme_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initgreater_than_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).greater_than_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::greater_than_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initgroup_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).group_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::group_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initgroups_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).groups_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::groups_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initgrowable_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).growable_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::growable_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inith11_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).h11_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::h11_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inith12_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).h12_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::h12_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inith23_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).h23_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::h23_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inith24_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).h24_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::h24_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inith_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).h_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::h_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inithalf_ceil_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).half_ceil_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::half_ceil_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inithalf_even_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).half_even_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::half_even_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inithalf_expand_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).half_expand_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::half_expand_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inithalf_floor_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).half_floor_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::half_floor_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inithalf_trunc_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).half_trunc_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::half_trunc_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inithas_indices_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).has_indices_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::has_indices_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inithas_instance_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).has_instance_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::has_instance_symbol::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inithas_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).has_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::has_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inithash_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).hash_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::hash_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inithour12_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).hour12_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::hour12_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inithour_cycle_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).hour_cycle_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::hour_cycle_string(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inithour_cycles_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).hour_cycles_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::hour_cycles_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inithour_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).hour_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::hour_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inithours_display_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).hours_display_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::hours_display_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inithours_in_day_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).hours_in_day_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::hours_in_day_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inithours_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).hours_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::hours_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initi_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).i_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::i_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initid_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).id_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::id_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initideo_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ideo_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ideo_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initignore_case_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ignore_case_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ignore_case_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initignore_punctuation_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ignore_punctuation_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::ignore_punctuation_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initillegal_access_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).illegal_access_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::illegal_access_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initillegal_argument_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).illegal_argument_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::illegal_argument_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initimmutable_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).immutable_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::immutable_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initin_leap_year_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).in_leap_year_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::in_leap_year_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initindex_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).index_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::index_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initindices_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).indices_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::indices_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initinfinity_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).infinity_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::infinity_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initinput_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).input_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::input_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initinstance_members_initializer_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).instance_members_initializer_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::instance_members_initializer_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initinteger_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).integer_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::integer_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initinterpreter_trampoline_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).interpreter_trampoline_symbol =
            OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::interpreter_trampoline_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initintl_fallback_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).intl_fallback_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::intl_fallback_symbol::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initis_extensible_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).is_extensible_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::is_extensible_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initis_word_like_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).is_word_like_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::is_word_like_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initis_concat_spreadable_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).is_concat_spreadable_symbol =
            OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::is_concat_spreadable_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initiso8601_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).iso8601_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::iso8601_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initiso_day_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).iso_day_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::iso_day_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initiso_hour_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).iso_hour_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::iso_hour_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initiso_microsecond_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).iso_microsecond_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::iso_microsecond_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initiso_millisecond_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).iso_millisecond_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::iso_millisecond_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initiso_minute_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).iso_minute_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::iso_minute_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initiso_month_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).iso_month_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::iso_month_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initiso_nanosecond_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).iso_nanosecond_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::iso_nanosecond_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initiso_second_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).iso_second_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::iso_second_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initiso_year_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).iso_year_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::iso_year_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inititerator_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).iterator_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::iterator_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initj_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).j_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::j_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initjs_memory_estimate_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).js_memory_estimate_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::js_memory_estimate_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initjs_memory_range_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).js_memory_range_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::js_memory_range_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initk_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).k_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::k_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initkana_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).kana_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::kana_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initkeys_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).keys_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::keys_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initl_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).l_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::l_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlanguage_display_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).language_display_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::language_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlanguage_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).language_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::language_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlargest_unit_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).largest_unit_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::largest_unit_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initlast_index_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).last_index_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::last_index_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initlast_chunk_handling_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).last_chunk_handling_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::last_chunk_handling_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_80_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_80_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_80_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_81_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_81_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_81_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_82_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_82_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_82_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_83_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_83_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_83_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_84_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_84_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_84_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_85_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_85_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_85_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_86_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_86_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_86_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_87_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_87_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_87_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_88_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_88_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_88_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_89_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_89_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_89_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_8a_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_8a_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_8a_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_8b_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_8b_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_8b_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_8c_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_8c_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_8c_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_8d_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_8d_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_8d_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_8e_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_8e_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_8e_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_8f_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_8f_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_8f_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_90_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_90_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_90_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_91_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_91_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_91_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_92_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_92_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_92_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_93_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_93_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_93_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_94_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_94_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_94_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_95_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_95_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_95_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_96_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_96_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_96_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_97_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_97_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_97_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_98_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_98_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_98_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_99_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_99_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_99_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_9a_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_9a_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_9a_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_9b_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_9b_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_9b_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_9c_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_9c_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_9c_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_9d_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_9d_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_9d_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_9e_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_9e_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_9e_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_9f_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_9f_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_9f_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_a0_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_a0_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_a0_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_a1_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_a1_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_a1_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_a2_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_a2_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_a2_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_a3_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_a3_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_a3_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_a4_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_a4_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_a4_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_a5_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_a5_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_a5_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_a6_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_a6_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_a6_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_a7_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_a7_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_a7_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_a8_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_a8_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_a8_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_a9_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_a9_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_a9_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_aa_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_aa_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_aa_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_ab_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_ab_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_ab_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_ac_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_ac_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_ac_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_ad_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_ad_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_ad_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_ae_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_ae_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_ae_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_af_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_af_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_af_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_b0_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_b0_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_b0_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_b1_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_b1_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_b1_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_b2_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_b2_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_b2_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_b3_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_b3_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_b3_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_b4_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_b4_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_b4_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_b5_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_b5_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_b5_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_b6_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_b6_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_b6_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_b7_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_b7_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_b7_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_b8_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_b8_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_b8_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_b9_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_b9_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_b9_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_ba_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_ba_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_ba_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_bb_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_bb_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_bb_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_bc_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_bc_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_bc_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_bd_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_bd_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_bd_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_be_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_be_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_be_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_bf_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_bf_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_bf_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_c0_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_c0_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_c0_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_c1_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_c1_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_c1_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_c2_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_c2_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_c2_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_c3_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_c3_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_c3_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_c4_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_c4_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_c4_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_c5_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_c5_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_c5_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_c6_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_c6_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_c6_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_c7_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_c7_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_c7_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_c8_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_c8_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_c8_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_c9_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_c9_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_c9_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_ca_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_ca_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_ca_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_cb_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_cb_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_cb_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_cc_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_cc_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_cc_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_cd_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_cd_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_cd_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_ce_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_ce_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_ce_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_cf_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_cf_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_cf_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_d0_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_d0_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_d0_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_d1_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_d1_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_d1_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_d2_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_d2_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_d2_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_d3_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_d3_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_d3_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_d4_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_d4_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_d4_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_d5_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_d5_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_d5_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_d6_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_d6_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_d6_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_d7_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_d7_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_d7_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_d8_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_d8_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_d8_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_d9_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_d9_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_d9_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_da_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_da_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_da_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_db_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_db_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_db_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_dc_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_dc_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_dc_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_dd_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_dd_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_dd_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_de_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_de_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_de_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_df_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_df_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_df_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_e0_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_e0_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_e0_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_e1_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_e1_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_e1_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_e2_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_e2_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_e2_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_e3_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_e3_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_e3_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_e4_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_e4_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_e4_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_e5_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_e5_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_e5_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_e6_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_e6_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_e6_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_e7_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_e7_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_e7_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_e8_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_e8_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_e8_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_e9_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_e9_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_e9_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_ea_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_ea_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_ea_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_eb_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_eb_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_eb_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_ec_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_ec_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_ec_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_ed_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_ed_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_ed_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_ee_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_ee_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_ee_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_ef_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_ef_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_ef_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_f0_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_f0_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_f0_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_f1_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_f1_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_f1_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_f2_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_f2_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_f2_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_f3_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_f3_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_f3_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_f4_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_f4_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_f4_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_f5_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_f5_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_f5_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_f6_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_f6_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_f6_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_f7_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_f7_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_f7_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_f8_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_f8_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_f8_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_f9_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_f9_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_f9_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_fa_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_fa_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_fa_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_fb_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_fb_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_fb_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_fc_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_fc_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_fc_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_fd_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_fd_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_fd_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_fe_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_fe_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_fe_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlatin1_ff_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).latin1_ff_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::latin1_ff_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlength_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).length_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::length_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initless_precision_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).less_precision_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::less_precision_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initless_than_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).less_than_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::less_than_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlet_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).let_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::let_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initletter_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).letter_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::letter_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initline_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).line_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::line_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlinear_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).linear_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::linear_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlist_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).list_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::list_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initliteral_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).literal_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::literal_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlocale_matcher_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).locale_matcher_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::locale_matcher_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initlocale_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).locale_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::locale_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlong_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).long_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::long_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initloose_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).loose_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::loose_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initlower_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).lower_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::lower_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initltr_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ltr_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ltr_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initm_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).m_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::m_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initmatch_all_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).match_all_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::match_all_symbol::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initmatch_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).match_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::match_symbol::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initmax_byte_length_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).max_byte_length_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::max_byte_length_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmaximum_fraction_digits_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).maximum_fraction_digits_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::maximum_fraction_digits_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmaximum_significant_digits_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).maximum_significant_digits_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::maximum_significant_digits_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmedium_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).medium_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::medium_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initmega_dom_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).mega_dom_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::mega_dom_symbol::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initmegamorphic_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).megamorphic_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::megamorphic_symbol::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initmerge_fields_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).merge_fields_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::merge_fields_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initmessage_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).message_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::message_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initmeta_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).meta_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::meta_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initmicrosecond_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).microsecond_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::microsecond_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initmicroseconds_display_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).microseconds_display_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::microseconds_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmicroseconds_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).microseconds_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::microseconds_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initmillisecond_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).millisecond_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::millisecond_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initmilliseconds_display_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).milliseconds_display_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::milliseconds_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmilliseconds_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).milliseconds_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::milliseconds_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initmin2_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).min2_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::min2_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initminimal_days_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).minimal_days_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::minimal_days_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initminimum_fraction_digits_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).minimum_fraction_digits_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::minimum_fraction_digits_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initminimum_integer_digits_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).minimum_integer_digits_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::minimum_integer_digits_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initminimum_significant_digits_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).minimum_significant_digits_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::minimum_significant_digits_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initminus_sign_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).minus_sign_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::minus_sign_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initminus_0(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).minus_0 = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::minus_0::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initminus_infinity_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).minus_infinity_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::minus_infinity_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initminus_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).minus_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::minus_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initminute_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).minute_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::minute_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initminutes_display_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).minutes_display_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::minutes_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initminutes_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).minutes_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::minutes_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initmonth_code_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).month_code_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::month_code_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initmonth_day_from_fields_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).month_day_from_fields_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::month_day_from_fields_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmonth_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).month_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::month_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initmonths_display_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).months_display_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::months_display_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initmonths_in_year_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).months_in_year_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::months_in_year_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initmonths_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).months_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::months_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initmore_precision_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).more_precision_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::more_precision_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initmultiline_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).multiline_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::multiline_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initn_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).n_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::n_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initname_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).name_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::name_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initnan_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).nan_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::nan_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initnanosecond_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).nanosecond_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::nanosecond_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initnanoseconds_display_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).nanoseconds_display_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::nanoseconds_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnanoseconds_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).nanoseconds_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::nanoseconds_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initnarrow_symbol_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).narrow_symbol_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::narrow_symbol_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initnarrow_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).narrow_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::narrow_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initnative_context_index_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).native_context_index_symbol =
            OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::native_context_index_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnative_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).native_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::native_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initnegative_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).negative_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::negative_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initnever_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).never_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::never_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initnext_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).next_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::next_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initnine_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).nine_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::nine_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initnone_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).none_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::none_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initnonextensible_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).nonextensible_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::nonextensible_symbol::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initnormal_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).normal_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::normal_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initnot_equal_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).not_equal_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::not_equal_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initnot_mapped_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).not_mapped_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::not_mapped_symbol::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initnotation_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).notation_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::notation_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initnull_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).null_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::null_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initnull_to_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).null_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::null_to_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initnumber_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).number_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::number_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initnumber_to_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).number_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::number_to_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initnumbering_system_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).numbering_system_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::<Factory>::numbering_system_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnumbering_systems_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).numbering_systems_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::numbering_systems_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnumeric_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).numeric_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::numeric_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inito_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).o_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::o_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initobject_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).object_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::object_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initobject_to_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).object_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::object_to_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initoffset_nanoseconds_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).offset_nanoseconds_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::offset_nanoseconds_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initoffset_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).offset_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::offset_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initok_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ok_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ok_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initone_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).one_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::one_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initopen_brace_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).open_brace_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::open_brace_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initopen_bracket_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).open_bracket_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::open_bracket_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initopen_parenthesis_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).open_parenthesis_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::open_parenthesis_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initordinal_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).ordinal_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::ordinal_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initother_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).other_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::other_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initoverflow_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).overflow_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::overflow_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initown_keys_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).own_keys_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::own_keys_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initp_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).p_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::p_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initpercent_sign_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).percent_sign_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::percent_sign_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initpercent_sign_string_2(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).percent_sign_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::percent_sign_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initpercent_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).percent_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::percent_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initpipe_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).pipe_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::pipe_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initplain_date_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).plain_date_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::plain_date_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initplain_time_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).plain_time_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::plain_time_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initplus_sign_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).plus_sign_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::plus_sign_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initplus_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).plus_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::plus_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initposition_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).position_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::position_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initprevent_extensions_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).prevent_extensions_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::prevent_extensions_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initprivate_constructor_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).private_constructor_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::private_constructor_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initpromise_awaited_by_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).promise_awaited_by_symbol =
            OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::promise_awaited_by_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initpromise_debug_message_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).promise_debug_message_symbol =
            OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::promise_debug_message_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initpromise_forwarding_handler_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).promise_forwarding_handler_symbol =
            OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::promise_forwarding_handler_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initpromise_handled_by_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).promise_handled_by_symbol =
            OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::promise_handled_by_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initpromise_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).promise_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::promise_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initproto_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).proto_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::proto_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initprototype_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).prototype_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::prototype_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initproxy_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).proxy_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::proxy_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initq_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).q_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::q_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initquarter_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).quarter_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::quarter_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initquery_colon_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).query_colon_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::query_colon_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initquestion_mark_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).question_mark_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::question_mark_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initr_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).r_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::r_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initraw_json_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).raw_json_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::raw_json_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initraw_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).raw_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::raw_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initread_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).read_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::read_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initregexp_result_regexp_input_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).regexp_result_regexp_input_symbol =
            OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::regexp_result_regexp_input_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initregexp_result_regexp_last_index_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).regexp_result_regexp_last_index_symbol =
            OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::regexp_result_regexp_last_index_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initregexp_to_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).regexp_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::regexp_to_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initregion_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).region_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::region_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initreject_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).reject_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::reject_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initrelated_year_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).related_year_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::related_year_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initrelative_to_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).relative_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::relative_to_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initreplace_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).replace_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::replace_symbol::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initresizable_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).resizable_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::resizable_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initresolve_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).resolve_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::resolve_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initreturn_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).return_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::return_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initrevoke_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).revoke_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::revoke_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initrounding_increment_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).rounding_increment_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::rounding_increment_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initrounding_mode_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).rounding_mode_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::rounding_mode_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initrounding_priority_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).rounding_priority_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::rounding_priority_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initrtl_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).rtl_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::rtl_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inits_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).s_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::s_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initscientific_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).scientific_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::scientific_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initscript_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).script_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::script_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initsealed_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).sealed_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::sealed_symbol::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initsearch_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).search_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::search_symbol::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initsecond_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).second_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::second_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initseconds_display_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).seconds_display_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::seconds_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initseconds_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).seconds_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::seconds_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initsegment_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).segment_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::segment_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initsemicolon_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).semicolon_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::semicolon_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initsensitivity_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).sensitivity_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::sensitivity_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initsentence_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).sentence_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::sentence_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initsep_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).sep_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::sep_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initset_prototype_of_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).set_prototype_of_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::set_prototype_of_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initset_space_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).set_space_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::set_space_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initset_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).set_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::set_string_2(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initseven_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).seven_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::seven_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initshared_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).shared_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::shared_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initshort_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).short_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::short_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initsign_display_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).sign_display_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::sign_display_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initsign_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).sign_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::sign_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initsingle_quote_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).single_quote_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::single_quote_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initsix_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).six_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::six_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initsize_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).size_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::size_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initslash_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).slash_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::slash_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initsmallest_unit_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).smallest_unit_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::smallest_unit_string(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initsource_text_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).source_text_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::source_text_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initsource_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).source_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::source_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initspace_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).space_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::space_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initspecies_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).species_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::species_symbol::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initsplit_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).split_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::split_symbol::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initstack_trace_limit_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).stack_trace_limit_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::stack_trace_limit_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initstack_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).stack_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::stack_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initstandard_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).standard_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::standard_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initstart_range_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).start_range_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::start_range_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initstatic_initializer_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).static_initializer_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::static_initializer_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initsticky_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).sticky_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::sticky_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initstrict_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).strict_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::strict_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initstring_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).string_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::string_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initstring_to_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).string_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::string_to_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initstrip_if_integer_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).strip_if_integer_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::strip_if_integer_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initstyle_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).style_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::style_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initsuppressed_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).suppressed_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::suppressed_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initsymbol_species_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).symbol_species_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::symbol_species_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initsymbol_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).symbol_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::symbol_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initt_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).t_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::t_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inittarget_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).target_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::target_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inittemplate_literal_function_literal_id_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).template_literal_function_literal_id_symbol =
            OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::template_literal_function_literal_id_symbol::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn inittemplate_literal_slot_id_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).template_literal_slot_id_symbol =
            OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::template_literal_slot_id_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initterm_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).term_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::term_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inittext_info_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).text_info_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::text_info_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initthen_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).then_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::then_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initthis_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).this_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::this_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initthree_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).three_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::three_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initthrow_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).throw_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::throw_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inittilde_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).tilde_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::tilde_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inittime_style_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).time_style_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::time_style_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inittime_zone_id_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).time_zone_id_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::time_zone_id_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inittime_zone_name_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).time_zone_name_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::time_zone_name_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inittime_zone_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).time_zone_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::time_zone_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inittime_zones_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).time_zones_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::time_zones_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inittimed_out_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).timed_out_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::timed_out_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initto_json_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).to_json_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::to_json_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initto_string_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).to_string_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::to_string_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initto_primitive_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).to_primitive_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::to_primitive_symbol::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initto_string_tag_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).to_string_tag_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::to_string_tag_symbol(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inittotal_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).total_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::total_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inittrailing_zero_display_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).trailing_zero_display_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::trailing_zero_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inittrue_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).true_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::true_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inittrunc_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).trunc_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::trunc_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inittwo_digit_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).two_digit_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::two_digit_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inittwo_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).two_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::two_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inittype_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).type_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::type_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initu_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).u_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::u_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initundefined_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).undefined_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::undefined_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initundefined_to_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).undefined_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::undefined_to_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initunderscore_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).underscore_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::underscore_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initunicode_sets_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).unicode_sets_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::unicode_sets_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initunicode_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).unicode_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::unicode_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inituninitialized_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).uninitialized_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::uninitialized_symbol::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initunit_display_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).unit_display_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::unit_display_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initunit_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).unit_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::unit_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initunknown_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).unknown_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::unknown_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initunscopables_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).unscopables_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::unscopables_symbol::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initupper_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).upper_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::upper_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initusage_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).usage_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::usage_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inituse_grouping_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).use_grouping_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::use_grouping_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initv_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).v_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::v_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initvalue_of_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).value_of_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::value_of_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initvalue_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).value_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::<Factory>::value_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initvariants_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).variants_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::variants_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initw_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).w_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::w_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initwasm_cross_instance_call_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_cross_instance_call_symbol =
            OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::wasm_cross_instance_call_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initwasm_debug_proxy_cache_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_debug_proxy_cache_symbol =
            OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::wasm_debug_proxy_cache_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initwasm_debug_proxy_names_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_debug_proxy_names_symbol =
            OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::wasm_debug_proxy_names_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initwasm_exception_tag_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_exception_tag_symbol =
            OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::wasm_exception_tag_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initwasm_exception_values_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_exception_values_symbol =
            OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::wasm_exception_values_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initwasm_uncatchable_symbol(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).wasm_uncatchable_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::wasm_uncatchable_symbol::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initweek_info_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).week_info_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::week_info_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initweek_of_year_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).week_of_year_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::week_of_year_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initweek_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).week_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::week_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initweekday_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).weekday_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::weekday_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initweekend_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).weekend_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::weekend_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initweeks_display_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).weeks_display_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::weeks_display_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initweeks_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).weeks_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::weeks_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initwith_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).with_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::with_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initword_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).word_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::word_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initwritable_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).writable_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::writable_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initwritten_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).written_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::written_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initx_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).x_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::x_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inity_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).y_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::y_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inityear_month_from_fields_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).year_month_from_fields_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                this,
                FactoryBase::year_month_from_fields_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inityear_name_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).year_name_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::year_name_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inityear_of_week_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).year_of_week_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::year_of_week_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inityear_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).year_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::year_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn inityears_display_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).years_display_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::years_display_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inityears_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).years_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::years_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initz_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).z_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::z_string_2::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initzero_string(this: *mut Self) {
        // DCHECK(!name##_);
        (*this).zero_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            this,
            FactoryBase::zero_string::<Isolate>(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }
}

impl ProcessedFeedback {
    pub unsafe fn construct(this: *mut Self, kind: ProcessedFeedbackKind, slot_kind: FeedbackSlotKind) {
        (*this).kind = kind;
        (*this).slot_kind = slot_kind;
    }
}

impl ElementAccessFeedback {
    pub unsafe fn keyed_mode(this: *const Self) -> KeyedAccessMode { (*this).keyed_mode }

    pub unsafe fn transition_groups(this: *const Self) -> *const ZoneVector<ZoneVector<MapRef>> {
        &raw const (*this).transition_groups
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
    pub unsafe fn refine(
        this: *const Self,
        broker: *mut JSHeapBroker,
        inferred_maps: *const ZoneVector<MapRef>,
    ) -> *const Self {
        if ZoneVector::empty(inferred_maps) {
            return Zone::make_element_access_feedback(
                JSHeapBroker::zone(broker),
                JSHeapBroker::zone(broker),
                &Self::keyed_mode(this),
                (*(this as *const ProcessedFeedback)).slot_kind(),
            );
        }
        let inferred = ZoneCompactSet::<MapRef>::with_first_map_ref(
            ZoneVector::begin(inferred_maps),
            ZoneVector::end(inferred_maps),
            JSHeapBroker::zone(broker),
        );
        Self::refine_zone_compact_set(this, broker, &raw const inferred, false)
    }

    pub unsafe fn refine_name_ref(
        this: *const Self,
        broker: *mut JSHeapBroker,
        name: NameRef,
    ) -> *const NamedAccessFeedback {
        // Allow swapping megamorphic elements accesses for named accesses when the
        // key is know to be a known name.
        check!(ZoneVector::empty(&raw const (*this).transition_groups), c"transition_groups_.empty()");
        let maps = ZoneVector::<MapRef>::new(JSHeapBroker::zone(broker));
        Zone::make_named_access_feedback_feedback_slot_kind(
            JSHeapBroker::zone(broker),
            broker,
            name,
            &raw const maps,
            (*(this as *const ProcessedFeedback)).slot_kind(),
            false,
        )
    }

    pub unsafe fn refine_zone_compact_set(
        this: *const Self,
        broker: *mut JSHeapBroker,
        inferred_maps: *const ZoneCompactSet<MapRef>,
        always_keep_group_target: bool,
    ) -> *const Self {
        let refined_feedback = Zone::make_element_access_feedback(
            JSHeapBroker::zone(broker),
            JSHeapBroker::zone(broker),
            &Self::keyed_mode(this),
            (*(this as *const ProcessedFeedback)).slot_kind(),
        );
        if (*inferred_maps).size() == 0 {
            return refined_feedback;
        }
        let range = Self::transition_groups(this);
        for group in rt::each(ZoneVector::begin(range), ZoneVector::end(range)) {
            // DCHECK(!group.empty());
            let mut new_group = ZoneVector::<MapRef>::new(JSHeapBroker::zone(broker));
            let mut i: usize = 1;
            while i < ZoneVector::size(group) {
                let source = *ZoneVector::index(group, i);
                if ZoneCompactSet::<MapRef>::contains_handle(inferred_maps, source) {
                    ZoneVector::push_back_copy(&raw mut new_group, &raw const source);
                }
                i += 1;
            }
            let target = *ZoneVector::front(group);
            let keep_target = always_keep_group_target
                || ZoneCompactSet::<MapRef>::contains_handle(inferred_maps, target)
                || ZoneVector::size(&raw const new_group) > 1;
            if keep_target {
                ZoneVector::push_back_copy(&raw mut new_group, &raw const target);
                // The target must be at the front, the order of sources doesn't matter.
                swap_mut(
                    ZoneVector::index_mut(&raw mut new_group, 0),
                    ZoneVector::index_mut(&raw mut new_group, ZoneVector::size(&raw const new_group).wrapping_sub(1)),
                );
            }
            if !ZoneVector::empty(&raw const new_group) {
                // DCHECK(new_group.size() == 1 || new_group.front().equals(target));
                ZoneVector::push_back_3(&raw mut (*refined_feedback).transition_groups, &raw mut new_group);
            }
        }
        refined_feedback
    }
}

impl InsufficientFeedback {
    pub unsafe fn construct(this: *mut Self, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::construct(this as *mut ProcessedFeedback, ProcessedFeedbackKind::Insufficient, slot_kind);
    }
}

rt::forward!(InsufficientFeedback as ConstructWithSlotKind: construct(this: *mut Self, slot_kind: FeedbackSlotKind) = Self::construct);

impl GlobalAccessFeedback {
    pub unsafe fn construct_with_cell(this: *mut Self, cell: PropertyCellRef, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::construct(this as *mut ProcessedFeedback, ProcessedFeedbackKind::GlobalAccess, slot_kind);
        (*this).cell_or_context = OptionalObjectRef::from_ref_property_cell_ref(cell);
        (*this).index_and_immutable = 0;
        // DCHECK(IsGlobalICKind(slot_kind));
    }

    /// Megamorphic
    pub unsafe fn construct(this: *mut Self, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::construct(this as *mut ProcessedFeedback, ProcessedFeedbackKind::GlobalAccess, slot_kind);
        (*this).cell_or_context = OptionalObjectRef::new();
        (*this).index_and_immutable = 0;
        // DCHECK(IsGlobalICKind(slot_kind));
    }
}

rt::forward!(GlobalAccessFeedback as ConstructWithSlotKind: construct(this: *mut Self, slot_kind: FeedbackSlotKind) = Self::construct);

impl GlobalAccessFeedback {
    pub unsafe fn construct_with_script_context(
        this: *mut Self,
        script_context: ContextRef,
        slot_index: i32,
        immutable: bool,
        slot_kind: FeedbackSlotKind,
    ) {
        ProcessedFeedback::construct(this as *mut ProcessedFeedback, ProcessedFeedbackKind::GlobalAccess, slot_kind);
        (*this).cell_or_context = OptionalObjectRef::from_ref_context_ref(script_context);
        (*this).index_and_immutable =
            (BitField::<u32, 12, 18, u32>::encode::<{ BitField::<u32, 12, 18, u32>::MAX }, { BIT_FIELD_SHIFT_12 }>(
                slot_index as u32,
            ) | <BitField<bool, 30, 1>>::encode::<{ BIT_FIELD_SHIFT_30 }>(immutable)) as i32;
        rt::dcheck!(Self::slot_index(this) == slot_index);
        rt::dcheck!(Self::immutable(this) == immutable);
        // DCHECK(IsGlobalICKind(slot_kind));
    }

    pub unsafe fn is_megamorphic(this: *const Self) -> bool { !(*this).cell_or_context.has_value() }

    pub unsafe fn is_property_cell(this: *const Self) -> bool {
        (*this).cell_or_context.has_value()
            && ObjectRef::is_property_cell(ArrowOperatorHelper::arrow(&mut (*this).cell_or_context.arrow_object_ref()))
    }

    pub unsafe fn is_script_context_slot(this: *const Self) -> bool {
        (*this).cell_or_context.has_value()
            && ObjectRef::is_context(ArrowOperatorHelper::arrow(&mut (*this).cell_or_context.arrow_object_ref()))
    }

    pub unsafe fn property_cell(this: *const Self) -> PropertyCellRef {
        check!(Self::is_property_cell(this), c"IsPropertyCell()");
        ObjectRef::as_property_cell(ArrowOperatorHelper::arrow(&mut (*this).cell_or_context.arrow_object_ref()))
    }

    pub unsafe fn script_context(this: *const Self) -> ContextRef {
        check!(Self::is_script_context_slot(this), c"IsScriptContextSlot()");
        ObjectRef::as_context(ArrowOperatorHelper::arrow(&mut (*this).cell_or_context.arrow_object_ref()))
    }

    // DCHECK(is_script_context_slot());
    pub unsafe fn slot_index(this: *const Self) -> i32 {
        BitField::<u32, 12, 18, u32>::decode::<{ BitField::<u32, 12, 18, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_12 }>(
            (*this).index_and_immutable as u32,
        ) as i32
    }

    // DCHECK(is_script_context_slot());
    pub unsafe fn immutable(this: *const Self) -> bool {
        <BitField<bool, 30, 1>>::decode::<{ <BitField<bool, 30, 1>>::MASK_BOOL }>((*this).index_and_immutable as u32)
    }

    pub unsafe fn get_constant_hint(this: *const Self, broker: *mut JSHeapBroker) -> OptionalObjectRef {
        if Self::is_property_cell(this) {
            let cell_cached = PropertyCellRef::cache(&Self::property_cell(this), broker);
            // Can't fail on the main thread.
            rt::check!(cell_cached, v8_fatal, c"cell_cached");
            OptionalObjectRef::from_ref_object_ref(PropertyCellRef::value(&Self::property_cell(this), broker))
        } else if Self::is_script_context_slot(this) && Self::immutable(this) {
            ContextRef::get(&Self::script_context(this), broker, Self::slot_index(this))
        } else {
            OptionalObjectRef::from_nullopt_t(NULLOPT)
        }
    }
}

impl KeyedAccessMode {
    pub unsafe fn from_nexus(nexus: *const FeedbackNexus) -> Self {
        let kind = FeedbackNexus::kind(nexus);
        let string_keys_unsupported = false;
        if is_keyed_load_ic_kind(kind) {
            let string_keys = matches!(FeedbackNexus::get_key_type(nexus), IcCheckType::Property);
            return {
                rt::local!(
                    v = Self::construct(
                        AccessMode::Load,
                        FeedbackNexus::get_keyed_access_load_mode(nexus),
                        string_keys
                    )
                );
                *v
            };
        }
        if is_keyed_has_ic_kind(kind) {
            return {
                rt::local!(
                    v = Self::construct(
                        AccessMode::Has,
                        FeedbackNexus::get_keyed_access_load_mode(nexus),
                        string_keys_unsupported
                    )
                );
                *v
            };
        }
        if is_define_keyed_own_ic_kind(kind) {
            return {
                rt::local!(
                    v = Self::construct_with_store_mode(
                        AccessMode::Define,
                        FeedbackNexus::get_keyed_access_store_mode(nexus),
                        string_keys_unsupported
                    )
                );
                *v
            };
        }
        if is_keyed_store_ic_kind(kind) {
            let string_keys = matches!(FeedbackNexus::get_key_type(nexus), IcCheckType::Property);
            return {
                rt::local!(
                    v = Self::construct_with_store_mode(
                        AccessMode::Store,
                        FeedbackNexus::get_keyed_access_store_mode(nexus),
                        string_keys
                    )
                );
                *v
            };
        }
        if is_store_in_array_literal_ic_kind(kind) || is_define_keyed_own_property_in_literal_kind(kind) {
            return {
                rt::local!(
                    v = Self::construct_with_store_mode(
                        AccessMode::StoreInLiteral,
                        FeedbackNexus::get_keyed_access_store_mode(nexus),
                        string_keys_unsupported
                    )
                );
                *v
            };
        }
        unreachable!()
    }

    pub unsafe fn access_mode(this: *const Self) -> AccessMode { (*this).access_mode }

    pub unsafe fn is_load(this: *const Self) -> bool {
        matches!((*this).access_mode, AccessMode::Load | AccessMode::Has)
    }

    pub unsafe fn is_store(this: *const Self) -> bool {
        matches!((*this).access_mode, AccessMode::Store | AccessMode::Define | AccessMode::StoreInLiteral)
    }

    pub unsafe fn load_mode(this: *const Self) -> KeyedAccessLoadMode {
        check!(Self::is_load(this), c"IsLoad()");
        (*this).load_mode
    }

    pub unsafe fn store_mode(this: *const Self) -> KeyedAccessStoreMode {
        check!(Self::is_store(this), c"IsStore()");
        *(*this).store_mode_value()
    }

    pub unsafe fn construct(
        this: *mut Self,
        access_mode: AccessMode,
        load_mode: KeyedAccessLoadMode,
        string_keys: bool,
    ) {
        (*this).access_mode = access_mode;
        (*this).load_mode = load_mode;
        (*this).string_keys = string_keys;
        check!(!Self::is_store(this), c"!IsStore()");
        check!(Self::is_load(this), c"IsLoad()");
    }

    pub unsafe fn construct_with_store_mode(
        this: *mut Self,
        access_mode: AccessMode,
        store_mode: KeyedAccessStoreMode,
        string_keys: bool,
    ) {
        (*this).access_mode = access_mode;
        *(*this).store_mode_value() = store_mode;
        (*this).string_keys = string_keys;
        check!(!Self::is_load(this), c"!IsLoad()");
        check!(Self::is_store(this), c"IsStore()");
    }
}

impl ElementAccessFeedback {
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        keyed_mode: *const KeyedAccessMode,
        slot_kind: FeedbackSlotKind,
    ) {
        ProcessedFeedback::construct(this as *mut ProcessedFeedback, ProcessedFeedbackKind::ElementAccess, slot_kind);
        (*this).keyed_mode = *keyed_mode;
        (*this).transition_groups = ZoneVector::new(zone);
        rt::dcheck!(
            is_keyed_load_ic_kind(slot_kind)
                || is_keyed_has_ic_kind(slot_kind)
                || is_define_keyed_own_property_in_literal_kind(slot_kind)
                || is_keyed_store_ic_kind(slot_kind)
                || is_store_in_array_literal_ic_kind(slot_kind)
                || is_define_keyed_own_ic_kind(slot_kind)
        );
    }

    pub unsafe fn has_only_string_maps(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let range = Self::transition_groups(this);
        for group in rt::each(ZoneVector::begin(range), ZoneVector::end(range)) {
            for map in rt::values(ZoneVector::begin(group), ZoneVector::end(group)) {
                if !MapRef::is_string_map(&raw const map) {
                    return false;
                }
            }
        }
        true
    }
}

impl HomomorphicPropertyAccessFeedback {
    pub unsafe fn construct(
        this: *mut Self,
        name: NameRef,
        homomorphic_array: WeakHomomorphicFixedArrayRef,
        handler: TaggedSmi,
        slot_kind: FeedbackSlotKind,
    ) {
        ProcessedFeedback::construct(
            this as *mut ProcessedFeedback,
            ProcessedFeedbackKind::HomomorphicPropertyAccess,
            slot_kind,
        );
        (*this).name = name;
        (*this).homomorphic_array = homomorphic_array;
        (*this).handler = handler;
        rt::dcheck!(is_load_ic_kind(slot_kind));
    }
}

impl MegaDOMPropertyAccessFeedback {
    pub unsafe fn construct(this: *mut Self, info_ref: FunctionTemplateInfoRef, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::construct(
            this as *mut ProcessedFeedback,
            ProcessedFeedbackKind::MegaDOMPropertyAccess,
            slot_kind,
        );
        (*this).info = info_ref;
        rt::dcheck!(is_load_ic_kind(slot_kind));
    }
}

impl NamedAccessFeedback {
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        name: NameRef,
        maps: *const ZoneVector<MapRef>,
        slot_kind: FeedbackSlotKind,
        has_deprecated_map_without_migration_target: bool,
    ) {
        Self::construct_with_handlers(
            this,
            broker,
            name,
            maps,
            &ZoneVector::<OptionalObjectRef>::new(JSHeapBroker::zone(broker)),
            slot_kind,
            has_deprecated_map_without_migration_target,
        );
    }

    pub unsafe fn construct_with_handlers(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        mut name: NameRef,
        maps: *const ZoneVector<MapRef>,
        handlers: *const ZoneVector<OptionalObjectRef>,
        slot_kind: FeedbackSlotKind,
        has_deprecated_map_without_migration_target: bool,
    ) {
        ProcessedFeedback::construct(this as *mut ProcessedFeedback, ProcessedFeedbackKind::NamedAccess, slot_kind);
        (*this).name = NameRef::unpack_if_thin(&raw mut name, broker);
        ZoneVector::construct_copy(&raw mut (*this).maps, maps);
        ZoneVector::construct_copy(&raw mut (*this).handlers, handlers);
        (*this).has_deprecated_map_without_migration_target = has_deprecated_map_without_migration_target;
        // DCHECK_EQ(maps.size(), handlers.size());
        // DCHECK(is_load_ic_kind(slot_kind) || IsSetNamedICKind(slot_kind) || is_define_named_own_ic_kind(slot_kind) ||
        //     is_keyed_load_ic_kind(slot_kind) || is_keyed_has_ic_kind(slot_kind) || is_keyed_store_ic_kind(slot_kind) ||
        //     is_store_in_array_literal_ic_kind(slot_kind) || is_define_keyed_own_property_in_literal_kind(slot_kind) ||
        //     is_define_keyed_own_ic_kind(slot_kind));
    }
}

impl JSHeapBroker {
    pub unsafe fn set_feedback(this: *mut Self, source: *const FeedbackSource, feedback: *const ProcessedFeedback) {
        check!((*source).is_valid(), c"source.IsValid()");
        let insertion =
            UnorderedMapPairZoneAllocator::<
                FeedbackSource,
                *const ProcessedFeedback,
                FeedbackSourceHash,
                FeedbackSourceEqual,
            >::insert_pair_move_2(&raw mut (*this).feedback.base, &mut pair::with_u1(*source, feedback));
        check!(insertion.second, c"insertion.second");
    }

    // DCHECK(source.is_valid());
    pub unsafe fn has_feedback(this: *const Self, source: *const FeedbackSource) -> bool {
        !eq_hash_const_iterator(
            UnorderedMapPairZoneAllocator::<
                FeedbackSource,
                *const ProcessedFeedback,
                FeedbackSourceHash,
                FeedbackSourceEqual,
            >::find(&raw const (*this).feedback.base, source),
            UnorderedMapPairZoneAllocator::end(&raw const (*this).feedback.base),
        )
    }

    pub unsafe fn get_feedback(this: *const Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        rt::dcheck!((*source).is_valid());
        let it = UnorderedMapPairZoneAllocator::<
            FeedbackSource,
            *const ProcessedFeedback,
            FeedbackSourceHash,
            FeedbackSourceEqual,
        >::find(&raw const (*this).feedback.base, source);
        let _cmp =
            cmp_ne_impl_hash_value_type(it, UnorderedMapPairZoneAllocator::end(&raw const (*this).feedback.base));
        rt::check!(_cmp, v8_fatal, c"it != feedback_.end()");
        (*it.arrow()).second
    }

    pub unsafe fn get_feedback_slot_kind(this: *const Self, source: *const FeedbackSource) -> FeedbackSlotKind {
        if Self::has_feedback(this, source) {
            return (*Self::get_feedback(this, source)).slot_kind();
        }
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                (*source).vector,
                (*source).slot,
                &Self::feedback_nexus_config(this)
            )
        );
        FeedbackNexus::kind(nexus)
    }

    pub unsafe fn feedback_is_insufficient(this: *const Self, source: *const FeedbackSource) -> bool {
        if Self::has_feedback(this, source) {
            return (*Self::get_feedback(this, source)).is_insufficient();
        }
        {
            rt::local!(t, FeedbackNexus);
            let mut t_2 = rt::room!(NexusConfig);
            FeedbackNexus::construct_with_vector(t, (*source).vector, (*source).slot, {
                t_2 = Self::feedback_nexus_config(this);
                &raw const t_2
            });
            FeedbackNexus::is_uninitialized(t)
        }
    }

    pub unsafe fn new_insufficient_feedback(this: *const Self, kind: FeedbackSlotKind) -> *const ProcessedFeedback {
        Zone::make_feedback_slot_kind::<InsufficientFeedback>(Self::zone(this), kind) as *const ProcessedFeedback
    }

    pub unsafe fn read_feedback_for_property_access(
        this: *mut Self,
        source: *const FeedbackSource,
        mode: AccessMode,
        static_name: OptionalNameRef,
        allow_homomorphic: bool,
    ) -> *const ProcessedFeedback {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                (*source).vector,
                (*source).slot,
                &Self::feedback_nexus_config(this)
            )
        );
        let kind = FeedbackNexus::kind(nexus);
        if FeedbackNexus::is_uninitialized(nexus) {
            return Self::new_insufficient_feedback(this, kind);
        }
        let mut maps = ZoneVector::<MapRef>::new(Self::zone(this));
        let mut handlers = ZoneVector::<OptionalObjectRef>::new(Self::zone(this));
        let mut has_deprecated_map_without_migration_target = false;
        FeedbackNexus::iterate_maps_with_uncleared_handler(nexus, {
            let maps = &raw mut maps;
            let handlers = &raw mut handlers;
            let has_deprecated_map_without_migration_target = &raw mut has_deprecated_map_without_migration_target;
            move |map_handle: DirectHandle<Map>, handler_obj: MaybeObjectDirectHandle| {
                let maybe_map_ref = try_make_ref::<_, MapRef>(this, map_handle.deref(), Flags::<u32, u32, u32>::new());
                if !maybe_map_ref.has_value() {
                    return;
                }
                let mut map = maybe_map_ref.value();
                // May change concurrently at any time - must be guarded by a
                // dependency if non-deprecation is important.
                if MapRef::is_deprecated(&raw const map) {
                    // TODO(ishell): support fast map updating if we enable it.
                    check!(!FlagValues::FAST_MAP_UPDATE.to_value(), c"!v8_flags.fast_map_update");
                    let mut maybe_map = MapUpdater::try_update_no_lock(
                        Self::isolate(this),
                        MapRef::object(&raw const map).deref(),
                        ConcurrencyMode::Concurrent,
                    );
                    if maybe_map.base.base.base.base.base.has_value() {
                        let maybe_updated_ref = try_make_ref::<_, MapRef>(
                            this,
                            *optional::value_mut(&raw mut maybe_map),
                            Flags::<u32, u32, u32>::new(),
                        );
                        if !maybe_updated_ref.has_value() {
                            return;
                        }
                        map = maybe_updated_ref.value();
                    } else {
                        // Couldn't update the deprecated map.
                        return;
                    }
                    if !MapRef::is_migration_target(&raw const map) {
                        // Maps are marked as migration targets only when an object
                        // migrates, so it's possible to have a deprecated map whose updated
                        // counterpart is not a migration target.
                        *has_deprecated_map_without_migration_target = true;
                    }
                }
                if MapRef::is_abandoned_prototype_map(&raw const map) {
                    return;
                }
                ZoneVector::push_back_copy(maps, &raw const map);
                let mut handler = OptionalObjectRef::new();
                if !handler_obj.is_null() {
                    handler =
                        try_make_ref_object(this, handler_obj.object().deref_object(), Flags::<u32, u32, u32>::new());
                }
                ZoneVector::push_back_copy(handlers, &raw const handler);
            }
        });
        let name: OptionalNameRef =
            if static_name.has_value() { static_name } else { Self::get_name_feedback(this, nexus) };
        if matches!(FeedbackNexus::ic_state(nexus), InlineCacheState::MEGADOM) {
            // DCHECK(maps.empty());
            let maybe_handler = FeedbackNexus::extract_mega_dom_handler(nexus);
            if maybe_handler.is_null() {
                return Self::new_insufficient_feedback(this, kind);
            }
            let mut handler = DirectHandle::from_handle(cast::<MegaDomHandler, Object, _, Handle<MegaDomHandler>>(
                maybe_handler.object(),
            ));
            if MegaDomHandler::accessor(handler.arrow().arrow().arrow(), ACQUIRE_LOAD).base.is_cleared_weak() {
                return Self::new_insufficient_feedback(this, kind);
            }
            let info = make_ref_assume_memory_fence::<FunctionTemplateInfo, _, FunctionTemplateInfoRef>(
                this,
                cast::<FunctionTemplateInfo, HeapObject, _, Tagged<FunctionTemplateInfo>>(
                    MegaDomHandler::accessor(handler.arrow().arrow().arrow(), ACQUIRE_LOAD).base.get_heap_object_weak(),
                ),
            );
            return Zone::make_mega_dom_property_access_feedback(Self::zone(this), info, kind)
                as *const ProcessedFeedback;
        }
        if allow_homomorphic && matches!(FeedbackNexus::ic_state(nexus), InlineCacheState::HOMOMORPHIC) {
            // DCHECK(maps.empty());
            let mut handler = TaggedSmi::new();
            if !try_cast_tagged_smi::<MaybeObject>(FeedbackNexus::get_feedback_extra(nexus), &raw mut handler) {
                return Self::new_insufficient_feedback(this, kind);
            }
            let mut feedback_object = TaggedHeapObject::new();
            if !FeedbackNexus::get_feedback(nexus).base.get_heap_object_if_strong::<{
                TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK
            }>(&raw mut feedback_object)
            {
                return Self::new_insufficient_feedback(this, kind);
            }
            let homomorphic_array =
                make_ref_assume_memory_fence::<WeakHomomorphicFixedArray, _, WeakHomomorphicFixedArrayRef>(
                    this,
                    cast::<WeakHomomorphicFixedArray, HeapObject, _, Tagged<WeakHomomorphicFixedArray>>(
                        feedback_object,
                    ),
                );
            return Zone::make_homomorphic_property_access_feedback(
                Self::zone(this),
                static_name.deref(),
                homomorphic_array,
                handler,
                kind,
            ) as *const ProcessedFeedback;
        }
        // If no maps were found for a non-megamorphic access, then our maps died
        // and we should soft-deopt.
        if ZoneVector::empty(&raw const maps)
            && !matches!(FeedbackNexus::ic_state(nexus), InlineCacheState::MEGAMORPHIC)
            && !matches!(FeedbackNexus::ic_state(nexus), InlineCacheState::HOMOMORPHIC)
        {
            return Self::new_insufficient_feedback(this, kind);
        }
        if name.has_value() {
            // We rely on this invariant in JSGenericLowering.
            // DCHECK_IMPLIES(maps.empty(), nexus.ic_state() == InlineCacheState::MEGAMORPHIC || nexus.ic_state() ==
            //     InlineCacheState::HOMOMORPHIC);
            // DCHECK_EQ(maps.size(), handlers.size());
            if matches!(mode, AccessMode::Load)
                && ZoneVector::size(&raw const maps) == 1
                && MapRef::instance_type(ZoneVector::index_mut(&raw mut maps, 0)) == instance_types::JS_PROXY_TYPE
                && (*ZoneVector::index_mut(&raw mut handlers, 0)).has_value()
                && ObjectRef::is_data_handler(&(*ZoneVector::index_mut(&raw mut handlers, 0)).value_object_ref())
            {
                let data_handler =
                    ObjectRef::as_data_handler(&(*ZoneVector::index_mut(&raw mut handlers, 0)).value_object_ref());
                if DataHandlerRef::is_fast_proxy_handler(&raw const data_handler) {
                    let target_map_obj =
                        DataHandlerRef::data(&raw const data_handler, this, LoadHandler::PROXY_TARGET_MAP_DATA_INDEX);
                    let handler_map_obj =
                        DataHandlerRef::data(&raw const data_handler, this, LoadHandler::PROXY_HANDLER_MAP_DATA_INDEX);
                    let trap_method =
                        DataHandlerRef::data(&raw const data_handler, this, LoadHandler::PROXY_TRAP_METHOD_DATA_INDEX);
                    let smi_handler = DataHandlerRef::data(
                        &raw const data_handler,
                        this,
                        LoadHandler::PROXY_GET_SMI_HANDLER_DATA_INDEX,
                    );
                    if target_map_obj.has_value()
                        && ObjectRef::is_map(&target_map_obj.value_object_ref())
                        && handler_map_obj.has_value()
                        && ObjectRef::is_map(&handler_map_obj.value_object_ref())
                        && trap_method.has_value()
                        && ObjectRef::is_js_function(&trap_method.value_object_ref())
                        && smi_handler.has_value()
                        && ObjectRef::is_smi(&smi_handler.value_object_ref())
                    {
                        let target_map = ObjectRef::as_map(&target_map_obj.value_object_ref());
                        let handler_map = ObjectRef::as_map(&handler_map_obj.value_object_ref());
                        if !MapRef::is_deprecated(&raw const target_map)
                            && !MapRef::is_deprecated(&raw const handler_map)
                        {
                            let count_obj = DataHandlerRef::data(
                                &raw const data_handler,
                                this,
                                LoadHandler::PROXY_COUNTER_DATA_INDEX,
                            );
                            // DCHECK(count_obj.has_value() && count_obj.value().is_smi());
                            let count = ObjectRef::as_smi(&count_obj.value_object_ref());
                            let invocation_count = FeedbackVector::invocation_count_with_relaxed_load_tag(
                                FeedbackNexus::vector(nexus).arrow(),
                                RELAXED_LOAD,
                            );
                            let frequency = count as f32 / invocation_count.max(1) as f32;
                            let object = Self::zone(this);
                            let mut t = name.arrow();
                            let a = NameRef::unpack_if_thin(ArrowOperatorHelper::arrow(&raw mut t), this);
                            let p = ZoneVector::index_mut(&raw mut maps, 0);
                            let a_2 = trap_method.deref_object_ref();
                            let a_3 = ObjectRef::as_smi(&smi_handler.value_object_ref());
                            return Zone::make_proxy_feedback(
                                object,
                                a,
                                *p,
                                target_map,
                                handler_map,
                                a_2,
                                a_3,
                                frequency,
                                kind,
                            ) as *const ProcessedFeedback;
                        }
                    }
                }
            }
            Zone::make_named_access_feedback_optional_object_ref(
                Self::zone(this),
                this,
                name.deref(),
                &raw const maps,
                &raw const handlers,
                kind,
                has_deprecated_map_without_migration_target,
            ) as *const ProcessedFeedback
        } else if matches!(FeedbackNexus::get_key_type(nexus), IcCheckType::Element)
            && !ZoneVector::empty(&raw const maps)
        {
            Self::process_feedback_maps_for_element_access(
                this,
                &raw mut maps,
                &KeyedAccessMode::from_nexus(nexus),
                kind,
            ) as *const ProcessedFeedback
        } else if FeedbackNexus::is_one_map_many_names(nexus) && ZoneVector::size(&raw const maps) == 1 {
            Self::process_feedback_maps_for_keyed_property_access(
                this,
                &raw mut maps,
                &KeyedAccessMode::from_nexus(nexus),
                kind,
            ) as *const ProcessedFeedback
        } else {
            // No actionable feedback.
            // DCHECK(maps.empty());
            rt::dcheck!(matches!(FeedbackNexus::ic_state(nexus), InlineCacheState::MEGAMORPHIC));
            // TODO(neis): Using ElementAccessFeedback here is kind of an abuse.
            Zone::make_element_access_feedback(
                Self::zone(this),
                Self::zone(this),
                &KeyedAccessMode::from_nexus(nexus),
                kind,
            ) as *const ProcessedFeedback
        }
    }

    pub unsafe fn read_feedback_for_global_access(
        this: *mut Self,
        broker: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                (*source).vector,
                (*source).slot,
                &Self::feedback_nexus_config(this)
            )
        );
        rt::dcheck!(
            matches!(FeedbackNexus::kind(nexus), FeedbackSlotKind::LoadGlobalInsideTypeof)
                || matches!(FeedbackNexus::kind(nexus), FeedbackSlotKind::LoadGlobalNotInsideTypeof)
                || matches!(FeedbackNexus::kind(nexus), FeedbackSlotKind::StoreGlobalSloppy)
                || matches!(FeedbackNexus::kind(nexus), FeedbackSlotKind::StoreGlobalStrict)
        );
        if FeedbackNexus::is_uninitialized(nexus) {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        if !matches!(FeedbackNexus::ic_state(nexus), InlineCacheState::MONOMORPHIC)
            || FeedbackNexus::get_feedback(nexus).base.is_cleared_weak()
        {
            return Zone::make_feedback_slot_kind::<GlobalAccessFeedback>(Self::zone(this), FeedbackNexus::kind(nexus))
                as *const ProcessedFeedback;
        }
        let feedback_value = Self::canonical_persistent_handle_object(
            this,
            FeedbackNexus::get_feedback(nexus).base.get_heap_object_or_smi(),
        );
        if is_smi_object(feedback_value.deref_object()) {
            // The wanted name belongs to a script-scope variable and the feedback
            // tells us where to find its value.
            let number: i32 = rt::f64_to_i32(Object::number_value_object(feedback_value.deref_object()));
            let script_context_index = BitField::<u32, 0, 12, u32>::decode::<
                { BitField::<u32, 0, 12, u32>::MASK_U32 },
                { BIT_FIELD_SHIFT_0 },
            >(number as u32);
            let context_slot_index = BitField::<u32, 12, 18, u32>::decode::<
                { BitField::<u32, 12, 18, u32>::MASK_U32 },
                { BIT_FIELD_SHIFT_12 },
            >(number as u32) as i32;
            let context = make_ref_assume_memory_fence::<Context, _, ContextRef>(
                this,
                ScriptContextTable::get_with_tag(
                    ScriptContextTableRef::object(&NativeContextRef::script_context_table(
                        &Self::target_native_context(this),
                        broker,
                    ))
                    .arrow()
                    .arrow(),
                    script_context_index,
                    ACQUIRE_LOAD,
                ),
            );
            let contents = ContextRef::get(&raw const context, broker, context_slot_index);
            if contents.has_value() {
                check!(
                    !ObjectRef::is_tdz_hole(ArrowOperatorHelper::arrow(&mut contents.arrow_object_ref())),
                    c"!contents->IsTdzHole()"
                );
            }
            // Lexical script-context const slots can be mutated via the debugger.
            let immutable = <BitField<bool, 30, 1>>::decode::<{ <BitField<bool, 30, 1>>::MASK_BOOL }>(number as u32)
                && !Isolate::is_context_slot_not_assigned_unreliable(Self::isolate(this));
            return Zone::make_global_access_feedback_context_ref(
                Self::zone(this),
                context,
                context_slot_index,
                immutable,
                FeedbackNexus::kind(nexus),
            ) as *const ProcessedFeedback;
        }
        check!(is_property_cell(feedback_value.deref_object()), c"IsPropertyCell(*feedback_value)");
        // The wanted name belongs (or did belong) to a property on the global
        // object and the feedback is the cell holding its value.
        Zone::make_global_access_feedback_property_cell_ref(
            Self::zone(this),
            make_ref_assume_memory_fence_handle(
                this,
                cast::<PropertyCell, Object, _, Handle<PropertyCell>>(feedback_value),
            ),
            FeedbackNexus::kind(nexus),
        ) as *const ProcessedFeedback
    }

    pub unsafe fn read_feedback_for_binary_operation(
        this: *const Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                (*source).vector,
                (*source).slot,
                &Self::feedback_nexus_config(this)
            )
        );
        if FeedbackNexus::is_uninitialized(nexus) {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        let hint = FeedbackNexus::get_binary_operation_feedback(nexus);
        rt::dcheck!(!matches!(hint, BinaryOperationHint::None)); // Not uninitialized.
        Zone::make_feedback_slot_kind_2::<BinaryOperationFeedback, _>(
            Self::zone(this),
            hint,
            FeedbackNexus::kind(nexus),
        ) as *const ProcessedFeedback
    }

    pub unsafe fn read_feedback_for_type_of(
        this: *const Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                (*source).vector,
                (*source).slot,
                &Self::feedback_nexus_config(this)
            )
        );
        if FeedbackNexus::is_uninitialized(nexus) {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        Zone::make_feedback_slot_kind_2::<TypeOfOpFeedback, _>(
            Self::zone(this),
            FeedbackNexus::get_type_of_feedback(nexus),
            FeedbackNexus::kind(nexus),
        ) as *const ProcessedFeedback
    }

    pub unsafe fn read_feedback_for_compare_operation(
        this: *const Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                (*source).vector,
                (*source).slot,
                &Self::feedback_nexus_config(this)
            )
        );
        if FeedbackNexus::is_uninitialized(nexus) {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        let hint = FeedbackNexus::get_compare_operation_feedback(nexus);
        rt::dcheck!(!matches!(hint, CompareOperationHint::None)); // Not uninitialized.
        Zone::make_feedback_slot_kind_2::<CompareOperationFeedback, _>(
            Self::zone(this),
            hint,
            FeedbackNexus::kind(nexus),
        ) as *const ProcessedFeedback
    }

    pub unsafe fn read_feedback_for_for_in(
        this: *const Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                (*source).vector,
                (*source).slot,
                &Self::feedback_nexus_config(this)
            )
        );
        if FeedbackNexus::is_uninitialized(nexus) {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        let hint = FeedbackNexus::get_for_in_feedback(nexus);
        rt::dcheck!(!matches!(hint, ForInHint::None)); // Not uninitialized.
        Zone::make_feedback_slot_kind_2::<ForInFeedback, _>(Self::zone(this), hint, FeedbackNexus::kind(nexus))
            as *const ProcessedFeedback
    }

    pub unsafe fn read_feedback_for_instance_of(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                (*source).vector,
                (*source).slot,
                &Self::feedback_nexus_config(this)
            )
        );
        if FeedbackNexus::is_uninitialized(nexus) {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        let mut optional_constructor = OptionalJSObjectRef::new();
        let maybe_constructor = FeedbackNexus::get_constructor_feedback(nexus);
        let mut constructor = DirectHandle::<JSObject>::new();
        if maybe_constructor.to_handle(&raw mut constructor) {
            // Written by generated code so this needs TryMakeRef.
            optional_constructor =
                try_make_ref::<_, JSObjectRef>(this, constructor.deref(), Flags::<u32, u32, u32>::new());
        }
        Zone::make_feedback_slot_kind_2::<InstanceOfFeedback, _>(
            Self::zone(this),
            optional_constructor,
            FeedbackNexus::kind(nexus),
        ) as *const ProcessedFeedback
    }

    pub unsafe fn read_feedback_for_jump_loop(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                (*source).vector,
                (*source).slot,
                &Self::feedback_nexus_config(this)
            )
        );
        if FeedbackNexus::is_uninitialized(nexus) {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        let mode = FeedbackNexus::get_speculation_mode(nexus);
        Zone::make_feedback_slot_kind_2::<JumpLoopFeedback, _>(Self::zone(this), mode, FeedbackNexus::kind(nexus))
            as *const ProcessedFeedback
    }

    /// Bottleneck FeedbackNexus access here, for storage in the broker
    /// or on-the-fly usage elsewhere in the compiler.
    pub unsafe fn read_feedback_for_array_or_object_literal(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                (*source).vector,
                (*source).slot,
                &Self::feedback_nexus_config(this)
            )
        );
        if FeedbackNexus::is_uninitialized(nexus) {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        let mut object = TaggedHeapObject::new();
        if !FeedbackNexus::get_feedback(nexus).base.get_heap_object_with_result_weak(&raw mut object) {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        // Written by generated code so this needs TryMakeRef.
        let site = try_make_ref::<_, AllocationSiteRef>(
            this,
            cast::<AllocationSite, HeapObject, _, Tagged<AllocationSite>>(object),
            Flags::<u32, u32, u32>::new(),
        );
        if !site.has_value() {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        Zone::make_feedback_slot_kind_2::<LiteralFeedback, _>(
            Self::zone(this),
            site.deref(),
            FeedbackNexus::kind(nexus),
        ) as *const ProcessedFeedback
    }

    pub unsafe fn read_feedback_for_regexp_literal(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                (*source).vector,
                (*source).slot,
                &Self::feedback_nexus_config(this)
            )
        );
        if FeedbackNexus::is_uninitialized(nexus) {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        let mut object = TaggedHeapObject::new();
        if !FeedbackNexus::get_feedback(nexus).base.get_heap_object_with_result_weak(&raw mut object) {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        let boilerplate =
            make_ref_assume_memory_fence::<RegExpBoilerplateDescription, _, RegExpBoilerplateDescriptionRef>(
                this,
                cast::<RegExpBoilerplateDescription, HeapObject, _, Tagged<RegExpBoilerplateDescription>>(object),
            );
        Zone::make_feedback_slot_kind_2::<RegExpLiteralFeedback, _>(
            Self::zone(this),
            boilerplate,
            FeedbackNexus::kind(nexus),
        ) as *const ProcessedFeedback
    }

    pub unsafe fn read_feedback_for_template_object(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                (*source).vector,
                (*source).slot,
                &Self::feedback_nexus_config(this)
            )
        );
        if FeedbackNexus::is_uninitialized(nexus) {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        let mut object = TaggedHeapObject::new();
        if !FeedbackNexus::get_feedback(nexus).base.get_heap_object_with_result_weak(&raw mut object) {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        // Written by generated code so this needs TryMakeRef.
        let array = try_make_ref::<_, JSArrayRef>(
            this,
            cast::<JSArray, HeapObject, _, Tagged<JSArray>>(object),
            Flags::<u32, u32, u32>::new(),
        );
        if !array.has_value() {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        Zone::make_feedback_slot_kind_2::<TemplateObjectFeedback, _>(
            Self::zone(this),
            array.deref(),
            FeedbackNexus::kind(nexus),
        ) as *const ProcessedFeedback
    }

    pub unsafe fn read_feedback_for_call(this: *mut Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                (*source).vector,
                (*source).slot,
                &Self::feedback_nexus_config(this)
            )
        );
        if FeedbackNexus::is_uninitialized(nexus) {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        let mut target_ref = OptionalHeapObjectRef::new();
        let maybe_target = FeedbackNexus::get_feedback(nexus);
        let mut target_object = TaggedHeapObject::new();
        // Eval mutates the context on the function, so block specializing for
        // these functions to avoid accidentally inlining the context as a
        // constant.
        if maybe_target.base.get_heap_object_with_result_weak(&raw mut target_object)
            && (!is_js_function_heap_object(target_object)
                || SharedFunctionInfo::function_literal_id(
                    JSFunction::shared(cast::<JSFunction, HeapObject, _, Tagged<JSFunction>>(target_object).arrow())
                        .arrow(),
                    RELAXED_LOAD,
                ) != 0)
        {
            target_ref = try_make_ref_heap_object(this, target_object, Flags::<u32, u32, u32>::new());
        }
        let frequency = FeedbackNexus::compute_call_frequency(nexus);
        let mode = FeedbackNexus::get_speculation_mode(nexus);
        let mut content = CallFeedbackContent::Target;
        if target_ref.has_value()
            && MapRef::is_callable(&HeapObjectRef::map(ArrowOperatorHelper::arrow(&mut target_ref.arrow()), this))
        {
            // DCHECK(target_ref->is_js_function() || target_ref->is_js_bound_function());
            content = FeedbackNexus::get_call_feedback_content(nexus);
        }
        Zone::make_call_feedback(Self::zone(this), target_ref, frequency, mode, content, FeedbackNexus::kind(nexus))
            as *const ProcessedFeedback
    }

    /// Binary, comparison and for-in hints can be fully expressed via
    /// an enum. Insufficient feedback is signaled by <Hint enum>::kNone.
    pub unsafe fn get_feedback_for_binary_operation(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> BinaryOperationHint {
        let feedback = Self::process_feedback_for_binary_operation(this, source);
        if (*feedback).is_insufficient() {
            BinaryOperationHint::None
        } else {
            (*ProcessedFeedback::as_binary_operation(feedback)).base.value()
        }
    }

    pub unsafe fn get_feedback_for_type_of(this: *mut Self, source: *const FeedbackSource) -> TypeOfFeedbackResult {
        let feedback = Self::process_feedback_for_type_of(this, source);
        if (*feedback).is_insufficient() {
            TypeOfFeedback::NONE
        } else {
            (*ProcessedFeedback::as_type_of(feedback)).base.value()
        }
    }

    pub unsafe fn get_feedback_for_compare_operation(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> CompareOperationHint {
        let feedback = Self::process_feedback_for_compare_operation(this, source);
        if (*feedback).is_insufficient() {
            CompareOperationHint::None
        } else {
            (*ProcessedFeedback::as_compare_operation(feedback)).base.value()
        }
    }

    pub unsafe fn get_feedback_for_for_in(this: *mut Self, source: *const FeedbackSource) -> ForInHint {
        let feedback = Self::process_feedback_for_for_in(this, source);
        if (*feedback).is_insufficient() {
            ForInHint::None
        } else {
            (*ProcessedFeedback::as_for_in(feedback)).base.value()
        }
    }

    pub unsafe fn get_feedback_for_jump_loop(this: *mut Self, source: *const FeedbackSource) -> SpeculationMode {
        let feedback = Self::process_feedback_for_jump_loop(this, source);
        if (*feedback).is_insufficient() {
            SpeculationMode::AllowSpeculation
        } else {
            (*ProcessedFeedback::as_jump_loop(feedback)).base.value()
        }
    }

    pub unsafe fn get_feedback_for_array_or_object_literal(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        if Self::has_feedback(this, source) {
            return Self::get_feedback(this, source);
        }
        let feedback = Self::read_feedback_for_array_or_object_literal(this, source);
        Self::set_feedback(this, source, feedback);
        feedback
    }

    pub unsafe fn get_feedback_for_regexp_literal(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        if Self::has_feedback(this, source) {
            return Self::get_feedback(this, source);
        }
        let feedback = Self::read_feedback_for_regexp_literal(this, source);
        Self::set_feedback(this, source, feedback);
        feedback
    }

    pub unsafe fn get_feedback_for_template_object(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        if Self::has_feedback(this, source) {
            return Self::get_feedback(this, source);
        }
        let feedback = Self::read_feedback_for_template_object(this, source);
        Self::set_feedback(this, source, feedback);
        feedback
    }

    pub unsafe fn process_feedback_for_type_of(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        if Self::has_feedback(this, source) {
            return Self::get_feedback(this, source);
        }
        let feedback = Self::read_feedback_for_type_of(this, source);
        Self::set_feedback(this, source, feedback);
        feedback
    }

    pub unsafe fn process_feedback_for_binary_operation(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        if Self::has_feedback(this, source) {
            return Self::get_feedback(this, source);
        }
        let feedback = Self::read_feedback_for_binary_operation(this, source);
        Self::set_feedback(this, source, feedback);
        feedback
    }

    pub unsafe fn process_feedback_for_compare_operation(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        if Self::has_feedback(this, source) {
            return Self::get_feedback(this, source);
        }
        let feedback = Self::read_feedback_for_compare_operation(this, source);
        Self::set_feedback(this, source, feedback);
        feedback
    }

    pub unsafe fn process_feedback_for_for_in(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        if Self::has_feedback(this, source) {
            return Self::get_feedback(this, source);
        }
        let feedback = Self::read_feedback_for_for_in(this, source);
        Self::set_feedback(this, source, feedback);
        feedback
    }

    pub unsafe fn get_feedback_for_property_access(
        this: *mut Self,
        source: *const FeedbackSource,
        mode: AccessMode,
        static_name: OptionalNameRef,
        allow_homomorphic: bool,
    ) -> *const ProcessedFeedback {
        if Self::has_feedback(this, source) {
            return Self::get_feedback(this, source);
        }
        let feedback = Self::read_feedback_for_property_access(this, source, mode, static_name, allow_homomorphic);
        Self::set_feedback(this, source, feedback);
        feedback
    }

    pub unsafe fn get_feedback_for_instance_of(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        if Self::has_feedback(this, source) {
            return Self::get_feedback(this, source);
        }
        let feedback = Self::read_feedback_for_instance_of(this, source);
        Self::set_feedback(this, source, feedback);
        feedback
    }

    pub unsafe fn process_feedback_for_jump_loop(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        if Self::has_feedback(this, source) {
            return Self::get_feedback(this, source);
        }
        let feedback = Self::read_feedback_for_jump_loop(this, source);
        Self::set_feedback(this, source, feedback);
        feedback
    }

    pub unsafe fn get_feedback_for_call(this: *mut Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        if Self::has_feedback(this, source) {
            let feedback = Self::get_feedback(this, source);
            if matches!((*feedback).kind(), ProcessedFeedbackKind::Proxy) {
                let proxy = ProcessedFeedback::as_proxy(feedback);
                return Zone::make_call_feedback(
                    Self::zone(this),
                    OptionalHeapObjectRef::from_ref_heap_object_ref(ObjectRef::as_heap_object(
                        &ProxyFeedback::trap_method(proxy),
                    )),
                    ProxyFeedback::frequency(proxy),
                    SpeculationMode::DisallowSpeculation,
                    CallFeedbackContent::Target,
                    FeedbackSlotKind::Call,
                ) as *const ProcessedFeedback;
            }
            return feedback;
        }
        let feedback = Self::read_feedback_for_call(this, source);
        Self::set_feedback(this, source, feedback);
        feedback
    }

    pub unsafe fn get_feedback_for_global_access(
        this: *mut Self,
        source: *const FeedbackSource,
    ) -> *const ProcessedFeedback {
        if Self::has_feedback(this, source) {
            return Self::get_feedback(this, source);
        }
        let feedback = Self::read_feedback_for_global_access(this, this, source);
        Self::set_feedback(this, source, feedback);
        feedback
    }

    pub unsafe fn process_feedback_maps_for_keyed_property_access(
        this: *mut Self,
        maps: *mut ZoneVector<MapRef>,
        keyed_mode: *const KeyedAccessMode,
        slot_kind: FeedbackSlotKind,
    ) -> *const ElementAccessFeedback {
        // DCHECK_EQ(maps.size(), 1);
        // DCHECK(keyed_mode.string_keys());
        let result = Zone::make_element_access_feedback(Self::zone(this), Self::zone(this), keyed_mode, slot_kind);
        ElementAccessFeedback::add_group(
            result,
            &mut ZoneVector::with_size_and_def(1, *ZoneVector::index_mut(maps, 0), Self::zone(this)),
        );
        result
    }

    pub unsafe fn process_feedback_maps_for_element_access(
        this: *mut Self,
        maps: *mut ZoneVector<MapRef>,
        keyed_mode: *const KeyedAccessMode,
        slot_kind: FeedbackSlotKind,
    ) -> *const ElementAccessFeedback {
        // DCHECK(!maps.empty());
        // DCHECK(!keyed_mode.string_keys());
        // Collect possible transition targets.
        rt::object!(
            MapHandles,
            possible_transition_targets = MapHandles::construct::<Isolate, { INLINE_SIZE_4 }>(Self::isolate(this))
        );
        MapHandles::reserve(possible_transition_targets, ZoneVector::size(maps));
        for map in rt::each(ZoneVector::begin_mut(maps), ZoneVector::end_mut(maps)) {
            if MapRef::can_inline_element_access(map)
                && is_fast_elements_kind(MapRef::elements_kind(map))
                && get_initial_fast_elements_kind() != MapRef::elements_kind(map)
            {
                MapHandles::push_back(possible_transition_targets, DirectHandle::from_handle(MapRef::object(map)));
            }
        }
        rt::object!(transition_groups = ZoneMapMapRefZoneVector::construct(Self::zone(this)));
        // Separate the actual receiver maps and the possible transition sources.
        for map in rt::values(ZoneVector::begin_mut(maps), ZoneVector::end_mut(maps)) {
            let mut transition_target = <Tagged<Map>>::new();
            // Don't generate elements kind transitions from stable maps.
            if !MapRef::is_stable(&raw const map) {
                // The lock is needed for unused_property_fields (called deep inside
                // find_elements_kind_transitioned_map).
                rt::object!(mumd_scope = MapUpdaterGuardIfNeeded::construct(this));
                transition_target = Map::find_elements_kind_transitioned_map(
                    MapRef::object(&raw const map).arrow().arrow(),
                    Self::isolate(this),
                    span::from_value_ref(possible_transition_targets),
                    ConcurrencyMode::Concurrent,
                );
            }
            if transition_target.base.is_null() {
                let mut group = ZoneVector::with_size_and_def(1, map, Self::zone(this));
                {
                    rt::local!(pair<MapRef, ZoneVector<MapRef>>, t = pair::<MapRef, ZoneVector<MapRef>>::construct_with_u1_ref::<0>(map, &raw mut group));
                    MapMapRefZoneVector::insert_pair_2::<(), ()>(transition_groups as *mut MapMapRefZoneVector, t);
                }
            } else {
                let target = make_ref_assume_memory_fence::<Map, _, MapRef>(this, transition_target);
                let mut new_group = ZoneVector::with_size_and_def(1, target, Self::zone(this));
                let actual_group: *mut ZoneVector<MapRef> = {
                    rt::local!(pair<MapRef, ZoneVector<MapRef>>, t = pair::<MapRef, ZoneVector<MapRef>>::construct_with_u1_ref::<0>(target, &raw mut new_group));
                    &raw mut (*__map_iterator::arrow(
                        &MapMapRefZoneVector::insert_pair_2::<(), ()>(transition_groups as *mut MapMapRefZoneVector, t)
                            .first,
                    ))
                    .second
                };
                ZoneVector::push_back_copy(actual_group, &raw const map);
            }
        }
        let result = Zone::make_element_access_feedback(Self::zone(this), Self::zone(this), keyed_mode, slot_kind);
        let mut begin = MapMapRefZoneVector::begin_mut(transition_groups as *mut MapMapRefZoneVector);
        let end = MapMapRefZoneVector::end_mut(transition_groups as *mut MapMapRefZoneVector);
        while ne(begin, end) {
            let entry = __map_iterator::deref(&raw const begin);
            ElementAccessFeedback::add_group(result, &raw mut (*entry).second);
            __map_iterator::inc(&raw mut begin);
        }
        check!(
            !ZoneVector::empty(ElementAccessFeedback::transition_groups(result)),
            c"!result->transition_groups().empty()"
        );
        result
    }
}

impl ElementAccessFeedback {
    pub unsafe fn add_group(this: *mut Self, group: *mut ZoneVector<MapRef>) {
        check!(!ZoneVector::empty(group), c"!group.empty()");
        ZoneVector::push_back_3(&raw mut (*this).transition_groups, group);
    }
}

impl JSHeapBroker {
    pub unsafe fn get_name_feedback(this: *mut Self, nexus: *const FeedbackNexus) -> OptionalNameRef {
        let raw_name = FeedbackNexus::get_name(nexus);
        if raw_name.base.is_null() {
            return OptionalNameRef::from_nullopt_t(NULLOPT);
        }
        OptionalNameRef::from_ref_name_ref(make_ref_assume_memory_fence::<Name, _, _>(this, raw_name))
    }

    pub unsafe fn get_property_access_info(
        ret: *mut PropertyAccessInfo,
        this: *mut Self,
        map: MapRef,
        name: NameRef,
        access_mode: AccessMode,
        handler: OptionalObjectRef,
    ) {
        rt::dcheck!(!(*this).dependencies.is_null());
        // Only include handler in the cache key for dictionary map loads.
        // For everything else, the handler doesn't affect the resulting
        // PropertyAccessInfo, and including it would cause a cache explosion.
        let cache_handler: OptionalObjectRef =
            if MapRef::is_dictionary_map(&raw const map) && matches!(access_mode, AccessMode::Load) {
                handler
            } else {
                OptionalObjectRef::from_nullopt_t(NULLOPT)
            };
        let mut target = PropertyAccessTarget { map, name, mode: access_mode, handler: cache_handler };
        let it = UnorderedMapPairZoneAllocator::<
            PropertyAccessTarget,
            PropertyAccessInfo,
            PropertyAccessTargetHash,
            PropertyAccessTargetEqual,
        >::find_mut_3(&raw mut (*this).property_access_infos.base, &raw const target);
        if !unordered_map::eq(it, UnorderedMapPairZoneAllocator::end_mut(&raw mut (*this).property_access_infos.base)) {
            PropertyAccessInfo::construct_copy(ret, &raw const (*it.arrow()).second);
            return;
        }
        rt::local!(factory = AccessInfoFactory::construct(this, Self::zone(this)));
        AccessInfoFactory::compute_property_access_info(ret, factory, map, name, access_mode, handler);
        if Self::tracing_enabled(this) && V8_FLAGS.trace_heap_broker_verbose.to_value() {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::construct(t.p());
                shl_4(
                    shl_map_ref(
                        shl(
                            shl_name_ref(
                                shl(
                                    shl_3(
                                        shl(
                                            shl_string_2(t.live(), {
                                                Self::trace(t_2.p(), this);
                                                t_2.live()
                                            }),
                                            rt::literal(b"Storing PropertyAccessInfo for \0"),
                                        ),
                                        access_mode,
                                    ),
                                    rt::literal(b" of property \0"),
                                ),
                                name,
                            ),
                            rt::literal(b" on map \0"),
                        ),
                        map,
                    ),
                    b'\n' as i8,
                );
            }
        }
        {
            rt::local!(
                t = pair::<PropertyAccessTarget, PropertyAccessInfo>::construct_with_u1_property_access_target(
                    &raw mut target,
                    ret
                )
            );
            UnorderedMapPairZoneAllocator::<
                PropertyAccessTarget,
                PropertyAccessInfo,
                PropertyAccessTargetHash,
                PropertyAccessTargetEqual,
            >::insert(&raw mut (*this).property_access_infos.base, t);
        }
    }
}

impl ProcessedFeedback {
    pub unsafe fn as_type_of(this: *const Self) -> *const TypeOfOpFeedback {
        let _cmp = cmp_eq_impl_processed_feedback_kind(ProcessedFeedbackKind::TypeOf, (*this).kind());
        rt::check!(_cmp, v8_fatal, c"kTypeOf == kind()");
        this as *const TypeOfOpFeedback
    }

    pub unsafe fn as_binary_operation(this: *const Self) -> *const BinaryOperationFeedback {
        let _cmp = cmp_eq_impl_processed_feedback_kind(ProcessedFeedbackKind::BinaryOperation, (*this).kind());
        rt::check!(_cmp, v8_fatal, c"kBinaryOperation == kind()");
        this as *const BinaryOperationFeedback
    }

    pub unsafe fn as_call(this: *const Self) -> *const CallFeedback {
        let _cmp = cmp_eq_impl_processed_feedback_kind(ProcessedFeedbackKind::Call, (*this).kind());
        rt::check!(_cmp, v8_fatal, c"kCall == kind()");
        this as *const CallFeedback
    }

    pub unsafe fn as_compare_operation(this: *const Self) -> *const CompareOperationFeedback {
        let _cmp = cmp_eq_impl_processed_feedback_kind(ProcessedFeedbackKind::CompareOperation, (*this).kind());
        rt::check!(_cmp, v8_fatal, c"kCompareOperation == kind()");
        this as *const CompareOperationFeedback
    }

    pub unsafe fn as_element_access(this: *const Self) -> *const ElementAccessFeedback {
        let _cmp = cmp_eq_impl_processed_feedback_kind(ProcessedFeedbackKind::ElementAccess, (*this).kind());
        rt::check!(_cmp, v8_fatal, c"kElementAccess == kind()");
        this as *const ElementAccessFeedback
    }

    pub unsafe fn as_for_in(this: *const Self) -> *const ForInFeedback {
        let _cmp = cmp_eq_impl_processed_feedback_kind(ProcessedFeedbackKind::ForIn, (*this).kind());
        rt::check!(_cmp, v8_fatal, c"kForIn == kind()");
        this as *const ForInFeedback
    }

    pub unsafe fn as_global_access(this: *const Self) -> *const GlobalAccessFeedback {
        let _cmp = cmp_eq_impl_processed_feedback_kind(ProcessedFeedbackKind::GlobalAccess, (*this).kind());
        rt::check!(_cmp, v8_fatal, c"kGlobalAccess == kind()");
        this as *const GlobalAccessFeedback
    }

    pub unsafe fn as_instance_of(this: *const Self) -> *const InstanceOfFeedback {
        let _cmp = cmp_eq_impl_processed_feedback_kind(ProcessedFeedbackKind::InstanceOf, (*this).kind());
        rt::check!(_cmp, v8_fatal, c"kInstanceOf == kind()");
        this as *const InstanceOfFeedback
    }

    pub unsafe fn as_jump_loop(this: *const Self) -> *const JumpLoopFeedback {
        let _cmp = cmp_eq_impl_processed_feedback_kind(ProcessedFeedbackKind::JumpLoop, (*this).kind());
        rt::check!(_cmp, v8_fatal, c"kJumpLoop == kind()");
        this as *const JumpLoopFeedback
    }

    pub unsafe fn as_named_access(this: *const Self) -> *const NamedAccessFeedback {
        let _cmp = cmp_eq_impl_processed_feedback_kind(ProcessedFeedbackKind::NamedAccess, (*this).kind());
        rt::check!(_cmp, v8_fatal, c"kNamedAccess == kind()");
        this as *const NamedAccessFeedback
    }

    pub unsafe fn as_proxy(this: *const Self) -> *const ProxyFeedback {
        let _cmp = cmp_eq_impl_processed_feedback_kind(ProcessedFeedbackKind::Proxy, (*this).kind());
        rt::check!(_cmp, v8_fatal, c"kProxy == kind()");
        this as *const ProxyFeedback
    }

    pub unsafe fn as_homomorphic_property_access(this: *const Self) -> *const HomomorphicPropertyAccessFeedback {
        let _cmp =
            cmp_eq_impl_processed_feedback_kind(ProcessedFeedbackKind::HomomorphicPropertyAccess, (*this).kind());
        rt::check!(_cmp, v8_fatal, c"kHomomorphicPropertyAccess == kind()");
        this as *const HomomorphicPropertyAccessFeedback
    }

    pub unsafe fn as_mega_dom_property_access(this: *const Self) -> *const MegaDOMPropertyAccessFeedback {
        let _cmp = cmp_eq_impl_processed_feedback_kind(ProcessedFeedbackKind::MegaDOMPropertyAccess, (*this).kind());
        rt::check!(_cmp, v8_fatal, c"kMegaDOMPropertyAccess == kind()");
        this as *const MegaDOMPropertyAccessFeedback
    }

    pub unsafe fn as_literal(this: *const Self) -> *const LiteralFeedback {
        let _cmp = cmp_eq_impl_processed_feedback_kind(ProcessedFeedbackKind::Literal, (*this).kind());
        rt::check!(_cmp, v8_fatal, c"kLiteral == kind()");
        this as *const LiteralFeedback
    }

    pub unsafe fn as_regexp_literal(this: *const Self) -> *const RegExpLiteralFeedback {
        let _cmp = cmp_eq_impl_processed_feedback_kind(ProcessedFeedbackKind::RegExpLiteral, (*this).kind());
        rt::check!(_cmp, v8_fatal, c"kRegExpLiteral == kind()");
        this as *const RegExpLiteralFeedback
    }

    pub unsafe fn as_template_object(this: *const Self) -> *const TemplateObjectFeedback {
        let _cmp = cmp_eq_impl_processed_feedback_kind(ProcessedFeedbackKind::TemplateObject, (*this).kind());
        rt::check!(_cmp, v8_fatal, c"kTemplateObject == kind()");
        this as *const TemplateObjectFeedback
    }
}
