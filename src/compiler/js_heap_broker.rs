// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-heap-broker-inl.h, src/compiler/js-heap-broker.cc, src/compiler/js-heap-broker.h

use crate::instance_types;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::unordered_map;
use crate::lib::map::{MapMapRefZoneVector, __map_iterator, ne};
use crate::lib::memory::{UniquePtrCanonicalHandlesMap, UniquePtrPersistentHandles, make_unique};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseUnparkedScope, optional, optional_2};
use crate::lib::ostream::{basic_ostream, print_str, shl, shl_2, shl_3, shl_4};
use crate::lib::span::span;
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::tree::{TreeIteratorMapRefZoneVector, __tree_node};
use crate::lib::unordered_map::{UnorderedMapProcessedFeedback, UnorderedMapPropertyAccessInfo, eq_hash_const_iterator};
use crate::lib::utility::{PairMapRefConst, pair, swap_ref};
use crate::opaque::ValueTypeMapRefZoneVector;
use crate::src::base::flags;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_12, BIT_FIELD_SHIFT_30, BitFieldBool30, BitFieldU32_0_12, BitFieldU32_12,
};
use crate::src::base::flags::FlagsFooEnum;
use crate::src::base::hashing::Hasher;
use crate::src::base::logging::{check, cmp_ne_impl_hash_value_type, unreachable, v8_fatal};
use crate::src::base::platform::mutex::Mutex;
use crate::src::codegen::optimized_compilation_info::{CanonicalHandles, DetachCanonicalHandles, OptimizedCompilationInfo};
use crate::src::common::globals::{
    ACQUIRE_LOAD, CallFeedbackContent, ConcurrencyMode, HeapObjectReferenceType, IcCheckType, InlineCacheState,
    KeyedAccessLoadMode, KeyedAccessStoreMode, PtrComprCageBase, RELAXED_LOAD, SpeculationMode, TypeOfFeedback,
    TypeOfFeedbackResult,
};
use crate::src::compiler::heap_refs;
use crate::src::compiler::access_info::{AccessInfoFactory, PropertyAccessInfo};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::{
    AccessMode, AllocationSiteRef, ArrayBoilerplateDescriptionRef, ArrowOperatorHelper, CellRef, ContextCellRef,
    ContextRef, DataHandlerRef, DescriptorArrayRef, FeedbackCellRef, FixedArrayRef, FunctionTemplateInfoRef,
    HeapNumberRef, HeapObjectRef, InternalizedStringRef, JSArrayRef, JSFunctionData, JSObjectRef, JSReceiverRef,
    MapRef, NameRef, NativeContextRef, New, ObjectBoilerplateDescriptionRef, ObjectData, ObjectRef, OptionalRef,
    PropertyCellRef, RegExpBoilerplateDescriptionRef, ScopeInfoRef, ScriptContextTableRef, StringRef, SymbolRef,
    WeakHomomorphicFixedArrayRef, eq,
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
use crate::src::copies::lib::ostream::{endl, shl_map_ref, shl_name_ref, shl_string_2, shl_void};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, DirectHandleSmallVector, Handle};
use crate::src::handles::maybe_handles::MaybeObjectDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::{ParkedMutexGuardIf, UnparkedScope};
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::InterceptorInfo;
use crate::src::objects::casting::{
    CastTraitsHeapObject, cast, try_cast, try_cast_smi, try_cast_tagged, try_cast_tagged_smi, try_cast_tagged_union,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::{Context, ContextCell, NativeContext, ScriptContextTable};
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{NameDictionary, NumberDictionary};
use crate::src::objects::elements_kind::{ElementsKind, get_initial_fast_elements_kind, is_fast_elements_kind};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{
    ClosureFeedbackCellArray, FeedbackMetadata, FeedbackNexus, FeedbackSlotKind, FeedbackVector, NexusConfig,
    is_define_keyed_own_ic_kind, is_define_keyed_own_property_in_literal_kind, is_keyed_has_ic_kind,
    is_keyed_load_ic_kind, is_keyed_store_ic_kind, is_store_in_array_literal_ic_kind,
};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{ArrayList, FixedArray, WeakArrayList, WeakFixedArray, WeakHomomorphicFixedArray};
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::RegisteredSymbolTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, is_js_function_heap_object, is_property_cell};
use crate::src::objects::hole::{
    ArgumentsMarker, BasicBlockCountersMarker, ExceptionHole, HashTableHole, OptimizedOut, PromiseHole,
    PropertyCellHole, SelfReferenceMarker, StaleRegister, TdzHole, TerminationException, TheHole, UninitializedHole,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, RegExpBoilerplateDescription,
};
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::{is_heap_object, is_smi_object};
use crate::src::objects::objects::{Brief, Object};
use crate::src::objects::oddball::{False, Null, True, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint, ForInHint};
use crate::src::objects::union::{UnionHeapObject, UnionJSFunctionJSBoundFunction};
use crate::src::roots::roots::RootIndex;
use crate::src::utils::address_map::RootIndexMap;
use crate::src::utils::identity_map::IdentityMapZoneAllocationPolicy;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::wasm_objects::WasmNull;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{
    ZoneMapMapRefZoneVector, ZoneUnorderedMapProcessedFeedback, ZoneUnorderedMapPropertyAccessInfo, ZoneVector,
};

macro_rules! trace_broker_missing {
    ($broker:expr, $object:expr) => {
        if crate::src::compiler::js_heap_broker::JSHeapBroker::tracing_enabled($broker) {
            {
                rt::temp!(t, crate::src::utils::ostreams::StdoutStream);
                rt::temp!(t_2, crate::lib::string::basic_string<i8>);
                crate::src::utils::ostreams::StdoutStream::construct(t.p());
                crate::lib::ostream::basic_ostream::shl(crate::lib::ostream::shl::<crate::src::utils::ostreams::StdoutStream, 2>(crate::lib::ostream::shl_3::<crate::src::utils::ostreams::StdoutStream, i32>(crate::lib::ostream::shl::<crate::src::utils::ostreams::StdoutStream, 2>(crate::lib::ostream::shl::<crate::src::utils::ostreams::StdoutStream, 36>(crate::lib::ostream::shl::<crate::src::utils::ostreams::StdoutStream, 3>(crate::lib::ostream::shl_4::<crate::src::utils::ostreams::StdoutStream, *const crate::src::objects::objects::Brief>(crate::lib::ostream::shl::<crate::src::utils::ostreams::StdoutStream, 16>(crate::lib::ostream::shl::<crate::src::utils::ostreams::StdoutStream, 9>(crate::src::copies::lib::ostream::shl_string_2(t.live(), {
                                                            crate::src::compiler::js_heap_broker::JSHeapBroker::trace(t_2.p(), $broker);
                                                            t_2.live()
                }), rt::literal(b"Missing \0")), rt::literal(b"ObjectData for \0")), &crate::src::objects::objects::Brief::new::<{ crate::src::common::globals::HeapObjectReferenceType::STRONG as i32 }>($object.base.base)), rt::literal(b" (\0")), rt::literal(b"../../src/compiler/js-heap-broker.h\0")), rt::literal(b":\0")), 639), rt::literal(b")\0")) as *mut crate::lib::ostream::basic_ostream, Some(crate::src::copies::lib::ostream::endl));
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
                rt::temp!(t_2, crate::lib::string::basic_string<i8>);
                crate::src::utils::ostreams::StdoutStream::construct(t.p());
                crate::lib::ostream::basic_ostream::shl(crate::lib::ostream::shl::<crate::src::utils::ostreams::StdoutStream, 2>(crate::lib::ostream::shl_3::<crate::src::utils::ostreams::StdoutStream, i32>(crate::lib::ostream::shl::<crate::src::utils::ostreams::StdoutStream, 2>(crate::lib::ostream::shl::<crate::src::utils::ostreams::StdoutStream, 36>(crate::lib::ostream::shl::<crate::src::utils::ostreams::StdoutStream, 3>(crate::lib::ostream::shl_4::<crate::src::utils::ostreams::StdoutStream, *const crate::src::objects::objects::Brief>(crate::lib::ostream::shl::<crate::src::utils::ostreams::StdoutStream, 16>(crate::lib::ostream::shl::<crate::src::utils::ostreams::StdoutStream, 9>(crate::src::copies::lib::ostream::shl_string_2(t.live(), {
                                                            crate::src::compiler::js_heap_broker::JSHeapBroker::trace(t_2.p(), $broker);
                                                            t_2.live()
                }), rt::literal(b"Missing \0")), rt::literal(b"ObjectData for \0")), &crate::src::objects::objects::Brief::new::<{ crate::src::common::globals::HeapObjectReferenceType::STRONG as i32 }>($object.base)), rt::literal(b" (\0")), rt::literal(b"../../src/compiler/js-heap-broker.h\0")), rt::literal(b":\0")), 639), rt::literal(b")\0")) as *mut crate::lib::ostream::basic_ostream, Some(crate::src::copies::lib::ostream::endl));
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
    pub handler: OptionalRef<ObjectRef>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyAccessTargetHash {
    pub _empty: u8,
}

impl PropertyAccessTargetHash {
    #[inline]
    pub unsafe fn call(self, pair: *const PropertyAccessTarget) -> usize {
        Hasher::combine_usize_usize_access_mode(
            MapRef::object(&raw const (*pair).map).base.address(),
            &NameRef::object(&raw const (*pair).name).base.address(),
            &raw const (*pair).mode,
            &if (*pair).handler.has_value() {
                ObjectRef::object(ArrowOperatorHelper::<ObjectRef>::arrow(&mut (*pair).handler.arrow_object_ref()))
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
pub struct PropertyAccessTargetEqual {
    pub _empty: u8,
}

impl PropertyAccessTargetEqual {
    #[inline]
    pub unsafe fn call(self, lhs: *const PropertyAccessTarget, rhs: *const PropertyAccessTarget) -> bool {
        ObjectRef::equals(&raw const (*lhs).map.base.base, (*rhs).map.base.base)
            && ObjectRef::equals(&raw const (*lhs).name.base.base, (*rhs).name.base.base)
            && (*lhs).mode == (*rhs).mode
            && eq::<ObjectRef>((*lhs).handler, (*rhs).handler)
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
pub unsafe fn bitor(lhs: GetOrCreateDataFlag, rhs: GetOrCreateDataFlag) -> FlagsFooEnum {
    flags::bitor::<GetOrCreateDataFlag, u32>(FlagsFooEnum::from_flag(lhs), rhs)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSHeapBroker {
    pub isolate: *mut Isolate,
    pub cage_base: PtrComprCageBase,
    pub zone: *mut Zone,
    pub target_native_context: OptionalRef<NativeContextRef>,
    pub refs: *mut RefsMap,
    pub root_index_map: RootIndexMap,
    pub mode: BrokerMode,
    pub tracing_enabled: bool,
    pub code_kind: CodeKind,
    pub ph: UniquePtrPersistentHandles,
    pub local_isolate: *mut LocalIsolate,
    /// The CanonicalHandlesMap is owned by the compilation info.
    pub canonical_handles: *mut IdentityMapZoneAllocationPolicy<*mut usize>,
    pub trace_indentation: u32,
    pub js_function_cache_worklist: *mut JSFunctionData,
    pub is_draining_js_function_cache_worklist: bool,
    pub feedback: ZoneUnorderedMapProcessedFeedback,
    pub property_access_infos: ZoneUnorderedMapPropertyAccessInfo,
    pub undefined_value: OptionalRef<HeapObjectRef>,
    pub the_hole_value: OptionalRef<HeapObjectRef>,
    pub null_value: OptionalRef<HeapObjectRef>,
    pub true_value: OptionalRef<HeapObjectRef>,
    pub false_value: OptionalRef<HeapObjectRef>,
    pub empty_string: OptionalRef<InternalizedStringRef>,
    pub prototype_string: OptionalRef<InternalizedStringRef>,
    pub name_string: OptionalRef<InternalizedStringRef>,
    pub length_string: OptionalRef<InternalizedStringRef>,
    pub byte_array_map: OptionalRef<MapRef>,
    pub fixed_array_map: OptionalRef<MapRef>,
    pub fixed_cow_array_map: OptionalRef<MapRef>,
    pub fixed_double_array_map: OptionalRef<MapRef>,
    pub hash_table_map: OptionalRef<MapRef>,
    pub symbol_map: OptionalRef<MapRef>,
    pub seq_one_byte_string_map: OptionalRef<MapRef>,
    pub internalized_one_byte_string_map: OptionalRef<MapRef>,
    pub shared_function_info_map: OptionalRef<MapRef>,
    pub cell_map: OptionalRef<MapRef>,
    pub global_property_cell_map: OptionalRef<MapRef>,
    pub heap_number_map: OptionalRef<MapRef>,
    pub transition_array_map: OptionalRef<MapRef>,
    pub property_array_map: OptionalRef<MapRef>,
    pub weak_fixed_array_map: OptionalRef<MapRef>,
    pub empty_enum_cache: OptionalRef<HeapObjectRef>,
    pub empty_scope_info: OptionalRef<ScopeInfoRef>,
    pub empty_property_array: OptionalRef<HeapObjectRef>,
    pub empty_fixed_array: OptionalRef<FixedArrayRef>,
    pub empty_descriptor_array: OptionalRef<DescriptorArrayRef>,
    pub empty_weak_array_list: OptionalRef<HeapObjectRef>,
    pub invalid_prototype_validity_cell: OptionalRef<CellRef>,
    pub many_closures_cell: OptionalRef<FeedbackCellRef>,
    pub arguments_marker: OptionalRef<HeapObjectRef>,
    pub exception: OptionalRef<HeapObjectRef>,
    pub hash_table_hole_value: OptionalRef<HeapObjectRef>,
    pub optimized_out: OptionalRef<HeapObjectRef>,
    pub promise_hole_value: OptionalRef<HeapObjectRef>,
    pub property_cell_hole_value: OptionalRef<HeapObjectRef>,
    pub stale_register: OptionalRef<HeapObjectRef>,
    pub termination_exception: OptionalRef<HeapObjectRef>,
    pub tdz_hole_value: OptionalRef<HeapObjectRef>,
    pub uninitialized_value: OptionalRef<HeapObjectRef>,
    pub meta_map: OptionalRef<MapRef>,
    pub weak_homomorphic_fixed_array_map: OptionalRef<MapRef>,
    pub free_space_map: OptionalRef<MapRef>,
    pub one_pointer_filler_map: OptionalRef<MapRef>,
    pub two_pointer_filler_map: OptionalRef<MapRef>,
    pub accessor_info_map: OptionalRef<MapRef>,
    pub array_list_map: OptionalRef<MapRef>,
    pub bigint_map: OptionalRef<MapRef>,
    pub closure_feedback_cell_array_map: OptionalRef<MapRef>,
    pub context_cell_map: OptionalRef<MapRef>,
    pub coverage_info_map: OptionalRef<MapRef>,
    pub dictionary_template_info_map: OptionalRef<MapRef>,
    pub double_string_cache_map: OptionalRef<MapRef>,
    pub feedback_metadata_map: OptionalRef<MapRef>,
    pub feedback_vector_map: OptionalRef<MapRef>,
    pub foreign_map: OptionalRef<MapRef>,
    pub hash_seed_wrapper_map: OptionalRef<MapRef>,
    pub function_template_info_map: OptionalRef<MapRef>,
    pub global_dictionary_map: OptionalRef<MapRef>,
    pub interceptor_info_map: OptionalRef<MapRef>,
    pub many_closures_cell_map: OptionalRef<MapRef>,
    pub mega_dom_handler_map: OptionalRef<MapRef>,
    pub module_info_map: OptionalRef<MapRef>,
    pub name_dictionary_map: OptionalRef<MapRef>,
    pub name_to_index_hash_table_map: OptionalRef<MapRef>,
    pub no_closures_cell_map: OptionalRef<MapRef>,
    pub number_dictionary_map: OptionalRef<MapRef>,
    pub object_boilerplate_description_map: OptionalRef<MapRef>,
    pub object_template_info_map: OptionalRef<MapRef>,
    pub one_closure_cell_map: OptionalRef<MapRef>,
    pub ordered_hash_map_map: OptionalRef<MapRef>,
    pub ordered_hash_set_map: OptionalRef<MapRef>,
    pub ordered_name_dictionary_map: OptionalRef<MapRef>,
    pub preparse_data_map: OptionalRef<MapRef>,
    pub regexp_match_info_map: OptionalRef<MapRef>,
    pub registered_symbol_table_map: OptionalRef<MapRef>,
    pub scope_info_map: OptionalRef<MapRef>,
    pub script_context_table_map: OptionalRef<MapRef>,
    pub sloppy_arguments_elements_map: OptionalRef<MapRef>,
    pub simple_name_dictionary_map: OptionalRef<MapRef>,
    pub simple_number_dictionary_map: OptionalRef<MapRef>,
    pub small_ordered_hash_map_map: OptionalRef<MapRef>,
    pub small_ordered_hash_set_map: OptionalRef<MapRef>,
    pub small_ordered_name_dictionary_map: OptionalRef<MapRef>,
    pub source_text_module_map: OptionalRef<MapRef>,
    pub swiss_name_dictionary_map: OptionalRef<MapRef>,
    pub synthetic_module_map: OptionalRef<MapRef>,
    pub wasm_func_ref_map: OptionalRef<MapRef>,
    pub wasm_null_map: OptionalRef<MapRef>,
    pub wasm_resume_data_map: OptionalRef<MapRef>,
    pub wasm_continuation_object_map: OptionalRef<MapRef>,
    pub wasm_stack_object_map: OptionalRef<MapRef>,
    pub wasm_type_info_map: OptionalRef<MapRef>,
    pub weak_array_list_map: OptionalRef<MapRef>,
    pub ephemeron_hash_table_map: OptionalRef<MapRef>,
    pub embedder_data_array_map: OptionalRef<MapRef>,
    pub weak_cell_map: OptionalRef<MapRef>,
    pub uninitialized_heap_number_map: OptionalRef<MapRef>,
    pub atom_regexp_data_map: OptionalRef<MapRef>,
    pub code_map: OptionalRef<MapRef>,
    pub debug_info_map: OptionalRef<MapRef>,
    pub instruction_stream_map: OptionalRef<MapRef>,
    pub interpreter_data_map: OptionalRef<MapRef>,
    pub ir_regexp_data_map: OptionalRef<MapRef>,
    pub protected_fixed_array_map: OptionalRef<MapRef>,
    pub protected_weak_fixed_array_map: OptionalRef<MapRef>,
    pub regexp_data_map: OptionalRef<MapRef>,
    pub shared_function_info_wrapper_map: OptionalRef<MapRef>,
    pub trusted_foreign_map: OptionalRef<MapRef>,
    pub trusted_weak_fixed_array_map: OptionalRef<MapRef>,
    pub wasm_capi_function_data_map: OptionalRef<MapRef>,
    pub wasm_dispatch_table_map: OptionalRef<MapRef>,
    pub wasm_dispatch_table_for_imports_map: OptionalRef<MapRef>,
    pub wasm_exported_function_data_map: OptionalRef<MapRef>,
    pub wasm_import_data_map: OptionalRef<MapRef>,
    pub wasm_internal_function_map: OptionalRef<MapRef>,
    pub wasm_suspender_object_map: OptionalRef<MapRef>,
    pub wasm_trusted_instance_data_map: OptionalRef<MapRef>,
    pub bytecode_array_map: OptionalRef<MapRef>,
    pub trusted_byte_array_map: OptionalRef<MapRef>,
    pub trusted_fixed_array_map: OptionalRef<MapRef>,
    pub uncompiled_data_without_preparse_data_map: OptionalRef<MapRef>,
    pub uncompiled_data_with_preparse_data_map: OptionalRef<MapRef>,
    pub uncompiled_data_without_preparse_data_with_job_map: OptionalRef<MapRef>,
    pub uncompiled_data_with_preparse_data_and_job_map: OptionalRef<MapRef>,
    pub seq_two_byte_string_map: OptionalRef<MapRef>,
    pub cons_two_byte_string_map: OptionalRef<MapRef>,
    pub cons_one_byte_string_map: OptionalRef<MapRef>,
    pub thin_two_byte_string_map: OptionalRef<MapRef>,
    pub thin_one_byte_string_map: OptionalRef<MapRef>,
    pub sliced_two_byte_string_map: OptionalRef<MapRef>,
    pub sliced_one_byte_string_map: OptionalRef<MapRef>,
    pub external_two_byte_string_map: OptionalRef<MapRef>,
    pub external_one_byte_string_map: OptionalRef<MapRef>,
    pub internalized_two_byte_string_map: OptionalRef<MapRef>,
    pub external_internalized_two_byte_string_map: OptionalRef<MapRef>,
    pub external_internalized_one_byte_string_map: OptionalRef<MapRef>,
    pub uncached_external_internalized_two_byte_string_map: OptionalRef<MapRef>,
    pub uncached_external_internalized_one_byte_string_map: OptionalRef<MapRef>,
    pub uncached_external_two_byte_string_map: OptionalRef<MapRef>,
    pub uncached_external_one_byte_string_map: OptionalRef<MapRef>,
    pub shared_seq_one_byte_string_map: OptionalRef<MapRef>,
    pub shared_seq_two_byte_string_map: OptionalRef<MapRef>,
    pub shared_external_one_byte_string_map: OptionalRef<MapRef>,
    pub shared_external_two_byte_string_map: OptionalRef<MapRef>,
    pub shared_uncached_external_one_byte_string_map: OptionalRef<MapRef>,
    pub shared_uncached_external_two_byte_string_map: OptionalRef<MapRef>,
    pub undefined_map: OptionalRef<MapRef>,
    pub null_map: OptionalRef<MapRef>,
    pub boolean_map: OptionalRef<MapRef>,
    pub hole_map: OptionalRef<MapRef>,
    pub descriptor_array_map: OptionalRef<MapRef>,
    pub on_heap_basic_block_profiler_data_map: OptionalRef<MapRef>,
    pub turbofan_bitset_type_map: OptionalRef<MapRef>,
    pub turbofan_union_type_map: OptionalRef<MapRef>,
    pub turbofan_range_type_map: OptionalRef<MapRef>,
    pub turbofan_heap_constant_type_map: OptionalRef<MapRef>,
    pub turbofan_other_number_constant_type_map: OptionalRef<MapRef>,
    pub turboshaft_word32range_type_map: OptionalRef<MapRef>,
    pub turboshaft_word32set_type_map: OptionalRef<MapRef>,
    pub turboshaft_word64range_type_map: OptionalRef<MapRef>,
    pub turboshaft_word64set_type_map: OptionalRef<MapRef>,
    pub turboshaft_float64range_type_map: OptionalRef<MapRef>,
    pub turboshaft_float64set_type_map: OptionalRef<MapRef>,
    pub sort_state_map: OptionalRef<MapRef>,
    pub wasm_fast_api_call_data_map: OptionalRef<MapRef>,
    pub wasm_string_view_iter_map: OptionalRef<MapRef>,
    pub empty_byte_array: OptionalRef<HeapObjectRef>,
    pub empty_object_boilerplate_description: OptionalRef<ObjectBoilerplateDescriptionRef>,
    pub empty_array_boilerplate_description: OptionalRef<ArrayBoilerplateDescriptionRef>,
    pub empty_closure_feedback_cell_array: OptionalRef<HeapObjectRef>,
    pub empty_slow_element_dictionary: OptionalRef<HeapObjectRef>,
    pub empty_ordered_hash_map: OptionalRef<HeapObjectRef>,
    pub empty_ordered_hash_set: OptionalRef<HeapObjectRef>,
    pub empty_feedback_metadata: OptionalRef<HeapObjectRef>,
    pub empty_property_dictionary: OptionalRef<HeapObjectRef>,
    pub empty_ordered_property_dictionary: OptionalRef<HeapObjectRef>,
    pub empty_swiss_property_dictionary: OptionalRef<HeapObjectRef>,
    pub noop_named_interceptor_info: OptionalRef<HeapObjectRef>,
    pub noop_indexed_interceptor_info: OptionalRef<HeapObjectRef>,
    pub empty_array_list: OptionalRef<HeapObjectRef>,
    pub empty_weak_fixed_array: OptionalRef<HeapObjectRef>,
    pub nan_value: OptionalRef<HeapNumberRef>,
    pub undefined_nan_value: OptionalRef<HeapNumberRef>,
    pub hole_nan_value: OptionalRef<HeapNumberRef>,
    pub infinity_value: OptionalRef<HeapNumberRef>,
    pub minus_zero_value: OptionalRef<HeapNumberRef>,
    pub minus_infinity_value: OptionalRef<HeapNumberRef>,
    pub max_safe_integer: OptionalRef<HeapNumberRef>,
    pub max_uint_32: OptionalRef<HeapNumberRef>,
    pub smi_min_value: OptionalRef<HeapNumberRef>,
    pub smi_max_value_plus_one: OptionalRef<HeapNumberRef>,
    pub self_reference_marker: OptionalRef<HeapObjectRef>,
    pub basic_block_counters_marker: OptionalRef<HeapObjectRef>,
    pub global_this_binding_scope_info: OptionalRef<ScopeInfoRef>,
    pub empty_function_scope_info: OptionalRef<ScopeInfoRef>,
    pub native_scope_info: OptionalRef<ScopeInfoRef>,
    pub shadow_realm_scope_info: OptionalRef<ScopeInfoRef>,
    pub empty_symbol_table: OptionalRef<HeapObjectRef>,
    pub undefined_context_cell: OptionalRef<ContextCellRef>,
    pub hash_seed: OptionalRef<HeapObjectRef>,
    pub preallocated_number_string_table: OptionalRef<FixedArrayRef>,
    pub wasm_null: OptionalRef<HeapObjectRef>,
    pub enumerable_string: OptionalRef<InternalizedStringRef>,
    pub configurable_string: OptionalRef<InternalizedStringRef>,
    pub value_string: OptionalRef<InternalizedStringRef>,
    pub writable_string: OptionalRef<InternalizedStringRef>,
    pub adopt_text_string: OptionalRef<InternalizedStringRef>,
    pub approximately_sign_string: OptionalRef<InternalizedStringRef>,
    pub base_name_string: OptionalRef<InternalizedStringRef>,
    pub accounting_string: OptionalRef<InternalizedStringRef>,
    pub break_type_string: OptionalRef<InternalizedStringRef>,
    pub calendars_string: OptionalRef<InternalizedStringRef>,
    pub cardinal_string: OptionalRef<InternalizedStringRef>,
    pub case_first_string: OptionalRef<InternalizedStringRef>,
    pub ceil_string: OptionalRef<InternalizedStringRef>,
    pub compare_string: OptionalRef<InternalizedStringRef>,
    pub collation_string: OptionalRef<InternalizedStringRef>,
    pub collations_string: OptionalRef<InternalizedStringRef>,
    pub compact_string: OptionalRef<InternalizedStringRef>,
    pub compact_display_string: OptionalRef<InternalizedStringRef>,
    pub currency_string: OptionalRef<InternalizedStringRef>,
    pub currency_display_string: OptionalRef<InternalizedStringRef>,
    pub currency_sign_string: OptionalRef<InternalizedStringRef>,
    pub date_style_string: OptionalRef<InternalizedStringRef>,
    pub date_time_field_string: OptionalRef<InternalizedStringRef>,
    pub day_period_string: OptionalRef<InternalizedStringRef>,
    pub days_display_string: OptionalRef<InternalizedStringRef>,
    pub decimal_string: OptionalRef<InternalizedStringRef>,
    pub dialect_string: OptionalRef<InternalizedStringRef>,
    pub digital_string: OptionalRef<InternalizedStringRef>,
    pub end_range_string: OptionalRef<InternalizedStringRef>,
    pub engineering_string: OptionalRef<InternalizedStringRef>,
    pub except_zero_string: OptionalRef<InternalizedStringRef>,
    pub expand_string: OptionalRef<InternalizedStringRef>,
    pub exponent_integer_string: OptionalRef<InternalizedStringRef>,
    pub exponent_minus_sign_string: OptionalRef<InternalizedStringRef>,
    pub exponent_separator_string: OptionalRef<InternalizedStringRef>,
    pub fallback_string: OptionalRef<InternalizedStringRef>,
    pub first_string: OptionalRef<InternalizedStringRef>,
    pub first_day_string: OptionalRef<InternalizedStringRef>,
    pub first_day_of_week_string: OptionalRef<InternalizedStringRef>,
    pub floor_string: OptionalRef<InternalizedStringRef>,
    pub format_string: OptionalRef<InternalizedStringRef>,
    pub format_matcher_string: OptionalRef<InternalizedStringRef>,
    pub fraction_string: OptionalRef<InternalizedStringRef>,
    pub fractional_digits_string: OptionalRef<InternalizedStringRef>,
    pub fractional_second_string: OptionalRef<InternalizedStringRef>,
    pub full_string: OptionalRef<InternalizedStringRef>,
    pub granularity_string: OptionalRef<InternalizedStringRef>,
    pub grapheme_string: OptionalRef<InternalizedStringRef>,
    pub group_string: OptionalRef<InternalizedStringRef>,
    pub h11_string: OptionalRef<InternalizedStringRef>,
    pub h12_string: OptionalRef<InternalizedStringRef>,
    pub h23_string: OptionalRef<InternalizedStringRef>,
    pub h24_string: OptionalRef<InternalizedStringRef>,
    pub half_ceil_string: OptionalRef<InternalizedStringRef>,
    pub half_even_string: OptionalRef<InternalizedStringRef>,
    pub half_expand_string: OptionalRef<InternalizedStringRef>,
    pub half_floor_string: OptionalRef<InternalizedStringRef>,
    pub half_trunc_string: OptionalRef<InternalizedStringRef>,
    pub hour12_string: OptionalRef<InternalizedStringRef>,
    pub hour_cycle_string: OptionalRef<InternalizedStringRef>,
    pub hour_cycles_string: OptionalRef<InternalizedStringRef>,
    pub hours_display_string: OptionalRef<InternalizedStringRef>,
    pub ideo_string: OptionalRef<InternalizedStringRef>,
    pub ignore_punctuation_string: OptionalRef<InternalizedStringRef>,
    pub invalid_date_string: OptionalRef<InternalizedStringRef>,
    pub integer_string: OptionalRef<InternalizedStringRef>,
    pub is_word_like_string: OptionalRef<InternalizedStringRef>,
    pub kana_string: OptionalRef<InternalizedStringRef>,
    pub language_string: OptionalRef<InternalizedStringRef>,
    pub language_display_string: OptionalRef<InternalizedStringRef>,
    pub less_precision_string: OptionalRef<InternalizedStringRef>,
    pub letter_string: OptionalRef<InternalizedStringRef>,
    pub list_string: OptionalRef<InternalizedStringRef>,
    pub literal_string: OptionalRef<InternalizedStringRef>,
    pub locale_string: OptionalRef<InternalizedStringRef>,
    pub locale_matcher_string: OptionalRef<InternalizedStringRef>,
    pub loose_string: OptionalRef<InternalizedStringRef>,
    pub lower_string: OptionalRef<InternalizedStringRef>,
    pub ltr_string: OptionalRef<InternalizedStringRef>,
    pub maximum_fraction_digits_string: OptionalRef<InternalizedStringRef>,
    pub maximum_significant_digits_string: OptionalRef<InternalizedStringRef>,
    pub microseconds_display_string: OptionalRef<InternalizedStringRef>,
    pub milliseconds_display_string: OptionalRef<InternalizedStringRef>,
    pub min2_string: OptionalRef<InternalizedStringRef>,
    pub minimal_days_string: OptionalRef<InternalizedStringRef>,
    pub minimum_fraction_digits_string: OptionalRef<InternalizedStringRef>,
    pub minimum_integer_digits_string: OptionalRef<InternalizedStringRef>,
    pub minimum_significant_digits_string: OptionalRef<InternalizedStringRef>,
    pub minus_0: OptionalRef<InternalizedStringRef>,
    pub minus_sign_string: OptionalRef<InternalizedStringRef>,
    pub minutes_display_string: OptionalRef<InternalizedStringRef>,
    pub months_display_string: OptionalRef<InternalizedStringRef>,
    pub more_precision_string: OptionalRef<InternalizedStringRef>,
    pub nan_string: OptionalRef<InternalizedStringRef>,
    pub nanoseconds_display_string: OptionalRef<InternalizedStringRef>,
    pub narrow_symbol_string: OptionalRef<InternalizedStringRef>,
    pub negative_string: OptionalRef<InternalizedStringRef>,
    pub never_string: OptionalRef<InternalizedStringRef>,
    pub none_string: OptionalRef<InternalizedStringRef>,
    pub notation_string: OptionalRef<InternalizedStringRef>,
    pub normal_string: OptionalRef<InternalizedStringRef>,
    pub numbering_system_string: OptionalRef<InternalizedStringRef>,
    pub numbering_systems_string: OptionalRef<InternalizedStringRef>,
    pub numeric_string: OptionalRef<InternalizedStringRef>,
    pub ordinal_string: OptionalRef<InternalizedStringRef>,
    pub percent_sign_string: OptionalRef<InternalizedStringRef>,
    pub plus_sign_string: OptionalRef<InternalizedStringRef>,
    pub quarter_string: OptionalRef<InternalizedStringRef>,
    pub region_string: OptionalRef<InternalizedStringRef>,
    pub related_year_string: OptionalRef<InternalizedStringRef>,
    pub rounding_priority_string: OptionalRef<InternalizedStringRef>,
    pub rtl_string: OptionalRef<InternalizedStringRef>,
    pub scientific_string: OptionalRef<InternalizedStringRef>,
    pub seconds_display_string: OptionalRef<InternalizedStringRef>,
    pub segment_string: OptionalRef<InternalizedStringRef>,
    pub segment_iterator_string: OptionalRef<InternalizedStringRef>,
    pub segments_string: OptionalRef<InternalizedStringRef>,
    pub sensitivity_string: OptionalRef<InternalizedStringRef>,
    pub sep_string: OptionalRef<InternalizedStringRef>,
    pub shared_string: OptionalRef<InternalizedStringRef>,
    pub sign_display_string: OptionalRef<InternalizedStringRef>,
    pub standard_string: OptionalRef<InternalizedStringRef>,
    pub start_range_string: OptionalRef<InternalizedStringRef>,
    pub strict_string: OptionalRef<InternalizedStringRef>,
    pub strip_if_integer_string: OptionalRef<InternalizedStringRef>,
    pub style_string: OptionalRef<InternalizedStringRef>,
    pub term_string: OptionalRef<InternalizedStringRef>,
    pub text_info_string: OptionalRef<InternalizedStringRef>,
    pub time_style_string: OptionalRef<InternalizedStringRef>,
    pub time_zones_string: OptionalRef<InternalizedStringRef>,
    pub trailing_zero_display_string: OptionalRef<InternalizedStringRef>,
    pub trunc_string: OptionalRef<InternalizedStringRef>,
    pub two_digit_string: OptionalRef<InternalizedStringRef>,
    pub type_string: OptionalRef<InternalizedStringRef>,
    pub unknown_string: OptionalRef<InternalizedStringRef>,
    pub upper_string: OptionalRef<InternalizedStringRef>,
    pub usage_string: OptionalRef<InternalizedStringRef>,
    pub use_grouping_string: OptionalRef<InternalizedStringRef>,
    pub unit_display_string: OptionalRef<InternalizedStringRef>,
    pub variants_string: OptionalRef<InternalizedStringRef>,
    pub weekday_string: OptionalRef<InternalizedStringRef>,
    pub weekend_string: OptionalRef<InternalizedStringRef>,
    pub weeks_display_string: OptionalRef<InternalizedStringRef>,
    pub week_info_string: OptionalRef<InternalizedStringRef>,
    pub year_name_string: OptionalRef<InternalizedStringRef>,
    pub years_display_string: OptionalRef<InternalizedStringRef>,
    pub ascii_nul_string: OptionalRef<InternalizedStringRef>,
    pub ascii_soh_string: OptionalRef<InternalizedStringRef>,
    pub ascii_stx_string: OptionalRef<InternalizedStringRef>,
    pub ascii_etx_string: OptionalRef<InternalizedStringRef>,
    pub ascii_eot_string: OptionalRef<InternalizedStringRef>,
    pub ascii_enq_string: OptionalRef<InternalizedStringRef>,
    pub ascii_ack_string: OptionalRef<InternalizedStringRef>,
    pub ascii_bel_string: OptionalRef<InternalizedStringRef>,
    pub ascii_bs_string: OptionalRef<InternalizedStringRef>,
    pub ascii_ht_string: OptionalRef<InternalizedStringRef>,
    pub ascii_lf_string: OptionalRef<InternalizedStringRef>,
    pub ascii_vt_string: OptionalRef<InternalizedStringRef>,
    pub ascii_ff_string: OptionalRef<InternalizedStringRef>,
    pub ascii_cr_string: OptionalRef<InternalizedStringRef>,
    pub ascii_so_string: OptionalRef<InternalizedStringRef>,
    pub ascii_si_string: OptionalRef<InternalizedStringRef>,
    pub ascii_dle_string: OptionalRef<InternalizedStringRef>,
    pub ascii_dc1_string: OptionalRef<InternalizedStringRef>,
    pub ascii_dc2_string: OptionalRef<InternalizedStringRef>,
    pub ascii_dc3_string: OptionalRef<InternalizedStringRef>,
    pub ascii_dc4_string: OptionalRef<InternalizedStringRef>,
    pub ascii_nak_string: OptionalRef<InternalizedStringRef>,
    pub ascii_syn_string: OptionalRef<InternalizedStringRef>,
    pub ascii_etb_string: OptionalRef<InternalizedStringRef>,
    pub ascii_can_string: OptionalRef<InternalizedStringRef>,
    pub ascii_em_string: OptionalRef<InternalizedStringRef>,
    pub ascii_sub_string: OptionalRef<InternalizedStringRef>,
    pub ascii_esc_string: OptionalRef<InternalizedStringRef>,
    pub ascii_fs_string: OptionalRef<InternalizedStringRef>,
    pub ascii_gs_string: OptionalRef<InternalizedStringRef>,
    pub ascii_rs_string: OptionalRef<InternalizedStringRef>,
    pub ascii_us_string: OptionalRef<InternalizedStringRef>,
    pub space_string: OptionalRef<InternalizedStringRef>,
    pub exclamation_mark_string: OptionalRef<InternalizedStringRef>,
    pub double_quotes_string: OptionalRef<InternalizedStringRef>,
    pub hash_string: OptionalRef<InternalizedStringRef>,
    pub dollar_string: OptionalRef<InternalizedStringRef>,
    pub percent_sign_string_: OptionalRef<InternalizedStringRef>,
    pub ampersand_string: OptionalRef<InternalizedStringRef>,
    pub single_quote_string: OptionalRef<InternalizedStringRef>,
    pub open_parenthesis_string: OptionalRef<InternalizedStringRef>,
    pub close_parenthesis_string: OptionalRef<InternalizedStringRef>,
    pub asterisk_string: OptionalRef<InternalizedStringRef>,
    pub plus_string: OptionalRef<InternalizedStringRef>,
    pub comma_string: OptionalRef<InternalizedStringRef>,
    pub minus_string: OptionalRef<InternalizedStringRef>,
    pub dot_string: OptionalRef<InternalizedStringRef>,
    pub slash_string: OptionalRef<InternalizedStringRef>,
    pub zero_string: OptionalRef<InternalizedStringRef>,
    pub one_string: OptionalRef<InternalizedStringRef>,
    pub two_string: OptionalRef<InternalizedStringRef>,
    pub three_string: OptionalRef<InternalizedStringRef>,
    pub four_string: OptionalRef<InternalizedStringRef>,
    pub five_string: OptionalRef<InternalizedStringRef>,
    pub six_string: OptionalRef<InternalizedStringRef>,
    pub seven_string: OptionalRef<InternalizedStringRef>,
    pub eight_string: OptionalRef<InternalizedStringRef>,
    pub nine_string: OptionalRef<InternalizedStringRef>,
    pub colon_string: OptionalRef<InternalizedStringRef>,
    pub semicolon_string: OptionalRef<InternalizedStringRef>,
    pub less_than_string: OptionalRef<InternalizedStringRef>,
    pub equals_string: OptionalRef<InternalizedStringRef>,
    pub greater_than_string: OptionalRef<InternalizedStringRef>,
    pub question_mark_string: OptionalRef<InternalizedStringRef>,
    pub at_sign_string: OptionalRef<InternalizedStringRef>,
    pub a_string: OptionalRef<InternalizedStringRef>,
    pub b_string: OptionalRef<InternalizedStringRef>,
    pub c_string: OptionalRef<InternalizedStringRef>,
    pub d_string: OptionalRef<InternalizedStringRef>,
    pub e_string: OptionalRef<InternalizedStringRef>,
    pub f_string: OptionalRef<InternalizedStringRef>,
    pub g_string: OptionalRef<InternalizedStringRef>,
    pub h_string: OptionalRef<InternalizedStringRef>,
    pub i_string: OptionalRef<InternalizedStringRef>,
    pub j_string: OptionalRef<InternalizedStringRef>,
    pub k_string: OptionalRef<InternalizedStringRef>,
    pub l_string: OptionalRef<InternalizedStringRef>,
    pub m_string: OptionalRef<InternalizedStringRef>,
    pub n_string: OptionalRef<InternalizedStringRef>,
    pub o_string: OptionalRef<InternalizedStringRef>,
    pub p_string: OptionalRef<InternalizedStringRef>,
    pub q_string: OptionalRef<InternalizedStringRef>,
    pub r_string: OptionalRef<InternalizedStringRef>,
    pub s_string: OptionalRef<InternalizedStringRef>,
    pub t_string: OptionalRef<InternalizedStringRef>,
    pub u_string: OptionalRef<InternalizedStringRef>,
    pub v_string: OptionalRef<InternalizedStringRef>,
    pub w_string: OptionalRef<InternalizedStringRef>,
    pub x_string: OptionalRef<InternalizedStringRef>,
    pub y_string: OptionalRef<InternalizedStringRef>,
    pub z_string: OptionalRef<InternalizedStringRef>,
    pub open_bracket_string: OptionalRef<InternalizedStringRef>,
    pub backslash_string: OptionalRef<InternalizedStringRef>,
    pub close_bracket_string: OptionalRef<InternalizedStringRef>,
    pub caret_string: OptionalRef<InternalizedStringRef>,
    pub underscore_string: OptionalRef<InternalizedStringRef>,
    pub backtick_string: OptionalRef<InternalizedStringRef>,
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
    pub open_brace_string: OptionalRef<InternalizedStringRef>,
    pub pipe_string: OptionalRef<InternalizedStringRef>,
    pub close_brace_string: OptionalRef<InternalizedStringRef>,
    pub tilde_string: OptionalRef<InternalizedStringRef>,
    pub ascii_del_string: OptionalRef<InternalizedStringRef>,
    pub latin1_80_string: OptionalRef<InternalizedStringRef>,
    pub latin1_81_string: OptionalRef<InternalizedStringRef>,
    pub latin1_82_string: OptionalRef<InternalizedStringRef>,
    pub latin1_83_string: OptionalRef<InternalizedStringRef>,
    pub latin1_84_string: OptionalRef<InternalizedStringRef>,
    pub latin1_85_string: OptionalRef<InternalizedStringRef>,
    pub latin1_86_string: OptionalRef<InternalizedStringRef>,
    pub latin1_87_string: OptionalRef<InternalizedStringRef>,
    pub latin1_88_string: OptionalRef<InternalizedStringRef>,
    pub latin1_89_string: OptionalRef<InternalizedStringRef>,
    pub latin1_8a_string: OptionalRef<InternalizedStringRef>,
    pub latin1_8b_string: OptionalRef<InternalizedStringRef>,
    pub latin1_8c_string: OptionalRef<InternalizedStringRef>,
    pub latin1_8d_string: OptionalRef<InternalizedStringRef>,
    pub latin1_8e_string: OptionalRef<InternalizedStringRef>,
    pub latin1_8f_string: OptionalRef<InternalizedStringRef>,
    pub latin1_90_string: OptionalRef<InternalizedStringRef>,
    pub latin1_91_string: OptionalRef<InternalizedStringRef>,
    pub latin1_92_string: OptionalRef<InternalizedStringRef>,
    pub latin1_93_string: OptionalRef<InternalizedStringRef>,
    pub latin1_94_string: OptionalRef<InternalizedStringRef>,
    pub latin1_95_string: OptionalRef<InternalizedStringRef>,
    pub latin1_96_string: OptionalRef<InternalizedStringRef>,
    pub latin1_97_string: OptionalRef<InternalizedStringRef>,
    pub latin1_98_string: OptionalRef<InternalizedStringRef>,
    pub latin1_99_string: OptionalRef<InternalizedStringRef>,
    pub latin1_9a_string: OptionalRef<InternalizedStringRef>,
    pub latin1_9b_string: OptionalRef<InternalizedStringRef>,
    pub latin1_9c_string: OptionalRef<InternalizedStringRef>,
    pub latin1_9d_string: OptionalRef<InternalizedStringRef>,
    pub latin1_9e_string: OptionalRef<InternalizedStringRef>,
    pub latin1_9f_string: OptionalRef<InternalizedStringRef>,
    pub latin1_a0_string: OptionalRef<InternalizedStringRef>,
    pub latin1_a1_string: OptionalRef<InternalizedStringRef>,
    pub latin1_a2_string: OptionalRef<InternalizedStringRef>,
    pub latin1_a3_string: OptionalRef<InternalizedStringRef>,
    pub latin1_a4_string: OptionalRef<InternalizedStringRef>,
    pub latin1_a5_string: OptionalRef<InternalizedStringRef>,
    pub latin1_a6_string: OptionalRef<InternalizedStringRef>,
    pub latin1_a7_string: OptionalRef<InternalizedStringRef>,
    pub latin1_a8_string: OptionalRef<InternalizedStringRef>,
    pub latin1_a9_string: OptionalRef<InternalizedStringRef>,
    pub latin1_aa_string: OptionalRef<InternalizedStringRef>,
    pub latin1_ab_string: OptionalRef<InternalizedStringRef>,
    pub latin1_ac_string: OptionalRef<InternalizedStringRef>,
    pub latin1_ad_string: OptionalRef<InternalizedStringRef>,
    pub latin1_ae_string: OptionalRef<InternalizedStringRef>,
    pub latin1_af_string: OptionalRef<InternalizedStringRef>,
    pub latin1_b0_string: OptionalRef<InternalizedStringRef>,
    pub latin1_b1_string: OptionalRef<InternalizedStringRef>,
    pub latin1_b2_string: OptionalRef<InternalizedStringRef>,
    pub latin1_b3_string: OptionalRef<InternalizedStringRef>,
    pub latin1_b4_string: OptionalRef<InternalizedStringRef>,
    pub latin1_b5_string: OptionalRef<InternalizedStringRef>,
    pub latin1_b6_string: OptionalRef<InternalizedStringRef>,
    pub latin1_b7_string: OptionalRef<InternalizedStringRef>,
    pub latin1_b8_string: OptionalRef<InternalizedStringRef>,
    pub latin1_b9_string: OptionalRef<InternalizedStringRef>,
    pub latin1_ba_string: OptionalRef<InternalizedStringRef>,
    pub latin1_bb_string: OptionalRef<InternalizedStringRef>,
    pub latin1_bc_string: OptionalRef<InternalizedStringRef>,
    pub latin1_bd_string: OptionalRef<InternalizedStringRef>,
    pub latin1_be_string: OptionalRef<InternalizedStringRef>,
    pub latin1_bf_string: OptionalRef<InternalizedStringRef>,
    pub latin1_c0_string: OptionalRef<InternalizedStringRef>,
    pub latin1_c1_string: OptionalRef<InternalizedStringRef>,
    pub latin1_c2_string: OptionalRef<InternalizedStringRef>,
    pub latin1_c3_string: OptionalRef<InternalizedStringRef>,
    pub latin1_c4_string: OptionalRef<InternalizedStringRef>,
    pub latin1_c5_string: OptionalRef<InternalizedStringRef>,
    pub latin1_c6_string: OptionalRef<InternalizedStringRef>,
    pub latin1_c7_string: OptionalRef<InternalizedStringRef>,
    pub latin1_c8_string: OptionalRef<InternalizedStringRef>,
    pub latin1_c9_string: OptionalRef<InternalizedStringRef>,
    pub latin1_ca_string: OptionalRef<InternalizedStringRef>,
    pub latin1_cb_string: OptionalRef<InternalizedStringRef>,
    pub latin1_cc_string: OptionalRef<InternalizedStringRef>,
    pub latin1_cd_string: OptionalRef<InternalizedStringRef>,
    pub latin1_ce_string: OptionalRef<InternalizedStringRef>,
    pub latin1_cf_string: OptionalRef<InternalizedStringRef>,
    pub latin1_d0_string: OptionalRef<InternalizedStringRef>,
    pub latin1_d1_string: OptionalRef<InternalizedStringRef>,
    pub latin1_d2_string: OptionalRef<InternalizedStringRef>,
    pub latin1_d3_string: OptionalRef<InternalizedStringRef>,
    pub latin1_d4_string: OptionalRef<InternalizedStringRef>,
    pub latin1_d5_string: OptionalRef<InternalizedStringRef>,
    pub latin1_d6_string: OptionalRef<InternalizedStringRef>,
    pub latin1_d7_string: OptionalRef<InternalizedStringRef>,
    pub latin1_d8_string: OptionalRef<InternalizedStringRef>,
    pub latin1_d9_string: OptionalRef<InternalizedStringRef>,
    pub latin1_da_string: OptionalRef<InternalizedStringRef>,
    pub latin1_db_string: OptionalRef<InternalizedStringRef>,
    pub latin1_dc_string: OptionalRef<InternalizedStringRef>,
    pub latin1_dd_string: OptionalRef<InternalizedStringRef>,
    pub latin1_de_string: OptionalRef<InternalizedStringRef>,
    pub latin1_df_string: OptionalRef<InternalizedStringRef>,
    pub latin1_e0_string: OptionalRef<InternalizedStringRef>,
    pub latin1_e1_string: OptionalRef<InternalizedStringRef>,
    pub latin1_e2_string: OptionalRef<InternalizedStringRef>,
    pub latin1_e3_string: OptionalRef<InternalizedStringRef>,
    pub latin1_e4_string: OptionalRef<InternalizedStringRef>,
    pub latin1_e5_string: OptionalRef<InternalizedStringRef>,
    pub latin1_e6_string: OptionalRef<InternalizedStringRef>,
    pub latin1_e7_string: OptionalRef<InternalizedStringRef>,
    pub latin1_e8_string: OptionalRef<InternalizedStringRef>,
    pub latin1_e9_string: OptionalRef<InternalizedStringRef>,
    pub latin1_ea_string: OptionalRef<InternalizedStringRef>,
    pub latin1_eb_string: OptionalRef<InternalizedStringRef>,
    pub latin1_ec_string: OptionalRef<InternalizedStringRef>,
    pub latin1_ed_string: OptionalRef<InternalizedStringRef>,
    pub latin1_ee_string: OptionalRef<InternalizedStringRef>,
    pub latin1_ef_string: OptionalRef<InternalizedStringRef>,
    pub latin1_f0_string: OptionalRef<InternalizedStringRef>,
    pub latin1_f1_string: OptionalRef<InternalizedStringRef>,
    pub latin1_f2_string: OptionalRef<InternalizedStringRef>,
    pub latin1_f3_string: OptionalRef<InternalizedStringRef>,
    pub latin1_f4_string: OptionalRef<InternalizedStringRef>,
    pub latin1_f5_string: OptionalRef<InternalizedStringRef>,
    pub latin1_f6_string: OptionalRef<InternalizedStringRef>,
    pub latin1_f7_string: OptionalRef<InternalizedStringRef>,
    pub latin1_f8_string: OptionalRef<InternalizedStringRef>,
    pub latin1_f9_string: OptionalRef<InternalizedStringRef>,
    pub latin1_fa_string: OptionalRef<InternalizedStringRef>,
    pub latin1_fb_string: OptionalRef<InternalizedStringRef>,
    pub latin1_fc_string: OptionalRef<InternalizedStringRef>,
    pub latin1_fd_string: OptionalRef<InternalizedStringRef>,
    pub latin1_fe_string: OptionalRef<InternalizedStringRef>,
    pub latin1_ff_string: OptionalRef<InternalizedStringRef>,
    pub add_string: OptionalRef<InternalizedStringRef>,
    pub aggregate_error_string: OptionalRef<InternalizedStringRef>,
    pub alphabet_string: OptionalRef<InternalizedStringRef>,
    pub always_string: OptionalRef<InternalizedStringRef>,
    pub anonymous_string: OptionalRef<InternalizedStringRef>,
    pub apply_string: OptionalRef<InternalizedStringRef>,
    pub arguments_string: OptionalRef<InternalizedStringRef>,
    pub arguments_string_: OptionalRef<InternalizedStringRef>,
    pub arguments_to_string: OptionalRef<InternalizedStringRef>,
    pub array_string: OptionalRef<InternalizedStringRef>,
    pub array_to_string: OptionalRef<InternalizedStringRef>,
    pub array_buffer_string: OptionalRef<InternalizedStringRef>,
    pub array_iterator_string: OptionalRef<InternalizedStringRef>,
    pub as_string: OptionalRef<InternalizedStringRef>,
    pub assert_string: OptionalRef<InternalizedStringRef>,
    pub async_string: OptionalRef<InternalizedStringRef>,
    pub auto_string: OptionalRef<InternalizedStringRef>,
    pub bigint64_array_string: OptionalRef<InternalizedStringRef>,
    pub bigint_string: OptionalRef<InternalizedStringRef>,
    pub bigint_string_: OptionalRef<InternalizedStringRef>,
    pub big_uint64_array_string: OptionalRef<InternalizedStringRef>,
    pub bind_string: OptionalRef<InternalizedStringRef>,
    pub blank_string: OptionalRef<InternalizedStringRef>,
    pub boolean_string: OptionalRef<InternalizedStringRef>,
    pub boolean_string_: OptionalRef<InternalizedStringRef>,
    pub boolean_to_string: OptionalRef<InternalizedStringRef>,
    pub bound__string: OptionalRef<InternalizedStringRef>,
    pub buffer_string: OptionalRef<InternalizedStringRef>,
    pub byte_length_string: OptionalRef<InternalizedStringRef>,
    pub byte_offset_string: OptionalRef<InternalizedStringRef>,
    pub calendar_string: OptionalRef<InternalizedStringRef>,
    pub calendar_id_string: OptionalRef<InternalizedStringRef>,
    pub calendar_name_string: OptionalRef<InternalizedStringRef>,
    pub callee_string: OptionalRef<InternalizedStringRef>,
    pub caller_string: OptionalRef<InternalizedStringRef>,
    pub cause_string: OptionalRef<InternalizedStringRef>,
    pub character_string: OptionalRef<InternalizedStringRef>,
    pub code_string: OptionalRef<InternalizedStringRef>,
    pub column_string: OptionalRef<InternalizedStringRef>,
    pub compile_error_string: OptionalRef<InternalizedStringRef>,
    pub computed_string: OptionalRef<InternalizedStringRef>,
    pub conjunction_string: OptionalRef<InternalizedStringRef>,
    pub console_string: OptionalRef<InternalizedStringRef>,
    pub constrain_string: OptionalRef<InternalizedStringRef>,
    pub construct_string: OptionalRef<InternalizedStringRef>,
    pub current_string: OptionalRef<InternalizedStringRef>,
    pub date_string: OptionalRef<InternalizedStringRef>,
    pub date_to_string: OptionalRef<InternalizedStringRef>,
    pub date_add_string: OptionalRef<InternalizedStringRef>,
    pub date_from_fields_string: OptionalRef<InternalizedStringRef>,
    pub date_until_string: OptionalRef<InternalizedStringRef>,
    pub day_string: OptionalRef<InternalizedStringRef>,
    pub day_of_week_string: OptionalRef<InternalizedStringRef>,
    pub day_of_year_string: OptionalRef<InternalizedStringRef>,
    pub days_string: OptionalRef<InternalizedStringRef>,
    pub days_in_month_string: OptionalRef<InternalizedStringRef>,
    pub days_in_week_string: OptionalRef<InternalizedStringRef>,
    pub days_in_year_string: OptionalRef<InternalizedStringRef>,
    pub default_string: OptionalRef<InternalizedStringRef>,
    pub defer_string: OptionalRef<InternalizedStringRef>,
    pub deferred_module_string: OptionalRef<InternalizedStringRef>,
    pub define_property_string: OptionalRef<InternalizedStringRef>,
    pub delete_property_string: OptionalRef<InternalizedStringRef>,
    pub detached_string: OptionalRef<InternalizedStringRef>,
    pub direction_string: OptionalRef<InternalizedStringRef>,
    pub disambiguation_string: OptionalRef<InternalizedStringRef>,
    pub disjunction_string: OptionalRef<InternalizedStringRef>,
    pub disposed_string: OptionalRef<InternalizedStringRef>,
    pub done_string: OptionalRef<InternalizedStringRef>,
    pub dot_brand_string: OptionalRef<InternalizedStringRef>,
    pub dot_catch_string: OptionalRef<InternalizedStringRef>,
    pub dot_default_string: OptionalRef<InternalizedStringRef>,
    pub dot_for_string: OptionalRef<InternalizedStringRef>,
    pub dot_generator_object_string: OptionalRef<InternalizedStringRef>,
    pub dot_home_object_string: OptionalRef<InternalizedStringRef>,
    pub dot_new_target_string: OptionalRef<InternalizedStringRef>,
    pub dot_repl_result_string: OptionalRef<InternalizedStringRef>,
    pub dot_result_string: OptionalRef<InternalizedStringRef>,
    pub dot_static_home_object_string: OptionalRef<InternalizedStringRef>,
    pub dot_switch_tag_string: OptionalRef<InternalizedStringRef>,
    pub dot_this_function_string: OptionalRef<InternalizedStringRef>,
    pub dot_all_string: OptionalRef<InternalizedStringRef>,
    pub element_string: OptionalRef<InternalizedStringRef>,
    pub epoch_milliseconds_string: OptionalRef<InternalizedStringRef>,
    pub epoch_nanoseconds_string: OptionalRef<InternalizedStringRef>,
    pub era_string: OptionalRef<InternalizedStringRef>,
    pub era_year_string: OptionalRef<InternalizedStringRef>,
    pub error_string: OptionalRef<InternalizedStringRef>,
    pub error_string_: OptionalRef<InternalizedStringRef>,
    pub error_to_string: OptionalRef<InternalizedStringRef>,
    pub errors_string: OptionalRef<InternalizedStringRef>,
    pub eval_string: OptionalRef<InternalizedStringRef>,
    pub eval_error_string: OptionalRef<InternalizedStringRef>,
    pub exception_string: OptionalRef<InternalizedStringRef>,
    pub exec_string: OptionalRef<InternalizedStringRef>,
    pub false_string: OptionalRef<InternalizedStringRef>,
    pub fields_string: OptionalRef<InternalizedStringRef>,
    pub finalization_registry_string: OptionalRef<InternalizedStringRef>,
    pub flags_string: OptionalRef<InternalizedStringRef>,
    pub float16_array_string: OptionalRef<InternalizedStringRef>,
    pub float32_array_string: OptionalRef<InternalizedStringRef>,
    pub float64_array_string: OptionalRef<InternalizedStringRef>,
    pub fractional_second_digits_string: OptionalRef<InternalizedStringRef>,
    pub from_string: OptionalRef<InternalizedStringRef>,
    pub function_native_code_string: OptionalRef<InternalizedStringRef>,
    pub function_prototype_apply_string: OptionalRef<InternalizedStringRef>,
    pub function_prototype_call_string: OptionalRef<InternalizedStringRef>,
    pub function_string: OptionalRef<InternalizedStringRef>,
    pub function_string_: OptionalRef<InternalizedStringRef>,
    pub function_to_string: OptionalRef<InternalizedStringRef>,
    pub generator_string: OptionalRef<InternalizedStringRef>,
    pub get_space_string: OptionalRef<InternalizedStringRef>,
    pub get_string: OptionalRef<InternalizedStringRef>,
    pub get_offset_nanoseconds_for_string: OptionalRef<InternalizedStringRef>,
    pub get_own_property_descriptor_string: OptionalRef<InternalizedStringRef>,
    pub get_possible_instants_for_string: OptionalRef<InternalizedStringRef>,
    pub get_prototype_of_string: OptionalRef<InternalizedStringRef>,
    pub get_time_zone_transition_string: OptionalRef<InternalizedStringRef>,
    pub global_string: OptionalRef<InternalizedStringRef>,
    pub global_this_string: OptionalRef<InternalizedStringRef>,
    pub groups_string: OptionalRef<InternalizedStringRef>,
    pub growable_string: OptionalRef<InternalizedStringRef>,
    pub has_string: OptionalRef<InternalizedStringRef>,
    pub has_indices_string: OptionalRef<InternalizedStringRef>,
    pub hour_string: OptionalRef<InternalizedStringRef>,
    pub hours_string: OptionalRef<InternalizedStringRef>,
    pub hours_in_day_string: OptionalRef<InternalizedStringRef>,
    pub id_string: OptionalRef<InternalizedStringRef>,
    pub ignore_case_string: OptionalRef<InternalizedStringRef>,
    pub illegal_access_string: OptionalRef<InternalizedStringRef>,
    pub illegal_argument_string: OptionalRef<InternalizedStringRef>,
    pub immutable_string: OptionalRef<InternalizedStringRef>,
    pub index_string: OptionalRef<InternalizedStringRef>,
    pub indices_string: OptionalRef<InternalizedStringRef>,
    pub infinity_string: OptionalRef<InternalizedStringRef>,
    pub infinity_string_: OptionalRef<InternalizedStringRef>,
    pub in_leap_year_string: OptionalRef<InternalizedStringRef>,
    pub input_string: OptionalRef<InternalizedStringRef>,
    pub instance_members_initializer_string: OptionalRef<InternalizedStringRef>,
    pub int16_array_string: OptionalRef<InternalizedStringRef>,
    pub int32_array_string: OptionalRef<InternalizedStringRef>,
    pub int8_array_string: OptionalRef<InternalizedStringRef>,
    pub is_extensible_string: OptionalRef<InternalizedStringRef>,
    pub iso8601_string: OptionalRef<InternalizedStringRef>,
    pub iso_day_string: OptionalRef<InternalizedStringRef>,
    pub iso_hour_string: OptionalRef<InternalizedStringRef>,
    pub iso_microsecond_string: OptionalRef<InternalizedStringRef>,
    pub iso_millisecond_string: OptionalRef<InternalizedStringRef>,
    pub iso_minute_string: OptionalRef<InternalizedStringRef>,
    pub iso_month_string: OptionalRef<InternalizedStringRef>,
    pub iso_nanosecond_string: OptionalRef<InternalizedStringRef>,
    pub iso_second_string: OptionalRef<InternalizedStringRef>,
    pub iso_year_string: OptionalRef<InternalizedStringRef>,
    pub iterator_string: OptionalRef<InternalizedStringRef>,
    pub js_memory_estimate_string: OptionalRef<InternalizedStringRef>,
    pub js_memory_range_string: OptionalRef<InternalizedStringRef>,
    pub keys_string: OptionalRef<InternalizedStringRef>,
    pub largest_unit_string: OptionalRef<InternalizedStringRef>,
    pub last_chunk_handling_string: OptionalRef<InternalizedStringRef>,
    pub last_index_string: OptionalRef<InternalizedStringRef>,
    pub let_string: OptionalRef<InternalizedStringRef>,
    pub line_string: OptionalRef<InternalizedStringRef>,
    pub linear_string: OptionalRef<InternalizedStringRef>,
    pub link_error_string: OptionalRef<InternalizedStringRef>,
    pub long_string: OptionalRef<InternalizedStringRef>,
    pub map_string: OptionalRef<InternalizedStringRef>,
    pub map_iterator_string: OptionalRef<InternalizedStringRef>,
    pub max_byte_length_string: OptionalRef<InternalizedStringRef>,
    pub medium_string: OptionalRef<InternalizedStringRef>,
    pub merge_fields_string: OptionalRef<InternalizedStringRef>,
    pub message_string: OptionalRef<InternalizedStringRef>,
    pub meta_string: OptionalRef<InternalizedStringRef>,
    pub microsecond_string: OptionalRef<InternalizedStringRef>,
    pub microseconds_string: OptionalRef<InternalizedStringRef>,
    pub millisecond_string: OptionalRef<InternalizedStringRef>,
    pub milliseconds_string: OptionalRef<InternalizedStringRef>,
    pub minus_infinity_string: OptionalRef<InternalizedStringRef>,
    pub minute_string: OptionalRef<InternalizedStringRef>,
    pub minutes_string: OptionalRef<InternalizedStringRef>,
    pub module_string: OptionalRef<InternalizedStringRef>,
    pub month_string: OptionalRef<InternalizedStringRef>,
    pub month_code_string: OptionalRef<InternalizedStringRef>,
    pub month_day_from_fields_string: OptionalRef<InternalizedStringRef>,
    pub months_string: OptionalRef<InternalizedStringRef>,
    pub months_in_year_string: OptionalRef<InternalizedStringRef>,
    pub multiline_string: OptionalRef<InternalizedStringRef>,
    pub nan_string_: OptionalRef<InternalizedStringRef>,
    pub nanosecond_string: OptionalRef<InternalizedStringRef>,
    pub nanoseconds_string: OptionalRef<InternalizedStringRef>,
    pub narrow_string: OptionalRef<InternalizedStringRef>,
    pub native_string: OptionalRef<InternalizedStringRef>,
    pub nfc_string: OptionalRef<InternalizedStringRef>,
    pub nfd_string: OptionalRef<InternalizedStringRef>,
    pub nfkc_string: OptionalRef<InternalizedStringRef>,
    pub nfkd_string: OptionalRef<InternalizedStringRef>,
    pub not_equal_string: OptionalRef<InternalizedStringRef>,
    pub null_string: OptionalRef<InternalizedStringRef>,
    pub null_to_string: OptionalRef<InternalizedStringRef>,
    pub number_string: OptionalRef<InternalizedStringRef>,
    pub number_string_: OptionalRef<InternalizedStringRef>,
    pub number_to_string: OptionalRef<InternalizedStringRef>,
    pub object_prototype_string: OptionalRef<InternalizedStringRef>,
    pub object_string: OptionalRef<InternalizedStringRef>,
    pub object_string_: OptionalRef<InternalizedStringRef>,
    pub object_to_string: OptionalRef<InternalizedStringRef>,
    pub offset_string: OptionalRef<InternalizedStringRef>,
    pub offset_nanoseconds_string: OptionalRef<InternalizedStringRef>,
    pub ok_string: OptionalRef<InternalizedStringRef>,
    pub other_string: OptionalRef<InternalizedStringRef>,
    pub overflow_string: OptionalRef<InternalizedStringRef>,
    pub own_keys_string: OptionalRef<InternalizedStringRef>,
    pub percent_string: OptionalRef<InternalizedStringRef>,
    pub plain_date_string: OptionalRef<InternalizedStringRef>,
    pub plain_time_string: OptionalRef<InternalizedStringRef>,
    pub position_string: OptionalRef<InternalizedStringRef>,
    pub prevent_extensions_string: OptionalRef<InternalizedStringRef>,
    pub private_constructor_string: OptionalRef<InternalizedStringRef>,
    pub promise_string: OptionalRef<InternalizedStringRef>,
    pub promise_string_: OptionalRef<InternalizedStringRef>,
    pub proto_string: OptionalRef<InternalizedStringRef>,
    pub proxy_string: OptionalRef<InternalizedStringRef>,
    pub proxy_string_: OptionalRef<InternalizedStringRef>,
    pub query_colon_string: OptionalRef<InternalizedStringRef>,
    pub range_error_string: OptionalRef<InternalizedStringRef>,
    pub raw_json_string: OptionalRef<InternalizedStringRef>,
    pub raw_string: OptionalRef<InternalizedStringRef>,
    pub read_string: OptionalRef<InternalizedStringRef>,
    pub reference_error_string: OptionalRef<InternalizedStringRef>,
    pub reflect_get_string: OptionalRef<InternalizedStringRef>,
    pub reflect_has_string: OptionalRef<InternalizedStringRef>,
    pub regexp_string: OptionalRef<InternalizedStringRef>,
    pub regexp_to_string: OptionalRef<InternalizedStringRef>,
    pub reject_string: OptionalRef<InternalizedStringRef>,
    pub relative_to_string: OptionalRef<InternalizedStringRef>,
    pub resizable_string: OptionalRef<InternalizedStringRef>,
    pub resizable_array_buffer_string: OptionalRef<InternalizedStringRef>,
    pub return_string: OptionalRef<InternalizedStringRef>,
    pub revoke_string: OptionalRef<InternalizedStringRef>,
    pub rounding_increment_string: OptionalRef<InternalizedStringRef>,
    pub rounding_mode_string: OptionalRef<InternalizedStringRef>,
    pub runtime_error_string: OptionalRef<InternalizedStringRef>,
    pub script_string: OptionalRef<InternalizedStringRef>,
    pub script_string_: OptionalRef<InternalizedStringRef>,
    pub second_string: OptionalRef<InternalizedStringRef>,
    pub seconds_string: OptionalRef<InternalizedStringRef>,
    pub sentence_string: OptionalRef<InternalizedStringRef>,
    pub set_space_string: OptionalRef<InternalizedStringRef>,
    pub set_string: OptionalRef<InternalizedStringRef>,
    pub set_string_: OptionalRef<InternalizedStringRef>,
    pub set_iterator_string: OptionalRef<InternalizedStringRef>,
    pub set_prototype_of_string: OptionalRef<InternalizedStringRef>,
    pub shadow_realm_string: OptionalRef<InternalizedStringRef>,
    pub shared_array_buffer_string: OptionalRef<InternalizedStringRef>,
    pub short_string: OptionalRef<InternalizedStringRef>,
    pub sign_string: OptionalRef<InternalizedStringRef>,
    pub size_string: OptionalRef<InternalizedStringRef>,
    pub smallest_unit_string: OptionalRef<InternalizedStringRef>,
    pub source_string: OptionalRef<InternalizedStringRef>,
    pub source_text_string: OptionalRef<InternalizedStringRef>,
    pub stack_string: OptionalRef<InternalizedStringRef>,
    pub stack_trace_limit_string: OptionalRef<InternalizedStringRef>,
    pub static_initializer_string: OptionalRef<InternalizedStringRef>,
    pub sticky_string: OptionalRef<InternalizedStringRef>,
    pub string_string: OptionalRef<InternalizedStringRef>,
    pub string_string_: OptionalRef<InternalizedStringRef>,
    pub string_to_string: OptionalRef<InternalizedStringRef>,
    pub suppressed_string: OptionalRef<InternalizedStringRef>,
    pub suppressed_error_string: OptionalRef<InternalizedStringRef>,
    pub suspend_error_string: OptionalRef<InternalizedStringRef>,
    pub symbol_iterator_string: OptionalRef<InternalizedStringRef>,
    pub symbol_match_all_string: OptionalRef<InternalizedStringRef>,
    pub symbol_replace_string: OptionalRef<InternalizedStringRef>,
    pub symbol_species_string: OptionalRef<InternalizedStringRef>,
    pub symbol_species_string_: OptionalRef<InternalizedStringRef>,
    pub symbol_split_string: OptionalRef<InternalizedStringRef>,
    pub symbol_string: OptionalRef<InternalizedStringRef>,
    pub symbol_string_: OptionalRef<InternalizedStringRef>,
    pub syntax_error_string: OptionalRef<InternalizedStringRef>,
    pub target_string: OptionalRef<InternalizedStringRef>,
    pub this_string: OptionalRef<InternalizedStringRef>,
    pub throw_string: OptionalRef<InternalizedStringRef>,
    pub timed_out_string: OptionalRef<InternalizedStringRef>,
    pub time_zone_string: OptionalRef<InternalizedStringRef>,
    pub time_zone_id_string: OptionalRef<InternalizedStringRef>,
    pub time_zone_name_string: OptionalRef<InternalizedStringRef>,
    pub to_json_string: OptionalRef<InternalizedStringRef>,
    pub to_string_string: OptionalRef<InternalizedStringRef>,
    pub total_string: OptionalRef<InternalizedStringRef>,
    pub true_string: OptionalRef<InternalizedStringRef>,
    pub typed_array_length_string: OptionalRef<InternalizedStringRef>,
    pub type_error_string: OptionalRef<InternalizedStringRef>,
    pub uint16_array_string: OptionalRef<InternalizedStringRef>,
    pub uint32_array_string: OptionalRef<InternalizedStringRef>,
    pub uint8_array_string: OptionalRef<InternalizedStringRef>,
    pub uint8_clamped_array_string: OptionalRef<InternalizedStringRef>,
    pub undefined_string: OptionalRef<InternalizedStringRef>,
    pub undefined_to_string: OptionalRef<InternalizedStringRef>,
    pub unicode_string: OptionalRef<InternalizedStringRef>,
    pub unicode_sets_string: OptionalRef<InternalizedStringRef>,
    pub unit_string: OptionalRef<InternalizedStringRef>,
    pub uri_error_string: OptionalRef<InternalizedStringRef>,
    pub utc_string: OptionalRef<InternalizedStringRef>,
    pub weak_map_string: OptionalRef<InternalizedStringRef>,
    pub weak_ref_string: OptionalRef<InternalizedStringRef>,
    pub weak_set_string: OptionalRef<InternalizedStringRef>,
    pub web_assembly_exception_string: OptionalRef<InternalizedStringRef>,
    pub web_assembly_module_string: OptionalRef<InternalizedStringRef>,
    pub week_string: OptionalRef<InternalizedStringRef>,
    pub week_of_year_string: OptionalRef<InternalizedStringRef>,
    pub weeks_string: OptionalRef<InternalizedStringRef>,
    pub with_string: OptionalRef<InternalizedStringRef>,
    pub word_string: OptionalRef<InternalizedStringRef>,
    pub written_string: OptionalRef<InternalizedStringRef>,
    pub year_string: OptionalRef<InternalizedStringRef>,
    pub year_month_from_fields_string: OptionalRef<InternalizedStringRef>,
    pub year_of_week_string: OptionalRef<InternalizedStringRef>,
    pub years_string: OptionalRef<InternalizedStringRef>,
    pub not_mapped_symbol: OptionalRef<SymbolRef>,
    pub uninitialized_symbol: OptionalRef<SymbolRef>,
    pub megamorphic_symbol: OptionalRef<SymbolRef>,
    pub elements_transition_symbol: OptionalRef<SymbolRef>,
    pub mega_dom_symbol: OptionalRef<SymbolRef>,
    pub array_buffer_wasm_memory_symbol: OptionalRef<SymbolRef>,
    pub call_site_info_symbol: OptionalRef<SymbolRef>,
    pub class_fields_symbol: OptionalRef<SymbolRef>,
    pub class_positions_symbol: OptionalRef<SymbolRef>,
    pub detached_symbol: OptionalRef<SymbolRef>,
    pub error_end_pos_symbol: OptionalRef<SymbolRef>,
    pub error_message_symbol: OptionalRef<SymbolRef>,
    pub error_script_symbol: OptionalRef<SymbolRef>,
    pub error_stack_symbol: OptionalRef<SymbolRef>,
    pub error_start_pos_symbol: OptionalRef<SymbolRef>,
    pub frozen_symbol: OptionalRef<SymbolRef>,
    pub interpreter_trampoline_symbol: OptionalRef<SymbolRef>,
    pub native_context_index_symbol: OptionalRef<SymbolRef>,
    pub nonextensible_symbol: OptionalRef<SymbolRef>,
    pub promise_debug_message_symbol: OptionalRef<SymbolRef>,
    pub promise_forwarding_handler_symbol: OptionalRef<SymbolRef>,
    pub promise_handled_by_symbol: OptionalRef<SymbolRef>,
    pub promise_awaited_by_symbol: OptionalRef<SymbolRef>,
    pub regexp_result_regexp_input_symbol: OptionalRef<SymbolRef>,
    pub regexp_result_regexp_last_index_symbol: OptionalRef<SymbolRef>,
    pub sealed_symbol: OptionalRef<SymbolRef>,
    pub template_literal_function_literal_id_symbol: OptionalRef<SymbolRef>,
    pub template_literal_slot_id_symbol: OptionalRef<SymbolRef>,
    pub wasm_cross_instance_call_symbol: OptionalRef<SymbolRef>,
    pub wasm_exception_tag_symbol: OptionalRef<SymbolRef>,
    pub wasm_exception_values_symbol: OptionalRef<SymbolRef>,
    pub wasm_uncatchable_symbol: OptionalRef<SymbolRef>,
    pub wasm_debug_proxy_cache_symbol: OptionalRef<SymbolRef>,
    pub wasm_debug_proxy_names_symbol: OptionalRef<SymbolRef>,
    pub async_iterator_symbol: OptionalRef<SymbolRef>,
    pub intl_fallback_symbol: OptionalRef<SymbolRef>,
    pub match_symbol: OptionalRef<SymbolRef>,
    pub search_symbol: OptionalRef<SymbolRef>,
    pub unscopables_symbol: OptionalRef<SymbolRef>,
    pub dispose_symbol: OptionalRef<SymbolRef>,
    pub async_dispose_symbol: OptionalRef<SymbolRef>,
    pub has_instance_symbol: OptionalRef<SymbolRef>,
    pub to_string_tag_symbol: OptionalRef<SymbolRef>,
    pub promise_fulfill_reaction_job_task_map: OptionalRef<MapRef>,
    pub promise_reject_reaction_job_task_map: OptionalRef<MapRef>,
    pub async_resume_task_map: OptionalRef<MapRef>,
    pub callable_task_map: OptionalRef<MapRef>,
    pub callback_task_map: OptionalRef<MapRef>,
    pub promise_resolve_thenable_job_task_map: OptionalRef<MapRef>,
    pub access_check_info_map: OptionalRef<MapRef>,
    pub accessor_pair_map: OptionalRef<MapRef>,
    pub aliased_arguments_entry_map: OptionalRef<MapRef>,
    pub array_boilerplate_description_map: OptionalRef<MapRef>,
    pub async_generator_request_map: OptionalRef<MapRef>,
    pub break_point_map: OptionalRef<MapRef>,
    pub break_point_info_map: OptionalRef<MapRef>,
    pub bytecode_wrapper_map: OptionalRef<MapRef>,
    pub call_site_info_map: OptionalRef<MapRef>,
    pub class_boilerplate_map: OptionalRef<MapRef>,
    pub class_positions_map: OptionalRef<MapRef>,
    pub code_wrapper_map: OptionalRef<MapRef>,
    pub debug_script_scope_info_map: OptionalRef<MapRef>,
    pub enum_cache_map: OptionalRef<MapRef>,
    pub error_stack_data_map: OptionalRef<MapRef>,
    pub for_in_enumerator_holder_map: OptionalRef<MapRef>,
    pub function_template_rare_data_map: OptionalRef<MapRef>,
    pub module_request_map: OptionalRef<MapRef>,
    pub promise_capability_map: OptionalRef<MapRef>,
    pub promise_reaction_map: OptionalRef<MapRef>,
    pub property_descriptor_object_map: OptionalRef<MapRef>,
    pub prototype_info_map: OptionalRef<MapRef>,
    pub prototype_shared_closure_info_map: OptionalRef<MapRef>,
    pub regexp_boilerplate_description_map: OptionalRef<MapRef>,
    pub regexp_data_wrapper_map: OptionalRef<MapRef>,
    pub script_map: OptionalRef<MapRef>,
    pub script_or_module_map: OptionalRef<MapRef>,
    pub module_info_entry_map: OptionalRef<MapRef>,
    pub stack_frame_info_map: OptionalRef<MapRef>,
    pub stack_trace_info_map: OptionalRef<MapRef>,
    pub template_object_description_map: OptionalRef<MapRef>,
    pub tuple2_map: OptionalRef<MapRef>,
    pub wasm_exception_tag_map: OptionalRef<MapRef>,
    pub allocation_site_map: OptionalRef<MapRef>,
    pub constructor_string: OptionalRef<InternalizedStringRef>,
    pub next_string: OptionalRef<InternalizedStringRef>,
    pub resolve_string: OptionalRef<InternalizedStringRef>,
    pub then_string: OptionalRef<InternalizedStringRef>,
    pub value_of_string: OptionalRef<InternalizedStringRef>,
    pub iterator_symbol: OptionalRef<SymbolRef>,
    pub match_all_symbol: OptionalRef<SymbolRef>,
    pub replace_symbol: OptionalRef<SymbolRef>,
    pub species_symbol: OptionalRef<SymbolRef>,
    pub split_symbol: OptionalRef<SymbolRef>,
    pub to_primitive_symbol: OptionalRef<SymbolRef>,
    pub is_concat_spreadable_symbol: OptionalRef<SymbolRef>,
    pub load_handler1_map: OptionalRef<MapRef>,
    pub load_handler2_map: OptionalRef<MapRef>,
    pub load_handler3_map: OptionalRef<MapRef>,
    pub load_handler4_map: OptionalRef<MapRef>,
    pub load_handler5_map: OptionalRef<MapRef>,
    pub store_handler0_map: OptionalRef<MapRef>,
    pub store_handler1_map: OptionalRef<MapRef>,
    pub store_handler2_map: OptionalRef<MapRef>,
    pub store_handler3_map: OptionalRef<MapRef>,
    pub external_map: OptionalRef<MapRef>,
    pub message_object_map: OptionalRef<MapRef>,
    pub cpp_heap_external_map: OptionalRef<MapRef>,
    pub cpp_gc_managed_base_map: OptionalRef<MapRef>,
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
        *(*this).mutex_depth_address = (*(*this).mutex_depth_address).wrapping_sub(1);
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
            (*V8_FLAGS.p()).trace_heap_broker.to_bool(),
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
            NexusConfig::from_background_thread(Self::isolate(this), LocalIsolate::heap(Self::local_isolate(this)))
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
        Self::set_canonical_handles(this, std::ptr::null_mut::<IdentityMapZoneAllocationPolicy<*mut usize>>());
        {
            rt::scoped!(
                UniquePtrCanonicalHandlesMap,
                canonical_handles = <CompilationInfoT as DetachCanonicalHandles>::detach_canonical_handles(info)
            );
            if canonical_handles.to_bool() {
                IdentityMapZoneAllocationPolicy::<*mut usize>::clear(canonical_handles.arrow());
            }
        }
    }

    #[inline]
    pub unsafe fn get_or_create_data<T: Copy, T_2: Copy>(
        this: *mut Self,
        object: T,
        flags: FlagsFooEnum,
    ) -> *mut ObjectData
    where
        Self: CanonicalPersistentHandle<T, T_2>,
    {
        Self::get_or_create_data_object_2(
            this,
            Handle::<Object>::from_handle::<T_2>(
                <Self as CanonicalPersistentHandle<T, T_2>>::canonical_persistent_handle(this, object),
            ),
            flags,
        )
    }

    #[inline]
    pub unsafe fn try_get_or_create_data<T: Copy, T_2: Copy>(
        this: *mut Self,
        object: T,
        flags: FlagsFooEnum,
    ) -> *mut ObjectData
    where
        Self: CanonicalPersistentHandle<T, T_2>,
    {
        Self::try_get_or_create_data_object_2(
            this,
            Handle::<Object>::from_handle::<T_2>(
                <Self as CanonicalPersistentHandle<T, T_2>>::canonical_persistent_handle(this, object),
            ),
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
        let mut heap_object = TaggedHeapObject::new();
        if try_cast_tagged::<T, TaggedHeapObject, TaggedHeapObject, HeapObject, CastTraitsHeapObject, ()>(
            object,
            &raw mut heap_object,
        ) {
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
        let find_result = IdentityMapZoneAllocationPolicy::<*mut usize>::find_or_insert_tagged(
            (*this).canonical_handles,
            TaggedObject::from_tagged_impl(object.base.base),
        );
        if find_result.already_exists {
            return Handle::with_location(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry =
                LocalHeap::new_persistent_handle::<Tagged<T>, T>(LocalIsolate::heap(Self::local_isolate(this)), object)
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
        let mut heap_object = TaggedHeapObject::new();
        if try_cast_tagged_union::<T, TaggedHeapObject, TaggedHeapObject, HeapObject, CastTraitsHeapObject, ()>(
            object,
            &raw mut heap_object,
        ) {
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
        let find_result = IdentityMapZoneAllocationPolicy::<*mut usize>::find_or_insert_tagged(
            (*this).canonical_handles,
            TaggedObject::from_tagged_impl(object.base.base),
        );
        if find_result.already_exists {
            return Handle::with_location(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::new_persistent_handle::<TaggedUnion<T>, T>(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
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
        let mut heap_object = TaggedHeapObject::new();
        if try_cast_tagged_union::<T, TaggedObject, TaggedHeapObject, HeapObject, CastTraitsHeapObject, ()>(
            object,
            &raw mut heap_object,
        ) {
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
        let find_result = IdentityMapZoneAllocationPolicy::<*mut usize>::find_or_insert_tagged(
            (*this).canonical_handles,
            object.base,
        );
        if find_result.already_exists {
            return Handle::with_location(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::new_persistent_handle::<TaggedUnion<T, TaggedObject>, T>(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry = Self::allocate_persistent_handle(this, object.base);
        }
        Handle::with_location(*find_result.entry)
    }

    #[inline]
    pub unsafe fn canonical_persistent_handle_handle<T: Copy>(this: *mut Self, object: Handle<T>) -> Handle<T> {
        if object.base.is_null() {
            // Can't deref a null handle.
            return object;
        }
        Self::canonical_persistent_handle::<T>(this, object.deref())
    }

    #[inline]
    pub unsafe fn get_or_create_data_object(
        this: *mut Self,
        object: TaggedObject,
        flags: FlagsFooEnum,
    ) -> *mut ObjectData {
        Self::get_or_create_data_object_2(this, Self::canonical_persistent_handle_object(this, object), flags)
    }

    #[inline]
    pub unsafe fn try_get_or_create_data_object(
        this: *mut Self,
        object: TaggedObject,
        flags: FlagsFooEnum,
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
        let mut heap_object = TaggedHeapObject::new();
        if try_cast_tagged::<FieldType, TaggedObject, TaggedHeapObject, HeapObject, CastTraitsHeapObject, ()>(
            object,
            &raw mut heap_object,
        ) {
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
        let find_result = IdentityMapZoneAllocationPolicy::<*mut usize>::find_or_insert_tagged(
            (*this).canonical_handles,
            object.base,
        );
        if find_result.already_exists {
            return Handle::with_location(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::new_persistent_handle::<Tagged<FieldType, TaggedObject>, FieldType>(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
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
        let mut heap_object = TaggedHeapObject::new();
        if try_cast::<TaggedHeapObject, TaggedHeapObject, HeapObject, HeapObject, (), (), (), (), (), (), false>(
            object,
            &raw mut heap_object,
        ) {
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
        let find_result = IdentityMapZoneAllocationPolicy::<*mut usize>::find_or_insert_tagged(
            (*this).canonical_handles,
            TaggedObject::from_tagged_impl(object.base),
        );
        if find_result.already_exists {
            return Handle::with_location(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::new_persistent_handle::<TaggedHeapObject, HeapObject>(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry = Self::allocate_persistent_handle(this, TaggedObject::from_tagged_impl(object.base));
        }
        Handle::with_location(*find_result.entry)
    }

    #[inline]
    pub unsafe fn canonical_persistent_handle_object(this: *mut Self, object: TaggedObject) -> Handle<Object> {
        let mut heap_object = TaggedHeapObject::new();
        if try_cast::<TaggedObject, TaggedHeapObject, HeapObject, Object, (), (), (), (), (), (), false>(
            object,
            &raw mut heap_object,
        ) {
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
        let find_result =
            IdentityMapZoneAllocationPolicy::<*mut usize>::find_or_insert_tagged((*this).canonical_handles, object);
        if find_result.already_exists {
            return Handle::with_location(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::new_persistent_handle::<TaggedObject, Object>(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry = Self::allocate_persistent_handle(this, object);
        }
        Handle::with_location(*find_result.entry)
    }

    #[inline]
    pub unsafe fn canonical_persistent_handle_smi(this: *mut Self, object: TaggedSmi) -> Handle<Smi> {
        let mut heap_object = TaggedHeapObject::new();
        if try_cast_smi::<TaggedHeapObject, HeapObject, CastTraitsHeapObject, ()>(object, &raw mut heap_object) {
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
        let find_result = IdentityMapZoneAllocationPolicy::<*mut usize>::find_or_insert_tagged(
            (*this).canonical_handles,
            TaggedObject::from_tagged_impl(object.base),
        );
        if find_result.already_exists {
            return Handle::with_location(*find_result.entry);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !Self::local_isolate(this).is_null() {
            *find_result.entry = LocalHeap::new_persistent_handle::<TaggedSmi, Smi>(
                LocalIsolate::heap(Self::local_isolate(this)),
                object,
            )
            .base
            .location();
        } else {
            *find_result.entry = Self::allocate_persistent_handle(this, TaggedObject::from_tagged_impl(object.base));
        }
        Handle::with_location(*find_result.entry)
    }

    #[inline]
    pub unsafe fn canonical_persistent_handle_handle_heap_object(
        this: *mut Self,
        object: Handle<HeapObject>,
    ) -> Handle<HeapObject> {
        if object.base.is_null() {
            // Can't deref a null handle.
            return object;
        }
        Self::canonical_persistent_handle_heap_object(this, object.deref_heap_object())
    }

    #[inline]
    pub unsafe fn canonical_persistent_handle_handle_object(this: *mut Self, object: Handle<Object>) -> Handle<Object> {
        if object.base.is_null() {
            // Can't deref a null handle.
            return object;
        }
        Self::canonical_persistent_handle_object(this, object.deref_object())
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
        (*this).dependencies = dependencies;
    }

    #[inline]
    pub unsafe fn dependencies(this: *const Self) -> *mut CompilationDependencies { (*this).dependencies }

    #[inline]
    pub unsafe fn set_canonical_handles(
        this: *mut Self,
        canonical_handles: *mut IdentityMapZoneAllocationPolicy<*mut usize>,
    ) {
        (*this).canonical_handles = canonical_handles;
    }

    pub const MINIMAL_REFS_BUCKET_COUNT: u32 = 8;

    pub const INITIAL_REFS_BUCKET_COUNT: u32 = 16;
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

impl CanonicalPersistentHandle<TaggedHeapObject, HeapObject> for JSHeapBroker {
    #[inline(always)]
    unsafe fn canonical_persistent_handle(this: *mut Self, object: TaggedHeapObject) -> Handle<HeapObject> {
        JSHeapBroker::canonical_persistent_handle_heap_object(this, object)
    }
}

impl CanonicalPersistentHandle<TaggedSmi, Smi> for JSHeapBroker {
    #[inline(always)]
    unsafe fn canonical_persistent_handle(this: *mut Self, object: TaggedSmi) -> Handle<Smi> {
        JSHeapBroker::canonical_persistent_handle_smi(this, object)
    }
}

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
        if JSHeapBroker::tracing_enabled(this.broker) && (*V8_FLAGS.p()).trace_heap_broker_verbose.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, basic_string<i8>);
                StdoutStream::construct(t.p());
                shl_2::<StdoutStream, i8, CharTraitsI8>(
                    shl_void(
                        shl::<StdoutStream, 5>(
                            shl_2::<StdoutStream, *const i8, CharTraitsI8>(
                                shl::<StdoutStream, 9>(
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
    pub unparked_scope: optional_2<UnparkedScope, OptionalMoveBaseUnparkedScope>,
}

impl UnparkedScopeIfNeeded {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<UnparkedScope, OptionalMoveBaseUnparkedScope>::destroy(&raw mut (*this).unparked_scope);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, broker: *mut JSHeapBroker, extra_condition: bool) {
        (*this).unparked_scope = optional_2::<UnparkedScope, OptionalMoveBaseUnparkedScope>::new();
        if !broker.is_null() && extra_condition {
            let local_isolate = JSHeapBroker::local_isolate(broker);
            if !local_isolate.is_null() && LocalHeap::is_parked(LocalIsolate::heap(local_isolate)) {
                optional_2::<UnparkedScope, OptionalMoveBaseUnparkedScope>::emplace::<LocalHeap>(
                    &raw mut (*this).unparked_scope,
                    &mut LocalIsolate::heap(local_isolate),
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
        (*this).unparked_scope = optional_2::<UnparkedScope, OptionalMoveBaseUnparkedScope>::new();
        if extra_condition && !local_isolate.is_null() && LocalHeap::is_parked(LocalIsolate::heap(local_isolate)) {
            optional_2::<UnparkedScope, OptionalMoveBaseUnparkedScope>::emplace::<LocalHeap>(
                &raw mut (*this).unparked_scope,
                &mut LocalIsolate::heap(local_isolate),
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
    pub canonical_handles: UniquePtrCanonicalHandlesMap,
    pub broker: *mut JSHeapBroker,
}

impl JSHeapBrokerScopeForTesting {
    #[inline]
    pub unsafe fn with_isolate(broker: *mut JSHeapBroker, isolate: *mut Isolate, zone: *mut Zone) -> Self {
        Self::new(
            broker,
            make_unique::<IdentityMapZoneAllocationPolicy<*mut usize>>(
                IdentityMapZoneAllocationPolicy::<*mut usize>::new(
                    Isolate::heap(isolate),
                    ZoneAllocationPolicy::with_zone(zone),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn new(broker: *mut JSHeapBroker, mut canonical_handles: UniquePtrCanonicalHandlesMap) -> Self {
        let _canonical_handles = rt::guard(&raw mut canonical_handles);
        let this =
            Self { canonical_handles: UniquePtrCanonicalHandlesMap::new_move(&raw mut canonical_handles), broker };
        JSHeapBroker::set_canonical_handles(this.broker, this.canonical_handles.get());
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        JSHeapBroker::set_canonical_handles(
            (*this).broker,
            std::ptr::null_mut::<IdentityMapZoneAllocationPolicy<*mut usize>>(),
        );
        UniquePtrCanonicalHandlesMap::destroy::<(), (), ()>(&raw mut (*this).canonical_handles);
    }
}

pub unsafe fn try_make_ref_from_data<T: Copy>(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalRef<T>
where
    OptionalRef<T>: New<T>,
    T: heap_refs::Construct,
{
    if data.is_null() {
        return OptionalRef::new();
    }
    <OptionalRef<T> as New<T>>::new({
        rt::local!(T, v = <T as heap_refs::Construct>::construct(data, true));
        *v
    })
}

pub unsafe fn try_make_ref_from_data_2(broker: *mut JSHeapBroker, data: *mut ObjectData) -> OptionalRef<ObjectRef> {
    if data.is_null() {
        return OptionalRef::new();
    }
    OptionalRef::<ObjectRef>::from_ref_object_ref(ObjectRef::new(data))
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
    flags: FlagsFooEnum,
) -> OptionalRef<U>
where
    OptionalRef<U>: New<U>,
    U: heap_refs::Construct,
{
    let data = JSHeapBroker::try_get_or_create_data::<Tagged<T>, T>(broker, object, flags);
    if data.is_null() {
        trace_broker_missing!(broker, object);
    }
    try_make_ref_from_data::<U>(broker, data)
}

pub trait TryMakeRef<T, U, T_2>: Sized {
    unsafe fn try_make_ref(broker: *mut JSHeapBroker, object: T, flags: FlagsFooEnum) -> OptionalRef<U>;
}

pub unsafe fn try_make_ref_heap_object(
    broker: *mut JSHeapBroker,
    object: TaggedHeapObject,
    flags: FlagsFooEnum,
) -> OptionalRef<HeapObjectRef> {
    let data = JSHeapBroker::try_get_or_create_data::<TaggedHeapObject, HeapObject>(broker, object, flags);
    if data.is_null() {
        trace_broker_missing_2!(broker, object);
    }
    try_make_ref_from_data::<HeapObjectRef>(broker, data)
}

pub trait TryMakeRef_2<T, T_2>: Sized {
    unsafe fn try_make_ref(broker: *mut JSHeapBroker, object: T, flags: FlagsFooEnum) -> OptionalRef<ObjectRef>;
}

pub unsafe fn try_make_ref_object(
    broker: *mut JSHeapBroker,
    object: TaggedObject,
    flags: FlagsFooEnum,
) -> OptionalRef<ObjectRef> {
    let data = JSHeapBroker::try_get_or_create_data_object(broker, object, flags);
    if data.is_null() {
        trace_broker_missing_2!(broker, object);
    }
    try_make_ref_from_data_2(broker, data)
}

pub unsafe fn try_make_ref_smi(
    broker: *mut JSHeapBroker,
    object: TaggedSmi,
    flags: FlagsFooEnum,
) -> OptionalRef<ObjectRef> {
    let data = JSHeapBroker::try_get_or_create_data::<TaggedSmi, Smi>(broker, object, flags);
    if data.is_null() {
        trace_broker_missing_2!(broker, object);
    }
    try_make_ref_from_data_2(broker, data)
}

pub unsafe fn try_make_ref_js_callable(
    broker: *mut JSHeapBroker,
    object: TaggedUnion<UnionJSFunctionJSBoundFunction>,
    flags: FlagsFooEnum,
) -> OptionalRef<JSReceiverRef> {
    let data = JSHeapBroker::try_get_or_create_data::<
        TaggedUnion<UnionJSFunctionJSBoundFunction>,
        UnionJSFunctionJSBoundFunction,
    >(broker, object, flags);
    if data.is_null() {
        trace_broker_missing!(broker, object);
    }
    try_make_ref_from_data::<JSReceiverRef>(broker, data)
}

pub unsafe fn try_make_ref_union<T: Copy>(
    broker: *mut JSHeapBroker,
    object: TaggedUnion<T>,
    flags: FlagsFooEnum,
) -> OptionalRef<ObjectRef> {
    let data = JSHeapBroker::try_get_or_create_data::<TaggedUnion<T>, T>(broker, object, flags);
    if data.is_null() {
        trace_broker_missing!(broker, object);
    }
    try_make_ref_from_data_2(broker, data)
}

pub unsafe fn try_make_ref_union_2<T: Copy>(
    broker: *mut JSHeapBroker,
    object: TaggedUnion<T, TaggedObject>,
    flags: FlagsFooEnum,
) -> OptionalRef<ObjectRef> {
    let data = JSHeapBroker::try_get_or_create_data::<TaggedUnion<T, TaggedObject>, T>(broker, object, flags);
    if data.is_null() {
        trace_broker_missing!(broker, object);
    }
    try_make_ref_from_data_2(broker, data)
}

impl<T: Copy, U: Copy> TryMakeRef<Tagged<T>, U, T> for *mut JSHeapBroker
where
    OptionalRef<U>: New<U>,
    U: heap_refs::Construct,
{
    #[inline(always)]
    unsafe fn try_make_ref(broker: Self, object: Tagged<T>, flags: FlagsFooEnum) -> OptionalRef<U> {
        try_make_ref::<T, U>(broker, object, flags)
    }
}

impl TryMakeRef<TaggedHeapObject, HeapObjectRef, HeapObject> for *mut JSHeapBroker {
    #[inline(always)]
    unsafe fn try_make_ref(broker: Self, object: TaggedHeapObject, flags: FlagsFooEnum) -> OptionalRef<HeapObjectRef> {
        try_make_ref_heap_object(broker, object, flags)
    }
}

impl TryMakeRef_2<TaggedObject, Object> for *mut JSHeapBroker {
    #[inline(always)]
    unsafe fn try_make_ref(broker: Self, object: TaggedObject, flags: FlagsFooEnum) -> OptionalRef<ObjectRef> {
        try_make_ref_object(broker, object, flags)
    }
}

impl TryMakeRef_2<TaggedSmi, Smi> for *mut JSHeapBroker {
    #[inline(always)]
    unsafe fn try_make_ref(broker: Self, object: TaggedSmi, flags: FlagsFooEnum) -> OptionalRef<ObjectRef> {
        try_make_ref_smi(broker, object, flags)
    }
}

impl TryMakeRef<TaggedUnion<UnionJSFunctionJSBoundFunction>, JSReceiverRef, UnionJSFunctionJSBoundFunction>
    for *mut JSHeapBroker
{
    #[inline(always)]
    unsafe fn try_make_ref(
        broker: Self,
        object: TaggedUnion<UnionJSFunctionJSBoundFunction>,
        flags: FlagsFooEnum,
    ) -> OptionalRef<JSReceiverRef> {
        try_make_ref_js_callable(broker, object, flags)
    }
}

impl<T: Copy> TryMakeRef_2<TaggedUnion<T>, T> for *mut JSHeapBroker {
    #[inline(always)]
    unsafe fn try_make_ref(broker: Self, object: TaggedUnion<T>, flags: FlagsFooEnum) -> OptionalRef<ObjectRef> {
        try_make_ref_union::<T>(broker, object, flags)
    }
}

impl<T: Copy> TryMakeRef_2<TaggedUnion<T, TaggedObject>, T> for *mut JSHeapBroker {
    #[inline(always)]
    unsafe fn try_make_ref(
        broker: Self,
        object: TaggedUnion<T, TaggedObject>,
        flags: FlagsFooEnum,
    ) -> OptionalRef<ObjectRef> {
        try_make_ref_union_2::<T>(broker, object, flags)
    }
}

pub unsafe fn try_make_ref_handle<T: Copy, U: Copy>(
    broker: *mut JSHeapBroker,
    object: Handle<T>,
    flags: FlagsFooEnum,
) -> OptionalRef<U>
where
    OptionalRef<U>: New<U>,
    U: heap_refs::Construct,
{
    let data = JSHeapBroker::try_get_or_create_data_object_2(broker, Handle::<Object>::from_handle::<T>(object), flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, basic_string<i8>);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl::<StdoutStream, 2>(
                        shl_3::<StdoutStream, i32>(
                            shl::<StdoutStream, 2>(
                                shl::<StdoutStream, 36>(
                                    shl::<StdoutStream, 3>(
                                        shl_4::<StdoutStream, *const Brief>(
                                            shl::<StdoutStream, 16>(
                                                shl::<StdoutStream, 9>(
                                                    shl_string_2(t.live(), {
                                                        JSHeapBroker::trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    rt::literal(b"Missing \0"),
                                                ),
                                                rt::literal(b"ObjectData for \0"),
                                            ),
                                            &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                                                object.deref().base.base,
                                            ),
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
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
    }
    try_make_ref_from_data::<U>(broker, data)
}

pub unsafe fn try_make_ref_handle_heap_object(
    broker: *mut JSHeapBroker,
    object: Handle<HeapObject>,
    flags: FlagsFooEnum,
) -> OptionalRef<HeapObjectRef> {
    let data = JSHeapBroker::try_get_or_create_data_object_2(
        broker,
        Handle::<Object>::from_handle::<HeapObject>(object),
        flags,
    );
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, basic_string<i8>);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl::<StdoutStream, 2>(
                        shl_3::<StdoutStream, i32>(
                            shl::<StdoutStream, 2>(
                                shl::<StdoutStream, 36>(
                                    shl::<StdoutStream, 3>(
                                        shl_4::<StdoutStream, *const Brief>(
                                            shl::<StdoutStream, 16>(
                                                shl::<StdoutStream, 9>(
                                                    shl_string_2(t.live(), {
                                                        JSHeapBroker::trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    rt::literal(b"Missing \0"),
                                                ),
                                                rt::literal(b"ObjectData for \0"),
                                            ),
                                            &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                                                object.deref_heap_object().base,
                                            ),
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
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
    }
    try_make_ref_from_data::<HeapObjectRef>(broker, data)
}

pub unsafe fn try_make_ref_handle_object(
    broker: *mut JSHeapBroker,
    object: Handle<Object>,
    flags: FlagsFooEnum,
) -> OptionalRef<ObjectRef> {
    let data = JSHeapBroker::try_get_or_create_data_object_2(broker, object, flags);
    if data.is_null() {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, basic_string<i8>);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl::<StdoutStream, 2>(
                        shl_3::<StdoutStream, i32>(
                            shl::<StdoutStream, 2>(
                                shl::<StdoutStream, 36>(
                                    shl::<StdoutStream, 3>(
                                        shl_4::<StdoutStream, *const Brief>(
                                            shl::<StdoutStream, 16>(
                                                shl::<StdoutStream, 9>(
                                                    shl_string_2(t.live(), {
                                                        JSHeapBroker::trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    rt::literal(b"Missing \0"),
                                                ),
                                                rt::literal(b"ObjectData for \0"),
                                            ),
                                            &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                                                object.deref_object().base,
                                            ),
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
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
    }
    try_make_ref_from_data_2(broker, data)
}

pub unsafe fn make_ref<T: Copy, U: Copy, T_2: Copy>(broker: *mut JSHeapBroker, object: T) -> U
where
    *mut JSHeapBroker: TryMakeRef<T, U, T_2>,
    U: heap_refs::Construct,
{
    <*mut JSHeapBroker as TryMakeRef<T, U, T_2>>::try_make_ref(broker, object, FlagsFooEnum::from_flag(CRASH_ON_ERROR))
        .value()
}

pub unsafe fn make_ref_object(broker: *mut JSHeapBroker, object: TaggedObject) -> ObjectRef {
    try_make_ref_object(broker, object, FlagsFooEnum::from_flag(CRASH_ON_ERROR)).value_object_ref()
}

pub unsafe fn make_ref_handle<T: Copy, U: Copy>(broker: *mut JSHeapBroker, object: Handle<T>) -> U
where
    OptionalRef<U>: New<U>,
    U: heap_refs::Construct,
{
    try_make_ref_handle::<T, U>(broker, object, FlagsFooEnum::from_flag(CRASH_ON_ERROR)).value()
}

pub unsafe fn make_ref_handle_heap_object(broker: *mut JSHeapBroker, object: Handle<HeapObject>) -> HeapObjectRef {
    try_make_ref_handle_heap_object(broker, object, FlagsFooEnum::from_flag(CRASH_ON_ERROR)).value()
}

pub unsafe fn make_ref_handle_object(broker: *mut JSHeapBroker, object: Handle<Object>) -> ObjectRef {
    try_make_ref_handle_object(broker, object, FlagsFooEnum::from_flag(CRASH_ON_ERROR)).value_object_ref()
}

pub unsafe fn make_ref_assume_memory_fence<T: Copy, U: Copy, T_2: Copy>(broker: *mut JSHeapBroker, object: T) -> U
where
    *mut JSHeapBroker: TryMakeRef<T, U, T_2>,
    U: heap_refs::Construct,
{
    <*mut JSHeapBroker as TryMakeRef<T, U, T_2>>::try_make_ref(
        broker,
        object,
        bitor(ASSUME_MEMORY_FENCE, CRASH_ON_ERROR),
    )
    .value()
}

pub unsafe fn make_ref_assume_memory_fence_2<T: Copy, T_2: Copy>(broker: *mut JSHeapBroker, object: T) -> ObjectRef
where
    *mut JSHeapBroker: TryMakeRef_2<T, T_2>,
{
    <*mut JSHeapBroker as TryMakeRef_2<T, T_2>>::try_make_ref(
        broker,
        object,
        bitor(ASSUME_MEMORY_FENCE, CRASH_ON_ERROR),
    )
    .value_object_ref()
}

pub unsafe fn make_ref_assume_memory_fence_handle<T: Copy, U: Copy>(broker: *mut JSHeapBroker, object: Handle<T>) -> U
where
    OptionalRef<U>: New<U>,
    U: heap_refs::Construct,
{
    try_make_ref_handle::<T, U>(broker, object, bitor(ASSUME_MEMORY_FENCE, CRASH_ON_ERROR)).value()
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
        let known_in_ro_space = TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::is_in_main_cage_base(
            &raw mut raw_obj.base,
        ) && raw_obj.base.ptr() as u32 <= crate::static_roots::LastAllocatedRoot;
        // No root constant is a JSReceiver, and no JSReceiver is in RO space.
        if !known_in_ro_space && ObjectRef::is_js_receiver(&raw const object.base) {
            return optional::<RootIndex>::new_root_index();
        }
        let mut root_index = RootIndex::UndefinedValue;
        if RootIndexMap::lookup(&raw const (*this).root_index_map, raw_obj, &raw mut root_index) {
            return optional::from_v(root_index);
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
        (*this).target_native_context = OptionalRef::<NativeContextRef>::new();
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
        (*this).ph = UniquePtrPersistentHandles::new();
        (*this).local_isolate = std::ptr::null_mut::<LocalIsolate>();
        (*this).trace_indentation = 0;
        (*this).js_function_cache_worklist = std::ptr::null_mut::<JSFunctionData>();
        (*this).is_draining_js_function_cache_worklist = false;
        ZoneUnorderedMapProcessedFeedback::construct(&raw mut (*this).feedback, Self::zone(this), 0);
        ZoneUnorderedMapPropertyAccessInfo::construct(&raw mut (*this).property_access_infos, Self::zone(this), 0);
        (*this).undefined_value = OptionalRef::<HeapObjectRef>::new();
        (*this).the_hole_value = OptionalRef::<HeapObjectRef>::new();
        (*this).null_value = OptionalRef::<HeapObjectRef>::new();
        (*this).true_value = OptionalRef::<HeapObjectRef>::new();
        (*this).false_value = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).prototype_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).name_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).length_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).byte_array_map = OptionalRef::<MapRef>::new();
        (*this).fixed_array_map = OptionalRef::<MapRef>::new();
        (*this).fixed_cow_array_map = OptionalRef::<MapRef>::new();
        (*this).fixed_double_array_map = OptionalRef::<MapRef>::new();
        (*this).hash_table_map = OptionalRef::<MapRef>::new();
        (*this).symbol_map = OptionalRef::<MapRef>::new();
        (*this).seq_one_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).internalized_one_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).shared_function_info_map = OptionalRef::<MapRef>::new();
        (*this).cell_map = OptionalRef::<MapRef>::new();
        (*this).global_property_cell_map = OptionalRef::<MapRef>::new();
        (*this).heap_number_map = OptionalRef::<MapRef>::new();
        (*this).transition_array_map = OptionalRef::<MapRef>::new();
        (*this).property_array_map = OptionalRef::<MapRef>::new();
        (*this).weak_fixed_array_map = OptionalRef::<MapRef>::new();
        (*this).empty_enum_cache = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_scope_info = OptionalRef::<ScopeInfoRef>::new();
        (*this).empty_property_array = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_fixed_array = OptionalRef::<FixedArrayRef>::new();
        (*this).empty_descriptor_array = OptionalRef::<DescriptorArrayRef>::new();
        (*this).empty_weak_array_list = OptionalRef::<HeapObjectRef>::new();
        (*this).invalid_prototype_validity_cell = OptionalRef::<CellRef>::new();
        (*this).many_closures_cell = OptionalRef::<FeedbackCellRef>::new();
        (*this).arguments_marker = OptionalRef::<HeapObjectRef>::new();
        (*this).exception = OptionalRef::<HeapObjectRef>::new();
        (*this).hash_table_hole_value = OptionalRef::<HeapObjectRef>::new();
        (*this).optimized_out = OptionalRef::<HeapObjectRef>::new();
        (*this).promise_hole_value = OptionalRef::<HeapObjectRef>::new();
        (*this).property_cell_hole_value = OptionalRef::<HeapObjectRef>::new();
        (*this).stale_register = OptionalRef::<HeapObjectRef>::new();
        (*this).termination_exception = OptionalRef::<HeapObjectRef>::new();
        (*this).tdz_hole_value = OptionalRef::<HeapObjectRef>::new();
        (*this).uninitialized_value = OptionalRef::<HeapObjectRef>::new();
        (*this).meta_map = OptionalRef::<MapRef>::new();
        (*this).weak_homomorphic_fixed_array_map = OptionalRef::<MapRef>::new();
        (*this).free_space_map = OptionalRef::<MapRef>::new();
        (*this).one_pointer_filler_map = OptionalRef::<MapRef>::new();
        (*this).two_pointer_filler_map = OptionalRef::<MapRef>::new();
        (*this).accessor_info_map = OptionalRef::<MapRef>::new();
        (*this).array_list_map = OptionalRef::<MapRef>::new();
        (*this).bigint_map = OptionalRef::<MapRef>::new();
        (*this).closure_feedback_cell_array_map = OptionalRef::<MapRef>::new();
        (*this).context_cell_map = OptionalRef::<MapRef>::new();
        (*this).coverage_info_map = OptionalRef::<MapRef>::new();
        (*this).dictionary_template_info_map = OptionalRef::<MapRef>::new();
        (*this).double_string_cache_map = OptionalRef::<MapRef>::new();
        (*this).feedback_metadata_map = OptionalRef::<MapRef>::new();
        (*this).feedback_vector_map = OptionalRef::<MapRef>::new();
        (*this).foreign_map = OptionalRef::<MapRef>::new();
        (*this).hash_seed_wrapper_map = OptionalRef::<MapRef>::new();
        (*this).function_template_info_map = OptionalRef::<MapRef>::new();
        (*this).global_dictionary_map = OptionalRef::<MapRef>::new();
        (*this).interceptor_info_map = OptionalRef::<MapRef>::new();
        (*this).many_closures_cell_map = OptionalRef::<MapRef>::new();
        (*this).mega_dom_handler_map = OptionalRef::<MapRef>::new();
        (*this).module_info_map = OptionalRef::<MapRef>::new();
        (*this).name_dictionary_map = OptionalRef::<MapRef>::new();
        (*this).name_to_index_hash_table_map = OptionalRef::<MapRef>::new();
        (*this).no_closures_cell_map = OptionalRef::<MapRef>::new();
        (*this).number_dictionary_map = OptionalRef::<MapRef>::new();
        (*this).object_boilerplate_description_map = OptionalRef::<MapRef>::new();
        (*this).object_template_info_map = OptionalRef::<MapRef>::new();
        (*this).one_closure_cell_map = OptionalRef::<MapRef>::new();
        (*this).ordered_hash_map_map = OptionalRef::<MapRef>::new();
        (*this).ordered_hash_set_map = OptionalRef::<MapRef>::new();
        (*this).ordered_name_dictionary_map = OptionalRef::<MapRef>::new();
        (*this).preparse_data_map = OptionalRef::<MapRef>::new();
        (*this).regexp_match_info_map = OptionalRef::<MapRef>::new();
        (*this).registered_symbol_table_map = OptionalRef::<MapRef>::new();
        (*this).scope_info_map = OptionalRef::<MapRef>::new();
        (*this).script_context_table_map = OptionalRef::<MapRef>::new();
        (*this).sloppy_arguments_elements_map = OptionalRef::<MapRef>::new();
        (*this).simple_name_dictionary_map = OptionalRef::<MapRef>::new();
        (*this).simple_number_dictionary_map = OptionalRef::<MapRef>::new();
        (*this).small_ordered_hash_map_map = OptionalRef::<MapRef>::new();
        (*this).small_ordered_hash_set_map = OptionalRef::<MapRef>::new();
        (*this).small_ordered_name_dictionary_map = OptionalRef::<MapRef>::new();
        (*this).source_text_module_map = OptionalRef::<MapRef>::new();
        (*this).swiss_name_dictionary_map = OptionalRef::<MapRef>::new();
        (*this).synthetic_module_map = OptionalRef::<MapRef>::new();
        (*this).wasm_func_ref_map = OptionalRef::<MapRef>::new();
        (*this).wasm_null_map = OptionalRef::<MapRef>::new();
        (*this).wasm_resume_data_map = OptionalRef::<MapRef>::new();
        (*this).wasm_continuation_object_map = OptionalRef::<MapRef>::new();
        (*this).wasm_stack_object_map = OptionalRef::<MapRef>::new();
        (*this).wasm_type_info_map = OptionalRef::<MapRef>::new();
        (*this).weak_array_list_map = OptionalRef::<MapRef>::new();
        (*this).ephemeron_hash_table_map = OptionalRef::<MapRef>::new();
        (*this).embedder_data_array_map = OptionalRef::<MapRef>::new();
        (*this).weak_cell_map = OptionalRef::<MapRef>::new();
        (*this).uninitialized_heap_number_map = OptionalRef::<MapRef>::new();
        (*this).atom_regexp_data_map = OptionalRef::<MapRef>::new();
        (*this).code_map = OptionalRef::<MapRef>::new();
        (*this).debug_info_map = OptionalRef::<MapRef>::new();
        (*this).instruction_stream_map = OptionalRef::<MapRef>::new();
        (*this).interpreter_data_map = OptionalRef::<MapRef>::new();
        (*this).ir_regexp_data_map = OptionalRef::<MapRef>::new();
        (*this).protected_fixed_array_map = OptionalRef::<MapRef>::new();
        (*this).protected_weak_fixed_array_map = OptionalRef::<MapRef>::new();
        (*this).regexp_data_map = OptionalRef::<MapRef>::new();
        (*this).shared_function_info_wrapper_map = OptionalRef::<MapRef>::new();
        (*this).trusted_foreign_map = OptionalRef::<MapRef>::new();
        (*this).trusted_weak_fixed_array_map = OptionalRef::<MapRef>::new();
        (*this).wasm_capi_function_data_map = OptionalRef::<MapRef>::new();
        (*this).wasm_dispatch_table_map = OptionalRef::<MapRef>::new();
        (*this).wasm_dispatch_table_for_imports_map = OptionalRef::<MapRef>::new();
        (*this).wasm_exported_function_data_map = OptionalRef::<MapRef>::new();
        (*this).wasm_import_data_map = OptionalRef::<MapRef>::new();
        (*this).wasm_internal_function_map = OptionalRef::<MapRef>::new();
        (*this).wasm_suspender_object_map = OptionalRef::<MapRef>::new();
        (*this).wasm_trusted_instance_data_map = OptionalRef::<MapRef>::new();
        (*this).bytecode_array_map = OptionalRef::<MapRef>::new();
        (*this).trusted_byte_array_map = OptionalRef::<MapRef>::new();
        (*this).trusted_fixed_array_map = OptionalRef::<MapRef>::new();
        (*this).uncompiled_data_without_preparse_data_map = OptionalRef::<MapRef>::new();
        (*this).uncompiled_data_with_preparse_data_map = OptionalRef::<MapRef>::new();
        (*this).uncompiled_data_without_preparse_data_with_job_map = OptionalRef::<MapRef>::new();
        (*this).uncompiled_data_with_preparse_data_and_job_map = OptionalRef::<MapRef>::new();
        (*this).seq_two_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).cons_two_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).cons_one_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).thin_two_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).thin_one_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).sliced_two_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).sliced_one_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).external_two_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).external_one_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).internalized_two_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).external_internalized_two_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).external_internalized_one_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).uncached_external_internalized_two_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).uncached_external_internalized_one_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).uncached_external_two_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).uncached_external_one_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).shared_seq_one_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).shared_seq_two_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).shared_external_one_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).shared_external_two_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).shared_uncached_external_one_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).shared_uncached_external_two_byte_string_map = OptionalRef::<MapRef>::new();
        (*this).undefined_map = OptionalRef::<MapRef>::new();
        (*this).null_map = OptionalRef::<MapRef>::new();
        (*this).boolean_map = OptionalRef::<MapRef>::new();
        (*this).hole_map = OptionalRef::<MapRef>::new();
        (*this).descriptor_array_map = OptionalRef::<MapRef>::new();
        (*this).on_heap_basic_block_profiler_data_map = OptionalRef::<MapRef>::new();
        (*this).turbofan_bitset_type_map = OptionalRef::<MapRef>::new();
        (*this).turbofan_union_type_map = OptionalRef::<MapRef>::new();
        (*this).turbofan_range_type_map = OptionalRef::<MapRef>::new();
        (*this).turbofan_heap_constant_type_map = OptionalRef::<MapRef>::new();
        (*this).turbofan_other_number_constant_type_map = OptionalRef::<MapRef>::new();
        (*this).turboshaft_word32range_type_map = OptionalRef::<MapRef>::new();
        (*this).turboshaft_word32set_type_map = OptionalRef::<MapRef>::new();
        (*this).turboshaft_word64range_type_map = OptionalRef::<MapRef>::new();
        (*this).turboshaft_word64set_type_map = OptionalRef::<MapRef>::new();
        (*this).turboshaft_float64range_type_map = OptionalRef::<MapRef>::new();
        (*this).turboshaft_float64set_type_map = OptionalRef::<MapRef>::new();
        (*this).sort_state_map = OptionalRef::<MapRef>::new();
        (*this).wasm_fast_api_call_data_map = OptionalRef::<MapRef>::new();
        (*this).wasm_string_view_iter_map = OptionalRef::<MapRef>::new();
        (*this).empty_byte_array = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_object_boilerplate_description = OptionalRef::<ObjectBoilerplateDescriptionRef>::new();
        (*this).empty_array_boilerplate_description = OptionalRef::<ArrayBoilerplateDescriptionRef>::new();
        (*this).empty_closure_feedback_cell_array = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_slow_element_dictionary = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_ordered_hash_map = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_ordered_hash_set = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_feedback_metadata = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_property_dictionary = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_ordered_property_dictionary = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_swiss_property_dictionary = OptionalRef::<HeapObjectRef>::new();
        (*this).noop_named_interceptor_info = OptionalRef::<HeapObjectRef>::new();
        (*this).noop_indexed_interceptor_info = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_array_list = OptionalRef::<HeapObjectRef>::new();
        (*this).empty_weak_fixed_array = OptionalRef::<HeapObjectRef>::new();
        (*this).nan_value = OptionalRef::<HeapNumberRef>::new();
        (*this).undefined_nan_value = OptionalRef::<HeapNumberRef>::new();
        (*this).hole_nan_value = OptionalRef::<HeapNumberRef>::new();
        (*this).infinity_value = OptionalRef::<HeapNumberRef>::new();
        (*this).minus_zero_value = OptionalRef::<HeapNumberRef>::new();
        (*this).minus_infinity_value = OptionalRef::<HeapNumberRef>::new();
        (*this).max_safe_integer = OptionalRef::<HeapNumberRef>::new();
        (*this).max_uint_32 = OptionalRef::<HeapNumberRef>::new();
        (*this).smi_min_value = OptionalRef::<HeapNumberRef>::new();
        (*this).smi_max_value_plus_one = OptionalRef::<HeapNumberRef>::new();
        (*this).self_reference_marker = OptionalRef::<HeapObjectRef>::new();
        (*this).basic_block_counters_marker = OptionalRef::<HeapObjectRef>::new();
        (*this).global_this_binding_scope_info = OptionalRef::<ScopeInfoRef>::new();
        (*this).empty_function_scope_info = OptionalRef::<ScopeInfoRef>::new();
        (*this).native_scope_info = OptionalRef::<ScopeInfoRef>::new();
        (*this).shadow_realm_scope_info = OptionalRef::<ScopeInfoRef>::new();
        (*this).empty_symbol_table = OptionalRef::<HeapObjectRef>::new();
        (*this).undefined_context_cell = OptionalRef::<ContextCellRef>::new();
        (*this).hash_seed = OptionalRef::<HeapObjectRef>::new();
        (*this).preallocated_number_string_table = OptionalRef::<FixedArrayRef>::new();
        (*this).wasm_null = OptionalRef::<HeapObjectRef>::new();
        (*this).enumerable_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).configurable_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).value_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).writable_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).adopt_text_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).approximately_sign_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).base_name_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).accounting_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).break_type_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).calendars_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).cardinal_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).case_first_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ceil_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).compare_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).collation_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).collations_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).compact_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).compact_display_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).currency_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).currency_display_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).currency_sign_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).date_style_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).date_time_field_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).day_period_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).days_display_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).decimal_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).dialect_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).digital_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).end_range_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).engineering_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).except_zero_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).expand_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).exponent_integer_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).exponent_minus_sign_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).exponent_separator_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).fallback_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).first_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).first_day_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).first_day_of_week_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).floor_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).format_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).format_matcher_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).fraction_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).fractional_digits_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).fractional_second_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).full_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).granularity_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).grapheme_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).group_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).h11_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).h12_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).h23_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).h24_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).half_ceil_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).half_even_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).half_expand_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).half_floor_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).half_trunc_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).hour12_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).hour_cycle_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).hour_cycles_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).hours_display_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ideo_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ignore_punctuation_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).invalid_date_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).integer_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).is_word_like_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).kana_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).language_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).language_display_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).less_precision_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).letter_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).list_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).literal_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).locale_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).locale_matcher_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).loose_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).lower_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ltr_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).maximum_fraction_digits_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).maximum_significant_digits_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).microseconds_display_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).milliseconds_display_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).min2_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).minimal_days_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).minimum_fraction_digits_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).minimum_integer_digits_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).minimum_significant_digits_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).minus_0 = OptionalRef::<InternalizedStringRef>::new();
        (*this).minus_sign_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).minutes_display_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).months_display_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).more_precision_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).nan_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).nanoseconds_display_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).narrow_symbol_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).negative_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).never_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).none_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).notation_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).normal_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).numbering_system_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).numbering_systems_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).numeric_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ordinal_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).percent_sign_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).plus_sign_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).quarter_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).region_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).related_year_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).rounding_priority_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).rtl_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).scientific_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).seconds_display_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).segment_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).segment_iterator_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).segments_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).sensitivity_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).sep_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).shared_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).sign_display_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).standard_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).start_range_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).strict_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).strip_if_integer_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).style_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).term_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).text_info_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).time_style_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).time_zones_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).trailing_zero_display_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).trunc_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).two_digit_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).type_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).unknown_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).upper_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).usage_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).use_grouping_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).unit_display_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).variants_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).weekday_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).weekend_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).weeks_display_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).week_info_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).year_name_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).years_display_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_nul_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_soh_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_stx_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_etx_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_eot_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_enq_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_ack_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_bel_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_bs_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_ht_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_lf_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_vt_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_ff_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_cr_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_so_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_si_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_dle_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_dc1_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_dc2_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_dc3_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_dc4_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_nak_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_syn_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_etb_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_can_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_em_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_sub_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_esc_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_fs_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_gs_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_rs_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_us_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).space_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).exclamation_mark_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).double_quotes_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).hash_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).dollar_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).percent_sign_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).ampersand_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).single_quote_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).open_parenthesis_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).close_parenthesis_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).asterisk_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).plus_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).comma_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).minus_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).slash_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).zero_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).one_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).two_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).three_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).four_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).five_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).six_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).seven_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).eight_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).nine_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).colon_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).semicolon_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).less_than_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).equals_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).greater_than_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).question_mark_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).at_sign_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).a_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).b_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).c_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).d_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).e_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).f_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).g_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).h_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).i_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).j_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).k_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).l_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).m_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).n_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).o_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).p_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).q_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).r_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).s_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).t_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).u_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).v_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).w_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).x_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).y_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).z_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).open_bracket_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).backslash_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).close_bracket_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).caret_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).underscore_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).backtick_string = OptionalRef::<InternalizedStringRef>::new();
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
        (*this).open_brace_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).pipe_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).close_brace_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).tilde_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ascii_del_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_80_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_81_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_82_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_83_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_84_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_85_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_86_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_87_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_88_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_89_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_8a_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_8b_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_8c_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_8d_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_8e_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_8f_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_90_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_91_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_92_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_93_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_94_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_95_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_96_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_97_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_98_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_99_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_9a_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_9b_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_9c_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_9d_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_9e_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_9f_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_a0_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_a1_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_a2_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_a3_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_a4_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_a5_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_a6_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_a7_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_a8_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_a9_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_aa_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ab_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ac_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ad_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ae_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_af_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_b0_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_b1_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_b2_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_b3_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_b4_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_b5_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_b6_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_b7_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_b8_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_b9_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ba_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_bb_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_bc_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_bd_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_be_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_bf_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_c0_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_c1_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_c2_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_c3_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_c4_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_c5_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_c6_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_c7_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_c8_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_c9_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ca_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_cb_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_cc_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_cd_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ce_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_cf_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_d0_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_d1_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_d2_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_d3_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_d4_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_d5_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_d6_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_d7_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_d8_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_d9_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_da_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_db_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_dc_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_dd_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_de_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_df_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_e0_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_e1_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_e2_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_e3_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_e4_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_e5_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_e6_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_e7_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_e8_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_e9_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ea_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_eb_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ec_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ed_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ee_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ef_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_f0_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_f1_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_f2_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_f3_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_f4_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_f5_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_f6_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_f7_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_f8_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_f9_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_fa_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_fb_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_fc_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_fd_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_fe_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).latin1_ff_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).add_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).aggregate_error_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).alphabet_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).always_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).anonymous_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).apply_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).arguments_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).arguments_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).arguments_to_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).array_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).array_to_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).array_buffer_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).array_iterator_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).as_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).assert_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).async_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).auto_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).bigint64_array_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).bigint_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).bigint_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).big_uint64_array_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).bind_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).blank_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).boolean_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).boolean_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).boolean_to_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).bound__string = OptionalRef::<InternalizedStringRef>::new();
        (*this).buffer_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).byte_length_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).byte_offset_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).calendar_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).calendar_id_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).calendar_name_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).callee_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).caller_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).cause_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).character_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).code_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).column_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).compile_error_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).computed_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).conjunction_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).console_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).constrain_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).construct_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).current_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).date_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).date_to_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).date_add_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).date_from_fields_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).date_until_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).day_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).day_of_week_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).day_of_year_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).days_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).days_in_month_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).days_in_week_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).days_in_year_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).default_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).defer_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).deferred_module_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).define_property_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).delete_property_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).detached_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).direction_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).disambiguation_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).disjunction_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).disposed_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).done_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_brand_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_catch_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_default_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_for_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_generator_object_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_home_object_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_new_target_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_repl_result_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_result_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_static_home_object_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_switch_tag_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_this_function_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).dot_all_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).element_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).epoch_milliseconds_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).epoch_nanoseconds_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).era_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).era_year_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).error_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).error_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).error_to_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).errors_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).eval_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).eval_error_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).exception_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).exec_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).false_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).fields_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).finalization_registry_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).flags_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).float16_array_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).float32_array_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).float64_array_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).fractional_second_digits_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).from_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).function_native_code_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).function_prototype_apply_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).function_prototype_call_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).function_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).function_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).function_to_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).generator_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).get_space_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).get_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).get_offset_nanoseconds_for_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).get_own_property_descriptor_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).get_possible_instants_for_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).get_prototype_of_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).get_time_zone_transition_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).global_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).global_this_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).groups_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).growable_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).has_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).has_indices_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).hour_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).hours_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).hours_in_day_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).id_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ignore_case_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).illegal_access_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).illegal_argument_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).immutable_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).index_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).indices_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).infinity_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).infinity_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).in_leap_year_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).input_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).instance_members_initializer_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).int16_array_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).int32_array_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).int8_array_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).is_extensible_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).iso8601_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).iso_day_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).iso_hour_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).iso_microsecond_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).iso_millisecond_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).iso_minute_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).iso_month_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).iso_nanosecond_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).iso_second_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).iso_year_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).iterator_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).js_memory_estimate_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).js_memory_range_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).keys_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).largest_unit_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).last_chunk_handling_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).last_index_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).let_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).line_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).linear_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).link_error_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).long_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).map_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).map_iterator_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).max_byte_length_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).medium_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).merge_fields_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).message_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).meta_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).microsecond_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).microseconds_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).millisecond_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).milliseconds_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).minus_infinity_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).minute_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).minutes_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).module_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).month_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).month_code_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).month_day_from_fields_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).months_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).months_in_year_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).multiline_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).nan_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).nanosecond_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).nanoseconds_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).narrow_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).native_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).nfc_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).nfd_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).nfkc_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).nfkd_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).not_equal_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).null_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).null_to_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).number_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).number_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).number_to_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).object_prototype_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).object_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).object_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).object_to_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).offset_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).offset_nanoseconds_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).ok_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).other_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).overflow_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).own_keys_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).percent_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).plain_date_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).plain_time_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).position_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).prevent_extensions_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).private_constructor_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).promise_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).promise_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).proto_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).proxy_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).proxy_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).query_colon_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).range_error_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).raw_json_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).raw_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).read_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).reference_error_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).reflect_get_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).reflect_has_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).regexp_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).regexp_to_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).reject_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).relative_to_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).resizable_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).resizable_array_buffer_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).return_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).revoke_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).rounding_increment_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).rounding_mode_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).runtime_error_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).script_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).script_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).second_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).seconds_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).sentence_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).set_space_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).set_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).set_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).set_iterator_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).set_prototype_of_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).shadow_realm_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).shared_array_buffer_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).short_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).sign_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).size_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).smallest_unit_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).source_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).source_text_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).stack_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).stack_trace_limit_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).static_initializer_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).sticky_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).string_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).string_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).string_to_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).suppressed_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).suppressed_error_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).suspend_error_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).symbol_iterator_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).symbol_match_all_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).symbol_replace_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).symbol_species_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).symbol_species_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).symbol_split_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).symbol_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).symbol_string_ = OptionalRef::<InternalizedStringRef>::new();
        (*this).syntax_error_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).target_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).this_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).throw_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).timed_out_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).time_zone_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).time_zone_id_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).time_zone_name_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).to_json_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).to_string_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).total_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).true_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).typed_array_length_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).type_error_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).uint16_array_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).uint32_array_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).uint8_array_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).uint8_clamped_array_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).undefined_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).undefined_to_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).unicode_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).unicode_sets_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).unit_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).uri_error_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).utc_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).weak_map_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).weak_ref_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).weak_set_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).web_assembly_exception_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).web_assembly_module_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).week_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).week_of_year_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).weeks_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).with_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).word_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).written_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).year_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).year_month_from_fields_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).year_of_week_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).years_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).not_mapped_symbol = OptionalRef::<SymbolRef>::new();
        (*this).uninitialized_symbol = OptionalRef::<SymbolRef>::new();
        (*this).megamorphic_symbol = OptionalRef::<SymbolRef>::new();
        (*this).elements_transition_symbol = OptionalRef::<SymbolRef>::new();
        (*this).mega_dom_symbol = OptionalRef::<SymbolRef>::new();
        (*this).array_buffer_wasm_memory_symbol = OptionalRef::<SymbolRef>::new();
        (*this).call_site_info_symbol = OptionalRef::<SymbolRef>::new();
        (*this).class_fields_symbol = OptionalRef::<SymbolRef>::new();
        (*this).class_positions_symbol = OptionalRef::<SymbolRef>::new();
        (*this).detached_symbol = OptionalRef::<SymbolRef>::new();
        (*this).error_end_pos_symbol = OptionalRef::<SymbolRef>::new();
        (*this).error_message_symbol = OptionalRef::<SymbolRef>::new();
        (*this).error_script_symbol = OptionalRef::<SymbolRef>::new();
        (*this).error_stack_symbol = OptionalRef::<SymbolRef>::new();
        (*this).error_start_pos_symbol = OptionalRef::<SymbolRef>::new();
        (*this).frozen_symbol = OptionalRef::<SymbolRef>::new();
        (*this).interpreter_trampoline_symbol = OptionalRef::<SymbolRef>::new();
        (*this).native_context_index_symbol = OptionalRef::<SymbolRef>::new();
        (*this).nonextensible_symbol = OptionalRef::<SymbolRef>::new();
        (*this).promise_debug_message_symbol = OptionalRef::<SymbolRef>::new();
        (*this).promise_forwarding_handler_symbol = OptionalRef::<SymbolRef>::new();
        (*this).promise_handled_by_symbol = OptionalRef::<SymbolRef>::new();
        (*this).promise_awaited_by_symbol = OptionalRef::<SymbolRef>::new();
        (*this).regexp_result_regexp_input_symbol = OptionalRef::<SymbolRef>::new();
        (*this).regexp_result_regexp_last_index_symbol = OptionalRef::<SymbolRef>::new();
        (*this).sealed_symbol = OptionalRef::<SymbolRef>::new();
        (*this).template_literal_function_literal_id_symbol = OptionalRef::<SymbolRef>::new();
        (*this).template_literal_slot_id_symbol = OptionalRef::<SymbolRef>::new();
        (*this).wasm_cross_instance_call_symbol = OptionalRef::<SymbolRef>::new();
        (*this).wasm_exception_tag_symbol = OptionalRef::<SymbolRef>::new();
        (*this).wasm_exception_values_symbol = OptionalRef::<SymbolRef>::new();
        (*this).wasm_uncatchable_symbol = OptionalRef::<SymbolRef>::new();
        (*this).wasm_debug_proxy_cache_symbol = OptionalRef::<SymbolRef>::new();
        (*this).wasm_debug_proxy_names_symbol = OptionalRef::<SymbolRef>::new();
        (*this).async_iterator_symbol = OptionalRef::<SymbolRef>::new();
        (*this).intl_fallback_symbol = OptionalRef::<SymbolRef>::new();
        (*this).match_symbol = OptionalRef::<SymbolRef>::new();
        (*this).search_symbol = OptionalRef::<SymbolRef>::new();
        (*this).unscopables_symbol = OptionalRef::<SymbolRef>::new();
        (*this).dispose_symbol = OptionalRef::<SymbolRef>::new();
        (*this).async_dispose_symbol = OptionalRef::<SymbolRef>::new();
        (*this).has_instance_symbol = OptionalRef::<SymbolRef>::new();
        (*this).to_string_tag_symbol = OptionalRef::<SymbolRef>::new();
        (*this).promise_fulfill_reaction_job_task_map = OptionalRef::<MapRef>::new();
        (*this).promise_reject_reaction_job_task_map = OptionalRef::<MapRef>::new();
        (*this).async_resume_task_map = OptionalRef::<MapRef>::new();
        (*this).callable_task_map = OptionalRef::<MapRef>::new();
        (*this).callback_task_map = OptionalRef::<MapRef>::new();
        (*this).promise_resolve_thenable_job_task_map = OptionalRef::<MapRef>::new();
        (*this).access_check_info_map = OptionalRef::<MapRef>::new();
        (*this).accessor_pair_map = OptionalRef::<MapRef>::new();
        (*this).aliased_arguments_entry_map = OptionalRef::<MapRef>::new();
        (*this).array_boilerplate_description_map = OptionalRef::<MapRef>::new();
        (*this).async_generator_request_map = OptionalRef::<MapRef>::new();
        (*this).break_point_map = OptionalRef::<MapRef>::new();
        (*this).break_point_info_map = OptionalRef::<MapRef>::new();
        (*this).bytecode_wrapper_map = OptionalRef::<MapRef>::new();
        (*this).call_site_info_map = OptionalRef::<MapRef>::new();
        (*this).class_boilerplate_map = OptionalRef::<MapRef>::new();
        (*this).class_positions_map = OptionalRef::<MapRef>::new();
        (*this).code_wrapper_map = OptionalRef::<MapRef>::new();
        (*this).debug_script_scope_info_map = OptionalRef::<MapRef>::new();
        (*this).enum_cache_map = OptionalRef::<MapRef>::new();
        (*this).error_stack_data_map = OptionalRef::<MapRef>::new();
        (*this).for_in_enumerator_holder_map = OptionalRef::<MapRef>::new();
        (*this).function_template_rare_data_map = OptionalRef::<MapRef>::new();
        (*this).module_request_map = OptionalRef::<MapRef>::new();
        (*this).promise_capability_map = OptionalRef::<MapRef>::new();
        (*this).promise_reaction_map = OptionalRef::<MapRef>::new();
        (*this).property_descriptor_object_map = OptionalRef::<MapRef>::new();
        (*this).prototype_info_map = OptionalRef::<MapRef>::new();
        (*this).prototype_shared_closure_info_map = OptionalRef::<MapRef>::new();
        (*this).regexp_boilerplate_description_map = OptionalRef::<MapRef>::new();
        (*this).regexp_data_wrapper_map = OptionalRef::<MapRef>::new();
        (*this).script_map = OptionalRef::<MapRef>::new();
        (*this).script_or_module_map = OptionalRef::<MapRef>::new();
        (*this).module_info_entry_map = OptionalRef::<MapRef>::new();
        (*this).stack_frame_info_map = OptionalRef::<MapRef>::new();
        (*this).stack_trace_info_map = OptionalRef::<MapRef>::new();
        (*this).template_object_description_map = OptionalRef::<MapRef>::new();
        (*this).tuple2_map = OptionalRef::<MapRef>::new();
        (*this).wasm_exception_tag_map = OptionalRef::<MapRef>::new();
        (*this).allocation_site_map = OptionalRef::<MapRef>::new();
        (*this).constructor_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).next_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).resolve_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).then_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).value_of_string = OptionalRef::<InternalizedStringRef>::new();
        (*this).iterator_symbol = OptionalRef::<SymbolRef>::new();
        (*this).match_all_symbol = OptionalRef::<SymbolRef>::new();
        (*this).replace_symbol = OptionalRef::<SymbolRef>::new();
        (*this).species_symbol = OptionalRef::<SymbolRef>::new();
        (*this).split_symbol = OptionalRef::<SymbolRef>::new();
        (*this).to_primitive_symbol = OptionalRef::<SymbolRef>::new();
        (*this).is_concat_spreadable_symbol = OptionalRef::<SymbolRef>::new();
        (*this).load_handler1_map = OptionalRef::<MapRef>::new();
        (*this).load_handler2_map = OptionalRef::<MapRef>::new();
        (*this).load_handler3_map = OptionalRef::<MapRef>::new();
        (*this).load_handler4_map = OptionalRef::<MapRef>::new();
        (*this).load_handler5_map = OptionalRef::<MapRef>::new();
        (*this).store_handler0_map = OptionalRef::<MapRef>::new();
        (*this).store_handler1_map = OptionalRef::<MapRef>::new();
        (*this).store_handler2_map = OptionalRef::<MapRef>::new();
        (*this).store_handler3_map = OptionalRef::<MapRef>::new();
        (*this).external_map = OptionalRef::<MapRef>::new();
        (*this).message_object_map = OptionalRef::<MapRef>::new();
        (*this).cpp_heap_external_map = OptionalRef::<MapRef>::new();
        (*this).cpp_gc_managed_base_map = OptionalRef::<MapRef>::new();
        (*this).dependencies = std::ptr::null_mut::<CompilationDependencies>();
        (*this).map_updater_mutex_depth = 0;
        (*this).boilerplate_migration_mutex_depth = 0;
        if Self::tracing_enabled(this) && (*V8_FLAGS.p()).trace_heap_broker_verbose.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, basic_string<i8>);
                StdoutStream::construct(t.p());
                shl_2::<StdoutStream, i8, CharTraitsI8>(
                    shl::<StdoutStream, 25>(
                        shl_string_2(t.live(), {
                            Self::trace(t_2.p(), this);
                            t_2.live()
                        }),
                        rt::literal(b"Constructing heap broker\0"),
                    ),
                    b'\n' as i8,
                );
            }
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        ZoneUnorderedMapPropertyAccessInfo::destroy_2(&raw mut (*this).property_access_infos);
        ZoneUnorderedMapProcessedFeedback::destroy(&raw mut (*this).feedback);
        UniquePtrPersistentHandles::destroy_2::<()>(&raw mut (*this).ph);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for JSHeapBroker {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { JSHeapBroker::destroy(this) }
}

impl JSHeapBroker {
    pub unsafe fn trace(ret: *mut basic_string<i8>, this: *const Self) {
        rt::object!(oss = basic_ostringstream::construct());
        print_str(
            basic_ostream::shl_void(print_str(oss as *mut basic_ostream, c"[".as_ptr()), this as *const rt::c_void),
            c"] ".as_ptr(),
        );
        let mut i: u32 = 0;
        while i < (*this).trace_indentation.wrapping_mul(2) {
            basic_ostream::put(oss as *mut basic_ostream, b' ' as i8);
            i += 1;
        }
        basic_ostringstream::str(ret, oss);
    }

    /// Remember the local isolate and initialize its local heap with the
    /// persistent and canonical handles provided by {info}.
    pub unsafe fn attach_local_isolate(
        this: *mut Self,
        info: *mut OptimizedCompilationInfo,
        local_isolate: *mut LocalIsolate,
    ) {
        (*this).local_isolate = local_isolate;
        LocalHeap::attach_persistent_handles(
            LocalIsolate::heap((*this).local_isolate),
            OptimizedCompilationInfo::detach_persistent_handles(info),
        );
    }

    /// Forget about the local isolate and pass the persistent and canonical
    /// handles provided back to {info}. {info} is responsible for disposing of
    /// them.
    pub unsafe fn detach_local_isolate(this: *mut Self, info: *mut OptimizedCompilationInfo) {
        rt::scoped!(
            UniquePtrPersistentHandles,
            ph = LocalHeap::detach_persistent_handles(LocalIsolate::heap((*this).local_isolate))
        );
        (*this).local_isolate = std::ptr::null_mut::<LocalIsolate>();
        OptimizedCompilationInfo::set_persistent_handles(info, UniquePtrPersistentHandles::new_move(&raw mut ph));
    }

    pub unsafe fn stop_serializing(this: *mut Self) {
        let _cmp = cmp_eq_impl_broker_mode((*this).mode, BrokerMode::Serializing);
        rt::check!(_cmp, v8_fatal, c"mode_ == kSerializing");
        if Self::tracing_enabled(this) && (*V8_FLAGS.p()).trace_heap_broker_verbose.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, basic_string<i8>);
                StdoutStream::construct(t.p());
                shl_2::<StdoutStream, i8, CharTraitsI8>(
                    shl::<StdoutStream, 23>(
                        shl_string_2(t.live(), {
                            Self::trace(t_2.p(), this);
                            t_2.live()
                        }),
                        rt::literal(b"Stopping serialization\0"),
                    ),
                    b'\n' as i8,
                );
            }
        }
        (*this).mode = BrokerMode::Serialized;
    }

    pub unsafe fn retire(this: *mut Self) {
        let _cmp = cmp_eq_impl_broker_mode((*this).mode, BrokerMode::Serialized);
        rt::check!(_cmp, v8_fatal, c"mode_ == kSerialized");
        if Self::tracing_enabled(this) && (*V8_FLAGS.p()).trace_heap_broker_verbose.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, basic_string<i8>);
                StdoutStream::construct(t.p());
                shl_2::<StdoutStream, i8, CharTraitsI8>(
                    shl::<StdoutStream, 9>(
                        shl_string_2(t.live(), {
                            Self::trace(t_2.p(), this);
                            t_2.live()
                        }),
                        rt::literal(b"Retiring\0"),
                    ),
                    b'\n' as i8,
                );
            }
        }
        (*this).mode = BrokerMode::Retired;
    }

    pub unsafe fn set_target_native_context_ref(this: *mut Self, native_context: DirectHandle<NativeContext>) {
        (*this).target_native_context =
            OptionalRef::<NativeContextRef>::from_ref_native_context_ref(make_ref::<
                Tagged<NativeContext>,
                NativeContextRef,
                NativeContext,
            >(this, native_context.deref()));
    }

    pub unsafe fn get_typed_array_string_tag(this: *mut Self, kind: ElementsKind) -> StringRef {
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
        flags: FlagsFooEnum,
    ) -> *mut ObjectData {
        let return_value = Self::try_get_or_create_data_object_2(
            this,
            object,
            flags::bitor::<GetOrCreateDataFlag, u32>(flags, CRASH_ON_ERROR),
        );
        return_value
    }

    pub unsafe fn allocate_persistent_handle(this: *mut Self, object: TaggedObject) -> *mut usize {
        Handle::<Object>::with_object_object(object, Self::isolate(this)).base.location()
    }

    pub unsafe fn stack_has_overflowed(this: *const Self) -> bool {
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
        Self::object_may_be_uninitialized_heap_object(
            this,
            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object),
        )
    }

    pub unsafe fn object_may_be_uninitialized_heap_object(this: *const Self, object: TaggedHeapObject) -> bool {
        !Self::is_main_thread(this) && Heap::is_pending_allocation(Isolate::heap(Self::isolate(this)), object)
    }

    pub unsafe fn init_a_string(this: *mut Self) {
        (*this).a_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::a_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_access_check_info_map(this: *mut Self) {
        (*this).access_check_info_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::access_check_info_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_accessor_info_map(this: *mut Self) {
        (*this).accessor_info_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::accessor_info_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_accessor_pair_map(this: *mut Self) {
        (*this).accessor_pair_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::accessor_pair_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_aggregate_error_string(this: *mut Self) {
        (*this).aggregate_error_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::aggregate_error_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_aliased_arguments_entry_map(this: *mut Self) {
        (*this).aliased_arguments_entry_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::aliased_arguments_entry_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_allocation_site_map(this: *mut Self) {
        (*this).allocation_site_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::allocation_site_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_arguments_marker(this: *mut Self) {
        (*this).arguments_marker =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                ArgumentsMarker,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::arguments_marker::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_arguments_string(this: *mut Self) {
        (*this).arguments_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::arguments_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_array_boilerplate_description_map(this: *mut Self) {
        (*this).array_boilerplate_description_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::array_boilerplate_description_map::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_array_buffer_string(this: *mut Self) {
        (*this).array_buffer_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::array_buffer_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_array_iterator_string(this: *mut Self) {
        (*this).array_iterator_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::array_iterator_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_array_list_map(this: *mut Self) {
        (*this).array_list_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::array_list_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_array_string(this: *mut Self) {
        (*this).array_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::array_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_async_generator_request_map(this: *mut Self) {
        (*this).async_generator_request_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::async_generator_request_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_async_resume_task_map(this: *mut Self) {
        (*this).async_resume_task_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::async_resume_task_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_atom_regexp_data_map(this: *mut Self) {
        (*this).atom_regexp_data_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::atom_regexp_data_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_b_string(this: *mut Self) {
        (*this).b_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::b_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_basic_block_counters_marker(this: *mut Self) {
        (*this).basic_block_counters_marker =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                BasicBlockCountersMarker,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::basic_block_counters_marker::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_bigint64_array_string(this: *mut Self) {
        (*this).bigint64_array_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::bigint64_array_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_bigint_map(this: *mut Self) {
        (*this).bigint_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::bigint_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_bigint_string(this: *mut Self) {
        (*this).bigint_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::bigint_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_big_uint64_array_string(this: *mut Self) {
        (*this).big_uint64_array_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::big_uint64_array_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_boolean_map(this: *mut Self) {
        (*this).boolean_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::boolean_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_boolean_string(this: *mut Self) {
        (*this).boolean_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::boolean_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_break_point_info_map(this: *mut Self) {
        (*this).break_point_info_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::break_point_info_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_break_point_map(this: *mut Self) {
        (*this).break_point_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::break_point_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_byte_array_map(this: *mut Self) {
        (*this).byte_array_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::byte_array_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_bytecode_array_map(this: *mut Self) {
        (*this).bytecode_array_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::bytecode_array_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_bytecode_wrapper_map(this: *mut Self) {
        (*this).bytecode_wrapper_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::bytecode_wrapper_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_c_string(this: *mut Self) {
        (*this).c_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::c_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_call_site_info_map(this: *mut Self) {
        (*this).call_site_info_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::call_site_info_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_callable_task_map(this: *mut Self) {
        (*this).callable_task_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::callable_task_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_callback_task_map(this: *mut Self) {
        (*this).callback_task_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::callback_task_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_cell_map(this: *mut Self) {
        (*this).cell_map = OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
            this,
            FactoryBase::<Factory>::cell_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_class_boilerplate_map(this: *mut Self) {
        (*this).class_boilerplate_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::class_boilerplate_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_class_positions_map(this: *mut Self) {
        (*this).class_positions_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::class_positions_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_closure_feedback_cell_array_map(this: *mut Self) {
        (*this).closure_feedback_cell_array_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::closure_feedback_cell_array_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_code_map(this: *mut Self) {
        (*this).code_map = OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
            this,
            FactoryBase::<Factory>::code_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_code_wrapper_map(this: *mut Self) {
        (*this).code_wrapper_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::code_wrapper_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_compile_error_string(this: *mut Self) {
        (*this).compile_error_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::compile_error_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_cons_one_byte_string_map(this: *mut Self) {
        (*this).cons_one_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::cons_one_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_cons_two_byte_string_map(this: *mut Self) {
        (*this).cons_two_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::cons_two_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_context_cell_map(this: *mut Self) {
        (*this).context_cell_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::context_cell_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_coverage_info_map(this: *mut Self) {
        (*this).coverage_info_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::coverage_info_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_cpp_gc_managed_base_map(this: *mut Self) {
        (*this).cpp_gc_managed_base_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::cpp_gc_managed_base_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_cpp_heap_external_map(this: *mut Self) {
        (*this).cpp_heap_external_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::cpp_heap_external_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_d_string(this: *mut Self) {
        (*this).d_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::d_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_date_string(this: *mut Self) {
        (*this).date_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::date_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_debug_info_map(this: *mut Self) {
        (*this).debug_info_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::debug_info_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_debug_script_scope_info_map(this: *mut Self) {
        (*this).debug_script_scope_info_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::debug_script_scope_info_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_deferred_module_string(this: *mut Self) {
        (*this).deferred_module_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::deferred_module_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_descriptor_array_map(this: *mut Self) {
        (*this).descriptor_array_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::descriptor_array_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_dictionary_template_info_map(this: *mut Self) {
        (*this).dictionary_template_info_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::dictionary_template_info_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_double_string_cache_map(this: *mut Self) {
        (*this).double_string_cache_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::double_string_cache_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_e_string(this: *mut Self) {
        (*this).e_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::e_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_embedder_data_array_map(this: *mut Self) {
        (*this).embedder_data_array_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::embedder_data_array_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_array_boilerplate_description(this: *mut Self) {
        (*this).empty_array_boilerplate_description =
            OptionalRef::<ArrayBoilerplateDescriptionRef>::from_ref_array_boilerplate_description_ref(
                make_ref_assume_memory_fence_handle::<ArrayBoilerplateDescription, ArrayBoilerplateDescriptionRef>(
                    this,
                    FactoryBase::<Factory>::empty_array_boilerplate_description::<Isolate>(Isolate::factory(
                        Self::isolate(this),
                    )
                        as *mut FactoryBase<Factory>),
                ),
            );
    }

    pub unsafe fn init_empty_array_list(this: *mut Self) {
        (*this).empty_array_list =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                ArrayList,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::empty_array_list::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_byte_array(this: *mut Self) {
        (*this).empty_byte_array =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                ByteArray,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::empty_byte_array::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_closure_feedback_cell_array(this: *mut Self) {
        (*this).empty_closure_feedback_cell_array =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                ClosureFeedbackCellArray,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::empty_closure_feedback_cell_array::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_empty_descriptor_array(this: *mut Self) {
        (*this).empty_descriptor_array =
            OptionalRef::<DescriptorArrayRef>::from_ref_descriptor_array_ref(make_ref_assume_memory_fence_handle::<
                DescriptorArray,
                DescriptorArrayRef,
            >(
                this,
                FactoryBase::<Factory>::empty_descriptor_array::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_enum_cache(this: *mut Self) {
        (*this).empty_enum_cache =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                EnumCache,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::empty_enum_cache(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_feedback_metadata(this: *mut Self) {
        (*this).empty_feedback_metadata =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                FeedbackMetadata,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::empty_feedback_metadata::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_fixed_array(this: *mut Self) {
        (*this).empty_fixed_array =
            OptionalRef::<FixedArrayRef>::from_ref_fixed_array_ref(make_ref_assume_memory_fence_handle::<
                FixedArray,
                FixedArrayRef,
            >(
                this,
                FactoryBase::<Factory>::empty_fixed_array(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_function_scope_info(this: *mut Self) {
        (*this).empty_function_scope_info =
            OptionalRef::<ScopeInfoRef>::from_ref_scope_info_ref(make_ref_assume_memory_fence_handle::<
                ScopeInfo,
                ScopeInfoRef,
            >(
                this,
                FactoryBase::<Factory>::empty_function_scope_info::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_object_boilerplate_description(this: *mut Self) {
        (*this).empty_object_boilerplate_description =
            OptionalRef::<ObjectBoilerplateDescriptionRef>::from_ref_object_boilerplate_description_ref(
                make_ref_assume_memory_fence_handle::<ObjectBoilerplateDescription, ObjectBoilerplateDescriptionRef>(
                    this,
                    FactoryBase::<Factory>::empty_object_boilerplate_description::<Isolate>(Isolate::factory(
                        Self::isolate(this),
                    )
                        as *mut FactoryBase<Factory>),
                ),
            );
    }

    pub unsafe fn init_empty_ordered_hash_map(this: *mut Self) {
        (*this).empty_ordered_hash_map =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                OrderedHashMap,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::empty_ordered_hash_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_ordered_hash_set(this: *mut Self) {
        (*this).empty_ordered_hash_set =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                OrderedHashSet,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::empty_ordered_hash_set::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_ordered_property_dictionary(this: *mut Self) {
        (*this).empty_ordered_property_dictionary =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                OrderedNameDictionary,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::empty_ordered_property_dictionary::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_empty_property_array(this: *mut Self) {
        (*this).empty_property_array =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                PropertyArray,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::empty_property_array::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_property_dictionary(this: *mut Self) {
        (*this).empty_property_dictionary =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                NameDictionary,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::empty_property_dictionary::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_scope_info(this: *mut Self) {
        (*this).empty_scope_info =
            OptionalRef::<ScopeInfoRef>::from_ref_scope_info_ref(make_ref_assume_memory_fence_handle::<
                ScopeInfo,
                ScopeInfoRef,
            >(
                this,
                FactoryBase::<Factory>::empty_scope_info::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_slow_element_dictionary(this: *mut Self) {
        (*this).empty_slow_element_dictionary =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                NumberDictionary,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::empty_slow_element_dictionary::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_swiss_property_dictionary(this: *mut Self) {
        (*this).empty_swiss_property_dictionary =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                SwissNameDictionary,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::empty_swiss_property_dictionary::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_empty_symbol_table(this: *mut Self) {
        (*this).empty_symbol_table =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                RegisteredSymbolTable,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::empty_symbol_table::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_weak_array_list(this: *mut Self) {
        (*this).empty_weak_array_list =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                WeakArrayList,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::empty_weak_array_list::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_empty_weak_fixed_array(this: *mut Self) {
        (*this).empty_weak_fixed_array =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                WeakFixedArray,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::empty_weak_fixed_array::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_enum_cache_map(this: *mut Self) {
        (*this).enum_cache_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::enum_cache_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_ephemeron_hash_table_map(this: *mut Self) {
        (*this).ephemeron_hash_table_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::ephemeron_hash_table_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_error_stack_data_map(this: *mut Self) {
        (*this).error_stack_data_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::error_stack_data_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_error_string(this: *mut Self) {
        (*this).error_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::error_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_eval_error_string(this: *mut Self) {
        (*this).eval_error_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::eval_error_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_exception(this: *mut Self) {
        (*this).exception =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                ExceptionHole,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::exception::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_external_internalized_one_byte_string_map(this: *mut Self) {
        (*this).external_internalized_one_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::external_internalized_one_byte_string_map::<Isolate>(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_external_internalized_two_byte_string_map(this: *mut Self) {
        (*this).external_internalized_two_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::external_internalized_two_byte_string_map::<Isolate>(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_external_map(this: *mut Self) {
        (*this).external_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::external_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_external_one_byte_string_map(this: *mut Self) {
        (*this).external_one_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::external_one_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_external_two_byte_string_map(this: *mut Self) {
        (*this).external_two_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::external_two_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_f_string(this: *mut Self) {
        (*this).f_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::f_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_false_value(this: *mut Self) {
        (*this).false_value =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                False,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::false_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_feedback_metadata_array_map(this: *mut Self) {
        (*this).feedback_metadata_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::feedback_metadata_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_feedback_vector_map(this: *mut Self) {
        (*this).feedback_vector_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::feedback_vector_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_finalization_registry_string(this: *mut Self) {
        (*this).finalization_registry_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::finalization_registry_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_fixed_array_map(this: *mut Self) {
        (*this).fixed_array_map = OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<
            Map,
            MapRef,
        >(
            this,
            FactoryBase::<Factory>::fixed_array_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_fixed_cow_array_map(this: *mut Self) {
        (*this).fixed_cow_array_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::fixed_cow_array_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_fixed_double_array_map(this: *mut Self) {
        (*this).fixed_double_array_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::fixed_double_array_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_float16_array_string(this: *mut Self) {
        (*this).float16_array_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::float16_array_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_float32_array_string(this: *mut Self) {
        (*this).float32_array_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::float32_array_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_float64_array_string(this: *mut Self) {
        (*this).float64_array_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::float64_array_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_for_in_enumerator_holder_map(this: *mut Self) {
        (*this).for_in_enumerator_holder_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::for_in_enumerator_holder_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_foreign_map(this: *mut Self) {
        (*this).foreign_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::foreign_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_free_space_map(this: *mut Self) {
        (*this).free_space_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::free_space_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_function_template_info_map(this: *mut Self) {
        (*this).function_template_info_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::function_template_info_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_function_template_rare_data_map(this: *mut Self) {
        (*this).function_template_rare_data_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::function_template_rare_data_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_function_prototype_apply_string(this: *mut Self) {
        (*this).function_prototype_apply_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::function_prototype_apply_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_function_prototype_call_string(this: *mut Self) {
        (*this).function_prototype_call_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::function_prototype_call_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_function_string(this: *mut Self) {
        (*this).function_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::function_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_g_string(this: *mut Self) {
        (*this).g_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::g_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_generator_string(this: *mut Self) {
        (*this).generator_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::generator_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_global_dictionary_map(this: *mut Self) {
        (*this).global_dictionary_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::global_dictionary_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_global_property_cell_map(this: *mut Self) {
        (*this).global_property_cell_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::global_property_cell_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_global_this_binding_scope_info(this: *mut Self) {
        (*this).global_this_binding_scope_info =
            OptionalRef::<ScopeInfoRef>::from_ref_scope_info_ref(make_ref_assume_memory_fence_handle::<
                ScopeInfo,
                ScopeInfoRef,
            >(
                this,
                FactoryBase::<Factory>::global_this_binding_scope_info::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_h_string(this: *mut Self) {
        (*this).h_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::h_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_hash_seed(this: *mut Self) {
        (*this).hash_seed =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                HashSeedWrapper,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::hash_seed::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_hash_seed_wrapper_map(this: *mut Self) {
        (*this).hash_seed_wrapper_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::hash_seed_wrapper_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_hash_table_hole_value(this: *mut Self) {
        (*this).hash_table_hole_value =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                HashTableHole,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::hash_table_hole_value::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_hash_table_map(this: *mut Self) {
        (*this).hash_table_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::hash_table_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_heap_number_map(this: *mut Self) {
        (*this).heap_number_map = OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<
            Map,
            MapRef,
        >(
            this,
            FactoryBase::<Factory>::heap_number_map(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn init_hole_map(this: *mut Self) {
        (*this).hole_map = OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
            this,
            FactoryBase::<Factory>::hole_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_hole_nan_value(this: *mut Self) {
        (*this).hole_nan_value =
            OptionalRef::<HeapNumberRef>::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle::<
                HeapNumber,
                HeapNumberRef,
            >(
                this,
                FactoryBase::<Factory>::hole_nan_value::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_i_string(this: *mut Self) {
        (*this).i_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::i_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_infinity_value(this: *mut Self) {
        (*this).infinity_value =
            OptionalRef::<HeapNumberRef>::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle::<
                HeapNumber,
                HeapNumberRef,
            >(
                this,
                FactoryBase::<Factory>::infinity_value::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_infinity_string(this: *mut Self) {
        (*this).infinity_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::infinity_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_instruction_stream_map(this: *mut Self) {
        (*this).instruction_stream_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::instruction_stream_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_int16_array_string(this: *mut Self) {
        (*this).int16_array_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::int16_array_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_int32_array_string(this: *mut Self) {
        (*this).int32_array_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::int32_array_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_int8_array_string(this: *mut Self) {
        (*this).int8_array_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::int8_array_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_interceptor_info_map(this: *mut Self) {
        (*this).interceptor_info_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::interceptor_info_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_internalized_one_byte_string_map(this: *mut Self) {
        (*this).internalized_one_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::internalized_one_byte_string_map::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_internalized_two_byte_string_map(this: *mut Self) {
        (*this).internalized_two_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::internalized_two_byte_string_map::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_interpreter_data_map(this: *mut Self) {
        (*this).interpreter_data_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::interpreter_data_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_invalid_prototype_validity_cell(this: *mut Self) {
        (*this).invalid_prototype_validity_cell =
            OptionalRef::<CellRef>::from_ref_cell_ref(make_ref_assume_memory_fence_handle::<Cell, CellRef>(
                this,
                FactoryBase::<Factory>::invalid_prototype_validity_cell::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_invalid_date_string(this: *mut Self) {
        (*this).invalid_date_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::invalid_date_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_ir_regexp_data_map(this: *mut Self) {
        (*this).ir_regexp_data_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::ir_regexp_data_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_iterator_string(this: *mut Self) {
        (*this).iterator_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::iterator_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_js_message_object_map(this: *mut Self) {
        (*this).message_object_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::message_object_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_j_string(this: *mut Self) {
        (*this).j_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::j_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_k_string(this: *mut Self) {
        (*this).k_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::k_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_l_string(this: *mut Self) {
        (*this).l_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::l_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_link_error_string(this: *mut Self) {
        (*this).link_error_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::link_error_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_load_handler1_map(this: *mut Self) {
        (*this).load_handler1_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::load_handler1_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_load_handler2_map(this: *mut Self) {
        (*this).load_handler2_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::load_handler2_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_load_handler3_map(this: *mut Self) {
        (*this).load_handler3_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::load_handler3_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_load_handler4_map(this: *mut Self) {
        (*this).load_handler4_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::load_handler4_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_load_handler5_map(this: *mut Self) {
        (*this).load_handler5_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::load_handler5_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_m_string(this: *mut Self) {
        (*this).m_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::m_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_many_closures_cell(this: *mut Self) {
        (*this).many_closures_cell =
            OptionalRef::<FeedbackCellRef>::from_ref_feedback_cell_ref(make_ref_assume_memory_fence_handle::<
                FeedbackCell,
                FeedbackCellRef,
            >(
                this,
                FactoryBase::<Factory>::many_closures_cell::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_many_closures_cell_map(this: *mut Self) {
        (*this).many_closures_cell_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::many_closures_cell_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_map_iterator_string(this: *mut Self) {
        (*this).map_iterator_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::map_iterator_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_map_string(this: *mut Self) {
        (*this).map_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::map_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_max_safe_integer(this: *mut Self) {
        (*this).max_safe_integer =
            OptionalRef::<HeapNumberRef>::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle::<
                HeapNumber,
                HeapNumberRef,
            >(
                this,
                FactoryBase::<Factory>::max_safe_integer::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_max_uint32(this: *mut Self) {
        (*this).max_uint_32 =
            OptionalRef::<HeapNumberRef>::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle::<
                HeapNumber,
                HeapNumberRef,
            >(
                this,
                FactoryBase::<Factory>::max_uint_32::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_mega_dom_handler_map(this: *mut Self) {
        (*this).mega_dom_handler_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::mega_dom_handler_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_meta_map(this: *mut Self) {
        (*this).meta_map = OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
            this,
            FactoryBase::<Factory>::meta_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_minus_infinity_value(this: *mut Self) {
        (*this).minus_infinity_value =
            OptionalRef::<HeapNumberRef>::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle::<
                HeapNumber,
                HeapNumberRef,
            >(
                this,
                FactoryBase::<Factory>::minus_infinity_value::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_minus_zero_value(this: *mut Self) {
        (*this).minus_zero_value =
            OptionalRef::<HeapNumberRef>::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle::<
                HeapNumber,
                HeapNumberRef,
            >(
                this,
                FactoryBase::<Factory>::minus_zero_value::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_module_info_map(this: *mut Self) {
        (*this).module_info_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::module_info_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_module_request_map(this: *mut Self) {
        (*this).module_request_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::module_request_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_module_string(this: *mut Self) {
        (*this).module_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::module_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_nfc_string(this: *mut Self) {
        (*this).nfc_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::nfc_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_nfd_string(this: *mut Self) {
        (*this).nfd_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::nfd_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_nfkc_string(this: *mut Self) {
        (*this).nfkc_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::nfkc_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_nfkd_string(this: *mut Self) {
        (*this).nfkd_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::nfkd_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_n_string(this: *mut Self) {
        (*this).n_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::n_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_nan_string(this: *mut Self) {
        (*this).nan_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::nan_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_name_dictionary_map(this: *mut Self) {
        (*this).name_dictionary_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::name_dictionary_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_name_to_index_hash_table_map(this: *mut Self) {
        (*this).name_to_index_hash_table_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::name_to_index_hash_table_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_nan_value(this: *mut Self) {
        (*this).nan_value =
            OptionalRef::<HeapNumberRef>::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle::<
                HeapNumber,
                HeapNumberRef,
            >(
                this,
                FactoryBase::<Factory>::nan_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_native_scope_info(this: *mut Self) {
        (*this).native_scope_info =
            OptionalRef::<ScopeInfoRef>::from_ref_scope_info_ref(make_ref_assume_memory_fence_handle::<
                ScopeInfo,
                ScopeInfoRef,
            >(
                this,
                FactoryBase::<Factory>::native_scope_info::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_no_closures_cell_map(this: *mut Self) {
        (*this).no_closures_cell_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::no_closures_cell_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_no_op_indexed_interceptor_info(this: *mut Self) {
        (*this).noop_indexed_interceptor_info =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                InterceptorInfo,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::noop_indexed_interceptor_info::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_no_op_named_interceptor_info(this: *mut Self) {
        (*this).noop_named_interceptor_info =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                InterceptorInfo,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::noop_named_interceptor_info::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_null_map(this: *mut Self) {
        (*this).null_map = OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
            this,
            FactoryBase::<Factory>::null_map::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_null_value(this: *mut Self) {
        (*this).null_value =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                Null,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::null_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_number_dictionary_map(this: *mut Self) {
        (*this).number_dictionary_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::number_dictionary_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_number_string(this: *mut Self) {
        (*this).number_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::number_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_o_string(this: *mut Self) {
        (*this).o_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::o_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_object_boilerplate_description_map(this: *mut Self) {
        (*this).object_boilerplate_description_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::object_boilerplate_description_map::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_object_template_info_map(this: *mut Self) {
        (*this).object_template_info_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::object_template_info_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_object_prototype_string(this: *mut Self) {
        (*this).object_prototype_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::object_prototype_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_object_string(this: *mut Self) {
        (*this).object_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::object_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_on_heap_basic_block_profiler_data_map(this: *mut Self) {
        (*this).on_heap_basic_block_profiler_data_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::on_heap_basic_block_profiler_data_map::<Isolate>(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_one_closure_cell_map(this: *mut Self) {
        (*this).one_closure_cell_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::one_closure_cell_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_one_pointer_filler_map(this: *mut Self) {
        (*this).one_pointer_filler_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::one_pointer_filler_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_optimized_out(this: *mut Self) {
        (*this).optimized_out =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                OptimizedOut,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::optimized_out::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_ordered_hash_map_map(this: *mut Self) {
        (*this).ordered_hash_map_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::ordered_hash_map_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_ordered_hash_set_map(this: *mut Self) {
        (*this).ordered_hash_set_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::ordered_hash_set_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_ordered_name_dictionary_map(this: *mut Self) {
        (*this).ordered_name_dictionary_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::ordered_name_dictionary_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_p_string(this: *mut Self) {
        (*this).p_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::p_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_preallocated_number_string_table(this: *mut Self) {
        (*this).preallocated_number_string_table =
            OptionalRef::<FixedArrayRef>::from_ref_fixed_array_ref(make_ref_assume_memory_fence_handle::<
                FixedArray,
                FixedArrayRef,
            >(
                this,
                FactoryBase::<Factory>::preallocated_number_string_table::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_preparse_data_map(this: *mut Self) {
        (*this).preparse_data_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::preparse_data_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_promise_capability_map(this: *mut Self) {
        (*this).promise_capability_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::promise_capability_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_promise_fulfill_reaction_job_task_map(this: *mut Self) {
        (*this).promise_fulfill_reaction_job_task_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::promise_fulfill_reaction_job_task_map::<Isolate>(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_promise_hole_value(this: *mut Self) {
        (*this).promise_hole_value =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                PromiseHole,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::promise_hole_value::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_promise_reaction_map(this: *mut Self) {
        (*this).promise_reaction_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::promise_reaction_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_promise_reject_reaction_job_task_map(this: *mut Self) {
        (*this).promise_reject_reaction_job_task_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::promise_reject_reaction_job_task_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_promise_resolve_thenable_job_task_map(this: *mut Self) {
        (*this).promise_resolve_thenable_job_task_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::promise_resolve_thenable_job_task_map::<Isolate>(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_promise_string(this: *mut Self) {
        (*this).promise_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::promise_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_property_array_map(this: *mut Self) {
        (*this).property_array_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::property_array_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_property_cell_hole_value(this: *mut Self) {
        (*this).property_cell_hole_value =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                PropertyCellHole,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::property_cell_hole_value::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_property_descriptor_object_map(this: *mut Self) {
        (*this).property_descriptor_object_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::property_descriptor_object_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_protected_fixed_array_map(this: *mut Self) {
        (*this).protected_fixed_array_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::protected_fixed_array_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_protected_weak_fixed_array_map(this: *mut Self) {
        (*this).protected_weak_fixed_array_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::protected_weak_fixed_array_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_prototype_info_map(this: *mut Self) {
        (*this).prototype_info_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::prototype_info_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_prototype_shared_closure_info_map(this: *mut Self) {
        (*this).prototype_shared_closure_info_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::prototype_shared_closure_info_map::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_proxy_string(this: *mut Self) {
        (*this).proxy_string_ =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::proxy_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_q_string(this: *mut Self) {
        (*this).q_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::q_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_r_string(this: *mut Self) {
        (*this).r_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::r_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_range_error_string(this: *mut Self) {
        (*this).range_error_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::range_error_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_reference_error_string(this: *mut Self) {
        (*this).reference_error_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::reference_error_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_reflect_get_string(this: *mut Self) {
        (*this).reflect_get_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::reflect_get_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_reflect_has_string(this: *mut Self) {
        (*this).reflect_has_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::reflect_has_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_regexp_boilerplate_description_map(this: *mut Self) {
        (*this).regexp_boilerplate_description_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::regexp_boilerplate_description_map::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_regexp_data_map(this: *mut Self) {
        (*this).regexp_data_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::regexp_data_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_regexp_data_wrapper_map(this: *mut Self) {
        (*this).regexp_data_wrapper_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::regexp_data_wrapper_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_regexp_match_info_map(this: *mut Self) {
        (*this).regexp_match_info_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::regexp_match_info_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_regexp_string(this: *mut Self) {
        (*this).regexp_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::regexp_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_registered_symbol_table_map(this: *mut Self) {
        (*this).registered_symbol_table_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::registered_symbol_table_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_resizable_array_buffer_string(this: *mut Self) {
        (*this).resizable_array_buffer_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::resizable_array_buffer_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_runtime_error_string(this: *mut Self) {
        (*this).runtime_error_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::runtime_error_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_s_string(this: *mut Self) {
        (*this).s_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::s_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_scope_info_map(this: *mut Self) {
        (*this).scope_info_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::scope_info_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_script_context_table_map(this: *mut Self) {
        (*this).script_context_table_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::script_context_table_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_script_map(this: *mut Self) {
        (*this).script_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::script_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_script_or_module_map(this: *mut Self) {
        (*this).script_or_module_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::script_or_module_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_script_string(this: *mut Self) {
        (*this).script_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::script_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_segment_iterator_string(this: *mut Self) {
        (*this).segment_iterator_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::segment_iterator_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_segments_string(this: *mut Self) {
        (*this).segments_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::segments_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_self_reference_marker(this: *mut Self) {
        (*this).self_reference_marker =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                SelfReferenceMarker,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::self_reference_marker::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_seq_one_byte_string_map(this: *mut Self) {
        (*this).seq_one_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::seq_one_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_seq_two_byte_string_map(this: *mut Self) {
        (*this).seq_two_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::seq_two_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_set_iterator_string(this: *mut Self) {
        (*this).set_iterator_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::set_iterator_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_set_string(this: *mut Self) {
        (*this).set_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::set_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_shadow_realm_scope_info(this: *mut Self) {
        (*this).shadow_realm_scope_info =
            OptionalRef::<ScopeInfoRef>::from_ref_scope_info_ref(make_ref_assume_memory_fence_handle::<
                ScopeInfo,
                ScopeInfoRef,
            >(
                this,
                FactoryBase::<Factory>::shadow_realm_scope_info::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_shadow_realm_string(this: *mut Self) {
        (*this).shadow_realm_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::shadow_realm_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_shared_array_buffer_string(this: *mut Self) {
        (*this).shared_array_buffer_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::shared_array_buffer_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_shared_external_one_byte_string_map(this: *mut Self) {
        (*this).shared_external_one_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::shared_external_one_byte_string_map::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_shared_external_two_byte_string_map(this: *mut Self) {
        (*this).shared_external_two_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::shared_external_two_byte_string_map::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_shared_function_info_map(this: *mut Self) {
        (*this).shared_function_info_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::shared_function_info_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_shared_function_info_wrapper_map(this: *mut Self) {
        (*this).shared_function_info_wrapper_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::shared_function_info_wrapper_map::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_shared_seq_one_byte_string_map(this: *mut Self) {
        (*this).shared_seq_one_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::shared_seq_one_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_shared_seq_two_byte_string_map(this: *mut Self) {
        (*this).shared_seq_two_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::shared_seq_two_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_shared_uncached_external_one_byte_string_map(this: *mut Self) {
        (*this).shared_uncached_external_one_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::shared_uncached_external_one_byte_string_map::<Isolate>(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_shared_uncached_external_two_byte_string_map(this: *mut Self) {
        (*this).shared_uncached_external_two_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::shared_uncached_external_two_byte_string_map::<Isolate>(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_simple_name_dictionary_map(this: *mut Self) {
        (*this).simple_name_dictionary_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::simple_name_dictionary_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_simple_number_dictionary_map(this: *mut Self) {
        (*this).simple_number_dictionary_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::simple_number_dictionary_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_sliced_one_byte_string_map(this: *mut Self) {
        (*this).sliced_one_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::sliced_one_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_sliced_two_byte_string_map(this: *mut Self) {
        (*this).sliced_two_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::sliced_two_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_sloppy_arguments_elements_map(this: *mut Self) {
        (*this).sloppy_arguments_elements_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::sloppy_arguments_elements_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_small_ordered_hash_map_map(this: *mut Self) {
        (*this).small_ordered_hash_map_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::small_ordered_hash_map_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_small_ordered_hash_set_map(this: *mut Self) {
        (*this).small_ordered_hash_set_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::small_ordered_hash_set_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_small_ordered_name_dictionary_map(this: *mut Self) {
        (*this).small_ordered_name_dictionary_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::small_ordered_name_dictionary_map::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_smi_max_value_plus_one(this: *mut Self) {
        (*this).smi_max_value_plus_one =
            OptionalRef::<HeapNumberRef>::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle::<
                HeapNumber,
                HeapNumberRef,
            >(
                this,
                FactoryBase::<Factory>::smi_max_value_plus_one::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_smi_min_value(this: *mut Self) {
        (*this).smi_min_value =
            OptionalRef::<HeapNumberRef>::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle::<
                HeapNumber,
                HeapNumberRef,
            >(
                this,
                FactoryBase::<Factory>::smi_min_value::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_sort_state_map(this: *mut Self) {
        (*this).sort_state_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::sort_state_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_source_text_module_info_entry_map(this: *mut Self) {
        (*this).module_info_entry_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::module_info_entry_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_source_text_module_map(this: *mut Self) {
        (*this).source_text_module_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::source_text_module_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_stack_frame_info_map(this: *mut Self) {
        (*this).stack_frame_info_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::stack_frame_info_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_stack_trace_info_map(this: *mut Self) {
        (*this).stack_trace_info_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::stack_trace_info_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_stale_register(this: *mut Self) {
        (*this).stale_register =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                StaleRegister,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::stale_register::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_store_handler0_map(this: *mut Self) {
        (*this).store_handler0_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::store_handler0_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_store_handler1_map(this: *mut Self) {
        (*this).store_handler1_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::store_handler1_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_store_handler2_map(this: *mut Self) {
        (*this).store_handler2_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::store_handler2_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_store_handler3_map(this: *mut Self) {
        (*this).store_handler3_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::store_handler3_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_string_string(this: *mut Self) {
        (*this).string_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::string_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_suppressed_error_string(this: *mut Self) {
        (*this).suppressed_error_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::suppressed_error_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_suspend_error_string(this: *mut Self) {
        (*this).suspend_error_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::suspend_error_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_swiss_name_dictionary_map(this: *mut Self) {
        (*this).swiss_name_dictionary_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::swiss_name_dictionary_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_symbol_map(this: *mut Self) {
        (*this).symbol_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::symbol_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_symbol_iterator_string(this: *mut Self) {
        (*this).symbol_iterator_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::symbol_iterator_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_symbol_match_all_string(this: *mut Self) {
        (*this).symbol_match_all_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::symbol_match_all_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_symbol_replace_string(this: *mut Self) {
        (*this).symbol_replace_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::symbol_replace_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_symbol_species_string(this: *mut Self) {
        (*this).symbol_species_string_ =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::symbol_species_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_symbol_split_string(this: *mut Self) {
        (*this).symbol_split_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::symbol_split_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_symbol_string(this: *mut Self) {
        (*this).symbol_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::symbol_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_syntax_error_string(this: *mut Self) {
        (*this).syntax_error_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::syntax_error_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_synthetic_module_map(this: *mut Self) {
        (*this).synthetic_module_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::synthetic_module_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_t_string(this: *mut Self) {
        (*this).t_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::t_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_tdz_hole_value(this: *mut Self) {
        (*this).tdz_hole_value =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                TdzHole,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::tdz_hole_value::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_template_object_description_map(this: *mut Self) {
        (*this).template_object_description_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::template_object_description_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_termination_exception(this: *mut Self) {
        (*this).termination_exception =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                TerminationException,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::termination_exception::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_the_hole_value(this: *mut Self) {
        (*this).the_hole_value =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                TheHole,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::the_hole_value(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_thin_one_byte_string_map(this: *mut Self) {
        (*this).thin_one_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::thin_one_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_thin_two_byte_string_map(this: *mut Self) {
        (*this).thin_two_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::thin_two_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_transition_array_map(this: *mut Self) {
        (*this).transition_array_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::transition_array_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_true_value(this: *mut Self) {
        (*this).true_value =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                True,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::true_value(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_trusted_byte_array_map(this: *mut Self) {
        (*this).trusted_byte_array_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::trusted_byte_array_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_trusted_fixed_array_map(this: *mut Self) {
        (*this).trusted_fixed_array_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::trusted_fixed_array_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_trusted_foreign_map(this: *mut Self) {
        (*this).trusted_foreign_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::trusted_foreign_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_trusted_weak_fixed_array_map(this: *mut Self) {
        (*this).trusted_weak_fixed_array_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::trusted_weak_fixed_array_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_tuple2_map(this: *mut Self) {
        (*this).tuple2_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::tuple2_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_turbofan_bitset_type_map(this: *mut Self) {
        (*this).turbofan_bitset_type_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::turbofan_bitset_type_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_turbofan_heap_constant_type_map(this: *mut Self) {
        (*this).turbofan_heap_constant_type_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::turbofan_heap_constant_type_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_turbofan_other_number_constant_type_map(this: *mut Self) {
        (*this).turbofan_other_number_constant_type_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::turbofan_other_number_constant_type_map::<Isolate>(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_turbofan_range_type_map(this: *mut Self) {
        (*this).turbofan_range_type_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::turbofan_range_type_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_turbofan_union_type_map(this: *mut Self) {
        (*this).turbofan_union_type_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::turbofan_union_type_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_turboshaft_float64_range_type_map(this: *mut Self) {
        (*this).turboshaft_float64range_type_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::turboshaft_float64range_type_map::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_turboshaft_float64_set_type_map(this: *mut Self) {
        (*this).turboshaft_float64set_type_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::turboshaft_float64set_type_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_turboshaft_word32_range_type_map(this: *mut Self) {
        (*this).turboshaft_word32range_type_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::turboshaft_word32range_type_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_turboshaft_word32_set_type_map(this: *mut Self) {
        (*this).turboshaft_word32set_type_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::turboshaft_word32set_type_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_turboshaft_word64_range_type_map(this: *mut Self) {
        (*this).turboshaft_word64range_type_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::turboshaft_word64range_type_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_turboshaft_word64_set_type_map(this: *mut Self) {
        (*this).turboshaft_word64set_type_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::turboshaft_word64set_type_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_two_pointer_filler_map(this: *mut Self) {
        (*this).two_pointer_filler_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::two_pointer_filler_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_type_error_string(this: *mut Self) {
        (*this).type_error_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::type_error_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_typed_array_length_string(this: *mut Self) {
        (*this).typed_array_length_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::typed_array_length_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_uri_error_string(this: *mut Self) {
        (*this).uri_error_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::uri_error_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_utc_string(this: *mut Self) {
        (*this).utc_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::utc_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_u_string(this: *mut Self) {
        (*this).u_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::u_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_uint16_array_string(this: *mut Self) {
        (*this).uint16_array_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::uint16_array_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_uint32_array_string(this: *mut Self) {
        (*this).uint32_array_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::uint32_array_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_uint8_array_string(this: *mut Self) {
        (*this).uint8_array_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::uint8_array_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_uint8_clamped_array_string(this: *mut Self) {
        (*this).uint8_clamped_array_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::uint8_clamped_array_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_uncached_external_internalized_one_byte_string_map(this: *mut Self) {
        (*this).uncached_external_internalized_one_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::uncached_external_internalized_one_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_uncached_external_internalized_two_byte_string_map(this: *mut Self) {
        (*this).uncached_external_internalized_two_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::uncached_external_internalized_two_byte_string_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_uncached_external_one_byte_string_map(this: *mut Self) {
        (*this).uncached_external_one_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::uncached_external_one_byte_string_map::<Isolate>(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_uncached_external_two_byte_string_map(this: *mut Self) {
        (*this).uncached_external_two_byte_string_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::uncached_external_two_byte_string_map::<Isolate>(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_uncompiled_data_with_preparse_data_and_job_map(this: *mut Self) {
        (*this).uncompiled_data_with_preparse_data_and_job_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::uncompiled_data_with_preparse_data_and_job_map::<Isolate>(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_uncompiled_data_with_preparse_data_map(this: *mut Self) {
        (*this).uncompiled_data_with_preparse_data_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::uncompiled_data_with_preparse_data_map::<Isolate>(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_uncompiled_data_without_preparse_data_map(this: *mut Self) {
        (*this).uncompiled_data_without_preparse_data_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::uncompiled_data_without_preparse_data_map::<Isolate>(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_uncompiled_data_without_preparse_data_with_job_map(this: *mut Self) {
        (*this).uncompiled_data_without_preparse_data_with_job_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::uncompiled_data_without_preparse_data_with_job_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_undefined_context_cell(this: *mut Self) {
        (*this).undefined_context_cell =
            OptionalRef::<ContextCellRef>::from_ref_context_cell_ref(make_ref_assume_memory_fence_handle::<
                ContextCell,
                ContextCellRef,
            >(
                this,
                FactoryBase::<Factory>::undefined_context_cell::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_undefined_map(this: *mut Self) {
        (*this).undefined_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::undefined_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_undefined_nan_value(this: *mut Self) {
        (*this).undefined_nan_value =
            OptionalRef::<HeapNumberRef>::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle::<
                HeapNumber,
                HeapNumberRef,
            >(
                this,
                FactoryBase::<Factory>::undefined_nan_value::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_undefined_value(this: *mut Self) {
        (*this).undefined_value =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                Undefined,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::undefined_value(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_uninitialized_heap_number_map(this: *mut Self) {
        (*this).uninitialized_heap_number_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::uninitialized_heap_number_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_uninitialized_value(this: *mut Self) {
        (*this).uninitialized_value =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                UninitializedHole,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::uninitialized_value(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_v_string(this: *mut Self) {
        (*this).v_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::v_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_w_string(this: *mut Self) {
        (*this).w_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::w_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_wasm_capi_function_data_map(this: *mut Self) {
        (*this).wasm_capi_function_data_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::wasm_capi_function_data_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_wasm_continuation_object_map(this: *mut Self) {
        (*this).wasm_continuation_object_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::wasm_continuation_object_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_wasm_dispatch_table_for_imports_map(this: *mut Self) {
        (*this).wasm_dispatch_table_for_imports_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::wasm_dispatch_table_for_imports_map::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_wasm_dispatch_table_map(this: *mut Self) {
        (*this).wasm_dispatch_table_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::wasm_dispatch_table_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_wasm_exception_tag_map(this: *mut Self) {
        (*this).wasm_exception_tag_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::wasm_exception_tag_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_wasm_exported_function_data_map(this: *mut Self) {
        (*this).wasm_exported_function_data_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::wasm_exported_function_data_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_wasm_fast_api_call_data_map(this: *mut Self) {
        (*this).wasm_fast_api_call_data_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::wasm_fast_api_call_data_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_wasm_func_ref_map(this: *mut Self) {
        (*this).wasm_func_ref_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::wasm_func_ref_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_wasm_import_data_map(this: *mut Self) {
        (*this).wasm_import_data_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::wasm_import_data_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_wasm_internal_function_map(this: *mut Self) {
        (*this).wasm_internal_function_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::wasm_internal_function_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_wasm_null(this: *mut Self) {
        (*this).wasm_null =
            OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle::<
                WasmNull,
                HeapObjectRef,
            >(
                this,
                FactoryBase::<Factory>::wasm_null(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_wasm_null_map(this: *mut Self) {
        (*this).wasm_null_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::wasm_null_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_wasm_resume_data_map(this: *mut Self) {
        (*this).wasm_resume_data_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::wasm_resume_data_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_wasm_stack_object_map(this: *mut Self) {
        (*this).wasm_stack_object_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::wasm_stack_object_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_wasm_string_view_iter_map(this: *mut Self) {
        (*this).wasm_string_view_iter_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::wasm_string_view_iter_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_wasm_suspender_object_map(this: *mut Self) {
        (*this).wasm_suspender_object_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::wasm_suspender_object_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_wasm_trusted_instance_data_map(this: *mut Self) {
        (*this).wasm_trusted_instance_data_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::wasm_trusted_instance_data_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn init_wasm_type_info_map(this: *mut Self) {
        (*this).wasm_type_info_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::wasm_type_info_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_weak_array_list_map(this: *mut Self) {
        (*this).weak_array_list_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::weak_array_list_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_weak_cell_map(this: *mut Self) {
        (*this).weak_cell_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::weak_cell_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_weak_fixed_array_map(this: *mut Self) {
        (*this).weak_fixed_array_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::weak_fixed_array_map::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_weak_homomorphic_fixed_array_map(this: *mut Self) {
        (*this).weak_homomorphic_fixed_array_map =
            OptionalRef::<MapRef>::from_ref_map_ref(make_ref_assume_memory_fence_handle::<Map, MapRef>(
                this,
                FactoryBase::<Factory>::weak_homomorphic_fixed_array_map::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn init_weak_map_string(this: *mut Self) {
        (*this).weak_map_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::weak_map_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_weak_ref_string(this: *mut Self) {
        (*this).weak_ref_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::weak_ref_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_weak_set_string(this: *mut Self) {
        (*this).weak_set_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::weak_set_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_web_assembly_exception_string(this: *mut Self) {
        (*this).web_assembly_exception_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::web_assembly_exception_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_web_assembly_module_string(this: *mut Self) {
        (*this).web_assembly_module_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::web_assembly_module_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn init_x_string(this: *mut Self) {
        (*this).x_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::x_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_y_string(this: *mut Self) {
        (*this).y_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::y_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn init_z_string(this: *mut Self) {
        (*this).z_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::z_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inita_string(this: *mut Self) {
        (*this).a_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::a_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initaccounting_string(this: *mut Self) {
        (*this).accounting_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::accounting_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initadd_string(this: *mut Self) {
        (*this).add_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::add_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initadopt_text_string(this: *mut Self) {
        (*this).adopt_text_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::adopt_text_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initalphabet_string(this: *mut Self) {
        (*this).alphabet_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::alphabet_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initalways_string(this: *mut Self) {
        (*this).always_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::always_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initampersand_string(this: *mut Self) {
        (*this).ampersand_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ampersand_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initanonymous_string(this: *mut Self) {
        (*this).anonymous_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::anonymous_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initapply_string(this: *mut Self) {
        (*this).apply_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::apply_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initapproximately_sign_string(this: *mut Self) {
        (*this).approximately_sign_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::approximately_sign_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initarguments_string(this: *mut Self) {
        (*this).arguments_string_ =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::arguments_string_2::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initarguments_to_string(this: *mut Self) {
        (*this).arguments_to_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::arguments_to_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initarray_buffer_wasm_memory_symbol(this: *mut Self) {
        (*this).array_buffer_wasm_memory_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::array_buffer_wasm_memory_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn initarray_to_string(this: *mut Self) {
        (*this).array_to_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::array_to_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initas_string(this: *mut Self) {
        (*this).as_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::as_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initascii_ack_string(this: *mut Self) {
        (*this).ascii_ack_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_ack_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_bel_string(this: *mut Self) {
        (*this).ascii_bel_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_bel_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_bs_string(this: *mut Self) {
        (*this).ascii_bs_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_bs_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_can_string(this: *mut Self) {
        (*this).ascii_can_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_can_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_cr_string(this: *mut Self) {
        (*this).ascii_cr_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_cr_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_dc1_string(this: *mut Self) {
        (*this).ascii_dc1_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_dc1_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_dc2_string(this: *mut Self) {
        (*this).ascii_dc2_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_dc2_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_dc3_string(this: *mut Self) {
        (*this).ascii_dc3_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_dc3_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_dc4_string(this: *mut Self) {
        (*this).ascii_dc4_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_dc4_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_del_string(this: *mut Self) {
        (*this).ascii_del_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_del_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_dle_string(this: *mut Self) {
        (*this).ascii_dle_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_dle_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_em_string(this: *mut Self) {
        (*this).ascii_em_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_em_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_enq_string(this: *mut Self) {
        (*this).ascii_enq_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_enq_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_eot_string(this: *mut Self) {
        (*this).ascii_eot_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_eot_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_esc_string(this: *mut Self) {
        (*this).ascii_esc_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_esc_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_etb_string(this: *mut Self) {
        (*this).ascii_etb_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_etb_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_etx_string(this: *mut Self) {
        (*this).ascii_etx_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_etx_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_ff_string(this: *mut Self) {
        (*this).ascii_ff_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_ff_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_fs_string(this: *mut Self) {
        (*this).ascii_fs_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_fs_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_gs_string(this: *mut Self) {
        (*this).ascii_gs_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_gs_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_ht_string(this: *mut Self) {
        (*this).ascii_ht_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_ht_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_lf_string(this: *mut Self) {
        (*this).ascii_lf_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_lf_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_nak_string(this: *mut Self) {
        (*this).ascii_nak_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_nak_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_nul_string(this: *mut Self) {
        (*this).ascii_nul_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_nul_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_rs_string(this: *mut Self) {
        (*this).ascii_rs_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_rs_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_si_string(this: *mut Self) {
        (*this).ascii_si_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_si_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_so_string(this: *mut Self) {
        (*this).ascii_so_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_so_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_soh_string(this: *mut Self) {
        (*this).ascii_soh_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_soh_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_stx_string(this: *mut Self) {
        (*this).ascii_stx_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_stx_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_sub_string(this: *mut Self) {
        (*this).ascii_sub_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_sub_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_syn_string(this: *mut Self) {
        (*this).ascii_syn_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_syn_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_us_string(this: *mut Self) {
        (*this).ascii_us_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_us_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initascii_vt_string(this: *mut Self) {
        (*this).ascii_vt_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ascii_vt_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initassert_string(this: *mut Self) {
        (*this).assert_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::assert_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initasterisk_string(this: *mut Self) {
        (*this).asterisk_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::asterisk_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initasync_dispose_symbol(this: *mut Self) {
        (*this).async_dispose_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::async_dispose_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initasync_iterator_symbol(this: *mut Self) {
        (*this).async_iterator_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::async_iterator_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initasync_string(this: *mut Self) {
        (*this).async_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::async_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initat_sign_string(this: *mut Self) {
        (*this).at_sign_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::at_sign_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initauto_string(this: *mut Self) {
        (*this).auto_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::auto_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initb_string(this: *mut Self) {
        (*this).b_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::b_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initbackslash_string(this: *mut Self) {
        (*this).backslash_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::backslash_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initbacktick_string(this: *mut Self) {
        (*this).backtick_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::backtick_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initbase_name_string(this: *mut Self) {
        (*this).base_name_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::base_name_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initbigint_string(this: *mut Self) {
        (*this).bigint_string_ =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::bigint_string_2::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initbind_string(this: *mut Self) {
        (*this).bind_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::bind_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initblank_string(this: *mut Self) {
        (*this).blank_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::blank_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initboolean_string(this: *mut Self) {
        (*this).boolean_string_ =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::boolean_string_2::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initboolean_to_string(this: *mut Self) {
        (*this).boolean_to_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::boolean_to_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initbound_string(this: *mut Self) {
        (*this).bound__string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::bound__string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initbreak_type_string(this: *mut Self) {
        (*this).break_type_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::break_type_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initbuffer_string(this: *mut Self) {
        (*this).buffer_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::buffer_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initbyte_length_string(this: *mut Self) {
        (*this).byte_length_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::byte_length_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initbyte_offset_string(this: *mut Self) {
        (*this).byte_offset_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::byte_offset_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initc_string(this: *mut Self) {
        (*this).c_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::c_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initcalendar_id_string(this: *mut Self) {
        (*this).calendar_id_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::calendar_id_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcalendar_name_string(this: *mut Self) {
        (*this).calendar_name_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::calendar_name_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcalendar_string(this: *mut Self) {
        (*this).calendar_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::calendar_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcalendars_string(this: *mut Self) {
        (*this).calendars_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::calendars_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcall_site_info_symbol(this: *mut Self) {
        (*this).call_site_info_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::call_site_info_symbol(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcallee_string(this: *mut Self) {
        (*this).callee_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::callee_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcaller_string(this: *mut Self) {
        (*this).caller_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::caller_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcardinal_string(this: *mut Self) {
        (*this).cardinal_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::cardinal_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcaret_string(this: *mut Self) {
        (*this).caret_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::caret_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initcase_first_string(this: *mut Self) {
        (*this).case_first_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::case_first_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcause_string(this: *mut Self) {
        (*this).cause_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::cause_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initceil_string(this: *mut Self) {
        (*this).ceil_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::ceil_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initcharacter_string(this: *mut Self) {
        (*this).character_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::character_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initclass_fields_symbol(this: *mut Self) {
        (*this).class_fields_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::class_fields_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initclass_positions_symbol(this: *mut Self) {
        (*this).class_positions_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::class_positions_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initclose_brace_string(this: *mut Self) {
        (*this).close_brace_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::close_brace_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initclose_bracket_string(this: *mut Self) {
        (*this).close_bracket_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::close_bracket_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initclose_parenthesis_string(this: *mut Self) {
        (*this).close_parenthesis_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::close_parenthesis_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcode_string(this: *mut Self) {
        (*this).code_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::code_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initcollation_string(this: *mut Self) {
        (*this).collation_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::collation_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcollations_string(this: *mut Self) {
        (*this).collations_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::collations_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcolon_string(this: *mut Self) {
        (*this).colon_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::colon_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initcolumn_string(this: *mut Self) {
        (*this).column_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::column_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcomma_string(this: *mut Self) {
        (*this).comma_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::comma_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initcompact_display_string(this: *mut Self) {
        (*this).compact_display_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::compact_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcompact_string(this: *mut Self) {
        (*this).compact_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::compact_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcompare_string(this: *mut Self) {
        (*this).compare_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::compare_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcomputed_string(this: *mut Self) {
        (*this).computed_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::computed_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initconfigurable_string(this: *mut Self) {
        (*this).configurable_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::configurable_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initconjunction_string(this: *mut Self) {
        (*this).conjunction_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::conjunction_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initconsole_string(this: *mut Self) {
        (*this).console_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::console_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initconstrain_string(this: *mut Self) {
        (*this).constrain_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::constrain_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initconstruct_string(this: *mut Self) {
        (*this).construct_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::construct_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initconstructor_string(this: *mut Self) {
        (*this).constructor_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::constructor_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcurrency_display_string(this: *mut Self) {
        (*this).currency_display_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::currency_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcurrency_sign_string(this: *mut Self) {
        (*this).currency_sign_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::currency_sign_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcurrency_string(this: *mut Self) {
        (*this).currency_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::currency_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initcurrent_string(this: *mut Self) {
        (*this).current_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::current_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initd_string(this: *mut Self) {
        (*this).d_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::d_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initdate_add_string(this: *mut Self) {
        (*this).date_add_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::date_add_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdate_from_fields_string(this: *mut Self) {
        (*this).date_from_fields_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::date_from_fields_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdate_style_string(this: *mut Self) {
        (*this).date_style_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::date_style_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdate_time_field_string(this: *mut Self) {
        (*this).date_time_field_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::date_time_field_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdate_until_string(this: *mut Self) {
        (*this).date_until_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::date_until_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdate_to_string(this: *mut Self) {
        (*this).date_to_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::date_to_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initday_of_week_string(this: *mut Self) {
        (*this).day_of_week_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::day_of_week_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initday_of_year_string(this: *mut Self) {
        (*this).day_of_year_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::day_of_year_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initday_period_string(this: *mut Self) {
        (*this).day_period_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::day_period_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initday_string(this: *mut Self) {
        (*this).day_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::day_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initdays_display_string(this: *mut Self) {
        (*this).days_display_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::days_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdays_in_month_string(this: *mut Self) {
        (*this).days_in_month_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::days_in_month_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdays_in_week_string(this: *mut Self) {
        (*this).days_in_week_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::days_in_week_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdays_in_year_string(this: *mut Self) {
        (*this).days_in_year_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::days_in_year_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdays_string(this: *mut Self) {
        (*this).days_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::days_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initdecimal_string(this: *mut Self) {
        (*this).decimal_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::decimal_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdefault_string(this: *mut Self) {
        (*this).default_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::default_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdefer_string(this: *mut Self) {
        (*this).defer_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::defer_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initdefine_property_string(this: *mut Self) {
        (*this).define_property_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::define_property_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdelete_property_string(this: *mut Self) {
        (*this).delete_property_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::delete_property_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdetached_string(this: *mut Self) {
        (*this).detached_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::detached_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdetached_symbol(this: *mut Self) {
        (*this).detached_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::detached_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdialect_string(this: *mut Self) {
        (*this).dialect_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::dialect_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdigital_string(this: *mut Self) {
        (*this).digital_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::digital_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdirection_string(this: *mut Self) {
        (*this).direction_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::direction_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdisambiguation_string(this: *mut Self) {
        (*this).disambiguation_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::disambiguation_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdisjunction_string(this: *mut Self) {
        (*this).disjunction_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::disjunction_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdispose_symbol(this: *mut Self) {
        (*this).dispose_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::dispose_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdisposed_string(this: *mut Self) {
        (*this).disposed_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::disposed_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdollar_string(this: *mut Self) {
        (*this).dollar_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::dollar_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdone_string(this: *mut Self) {
        (*this).done_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::done_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initdot_all_string(this: *mut Self) {
        (*this).dot_all_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::dot_all_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdot_brand_string(this: *mut Self) {
        (*this).dot_brand_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::dot_brand_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdot_catch_string(this: *mut Self) {
        (*this).dot_catch_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::dot_catch_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdot_default_string(this: *mut Self) {
        (*this).dot_default_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::dot_default_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdot_for_string(this: *mut Self) {
        (*this).dot_for_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::dot_for_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdot_generator_object_string(this: *mut Self) {
        (*this).dot_generator_object_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::dot_generator_object_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdot_home_object_string(this: *mut Self) {
        (*this).dot_home_object_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::dot_home_object_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdot_new_target_string(this: *mut Self) {
        (*this).dot_new_target_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::dot_new_target_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdot_repl_result_string(this: *mut Self) {
        (*this).dot_repl_result_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::dot_repl_result_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdot_result_string(this: *mut Self) {
        (*this).dot_result_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::dot_result_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdot_static_home_object_string(this: *mut Self) {
        (*this).dot_static_home_object_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::dot_static_home_object_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdot_string(this: *mut Self) {
        (*this).dot_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::dot_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initdot_switch_tag_string(this: *mut Self) {
        (*this).dot_switch_tag_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::dot_switch_tag_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdot_this_function_string(this: *mut Self) {
        (*this).dot_this_function_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::dot_this_function_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initdouble_quotes_string(this: *mut Self) {
        (*this).double_quotes_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::double_quotes_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inite_string(this: *mut Self) {
        (*this).e_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::e_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initeight_string(this: *mut Self) {
        (*this).eight_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::eight_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initelement_string(this: *mut Self) {
        (*this).element_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::element_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initelements_transition_symbol(this: *mut Self) {
        (*this).elements_transition_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::elements_transition_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initempty_string(this: *mut Self) {
        (*this).empty_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::empty_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initend_range_string(this: *mut Self) {
        (*this).end_range_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::end_range_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initengineering_string(this: *mut Self) {
        (*this).engineering_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::engineering_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initenumerable_string(this: *mut Self) {
        (*this).enumerable_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::enumerable_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initepoch_milliseconds_string(this: *mut Self) {
        (*this).epoch_milliseconds_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::epoch_milliseconds_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initepoch_nanoseconds_string(this: *mut Self) {
        (*this).epoch_nanoseconds_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::epoch_nanoseconds_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initequals_string(this: *mut Self) {
        (*this).equals_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::equals_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initera_year_string(this: *mut Self) {
        (*this).era_year_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::era_year_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initera_string(this: *mut Self) {
        (*this).era_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::era_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initerror_end_pos_symbol(this: *mut Self) {
        (*this).error_end_pos_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::error_end_pos_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initerror_message_symbol(this: *mut Self) {
        (*this).error_message_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::error_message_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initerror_script_symbol(this: *mut Self) {
        (*this).error_script_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::error_script_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initerror_stack_symbol(this: *mut Self) {
        (*this).error_stack_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::error_stack_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initerror_start_pos_symbol(this: *mut Self) {
        (*this).error_start_pos_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::error_start_pos_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initerror_string(this: *mut Self) {
        (*this).error_string_ =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::error_string_2::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initerror_to_string(this: *mut Self) {
        (*this).error_to_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::error_to_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initerrors_string(this: *mut Self) {
        (*this).errors_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::errors_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initeval_string(this: *mut Self) {
        (*this).eval_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::eval_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initexcept_zero_string(this: *mut Self) {
        (*this).except_zero_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::except_zero_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initexception_string(this: *mut Self) {
        (*this).exception_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::exception_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initexclamation_mark_string(this: *mut Self) {
        (*this).exclamation_mark_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::exclamation_mark_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initexec_string(this: *mut Self) {
        (*this).exec_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::exec_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initexpand_string(this: *mut Self) {
        (*this).expand_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::expand_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initexponent_integer_string(this: *mut Self) {
        (*this).exponent_integer_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::exponent_integer_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initexponent_minus_sign_string(this: *mut Self) {
        (*this).exponent_minus_sign_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::exponent_minus_sign_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initexponent_separator_string(this: *mut Self) {
        (*this).exponent_separator_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::exponent_separator_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initf_string(this: *mut Self) {
        (*this).f_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::f_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initfallback_string(this: *mut Self) {
        (*this).fallback_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::fallback_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initfalse_string(this: *mut Self) {
        (*this).false_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::false_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initfields_string(this: *mut Self) {
        (*this).fields_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::fields_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initfirst_day_of_week_string(this: *mut Self) {
        (*this).first_day_of_week_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::first_day_of_week_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initfirst_day_string(this: *mut Self) {
        (*this).first_day_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::first_day_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initfirst_string(this: *mut Self) {
        (*this).first_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::first_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initfive_string(this: *mut Self) {
        (*this).five_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::five_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initflags_string(this: *mut Self) {
        (*this).flags_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::flags_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initfloor_string(this: *mut Self) {
        (*this).floor_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::floor_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initformat_matcher_string(this: *mut Self) {
        (*this).format_matcher_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::format_matcher_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initformat_string(this: *mut Self) {
        (*this).format_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::format_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initfour_string(this: *mut Self) {
        (*this).four_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::four_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initfraction_string(this: *mut Self) {
        (*this).fraction_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::fraction_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initfractional_digits_string(this: *mut Self) {
        (*this).fractional_digits_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::fractional_digits_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initfractional_second_digits_string(this: *mut Self) {
        (*this).fractional_second_digits_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::fractional_second_digits_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn initfractional_second_string(this: *mut Self) {
        (*this).fractional_second_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::fractional_second_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initfrom_string(this: *mut Self) {
        (*this).from_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::from_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initfrozen_symbol(this: *mut Self) {
        (*this).frozen_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::frozen_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initfull_string(this: *mut Self) {
        (*this).full_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::full_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initfunction_native_code_string(this: *mut Self) {
        (*this).function_native_code_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::function_native_code_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initfunction_string(this: *mut Self) {
        (*this).function_string_ =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::function_string_2::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initfunction_to_string(this: *mut Self) {
        (*this).function_to_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::function_to_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initg_string(this: *mut Self) {
        (*this).g_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::g_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initget_offset_nanoseconds_for_string(this: *mut Self) {
        (*this).get_offset_nanoseconds_for_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::get_offset_nanoseconds_for_string::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn initget_own_property_descriptor_string(this: *mut Self) {
        (*this).get_own_property_descriptor_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::get_own_property_descriptor_string::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn initget_possible_instants_for_string(this: *mut Self) {
        (*this).get_possible_instants_for_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::get_possible_instants_for_string::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn initget_prototype_of_string(this: *mut Self) {
        (*this).get_prototype_of_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::get_prototype_of_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initget_time_zone_transition_string(this: *mut Self) {
        (*this).get_time_zone_transition_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::get_time_zone_transition_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn initget_space_string(this: *mut Self) {
        (*this).get_space_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::get_space_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initget_string(this: *mut Self) {
        (*this).get_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::get_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initglobal_this_string(this: *mut Self) {
        (*this).global_this_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::global_this_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initglobal_string(this: *mut Self) {
        (*this).global_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::global_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initgranularity_string(this: *mut Self) {
        (*this).granularity_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::granularity_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initgrapheme_string(this: *mut Self) {
        (*this).grapheme_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::grapheme_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initgreater_than_string(this: *mut Self) {
        (*this).greater_than_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::greater_than_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initgroup_string(this: *mut Self) {
        (*this).group_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::group_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initgroups_string(this: *mut Self) {
        (*this).groups_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::groups_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initgrowable_string(this: *mut Self) {
        (*this).growable_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::growable_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inith11_string(this: *mut Self) {
        (*this).h11_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::h11_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inith12_string(this: *mut Self) {
        (*this).h12_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::h12_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inith23_string(this: *mut Self) {
        (*this).h23_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::h23_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inith24_string(this: *mut Self) {
        (*this).h24_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::h24_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inith_string(this: *mut Self) {
        (*this).h_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::h_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inithalf_ceil_string(this: *mut Self) {
        (*this).half_ceil_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::half_ceil_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inithalf_even_string(this: *mut Self) {
        (*this).half_even_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::half_even_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inithalf_expand_string(this: *mut Self) {
        (*this).half_expand_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::half_expand_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inithalf_floor_string(this: *mut Self) {
        (*this).half_floor_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::half_floor_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inithalf_trunc_string(this: *mut Self) {
        (*this).half_trunc_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::half_trunc_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inithas_indices_string(this: *mut Self) {
        (*this).has_indices_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::has_indices_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inithas_instance_symbol(this: *mut Self) {
        (*this).has_instance_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::has_instance_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inithas_string(this: *mut Self) {
        (*this).has_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::has_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inithash_string(this: *mut Self) {
        (*this).hash_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::hash_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inithour12_string(this: *mut Self) {
        (*this).hour12_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::hour12_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inithour_cycle_string(this: *mut Self) {
        (*this).hour_cycle_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::hour_cycle_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inithour_cycles_string(this: *mut Self) {
        (*this).hour_cycles_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::hour_cycles_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inithour_string(this: *mut Self) {
        (*this).hour_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::hour_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inithours_display_string(this: *mut Self) {
        (*this).hours_display_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::hours_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inithours_in_day_string(this: *mut Self) {
        (*this).hours_in_day_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::hours_in_day_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inithours_string(this: *mut Self) {
        (*this).hours_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::hours_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initi_string(this: *mut Self) {
        (*this).i_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::i_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initid_string(this: *mut Self) {
        (*this).id_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::id_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initideo_string(this: *mut Self) {
        (*this).ideo_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::ideo_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initignore_case_string(this: *mut Self) {
        (*this).ignore_case_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ignore_case_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initignore_punctuation_string(this: *mut Self) {
        (*this).ignore_punctuation_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ignore_punctuation_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initillegal_access_string(this: *mut Self) {
        (*this).illegal_access_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::illegal_access_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initillegal_argument_string(this: *mut Self) {
        (*this).illegal_argument_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::illegal_argument_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initimmutable_string(this: *mut Self) {
        (*this).immutable_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::immutable_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initin_leap_year_string(this: *mut Self) {
        (*this).in_leap_year_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::in_leap_year_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initindex_string(this: *mut Self) {
        (*this).index_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::index_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initindices_string(this: *mut Self) {
        (*this).indices_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::indices_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initinfinity_string(this: *mut Self) {
        (*this).infinity_string_ =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::infinity_string_2::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initinput_string(this: *mut Self) {
        (*this).input_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::input_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initinstance_members_initializer_string(this: *mut Self) {
        (*this).instance_members_initializer_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::instance_members_initializer_string::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn initinteger_string(this: *mut Self) {
        (*this).integer_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::integer_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initinterpreter_trampoline_symbol(this: *mut Self) {
        (*this).interpreter_trampoline_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::interpreter_trampoline_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initintl_fallback_symbol(this: *mut Self) {
        (*this).intl_fallback_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::intl_fallback_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initis_extensible_string(this: *mut Self) {
        (*this).is_extensible_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::is_extensible_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initis_word_like_string(this: *mut Self) {
        (*this).is_word_like_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::is_word_like_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initis_concat_spreadable_symbol(this: *mut Self) {
        (*this).is_concat_spreadable_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::is_concat_spreadable_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initiso8601_string(this: *mut Self) {
        (*this).iso8601_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::iso8601_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initiso_day_string(this: *mut Self) {
        (*this).iso_day_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::iso_day_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initiso_hour_string(this: *mut Self) {
        (*this).iso_hour_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::iso_hour_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initiso_microsecond_string(this: *mut Self) {
        (*this).iso_microsecond_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::iso_microsecond_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initiso_millisecond_string(this: *mut Self) {
        (*this).iso_millisecond_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::iso_millisecond_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initiso_minute_string(this: *mut Self) {
        (*this).iso_minute_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::iso_minute_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initiso_month_string(this: *mut Self) {
        (*this).iso_month_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::iso_month_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initiso_nanosecond_string(this: *mut Self) {
        (*this).iso_nanosecond_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::iso_nanosecond_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initiso_second_string(this: *mut Self) {
        (*this).iso_second_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::iso_second_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initiso_year_string(this: *mut Self) {
        (*this).iso_year_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::iso_year_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inititerator_symbol(this: *mut Self) {
        (*this).iterator_symbol = OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<
            Symbol,
            SymbolRef,
        >(
            this,
            FactoryBase::<Factory>::iterator_symbol(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initj_string(this: *mut Self) {
        (*this).j_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::j_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initjs_memory_estimate_string(this: *mut Self) {
        (*this).js_memory_estimate_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::js_memory_estimate_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initjs_memory_range_string(this: *mut Self) {
        (*this).js_memory_range_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::js_memory_range_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initk_string(this: *mut Self) {
        (*this).k_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::k_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initkana_string(this: *mut Self) {
        (*this).kana_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::kana_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initkeys_string(this: *mut Self) {
        (*this).keys_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::keys_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initl_string(this: *mut Self) {
        (*this).l_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::l_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initlanguage_display_string(this: *mut Self) {
        (*this).language_display_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::language_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlanguage_string(this: *mut Self) {
        (*this).language_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::language_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlargest_unit_string(this: *mut Self) {
        (*this).largest_unit_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::largest_unit_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlast_index_string(this: *mut Self) {
        (*this).last_index_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::last_index_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlast_chunk_handling_string(this: *mut Self) {
        (*this).last_chunk_handling_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::last_chunk_handling_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_80_string(this: *mut Self) {
        (*this).latin1_80_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_80_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_81_string(this: *mut Self) {
        (*this).latin1_81_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_81_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_82_string(this: *mut Self) {
        (*this).latin1_82_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_82_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_83_string(this: *mut Self) {
        (*this).latin1_83_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_83_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_84_string(this: *mut Self) {
        (*this).latin1_84_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_84_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_85_string(this: *mut Self) {
        (*this).latin1_85_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_85_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_86_string(this: *mut Self) {
        (*this).latin1_86_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_86_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_87_string(this: *mut Self) {
        (*this).latin1_87_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_87_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_88_string(this: *mut Self) {
        (*this).latin1_88_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_88_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_89_string(this: *mut Self) {
        (*this).latin1_89_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_89_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_8a_string(this: *mut Self) {
        (*this).latin1_8a_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_8a_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_8b_string(this: *mut Self) {
        (*this).latin1_8b_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_8b_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_8c_string(this: *mut Self) {
        (*this).latin1_8c_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_8c_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_8d_string(this: *mut Self) {
        (*this).latin1_8d_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_8d_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_8e_string(this: *mut Self) {
        (*this).latin1_8e_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_8e_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_8f_string(this: *mut Self) {
        (*this).latin1_8f_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_8f_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_90_string(this: *mut Self) {
        (*this).latin1_90_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_90_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_91_string(this: *mut Self) {
        (*this).latin1_91_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_91_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_92_string(this: *mut Self) {
        (*this).latin1_92_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_92_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_93_string(this: *mut Self) {
        (*this).latin1_93_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_93_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_94_string(this: *mut Self) {
        (*this).latin1_94_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_94_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_95_string(this: *mut Self) {
        (*this).latin1_95_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_95_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_96_string(this: *mut Self) {
        (*this).latin1_96_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_96_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_97_string(this: *mut Self) {
        (*this).latin1_97_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_97_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_98_string(this: *mut Self) {
        (*this).latin1_98_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_98_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_99_string(this: *mut Self) {
        (*this).latin1_99_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_99_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_9a_string(this: *mut Self) {
        (*this).latin1_9a_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_9a_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_9b_string(this: *mut Self) {
        (*this).latin1_9b_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_9b_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_9c_string(this: *mut Self) {
        (*this).latin1_9c_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_9c_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_9d_string(this: *mut Self) {
        (*this).latin1_9d_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_9d_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_9e_string(this: *mut Self) {
        (*this).latin1_9e_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_9e_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_9f_string(this: *mut Self) {
        (*this).latin1_9f_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_9f_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_a0_string(this: *mut Self) {
        (*this).latin1_a0_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_a0_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_a1_string(this: *mut Self) {
        (*this).latin1_a1_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_a1_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_a2_string(this: *mut Self) {
        (*this).latin1_a2_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_a2_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_a3_string(this: *mut Self) {
        (*this).latin1_a3_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_a3_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_a4_string(this: *mut Self) {
        (*this).latin1_a4_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_a4_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_a5_string(this: *mut Self) {
        (*this).latin1_a5_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_a5_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_a6_string(this: *mut Self) {
        (*this).latin1_a6_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_a6_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_a7_string(this: *mut Self) {
        (*this).latin1_a7_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_a7_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_a8_string(this: *mut Self) {
        (*this).latin1_a8_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_a8_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_a9_string(this: *mut Self) {
        (*this).latin1_a9_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_a9_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_aa_string(this: *mut Self) {
        (*this).latin1_aa_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_aa_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_ab_string(this: *mut Self) {
        (*this).latin1_ab_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_ab_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_ac_string(this: *mut Self) {
        (*this).latin1_ac_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_ac_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_ad_string(this: *mut Self) {
        (*this).latin1_ad_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_ad_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_ae_string(this: *mut Self) {
        (*this).latin1_ae_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_ae_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_af_string(this: *mut Self) {
        (*this).latin1_af_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_af_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_b0_string(this: *mut Self) {
        (*this).latin1_b0_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_b0_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_b1_string(this: *mut Self) {
        (*this).latin1_b1_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_b1_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_b2_string(this: *mut Self) {
        (*this).latin1_b2_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_b2_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_b3_string(this: *mut Self) {
        (*this).latin1_b3_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_b3_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_b4_string(this: *mut Self) {
        (*this).latin1_b4_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_b4_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_b5_string(this: *mut Self) {
        (*this).latin1_b5_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_b5_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_b6_string(this: *mut Self) {
        (*this).latin1_b6_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_b6_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_b7_string(this: *mut Self) {
        (*this).latin1_b7_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_b7_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_b8_string(this: *mut Self) {
        (*this).latin1_b8_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_b8_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_b9_string(this: *mut Self) {
        (*this).latin1_b9_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_b9_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_ba_string(this: *mut Self) {
        (*this).latin1_ba_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_ba_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_bb_string(this: *mut Self) {
        (*this).latin1_bb_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_bb_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_bc_string(this: *mut Self) {
        (*this).latin1_bc_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_bc_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_bd_string(this: *mut Self) {
        (*this).latin1_bd_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_bd_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_be_string(this: *mut Self) {
        (*this).latin1_be_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_be_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_bf_string(this: *mut Self) {
        (*this).latin1_bf_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_bf_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_c0_string(this: *mut Self) {
        (*this).latin1_c0_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_c0_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_c1_string(this: *mut Self) {
        (*this).latin1_c1_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_c1_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_c2_string(this: *mut Self) {
        (*this).latin1_c2_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_c2_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_c3_string(this: *mut Self) {
        (*this).latin1_c3_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_c3_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_c4_string(this: *mut Self) {
        (*this).latin1_c4_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_c4_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_c5_string(this: *mut Self) {
        (*this).latin1_c5_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_c5_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_c6_string(this: *mut Self) {
        (*this).latin1_c6_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_c6_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_c7_string(this: *mut Self) {
        (*this).latin1_c7_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_c7_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_c8_string(this: *mut Self) {
        (*this).latin1_c8_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_c8_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_c9_string(this: *mut Self) {
        (*this).latin1_c9_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_c9_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_ca_string(this: *mut Self) {
        (*this).latin1_ca_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_ca_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_cb_string(this: *mut Self) {
        (*this).latin1_cb_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_cb_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_cc_string(this: *mut Self) {
        (*this).latin1_cc_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_cc_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_cd_string(this: *mut Self) {
        (*this).latin1_cd_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_cd_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_ce_string(this: *mut Self) {
        (*this).latin1_ce_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_ce_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_cf_string(this: *mut Self) {
        (*this).latin1_cf_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_cf_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_d0_string(this: *mut Self) {
        (*this).latin1_d0_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_d0_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_d1_string(this: *mut Self) {
        (*this).latin1_d1_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_d1_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_d2_string(this: *mut Self) {
        (*this).latin1_d2_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_d2_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_d3_string(this: *mut Self) {
        (*this).latin1_d3_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_d3_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_d4_string(this: *mut Self) {
        (*this).latin1_d4_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_d4_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_d5_string(this: *mut Self) {
        (*this).latin1_d5_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_d5_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_d6_string(this: *mut Self) {
        (*this).latin1_d6_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_d6_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_d7_string(this: *mut Self) {
        (*this).latin1_d7_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_d7_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_d8_string(this: *mut Self) {
        (*this).latin1_d8_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_d8_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_d9_string(this: *mut Self) {
        (*this).latin1_d9_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_d9_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_da_string(this: *mut Self) {
        (*this).latin1_da_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_da_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_db_string(this: *mut Self) {
        (*this).latin1_db_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_db_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_dc_string(this: *mut Self) {
        (*this).latin1_dc_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_dc_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_dd_string(this: *mut Self) {
        (*this).latin1_dd_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_dd_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_de_string(this: *mut Self) {
        (*this).latin1_de_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_de_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_df_string(this: *mut Self) {
        (*this).latin1_df_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_df_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_e0_string(this: *mut Self) {
        (*this).latin1_e0_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_e0_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_e1_string(this: *mut Self) {
        (*this).latin1_e1_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_e1_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_e2_string(this: *mut Self) {
        (*this).latin1_e2_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_e2_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_e3_string(this: *mut Self) {
        (*this).latin1_e3_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_e3_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_e4_string(this: *mut Self) {
        (*this).latin1_e4_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_e4_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_e5_string(this: *mut Self) {
        (*this).latin1_e5_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_e5_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_e6_string(this: *mut Self) {
        (*this).latin1_e6_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_e6_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_e7_string(this: *mut Self) {
        (*this).latin1_e7_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_e7_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_e8_string(this: *mut Self) {
        (*this).latin1_e8_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_e8_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_e9_string(this: *mut Self) {
        (*this).latin1_e9_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_e9_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_ea_string(this: *mut Self) {
        (*this).latin1_ea_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_ea_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_eb_string(this: *mut Self) {
        (*this).latin1_eb_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_eb_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_ec_string(this: *mut Self) {
        (*this).latin1_ec_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_ec_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_ed_string(this: *mut Self) {
        (*this).latin1_ed_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_ed_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_ee_string(this: *mut Self) {
        (*this).latin1_ee_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_ee_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_ef_string(this: *mut Self) {
        (*this).latin1_ef_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_ef_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_f0_string(this: *mut Self) {
        (*this).latin1_f0_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_f0_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_f1_string(this: *mut Self) {
        (*this).latin1_f1_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_f1_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_f2_string(this: *mut Self) {
        (*this).latin1_f2_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_f2_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_f3_string(this: *mut Self) {
        (*this).latin1_f3_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_f3_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_f4_string(this: *mut Self) {
        (*this).latin1_f4_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_f4_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_f5_string(this: *mut Self) {
        (*this).latin1_f5_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_f5_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_f6_string(this: *mut Self) {
        (*this).latin1_f6_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_f6_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_f7_string(this: *mut Self) {
        (*this).latin1_f7_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_f7_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_f8_string(this: *mut Self) {
        (*this).latin1_f8_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_f8_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_f9_string(this: *mut Self) {
        (*this).latin1_f9_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_f9_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_fa_string(this: *mut Self) {
        (*this).latin1_fa_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_fa_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_fb_string(this: *mut Self) {
        (*this).latin1_fb_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_fb_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_fc_string(this: *mut Self) {
        (*this).latin1_fc_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_fc_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_fd_string(this: *mut Self) {
        (*this).latin1_fd_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_fd_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_fe_string(this: *mut Self) {
        (*this).latin1_fe_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_fe_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlatin1_ff_string(this: *mut Self) {
        (*this).latin1_ff_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::latin1_ff_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlength_string(this: *mut Self) {
        (*this).length_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::length_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initless_precision_string(this: *mut Self) {
        (*this).less_precision_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::less_precision_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initless_than_string(this: *mut Self) {
        (*this).less_than_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::less_than_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlet_string(this: *mut Self) {
        (*this).let_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::let_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initletter_string(this: *mut Self) {
        (*this).letter_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::letter_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initline_string(this: *mut Self) {
        (*this).line_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::line_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initlinear_string(this: *mut Self) {
        (*this).linear_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::linear_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlist_string(this: *mut Self) {
        (*this).list_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::list_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initliteral_string(this: *mut Self) {
        (*this).literal_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::literal_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlocale_matcher_string(this: *mut Self) {
        (*this).locale_matcher_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::locale_matcher_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlocale_string(this: *mut Self) {
        (*this).locale_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::locale_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initlong_string(this: *mut Self) {
        (*this).long_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::long_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initloose_string(this: *mut Self) {
        (*this).loose_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::loose_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initlower_string(this: *mut Self) {
        (*this).lower_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::lower_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initltr_string(this: *mut Self) {
        (*this).ltr_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::ltr_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initm_string(this: *mut Self) {
        (*this).m_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::m_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initmatch_all_symbol(this: *mut Self) {
        (*this).match_all_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::match_all_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmatch_symbol(this: *mut Self) {
        (*this).match_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::match_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmax_byte_length_string(this: *mut Self) {
        (*this).max_byte_length_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::max_byte_length_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmaximum_fraction_digits_string(this: *mut Self) {
        (*this).maximum_fraction_digits_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::maximum_fraction_digits_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn initmaximum_significant_digits_string(this: *mut Self) {
        (*this).maximum_significant_digits_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::maximum_significant_digits_string::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn initmedium_string(this: *mut Self) {
        (*this).medium_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::medium_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmega_dom_symbol(this: *mut Self) {
        (*this).mega_dom_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::mega_dom_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmegamorphic_symbol(this: *mut Self) {
        (*this).megamorphic_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::megamorphic_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmerge_fields_string(this: *mut Self) {
        (*this).merge_fields_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::merge_fields_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmessage_string(this: *mut Self) {
        (*this).message_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::message_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmeta_string(this: *mut Self) {
        (*this).meta_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::meta_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initmicrosecond_string(this: *mut Self) {
        (*this).microsecond_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::microsecond_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmicroseconds_display_string(this: *mut Self) {
        (*this).microseconds_display_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::microseconds_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmicroseconds_string(this: *mut Self) {
        (*this).microseconds_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::microseconds_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmillisecond_string(this: *mut Self) {
        (*this).millisecond_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::millisecond_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmilliseconds_display_string(this: *mut Self) {
        (*this).milliseconds_display_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::milliseconds_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmilliseconds_string(this: *mut Self) {
        (*this).milliseconds_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::milliseconds_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmin2_string(this: *mut Self) {
        (*this).min2_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::min2_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initminimal_days_string(this: *mut Self) {
        (*this).minimal_days_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::minimal_days_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initminimum_fraction_digits_string(this: *mut Self) {
        (*this).minimum_fraction_digits_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::minimum_fraction_digits_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn initminimum_integer_digits_string(this: *mut Self) {
        (*this).minimum_integer_digits_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::minimum_integer_digits_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initminimum_significant_digits_string(this: *mut Self) {
        (*this).minimum_significant_digits_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::minimum_significant_digits_string::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn initminus_sign_string(this: *mut Self) {
        (*this).minus_sign_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::minus_sign_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initminus_0(this: *mut Self) {
        (*this).minus_0 = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::minus_0::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initminus_infinity_string(this: *mut Self) {
        (*this).minus_infinity_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::minus_infinity_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initminus_string(this: *mut Self) {
        (*this).minus_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::minus_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initminute_string(this: *mut Self) {
        (*this).minute_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::minute_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initminutes_display_string(this: *mut Self) {
        (*this).minutes_display_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::minutes_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initminutes_string(this: *mut Self) {
        (*this).minutes_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::minutes_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmonth_code_string(this: *mut Self) {
        (*this).month_code_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::month_code_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmonth_day_from_fields_string(this: *mut Self) {
        (*this).month_day_from_fields_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::month_day_from_fields_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmonth_string(this: *mut Self) {
        (*this).month_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::month_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initmonths_display_string(this: *mut Self) {
        (*this).months_display_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::months_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmonths_in_year_string(this: *mut Self) {
        (*this).months_in_year_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::months_in_year_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmonths_string(this: *mut Self) {
        (*this).months_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::months_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmore_precision_string(this: *mut Self) {
        (*this).more_precision_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::more_precision_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initmultiline_string(this: *mut Self) {
        (*this).multiline_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::multiline_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initn_string(this: *mut Self) {
        (*this).n_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::n_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initname_string(this: *mut Self) {
        (*this).name_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::name_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initnan_string(this: *mut Self) {
        (*this).nan_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::nan_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initnanosecond_string(this: *mut Self) {
        (*this).nanosecond_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::nanosecond_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnanoseconds_display_string(this: *mut Self) {
        (*this).nanoseconds_display_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::nanoseconds_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnanoseconds_string(this: *mut Self) {
        (*this).nanoseconds_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::nanoseconds_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnarrow_symbol_string(this: *mut Self) {
        (*this).narrow_symbol_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::narrow_symbol_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnarrow_string(this: *mut Self) {
        (*this).narrow_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::narrow_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnative_context_index_symbol(this: *mut Self) {
        (*this).native_context_index_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::native_context_index_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnative_string(this: *mut Self) {
        (*this).native_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::native_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnegative_string(this: *mut Self) {
        (*this).negative_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::negative_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnever_string(this: *mut Self) {
        (*this).never_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::never_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initnext_string(this: *mut Self) {
        (*this).next_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::next_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initnine_string(this: *mut Self) {
        (*this).nine_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::nine_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initnone_string(this: *mut Self) {
        (*this).none_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::none_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initnonextensible_symbol(this: *mut Self) {
        (*this).nonextensible_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::nonextensible_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnormal_string(this: *mut Self) {
        (*this).normal_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::normal_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnot_equal_string(this: *mut Self) {
        (*this).not_equal_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::not_equal_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnot_mapped_symbol(this: *mut Self) {
        (*this).not_mapped_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::not_mapped_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnotation_string(this: *mut Self) {
        (*this).notation_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::notation_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnull_string(this: *mut Self) {
        (*this).null_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::null_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initnull_to_string(this: *mut Self) {
        (*this).null_to_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::null_to_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnumber_string(this: *mut Self) {
        (*this).number_string_ =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::number_string_2::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnumber_to_string(this: *mut Self) {
        (*this).number_to_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::number_to_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnumbering_system_string(this: *mut Self) {
        (*this).numbering_system_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::numbering_system_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnumbering_systems_string(this: *mut Self) {
        (*this).numbering_systems_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::numbering_systems_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initnumeric_string(this: *mut Self) {
        (*this).numeric_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::numeric_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inito_string(this: *mut Self) {
        (*this).o_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::o_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initobject_string(this: *mut Self) {
        (*this).object_string_ =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::object_string_2::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initobject_to_string(this: *mut Self) {
        (*this).object_to_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::object_to_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initoffset_nanoseconds_string(this: *mut Self) {
        (*this).offset_nanoseconds_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::offset_nanoseconds_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initoffset_string(this: *mut Self) {
        (*this).offset_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::offset_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initok_string(this: *mut Self) {
        (*this).ok_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::ok_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initone_string(this: *mut Self) {
        (*this).one_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::one_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initopen_brace_string(this: *mut Self) {
        (*this).open_brace_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::open_brace_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initopen_bracket_string(this: *mut Self) {
        (*this).open_bracket_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::open_bracket_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initopen_parenthesis_string(this: *mut Self) {
        (*this).open_parenthesis_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::open_parenthesis_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initordinal_string(this: *mut Self) {
        (*this).ordinal_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::ordinal_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initother_string(this: *mut Self) {
        (*this).other_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::other_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initoverflow_string(this: *mut Self) {
        (*this).overflow_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::overflow_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initown_keys_string(this: *mut Self) {
        (*this).own_keys_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::own_keys_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initp_string(this: *mut Self) {
        (*this).p_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::p_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initpercent_sign_string(this: *mut Self) {
        (*this).percent_sign_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::percent_sign_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initpercent_sign_string_2(this: *mut Self) {
        (*this).percent_sign_string_ =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::percent_sign_string_2::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initpercent_string(this: *mut Self) {
        (*this).percent_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::percent_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initpipe_string(this: *mut Self) {
        (*this).pipe_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::pipe_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initplain_date_string(this: *mut Self) {
        (*this).plain_date_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::plain_date_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initplain_time_string(this: *mut Self) {
        (*this).plain_time_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::plain_time_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initplus_sign_string(this: *mut Self) {
        (*this).plus_sign_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::plus_sign_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initplus_string(this: *mut Self) {
        (*this).plus_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::plus_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initposition_string(this: *mut Self) {
        (*this).position_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::position_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initprevent_extensions_string(this: *mut Self) {
        (*this).prevent_extensions_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::prevent_extensions_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initprivate_constructor_string(this: *mut Self) {
        (*this).private_constructor_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::private_constructor_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initpromise_awaited_by_symbol(this: *mut Self) {
        (*this).promise_awaited_by_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::promise_awaited_by_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initpromise_debug_message_symbol(this: *mut Self) {
        (*this).promise_debug_message_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::promise_debug_message_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initpromise_forwarding_handler_symbol(this: *mut Self) {
        (*this).promise_forwarding_handler_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::promise_forwarding_handler_symbol::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn initpromise_handled_by_symbol(this: *mut Self) {
        (*this).promise_handled_by_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::promise_handled_by_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initpromise_string(this: *mut Self) {
        (*this).promise_string_ =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::promise_string_2::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initproto_string(this: *mut Self) {
        (*this).proto_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::proto_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initprototype_string(this: *mut Self) {
        (*this).prototype_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::prototype_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initproxy_string(this: *mut Self) {
        (*this).proxy_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::proxy_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initq_string(this: *mut Self) {
        (*this).q_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::q_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initquarter_string(this: *mut Self) {
        (*this).quarter_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::quarter_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initquery_colon_string(this: *mut Self) {
        (*this).query_colon_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::query_colon_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initquestion_mark_string(this: *mut Self) {
        (*this).question_mark_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::question_mark_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initr_string(this: *mut Self) {
        (*this).r_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::r_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initraw_json_string(this: *mut Self) {
        (*this).raw_json_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::raw_json_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initraw_string(this: *mut Self) {
        (*this).raw_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::raw_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initread_string(this: *mut Self) {
        (*this).read_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::read_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initregexp_result_regexp_input_symbol(this: *mut Self) {
        (*this).regexp_result_regexp_input_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::regexp_result_regexp_input_symbol::<Isolate>(Isolate::factory(Self::isolate(
                    this,
                ))
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn initregexp_result_regexp_last_index_symbol(this: *mut Self) {
        (*this).regexp_result_regexp_last_index_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::regexp_result_regexp_last_index_symbol::<Isolate>(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn initregexp_to_string(this: *mut Self) {
        (*this).regexp_to_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::regexp_to_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initregion_string(this: *mut Self) {
        (*this).region_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::region_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initreject_string(this: *mut Self) {
        (*this).reject_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::reject_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initrelated_year_string(this: *mut Self) {
        (*this).related_year_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::related_year_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initrelative_to_string(this: *mut Self) {
        (*this).relative_to_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::relative_to_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initreplace_symbol(this: *mut Self) {
        (*this).replace_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::replace_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initresizable_string(this: *mut Self) {
        (*this).resizable_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::resizable_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initresolve_string(this: *mut Self) {
        (*this).resolve_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::resolve_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initreturn_string(this: *mut Self) {
        (*this).return_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::return_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initrevoke_string(this: *mut Self) {
        (*this).revoke_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::revoke_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initrounding_increment_string(this: *mut Self) {
        (*this).rounding_increment_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::rounding_increment_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initrounding_mode_string(this: *mut Self) {
        (*this).rounding_mode_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::rounding_mode_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initrounding_priority_string(this: *mut Self) {
        (*this).rounding_priority_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::rounding_priority_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initrtl_string(this: *mut Self) {
        (*this).rtl_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::rtl_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inits_string(this: *mut Self) {
        (*this).s_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::s_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initscientific_string(this: *mut Self) {
        (*this).scientific_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::scientific_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initscript_string(this: *mut Self) {
        (*this).script_string_ =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::script_string_2::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initsealed_symbol(this: *mut Self) {
        (*this).sealed_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::sealed_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initsearch_symbol(this: *mut Self) {
        (*this).search_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::search_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initsecond_string(this: *mut Self) {
        (*this).second_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::second_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initseconds_display_string(this: *mut Self) {
        (*this).seconds_display_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::seconds_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initseconds_string(this: *mut Self) {
        (*this).seconds_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::seconds_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initsegment_string(this: *mut Self) {
        (*this).segment_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::segment_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initsemicolon_string(this: *mut Self) {
        (*this).semicolon_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::semicolon_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initsensitivity_string(this: *mut Self) {
        (*this).sensitivity_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::sensitivity_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initsentence_string(this: *mut Self) {
        (*this).sentence_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::sentence_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initsep_string(this: *mut Self) {
        (*this).sep_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::sep_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initset_prototype_of_string(this: *mut Self) {
        (*this).set_prototype_of_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::set_prototype_of_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initset_space_string(this: *mut Self) {
        (*this).set_space_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::set_space_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initset_string(this: *mut Self) {
        (*this).set_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::set_string_2(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initseven_string(this: *mut Self) {
        (*this).seven_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::seven_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initshared_string(this: *mut Self) {
        (*this).shared_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::shared_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initshort_string(this: *mut Self) {
        (*this).short_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::short_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initsign_display_string(this: *mut Self) {
        (*this).sign_display_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::sign_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initsign_string(this: *mut Self) {
        (*this).sign_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::sign_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initsingle_quote_string(this: *mut Self) {
        (*this).single_quote_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::single_quote_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initsix_string(this: *mut Self) {
        (*this).six_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::six_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initsize_string(this: *mut Self) {
        (*this).size_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::size_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initslash_string(this: *mut Self) {
        (*this).slash_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::slash_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initsmallest_unit_string(this: *mut Self) {
        (*this).smallest_unit_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::smallest_unit_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initsource_text_string(this: *mut Self) {
        (*this).source_text_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::source_text_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initsource_string(this: *mut Self) {
        (*this).source_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::source_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initspace_string(this: *mut Self) {
        (*this).space_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::space_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initspecies_symbol(this: *mut Self) {
        (*this).species_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::species_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initsplit_symbol(this: *mut Self) {
        (*this).split_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::split_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initstack_trace_limit_string(this: *mut Self) {
        (*this).stack_trace_limit_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::stack_trace_limit_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initstack_string(this: *mut Self) {
        (*this).stack_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::stack_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initstandard_string(this: *mut Self) {
        (*this).standard_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::standard_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initstart_range_string(this: *mut Self) {
        (*this).start_range_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::start_range_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initstatic_initializer_string(this: *mut Self) {
        (*this).static_initializer_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::static_initializer_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initsticky_string(this: *mut Self) {
        (*this).sticky_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::sticky_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initstrict_string(this: *mut Self) {
        (*this).strict_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::strict_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initstring_string(this: *mut Self) {
        (*this).string_string_ =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::string_string_2::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initstring_to_string(this: *mut Self) {
        (*this).string_to_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::string_to_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initstrip_if_integer_string(this: *mut Self) {
        (*this).strip_if_integer_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::strip_if_integer_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initstyle_string(this: *mut Self) {
        (*this).style_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::style_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initsuppressed_string(this: *mut Self) {
        (*this).suppressed_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::suppressed_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initsymbol_species_string(this: *mut Self) {
        (*this).symbol_species_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::symbol_species_string_2::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initsymbol_string(this: *mut Self) {
        (*this).symbol_string_ =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::symbol_string_2::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initt_string(this: *mut Self) {
        (*this).t_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::t_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inittarget_string(this: *mut Self) {
        (*this).target_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::target_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inittemplate_literal_function_literal_id_symbol(this: *mut Self) {
        (*this).template_literal_function_literal_id_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::template_literal_function_literal_id_symbol::<Isolate>(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>),
            ));
    }

    pub unsafe fn inittemplate_literal_slot_id_symbol(this: *mut Self) {
        (*this).template_literal_slot_id_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::template_literal_slot_id_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn initterm_string(this: *mut Self) {
        (*this).term_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::term_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inittext_info_string(this: *mut Self) {
        (*this).text_info_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::text_info_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initthen_string(this: *mut Self) {
        (*this).then_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::then_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initthis_string(this: *mut Self) {
        (*this).this_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::this_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initthree_string(this: *mut Self) {
        (*this).three_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::three_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initthrow_string(this: *mut Self) {
        (*this).throw_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::throw_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inittilde_string(this: *mut Self) {
        (*this).tilde_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::tilde_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inittime_style_string(this: *mut Self) {
        (*this).time_style_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::time_style_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inittime_zone_id_string(this: *mut Self) {
        (*this).time_zone_id_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::time_zone_id_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inittime_zone_name_string(this: *mut Self) {
        (*this).time_zone_name_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::time_zone_name_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inittime_zone_string(this: *mut Self) {
        (*this).time_zone_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::time_zone_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inittime_zones_string(this: *mut Self) {
        (*this).time_zones_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::time_zones_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inittimed_out_string(this: *mut Self) {
        (*this).timed_out_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::timed_out_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initto_json_string(this: *mut Self) {
        (*this).to_json_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::to_json_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initto_string_string(this: *mut Self) {
        (*this).to_string_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::to_string_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initto_primitive_symbol(this: *mut Self) {
        (*this).to_primitive_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::to_primitive_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initto_string_tag_symbol(this: *mut Self) {
        (*this).to_string_tag_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::to_string_tag_symbol(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inittotal_string(this: *mut Self) {
        (*this).total_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::total_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inittrailing_zero_display_string(this: *mut Self) {
        (*this).trailing_zero_display_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::trailing_zero_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inittrue_string(this: *mut Self) {
        (*this).true_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::true_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inittrunc_string(this: *mut Self) {
        (*this).trunc_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::trunc_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inittwo_digit_string(this: *mut Self) {
        (*this).two_digit_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::two_digit_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inittwo_string(this: *mut Self) {
        (*this).two_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::two_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inittype_string(this: *mut Self) {
        (*this).type_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::type_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initu_string(this: *mut Self) {
        (*this).u_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::u_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initundefined_string(this: *mut Self) {
        (*this).undefined_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::undefined_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initundefined_to_string(this: *mut Self) {
        (*this).undefined_to_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::undefined_to_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initunderscore_string(this: *mut Self) {
        (*this).underscore_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::underscore_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initunicode_sets_string(this: *mut Self) {
        (*this).unicode_sets_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::unicode_sets_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initunicode_string(this: *mut Self) {
        (*this).unicode_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::unicode_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inituninitialized_symbol(this: *mut Self) {
        (*this).uninitialized_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::uninitialized_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initunit_display_string(this: *mut Self) {
        (*this).unit_display_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::unit_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initunit_string(this: *mut Self) {
        (*this).unit_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::unit_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initunknown_string(this: *mut Self) {
        (*this).unknown_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::unknown_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initunscopables_symbol(this: *mut Self) {
        (*this).unscopables_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::unscopables_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initupper_string(this: *mut Self) {
        (*this).upper_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::upper_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initusage_string(this: *mut Self) {
        (*this).usage_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::usage_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inituse_grouping_string(this: *mut Self) {
        (*this).use_grouping_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::use_grouping_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initv_string(this: *mut Self) {
        (*this).v_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::v_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initvalue_of_string(this: *mut Self) {
        (*this).value_of_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::value_of_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initvalue_string(this: *mut Self) {
        (*this).value_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::value_string(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>),
        ));
    }

    pub unsafe fn initvariants_string(this: *mut Self) {
        (*this).variants_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::variants_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initw_string(this: *mut Self) {
        (*this).w_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::w_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initwasm_cross_instance_call_symbol(this: *mut Self) {
        (*this).wasm_cross_instance_call_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::wasm_cross_instance_call_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                ),
            ));
    }

    pub unsafe fn initwasm_debug_proxy_cache_symbol(this: *mut Self) {
        (*this).wasm_debug_proxy_cache_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::wasm_debug_proxy_cache_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initwasm_debug_proxy_names_symbol(this: *mut Self) {
        (*this).wasm_debug_proxy_names_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::wasm_debug_proxy_names_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initwasm_exception_tag_symbol(this: *mut Self) {
        (*this).wasm_exception_tag_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::wasm_exception_tag_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initwasm_exception_values_symbol(this: *mut Self) {
        (*this).wasm_exception_values_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::wasm_exception_values_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initwasm_uncatchable_symbol(this: *mut Self) {
        (*this).wasm_uncatchable_symbol =
            OptionalRef::<SymbolRef>::from_ref_symbol_ref(make_ref_assume_memory_fence_handle::<Symbol, SymbolRef>(
                this,
                FactoryBase::<Factory>::wasm_uncatchable_symbol::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initweek_info_string(this: *mut Self) {
        (*this).week_info_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::week_info_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initweek_of_year_string(this: *mut Self) {
        (*this).week_of_year_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::week_of_year_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initweek_string(this: *mut Self) {
        (*this).week_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::week_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initweekday_string(this: *mut Self) {
        (*this).weekday_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::weekday_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initweekend_string(this: *mut Self) {
        (*this).weekend_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::weekend_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initweeks_display_string(this: *mut Self) {
        (*this).weeks_display_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::weeks_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initweeks_string(this: *mut Self) {
        (*this).weeks_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::weeks_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initwith_string(this: *mut Self) {
        (*this).with_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::with_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initword_string(this: *mut Self) {
        (*this).word_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::word_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initwritable_string(this: *mut Self) {
        (*this).writable_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::writable_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initwritten_string(this: *mut Self) {
        (*this).written_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::written_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn initx_string(this: *mut Self) {
        (*this).x_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::x_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inity_string(this: *mut Self) {
        (*this).y_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::y_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inityear_month_from_fields_string(this: *mut Self) {
        (*this).year_month_from_fields_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::year_month_from_fields_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inityear_name_string(this: *mut Self) {
        (*this).year_name_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::year_name_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inityear_of_week_string(this: *mut Self) {
        (*this).year_of_week_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::year_of_week_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inityear_string(this: *mut Self) {
        (*this).year_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::year_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn inityears_display_string(this: *mut Self) {
        (*this).years_display_string =
            OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
                InternalizedString,
                InternalizedStringRef,
            >(
                this,
                FactoryBase::<Factory>::years_display_string::<Isolate>(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ));
    }

    pub unsafe fn inityears_string(this: *mut Self) {
        (*this).years_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::years_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initz_string(this: *mut Self) {
        (*this).z_string_ = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::z_string_2::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        ));
    }

    pub unsafe fn initzero_string(this: *mut Self) {
        (*this).zero_string = OptionalRef::<InternalizedStringRef>::from_ref_2(make_ref_assume_memory_fence_handle::<
            InternalizedString,
            InternalizedStringRef,
        >(
            this,
            FactoryBase::<Factory>::zero_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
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
    ///
    pub unsafe fn refine(
        this: *const Self,
        broker: *mut JSHeapBroker,
        inferred_maps: *const ZoneVector<MapRef>,
    ) -> *const Self {
        if ZoneVector::<MapRef>::empty(inferred_maps) {
            return Zone::make_element_access_feedback(
                JSHeapBroker::zone(broker),
                JSHeapBroker::zone(broker),
                &Self::keyed_mode(this),
                (*(this as *const ProcessedFeedback)).slot_kind(),
            );
        }
        let inferred = ZoneCompactSet::<MapRef>::with_first_map_ref(
            ZoneVector::<MapRef>::begin_const(inferred_maps),
            ZoneVector::<MapRef>::end_const(inferred_maps),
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
        check!(
            ZoneVector::<ZoneVector<MapRef>>::empty(&raw const (*this).transition_groups),
            c"transition_groups_.empty()"
        );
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
        for group in rt::each(
            ZoneVector::<ZoneVector<MapRef>>::begin_const(range),
            ZoneVector::<ZoneVector<MapRef>>::end_const(range),
        ) {
            let mut new_group = ZoneVector::<MapRef>::new(JSHeapBroker::zone(broker));
            let mut i: usize = 1;
            while i < ZoneVector::<MapRef>::size(group) {
                let source = *ZoneVector::<MapRef>::index_const(group, i);
                if ZoneCompactSet::<MapRef>::contains_handle(inferred_maps, source) {
                    ZoneVector::<MapRef>::push_back(&raw mut new_group, &raw const source);
                }
                i += 1;
            }
            let target = *ZoneVector::<MapRef>::front_const(group);
            let keep_target = always_keep_group_target
                || ZoneCompactSet::<MapRef>::contains_handle(inferred_maps, target)
                || ZoneVector::<MapRef>::size(&raw const new_group) > 1;
            if keep_target {
                ZoneVector::<MapRef>::push_back(&raw mut new_group, &raw const target);
                // The target must be at the front, the order of sources doesn't matter.
                swap_ref::<MapRef>(
                    ZoneVector::<MapRef>::index(&raw mut new_group, 0),
                    ZoneVector::<MapRef>::index(
                        &raw mut new_group,
                        ZoneVector::<MapRef>::size(&raw const new_group).wrapping_sub(1),
                    ),
                );
            }
            if !ZoneVector::<MapRef>::empty(&raw const new_group) {
                ZoneVector::<ZoneVector<MapRef>>::push_back_move_4(
                    &raw mut (*refined_feedback).transition_groups,
                    &raw mut new_group,
                );
            }
        }
        refined_feedback
    }
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self, slot_kind: FeedbackSlotKind);
}

impl InsufficientFeedback {
    pub unsafe fn construct(this: *mut Self, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::construct(this as *mut ProcessedFeedback, ProcessedFeedbackKind::Insufficient, slot_kind);
    }
}

impl Construct for InsufficientFeedback {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, slot_kind: FeedbackSlotKind) {
        InsufficientFeedback::construct(this, slot_kind)
    }
}

impl GlobalAccessFeedback {
    pub unsafe fn construct_with_cell(this: *mut Self, cell: PropertyCellRef, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::construct(this as *mut ProcessedFeedback, ProcessedFeedbackKind::GlobalAccess, slot_kind);
        (*this).cell_or_context = OptionalRef::<ObjectRef>::from_ref_property_cell_ref(cell);
        (*this).index_and_immutable = 0;
    }

    /// Megamorphic
    pub unsafe fn construct(this: *mut Self, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::construct(this as *mut ProcessedFeedback, ProcessedFeedbackKind::GlobalAccess, slot_kind);
        (*this).cell_or_context = OptionalRef::<ObjectRef>::new();
        (*this).index_and_immutable = 0;
    }
}

impl Construct for GlobalAccessFeedback {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, slot_kind: FeedbackSlotKind) {
        GlobalAccessFeedback::construct(this, slot_kind)
    }
}

impl GlobalAccessFeedback {
    pub unsafe fn construct_with_script_context(
        this: *mut Self,
        script_context: ContextRef,
        slot_index: i32,
        immutable: bool,
        slot_kind: FeedbackSlotKind,
    ) {
        ProcessedFeedback::construct(this as *mut ProcessedFeedback, ProcessedFeedbackKind::GlobalAccess, slot_kind);
        (*this).cell_or_context = OptionalRef::<ObjectRef>::from_ref_context_ref(script_context);
        (*this).index_and_immutable =
            (BitFieldU32_12::encode_u32::<{ BitFieldU32_12::MAX }, { BIT_FIELD_SHIFT_12 }>(slot_index as u32)
                | BitFieldBool30::encode_bool::<{ BIT_FIELD_SHIFT_30 }>(immutable)) as i32;
    }

    pub unsafe fn is_megamorphic(this: *const Self) -> bool { !(*this).cell_or_context.has_value() }

    pub unsafe fn is_property_cell(this: *const Self) -> bool {
        (*this).cell_or_context.has_value()
            && ObjectRef::is_property_cell(ArrowOperatorHelper::<ObjectRef>::arrow(
                &mut (*this).cell_or_context.arrow_object_ref(),
            ))
    }

    pub unsafe fn is_script_context_slot(this: *const Self) -> bool {
        (*this).cell_or_context.has_value()
            && ObjectRef::is_context(ArrowOperatorHelper::<ObjectRef>::arrow(
                &mut (*this).cell_or_context.arrow_object_ref(),
            ))
    }

    pub unsafe fn property_cell(this: *const Self) -> PropertyCellRef {
        check!(Self::is_property_cell(this), c"IsPropertyCell()");
        ObjectRef::as_property_cell(ArrowOperatorHelper::<ObjectRef>::arrow(
            &mut (*this).cell_or_context.arrow_object_ref(),
        ))
    }

    pub unsafe fn script_context(this: *const Self) -> ContextRef {
        check!(Self::is_script_context_slot(this), c"IsScriptContextSlot()");
        ObjectRef::as_context(ArrowOperatorHelper::<ObjectRef>::arrow(&mut (*this).cell_or_context.arrow_object_ref()))
    }

    pub unsafe fn slot_index(this: *const Self) -> i32 {
        BitFieldU32_12::decode_u32_3::<{ BitFieldU32_12::MASK_U32 }, { BIT_FIELD_SHIFT_12 }>(
            (*this).index_and_immutable as u32,
        ) as i32
    }

    pub unsafe fn immutable(this: *const Self) -> bool {
        BitFieldBool30::decode::<{ BitFieldBool30::MASK_BOOL }>((*this).index_and_immutable as u32)
    }

    pub unsafe fn get_constant_hint(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        if Self::is_property_cell(this) {
            let cell_cached = PropertyCellRef::cache(&Self::property_cell(this), broker);
            // Can't fail on the main thread.
            rt::check!(cell_cached, v8_fatal, c"cell_cached");
            OptionalRef::<ObjectRef>::from_ref_object_ref(PropertyCellRef::value(&Self::property_cell(this), broker))
        } else if Self::is_script_context_slot(this) && Self::immutable(this) {
            ContextRef::get(&Self::script_context(this), broker, Self::slot_index(this))
        } else {
            OptionalRef::<ObjectRef>::from_nullopt_t(NULLOPT)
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
        (*this).transition_groups = ZoneVector::<ZoneVector<MapRef>>::new(zone);
    }

    pub unsafe fn has_only_string_maps(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let range = Self::transition_groups(this);
        for group in rt::each(
            ZoneVector::<ZoneVector<MapRef>>::begin_const(range),
            ZoneVector::<ZoneVector<MapRef>>::end_const(range),
        ) {
            for map in rt::values(ZoneVector::<MapRef>::begin_const(group), ZoneVector::<MapRef>::end_const(group)) {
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
            &ZoneVector::<OptionalRef<ObjectRef>>::new(JSHeapBroker::zone(broker)),
            slot_kind,
            has_deprecated_map_without_migration_target,
        );
    }

    pub unsafe fn construct_with_handlers(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        mut name: NameRef,
        maps: *const ZoneVector<MapRef>,
        handlers: *const ZoneVector<OptionalRef<ObjectRef>>,
        slot_kind: FeedbackSlotKind,
        has_deprecated_map_without_migration_target: bool,
    ) {
        ProcessedFeedback::construct(this as *mut ProcessedFeedback, ProcessedFeedbackKind::NamedAccess, slot_kind);
        (*this).name = NameRef::unpack_if_thin(&raw mut name, broker);
        ZoneVector::<MapRef>::construct_copy(&raw mut (*this).maps, maps);
        ZoneVector::<OptionalRef<ObjectRef>>::construct_copy(&raw mut (*this).handlers, handlers);
        (*this).has_deprecated_map_without_migration_target = has_deprecated_map_without_migration_target;
    }
}

impl JSHeapBroker {
    pub unsafe fn set_feedback(this: *mut Self, source: *const FeedbackSource, feedback: *const ProcessedFeedback) {
        check!((*source).is_valid(), c"source.IsValid()");
        let insertion = UnorderedMapProcessedFeedback::insert(
            &raw mut (*this).feedback.base,
            &mut pair::<FeedbackSource, *const ProcessedFeedback>::with_u1(*source, feedback),
        );
        check!(insertion.second, c"insertion.second");
    }

    pub unsafe fn has_feedback(this: *const Self, source: *const FeedbackSource) -> bool {
        !eq_hash_const_iterator::<FeedbackSource, *const ProcessedFeedback>(
            UnorderedMapProcessedFeedback::find_const(&raw const (*this).feedback.base, source),
            UnorderedMapProcessedFeedback::end_const(&raw const (*this).feedback.base),
        )
    }

    pub unsafe fn get_feedback(this: *const Self, source: *const FeedbackSource) -> *const ProcessedFeedback {
        let it = UnorderedMapProcessedFeedback::find_const(&raw const (*this).feedback.base, source);
        let _cmp = cmp_ne_impl_hash_value_type::<FeedbackSource, *const ProcessedFeedback>(
            it,
            UnorderedMapProcessedFeedback::end_const(&raw const (*this).feedback.base),
        );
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
        static_name: OptionalRef<NameRef>,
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
        let mut handlers = ZoneVector::<OptionalRef<ObjectRef>>::new(Self::zone(this));
        let mut has_deprecated_map_without_migration_target = false;
        FeedbackNexus::iterate_maps_with_uncleared_handler(
            nexus,
            ReadFeedbackForPropertyAccessClosure {
                this_: this,
                maps: &raw mut maps,
                handlers: &raw mut handlers,
                has_deprecated_map_without_migration_target: &raw mut has_deprecated_map_without_migration_target,
            },
        );
        let name: OptionalRef<NameRef> =
            if static_name.has_value() { static_name } else { Self::get_name_feedback(this, nexus) };
        if matches!(FeedbackNexus::ic_state(nexus), InlineCacheState::MEGADOM) {
            let maybe_handler = FeedbackNexus::extract_mega_dom_handler(nexus);
            if maybe_handler.is_null() {
                return Self::new_insufficient_feedback(this, kind);
            }
            let mut handler = DirectHandle::<MegaDomHandler>::from_handle(cast::<
                Handle<Object>,
                Handle<MegaDomHandler>,
                MegaDomHandler,
                Object,
            >(maybe_handler.object()));
            if MegaDomHandler::accessor(handler.arrow().arrow().arrow(), ACQUIRE_LOAD).base.is_cleared() {
                return Self::new_insufficient_feedback(this, kind);
            }
            let info = make_ref_assume_memory_fence::<
                Tagged<FunctionTemplateInfo>,
                FunctionTemplateInfoRef,
                FunctionTemplateInfo,
            >(
                this,
                cast::<TaggedHeapObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, HeapObject>(
                    MegaDomHandler::accessor(handler.arrow().arrow().arrow(), ACQUIRE_LOAD).base.get_heap_object(),
                ),
            );
            return Zone::make_mega_dom_property_access_feedback(Self::zone(this), info, kind)
                as *const ProcessedFeedback;
        }
        if allow_homomorphic && matches!(FeedbackNexus::ic_state(nexus), InlineCacheState::HOMOMORPHIC) {
            let mut handler = TaggedSmi::new();
            if !try_cast_tagged_smi::<UnionHeapObject>(FeedbackNexus::get_feedback_extra(nexus), &raw mut handler) {
                return Self::new_insufficient_feedback(this, kind);
            }
            let mut feedback_object = TaggedHeapObject::new();
            if !FeedbackNexus::get_feedback(nexus).base.get_heap_object_if_strong::<{
                TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK
            }>(&raw mut feedback_object)
            {
                return Self::new_insufficient_feedback(this, kind);
            }
            let homomorphic_array = make_ref_assume_memory_fence::<
                Tagged<WeakHomomorphicFixedArray>,
                WeakHomomorphicFixedArrayRef,
                WeakHomomorphicFixedArray,
            >(
                this,
                cast::<TaggedHeapObject, Tagged<WeakHomomorphicFixedArray>, WeakHomomorphicFixedArray, HeapObject>(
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
        if ZoneVector::<MapRef>::empty(&raw const maps)
            && !matches!(FeedbackNexus::ic_state(nexus), InlineCacheState::MEGAMORPHIC)
            && !matches!(FeedbackNexus::ic_state(nexus), InlineCacheState::HOMOMORPHIC)
        {
            return Self::new_insufficient_feedback(this, kind);
        }
        if name.has_value() {
            // We rely on this invariant in JSGenericLowering.
            if matches!(mode, AccessMode::Load)
                && ZoneVector::<MapRef>::size(&raw const maps) == 1
                && MapRef::instance_type(ZoneVector::<MapRef>::index(&raw mut maps, 0)) == instance_types::JS_PROXY_TYPE
                && (*ZoneVector::<OptionalRef<ObjectRef>>::index(&raw mut handlers, 0)).has_value()
                && ObjectRef::is_data_handler(
                    &(*ZoneVector::<OptionalRef<ObjectRef>>::index(&raw mut handlers, 0)).value_object_ref(),
                )
            {
                let data_handler = ObjectRef::as_data_handler(
                    &(*ZoneVector::<OptionalRef<ObjectRef>>::index(&raw mut handlers, 0)).value_object_ref(),
                );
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
                            let count = ObjectRef::as_smi(&count_obj.value_object_ref());
                            let invocation_count = FeedbackVector::invocation_count_with_relaxed_load_tag(
                                FeedbackNexus::vector(nexus).arrow(),
                                RELAXED_LOAD,
                            );
                            let frequency = count as f32 / invocation_count.max(1) as f32;
                            let object = Self::zone(this);
                            let mut t = name.arrow();
                            let a = NameRef::unpack_if_thin(ArrowOperatorHelper::<NameRef>::arrow(&raw mut t), this);
                            let p = ZoneVector::<MapRef>::index(&raw mut maps, 0);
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
            && !ZoneVector::<MapRef>::empty(&raw const maps)
        {
            Self::process_feedback_maps_for_element_access(
                this,
                &raw mut maps,
                &KeyedAccessMode::from_nexus(nexus),
                kind,
            ) as *const ProcessedFeedback
        } else if FeedbackNexus::is_one_map_many_names(nexus) && ZoneVector::<MapRef>::size(&raw const maps) == 1 {
            Self::process_feedback_maps_for_keyed_property_access(
                this,
                &raw mut maps,
                &KeyedAccessMode::from_nexus(nexus),
                kind,
            ) as *const ProcessedFeedback
        } else {
            // No actionable feedback.
            // TODO(neis): Using ElementAccessFeedback here is kind of an abuse.
            Zone::make_element_access_feedback(
                Self::zone(this),
                Self::zone(this),
                &KeyedAccessMode::from_nexus(nexus),
                kind,
            ) as *const ProcessedFeedback
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadFeedbackForPropertyAccessClosure {
    pub this_: *mut JSHeapBroker,
    pub maps: *mut ZoneVector<MapRef>,
    pub handlers: *mut ZoneVector<OptionalRef<ObjectRef>>,
    pub has_deprecated_map_without_migration_target: *mut bool,
}

impl ReadFeedbackForPropertyAccessClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, map_handle: DirectHandle<Map>, handler_obj: MaybeObjectDirectHandle) {
        let maybe_map_ref = try_make_ref::<Map, MapRef>((*this).this_, map_handle.deref(), FlagsFooEnum::new());
        if !maybe_map_ref.has_value() {
            return;
        }
        let mut map = maybe_map_ref.value();
        // May change concurrently at any time - must be guarded by a
        // dependency if non-deprecation is important.
        if MapRef::is_deprecated(&raw const map) {
            // TODO(ishell): support fast map updating if we enable it.
            check!(!FlagValues::FAST_MAP_UPDATE.to_bool(), c"!v8_flags.fast_map_update");
            let mut maybe_map = MapUpdater::try_update_no_lock(
                JSHeapBroker::isolate((*this).this_),
                MapRef::object(&raw const map).deref(),
                ConcurrencyMode::Concurrent,
            );
            if maybe_map.base.base.base.base.base.has_value() {
                let maybe_updated_ref = try_make_ref::<Map, MapRef>(
                    (*this).this_,
                    *optional::<Tagged<Map>>::value_mut(&raw mut maybe_map),
                    FlagsFooEnum::new(),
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
                *(*this).has_deprecated_map_without_migration_target = true;
            }
        }
        if MapRef::is_abandoned_prototype_map(&raw const map) {
            return;
        }
        ZoneVector::<MapRef>::push_back((*this).maps, &raw const map);
        let mut handler = OptionalRef::<ObjectRef>::new();
        if !handler_obj.is_null() {
            handler = try_make_ref_object((*this).this_, handler_obj.object().deref_object(), FlagsFooEnum::new());
        }
        ZoneVector::<OptionalRef<ObjectRef>>::push_back((*this).handlers, &raw const handler);
    }
}

impl JSHeapBroker {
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
        if FeedbackNexus::is_uninitialized(nexus) {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        if !matches!(FeedbackNexus::ic_state(nexus), InlineCacheState::MONOMORPHIC)
            || FeedbackNexus::get_feedback(nexus).base.is_cleared()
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
            let script_context_index =
                BitFieldU32_0_12::decode_u32_3::<{ BitFieldU32_0_12::MASK_U32 }, { BIT_FIELD_SHIFT_0 }>(number as u32);
            let context_slot_index =
                BitFieldU32_12::decode_u32_3::<{ BitFieldU32_12::MASK_U32 }, { BIT_FIELD_SHIFT_12 }>(number as u32)
                    as i32;
            let context = make_ref_assume_memory_fence::<Tagged<Context>, ContextRef, Context>(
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
                    !ObjectRef::is_tdz_hole(ArrowOperatorHelper::<ObjectRef>::arrow(&mut contents.arrow_object_ref())),
                    c"!contents->IsTdzHole()"
                );
            }
            // Lexical script-context const slots can be mutated via the debugger.
            let immutable = BitFieldBool30::decode::<{ BitFieldBool30::MASK_BOOL }>(number as u32)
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
            make_ref_assume_memory_fence_handle::<PropertyCell, PropertyCellRef>(
                this,
                cast::<Handle<Object>, Handle<PropertyCell>, PropertyCell, Object>(feedback_value),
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
        Zone::make_feedback_slot_kind_2::<BinaryOperationHint, BinaryOperationFeedback>(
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
        Zone::make_feedback_slot_kind_2::<TypeOfFeedbackResult, TypeOfOpFeedback>(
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
        Zone::make_feedback_slot_kind_2::<CompareOperationHint, CompareOperationFeedback>(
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
        Zone::make_feedback_slot_kind_2::<ForInHint, ForInFeedback>(Self::zone(this), hint, FeedbackNexus::kind(nexus))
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
        let mut optional_constructor = OptionalRef::<JSObjectRef>::new();
        let maybe_constructor = FeedbackNexus::get_constructor_feedback(nexus);
        let mut constructor = DirectHandle::<JSObject>::new();
        if maybe_constructor.to_handle(&raw mut constructor) {
            // Written by generated code so this needs TryMakeRef.
            optional_constructor =
                try_make_ref::<JSObject, JSObjectRef>(this, constructor.deref(), FlagsFooEnum::new());
        }
        Zone::make_feedback_slot_kind_2::<OptionalRef<JSObjectRef>, InstanceOfFeedback>(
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
        Zone::make_feedback_slot_kind_2::<SpeculationMode, JumpLoopFeedback>(
            Self::zone(this),
            mode,
            FeedbackNexus::kind(nexus),
        ) as *const ProcessedFeedback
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
        if !FeedbackNexus::get_feedback(nexus).base.get_heap_object_with_result(&raw mut object) {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        // Written by generated code so this needs TryMakeRef.
        let site = try_make_ref::<AllocationSite, AllocationSiteRef>(
            this,
            cast::<TaggedHeapObject, Tagged<AllocationSite>, AllocationSite, HeapObject>(object),
            FlagsFooEnum::new(),
        );
        if !site.has_value() {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        Zone::make_feedback_slot_kind_2::<AllocationSiteRef, LiteralFeedback>(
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
        if !FeedbackNexus::get_feedback(nexus).base.get_heap_object_with_result(&raw mut object) {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        let boilerplate = make_ref_assume_memory_fence::<
            Tagged<RegExpBoilerplateDescription>,
            RegExpBoilerplateDescriptionRef,
            RegExpBoilerplateDescription,
        >(
            this,
            cast::<TaggedHeapObject, Tagged<RegExpBoilerplateDescription>, RegExpBoilerplateDescription, HeapObject>(
                object,
            ),
        );
        Zone::make_feedback_slot_kind_2::<RegExpBoilerplateDescriptionRef, RegExpLiteralFeedback>(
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
        if !FeedbackNexus::get_feedback(nexus).base.get_heap_object_with_result(&raw mut object) {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        // Written by generated code so this needs TryMakeRef.
        let array = try_make_ref::<JSArray, JSArrayRef>(
            this,
            cast::<TaggedHeapObject, Tagged<JSArray>, JSArray, HeapObject>(object),
            FlagsFooEnum::new(),
        );
        if !array.has_value() {
            return Self::new_insufficient_feedback(this, FeedbackNexus::kind(nexus));
        }
        Zone::make_feedback_slot_kind_2::<JSArrayRef, TemplateObjectFeedback>(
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
        let mut target_ref = OptionalRef::<HeapObjectRef>::new();
        let maybe_target = FeedbackNexus::get_feedback(nexus);
        let mut target_object = TaggedHeapObject::new();
        // Eval mutates the context on the function, so block specializing for
        // these functions to avoid accidentally inlining the context as a
        // constant.
        if maybe_target.base.get_heap_object_with_result(&raw mut target_object)
            && (!is_js_function_heap_object(target_object)
                || SharedFunctionInfo::function_literal_id(
                    JSFunction::shared(
                        cast::<TaggedHeapObject, Tagged<JSFunction>, JSFunction, HeapObject>(target_object).arrow(),
                    )
                    .arrow(),
                    RELAXED_LOAD,
                ) != 0)
        {
            target_ref = try_make_ref_heap_object(this, target_object, FlagsFooEnum::new());
        }
        let frequency = FeedbackNexus::compute_call_frequency(nexus);
        let mode = FeedbackNexus::get_speculation_mode(nexus);
        let mut content = CallFeedbackContent::Target;
        if target_ref.has_value()
            && MapRef::is_callable(&HeapObjectRef::map(
                ArrowOperatorHelper::<HeapObjectRef>::arrow(&mut target_ref.arrow()),
                this,
            ))
        {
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
        static_name: OptionalRef<NameRef>,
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
                    OptionalRef::<HeapObjectRef>::from_ref_heap_object_ref(ObjectRef::as_heap_object(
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
        let result = Zone::make_element_access_feedback(Self::zone(this), Self::zone(this), keyed_mode, slot_kind);
        ElementAccessFeedback::add_group(
            result,
            &mut ZoneVector::<MapRef>::with_size_and_def(1, *ZoneVector::<MapRef>::index(maps, 0), Self::zone(this)),
        );
        result
    }

    pub unsafe fn process_feedback_maps_for_element_access(
        this: *mut Self,
        maps: *mut ZoneVector<MapRef>,
        keyed_mode: *const KeyedAccessMode,
        slot_kind: FeedbackSlotKind,
    ) -> *const ElementAccessFeedback {
        // Collect possible transition targets.
        rt::object!(DirectHandleSmallVector<Map, 4>, possible_transition_targets = DirectHandleSmallVector::<Map, 4>::construct::<Isolate>(Self::isolate(this)));
        DirectHandleSmallVector::<Map, 4>::reserve(possible_transition_targets, ZoneVector::<MapRef>::size(maps));
        for map in rt::each(ZoneVector::<MapRef>::begin(maps), ZoneVector::<MapRef>::end(maps)) {
            if MapRef::can_inline_element_access(map)
                && is_fast_elements_kind(MapRef::elements_kind(map))
                && get_initial_fast_elements_kind() != MapRef::elements_kind(map)
            {
                DirectHandleSmallVector::<Map, 4>::push_back(
                    possible_transition_targets,
                    DirectHandle::<Map>::from_handle(MapRef::object(map)),
                );
            }
        }
        rt::object!(transition_groups = ZoneMapMapRefZoneVector::construct(Self::zone(this)));
        // Separate the actual receiver maps and the possible transition sources.
        for map in rt::values(ZoneVector::<MapRef>::begin(maps), ZoneVector::<MapRef>::end(maps)) {
            let mut transition_target = <Tagged<Map>>::new();
            // Don't generate elements kind transitions from stable maps.
            if !MapRef::is_stable(&raw const map) {
                // The lock is needed for unused_property_fields (called deep inside
                // find_elements_kind_transitioned_map).
                rt::object!(mumd_scope = MapUpdaterGuardIfNeeded::construct(this));
                transition_target = Map::find_elements_kind_transitioned_map(
                    MapRef::object(&raw const map).arrow().arrow(),
                    Self::isolate(this),
                    <span<DirectHandle<Map>>>::from_r_ref::<DirectHandleSmallVector<Map, 4>>(
                        possible_transition_targets,
                    ),
                    ConcurrencyMode::Concurrent,
                );
            }
            if transition_target.base.is_null() {
                let mut group = ZoneVector::<MapRef>::with_size_and_def(1, map, Self::zone(this));
                {
                    rt::local!(PairMapRefConst, t = PairMapRefConst::construct_with_u1_ref_2::<0>(map, &raw mut group));
                    MapMapRefZoneVector::insert_pair_2::<(), ()>(transition_groups as *mut MapMapRefZoneVector, t);
                }
            } else {
                let target = make_ref_assume_memory_fence::<Tagged<Map>, MapRef, Map>(this, transition_target);
                let mut new_group = ZoneVector::<MapRef>::with_size_and_def(1, target, Self::zone(this));
                let actual_group: *mut ZoneVector<MapRef> = {
                    rt::local!(
                        PairMapRefConst,
                        t = PairMapRefConst::construct_with_u1_ref_2::<0>(target, &raw mut new_group)
                    );
                    &raw mut (*__map_iterator::<TreeIteratorMapRefZoneVector>::arrow(
                        &MapMapRefZoneVector::insert_pair_2::<(), ()>(transition_groups as *mut MapMapRefZoneVector, t)
                            .first,
                    ))
                    .second
                };
                ZoneVector::<MapRef>::push_back(actual_group, &raw const map);
            }
        }
        let result = Zone::make_element_access_feedback(Self::zone(this), Self::zone(this), keyed_mode, slot_kind);
        let mut begin = MapMapRefZoneVector::begin(transition_groups as *mut MapMapRefZoneVector);
        let end = MapMapRefZoneVector::end(transition_groups as *mut MapMapRefZoneVector);
        while ne::<MapRef, ZoneVector<MapRef>, __tree_node<ValueTypeMapRefZoneVector, PairMapRefConst>>(begin, end) {
            let entry = __map_iterator::<TreeIteratorMapRefZoneVector>::deref(&raw const begin);
            ElementAccessFeedback::add_group(result, &raw mut (*entry).second);
            __map_iterator::<TreeIteratorMapRefZoneVector>::inc(&raw mut begin);
        }
        check!(
            !ZoneVector::<ZoneVector<MapRef>>::empty(ElementAccessFeedback::transition_groups(result)),
            c"!result->transition_groups().empty()"
        );
        result
    }
}

impl ElementAccessFeedback {
    pub unsafe fn add_group(this: *mut Self, group: *mut ZoneVector<MapRef>) {
        check!(!ZoneVector::<MapRef>::empty(group), c"!group.empty()");
        ZoneVector::<ZoneVector<MapRef>>::push_back_move_4(&raw mut (*this).transition_groups, group);
    }
}

impl JSHeapBroker {
    pub unsafe fn get_name_feedback(this: *mut Self, nexus: *const FeedbackNexus) -> OptionalRef<NameRef> {
        let raw_name = FeedbackNexus::get_name(nexus);
        if raw_name.base.is_null() {
            return OptionalRef::from_nullopt_t(NULLOPT);
        }
        OptionalRef::<NameRef>::from_ref_name_ref(make_ref_assume_memory_fence::<Tagged<Name>, NameRef, Name>(
            this, raw_name,
        ))
    }

    pub unsafe fn get_property_access_info(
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
            if MapRef::is_dictionary_map(&raw const map) && matches!(access_mode, AccessMode::Load) {
                handler
            } else {
                OptionalRef::<ObjectRef>::from_nullopt_t(NULLOPT)
            };
        let mut target = PropertyAccessTarget { map, name, mode: access_mode, handler: cache_handler };
        let it = UnorderedMapPropertyAccessInfo::find(&raw mut (*this).property_access_infos.base, &raw const target);
        if !unordered_map::eq::<PropertyAccessTarget, PropertyAccessInfo>(
            it,
            UnorderedMapPropertyAccessInfo::end(&raw mut (*this).property_access_infos.base),
        ) {
            PropertyAccessInfo::construct_copy(ret, &raw const (*it.arrow()).second);
            return;
        }
        rt::local!(factory = AccessInfoFactory::construct(this, Self::zone(this)));
        AccessInfoFactory::compute_property_access_info(ret, factory, map, name, access_mode, handler);
        if Self::tracing_enabled(this) && (*V8_FLAGS.p()).trace_heap_broker_verbose.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, basic_string<i8>);
                StdoutStream::construct(t.p());
                shl_2::<StdoutStream, i8, CharTraitsI8>(
                    shl_map_ref(
                        shl::<StdoutStream, 9>(
                            shl_name_ref(
                                shl::<StdoutStream, 14>(
                                    shl_4::<StdoutStream, AccessMode>(
                                        shl::<StdoutStream, 32>(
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
                t = pair::<PropertyAccessTarget, PropertyAccessInfo>::construct_with_u1_property_access_info(
                    &raw mut target,
                    ret
                )
            );
            UnorderedMapPropertyAccessInfo::insert(&raw mut (*this).property_access_infos.base, t);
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
