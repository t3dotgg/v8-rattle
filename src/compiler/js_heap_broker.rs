// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-heap-broker-inl.h, src/compiler/js-heap-broker.cc, src/compiler/js-heap-broker.h

use crate::instance_types;
use crate::lib::unordered_map;
use crate::lib::map::{MapMapRefZoneVector, ne};
use crate::lib::memory::{default_delete, make_unique, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalUnparkedScope, optional_2};
use crate::lib::ostream::{ostream, print_str, shl, shl_2, shl_3, shl_4};
use crate::lib::span::span;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::unordered_map::eq_hash_const_iterator;
use crate::lib::utility::{pair, swap_mut};
use crate::src::base::{flags, small_vector};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_12, BIT_FIELD_SHIFT_30, BitField};
use crate::src::base::flags::Flags;
use crate::src::base::hashing::Hasher;
use crate::src::base::logging::{check, cmp_ne_impl_hash_value_type, unreachable, v8_fatal};
use crate::src::base::platform::mutex::Mutex;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::{
    ACQUIRE_LOAD, CallFeedbackContent, ConcurrencyMode, IcCheckType, InlineCacheState, KeyedAccessLoadMode,
    KeyedAccessStoreMode, PtrComprCageBase, RELAXED_LOAD, SpeculationMode, TypeOfFeedback, TypeOfFeedbackResult,
};
use crate::src::compiler::access_info::{AccessInfoFactory, PropertyAccessInfo};
use crate::src::compiler::bytecode_graph_builder::{CanonicalPersistentHandle, MakeRefAssumeMemoryFence};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::{FeedbackSource, FeedbackSourceEqual, FeedbackSourceHash};
use crate::src::compiler::heap_refs::{
    AccessMode, AllocationSiteRef, Construct, ContextRef, FixedArrayRef, FunctionTemplateInfoRef, HeapNumberRef,
    HeapObjectRef, InternalizedStringRef, JSArrayRef, JSFunctionData, JSObjectRef, JSReceiverRef, MapRef, NameRef,
    NativeContextRef, ObjectData, ObjectRef, OptionalArrayBoilerplateDescriptionRef, OptionalCellRef,
    OptionalContextCellRef, OptionalDescriptorArrayRef, OptionalFeedbackCellRef, OptionalFixedArrayRef,
    OptionalHeapNumberRef, OptionalHeapObjectRef, OptionalInternalizedStringRef, OptionalJSObjectRef,
    OptionalJSReceiverRef, OptionalMapRef, OptionalNameRef, OptionalNativeContextRef,
    OptionalObjectBoilerplateDescriptionRef, OptionalObjectRef, OptionalRef, OptionalScopeInfoRef, OptionalSymbolRef,
    PropertyCellRef, RegExpBoilerplateDescriptionRef, ScopeInfoRef, StringRef, SymbolRef, WeakHomomorphicFixedArrayRef,
    eq,
};
use crate::src::compiler::processed_feedback::{
    BinaryOperationFeedback, CallFeedback, CompareOperationFeedback, ElementAccessFeedback, ForInFeedback,
    GlobalAccessFeedback, HomomorphicPropertyAccessFeedback, InstanceOfFeedback, InsufficientFeedback,
    JumpLoopFeedback, KeyedAccessMode, LiteralFeedback, MegaDOMPropertyAccessFeedback, NamedAccessFeedback,
    ProcessedFeedback, ProcessedFeedbackKind, ProxyFeedback, RegExpLiteralFeedback, TemplateObjectFeedback,
    TypeOfOpFeedback,
};
use crate::src::compiler::refs_map::{AddressMatcher, RefsMap};
use crate::src::copies::lib::ostream::{endl_plain, shl_map_ref, shl_name_ref, shl_string_2};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, MapHandles};
use crate::src::handles::maybe_handles::MaybeObjectDirectHandle;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::ParkedMutexGuardIf;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::{
    CastTraitsHeapObject, CastTraitsImpl, cast, try_cast, try_cast_smi, try_cast_tagged, try_cast_tagged_smi,
    try_cast_tagged_union,
};
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::{ElementsKind, get_initial_fast_elements_kind, is_fast_elements_kind};
use crate::src::objects::feedback_vector::{
    FeedbackNexus, FeedbackSlotKind, NexusConfig, is_define_keyed_own_ic_kind,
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
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint, ForInHint};
use crate::src::objects::union::{JSCallable, MaybeObject};
use crate::src::roots::roots::RootIndex;
use crate::src::utils::address_map::RootIndexMap;
use crate::src::utils::identity_map::CanonicalHandlesMap;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{ZoneMapMapRefZoneVector, ZoneUnorderedMap, ZoneVector};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::base::thread_id::ThreadId, src::objects::elements_kind::is_typed_array_or_rab_gsab_typed_array_elements_kind,
    src::objects::feedback_vector::is_load_ic_kind,
};

macro_rules! trace_broker_missing {
    ($broker:expr, $concrete:expr, $n:literal) => {
        if $broker.tracing_enabled() {
            rt::object!(
                crate::src::utils::ostreams::StdoutStream,
                t = crate::src::utils::ostreams::StdoutStream::construct()
            );
            rt::object!(crate::lib::string::string, t_2 = $broker.trace());
            crate::lib::ostream::shl::<_, 2>(
                crate::lib::ostream::shl_2(
                    crate::lib::ostream::shl::<_, 2>(
                        crate::lib::ostream::shl::<_, 48>(
                            crate::lib::ostream::shl::<_, 3>(
                                crate::src::copies::lib::ostream::shl_context_ref(
                                    crate::lib::ostream::shl::<_, 28>(
                                        crate::lib::ostream::shl::<_, 9>(
                                            crate::src::copies::lib::ostream::shl_string_2(t, t_2),
                                            Ptr::new(rt::literal(b"Missing \0")),
                                        ),
                                        Ptr::new(rt::literal(b"previous value for context \0")),
                                    ),
                                    $concrete,
                                ),
                                Ptr::new(rt::literal(b" (\0")),
                            ),
                            Ptr::new(rt::literal(b"../../src/compiler/js-context-specialization.cc\0")),
                        ),
                        Ptr::new(rt::literal(b":\0")),
                    ),
                    $n,
                ),
                Ptr::new(rt::literal(b")\0")),
            )
            .cast::<crate::lib::ostream::ostream>()
            .shl(Some(crate::src::copies::lib::ostream::endl_plain));
        }
    };
    ($broker:expr, $object:expr) => {
        if $broker.tracing_enabled() {
            rt::object!(
                crate::src::utils::ostreams::StdoutStream,
                t = crate::src::utils::ostreams::StdoutStream::construct()
            );
            rt::object!(crate::lib::string::string, t_2 = $broker.trace());
            crate::lib::ostream::shl::<_, 2>(
                crate::lib::ostream::shl_2(
                    crate::lib::ostream::shl::<_, 2>(
                        crate::lib::ostream::shl::<_, 36>(
                            crate::lib::ostream::shl::<_, 3>(
                                crate::lib::ostream::shl_3::<_, Ptr<crate::src::objects::objects::Brief>>(
                                    crate::lib::ostream::shl::<_, 16>(
                                        crate::lib::ostream::shl::<_, 9>(
                                            crate::src::copies::lib::ostream::shl_string_2(t, t_2),
                                            Ptr::new(rt::literal(b"Missing \0")),
                                        ),
                                        Ptr::new(rt::literal(b"ObjectData for \0")),
                                    ),
                                    Ptr::to(&mut crate::src::objects::objects::Brief::new($object.base)),
                                ),
                                Ptr::new(rt::literal(b" (\0")),
                            ),
                            Ptr::new(rt::literal(b"../../src/compiler/js-heap-broker.h\0")),
                        ),
                        Ptr::new(rt::literal(b":\0")),
                    ),
                    678,
                ),
                Ptr::new(rt::literal(b")\0")),
            )
            .cast::<crate::lib::ostream::ostream>()
            .shl(Some(crate::src::copies::lib::ostream::endl_plain));
        }
    };
}
pub(crate) use trace_broker_missing;

macro_rules! trace_broker_missing_2 {
    ($this:expr, $broker:expr, $n:literal) => {
        if $broker.tracing_enabled() {
            rt::object!(
                crate::src::utils::ostreams::StdoutStream,
                t = crate::src::utils::ostreams::StdoutStream::construct()
            );
            rt::object!(crate::lib::string::string, t_2 = $broker.trace());
            crate::lib::ostream::shl::<_, 2>(
                crate::lib::ostream::shl_2(
                    crate::lib::ostream::shl::<_, 2>(
                        crate::lib::ostream::shl::<_, 47>(
                            crate::lib::ostream::shl::<_, 3>(
                                crate::lib::ostream::shl_4(
                                    crate::lib::ostream::shl::<_, 24>(
                                        crate::lib::ostream::shl::<_, 9>(
                                            crate::src::copies::lib::ostream::shl_string_2(t, t_2),
                                            Ptr::new(rt::literal(b"Missing \0")),
                                        ),
                                        Ptr::new(rt::literal(b"Map change detected in \0")),
                                    ),
                                    $this.holder.object(),
                                ),
                                Ptr::new(rt::literal(b" (\0")),
                            ),
                            Ptr::new(rt::literal(b"../../src/compiler/compilation-dependencies.cc\0")),
                        ),
                        Ptr::new(rt::literal(b":\0")),
                    ),
                    $n,
                ),
                Ptr::new(rt::literal(b")\0")),
            )
            .cast::<crate::lib::ostream::ostream>()
            .shl(Some(crate::src::copies::lib::ostream::endl_plain));
        }
    };
    ($broker:expr, $object:expr) => {
        if $broker.tracing_enabled() {
            rt::object!(
                crate::src::utils::ostreams::StdoutStream,
                t = crate::src::utils::ostreams::StdoutStream::construct()
            );
            rt::object!(crate::lib::string::string, t_2 = $broker.trace());
            crate::lib::ostream::shl::<_, 2>(
                crate::lib::ostream::shl_2::<_, i32>(
                    crate::lib::ostream::shl::<_, 2>(
                        crate::lib::ostream::shl::<_, 36>(
                            crate::lib::ostream::shl::<_, 3>(
                                crate::lib::ostream::shl_3::<_, Ptr<crate::src::objects::objects::Brief>>(
                                    crate::lib::ostream::shl::<_, 16>(
                                        crate::lib::ostream::shl::<_, 9>(
                                            crate::src::copies::lib::ostream::shl_string_2(t, t_2),
                                            Ptr::new(rt::literal(b"Missing \0")),
                                        ),
                                        Ptr::new(rt::literal(b"ObjectData for \0")),
                                    ),
                                    Ptr::to(&mut crate::src::objects::objects::Brief::new($object.base.base)),
                                ),
                                Ptr::new(rt::literal(b" (\0")),
                            ),
                            Ptr::new(rt::literal(b"../../src/compiler/js-heap-broker.h\0")),
                        ),
                        Ptr::new(rt::literal(b":\0")),
                    ),
                    678,
                ),
                Ptr::new(rt::literal(b")\0")),
            )
            .cast::<crate::lib::ostream::ostream>()
            .shl(Some(crate::src::copies::lib::ostream::endl_plain));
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
    pub unsafe fn call(self, pair: Ptr<PropertyAccessTarget>) -> usize {
        Hasher::combine_usize_2(
            pair.map.object().base.address(),
            Ptr::to(&mut pair.name.object().base.address()),
            pair.mode.p(),
            Ptr::to(&mut if pair.handler.has_value() {
                Ptr::to(&mut pair.handler.arrow_object_ref()).arrow().object().address()
            } else {
                0
            }),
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
    pub unsafe fn call(self, lhs: Ptr<PropertyAccessTarget>, rhs: Ptr<PropertyAccessTarget>) -> bool {
        lhs.map.equals(rhs.map.base.base)
            && lhs.name.equals(rhs.name.base.base)
            && lhs.mode == rhs.mode
            && eq(lhs.handler, rhs.handler)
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
    pub isolate: Ptr<Isolate>,
    pub cage_base: PtrComprCageBase,
    pub zone: Ptr<Zone>,
    pub target_native_context: OptionalNativeContextRef,
    pub refs: Ptr<RefsMap>,
    pub recent_data: [RecentData; (1i32 << JSHeapBroker::RECENT_DATA_SIZE_LOG2) as usize],
    pub root_index_map: RootIndexMap,
    pub mode: BrokerMode,
    pub tracing_enabled: bool,
    pub code_kind: CodeKind,
    pub ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub local_isolate: Ptr<LocalIsolate>,
    /// The CanonicalHandlesMap is owned by the compilation info.
    pub canonical_handles: Ptr<CanonicalHandlesMap>,
    pub trace_indentation: u32,
    pub js_function_cache_worklist: Ptr<JSFunctionData>,
    pub is_draining_js_function_cache_worklist: bool,
    pub feedback: ZoneUnorderedMap<FeedbackSource, Ptr<ProcessedFeedback>, FeedbackSourceHash, FeedbackSourceEqual>,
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
    pub dependencies: Ptr<CompilationDependencies>,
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
    pub mutex_depth_address: Ptr<i32>,
    pub initial_mutex_depth: i32,
    pub mutex_guard: ParkedMutexGuardIf,
}

impl RecursiveMutexGuardIfNeeded {
    #[inline]
    pub unsafe fn destroy(&self) {
        rt::dcheck!(*self.mutex_depth_address >= 1);
        *self.mutex_depth_address.m() = (*self.mutex_depth_address).wrapping_sub(1);
        rt::dcheck!(self.initial_mutex_depth == *self.mutex_depth_address);
        self.mutex_guard.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapUpdaterGuardIfNeeded {
    pub base: RecursiveMutexGuardIfNeeded,
}

rt::derives!(MapUpdaterGuardIfNeeded, base: RecursiveMutexGuardIfNeeded);

impl rt::Destroy for MapUpdaterGuardIfNeeded {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapUpdaterGuardIfNeeded) { MapUpdaterGuardIfNeeded::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoilerplateMigrationGuardIfNeeded {
    pub base: RecursiveMutexGuardIfNeeded,
}

rt::derives!(BoilerplateMigrationGuardIfNeeded, base: RecursiveMutexGuardIfNeeded);

impl rt::Destroy for BoilerplateMigrationGuardIfNeeded {
    #[inline(always)]
    unsafe fn destroy(this: *mut BoilerplateMigrationGuardIfNeeded) {
        BoilerplateMigrationGuardIfNeeded::destroy(&*this)
    }
}

/// The data of objects that were asked for not long ago, by the object's
/// address: most lookups are for one of them, and then the three hash tables
/// (roots, canonical handles, refs) need not be searched. An entry is the one
/// for an object if its handle contains this object now. So a GC that moves
/// objects, and updates their handles, needs to do nothing here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecentData {
    pub location: Ptr<usize>,
    pub data: Ptr<ObjectData>,
}

impl JSHeapBroker {
    /// For use only in tests, sets default values for some arguments. Avoids
    /// churn when new flags are added.
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, broker_zone: Ptr<Zone>) {
        self.construct_with_tracing_enabled(
            isolate,
            broker_zone,
            V8_FLAGS.trace_heap_broker.to_value(),
            CodeKind::TURBOFAN_JS,
        );
    }

    /// The compilation target's native context. We need the setter because at
    /// broker construction time we don't yet have the canonical handle.
    #[inline]
    pub unsafe fn target_native_context(&self) -> NativeContextRef { self.target_native_context.value() }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn tracing_enabled(&self) -> bool { self.tracing_enabled }

    #[inline]
    pub unsafe fn feedback_nexus_config(&self) -> NexusConfig {
        if self.is_main_thread() {
            NexusConfig::from_main_thread(self.isolate())
        } else {
            NexusConfig::from_background_thread(self.isolate(), self.local_isolate().heap_mut())
        }
    }

    #[inline]
    pub unsafe fn mode(&self) -> BrokerMode { self.mode }

    /// Attaches the canonical handles map from the compilation info to the broker.
    /// Ownership of the map remains in the compilation info.
    #[inline]
    pub unsafe fn attach_compilation_info_optimized_compilation_info(&self, info: Ptr<OptimizedCompilationInfo>) {
        self.set_canonical_handles(info.canonical_handles());
    }

    #[inline]
    pub unsafe fn attach_compilation_info_maglev_compilation_info(&self, info: Ptr<MaglevCompilationInfo>) {
        self.set_canonical_handles(info.canonical_handles());
    }

    #[inline]
    pub unsafe fn detach_canonical_handles_optimized_compilation_info(&self, info: Ptr<OptimizedCompilationInfo>) {
        self.set_canonical_handles(Ptr::null());
        rt::scoped!(unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>, canonical_handles = info.detach_canonical_handles());
        if canonical_handles.to_bool() {
            canonical_handles.clear();
        }
    }

    #[inline]
    pub unsafe fn detach_canonical_handles_maglev_compilation_info(&self, info: Ptr<MaglevCompilationInfo>) {
        self.set_canonical_handles(Ptr::null());
        rt::scoped!(unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>, canonical_handles = info.detach_canonical_handles());
        if canonical_handles.to_bool() {
            canonical_handles.clear();
        }
    }

    #[inline]
    pub unsafe fn get_or_create_data<T_2: Copy, T: Copy>(
        &self,
        object: T,
        flags: Flags<u32, u32, u32>,
    ) -> Ptr<ObjectData>
    where
        Self: TryGetOrCreateData<T, T_2>,
    {
        let data = <Self as TryGetOrCreateData<T, T_2>>::try_get_or_create_data(
            self,
            object,
            flags::bitor(flags, CRASH_ON_ERROR),
        );
        // DCHECK_NOT_NULL(data);
        data
    }

    #[inline]
    pub unsafe fn try_get_or_create_data<T: Copy>(
        &self,
        object: Tagged<T>,
        flags: Flags<u32, u32, u32>,
    ) -> Ptr<ObjectData> {
        let recent =
            self.recent_data.p().cast::<RecentData>().offset(Self::recent_data_index(object.base.base.ptr()) as isize);
        if !recent.location.is_null() && *recent.location == object.base.base.ptr() {
            return recent.data;
        }
        let pair { first: handle, second: is_new } = self.find_or_create_canonical_persistent_handle(object);
        let data: Ptr<ObjectData> = if is_new {
            self.try_create_data(Handle::from_handle(handle), flags)
        } else {
            self.try_get_or_create_data_object_2(Handle::from_handle(handle), flags)
        };
        if !data.is_null() {
            *recent.m() = RecentData { location: handle.base.location(), data };
        }
        data
    }

    #[inline]
    pub unsafe fn try_get_or_create_data_union<T: Copy>(
        &self,
        object: TaggedUnion<T>,
        flags: Flags<u32, u32, u32>,
    ) -> Ptr<ObjectData>
    where
        Handle<Object>: NewWithHandle<T>,
    {
        let recent =
            self.recent_data.p().cast::<RecentData>().offset(Self::recent_data_index(object.base.base.ptr()) as isize);
        if !recent.location.is_null() && *recent.location == object.base.base.ptr() {
            return recent.data;
        }
        let pair { first: handle, second: is_new } = self.find_or_create_canonical_persistent_handle_union(object);
        let data: Ptr<ObjectData> = if is_new {
            self.try_create_data(<Handle<Object> as NewWithHandle<T>>::new(handle), flags)
        } else {
            self.try_get_or_create_data_object_2(<Handle<Object> as NewWithHandle<T>>::new(handle), flags)
        };
        if !data.is_null() {
            *recent.m() = RecentData { location: handle.location(), data };
        }
        data
    }

    #[inline]
    pub unsafe fn try_get_or_create_data_union_2<T: Copy>(
        &self,
        object: TaggedUnion<T, TaggedObject>,
        flags: Flags<u32, u32, u32>,
    ) -> Ptr<ObjectData>
    where
        Handle<Object>: small_vector::New<Handle<T>, T>,
    {
        let recent = self.recent_data.p().cast::<RecentData>().offset(Self::recent_data_index(object.ptr()) as isize);
        if !recent.location.is_null() && *recent.location == object.ptr() {
            return recent.data;
        }
        let pair { first: handle, second: is_new } = self.find_or_create_canonical_persistent_handle_union_2(object);
        let data: Ptr<ObjectData> = if is_new {
            self.try_create_data(<Handle<Object> as small_vector::New<Handle<T>, T>>::new(handle), flags)
        } else {
            self.try_get_or_create_data_object_2(
                <Handle<Object> as small_vector::New<Handle<T>, T>>::new(handle),
                flags,
            )
        };
        if !data.is_null() {
            *recent.m() = RecentData { location: handle.location(), data };
        }
        data
    }

    /// Return the corresponding canonical persistent handle for {object}. Create
    /// one if it does not exist.
    /// If a local isolate is attached, we can create the persistent handle through
    /// it. This commonly happens during the Execute phase.
    /// If we don't, that means we are calling this method from serialization. If
    /// that happens, we should be inside a persistent handle scope. Then, we would
    /// just use the regular handle creation.
    #[inline]
    pub unsafe fn canonical_persistent_handle<T_2: Copy, T: Copy, U: Copy>(&self, object: T) -> U
    where
        Self: FindOrCreateCanonicalPersistentHandle<T, U, T_2>,
    {
        <Self as FindOrCreateCanonicalPersistentHandle<T, U, T_2>>::find_or_create_canonical_persistent_handle(
            self, object,
        )
        .first
    }

    /// The same, and whether the handle was created now. Nobody can have created
    /// an ObjectData for a new handle.
    #[inline]
    pub unsafe fn find_or_create_canonical_persistent_handle<T: Copy>(
        &self,
        object: Tagged<T>,
    ) -> pair<Handle_2<T>, bool> {
        // DCHECK_NOT_NULL(canonical_handles);
        let mut heap_object = TaggedHeapObject::new();
        if try_cast_tagged::<HeapObject, _, _, _, CastTraitsHeapObject, _>(object, heap_object.p()) {
            let mut root_index = RootIndex::UndefinedValue;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if self.root_index_map.lookup(heap_object, root_index.p()) {
                return pair::with_u1(
                    Handle_2::<T>::with_location(self.isolate.root_handle(root_index).location()),
                    false,
                );
            }
        }
        let find_result =
            self.canonical_handles.find_or_insert_tagged(TaggedObject::from_tagged_impl(object.base.base));
        if find_result.already_exists {
            return pair::with_u1(Handle_2::<T>::with_location(*find_result.entry), false);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !self.local_isolate().is_null() {
            *find_result.entry.m() =
                self.local_isolate().heap_mut().new_persistent_handle::<T, _, Handle_2<T>>(object).base.location();
        } else {
            *find_result.entry.m() = self.allocate_persistent_handle(TaggedObject::from_tagged_impl(object.base.base));
        }
        pair::with_u1(Handle_2::<T>::with_location(*find_result.entry), true)
    }

    #[inline]
    pub unsafe fn find_or_create_canonical_persistent_handle_union<T: Copy>(
        &self,
        object: TaggedUnion<T>,
    ) -> pair<Handle<T>, bool> {
        // DCHECK_NOT_NULL(canonical_handles);
        let mut heap_object = TaggedHeapObject::new();
        if try_cast_tagged_union::<HeapObject, _, _, _, CastTraitsHeapObject, _>(object, heap_object.p()) {
            let mut root_index = RootIndex::UndefinedValue;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if self.root_index_map.lookup(heap_object, root_index.p()) {
                return pair::with_u1(
                    Handle::<T>::with_location(self.isolate.root_handle(root_index).location()),
                    false,
                );
            }
        }
        let find_result =
            self.canonical_handles.find_or_insert_tagged(TaggedObject::from_tagged_impl(object.base.base));
        if find_result.already_exists {
            return pair::with_u1(Handle::<T>::with_location(*find_result.entry), false);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !self.local_isolate().is_null() {
            *find_result.entry.m() =
                self.local_isolate().heap_mut().new_persistent_handle::<T, _, Handle<T>>(object).location();
        } else {
            *find_result.entry.m() = self.allocate_persistent_handle(TaggedObject::from_tagged_impl(object.base.base));
        }
        pair::with_u1(Handle::<T>::with_location(*find_result.entry), true)
    }

    #[inline]
    pub unsafe fn find_or_create_canonical_persistent_handle_union_2<T: Copy>(
        &self,
        object: TaggedUnion<T, TaggedObject>,
    ) -> pair<Handle<T>, bool> {
        // DCHECK_NOT_NULL(canonical_handles);
        let mut heap_object = TaggedHeapObject::new();
        if try_cast_tagged_union::<HeapObject, _, _, _, CastTraitsHeapObject, _>(object, heap_object.p()) {
            let mut root_index = RootIndex::UndefinedValue;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if self.root_index_map.lookup(heap_object, root_index.p()) {
                return pair::with_u1(
                    Handle::<T>::with_location(self.isolate.root_handle(root_index).location()),
                    false,
                );
            }
        }
        let find_result = self.canonical_handles.find_or_insert_tagged(object.base);
        if find_result.already_exists {
            return pair::with_u1(Handle::<T>::with_location(*find_result.entry), false);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !self.local_isolate().is_null() {
            *find_result.entry.m() = self.local_isolate().heap_mut().new_persistent_handle(object).location();
        } else {
            *find_result.entry.m() = self.allocate_persistent_handle(object.base);
        }
        pair::with_u1(Handle::<T>::with_location(*find_result.entry), true)
    }

    #[inline]
    pub unsafe fn canonical_persistent_handle_handle<T: Copy, U: Copy>(&self, object: Handle_2<T>) -> Handle_2<T>
    where
        Self: FindOrCreateCanonicalPersistentHandle<U, Handle_2<T>, T>,
        Handle_2<T>: Deref<U>,
    {
        if object.base.is_null() {
            // Can't deref a null handle.
            return object;
        }
        self.canonical_persistent_handle::<T, _, Handle_2<T>>(<Handle_2<T> as Deref<U>>::deref(&object))
    }

    #[inline]
    pub unsafe fn try_get_or_create_data_heap_object(
        &self,
        object: TaggedHeapObject,
        flags: Flags<u32, u32, u32>,
    ) -> Ptr<ObjectData> {
        let recent =
            self.recent_data.p().cast::<RecentData>().offset(Self::recent_data_index(object.base.ptr()) as isize);
        if !recent.location.is_null() && *recent.location == object.base.ptr() {
            return recent.data;
        }
        let pair { first: handle, second: is_new } =
            self.find_or_create_canonical_persistent_handle_heap_object(object);
        let data: Ptr<ObjectData> = if is_new {
            self.try_create_data(Handle::from_handle(handle), flags)
        } else {
            self.try_get_or_create_data_object_2(Handle::from_handle(handle), flags)
        };
        if !data.is_null() {
            *recent.m() = RecentData { location: handle.base.location(), data };
        }
        data
    }

    #[inline]
    pub unsafe fn try_get_or_create_data_object(
        &self,
        object: TaggedObject,
        flags: Flags<u32, u32, u32>,
    ) -> Ptr<ObjectData> {
        let recent = self.recent_data.p().cast::<RecentData>().offset(Self::recent_data_index(object.ptr()) as isize);
        if !recent.location.is_null() && *recent.location == object.ptr() {
            return recent.data;
        }
        let pair { first: handle, second: is_new } = self.find_or_create_canonical_persistent_handle_object(object);
        let data: Ptr<ObjectData> = if is_new {
            self.try_create_data(handle, flags)
        } else {
            self.try_get_or_create_data_object_2(handle, flags)
        };
        if !data.is_null() {
            *recent.m() = RecentData { location: handle.location(), data };
        }
        data
    }

    #[inline]
    pub unsafe fn try_get_or_create_data_smi(&self, object: TaggedSmi, flags: Flags<u32, u32, u32>) -> Ptr<ObjectData> {
        let recent = self.recent_data.p().cast::<RecentData>().offset(Self::recent_data_index(object.ptr()) as isize);
        if !recent.location.is_null() && *recent.location == object.ptr() {
            return recent.data;
        }
        let pair { first: handle, second: is_new } = self.find_or_create_canonical_persistent_handle_smi(object);
        let data: Ptr<ObjectData> = if is_new {
            self.try_create_data(Handle::from_handle_smi(handle), flags)
        } else {
            self.try_get_or_create_data_object_2(Handle::from_handle_smi(handle), flags)
        };
        if !data.is_null() {
            *recent.m() = RecentData { location: handle.location(), data };
        }
        data
    }

    #[inline]
    pub unsafe fn is_main_thread(&self) -> bool {
        self.local_isolate().is_null() || self.local_isolate().is_main_thread()
    }

    #[inline]
    pub unsafe fn local_isolate(&self) -> Ptr<LocalIsolate> { self.local_isolate }

    /// TODO(jgruber): Consider always having local_isolate set to a real value.
    /// This seems not entirely trivial since we currently reset local_isolate to
    /// nullptr at some point in the JSHeapBroker lifecycle.
    #[inline]
    pub unsafe fn local_isolate_or_isolate(&self) -> Ptr<LocalIsolate> {
        if !self.local_isolate().is_null() { self.local_isolate() } else { self.isolate().as_local_isolate() }
    }

    #[inline]
    pub unsafe fn find_or_create_canonical_persistent_handle_field_type(
        &self,
        object: Tagged<FieldType, TaggedObject>,
    ) -> pair<Handle_2<FieldType>, bool> {
        // DCHECK_NOT_NULL(canonical_handles);
        let mut heap_object = TaggedHeapObject::new();
        if try_cast_tagged::<HeapObject, _, _, _, CastTraitsHeapObject, _>(object, heap_object.p()) {
            let mut root_index = RootIndex::UndefinedValue;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if self.root_index_map.lookup(heap_object, root_index.p()) {
                return pair::with_u1(
                    Handle_2::<FieldType>::with_location(self.isolate.root_handle(root_index).location()),
                    false,
                );
            }
        }
        let find_result = self.canonical_handles.find_or_insert_tagged(object.base);
        if find_result.already_exists {
            return pair::with_u1(Handle_2::<FieldType>::with_location(*find_result.entry), false);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !self.local_isolate().is_null() {
            *find_result.entry.m() = self.local_isolate().heap_mut().new_persistent_handle(object).base.location();
        } else {
            *find_result.entry.m() = self.allocate_persistent_handle(object.base);
        }
        pair::with_u1(Handle_2::<FieldType>::with_location(*find_result.entry), true)
    }

    #[inline]
    pub unsafe fn find_or_create_canonical_persistent_handle_heap_object(
        &self,
        object: TaggedHeapObject,
    ) -> pair<Handle_2<HeapObject>, bool> {
        // DCHECK_NOT_NULL(canonical_handles);
        let mut heap_object = TaggedHeapObject::new();
        if try_cast::<
            HeapObject,
            HeapObject,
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
        >(object, heap_object.p())
        {
            let mut root_index = RootIndex::UndefinedValue;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if self.root_index_map.lookup(heap_object, root_index.p()) {
                return pair::with_u1(
                    Handle_2::<HeapObject>::with_location(self.isolate.root_handle(root_index).location()),
                    false,
                );
            }
        }
        let find_result = self.canonical_handles.find_or_insert_tagged(TaggedObject::from_tagged_impl(object.base));
        if find_result.already_exists {
            return pair::with_u1(Handle_2::<HeapObject>::with_location(*find_result.entry), false);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !self.local_isolate().is_null() {
            *find_result.entry.m() = self.local_isolate().heap_mut().new_persistent_handle(object).base.location();
        } else {
            *find_result.entry.m() = self.allocate_persistent_handle(TaggedObject::from_tagged_impl(object.base));
        }
        pair::with_u1(Handle_2::<HeapObject>::with_location(*find_result.entry), true)
    }

    #[inline]
    pub unsafe fn find_or_create_canonical_persistent_handle_object(
        &self,
        object: TaggedObject,
    ) -> pair<Handle<Object>, bool> {
        // DCHECK_NOT_NULL(canonical_handles);
        let mut heap_object = TaggedHeapObject::new();
        if try_cast::<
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
        >(object, heap_object.p())
        {
            let mut root_index = RootIndex::UndefinedValue;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if self.root_index_map.lookup(heap_object, root_index.p()) {
                return pair::with_u1(
                    Handle::<Object>::with_location(self.isolate.root_handle(root_index).location()),
                    false,
                );
            }
        }
        let find_result = self.canonical_handles.find_or_insert_tagged(object);
        if find_result.already_exists {
            return pair::with_u1(Handle::<Object>::with_location(*find_result.entry), false);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !self.local_isolate().is_null() {
            *find_result.entry.m() = self.local_isolate().heap_mut().new_persistent_handle(object).location();
        } else {
            *find_result.entry.m() = self.allocate_persistent_handle(object);
        }
        pair::with_u1(Handle::<Object>::with_location(*find_result.entry), true)
    }

    #[inline]
    pub unsafe fn find_or_create_canonical_persistent_handle_smi(&self, object: TaggedSmi) -> pair<Handle<Smi>, bool> {
        // DCHECK_NOT_NULL(canonical_handles);
        let mut heap_object = TaggedHeapObject::new();
        if try_cast_smi::<HeapObject, _, CastTraitsHeapObject, _>(object, heap_object.p()) {
            let mut root_index = RootIndex::UndefinedValue;
            // The root index map only contains immortal, immutable objects; it never
            // contains any instances of type JSObject, since JSObjects must exist
            // within a NativeContext, and NativeContexts can be created and
            // destroyed. Thus, we can skip the lookup in the root index map for those
            // values and save a little time.
            if self.root_index_map.lookup(heap_object, root_index.p()) {
                return pair::with_u1(
                    Handle::<Smi>::with_location(self.isolate.root_handle(root_index).location()),
                    false,
                );
            }
        }
        let find_result = self.canonical_handles.find_or_insert_tagged(TaggedObject::from_tagged_impl(object.base));
        if find_result.already_exists {
            return pair::with_u1(Handle::<Smi>::with_location(*find_result.entry), false);
        }
        // Allocate new PersistentHandle if one wasn't created before.
        if !self.local_isolate().is_null() {
            *find_result.entry.m() = self.local_isolate().heap_mut().new_persistent_handle(object).location();
        } else {
            *find_result.entry.m() = self.allocate_persistent_handle(TaggedObject::from_tagged_impl(object.base));
        }
        pair::with_u1(Handle::<Smi>::with_location(*find_result.entry), true)
    }

    #[inline]
    pub unsafe fn canonical_persistent_handle_handle_object(&self, object: Handle<Object>) -> Handle<Object> {
        if object.is_null() {
            // Can't deref a null handle.
            return object;
        }
        self.canonical_persistent_handle::<Object, _, Handle<Object>>(object.deref_object())
    }
}

impl MapUpdaterGuardIfNeeded {
    #[inline]
    pub unsafe fn destroy(&self) { RecursiveMutexGuardIfNeeded::destroy(self); }
}

impl BoilerplateMigrationGuardIfNeeded {
    #[inline]
    pub unsafe fn destroy(&self) { RecursiveMutexGuardIfNeeded::destroy(self); }
}

impl JSHeapBroker {
    #[inline]
    pub unsafe fn set_dependencies(&self, dependencies: Ptr<CompilationDependencies>) {
        rt::dcheck!(!dependencies.is_null());
        rt::dcheck!(self.dependencies.is_null());
        self.m().dependencies = dependencies;
    }

    #[inline]
    // DCHECK_NOT_NULL(dependencies);
    pub unsafe fn dependencies(&self) -> Ptr<CompilationDependencies> { self.dependencies }

    #[inline]
    pub unsafe fn set_canonical_handles(&self, canonical_handles: Ptr<CanonicalHandlesMap>) {
        self.m().canonical_handles = canonical_handles;
    }
}

impl RecentData {
    #[inline]
    pub unsafe fn new() -> Self { Self { location: Ptr::null(), data: Ptr::null() } }
}

impl JSHeapBroker {
    pub const RECENT_DATA_SIZE_LOG2: i32 = 6;

    #[inline]
    pub unsafe fn recent_data_index(object: usize) -> u32 {
        (object as u32).wrapping_mul(0x9E3779B1).wrapping_shr((32 - Self::RECENT_DATA_SIZE_LOG2) as u32)
    }

    pub const MINIMAL_REFS_BUCKET_COUNT: u32 = 8;

    pub const INITIAL_REFS_BUCKET_COUNT: u32 = 16;
}

pub trait TryGetOrCreateData<T, T_2>: Sized {
    unsafe fn try_get_or_create_data(&self, object: T, flags: Flags<u32, u32, u32>) -> Ptr<ObjectData>;
}

pub trait NewWithHandle<S>: Sized {
    unsafe fn new(handle: Handle<S>) -> Self;
}

impl<T: Copy> TryGetOrCreateData<Tagged<T>, T> for JSHeapBroker {
    #[inline(always)]
    unsafe fn try_get_or_create_data(&self, object: Tagged<T>, flags: Flags<u32, u32, u32>) -> Ptr<ObjectData> {
        JSHeapBroker::try_get_or_create_data::<T>(self, object, flags)
    }
}

rt::forward!(JSHeapBroker as TryGetOrCreateData<TaggedHeapObject, HeapObject>: try_get_or_create_data(&self, object: TaggedHeapObject, flags: Flags<u32, u32, u32>) -> Ptr<ObjectData> = Self::try_get_or_create_data_heap_object);
rt::forward!(JSHeapBroker as TryGetOrCreateData<TaggedObject, Object>: try_get_or_create_data(&self, object: TaggedObject, flags: Flags<u32, u32, u32>) -> Ptr<ObjectData> = Self::try_get_or_create_data_object);

impl<T: Copy> TryGetOrCreateData<TaggedUnion<T>, T> for JSHeapBroker
where
    Handle<Object>: NewWithHandle<T>,
{
    #[inline(always)]
    unsafe fn try_get_or_create_data(&self, object: TaggedUnion<T>, flags: Flags<u32, u32, u32>) -> Ptr<ObjectData> {
        JSHeapBroker::try_get_or_create_data_union::<T>(self, object, flags)
    }
}

pub trait FindOrCreateCanonicalPersistentHandle<T, U, T_2>: Sized {
    unsafe fn find_or_create_canonical_persistent_handle(&self, object: T) -> pair<U, bool>;
}

impl<T: Copy> FindOrCreateCanonicalPersistentHandle<Tagged<T>, Handle_2<T>, T> for JSHeapBroker {
    #[inline(always)]
    unsafe fn find_or_create_canonical_persistent_handle(&self, object: Tagged<T>) -> pair<Handle_2<T>, bool> {
        JSHeapBroker::find_or_create_canonical_persistent_handle::<T>(self, object)
    }
}

rt::forward!(JSHeapBroker as FindOrCreateCanonicalPersistentHandle<Tagged<FieldType, TaggedObject>, Handle_2<FieldType>, FieldType>: find_or_create_canonical_persistent_handle(&self, object: Tagged<FieldType, TaggedObject>) -> pair<Handle_2<FieldType>, bool> = Self::find_or_create_canonical_persistent_handle_field_type);
rt::forward!(JSHeapBroker as FindOrCreateCanonicalPersistentHandle<TaggedHeapObject, Handle_2<HeapObject>, HeapObject>: find_or_create_canonical_persistent_handle(&self, object: TaggedHeapObject) -> pair<Handle_2<HeapObject>, bool> = Self::find_or_create_canonical_persistent_handle_heap_object);
rt::forward!(JSHeapBroker as FindOrCreateCanonicalPersistentHandle<TaggedObject, Handle<Object>, Object>: find_or_create_canonical_persistent_handle(&self, object: TaggedObject) -> pair<Handle<Object>, bool> = Self::find_or_create_canonical_persistent_handle_object);
rt::forward!(JSHeapBroker as FindOrCreateCanonicalPersistentHandle<TaggedSmi, Handle<Smi>, Smi>: find_or_create_canonical_persistent_handle(&self, object: TaggedSmi) -> pair<Handle<Smi>, bool> = Self::find_or_create_canonical_persistent_handle_smi);

impl<T: Copy> FindOrCreateCanonicalPersistentHandle<TaggedUnion<T>, Handle<T>, T> for JSHeapBroker {
    #[inline(always)]
    unsafe fn find_or_create_canonical_persistent_handle(&self, object: TaggedUnion<T>) -> pair<Handle<T>, bool> {
        JSHeapBroker::find_or_create_canonical_persistent_handle_union::<T>(self, object)
    }
}

impl<T: Copy> FindOrCreateCanonicalPersistentHandle<TaggedUnion<T, TaggedObject>, Handle<T>, T> for JSHeapBroker {
    #[inline(always)]
    unsafe fn find_or_create_canonical_persistent_handle(
        &self,
        object: TaggedUnion<T, TaggedObject>,
    ) -> pair<Handle<T>, bool> {
        JSHeapBroker::find_or_create_canonical_persistent_handle_union_2::<T>(self, object)
    }
}

pub trait Deref<T>: Sized {
    unsafe fn deref(&self) -> T;
}

impl<T: Copy, U: Copy> CanonicalPersistentHandle<Handle_2<T>, T, U> for JSHeapBroker
where
    Self: FindOrCreateCanonicalPersistentHandle<U, Handle_2<T>, T>,
    Handle_2<T>: Deref<U>,
{
    #[inline(always)]
    unsafe fn canonical_persistent_handle(&self, object: Handle_2<T>) -> Handle_2<T> {
        JSHeapBroker::canonical_persistent_handle_handle::<T, U>(self, object)
    }
}

rt::forward!(JSHeapBroker as CanonicalPersistentHandle<Handle<Object>, Object, ()>: canonical_persistent_handle(&self, object: Handle<Object>) -> Handle<Object> = Self::canonical_persistent_handle_handle_object);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentHeapBrokerScope {
    pub _empty: u8,
}

impl CurrentHeapBrokerScope {
    #[inline]
    pub unsafe fn new(broker: Ptr<JSHeapBroker>) -> Self { Self { _empty: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceScope {
    pub broker: Ptr<JSHeapBroker>,
}

impl TraceScope {
    #[inline]
    pub unsafe fn new(broker: Ptr<JSHeapBroker>, label: Ptr<i8>) -> Self {
        Self::with_subject(broker, broker.cast(), label)
    }

    #[inline]
    pub unsafe fn with_data(broker: Ptr<JSHeapBroker>, data: Ptr<ObjectData>, label: Ptr<i8>) -> Self {
        Self::with_subject(broker, data.cast(), label)
    }

    #[inline]
    pub unsafe fn with_subject(broker: Ptr<JSHeapBroker>, subject: Ptr<rt::c_void>, label: Ptr<i8>) -> Self {
        let this = Self { broker };
        if this.broker.tracing_enabled() && V8_FLAGS.trace_heap_broker_verbose.to_value() {
            rt::object!(t = StdoutStream::construct());
            rt::object!(string, t_2 = this.broker.trace());
            shl_4(
                shl_2(
                    shl::<_, 5>(
                        shl_4(shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Running \0"))), label),
                        Ptr::new(rt::literal(b" on \0")),
                    ),
                    subject,
                ),
                b'\n' as i8,
            );
        }
        this.broker.increment_tracing_indentation();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.broker.decrement_tracing_indentation(); }
}

impl rt::Destroy for TraceScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TraceScope) { TraceScope::destroy(&*this) }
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
    pub unsafe fn destroy(&self) { self.unparked_scope.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, broker: Ptr<JSHeapBroker>, extra_condition: bool) {
        self.m().unparked_scope = OptionalUnparkedScope::new();
        if !broker.is_null() && extra_condition {
            let local_isolate = broker.local_isolate();
            if !local_isolate.is_null() && local_isolate.heap_mut().is_parked() {
                self.unparked_scope
                    .emplace_with_arg_2::<Ptr<LocalHeap>, Ptr<LocalHeap>>(Ptr::to(&mut local_isolate.heap_mut()));
            }
        }
    }

    #[inline]
    pub unsafe fn construct_with_local_isolate(&self, local_isolate: Ptr<LocalIsolate>, extra_condition: bool) {
        self.m().unparked_scope = OptionalUnparkedScope::new();
        if extra_condition && !local_isolate.is_null() && local_isolate.heap_mut().is_parked() {
            self.unparked_scope
                .emplace_with_arg_2::<Ptr<LocalHeap>, Ptr<LocalHeap>>(Ptr::to(&mut local_isolate.heap_mut()));
        }
    }
}

impl rt::Destroy for UnparkedScopeIfNeeded {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnparkedScopeIfNeeded) { UnparkedScopeIfNeeded::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSHeapBrokerScopeForTesting {
    pub canonical_handles: unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>,
    pub broker: Ptr<JSHeapBroker>,
}

impl JSHeapBrokerScopeForTesting {
    #[inline]
    pub unsafe fn with_isolate(broker: Ptr<JSHeapBroker>, isolate: Ptr<Isolate>, zone: Ptr<Zone>) -> Self {
        Self::new(
            broker,
            make_unique(CanonicalHandlesMap::new(isolate.heap_mut(), ZoneAllocationPolicy::with_zone(zone))),
        )
    }

    #[inline]
    pub unsafe fn new(
        broker: Ptr<JSHeapBroker>,
        mut canonical_handles: unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>,
    ) -> Self {
        let _canonical_handles = rt::guard(canonical_handles.p());
        let this = Self { canonical_handles: unique_ptr::new_move(canonical_handles.p()), broker };
        this.broker.set_canonical_handles(this.canonical_handles.get());
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.broker.set_canonical_handles(Ptr::null());
        self.canonical_handles.destroy::<(), (), (), ()>();
    }
}

pub trait New<SRef>: Sized {
    unsafe fn new(ref_: SRef) -> Self;
}

pub unsafe fn try_make_ref_from_data<T: Copy>(broker: Ptr<JSHeapBroker>, data: Ptr<ObjectData>) -> OptionalRef<T>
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

pub unsafe fn try_make_ref_from_data_2(broker: Ptr<JSHeapBroker>, data: Ptr<ObjectData>) -> OptionalObjectRef {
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
    broker: Ptr<JSHeapBroker>,
    object: Tagged<T>,
    flags: Flags<u32, u32, u32>,
) -> OptionalRef<U>
where
    OptionalRef<U>: New<U>,
    U: Construct,
{
    let data = broker.try_get_or_create_data(object, flags);
    if data.is_null() {
        trace_broker_missing_2!(broker, object);
    }
    try_make_ref_from_data(broker, data)
}

pub unsafe fn try_make_ref_heap_object(
    broker: Ptr<JSHeapBroker>,
    object: TaggedHeapObject,
    flags: Flags<u32, u32, u32>,
) -> OptionalHeapObjectRef {
    let data = broker.try_get_or_create_data_heap_object(object, flags);
    if data.is_null() {
        trace_broker_missing!(broker, object);
    }
    try_make_ref_from_data(broker, data)
}

pub unsafe fn try_make_ref_object(
    broker: Ptr<JSHeapBroker>,
    object: TaggedObject,
    flags: Flags<u32, u32, u32>,
) -> OptionalObjectRef {
    let data = broker.try_get_or_create_data_object(object, flags);
    if data.is_null() {
        trace_broker_missing!(broker, object);
    }
    try_make_ref_from_data_2(broker, data)
}

pub unsafe fn try_make_ref_smi(
    broker: Ptr<JSHeapBroker>,
    object: TaggedSmi,
    flags: Flags<u32, u32, u32>,
) -> OptionalObjectRef {
    let data = broker.try_get_or_create_data_smi(object, flags);
    if data.is_null() {
        trace_broker_missing!(broker, object);
    }
    try_make_ref_from_data_2(broker, data)
}

pub unsafe fn try_make_ref_js_callable(
    broker: Ptr<JSHeapBroker>,
    object: TaggedUnion<JSCallable>,
    flags: Flags<u32, u32, u32>,
) -> OptionalJSReceiverRef {
    let data = broker.try_get_or_create_data_union(object, flags);
    if data.is_null() {
        if broker.tracing_enabled() {
            rt::object!(t = StdoutStream::construct());
            rt::object!(string, t_2 = broker.trace());
            shl::<_, 2>(
                shl_2(
                    shl::<_, 2>(
                        shl::<_, 36>(
                            shl::<_, 3>(
                                shl_3::<_, Ptr<Brief>>(
                                    shl::<_, 16>(
                                        shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                        Ptr::new(rt::literal(b"ObjectData for \0")),
                                    ),
                                    Ptr::to(&mut Brief::new(object.base.base)),
                                ),
                                Ptr::new(rt::literal(b" (\0")),
                            ),
                            Ptr::new(rt::literal(b"../../src/compiler/js-heap-broker.h\0")),
                        ),
                        Ptr::new(rt::literal(b":\0")),
                    ),
                    678,
                ),
                Ptr::new(rt::literal(b")\0")),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
    }
    try_make_ref_from_data(broker, data)
}

pub unsafe fn try_make_ref_union_2<T: Copy>(
    broker: Ptr<JSHeapBroker>,
    object: TaggedUnion<T>,
    flags: Flags<u32, u32, u32>,
) -> OptionalObjectRef
where
    Handle<Object>: NewWithHandle<T>,
{
    let data = broker.try_get_or_create_data_union(object, flags);
    if data.is_null() {
        trace_broker_missing_2!(broker, object);
    }
    try_make_ref_from_data_2(broker, data)
}

pub unsafe fn try_make_ref_union<T: Copy>(
    broker: Ptr<JSHeapBroker>,
    object: TaggedUnion<T, TaggedObject>,
    flags: Flags<u32, u32, u32>,
) -> OptionalObjectRef
where
    Handle<Object>: small_vector::New<Handle<T>, T>,
{
    let data = broker.try_get_or_create_data_union_2(object, flags);
    if data.is_null() {
        trace_broker_missing_2!(broker, object);
    }
    try_make_ref_from_data_2(broker, data)
}

impl<T: Copy, U: Copy> TryMakeRef<Tagged<T>, U, T> for Ptr<JSHeapBroker>
where
    OptionalRef<U>: New<U>,
    U: Construct,
{
    #[inline(always)]
    unsafe fn try_make_ref(broker: Self, object: Tagged<T>, flags: Flags<u32, u32, u32>) -> OptionalRef<U> {
        try_make_ref::<T, U>(broker, object, flags)
    }
}

rt::forward!(Ptr<JSHeapBroker> as TryMakeRef<TaggedHeapObject, HeapObjectRef, HeapObject>: try_make_ref(broker: Self, object: TaggedHeapObject, flags: Flags<u32, u32, u32>) -> OptionalHeapObjectRef = try_make_ref_heap_object);
rt::forward!(Ptr<JSHeapBroker> as TryMakeRefSmi<TaggedObject, Object>: try_make_ref(broker: Self, object: TaggedObject, flags: Flags<u32, u32, u32>) -> OptionalObjectRef = try_make_ref_object);
rt::forward!(Ptr<JSHeapBroker> as TryMakeRefSmi<TaggedSmi, Smi>: try_make_ref(broker: Self, object: TaggedSmi, flags: Flags<u32, u32, u32>) -> OptionalObjectRef = try_make_ref_smi);
rt::forward!(Ptr<JSHeapBroker> as TryMakeRef<TaggedUnion<JSCallable>, JSReceiverRef, JSCallable>: try_make_ref(broker: Self, object: TaggedUnion<JSCallable>, flags: Flags<u32, u32, u32>) -> OptionalJSReceiverRef = try_make_ref_js_callable);

impl<T: Copy> TryMakeRefSmi<TaggedUnion<T>, T> for Ptr<JSHeapBroker>
where
    Handle<Object>: NewWithHandle<T>,
{
    #[inline(always)]
    unsafe fn try_make_ref(broker: Self, object: TaggedUnion<T>, flags: Flags<u32, u32, u32>) -> OptionalObjectRef {
        try_make_ref_union_2::<T>(broker, object, flags)
    }
}

impl<T: Copy> TryMakeRefSmi<TaggedUnion<T, TaggedObject>, T> for Ptr<JSHeapBroker>
where
    Handle<Object>: small_vector::New<Handle<T>, T>,
{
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
    broker: Ptr<JSHeapBroker>,
    object: Handle_2<T>,
    flags: Flags<u32, u32, u32>,
) -> OptionalRef<U>
where
    OptionalRef<U>: New<U>,
    U: Construct,
{
    let data = broker.try_get_or_create_data_object_2(Handle::from_handle(object), flags);
    if data.is_null() {
        // DCHECK_EQ(flags & CRASH_ON_ERROR, 0);
        if broker.tracing_enabled() {
            rt::object!(t = StdoutStream::construct());
            rt::object!(string, t_2 = broker.trace());
            shl::<_, 2>(
                shl_2::<_, i32>(
                    shl::<_, 2>(
                        shl::<_, 36>(
                            shl::<_, 3>(
                                shl_3::<_, Ptr<Brief>>(
                                    shl::<_, 16>(
                                        shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                        Ptr::new(rt::literal(b"ObjectData for \0")),
                                    ),
                                    Ptr::to(&mut Brief::new(object.deref().base.base)),
                                ),
                                Ptr::new(rt::literal(b" (\0")),
                            ),
                            Ptr::new(rt::literal(b"../../src/compiler/js-heap-broker.h\0")),
                        ),
                        Ptr::new(rt::literal(b":\0")),
                    ),
                    691,
                ),
                Ptr::new(rt::literal(b")\0")),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
    }
    try_make_ref_from_data(broker, data)
}

pub unsafe fn try_make_ref_handle_heap_object(
    broker: Ptr<JSHeapBroker>,
    object: Handle_2<HeapObject>,
    flags: Flags<u32, u32, u32>,
) -> OptionalHeapObjectRef {
    let data = broker.try_get_or_create_data_object_2(Handle::from_handle(object), flags);
    if data.is_null() {
        // DCHECK_EQ(flags & CRASH_ON_ERROR, 0);
        if broker.tracing_enabled() {
            rt::object!(t = StdoutStream::construct());
            rt::object!(string, t_2 = broker.trace());
            shl::<_, 2>(
                shl_2(
                    shl::<_, 2>(
                        shl::<_, 36>(
                            shl::<_, 3>(
                                shl_3::<_, Ptr<Brief>>(
                                    shl::<_, 16>(
                                        shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                        Ptr::new(rt::literal(b"ObjectData for \0")),
                                    ),
                                    Ptr::to(&mut Brief::new(object.deref_heap_object().base)),
                                ),
                                Ptr::new(rt::literal(b" (\0")),
                            ),
                            Ptr::new(rt::literal(b"../../src/compiler/js-heap-broker.h\0")),
                        ),
                        Ptr::new(rt::literal(b":\0")),
                    ),
                    691,
                ),
                Ptr::new(rt::literal(b")\0")),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
    }
    try_make_ref_from_data(broker, data)
}

pub unsafe fn try_make_ref_handle_object(
    broker: Ptr<JSHeapBroker>,
    object: Handle<Object>,
    flags: Flags<u32, u32, u32>,
) -> OptionalObjectRef {
    let data = broker.try_get_or_create_data_object_2(object, flags);
    if data.is_null() {
        // DCHECK_EQ(flags & CRASH_ON_ERROR, 0);
        if broker.tracing_enabled() {
            rt::object!(t = StdoutStream::construct());
            rt::object!(string, t_2 = broker.trace());
            shl::<_, 2>(
                shl_2(
                    shl::<_, 2>(
                        shl::<_, 36>(
                            shl::<_, 3>(
                                shl_3::<_, Ptr<Brief>>(
                                    shl::<_, 16>(
                                        shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                        Ptr::new(rt::literal(b"ObjectData for \0")),
                                    ),
                                    Ptr::to(&mut Brief::new(object.deref_object().base)),
                                ),
                                Ptr::new(rt::literal(b" (\0")),
                            ),
                            Ptr::new(rt::literal(b"../../src/compiler/js-heap-broker.h\0")),
                        ),
                        Ptr::new(rt::literal(b":\0")),
                    ),
                    691,
                ),
                Ptr::new(rt::literal(b")\0")),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
    }
    try_make_ref_from_data_2(broker, data)
}

pub trait TryMakeRef<T, U, T_2>: Sized {
    unsafe fn try_make_ref(broker: Ptr<JSHeapBroker>, object: T, flags: Flags<u32, u32, u32>) -> OptionalRef<U>;
}

pub unsafe fn make_ref<T_2: Copy, T: Copy, U: Copy>(broker: Ptr<JSHeapBroker>, object: T) -> U
where
    Ptr<JSHeapBroker>: TryMakeRef<T, U, T_2>,
    U: Construct,
{
    <Ptr<JSHeapBroker> as TryMakeRef<T, U, T_2>>::try_make_ref(broker, object, Flags::from_flag(CRASH_ON_ERROR)).value()
}

pub unsafe fn make_ref_object(broker: Ptr<JSHeapBroker>, object: TaggedObject) -> ObjectRef {
    try_make_ref_object(broker, object, Flags::from_flag(CRASH_ON_ERROR)).value_object_ref()
}

pub unsafe fn make_ref_handle<T: Copy, U: Copy>(broker: Ptr<JSHeapBroker>, object: Handle_2<T>) -> U
where
    OptionalRef<U>: New<U>,
    U: Construct,
{
    try_make_ref_handle::<_, U>(broker, object, Flags::from_flag(CRASH_ON_ERROR)).value()
}

pub unsafe fn make_ref_handle_heap_object(broker: Ptr<JSHeapBroker>, object: Handle_2<HeapObject>) -> HeapObjectRef {
    try_make_ref_handle_heap_object(broker, object, Flags::from_flag(CRASH_ON_ERROR)).value()
}

pub unsafe fn make_ref_handle_object(broker: Ptr<JSHeapBroker>, object: Handle<Object>) -> ObjectRef {
    try_make_ref_handle_object(broker, object, Flags::from_flag(CRASH_ON_ERROR)).value_object_ref()
}

pub trait TryMakeRefSmi<T, T_2>: Sized {
    unsafe fn try_make_ref(broker: Ptr<JSHeapBroker>, object: T, flags: Flags<u32, u32, u32>) -> OptionalObjectRef;
}

pub unsafe fn make_ref_assume_memory_fence<T_2: Copy, T: Copy, U: Copy>(broker: Ptr<JSHeapBroker>, object: T) -> U
where
    Ptr<JSHeapBroker>: TryMakeRef<T, U, T_2>,
    U: Construct,
{
    <Ptr<JSHeapBroker> as TryMakeRef<T, U, T_2>>::try_make_ref(
        broker,
        object,
        bitor(ASSUME_MEMORY_FENCE, CRASH_ON_ERROR),
    )
    .value()
}

pub unsafe fn make_ref_assume_memory_fence_2<T_2: Copy, T: Copy>(broker: Ptr<JSHeapBroker>, object: T) -> ObjectRef
where
    Ptr<JSHeapBroker>: TryMakeRefSmi<T, T_2>,
{
    <Ptr<JSHeapBroker> as TryMakeRefSmi<T, T_2>>::try_make_ref(
        broker,
        object,
        bitor(ASSUME_MEMORY_FENCE, CRASH_ON_ERROR),
    )
    .value_object_ref()
}

pub unsafe fn make_ref_assume_memory_fence_handle<T: Copy, U: Copy>(broker: Ptr<JSHeapBroker>, object: Handle_2<T>) -> U
where
    OptionalRef<U>: New<U>,
    U: Construct,
{
    try_make_ref_handle::<_, U>(broker, object, bitor(ASSUME_MEMORY_FENCE, CRASH_ON_ERROR)).value()
}

pub unsafe fn make_ref_assume_memory_fence_handle_heap_object(
    broker: Ptr<JSHeapBroker>,
    object: Handle_2<HeapObject>,
) -> HeapObjectRef {
    try_make_ref_handle_heap_object(broker, object, bitor(ASSUME_MEMORY_FENCE, CRASH_ON_ERROR)).value()
}

pub unsafe fn make_ref_assume_memory_fence_handle_object(
    broker: Ptr<JSHeapBroker>,
    object: Handle<Object>,
) -> ObjectRef {
    try_make_ref_handle_object(broker, object, bitor(ASSUME_MEMORY_FENCE, CRASH_ON_ERROR)).value_object_ref()
}

impl<T: Copy, U: Copy> MakeRefAssumeMemoryFence<Handle_2<T>, U, T> for Ptr<JSHeapBroker>
where
    OptionalRef<U>: New<U>,
    U: Construct,
{
    #[inline(always)]
    unsafe fn make_ref_assume_memory_fence(broker: Self, object: Handle_2<T>) -> U {
        make_ref_assume_memory_fence_handle::<T, U>(broker, object)
    }
}

rt::forward!(Ptr<JSHeapBroker> as MakeRefAssumeMemoryFence<Handle<Object>, ObjectRef, Object>: make_ref_assume_memory_fence(broker: Self, object: Handle<Object>) -> ObjectRef = make_ref_assume_memory_fence_handle_object);

impl JSHeapBroker {
    #[inline]
    pub unsafe fn bigint64_array_string(&self) -> InternalizedStringRef {
        if !self.bigint64_array_string.to_bool() {
            self.init_bigint64_array_string();
        }
        self.bigint64_array_string.value()
    }

    #[inline]
    pub unsafe fn big_uint64_array_string(&self) -> InternalizedStringRef {
        if !self.big_uint64_array_string.to_bool() {
            self.init_big_uint64_array_string();
        }
        self.big_uint64_array_string.value()
    }

    #[inline]
    pub unsafe fn float16_array_string(&self) -> InternalizedStringRef {
        if !self.float16_array_string.to_bool() {
            self.init_float16_array_string();
        }
        self.float16_array_string.value()
    }

    #[inline]
    pub unsafe fn float32_array_string(&self) -> InternalizedStringRef {
        if !self.float32_array_string.to_bool() {
            self.init_float32_array_string();
        }
        self.float32_array_string.value()
    }

    #[inline]
    pub unsafe fn float64_array_string(&self) -> InternalizedStringRef {
        if !self.float64_array_string.to_bool() {
            self.init_float64_array_string();
        }
        self.float64_array_string.value()
    }

    #[inline]
    pub unsafe fn int16_array_string(&self) -> InternalizedStringRef {
        if !self.int16_array_string.to_bool() {
            self.init_int16_array_string();
        }
        self.int16_array_string.value()
    }

    #[inline]
    pub unsafe fn int32_array_string(&self) -> InternalizedStringRef {
        if !self.int32_array_string.to_bool() {
            self.init_int32_array_string();
        }
        self.int32_array_string.value()
    }

    #[inline]
    pub unsafe fn int8_array_string(&self) -> InternalizedStringRef {
        if !self.int8_array_string.to_bool() {
            self.init_int8_array_string();
        }
        self.int8_array_string.value()
    }

    #[inline]
    pub unsafe fn nan_string(&self) -> InternalizedStringRef {
        if !self.nan_string_.to_bool() {
            self.init_nan_string();
        }
        self.nan_string_.value()
    }

    #[inline]
    pub unsafe fn uint16_array_string(&self) -> InternalizedStringRef {
        if !self.uint16_array_string.to_bool() {
            self.init_uint16_array_string();
        }
        self.uint16_array_string.value()
    }

    #[inline]
    pub unsafe fn uint32_array_string(&self) -> InternalizedStringRef {
        if !self.uint32_array_string.to_bool() {
            self.init_uint32_array_string();
        }
        self.uint32_array_string.value()
    }

    #[inline]
    pub unsafe fn uint8_array_string(&self) -> InternalizedStringRef {
        if !self.uint8_array_string.to_bool() {
            self.init_uint8_array_string();
        }
        self.uint8_array_string.value()
    }

    #[inline]
    pub unsafe fn uint8_clamped_array_string(&self) -> InternalizedStringRef {
        if !self.uint8_clamped_array_string.to_bool() {
            self.init_uint8_clamped_array_string();
        }
        self.uint8_clamped_array_string.value()
    }

    #[inline]
    pub unsafe fn async_resume_task_map(&self) -> MapRef {
        if !self.async_resume_task_map.to_bool() {
            self.init_async_resume_task_map();
        }
        self.async_resume_task_map.value()
    }

    #[inline]
    pub unsafe fn bigint_string(&self) -> InternalizedStringRef {
        if !self.bigint_string_.to_bool() {
            self.initbigint_string();
        }
        self.bigint_string_.value()
    }

    #[inline]
    pub unsafe fn boolean_map(&self) -> MapRef {
        if !self.boolean_map.to_bool() {
            self.init_boolean_map();
        }
        self.boolean_map.value()
    }

    #[inline]
    pub unsafe fn boolean_string(&self) -> InternalizedStringRef {
        if !self.boolean_string_.to_bool() {
            self.initboolean_string();
        }
        self.boolean_string_.value()
    }

    #[inline]
    pub unsafe fn done_string(&self) -> InternalizedStringRef {
        if !self.done_string.to_bool() {
            self.initdone_string();
        }
        self.done_string.value()
    }

    #[inline]
    pub unsafe fn eight_string(&self) -> InternalizedStringRef {
        if !self.eight_string.to_bool() {
            self.initeight_string();
        }
        self.eight_string.value()
    }

    #[inline]
    pub unsafe fn empty_fixed_array(&self) -> FixedArrayRef {
        if !self.empty_fixed_array.to_bool() {
            self.init_empty_fixed_array();
        }
        self.empty_fixed_array.value()
    }

    #[inline]
    pub unsafe fn empty_function_scope_info(&self) -> ScopeInfoRef {
        if !self.empty_function_scope_info.to_bool() {
            self.init_empty_function_scope_info();
        }
        self.empty_function_scope_info.value()
    }

    #[inline]
    pub unsafe fn empty_property_array(&self) -> HeapObjectRef {
        if !self.empty_property_array.to_bool() {
            self.init_empty_property_array();
        }
        self.empty_property_array.value()
    }

    #[inline]
    pub unsafe fn empty_scope_info(&self) -> ScopeInfoRef {
        if !self.empty_scope_info.to_bool() {
            self.init_empty_scope_info();
        }
        self.empty_scope_info.value()
    }

    #[inline]
    pub unsafe fn empty_slow_element_dictionary(&self) -> HeapObjectRef {
        if !self.empty_slow_element_dictionary.to_bool() {
            self.init_empty_slow_element_dictionary();
        }
        self.empty_slow_element_dictionary.value()
    }

    #[inline]
    pub unsafe fn empty_string(&self) -> InternalizedStringRef {
        if !self.empty_string.to_bool() {
            self.initempty_string();
        }
        self.empty_string.value()
    }

    #[inline]
    pub unsafe fn exec_string(&self) -> InternalizedStringRef {
        if !self.exec_string.to_bool() {
            self.initexec_string();
        }
        self.exec_string.value()
    }

    #[inline]
    pub unsafe fn false_string(&self) -> InternalizedStringRef {
        if !self.false_string.to_bool() {
            self.initfalse_string();
        }
        self.false_string.value()
    }

    #[inline]
    pub unsafe fn false_value(&self) -> HeapObjectRef {
        if !self.false_value.to_bool() {
            self.init_false_value();
        }
        self.false_value.value()
    }

    #[inline]
    pub unsafe fn five_string(&self) -> InternalizedStringRef {
        if !self.five_string.to_bool() {
            self.initfive_string();
        }
        self.five_string.value()
    }

    #[inline]
    pub unsafe fn fixed_array_map(&self) -> MapRef {
        if !self.fixed_array_map.to_bool() {
            self.init_fixed_array_map();
        }
        self.fixed_array_map.value()
    }

    #[inline]
    pub unsafe fn fixed_cow_array_map(&self) -> MapRef {
        if !self.fixed_cow_array_map.to_bool() {
            self.init_fixed_cow_array_map();
        }
        self.fixed_cow_array_map.value()
    }

    #[inline]
    pub unsafe fn fixed_double_array_map(&self) -> MapRef {
        if !self.fixed_double_array_map.to_bool() {
            self.init_fixed_double_array_map();
        }
        self.fixed_double_array_map.value()
    }

    #[inline]
    pub unsafe fn four_string(&self) -> InternalizedStringRef {
        if !self.four_string.to_bool() {
            self.initfour_string();
        }
        self.four_string.value()
    }

    #[inline]
    pub unsafe fn function_string(&self) -> InternalizedStringRef {
        if !self.function_string_.to_bool() {
            self.initfunction_string();
        }
        self.function_string_.value()
    }

    #[inline]
    pub unsafe fn get_string(&self) -> InternalizedStringRef {
        if !self.get_string.to_bool() {
            self.initget_string();
        }
        self.get_string.value()
    }

    #[inline]
    pub unsafe fn has_instance_symbol(&self) -> SymbolRef {
        if !self.has_instance_symbol.to_bool() {
            self.inithas_instance_symbol();
        }
        self.has_instance_symbol.value()
    }

    #[inline]
    pub unsafe fn heap_number_map(&self) -> MapRef {
        if !self.heap_number_map.to_bool() {
            self.init_heap_number_map();
        }
        self.heap_number_map.value()
    }

    #[inline]
    pub unsafe fn infinity_value(&self) -> HeapNumberRef {
        if !self.infinity_value.to_bool() {
            self.init_infinity_value();
        }
        self.infinity_value.value()
    }

    #[inline]
    pub unsafe fn iterator_symbol(&self) -> SymbolRef {
        if !self.iterator_symbol.to_bool() {
            self.inititerator_symbol();
        }
        self.iterator_symbol.value()
    }

    #[inline]
    pub unsafe fn length_string(&self) -> InternalizedStringRef {
        if !self.length_string.to_bool() {
            self.initlength_string();
        }
        self.length_string.value()
    }

    #[inline]
    pub unsafe fn many_closures_cell_map(&self) -> MapRef {
        if !self.many_closures_cell_map.to_bool() {
            self.init_many_closures_cell_map();
        }
        self.many_closures_cell_map.value()
    }

    #[inline]
    pub unsafe fn minus_infinity_value(&self) -> HeapNumberRef {
        if !self.minus_infinity_value.to_bool() {
            self.init_minus_infinity_value();
        }
        self.minus_infinity_value.value()
    }

    #[inline]
    pub unsafe fn name_dictionary_map(&self) -> MapRef {
        if !self.name_dictionary_map.to_bool() {
            self.init_name_dictionary_map();
        }
        self.name_dictionary_map.value()
    }

    #[inline]
    pub unsafe fn name_string(&self) -> InternalizedStringRef {
        if !self.name_string.to_bool() {
            self.initname_string();
        }
        self.name_string.value()
    }

    #[inline]
    pub unsafe fn nan_value(&self) -> HeapNumberRef {
        if !self.nan_value.to_bool() {
            self.init_nan_value();
        }
        self.nan_value.value()
    }

    #[inline]
    pub unsafe fn next_string(&self) -> InternalizedStringRef {
        if !self.next_string.to_bool() {
            self.initnext_string();
        }
        self.next_string.value()
    }

    #[inline]
    pub unsafe fn nine_string(&self) -> InternalizedStringRef {
        if !self.nine_string.to_bool() {
            self.initnine_string();
        }
        self.nine_string.value()
    }

    #[inline]
    pub unsafe fn null_map(&self) -> MapRef {
        if !self.null_map.to_bool() {
            self.init_null_map();
        }
        self.null_map.value()
    }

    #[inline]
    pub unsafe fn null_string(&self) -> InternalizedStringRef {
        if !self.null_string.to_bool() {
            self.initnull_string();
        }
        self.null_string.value()
    }

    #[inline]
    pub unsafe fn null_value(&self) -> HeapObjectRef {
        if !self.null_value.to_bool() {
            self.init_null_value();
        }
        self.null_value.value()
    }

    #[inline]
    pub unsafe fn number_string(&self) -> InternalizedStringRef {
        if !self.number_string_.to_bool() {
            self.initnumber_string();
        }
        self.number_string_.value()
    }

    #[inline]
    pub unsafe fn object_string(&self) -> InternalizedStringRef {
        if !self.object_string_.to_bool() {
            self.initobject_string();
        }
        self.object_string_.value()
    }

    #[inline]
    pub unsafe fn one_string(&self) -> InternalizedStringRef {
        if !self.one_string.to_bool() {
            self.initone_string();
        }
        self.one_string.value()
    }

    #[inline]
    pub unsafe fn property_array_map(&self) -> MapRef {
        if !self.property_array_map.to_bool() {
            self.init_property_array_map();
        }
        self.property_array_map.value()
    }

    #[inline]
    pub unsafe fn prototype_string(&self) -> InternalizedStringRef {
        if !self.prototype_string.to_bool() {
            self.initprototype_string();
        }
        self.prototype_string.value()
    }

    #[inline]
    pub unsafe fn set_string(&self) -> InternalizedStringRef {
        if !self.set_string_.to_bool() {
            self.initset_string();
        }
        self.set_string_.value()
    }

    #[inline]
    pub unsafe fn seven_string(&self) -> InternalizedStringRef {
        if !self.seven_string.to_bool() {
            self.initseven_string();
        }
        self.seven_string.value()
    }

    #[inline]
    pub unsafe fn six_string(&self) -> InternalizedStringRef {
        if !self.six_string.to_bool() {
            self.initsix_string();
        }
        self.six_string.value()
    }

    #[inline]
    pub unsafe fn sloppy_arguments_elements_map(&self) -> MapRef {
        if !self.sloppy_arguments_elements_map.to_bool() {
            self.init_sloppy_arguments_elements_map();
        }
        self.sloppy_arguments_elements_map.value()
    }

    #[inline]
    pub unsafe fn string_string(&self) -> InternalizedStringRef {
        if !self.string_string_.to_bool() {
            self.initstring_string();
        }
        self.string_string_.value()
    }

    #[inline]
    pub unsafe fn symbol_string(&self) -> InternalizedStringRef {
        if !self.symbol_string_.to_bool() {
            self.initsymbol_string();
        }
        self.symbol_string_.value()
    }

    #[inline]
    pub unsafe fn the_hole_value(&self) -> HeapObjectRef {
        if !self.the_hole_value.to_bool() {
            self.init_the_hole_value();
        }
        self.the_hole_value.value()
    }

    #[inline]
    pub unsafe fn then_string(&self) -> InternalizedStringRef {
        if !self.then_string.to_bool() {
            self.initthen_string();
        }
        self.then_string.value()
    }

    #[inline]
    pub unsafe fn three_string(&self) -> InternalizedStringRef {
        if !self.three_string.to_bool() {
            self.initthree_string();
        }
        self.three_string.value()
    }

    #[inline]
    pub unsafe fn true_string(&self) -> InternalizedStringRef {
        if !self.true_string.to_bool() {
            self.inittrue_string();
        }
        self.true_string.value()
    }

    #[inline]
    pub unsafe fn true_value(&self) -> HeapObjectRef {
        if !self.true_value.to_bool() {
            self.init_true_value();
        }
        self.true_value.value()
    }

    #[inline]
    pub unsafe fn two_string(&self) -> InternalizedStringRef {
        if !self.two_string.to_bool() {
            self.inittwo_string();
        }
        self.two_string.value()
    }

    #[inline]
    pub unsafe fn undefined_map(&self) -> MapRef {
        if !self.undefined_map.to_bool() {
            self.init_undefined_map();
        }
        self.undefined_map.value()
    }

    #[inline]
    pub unsafe fn undefined_string(&self) -> InternalizedStringRef {
        if !self.undefined_string.to_bool() {
            self.initundefined_string();
        }
        self.undefined_string.value()
    }

    #[inline]
    pub unsafe fn undefined_value(&self) -> HeapObjectRef {
        if !self.undefined_value.to_bool() {
            self.init_undefined_value();
        }
        self.undefined_value.value()
    }

    #[inline]
    pub unsafe fn uninitialized_heap_number_map(&self) -> MapRef {
        if !self.uninitialized_heap_number_map.to_bool() {
            self.init_uninitialized_heap_number_map();
        }
        self.uninitialized_heap_number_map.value()
    }

    #[inline]
    pub unsafe fn uninitialized_value(&self) -> HeapObjectRef {
        if !self.uninitialized_value.to_bool() {
            self.init_uninitialized_value();
        }
        self.uninitialized_value.value()
    }

    #[inline]
    pub unsafe fn value_string(&self) -> InternalizedStringRef {
        if !self.value_string.to_bool() {
            self.initvalue_string();
        }
        self.value_string.value()
    }

    #[inline]
    pub unsafe fn zero_string(&self) -> InternalizedStringRef {
        if !self.zero_string.to_bool() {
            self.initzero_string();
        }
        self.zero_string.value()
    }

    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn find_root_index(&self, object: HeapObjectRef) -> optional_2<RootIndex> {
        let raw_obj = object.object().deref_heap_object();
        let known_in_ro_space =
            raw_obj.base.is_in_main_cage_base() && raw_obj.base.ptr() as u32 <= crate::static_roots::LastAllocatedRoot;
        // No root constant is a JSReceiver, and no JSReceiver is in RO space.
        if !known_in_ro_space && object.is_js_receiver() {
            return optional_2::new();
        }
        let mut root_index = RootIndex::UndefinedValue;
        if self.root_index_map.lookup(raw_obj, root_index.p()) {
            return optional_2::from_value(root_index);
        }
        optional_2::new()
    }
}

impl RecursiveMutexGuardIfNeeded {
    #[inline(always)]
    pub unsafe fn construct(&self, local_isolate: Ptr<LocalIsolate>, mutex: Ptr<Mutex>, mutex_depth_address: Ptr<i32>) {
        self.m().mutex_depth_address = mutex_depth_address;
        self.m().initial_mutex_depth = *self.mutex_depth_address;
        self.mutex_guard.construct(local_isolate, mutex, self.initial_mutex_depth == 0);
        *self.mutex_depth_address.m() = (*self.mutex_depth_address).wrapping_add(1);
    }
}

impl MapUpdaterGuardIfNeeded {
    #[inline(always)]
    pub unsafe fn construct(&self, broker: Ptr<JSHeapBroker>) {
        RecursiveMutexGuardIfNeeded::construct(
            self,
            broker.local_isolate_or_isolate(),
            broker.isolate().map_updater_access(),
            broker.map_updater_mutex_depth.p(),
        );
    }
}

impl BoilerplateMigrationGuardIfNeeded {
    #[inline(always)]
    pub unsafe fn construct(&self, broker: Ptr<JSHeapBroker>) {
        RecursiveMutexGuardIfNeeded::construct(
            self,
            broker.local_isolate_or_isolate(),
            broker.isolate().boilerplate_migration_access(),
            broker.boilerplate_migration_mutex_depth.p(),
        );
    }
}

impl JSHeapBroker {
    pub unsafe fn increment_tracing_indentation(&self) {
        self.m().trace_indentation = self.trace_indentation.wrapping_add(1);
    }

    pub unsafe fn decrement_tracing_indentation(&self) {
        self.m().trace_indentation = self.trace_indentation.wrapping_sub(1);
    }

    pub unsafe fn construct_with_tracing_enabled(
        &self,
        isolate: Ptr<Isolate>,
        broker_zone: Ptr<Zone>,
        tracing_enabled: bool,
        code_kind: CodeKind,
    ) {
        self.m().isolate = isolate;
        self.m().cage_base = PtrComprCageBase::from_isolate(isolate);
        self.m().zone = broker_zone;
        self.m().target_native_context = OptionalNativeContextRef::new();
        self.m().refs =
            self.zone().make_refs_map(Self::MINIMAL_REFS_BUCKET_COUNT, rt::zeroed!(AddressMatcher), self.zone());
        rt::construct_array(self.recent_data.p().cast::<RecentData>(), rt::len(self.recent_data.p()), |e_1| {
            *e_1.m() = RecentData::new()
        });
        self.root_index_map.construct(isolate);
        self.m().mode = BrokerMode::Disabled;
        self.m().tracing_enabled = tracing_enabled;
        self.m().code_kind = code_kind;
        self.m().ph = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new();
        self.m().local_isolate = Ptr::null();
        self.m().trace_indentation = 0;
        self.m().js_function_cache_worklist = Ptr::null();
        self.m().is_draining_js_function_cache_worklist = false;
        self.feedback.construct(self.zone(), 0);
        self.property_access_infos.construct(self.zone(), 0);
        self.m().undefined_value = OptionalHeapObjectRef::new();
        self.m().the_hole_value = OptionalHeapObjectRef::new();
        self.m().null_value = OptionalHeapObjectRef::new();
        self.m().true_value = OptionalHeapObjectRef::new();
        self.m().false_value = OptionalHeapObjectRef::new();
        self.m().empty_string = OptionalInternalizedStringRef::new();
        self.m().prototype_string = OptionalInternalizedStringRef::new();
        self.m().name_string = OptionalInternalizedStringRef::new();
        self.m().length_string = OptionalInternalizedStringRef::new();
        self.m().byte_array_map = OptionalMapRef::new();
        self.m().fixed_array_map = OptionalMapRef::new();
        self.m().fixed_cow_array_map = OptionalMapRef::new();
        self.m().fixed_double_array_map = OptionalMapRef::new();
        self.m().hash_table_map = OptionalMapRef::new();
        self.m().symbol_map = OptionalMapRef::new();
        self.m().seq_one_byte_string_map = OptionalMapRef::new();
        self.m().internalized_one_byte_string_map = OptionalMapRef::new();
        self.m().shared_function_info_map = OptionalMapRef::new();
        self.m().cell_map = OptionalMapRef::new();
        self.m().global_property_cell_map = OptionalMapRef::new();
        self.m().heap_number_map = OptionalMapRef::new();
        self.m().transition_array_map = OptionalMapRef::new();
        self.m().property_array_map = OptionalMapRef::new();
        self.m().weak_fixed_array_map = OptionalMapRef::new();
        self.m().empty_enum_cache = OptionalHeapObjectRef::new();
        self.m().empty_scope_info = OptionalScopeInfoRef::new();
        self.m().empty_property_array = OptionalHeapObjectRef::new();
        self.m().empty_fixed_array = OptionalFixedArrayRef::new();
        self.m().empty_descriptor_array = OptionalDescriptorArrayRef::new();
        self.m().empty_weak_array_list = OptionalHeapObjectRef::new();
        self.m().invalid_prototype_validity_cell = OptionalCellRef::new();
        self.m().many_closures_cell = OptionalFeedbackCellRef::new();
        self.m().arguments_marker = OptionalHeapObjectRef::new();
        self.m().exception = OptionalHeapObjectRef::new();
        self.m().hash_table_hole_value = OptionalHeapObjectRef::new();
        self.m().optimized_out = OptionalHeapObjectRef::new();
        self.m().promise_hole_value = OptionalHeapObjectRef::new();
        self.m().property_cell_hole_value = OptionalHeapObjectRef::new();
        self.m().stale_register = OptionalHeapObjectRef::new();
        self.m().termination_exception = OptionalHeapObjectRef::new();
        self.m().tdz_hole_value = OptionalHeapObjectRef::new();
        self.m().uninitialized_value = OptionalHeapObjectRef::new();
        self.m().meta_map = OptionalMapRef::new();
        self.m().weak_homomorphic_fixed_array_map = OptionalMapRef::new();
        self.m().free_space_map = OptionalMapRef::new();
        self.m().one_pointer_filler_map = OptionalMapRef::new();
        self.m().two_pointer_filler_map = OptionalMapRef::new();
        self.m().accessor_info_map = OptionalMapRef::new();
        self.m().array_list_map = OptionalMapRef::new();
        self.m().bigint_map = OptionalMapRef::new();
        self.m().closure_feedback_cell_array_map = OptionalMapRef::new();
        self.m().context_cell_map = OptionalMapRef::new();
        self.m().coverage_info_map = OptionalMapRef::new();
        self.m().dictionary_template_info_map = OptionalMapRef::new();
        self.m().double_string_cache_map = OptionalMapRef::new();
        self.m().feedback_metadata_map = OptionalMapRef::new();
        self.m().feedback_vector_map = OptionalMapRef::new();
        self.m().foreign_map = OptionalMapRef::new();
        self.m().hash_seed_wrapper_map = OptionalMapRef::new();
        self.m().function_template_info_map = OptionalMapRef::new();
        self.m().global_dictionary_map = OptionalMapRef::new();
        self.m().interceptor_info_map = OptionalMapRef::new();
        self.m().many_closures_cell_map = OptionalMapRef::new();
        self.m().mega_dom_handler_map = OptionalMapRef::new();
        self.m().module_info_map = OptionalMapRef::new();
        self.m().name_dictionary_map = OptionalMapRef::new();
        self.m().name_to_index_hash_table_map = OptionalMapRef::new();
        self.m().no_closures_cell_map = OptionalMapRef::new();
        self.m().number_dictionary_map = OptionalMapRef::new();
        self.m().object_boilerplate_description_map = OptionalMapRef::new();
        self.m().object_template_info_map = OptionalMapRef::new();
        self.m().one_closure_cell_map = OptionalMapRef::new();
        self.m().ordered_hash_map_map = OptionalMapRef::new();
        self.m().ordered_hash_set_map = OptionalMapRef::new();
        self.m().ordered_name_dictionary_map = OptionalMapRef::new();
        self.m().preparse_data_map = OptionalMapRef::new();
        self.m().regexp_match_info_map = OptionalMapRef::new();
        self.m().registered_symbol_table_map = OptionalMapRef::new();
        self.m().scope_info_map = OptionalMapRef::new();
        self.m().script_context_table_map = OptionalMapRef::new();
        self.m().sloppy_arguments_elements_map = OptionalMapRef::new();
        self.m().simple_name_dictionary_map = OptionalMapRef::new();
        self.m().simple_number_dictionary_map = OptionalMapRef::new();
        self.m().small_ordered_hash_map_map = OptionalMapRef::new();
        self.m().small_ordered_hash_set_map = OptionalMapRef::new();
        self.m().small_ordered_name_dictionary_map = OptionalMapRef::new();
        self.m().source_text_module_map = OptionalMapRef::new();
        self.m().swiss_name_dictionary_map = OptionalMapRef::new();
        self.m().synthetic_module_map = OptionalMapRef::new();
        self.m().wasm_func_ref_map = OptionalMapRef::new();
        self.m().wasm_null_map = OptionalMapRef::new();
        self.m().wasm_resume_data_map = OptionalMapRef::new();
        self.m().wasm_continuation_object_map = OptionalMapRef::new();
        self.m().wasm_stack_object_map = OptionalMapRef::new();
        self.m().wasm_type_info_map = OptionalMapRef::new();
        self.m().weak_array_list_map = OptionalMapRef::new();
        self.m().ephemeron_hash_table_map = OptionalMapRef::new();
        self.m().embedder_data_array_map = OptionalMapRef::new();
        self.m().weak_cell_map = OptionalMapRef::new();
        self.m().uninitialized_heap_number_map = OptionalMapRef::new();
        self.m().atom_regexp_data_map = OptionalMapRef::new();
        self.m().code_map = OptionalMapRef::new();
        self.m().debug_info_map = OptionalMapRef::new();
        self.m().instruction_stream_map = OptionalMapRef::new();
        self.m().interpreter_data_map = OptionalMapRef::new();
        self.m().ir_regexp_data_map = OptionalMapRef::new();
        self.m().protected_fixed_array_map = OptionalMapRef::new();
        self.m().protected_weak_fixed_array_map = OptionalMapRef::new();
        self.m().regexp_data_map = OptionalMapRef::new();
        self.m().shared_function_info_wrapper_map = OptionalMapRef::new();
        self.m().trusted_foreign_map = OptionalMapRef::new();
        self.m().trusted_weak_fixed_array_map = OptionalMapRef::new();
        self.m().wasm_capi_function_data_map = OptionalMapRef::new();
        self.m().wasm_dispatch_table_map = OptionalMapRef::new();
        self.m().wasm_dispatch_table_for_imports_map = OptionalMapRef::new();
        self.m().wasm_exported_function_data_map = OptionalMapRef::new();
        self.m().wasm_import_data_map = OptionalMapRef::new();
        self.m().wasm_internal_function_map = OptionalMapRef::new();
        self.m().wasm_suspender_object_map = OptionalMapRef::new();
        self.m().wasm_trusted_instance_data_map = OptionalMapRef::new();
        self.m().bytecode_array_map = OptionalMapRef::new();
        self.m().trusted_byte_array_map = OptionalMapRef::new();
        self.m().trusted_fixed_array_map = OptionalMapRef::new();
        self.m().uncompiled_data_without_preparse_data_map = OptionalMapRef::new();
        self.m().uncompiled_data_with_preparse_data_map = OptionalMapRef::new();
        self.m().uncompiled_data_without_preparse_data_with_job_map = OptionalMapRef::new();
        self.m().uncompiled_data_with_preparse_data_and_job_map = OptionalMapRef::new();
        self.m().seq_two_byte_string_map = OptionalMapRef::new();
        self.m().cons_two_byte_string_map = OptionalMapRef::new();
        self.m().cons_one_byte_string_map = OptionalMapRef::new();
        self.m().thin_two_byte_string_map = OptionalMapRef::new();
        self.m().thin_one_byte_string_map = OptionalMapRef::new();
        self.m().sliced_two_byte_string_map = OptionalMapRef::new();
        self.m().sliced_one_byte_string_map = OptionalMapRef::new();
        self.m().external_two_byte_string_map = OptionalMapRef::new();
        self.m().external_one_byte_string_map = OptionalMapRef::new();
        self.m().internalized_two_byte_string_map = OptionalMapRef::new();
        self.m().external_internalized_two_byte_string_map = OptionalMapRef::new();
        self.m().external_internalized_one_byte_string_map = OptionalMapRef::new();
        self.m().uncached_external_internalized_two_byte_string_map = OptionalMapRef::new();
        self.m().uncached_external_internalized_one_byte_string_map = OptionalMapRef::new();
        self.m().uncached_external_two_byte_string_map = OptionalMapRef::new();
        self.m().uncached_external_one_byte_string_map = OptionalMapRef::new();
        self.m().shared_seq_one_byte_string_map = OptionalMapRef::new();
        self.m().shared_seq_two_byte_string_map = OptionalMapRef::new();
        self.m().shared_external_one_byte_string_map = OptionalMapRef::new();
        self.m().shared_external_two_byte_string_map = OptionalMapRef::new();
        self.m().shared_uncached_external_one_byte_string_map = OptionalMapRef::new();
        self.m().shared_uncached_external_two_byte_string_map = OptionalMapRef::new();
        self.m().undefined_map = OptionalMapRef::new();
        self.m().null_map = OptionalMapRef::new();
        self.m().boolean_map = OptionalMapRef::new();
        self.m().hole_map = OptionalMapRef::new();
        self.m().descriptor_array_map = OptionalMapRef::new();
        self.m().on_heap_basic_block_profiler_data_map = OptionalMapRef::new();
        self.m().turbofan_bitset_type_map = OptionalMapRef::new();
        self.m().turbofan_union_type_map = OptionalMapRef::new();
        self.m().turbofan_range_type_map = OptionalMapRef::new();
        self.m().turbofan_heap_constant_type_map = OptionalMapRef::new();
        self.m().turbofan_other_number_constant_type_map = OptionalMapRef::new();
        self.m().turboshaft_word32range_type_map = OptionalMapRef::new();
        self.m().turboshaft_word32set_type_map = OptionalMapRef::new();
        self.m().turboshaft_word64range_type_map = OptionalMapRef::new();
        self.m().turboshaft_word64set_type_map = OptionalMapRef::new();
        self.m().turboshaft_float64range_type_map = OptionalMapRef::new();
        self.m().turboshaft_float64set_type_map = OptionalMapRef::new();
        self.m().sort_state_map = OptionalMapRef::new();
        self.m().wasm_fast_api_call_data_map = OptionalMapRef::new();
        self.m().wasm_string_view_iter_map = OptionalMapRef::new();
        self.m().empty_byte_array = OptionalHeapObjectRef::new();
        self.m().empty_object_boilerplate_description = OptionalObjectBoilerplateDescriptionRef::new();
        self.m().empty_array_boilerplate_description = OptionalArrayBoilerplateDescriptionRef::new();
        self.m().empty_closure_feedback_cell_array = OptionalHeapObjectRef::new();
        self.m().empty_slow_element_dictionary = OptionalHeapObjectRef::new();
        self.m().empty_ordered_hash_map = OptionalHeapObjectRef::new();
        self.m().empty_ordered_hash_set = OptionalHeapObjectRef::new();
        self.m().empty_feedback_metadata = OptionalHeapObjectRef::new();
        self.m().empty_property_dictionary = OptionalHeapObjectRef::new();
        self.m().empty_ordered_property_dictionary = OptionalHeapObjectRef::new();
        self.m().empty_swiss_property_dictionary = OptionalHeapObjectRef::new();
        self.m().noop_named_interceptor_info = OptionalHeapObjectRef::new();
        self.m().noop_indexed_interceptor_info = OptionalHeapObjectRef::new();
        self.m().empty_array_list = OptionalHeapObjectRef::new();
        self.m().empty_weak_fixed_array = OptionalHeapObjectRef::new();
        self.m().nan_value = OptionalHeapNumberRef::new();
        self.m().undefined_nan_value = OptionalHeapNumberRef::new();
        self.m().hole_nan_value = OptionalHeapNumberRef::new();
        self.m().infinity_value = OptionalHeapNumberRef::new();
        self.m().minus_zero_value = OptionalHeapNumberRef::new();
        self.m().minus_infinity_value = OptionalHeapNumberRef::new();
        self.m().max_safe_integer = OptionalHeapNumberRef::new();
        self.m().max_uint_32 = OptionalHeapNumberRef::new();
        self.m().smi_min_value = OptionalHeapNumberRef::new();
        self.m().smi_max_value_plus_one = OptionalHeapNumberRef::new();
        self.m().self_reference_marker = OptionalHeapObjectRef::new();
        self.m().basic_block_counters_marker = OptionalHeapObjectRef::new();
        self.m().global_this_binding_scope_info = OptionalScopeInfoRef::new();
        self.m().empty_function_scope_info = OptionalScopeInfoRef::new();
        self.m().native_scope_info = OptionalScopeInfoRef::new();
        self.m().shadow_realm_scope_info = OptionalScopeInfoRef::new();
        self.m().empty_symbol_table = OptionalHeapObjectRef::new();
        self.m().undefined_context_cell = OptionalContextCellRef::new();
        self.m().hash_seed = OptionalHeapObjectRef::new();
        self.m().preallocated_number_string_table = OptionalFixedArrayRef::new();
        self.m().wasm_null = OptionalHeapObjectRef::new();
        self.m().enumerable_string = OptionalInternalizedStringRef::new();
        self.m().configurable_string = OptionalInternalizedStringRef::new();
        self.m().value_string = OptionalInternalizedStringRef::new();
        self.m().writable_string = OptionalInternalizedStringRef::new();
        self.m().adopt_text_string = OptionalInternalizedStringRef::new();
        self.m().approximately_sign_string = OptionalInternalizedStringRef::new();
        self.m().base_name_string = OptionalInternalizedStringRef::new();
        self.m().accounting_string = OptionalInternalizedStringRef::new();
        self.m().break_type_string = OptionalInternalizedStringRef::new();
        self.m().calendars_string = OptionalInternalizedStringRef::new();
        self.m().cardinal_string = OptionalInternalizedStringRef::new();
        self.m().case_first_string = OptionalInternalizedStringRef::new();
        self.m().ceil_string = OptionalInternalizedStringRef::new();
        self.m().compare_string = OptionalInternalizedStringRef::new();
        self.m().collation_string = OptionalInternalizedStringRef::new();
        self.m().collations_string = OptionalInternalizedStringRef::new();
        self.m().compact_string = OptionalInternalizedStringRef::new();
        self.m().compact_display_string = OptionalInternalizedStringRef::new();
        self.m().currency_string = OptionalInternalizedStringRef::new();
        self.m().currency_display_string = OptionalInternalizedStringRef::new();
        self.m().currency_sign_string = OptionalInternalizedStringRef::new();
        self.m().date_style_string = OptionalInternalizedStringRef::new();
        self.m().date_time_field_string = OptionalInternalizedStringRef::new();
        self.m().day_period_string = OptionalInternalizedStringRef::new();
        self.m().days_display_string = OptionalInternalizedStringRef::new();
        self.m().decimal_string = OptionalInternalizedStringRef::new();
        self.m().dialect_string = OptionalInternalizedStringRef::new();
        self.m().digital_string = OptionalInternalizedStringRef::new();
        self.m().end_range_string = OptionalInternalizedStringRef::new();
        self.m().engineering_string = OptionalInternalizedStringRef::new();
        self.m().except_zero_string = OptionalInternalizedStringRef::new();
        self.m().expand_string = OptionalInternalizedStringRef::new();
        self.m().exponent_integer_string = OptionalInternalizedStringRef::new();
        self.m().exponent_minus_sign_string = OptionalInternalizedStringRef::new();
        self.m().exponent_separator_string = OptionalInternalizedStringRef::new();
        self.m().fallback_string = OptionalInternalizedStringRef::new();
        self.m().first_string = OptionalInternalizedStringRef::new();
        self.m().first_day_string = OptionalInternalizedStringRef::new();
        self.m().first_day_of_week_string = OptionalInternalizedStringRef::new();
        self.m().floor_string = OptionalInternalizedStringRef::new();
        self.m().format_string = OptionalInternalizedStringRef::new();
        self.m().format_matcher_string = OptionalInternalizedStringRef::new();
        self.m().fraction_string = OptionalInternalizedStringRef::new();
        self.m().fractional_digits_string = OptionalInternalizedStringRef::new();
        self.m().fractional_second_string = OptionalInternalizedStringRef::new();
        self.m().full_string = OptionalInternalizedStringRef::new();
        self.m().granularity_string = OptionalInternalizedStringRef::new();
        self.m().grapheme_string = OptionalInternalizedStringRef::new();
        self.m().group_string = OptionalInternalizedStringRef::new();
        self.m().h11_string = OptionalInternalizedStringRef::new();
        self.m().h12_string = OptionalInternalizedStringRef::new();
        self.m().h23_string = OptionalInternalizedStringRef::new();
        self.m().h24_string = OptionalInternalizedStringRef::new();
        self.m().half_ceil_string = OptionalInternalizedStringRef::new();
        self.m().half_even_string = OptionalInternalizedStringRef::new();
        self.m().half_expand_string = OptionalInternalizedStringRef::new();
        self.m().half_floor_string = OptionalInternalizedStringRef::new();
        self.m().half_trunc_string = OptionalInternalizedStringRef::new();
        self.m().hour12_string = OptionalInternalizedStringRef::new();
        self.m().hour_cycle_string = OptionalInternalizedStringRef::new();
        self.m().hour_cycles_string = OptionalInternalizedStringRef::new();
        self.m().hours_display_string = OptionalInternalizedStringRef::new();
        self.m().ideo_string = OptionalInternalizedStringRef::new();
        self.m().ignore_punctuation_string = OptionalInternalizedStringRef::new();
        self.m().invalid_date_string = OptionalInternalizedStringRef::new();
        self.m().integer_string = OptionalInternalizedStringRef::new();
        self.m().is_word_like_string = OptionalInternalizedStringRef::new();
        self.m().kana_string = OptionalInternalizedStringRef::new();
        self.m().language_string = OptionalInternalizedStringRef::new();
        self.m().language_display_string = OptionalInternalizedStringRef::new();
        self.m().less_precision_string = OptionalInternalizedStringRef::new();
        self.m().letter_string = OptionalInternalizedStringRef::new();
        self.m().list_string = OptionalInternalizedStringRef::new();
        self.m().literal_string = OptionalInternalizedStringRef::new();
        self.m().locale_string = OptionalInternalizedStringRef::new();
        self.m().locale_matcher_string = OptionalInternalizedStringRef::new();
        self.m().loose_string = OptionalInternalizedStringRef::new();
        self.m().lower_string = OptionalInternalizedStringRef::new();
        self.m().ltr_string = OptionalInternalizedStringRef::new();
        self.m().maximum_fraction_digits_string = OptionalInternalizedStringRef::new();
        self.m().maximum_significant_digits_string = OptionalInternalizedStringRef::new();
        self.m().microseconds_display_string = OptionalInternalizedStringRef::new();
        self.m().milliseconds_display_string = OptionalInternalizedStringRef::new();
        self.m().min2_string = OptionalInternalizedStringRef::new();
        self.m().minimal_days_string = OptionalInternalizedStringRef::new();
        self.m().minimum_fraction_digits_string = OptionalInternalizedStringRef::new();
        self.m().minimum_integer_digits_string = OptionalInternalizedStringRef::new();
        self.m().minimum_significant_digits_string = OptionalInternalizedStringRef::new();
        self.m().minus_0 = OptionalInternalizedStringRef::new();
        self.m().minus_sign_string = OptionalInternalizedStringRef::new();
        self.m().minutes_display_string = OptionalInternalizedStringRef::new();
        self.m().months_display_string = OptionalInternalizedStringRef::new();
        self.m().more_precision_string = OptionalInternalizedStringRef::new();
        self.m().nan_string = OptionalInternalizedStringRef::new();
        self.m().nanoseconds_display_string = OptionalInternalizedStringRef::new();
        self.m().narrow_symbol_string = OptionalInternalizedStringRef::new();
        self.m().negative_string = OptionalInternalizedStringRef::new();
        self.m().never_string = OptionalInternalizedStringRef::new();
        self.m().none_string = OptionalInternalizedStringRef::new();
        self.m().notation_string = OptionalInternalizedStringRef::new();
        self.m().normal_string = OptionalInternalizedStringRef::new();
        self.m().numbering_system_string = OptionalInternalizedStringRef::new();
        self.m().numbering_systems_string = OptionalInternalizedStringRef::new();
        self.m().numeric_string = OptionalInternalizedStringRef::new();
        self.m().ordinal_string = OptionalInternalizedStringRef::new();
        self.m().percent_sign_string = OptionalInternalizedStringRef::new();
        self.m().plus_sign_string = OptionalInternalizedStringRef::new();
        self.m().quarter_string = OptionalInternalizedStringRef::new();
        self.m().region_string = OptionalInternalizedStringRef::new();
        self.m().related_year_string = OptionalInternalizedStringRef::new();
        self.m().rounding_priority_string = OptionalInternalizedStringRef::new();
        self.m().rtl_string = OptionalInternalizedStringRef::new();
        self.m().scientific_string = OptionalInternalizedStringRef::new();
        self.m().seconds_display_string = OptionalInternalizedStringRef::new();
        self.m().segment_string = OptionalInternalizedStringRef::new();
        self.m().segment_iterator_string = OptionalInternalizedStringRef::new();
        self.m().segments_string = OptionalInternalizedStringRef::new();
        self.m().sensitivity_string = OptionalInternalizedStringRef::new();
        self.m().sep_string = OptionalInternalizedStringRef::new();
        self.m().shared_string = OptionalInternalizedStringRef::new();
        self.m().sign_display_string = OptionalInternalizedStringRef::new();
        self.m().standard_string = OptionalInternalizedStringRef::new();
        self.m().start_range_string = OptionalInternalizedStringRef::new();
        self.m().strict_string = OptionalInternalizedStringRef::new();
        self.m().strip_if_integer_string = OptionalInternalizedStringRef::new();
        self.m().style_string = OptionalInternalizedStringRef::new();
        self.m().term_string = OptionalInternalizedStringRef::new();
        self.m().text_info_string = OptionalInternalizedStringRef::new();
        self.m().time_style_string = OptionalInternalizedStringRef::new();
        self.m().time_zones_string = OptionalInternalizedStringRef::new();
        self.m().trailing_zero_display_string = OptionalInternalizedStringRef::new();
        self.m().trunc_string = OptionalInternalizedStringRef::new();
        self.m().two_digit_string = OptionalInternalizedStringRef::new();
        self.m().type_string = OptionalInternalizedStringRef::new();
        self.m().unknown_string = OptionalInternalizedStringRef::new();
        self.m().upper_string = OptionalInternalizedStringRef::new();
        self.m().usage_string = OptionalInternalizedStringRef::new();
        self.m().use_grouping_string = OptionalInternalizedStringRef::new();
        self.m().unit_display_string = OptionalInternalizedStringRef::new();
        self.m().variants_string = OptionalInternalizedStringRef::new();
        self.m().weekday_string = OptionalInternalizedStringRef::new();
        self.m().weekend_string = OptionalInternalizedStringRef::new();
        self.m().weeks_display_string = OptionalInternalizedStringRef::new();
        self.m().week_info_string = OptionalInternalizedStringRef::new();
        self.m().year_name_string = OptionalInternalizedStringRef::new();
        self.m().years_display_string = OptionalInternalizedStringRef::new();
        self.m().ascii_nul_string = OptionalInternalizedStringRef::new();
        self.m().ascii_soh_string = OptionalInternalizedStringRef::new();
        self.m().ascii_stx_string = OptionalInternalizedStringRef::new();
        self.m().ascii_etx_string = OptionalInternalizedStringRef::new();
        self.m().ascii_eot_string = OptionalInternalizedStringRef::new();
        self.m().ascii_enq_string = OptionalInternalizedStringRef::new();
        self.m().ascii_ack_string = OptionalInternalizedStringRef::new();
        self.m().ascii_bel_string = OptionalInternalizedStringRef::new();
        self.m().ascii_bs_string = OptionalInternalizedStringRef::new();
        self.m().ascii_ht_string = OptionalInternalizedStringRef::new();
        self.m().ascii_lf_string = OptionalInternalizedStringRef::new();
        self.m().ascii_vt_string = OptionalInternalizedStringRef::new();
        self.m().ascii_ff_string = OptionalInternalizedStringRef::new();
        self.m().ascii_cr_string = OptionalInternalizedStringRef::new();
        self.m().ascii_so_string = OptionalInternalizedStringRef::new();
        self.m().ascii_si_string = OptionalInternalizedStringRef::new();
        self.m().ascii_dle_string = OptionalInternalizedStringRef::new();
        self.m().ascii_dc1_string = OptionalInternalizedStringRef::new();
        self.m().ascii_dc2_string = OptionalInternalizedStringRef::new();
        self.m().ascii_dc3_string = OptionalInternalizedStringRef::new();
        self.m().ascii_dc4_string = OptionalInternalizedStringRef::new();
        self.m().ascii_nak_string = OptionalInternalizedStringRef::new();
        self.m().ascii_syn_string = OptionalInternalizedStringRef::new();
        self.m().ascii_etb_string = OptionalInternalizedStringRef::new();
        self.m().ascii_can_string = OptionalInternalizedStringRef::new();
        self.m().ascii_em_string = OptionalInternalizedStringRef::new();
        self.m().ascii_sub_string = OptionalInternalizedStringRef::new();
        self.m().ascii_esc_string = OptionalInternalizedStringRef::new();
        self.m().ascii_fs_string = OptionalInternalizedStringRef::new();
        self.m().ascii_gs_string = OptionalInternalizedStringRef::new();
        self.m().ascii_rs_string = OptionalInternalizedStringRef::new();
        self.m().ascii_us_string = OptionalInternalizedStringRef::new();
        self.m().space_string = OptionalInternalizedStringRef::new();
        self.m().exclamation_mark_string = OptionalInternalizedStringRef::new();
        self.m().double_quotes_string = OptionalInternalizedStringRef::new();
        self.m().hash_string = OptionalInternalizedStringRef::new();
        self.m().dollar_string = OptionalInternalizedStringRef::new();
        self.m().percent_sign_string_ = OptionalInternalizedStringRef::new();
        self.m().ampersand_string = OptionalInternalizedStringRef::new();
        self.m().single_quote_string = OptionalInternalizedStringRef::new();
        self.m().open_parenthesis_string = OptionalInternalizedStringRef::new();
        self.m().close_parenthesis_string = OptionalInternalizedStringRef::new();
        self.m().asterisk_string = OptionalInternalizedStringRef::new();
        self.m().plus_string = OptionalInternalizedStringRef::new();
        self.m().comma_string = OptionalInternalizedStringRef::new();
        self.m().minus_string = OptionalInternalizedStringRef::new();
        self.m().dot_string = OptionalInternalizedStringRef::new();
        self.m().slash_string = OptionalInternalizedStringRef::new();
        self.m().zero_string = OptionalInternalizedStringRef::new();
        self.m().one_string = OptionalInternalizedStringRef::new();
        self.m().two_string = OptionalInternalizedStringRef::new();
        self.m().three_string = OptionalInternalizedStringRef::new();
        self.m().four_string = OptionalInternalizedStringRef::new();
        self.m().five_string = OptionalInternalizedStringRef::new();
        self.m().six_string = OptionalInternalizedStringRef::new();
        self.m().seven_string = OptionalInternalizedStringRef::new();
        self.m().eight_string = OptionalInternalizedStringRef::new();
        self.m().nine_string = OptionalInternalizedStringRef::new();
        self.m().colon_string = OptionalInternalizedStringRef::new();
        self.m().semicolon_string = OptionalInternalizedStringRef::new();
        self.m().less_than_string = OptionalInternalizedStringRef::new();
        self.m().equals_string = OptionalInternalizedStringRef::new();
        self.m().greater_than_string = OptionalInternalizedStringRef::new();
        self.m().question_mark_string = OptionalInternalizedStringRef::new();
        self.m().at_sign_string = OptionalInternalizedStringRef::new();
        self.m().a_string = OptionalInternalizedStringRef::new();
        self.m().b_string = OptionalInternalizedStringRef::new();
        self.m().c_string = OptionalInternalizedStringRef::new();
        self.m().d_string = OptionalInternalizedStringRef::new();
        self.m().e_string = OptionalInternalizedStringRef::new();
        self.m().f_string = OptionalInternalizedStringRef::new();
        self.m().g_string = OptionalInternalizedStringRef::new();
        self.m().h_string = OptionalInternalizedStringRef::new();
        self.m().i_string = OptionalInternalizedStringRef::new();
        self.m().j_string = OptionalInternalizedStringRef::new();
        self.m().k_string = OptionalInternalizedStringRef::new();
        self.m().l_string = OptionalInternalizedStringRef::new();
        self.m().m_string = OptionalInternalizedStringRef::new();
        self.m().n_string = OptionalInternalizedStringRef::new();
        self.m().o_string = OptionalInternalizedStringRef::new();
        self.m().p_string = OptionalInternalizedStringRef::new();
        self.m().q_string = OptionalInternalizedStringRef::new();
        self.m().r_string = OptionalInternalizedStringRef::new();
        self.m().s_string = OptionalInternalizedStringRef::new();
        self.m().t_string = OptionalInternalizedStringRef::new();
        self.m().u_string = OptionalInternalizedStringRef::new();
        self.m().v_string = OptionalInternalizedStringRef::new();
        self.m().w_string = OptionalInternalizedStringRef::new();
        self.m().x_string = OptionalInternalizedStringRef::new();
        self.m().y_string = OptionalInternalizedStringRef::new();
        self.m().z_string = OptionalInternalizedStringRef::new();
        self.m().open_bracket_string = OptionalInternalizedStringRef::new();
        self.m().backslash_string = OptionalInternalizedStringRef::new();
        self.m().close_bracket_string = OptionalInternalizedStringRef::new();
        self.m().caret_string = OptionalInternalizedStringRef::new();
        self.m().underscore_string = OptionalInternalizedStringRef::new();
        self.m().backtick_string = OptionalInternalizedStringRef::new();
        self.m().a_string_ = OptionalInternalizedStringRef::new();
        self.m().b_string_ = OptionalInternalizedStringRef::new();
        self.m().c_string_ = OptionalInternalizedStringRef::new();
        self.m().d_string_ = OptionalInternalizedStringRef::new();
        self.m().e_string_ = OptionalInternalizedStringRef::new();
        self.m().f_string_ = OptionalInternalizedStringRef::new();
        self.m().g_string_ = OptionalInternalizedStringRef::new();
        self.m().h_string_ = OptionalInternalizedStringRef::new();
        self.m().i_string_ = OptionalInternalizedStringRef::new();
        self.m().j_string_ = OptionalInternalizedStringRef::new();
        self.m().k_string_ = OptionalInternalizedStringRef::new();
        self.m().l_string_ = OptionalInternalizedStringRef::new();
        self.m().m_string_ = OptionalInternalizedStringRef::new();
        self.m().n_string_ = OptionalInternalizedStringRef::new();
        self.m().o_string_ = OptionalInternalizedStringRef::new();
        self.m().p_string_ = OptionalInternalizedStringRef::new();
        self.m().q_string_ = OptionalInternalizedStringRef::new();
        self.m().r_string_ = OptionalInternalizedStringRef::new();
        self.m().s_string_ = OptionalInternalizedStringRef::new();
        self.m().t_string_ = OptionalInternalizedStringRef::new();
        self.m().u_string_ = OptionalInternalizedStringRef::new();
        self.m().v_string_ = OptionalInternalizedStringRef::new();
        self.m().w_string_ = OptionalInternalizedStringRef::new();
        self.m().x_string_ = OptionalInternalizedStringRef::new();
        self.m().y_string_ = OptionalInternalizedStringRef::new();
        self.m().z_string_ = OptionalInternalizedStringRef::new();
        self.m().open_brace_string = OptionalInternalizedStringRef::new();
        self.m().pipe_string = OptionalInternalizedStringRef::new();
        self.m().close_brace_string = OptionalInternalizedStringRef::new();
        self.m().tilde_string = OptionalInternalizedStringRef::new();
        self.m().ascii_del_string = OptionalInternalizedStringRef::new();
        self.m().latin1_80_string = OptionalInternalizedStringRef::new();
        self.m().latin1_81_string = OptionalInternalizedStringRef::new();
        self.m().latin1_82_string = OptionalInternalizedStringRef::new();
        self.m().latin1_83_string = OptionalInternalizedStringRef::new();
        self.m().latin1_84_string = OptionalInternalizedStringRef::new();
        self.m().latin1_85_string = OptionalInternalizedStringRef::new();
        self.m().latin1_86_string = OptionalInternalizedStringRef::new();
        self.m().latin1_87_string = OptionalInternalizedStringRef::new();
        self.m().latin1_88_string = OptionalInternalizedStringRef::new();
        self.m().latin1_89_string = OptionalInternalizedStringRef::new();
        self.m().latin1_8a_string = OptionalInternalizedStringRef::new();
        self.m().latin1_8b_string = OptionalInternalizedStringRef::new();
        self.m().latin1_8c_string = OptionalInternalizedStringRef::new();
        self.m().latin1_8d_string = OptionalInternalizedStringRef::new();
        self.m().latin1_8e_string = OptionalInternalizedStringRef::new();
        self.m().latin1_8f_string = OptionalInternalizedStringRef::new();
        self.m().latin1_90_string = OptionalInternalizedStringRef::new();
        self.m().latin1_91_string = OptionalInternalizedStringRef::new();
        self.m().latin1_92_string = OptionalInternalizedStringRef::new();
        self.m().latin1_93_string = OptionalInternalizedStringRef::new();
        self.m().latin1_94_string = OptionalInternalizedStringRef::new();
        self.m().latin1_95_string = OptionalInternalizedStringRef::new();
        self.m().latin1_96_string = OptionalInternalizedStringRef::new();
        self.m().latin1_97_string = OptionalInternalizedStringRef::new();
        self.m().latin1_98_string = OptionalInternalizedStringRef::new();
        self.m().latin1_99_string = OptionalInternalizedStringRef::new();
        self.m().latin1_9a_string = OptionalInternalizedStringRef::new();
        self.m().latin1_9b_string = OptionalInternalizedStringRef::new();
        self.m().latin1_9c_string = OptionalInternalizedStringRef::new();
        self.m().latin1_9d_string = OptionalInternalizedStringRef::new();
        self.m().latin1_9e_string = OptionalInternalizedStringRef::new();
        self.m().latin1_9f_string = OptionalInternalizedStringRef::new();
        self.m().latin1_a0_string = OptionalInternalizedStringRef::new();
        self.m().latin1_a1_string = OptionalInternalizedStringRef::new();
        self.m().latin1_a2_string = OptionalInternalizedStringRef::new();
        self.m().latin1_a3_string = OptionalInternalizedStringRef::new();
        self.m().latin1_a4_string = OptionalInternalizedStringRef::new();
        self.m().latin1_a5_string = OptionalInternalizedStringRef::new();
        self.m().latin1_a6_string = OptionalInternalizedStringRef::new();
        self.m().latin1_a7_string = OptionalInternalizedStringRef::new();
        self.m().latin1_a8_string = OptionalInternalizedStringRef::new();
        self.m().latin1_a9_string = OptionalInternalizedStringRef::new();
        self.m().latin1_aa_string = OptionalInternalizedStringRef::new();
        self.m().latin1_ab_string = OptionalInternalizedStringRef::new();
        self.m().latin1_ac_string = OptionalInternalizedStringRef::new();
        self.m().latin1_ad_string = OptionalInternalizedStringRef::new();
        self.m().latin1_ae_string = OptionalInternalizedStringRef::new();
        self.m().latin1_af_string = OptionalInternalizedStringRef::new();
        self.m().latin1_b0_string = OptionalInternalizedStringRef::new();
        self.m().latin1_b1_string = OptionalInternalizedStringRef::new();
        self.m().latin1_b2_string = OptionalInternalizedStringRef::new();
        self.m().latin1_b3_string = OptionalInternalizedStringRef::new();
        self.m().latin1_b4_string = OptionalInternalizedStringRef::new();
        self.m().latin1_b5_string = OptionalInternalizedStringRef::new();
        self.m().latin1_b6_string = OptionalInternalizedStringRef::new();
        self.m().latin1_b7_string = OptionalInternalizedStringRef::new();
        self.m().latin1_b8_string = OptionalInternalizedStringRef::new();
        self.m().latin1_b9_string = OptionalInternalizedStringRef::new();
        self.m().latin1_ba_string = OptionalInternalizedStringRef::new();
        self.m().latin1_bb_string = OptionalInternalizedStringRef::new();
        self.m().latin1_bc_string = OptionalInternalizedStringRef::new();
        self.m().latin1_bd_string = OptionalInternalizedStringRef::new();
        self.m().latin1_be_string = OptionalInternalizedStringRef::new();
        self.m().latin1_bf_string = OptionalInternalizedStringRef::new();
        self.m().latin1_c0_string = OptionalInternalizedStringRef::new();
        self.m().latin1_c1_string = OptionalInternalizedStringRef::new();
        self.m().latin1_c2_string = OptionalInternalizedStringRef::new();
        self.m().latin1_c3_string = OptionalInternalizedStringRef::new();
        self.m().latin1_c4_string = OptionalInternalizedStringRef::new();
        self.m().latin1_c5_string = OptionalInternalizedStringRef::new();
        self.m().latin1_c6_string = OptionalInternalizedStringRef::new();
        self.m().latin1_c7_string = OptionalInternalizedStringRef::new();
        self.m().latin1_c8_string = OptionalInternalizedStringRef::new();
        self.m().latin1_c9_string = OptionalInternalizedStringRef::new();
        self.m().latin1_ca_string = OptionalInternalizedStringRef::new();
        self.m().latin1_cb_string = OptionalInternalizedStringRef::new();
        self.m().latin1_cc_string = OptionalInternalizedStringRef::new();
        self.m().latin1_cd_string = OptionalInternalizedStringRef::new();
        self.m().latin1_ce_string = OptionalInternalizedStringRef::new();
        self.m().latin1_cf_string = OptionalInternalizedStringRef::new();
        self.m().latin1_d0_string = OptionalInternalizedStringRef::new();
        self.m().latin1_d1_string = OptionalInternalizedStringRef::new();
        self.m().latin1_d2_string = OptionalInternalizedStringRef::new();
        self.m().latin1_d3_string = OptionalInternalizedStringRef::new();
        self.m().latin1_d4_string = OptionalInternalizedStringRef::new();
        self.m().latin1_d5_string = OptionalInternalizedStringRef::new();
        self.m().latin1_d6_string = OptionalInternalizedStringRef::new();
        self.m().latin1_d7_string = OptionalInternalizedStringRef::new();
        self.m().latin1_d8_string = OptionalInternalizedStringRef::new();
        self.m().latin1_d9_string = OptionalInternalizedStringRef::new();
        self.m().latin1_da_string = OptionalInternalizedStringRef::new();
        self.m().latin1_db_string = OptionalInternalizedStringRef::new();
        self.m().latin1_dc_string = OptionalInternalizedStringRef::new();
        self.m().latin1_dd_string = OptionalInternalizedStringRef::new();
        self.m().latin1_de_string = OptionalInternalizedStringRef::new();
        self.m().latin1_df_string = OptionalInternalizedStringRef::new();
        self.m().latin1_e0_string = OptionalInternalizedStringRef::new();
        self.m().latin1_e1_string = OptionalInternalizedStringRef::new();
        self.m().latin1_e2_string = OptionalInternalizedStringRef::new();
        self.m().latin1_e3_string = OptionalInternalizedStringRef::new();
        self.m().latin1_e4_string = OptionalInternalizedStringRef::new();
        self.m().latin1_e5_string = OptionalInternalizedStringRef::new();
        self.m().latin1_e6_string = OptionalInternalizedStringRef::new();
        self.m().latin1_e7_string = OptionalInternalizedStringRef::new();
        self.m().latin1_e8_string = OptionalInternalizedStringRef::new();
        self.m().latin1_e9_string = OptionalInternalizedStringRef::new();
        self.m().latin1_ea_string = OptionalInternalizedStringRef::new();
        self.m().latin1_eb_string = OptionalInternalizedStringRef::new();
        self.m().latin1_ec_string = OptionalInternalizedStringRef::new();
        self.m().latin1_ed_string = OptionalInternalizedStringRef::new();
        self.m().latin1_ee_string = OptionalInternalizedStringRef::new();
        self.m().latin1_ef_string = OptionalInternalizedStringRef::new();
        self.m().latin1_f0_string = OptionalInternalizedStringRef::new();
        self.m().latin1_f1_string = OptionalInternalizedStringRef::new();
        self.m().latin1_f2_string = OptionalInternalizedStringRef::new();
        self.m().latin1_f3_string = OptionalInternalizedStringRef::new();
        self.m().latin1_f4_string = OptionalInternalizedStringRef::new();
        self.m().latin1_f5_string = OptionalInternalizedStringRef::new();
        self.m().latin1_f6_string = OptionalInternalizedStringRef::new();
        self.m().latin1_f7_string = OptionalInternalizedStringRef::new();
        self.m().latin1_f8_string = OptionalInternalizedStringRef::new();
        self.m().latin1_f9_string = OptionalInternalizedStringRef::new();
        self.m().latin1_fa_string = OptionalInternalizedStringRef::new();
        self.m().latin1_fb_string = OptionalInternalizedStringRef::new();
        self.m().latin1_fc_string = OptionalInternalizedStringRef::new();
        self.m().latin1_fd_string = OptionalInternalizedStringRef::new();
        self.m().latin1_fe_string = OptionalInternalizedStringRef::new();
        self.m().latin1_ff_string = OptionalInternalizedStringRef::new();
        self.m().add_string = OptionalInternalizedStringRef::new();
        self.m().aggregate_error_string = OptionalInternalizedStringRef::new();
        self.m().alphabet_string = OptionalInternalizedStringRef::new();
        self.m().always_string = OptionalInternalizedStringRef::new();
        self.m().anonymous_string = OptionalInternalizedStringRef::new();
        self.m().apply_string = OptionalInternalizedStringRef::new();
        self.m().arguments_string = OptionalInternalizedStringRef::new();
        self.m().arguments_string_ = OptionalInternalizedStringRef::new();
        self.m().arguments_to_string = OptionalInternalizedStringRef::new();
        self.m().array_string = OptionalInternalizedStringRef::new();
        self.m().array_to_string = OptionalInternalizedStringRef::new();
        self.m().array_buffer_string = OptionalInternalizedStringRef::new();
        self.m().array_iterator_string = OptionalInternalizedStringRef::new();
        self.m().as_string = OptionalInternalizedStringRef::new();
        self.m().assert_string = OptionalInternalizedStringRef::new();
        self.m().async_string = OptionalInternalizedStringRef::new();
        self.m().auto_string = OptionalInternalizedStringRef::new();
        self.m().bigint64_array_string = OptionalInternalizedStringRef::new();
        self.m().bigint_string = OptionalInternalizedStringRef::new();
        self.m().bigint_string_ = OptionalInternalizedStringRef::new();
        self.m().big_uint64_array_string = OptionalInternalizedStringRef::new();
        self.m().bind_string = OptionalInternalizedStringRef::new();
        self.m().blank_string = OptionalInternalizedStringRef::new();
        self.m().boolean_string = OptionalInternalizedStringRef::new();
        self.m().boolean_string_ = OptionalInternalizedStringRef::new();
        self.m().boolean_to_string = OptionalInternalizedStringRef::new();
        self.m().bound__string = OptionalInternalizedStringRef::new();
        self.m().buffer_string = OptionalInternalizedStringRef::new();
        self.m().byte_length_string = OptionalInternalizedStringRef::new();
        self.m().byte_offset_string = OptionalInternalizedStringRef::new();
        self.m().calendar_string = OptionalInternalizedStringRef::new();
        self.m().calendar_id_string = OptionalInternalizedStringRef::new();
        self.m().calendar_name_string = OptionalInternalizedStringRef::new();
        self.m().callee_string = OptionalInternalizedStringRef::new();
        self.m().caller_string = OptionalInternalizedStringRef::new();
        self.m().cause_string = OptionalInternalizedStringRef::new();
        self.m().character_string = OptionalInternalizedStringRef::new();
        self.m().code_string = OptionalInternalizedStringRef::new();
        self.m().column_string = OptionalInternalizedStringRef::new();
        self.m().compile_error_string = OptionalInternalizedStringRef::new();
        self.m().computed_string = OptionalInternalizedStringRef::new();
        self.m().conjunction_string = OptionalInternalizedStringRef::new();
        self.m().console_string = OptionalInternalizedStringRef::new();
        self.m().constrain_string = OptionalInternalizedStringRef::new();
        self.m().construct_string = OptionalInternalizedStringRef::new();
        self.m().current_string = OptionalInternalizedStringRef::new();
        self.m().date_string = OptionalInternalizedStringRef::new();
        self.m().date_to_string = OptionalInternalizedStringRef::new();
        self.m().date_add_string = OptionalInternalizedStringRef::new();
        self.m().date_from_fields_string = OptionalInternalizedStringRef::new();
        self.m().date_until_string = OptionalInternalizedStringRef::new();
        self.m().day_string = OptionalInternalizedStringRef::new();
        self.m().day_of_week_string = OptionalInternalizedStringRef::new();
        self.m().day_of_year_string = OptionalInternalizedStringRef::new();
        self.m().days_string = OptionalInternalizedStringRef::new();
        self.m().days_in_month_string = OptionalInternalizedStringRef::new();
        self.m().days_in_week_string = OptionalInternalizedStringRef::new();
        self.m().days_in_year_string = OptionalInternalizedStringRef::new();
        self.m().default_string = OptionalInternalizedStringRef::new();
        self.m().defer_string = OptionalInternalizedStringRef::new();
        self.m().deferred_module_string = OptionalInternalizedStringRef::new();
        self.m().define_property_string = OptionalInternalizedStringRef::new();
        self.m().delete_property_string = OptionalInternalizedStringRef::new();
        self.m().detached_string = OptionalInternalizedStringRef::new();
        self.m().direction_string = OptionalInternalizedStringRef::new();
        self.m().disambiguation_string = OptionalInternalizedStringRef::new();
        self.m().disjunction_string = OptionalInternalizedStringRef::new();
        self.m().disposed_string = OptionalInternalizedStringRef::new();
        self.m().done_string = OptionalInternalizedStringRef::new();
        self.m().dot_brand_string = OptionalInternalizedStringRef::new();
        self.m().dot_catch_string = OptionalInternalizedStringRef::new();
        self.m().dot_default_string = OptionalInternalizedStringRef::new();
        self.m().dot_for_string = OptionalInternalizedStringRef::new();
        self.m().dot_generator_object_string = OptionalInternalizedStringRef::new();
        self.m().dot_home_object_string = OptionalInternalizedStringRef::new();
        self.m().dot_new_target_string = OptionalInternalizedStringRef::new();
        self.m().dot_repl_result_string = OptionalInternalizedStringRef::new();
        self.m().dot_result_string = OptionalInternalizedStringRef::new();
        self.m().dot_static_home_object_string = OptionalInternalizedStringRef::new();
        self.m().dot_switch_tag_string = OptionalInternalizedStringRef::new();
        self.m().dot_this_function_string = OptionalInternalizedStringRef::new();
        self.m().dot_all_string = OptionalInternalizedStringRef::new();
        self.m().element_string = OptionalInternalizedStringRef::new();
        self.m().epoch_milliseconds_string = OptionalInternalizedStringRef::new();
        self.m().epoch_nanoseconds_string = OptionalInternalizedStringRef::new();
        self.m().era_string = OptionalInternalizedStringRef::new();
        self.m().era_year_string = OptionalInternalizedStringRef::new();
        self.m().error_string = OptionalInternalizedStringRef::new();
        self.m().error_string_ = OptionalInternalizedStringRef::new();
        self.m().error_to_string = OptionalInternalizedStringRef::new();
        self.m().errors_string = OptionalInternalizedStringRef::new();
        self.m().eval_string = OptionalInternalizedStringRef::new();
        self.m().eval_error_string = OptionalInternalizedStringRef::new();
        self.m().exception_string = OptionalInternalizedStringRef::new();
        self.m().exec_string = OptionalInternalizedStringRef::new();
        self.m().false_string = OptionalInternalizedStringRef::new();
        self.m().fields_string = OptionalInternalizedStringRef::new();
        self.m().finalization_registry_string = OptionalInternalizedStringRef::new();
        self.m().flags_string = OptionalInternalizedStringRef::new();
        self.m().float16_array_string = OptionalInternalizedStringRef::new();
        self.m().float32_array_string = OptionalInternalizedStringRef::new();
        self.m().float64_array_string = OptionalInternalizedStringRef::new();
        self.m().fractional_second_digits_string = OptionalInternalizedStringRef::new();
        self.m().from_string = OptionalInternalizedStringRef::new();
        self.m().function_native_code_string = OptionalInternalizedStringRef::new();
        self.m().function_prototype_apply_string = OptionalInternalizedStringRef::new();
        self.m().function_prototype_call_string = OptionalInternalizedStringRef::new();
        self.m().function_string = OptionalInternalizedStringRef::new();
        self.m().function_string_ = OptionalInternalizedStringRef::new();
        self.m().function_to_string = OptionalInternalizedStringRef::new();
        self.m().generator_string = OptionalInternalizedStringRef::new();
        self.m().get_space_string = OptionalInternalizedStringRef::new();
        self.m().get_string = OptionalInternalizedStringRef::new();
        self.m().get_offset_nanoseconds_for_string = OptionalInternalizedStringRef::new();
        self.m().get_own_property_descriptor_string = OptionalInternalizedStringRef::new();
        self.m().get_possible_instants_for_string = OptionalInternalizedStringRef::new();
        self.m().get_prototype_of_string = OptionalInternalizedStringRef::new();
        self.m().get_time_zone_transition_string = OptionalInternalizedStringRef::new();
        self.m().global_string = OptionalInternalizedStringRef::new();
        self.m().global_this_string = OptionalInternalizedStringRef::new();
        self.m().groups_string = OptionalInternalizedStringRef::new();
        self.m().growable_string = OptionalInternalizedStringRef::new();
        self.m().has_string = OptionalInternalizedStringRef::new();
        self.m().has_indices_string = OptionalInternalizedStringRef::new();
        self.m().hour_string = OptionalInternalizedStringRef::new();
        self.m().hours_string = OptionalInternalizedStringRef::new();
        self.m().hours_in_day_string = OptionalInternalizedStringRef::new();
        self.m().id_string = OptionalInternalizedStringRef::new();
        self.m().ignore_case_string = OptionalInternalizedStringRef::new();
        self.m().illegal_access_string = OptionalInternalizedStringRef::new();
        self.m().illegal_argument_string = OptionalInternalizedStringRef::new();
        self.m().immutable_string = OptionalInternalizedStringRef::new();
        self.m().index_string = OptionalInternalizedStringRef::new();
        self.m().indices_string = OptionalInternalizedStringRef::new();
        self.m().infinity_string = OptionalInternalizedStringRef::new();
        self.m().infinity_string_ = OptionalInternalizedStringRef::new();
        self.m().in_leap_year_string = OptionalInternalizedStringRef::new();
        self.m().input_string = OptionalInternalizedStringRef::new();
        self.m().instance_members_initializer_string = OptionalInternalizedStringRef::new();
        self.m().int16_array_string = OptionalInternalizedStringRef::new();
        self.m().int32_array_string = OptionalInternalizedStringRef::new();
        self.m().int8_array_string = OptionalInternalizedStringRef::new();
        self.m().is_extensible_string = OptionalInternalizedStringRef::new();
        self.m().iso8601_string = OptionalInternalizedStringRef::new();
        self.m().iso_day_string = OptionalInternalizedStringRef::new();
        self.m().iso_hour_string = OptionalInternalizedStringRef::new();
        self.m().iso_microsecond_string = OptionalInternalizedStringRef::new();
        self.m().iso_millisecond_string = OptionalInternalizedStringRef::new();
        self.m().iso_minute_string = OptionalInternalizedStringRef::new();
        self.m().iso_month_string = OptionalInternalizedStringRef::new();
        self.m().iso_nanosecond_string = OptionalInternalizedStringRef::new();
        self.m().iso_second_string = OptionalInternalizedStringRef::new();
        self.m().iso_year_string = OptionalInternalizedStringRef::new();
        self.m().iterator_string = OptionalInternalizedStringRef::new();
        self.m().js_memory_estimate_string = OptionalInternalizedStringRef::new();
        self.m().js_memory_range_string = OptionalInternalizedStringRef::new();
        self.m().keys_string = OptionalInternalizedStringRef::new();
        self.m().largest_unit_string = OptionalInternalizedStringRef::new();
        self.m().last_chunk_handling_string = OptionalInternalizedStringRef::new();
        self.m().last_index_string = OptionalInternalizedStringRef::new();
        self.m().let_string = OptionalInternalizedStringRef::new();
        self.m().line_string = OptionalInternalizedStringRef::new();
        self.m().linear_string = OptionalInternalizedStringRef::new();
        self.m().link_error_string = OptionalInternalizedStringRef::new();
        self.m().long_string = OptionalInternalizedStringRef::new();
        self.m().map_string = OptionalInternalizedStringRef::new();
        self.m().map_iterator_string = OptionalInternalizedStringRef::new();
        self.m().max_byte_length_string = OptionalInternalizedStringRef::new();
        self.m().medium_string = OptionalInternalizedStringRef::new();
        self.m().merge_fields_string = OptionalInternalizedStringRef::new();
        self.m().message_string = OptionalInternalizedStringRef::new();
        self.m().meta_string = OptionalInternalizedStringRef::new();
        self.m().microsecond_string = OptionalInternalizedStringRef::new();
        self.m().microseconds_string = OptionalInternalizedStringRef::new();
        self.m().millisecond_string = OptionalInternalizedStringRef::new();
        self.m().milliseconds_string = OptionalInternalizedStringRef::new();
        self.m().minus_infinity_string = OptionalInternalizedStringRef::new();
        self.m().minute_string = OptionalInternalizedStringRef::new();
        self.m().minutes_string = OptionalInternalizedStringRef::new();
        self.m().module_string = OptionalInternalizedStringRef::new();
        self.m().month_string = OptionalInternalizedStringRef::new();
        self.m().month_code_string = OptionalInternalizedStringRef::new();
        self.m().month_day_from_fields_string = OptionalInternalizedStringRef::new();
        self.m().months_string = OptionalInternalizedStringRef::new();
        self.m().months_in_year_string = OptionalInternalizedStringRef::new();
        self.m().multiline_string = OptionalInternalizedStringRef::new();
        self.m().nan_string_ = OptionalInternalizedStringRef::new();
        self.m().nanosecond_string = OptionalInternalizedStringRef::new();
        self.m().nanoseconds_string = OptionalInternalizedStringRef::new();
        self.m().narrow_string = OptionalInternalizedStringRef::new();
        self.m().native_string = OptionalInternalizedStringRef::new();
        self.m().nfc_string = OptionalInternalizedStringRef::new();
        self.m().nfd_string = OptionalInternalizedStringRef::new();
        self.m().nfkc_string = OptionalInternalizedStringRef::new();
        self.m().nfkd_string = OptionalInternalizedStringRef::new();
        self.m().not_equal_string = OptionalInternalizedStringRef::new();
        self.m().null_string = OptionalInternalizedStringRef::new();
        self.m().null_to_string = OptionalInternalizedStringRef::new();
        self.m().number_string = OptionalInternalizedStringRef::new();
        self.m().number_string_ = OptionalInternalizedStringRef::new();
        self.m().number_to_string = OptionalInternalizedStringRef::new();
        self.m().object_prototype_string = OptionalInternalizedStringRef::new();
        self.m().object_string = OptionalInternalizedStringRef::new();
        self.m().object_string_ = OptionalInternalizedStringRef::new();
        self.m().object_to_string = OptionalInternalizedStringRef::new();
        self.m().offset_string = OptionalInternalizedStringRef::new();
        self.m().offset_nanoseconds_string = OptionalInternalizedStringRef::new();
        self.m().ok_string = OptionalInternalizedStringRef::new();
        self.m().other_string = OptionalInternalizedStringRef::new();
        self.m().overflow_string = OptionalInternalizedStringRef::new();
        self.m().own_keys_string = OptionalInternalizedStringRef::new();
        self.m().percent_string = OptionalInternalizedStringRef::new();
        self.m().plain_date_string = OptionalInternalizedStringRef::new();
        self.m().plain_time_string = OptionalInternalizedStringRef::new();
        self.m().position_string = OptionalInternalizedStringRef::new();
        self.m().prevent_extensions_string = OptionalInternalizedStringRef::new();
        self.m().private_constructor_string = OptionalInternalizedStringRef::new();
        self.m().promise_string = OptionalInternalizedStringRef::new();
        self.m().promise_string_ = OptionalInternalizedStringRef::new();
        self.m().proto_string = OptionalInternalizedStringRef::new();
        self.m().proxy_string = OptionalInternalizedStringRef::new();
        self.m().proxy_string_ = OptionalInternalizedStringRef::new();
        self.m().query_colon_string = OptionalInternalizedStringRef::new();
        self.m().range_error_string = OptionalInternalizedStringRef::new();
        self.m().raw_json_string = OptionalInternalizedStringRef::new();
        self.m().raw_string = OptionalInternalizedStringRef::new();
        self.m().read_string = OptionalInternalizedStringRef::new();
        self.m().reference_error_string = OptionalInternalizedStringRef::new();
        self.m().reflect_get_string = OptionalInternalizedStringRef::new();
        self.m().reflect_has_string = OptionalInternalizedStringRef::new();
        self.m().regexp_string = OptionalInternalizedStringRef::new();
        self.m().regexp_to_string = OptionalInternalizedStringRef::new();
        self.m().reject_string = OptionalInternalizedStringRef::new();
        self.m().relative_to_string = OptionalInternalizedStringRef::new();
        self.m().resizable_string = OptionalInternalizedStringRef::new();
        self.m().resizable_array_buffer_string = OptionalInternalizedStringRef::new();
        self.m().return_string = OptionalInternalizedStringRef::new();
        self.m().revoke_string = OptionalInternalizedStringRef::new();
        self.m().rounding_increment_string = OptionalInternalizedStringRef::new();
        self.m().rounding_mode_string = OptionalInternalizedStringRef::new();
        self.m().runtime_error_string = OptionalInternalizedStringRef::new();
        self.m().script_string = OptionalInternalizedStringRef::new();
        self.m().script_string_ = OptionalInternalizedStringRef::new();
        self.m().second_string = OptionalInternalizedStringRef::new();
        self.m().seconds_string = OptionalInternalizedStringRef::new();
        self.m().sentence_string = OptionalInternalizedStringRef::new();
        self.m().set_space_string = OptionalInternalizedStringRef::new();
        self.m().set_string = OptionalInternalizedStringRef::new();
        self.m().set_string_ = OptionalInternalizedStringRef::new();
        self.m().set_iterator_string = OptionalInternalizedStringRef::new();
        self.m().set_prototype_of_string = OptionalInternalizedStringRef::new();
        self.m().shadow_realm_string = OptionalInternalizedStringRef::new();
        self.m().shared_array_buffer_string = OptionalInternalizedStringRef::new();
        self.m().short_string = OptionalInternalizedStringRef::new();
        self.m().sign_string = OptionalInternalizedStringRef::new();
        self.m().size_string = OptionalInternalizedStringRef::new();
        self.m().smallest_unit_string = OptionalInternalizedStringRef::new();
        self.m().source_string = OptionalInternalizedStringRef::new();
        self.m().source_text_string = OptionalInternalizedStringRef::new();
        self.m().stack_string = OptionalInternalizedStringRef::new();
        self.m().stack_trace_limit_string = OptionalInternalizedStringRef::new();
        self.m().static_initializer_string = OptionalInternalizedStringRef::new();
        self.m().sticky_string = OptionalInternalizedStringRef::new();
        self.m().string_string = OptionalInternalizedStringRef::new();
        self.m().string_string_ = OptionalInternalizedStringRef::new();
        self.m().string_to_string = OptionalInternalizedStringRef::new();
        self.m().suppressed_string = OptionalInternalizedStringRef::new();
        self.m().suppressed_error_string = OptionalInternalizedStringRef::new();
        self.m().suspend_error_string = OptionalInternalizedStringRef::new();
        self.m().symbol_iterator_string = OptionalInternalizedStringRef::new();
        self.m().symbol_match_all_string = OptionalInternalizedStringRef::new();
        self.m().symbol_replace_string = OptionalInternalizedStringRef::new();
        self.m().symbol_species_string = OptionalInternalizedStringRef::new();
        self.m().symbol_species_string_ = OptionalInternalizedStringRef::new();
        self.m().symbol_split_string = OptionalInternalizedStringRef::new();
        self.m().symbol_string = OptionalInternalizedStringRef::new();
        self.m().symbol_string_ = OptionalInternalizedStringRef::new();
        self.m().syntax_error_string = OptionalInternalizedStringRef::new();
        self.m().target_string = OptionalInternalizedStringRef::new();
        self.m().this_string = OptionalInternalizedStringRef::new();
        self.m().throw_string = OptionalInternalizedStringRef::new();
        self.m().timed_out_string = OptionalInternalizedStringRef::new();
        self.m().time_zone_string = OptionalInternalizedStringRef::new();
        self.m().time_zone_id_string = OptionalInternalizedStringRef::new();
        self.m().time_zone_name_string = OptionalInternalizedStringRef::new();
        self.m().to_json_string = OptionalInternalizedStringRef::new();
        self.m().to_string_string = OptionalInternalizedStringRef::new();
        self.m().total_string = OptionalInternalizedStringRef::new();
        self.m().true_string = OptionalInternalizedStringRef::new();
        self.m().typed_array_length_string = OptionalInternalizedStringRef::new();
        self.m().type_error_string = OptionalInternalizedStringRef::new();
        self.m().uint16_array_string = OptionalInternalizedStringRef::new();
        self.m().uint32_array_string = OptionalInternalizedStringRef::new();
        self.m().uint8_array_string = OptionalInternalizedStringRef::new();
        self.m().uint8_clamped_array_string = OptionalInternalizedStringRef::new();
        self.m().undefined_string = OptionalInternalizedStringRef::new();
        self.m().undefined_to_string = OptionalInternalizedStringRef::new();
        self.m().unicode_string = OptionalInternalizedStringRef::new();
        self.m().unicode_sets_string = OptionalInternalizedStringRef::new();
        self.m().unit_string = OptionalInternalizedStringRef::new();
        self.m().uri_error_string = OptionalInternalizedStringRef::new();
        self.m().utc_string = OptionalInternalizedStringRef::new();
        self.m().weak_map_string = OptionalInternalizedStringRef::new();
        self.m().weak_ref_string = OptionalInternalizedStringRef::new();
        self.m().weak_set_string = OptionalInternalizedStringRef::new();
        self.m().web_assembly_exception_string = OptionalInternalizedStringRef::new();
        self.m().web_assembly_module_string = OptionalInternalizedStringRef::new();
        self.m().week_string = OptionalInternalizedStringRef::new();
        self.m().week_of_year_string = OptionalInternalizedStringRef::new();
        self.m().weeks_string = OptionalInternalizedStringRef::new();
        self.m().with_string = OptionalInternalizedStringRef::new();
        self.m().word_string = OptionalInternalizedStringRef::new();
        self.m().written_string = OptionalInternalizedStringRef::new();
        self.m().year_string = OptionalInternalizedStringRef::new();
        self.m().year_month_from_fields_string = OptionalInternalizedStringRef::new();
        self.m().year_of_week_string = OptionalInternalizedStringRef::new();
        self.m().years_string = OptionalInternalizedStringRef::new();
        self.m().not_mapped_symbol = OptionalSymbolRef::new();
        self.m().uninitialized_symbol = OptionalSymbolRef::new();
        self.m().megamorphic_symbol = OptionalSymbolRef::new();
        self.m().elements_transition_symbol = OptionalSymbolRef::new();
        self.m().mega_dom_symbol = OptionalSymbolRef::new();
        self.m().array_buffer_wasm_memory_symbol = OptionalSymbolRef::new();
        self.m().call_site_info_symbol = OptionalSymbolRef::new();
        self.m().class_fields_symbol = OptionalSymbolRef::new();
        self.m().class_positions_symbol = OptionalSymbolRef::new();
        self.m().detached_symbol = OptionalSymbolRef::new();
        self.m().error_end_pos_symbol = OptionalSymbolRef::new();
        self.m().error_message_symbol = OptionalSymbolRef::new();
        self.m().error_script_symbol = OptionalSymbolRef::new();
        self.m().error_stack_symbol = OptionalSymbolRef::new();
        self.m().error_start_pos_symbol = OptionalSymbolRef::new();
        self.m().frozen_symbol = OptionalSymbolRef::new();
        self.m().interpreter_trampoline_symbol = OptionalSymbolRef::new();
        self.m().native_context_index_symbol = OptionalSymbolRef::new();
        self.m().nonextensible_symbol = OptionalSymbolRef::new();
        self.m().promise_debug_message_symbol = OptionalSymbolRef::new();
        self.m().promise_forwarding_handler_symbol = OptionalSymbolRef::new();
        self.m().promise_handled_by_symbol = OptionalSymbolRef::new();
        self.m().promise_awaited_by_symbol = OptionalSymbolRef::new();
        self.m().regexp_result_regexp_input_symbol = OptionalSymbolRef::new();
        self.m().regexp_result_regexp_last_index_symbol = OptionalSymbolRef::new();
        self.m().sealed_symbol = OptionalSymbolRef::new();
        self.m().template_literal_function_literal_id_symbol = OptionalSymbolRef::new();
        self.m().template_literal_slot_id_symbol = OptionalSymbolRef::new();
        self.m().wasm_cross_instance_call_symbol = OptionalSymbolRef::new();
        self.m().wasm_exception_tag_symbol = OptionalSymbolRef::new();
        self.m().wasm_exception_values_symbol = OptionalSymbolRef::new();
        self.m().wasm_uncatchable_symbol = OptionalSymbolRef::new();
        self.m().wasm_debug_proxy_cache_symbol = OptionalSymbolRef::new();
        self.m().wasm_debug_proxy_names_symbol = OptionalSymbolRef::new();
        self.m().async_iterator_symbol = OptionalSymbolRef::new();
        self.m().intl_fallback_symbol = OptionalSymbolRef::new();
        self.m().match_symbol = OptionalSymbolRef::new();
        self.m().search_symbol = OptionalSymbolRef::new();
        self.m().unscopables_symbol = OptionalSymbolRef::new();
        self.m().dispose_symbol = OptionalSymbolRef::new();
        self.m().async_dispose_symbol = OptionalSymbolRef::new();
        self.m().has_instance_symbol = OptionalSymbolRef::new();
        self.m().to_string_tag_symbol = OptionalSymbolRef::new();
        self.m().promise_fulfill_reaction_job_task_map = OptionalMapRef::new();
        self.m().promise_reject_reaction_job_task_map = OptionalMapRef::new();
        self.m().async_resume_task_map = OptionalMapRef::new();
        self.m().callable_task_map = OptionalMapRef::new();
        self.m().callback_task_map = OptionalMapRef::new();
        self.m().promise_resolve_thenable_job_task_map = OptionalMapRef::new();
        self.m().access_check_info_map = OptionalMapRef::new();
        self.m().accessor_pair_map = OptionalMapRef::new();
        self.m().aliased_arguments_entry_map = OptionalMapRef::new();
        self.m().array_boilerplate_description_map = OptionalMapRef::new();
        self.m().async_generator_request_map = OptionalMapRef::new();
        self.m().break_point_map = OptionalMapRef::new();
        self.m().break_point_info_map = OptionalMapRef::new();
        self.m().bytecode_wrapper_map = OptionalMapRef::new();
        self.m().call_site_info_map = OptionalMapRef::new();
        self.m().class_boilerplate_map = OptionalMapRef::new();
        self.m().class_positions_map = OptionalMapRef::new();
        self.m().code_wrapper_map = OptionalMapRef::new();
        self.m().debug_script_scope_info_map = OptionalMapRef::new();
        self.m().enum_cache_map = OptionalMapRef::new();
        self.m().error_stack_data_map = OptionalMapRef::new();
        self.m().for_in_enumerator_holder_map = OptionalMapRef::new();
        self.m().function_template_rare_data_map = OptionalMapRef::new();
        self.m().module_request_map = OptionalMapRef::new();
        self.m().promise_capability_map = OptionalMapRef::new();
        self.m().promise_reaction_map = OptionalMapRef::new();
        self.m().property_descriptor_object_map = OptionalMapRef::new();
        self.m().prototype_info_map = OptionalMapRef::new();
        self.m().prototype_shared_closure_info_map = OptionalMapRef::new();
        self.m().regexp_boilerplate_description_map = OptionalMapRef::new();
        self.m().regexp_data_wrapper_map = OptionalMapRef::new();
        self.m().script_map = OptionalMapRef::new();
        self.m().script_or_module_map = OptionalMapRef::new();
        self.m().module_info_entry_map = OptionalMapRef::new();
        self.m().stack_frame_info_map = OptionalMapRef::new();
        self.m().stack_trace_info_map = OptionalMapRef::new();
        self.m().template_object_description_map = OptionalMapRef::new();
        self.m().tuple2_map = OptionalMapRef::new();
        self.m().wasm_exception_tag_map = OptionalMapRef::new();
        self.m().allocation_site_map = OptionalMapRef::new();
        self.m().constructor_string = OptionalInternalizedStringRef::new();
        self.m().next_string = OptionalInternalizedStringRef::new();
        self.m().resolve_string = OptionalInternalizedStringRef::new();
        self.m().then_string = OptionalInternalizedStringRef::new();
        self.m().value_of_string = OptionalInternalizedStringRef::new();
        self.m().iterator_symbol = OptionalSymbolRef::new();
        self.m().match_all_symbol = OptionalSymbolRef::new();
        self.m().replace_symbol = OptionalSymbolRef::new();
        self.m().species_symbol = OptionalSymbolRef::new();
        self.m().split_symbol = OptionalSymbolRef::new();
        self.m().to_primitive_symbol = OptionalSymbolRef::new();
        self.m().is_concat_spreadable_symbol = OptionalSymbolRef::new();
        self.m().load_handler1_map = OptionalMapRef::new();
        self.m().load_handler2_map = OptionalMapRef::new();
        self.m().load_handler3_map = OptionalMapRef::new();
        self.m().load_handler4_map = OptionalMapRef::new();
        self.m().load_handler5_map = OptionalMapRef::new();
        self.m().store_handler0_map = OptionalMapRef::new();
        self.m().store_handler1_map = OptionalMapRef::new();
        self.m().store_handler2_map = OptionalMapRef::new();
        self.m().store_handler3_map = OptionalMapRef::new();
        self.m().external_map = OptionalMapRef::new();
        self.m().message_object_map = OptionalMapRef::new();
        self.m().cpp_heap_external_map = OptionalMapRef::new();
        self.m().cpp_gc_managed_base_map = OptionalMapRef::new();
        self.m().dependencies = Ptr::null();
        self.m().map_updater_mutex_depth = 0;
        self.m().boilerplate_migration_mutex_depth = 0;
        if self.tracing_enabled() && V8_FLAGS.trace_heap_broker_verbose.to_value() {
            rt::object!(t = StdoutStream::construct());
            rt::object!(string, t_2 = self.trace());
            shl_4(
                shl::<_, 25>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Constructing heap broker\0"))),
                b'\n' as i8,
            );
        }
    }

    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.local_isolate.is_null());
        rt::dcheck!(self.js_function_cache_worklist.is_null());
        self.property_access_infos.destroy_2();
        self.feedback.destroy();
        self.ph.destroy::<(), (), (), ()>();
    }

    pub unsafe fn trace(&self, ret: Ptr<string>) {
        rt::object!(oss = ostringstream::construct());
        print_str(print_str(oss.cast(), c"[".p()).shl_void(self.p().cast()), c"] ".p());
        let mut i: u32 = 0;
        while i < self.trace_indentation.wrapping_mul(2) {
            oss.cast::<ostream>().put(b' ' as i8);
            i += 1;
        }
        oss.str(ret);
    }

    /// Remember the local isolate and initialize its local heap with the
    /// persistent and canonical handles provided by {info}.
    pub unsafe fn attach_local_isolate(&self, info: Ptr<OptimizedCompilationInfo>, local_isolate: Ptr<LocalIsolate>) {
        rt::dcheck!(self.local_isolate.is_null());
        self.m().local_isolate = local_isolate;
        rt::dcheck!(!self.local_isolate.is_null());
        self.local_isolate.heap_mut().attach_persistent_handles(info.detach_persistent_handles());
    }

    /// Forget about the local isolate and pass the persistent and canonical
    /// handles provided back to {info}. {info} is responsible for disposing of
    /// them.
    pub unsafe fn detach_local_isolate(&self, info: Ptr<OptimizedCompilationInfo>) {
        // DCHECK_NULL(ph);
        rt::dcheck!(!self.local_isolate.is_null());
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = self.local_isolate.heap_mut().detach_persistent_handles());
        self.m().local_isolate = Ptr::null();
        info.set_persistent_handles(unique_ptr::new_move(ph.p()));
    }

    pub unsafe fn stop_serializing(&self) {
        let _cmp = matches!(self.mode, BrokerMode::Serializing);
        rt::check!(_cmp, v8_fatal, c"mode_ == kSerializing");
        if self.tracing_enabled() && V8_FLAGS.trace_heap_broker_verbose.to_value() {
            rt::object!(t = StdoutStream::construct());
            rt::object!(string, t_2 = self.trace());
            shl_4(shl::<_, 23>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Stopping serialization\0"))), b'\n' as i8);
        }
        self.m().mode = BrokerMode::Serialized;
    }

    pub unsafe fn retire(&self) {
        let _cmp = matches!(self.mode, BrokerMode::Serialized);
        rt::check!(_cmp, v8_fatal, c"mode_ == kSerialized");
        if self.tracing_enabled() && V8_FLAGS.trace_heap_broker_verbose.to_value() {
            rt::object!(t = StdoutStream::construct());
            rt::object!(string, t_2 = self.trace());
            shl_4(shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Retiring\0"))), b'\n' as i8);
        }
        self.m().mode = BrokerMode::Retired;
    }

    pub unsafe fn set_target_native_context_ref(&self, native_context: DirectHandle<NativeContext>) {
        // DCHECK(!target_native_context.has_value());
        self.m().target_native_context =
            OptionalNativeContextRef::from_ref_native_context_ref(make_ref::<NativeContext, _, _>(
                self.p(),
                native_context.deref(),
            ));
    }

    pub unsafe fn get_typed_array_string_tag(&self, kind: ElementsKind) -> StringRef {
        rt::dcheck!(is_typed_array_or_rab_gsab_typed_array_elements_kind(kind));
        match kind {
            ElementsKind::UINT8_ELEMENTS => self.uint8_array_string().base,
            ElementsKind::INT8_ELEMENTS => self.int8_array_string().base,
            ElementsKind::UINT16_ELEMENTS => self.uint16_array_string().base,
            ElementsKind::INT16_ELEMENTS => self.int16_array_string().base,
            ElementsKind::UINT32_ELEMENTS => self.uint32_array_string().base,
            ElementsKind::INT32_ELEMENTS => self.int32_array_string().base,
            ElementsKind::BIGUINT64_ELEMENTS => self.big_uint64_array_string().base,
            ElementsKind::BIGINT64_ELEMENTS => self.bigint64_array_string().base,
            ElementsKind::UINT8_CLAMPED_ELEMENTS => self.uint8_clamped_array_string().base,
            ElementsKind::FLOAT32_ELEMENTS => self.float32_array_string().base,
            ElementsKind::FLOAT64_ELEMENTS => self.float64_array_string().base,
            ElementsKind::FLOAT16_ELEMENTS => self.float16_array_string().base,
            ElementsKind::RAB_GSAB_UINT8_ELEMENTS => self.uint8_array_string().base,
            ElementsKind::RAB_GSAB_INT8_ELEMENTS => self.int8_array_string().base,
            ElementsKind::RAB_GSAB_UINT16_ELEMENTS => self.uint16_array_string().base,
            ElementsKind::RAB_GSAB_INT16_ELEMENTS => self.int16_array_string().base,
            ElementsKind::RAB_GSAB_UINT32_ELEMENTS => self.uint32_array_string().base,
            ElementsKind::RAB_GSAB_INT32_ELEMENTS => self.int32_array_string().base,
            ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS => self.big_uint64_array_string().base,
            ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS => self.bigint64_array_string().base,
            ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS => self.uint8_clamped_array_string().base,
            ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS => self.float32_array_string().base,
            ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS => self.float64_array_string().base,
            ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS => self.float16_array_string().base,
            _ => unreachable!(),
        }
    }

    /// Never returns nullptr.
    pub unsafe fn get_or_create_data_object(
        &self,
        object: Handle<Object>,
        flags: Flags<u32, u32, u32>,
    ) -> Ptr<ObjectData> {
        let return_value = self.try_get_or_create_data_object_2(object, flags::bitor(flags, CRASH_ON_ERROR));
        rt::dcheck!(!return_value.is_null());
        return_value
    }

    // DCHECK(PersistentHandlesScope::is_active(isolate()));
    pub unsafe fn allocate_persistent_handle(&self, object: TaggedObject) -> Ptr<usize> {
        Handle::<Object>::with_object_object(object, self.isolate()).location()
    }

    pub unsafe fn stack_has_overflowed(&self) -> bool {
        rt::dcheck!(!self.local_isolate.is_null() || ThreadId::current().eq(self.isolate.thread_id()));
        if !self.local_isolate.is_null() {
            StackLimitCheck::has_overflowed_with_local_isolate(self.local_isolate)
        } else {
            StackLimitCheck::new(self.isolate).has_overflowed()
        }
    }

    /// If this returns false, the object is guaranteed to be fully initialized and
    /// thus safe to read from a memory safety perspective. The converse does not
    /// necessarily hold.
    pub unsafe fn object_may_be_uninitialized(&self, object: DirectHandle<Object, Handle<Object>>) -> bool {
        self.object_may_be_uninitialized_tagged(object.deref_object())
    }

    pub unsafe fn object_may_be_uninitialized_tagged(&self, object: TaggedObject) -> bool {
        if !is_heap_object(object) {
            return false;
        }
        self.object_may_be_uninitialized_heap_object(cast::<HeapObject, Object, _, _>(object))
    }

    pub unsafe fn object_may_be_uninitialized_heap_object(&self, object: TaggedHeapObject) -> bool {
        !self.is_main_thread() && self.isolate().heap_mut().is_pending_allocation(object)
    }

    pub unsafe fn init_a_string(&self) {
        // DCHECK(!name##_);
        self.m().a_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().a_string(),
        ));
    }

    pub unsafe fn init_access_check_info_map(&self) {
        // DCHECK(!name##_);
        self.m().access_check_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().access_check_info_map(),
        ));
    }

    pub unsafe fn init_accessor_info_map(&self) {
        // DCHECK(!name##_);
        self.m().accessor_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().accessor_info_map(),
        ));
    }

    pub unsafe fn init_accessor_pair_map(&self) {
        // DCHECK(!name##_);
        self.m().accessor_pair_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().accessor_pair_map(),
        ));
    }

    pub unsafe fn init_aggregate_error_string(&self) {
        // DCHECK(!name##_);
        self.m().aggregate_error_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().aggregate_error_string()),
        );
    }

    pub unsafe fn init_aliased_arguments_entry_map(&self) {
        // DCHECK(!name##_);
        self.m().aliased_arguments_entry_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().aliased_arguments_entry_map(),
        ));
    }

    pub unsafe fn init_allocation_site_map(&self) {
        // DCHECK(!name##_);
        self.m().allocation_site_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().allocation_site_map(),
        ));
    }

    pub unsafe fn init_arguments_marker(&self) {
        // DCHECK(!name##_);
        self.m().arguments_marker = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().arguments_marker()),
        );
    }

    pub unsafe fn init_arguments_string(&self) {
        // DCHECK(!name##_);
        self.m().arguments_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().arguments_string(),
        ));
    }

    pub unsafe fn init_array_boilerplate_description_map(&self) {
        // DCHECK(!name##_);
        self.m().array_boilerplate_description_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().array_boilerplate_description_map()),
        );
    }

    pub unsafe fn init_array_buffer_string(&self) {
        // DCHECK(!name##_);
        self.m().array_buffer_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().array_buffer_string(),
        ));
    }

    pub unsafe fn init_array_iterator_string(&self) {
        // DCHECK(!name##_);
        self.m().array_iterator_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().array_iterator_string()),
        );
    }

    pub unsafe fn init_array_list_map(&self) {
        // DCHECK(!name##_);
        self.m().array_list_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().array_list_map(),
        ));
    }

    pub unsafe fn init_array_string(&self) {
        // DCHECK(!name##_);
        self.m().array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().array_string(),
        ));
    }

    pub unsafe fn init_async_generator_request_map(&self) {
        // DCHECK(!name##_);
        self.m().async_generator_request_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().async_generator_request_map(),
        ));
    }

    pub unsafe fn init_async_resume_task_map(&self) {
        // DCHECK(!name##_);
        self.m().async_resume_task_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().async_resume_task_map(),
        ));
    }

    pub unsafe fn init_atom_regexp_data_map(&self) {
        // DCHECK(!name##_);
        self.m().atom_regexp_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().atom_regexp_data_map(),
        ));
    }

    pub unsafe fn init_b_string(&self) {
        // DCHECK(!name##_);
        self.m().b_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().b_string(),
        ));
    }

    pub unsafe fn init_basic_block_counters_marker(&self) {
        // DCHECK(!name##_);
        self.m().basic_block_counters_marker = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().basic_block_counters_marker()),
        );
    }

    pub unsafe fn init_bigint64_array_string(&self) {
        // DCHECK(!name##_);
        self.m().bigint64_array_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().bigint64_array_string()),
        );
    }

    pub unsafe fn init_bigint_map(&self) {
        // DCHECK(!name##_);
        self.m().bigint_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().bigint_map(),
        ));
    }

    pub unsafe fn init_bigint_string(&self) {
        // DCHECK(!name##_);
        self.m().bigint_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().bigint_string(),
        ));
    }

    pub unsafe fn init_big_uint64_array_string(&self) {
        // DCHECK(!name##_);
        self.m().big_uint64_array_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().big_uint64_array_string()),
        );
    }

    pub unsafe fn init_boolean_map(&self) {
        // DCHECK(!name##_);
        self.m().boolean_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().boolean_map(),
        ));
    }

    pub unsafe fn init_boolean_string(&self) {
        // DCHECK(!name##_);
        self.m().boolean_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().boolean_string(),
        ));
    }

    pub unsafe fn init_break_point_info_map(&self) {
        // DCHECK(!name##_);
        self.m().break_point_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().break_point_info_map(),
        ));
    }

    pub unsafe fn init_break_point_map(&self) {
        // DCHECK(!name##_);
        self.m().break_point_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().break_point_map(),
        ));
    }

    pub unsafe fn init_byte_array_map(&self) {
        // DCHECK(!name##_);
        self.m().byte_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().byte_array_map(),
        ));
    }

    pub unsafe fn init_bytecode_array_map(&self) {
        // DCHECK(!name##_);
        self.m().bytecode_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().bytecode_array_map(),
        ));
    }

    pub unsafe fn init_bytecode_wrapper_map(&self) {
        // DCHECK(!name##_);
        self.m().bytecode_wrapper_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().bytecode_wrapper_map(),
        ));
    }

    pub unsafe fn init_c_string(&self) {
        // DCHECK(!name##_);
        self.m().c_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().c_string(),
        ));
    }

    pub unsafe fn init_call_site_info_map(&self) {
        // DCHECK(!name##_);
        self.m().call_site_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().call_site_info_map(),
        ));
    }

    pub unsafe fn init_callable_task_map(&self) {
        // DCHECK(!name##_);
        self.m().callable_task_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().callable_task_map(),
        ));
    }

    pub unsafe fn init_callback_task_map(&self) {
        // DCHECK(!name##_);
        self.m().callback_task_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().callback_task_map(),
        ));
    }

    pub unsafe fn init_cell_map(&self) {
        // DCHECK(!name##_);
        self.m().cell_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().cell_map(),
        ));
    }

    pub unsafe fn init_class_boilerplate_map(&self) {
        // DCHECK(!name##_);
        self.m().class_boilerplate_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().class_boilerplate_map(),
        ));
    }

    pub unsafe fn init_class_positions_map(&self) {
        // DCHECK(!name##_);
        self.m().class_positions_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().class_positions_map(),
        ));
    }

    pub unsafe fn init_closure_feedback_cell_array_map(&self) {
        // DCHECK(!name##_);
        self.m().closure_feedback_cell_array_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().closure_feedback_cell_array_map()),
        );
    }

    pub unsafe fn init_code_map(&self) {
        // DCHECK(!name##_);
        self.m().code_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().code_map(),
        ));
    }

    pub unsafe fn init_code_wrapper_map(&self) {
        // DCHECK(!name##_);
        self.m().code_wrapper_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().code_wrapper_map(),
        ));
    }

    pub unsafe fn init_compile_error_string(&self) {
        // DCHECK(!name##_);
        self.m().compile_error_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().compile_error_string(),
        ));
    }

    pub unsafe fn init_cons_one_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().cons_one_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().cons_one_byte_string_map(),
        ));
    }

    pub unsafe fn init_cons_two_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().cons_two_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().cons_two_byte_string_map(),
        ));
    }

    pub unsafe fn init_context_cell_map(&self) {
        // DCHECK(!name##_);
        self.m().context_cell_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().context_cell_map(),
        ));
    }

    pub unsafe fn init_coverage_info_map(&self) {
        // DCHECK(!name##_);
        self.m().coverage_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().coverage_info_map(),
        ));
    }

    pub unsafe fn init_cpp_gc_managed_base_map(&self) {
        // DCHECK(!name##_);
        self.m().cpp_gc_managed_base_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().cpp_gc_managed_base_map(),
        ));
    }

    pub unsafe fn init_cpp_heap_external_map(&self) {
        // DCHECK(!name##_);
        self.m().cpp_heap_external_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().cpp_heap_external_map(),
        ));
    }

    pub unsafe fn init_d_string(&self) {
        // DCHECK(!name##_);
        self.m().d_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().d_string(),
        ));
    }

    pub unsafe fn init_date_string(&self) {
        // DCHECK(!name##_);
        self.m().date_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().date_string(),
        ));
    }

    pub unsafe fn init_debug_info_map(&self) {
        // DCHECK(!name##_);
        self.m().debug_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().debug_info_map(),
        ));
    }

    pub unsafe fn init_debug_script_scope_info_map(&self) {
        // DCHECK(!name##_);
        self.m().debug_script_scope_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().debug_script_scope_info_map(),
        ));
    }

    pub unsafe fn init_deferred_module_string(&self) {
        // DCHECK(!name##_);
        self.m().deferred_module_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().deferred_module_string()),
        );
    }

    pub unsafe fn init_descriptor_array_map(&self) {
        // DCHECK(!name##_);
        self.m().descriptor_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().descriptor_array_map(),
        ));
    }

    pub unsafe fn init_dictionary_template_info_map(&self) {
        // DCHECK(!name##_);
        self.m().dictionary_template_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().dictionary_template_info_map(),
        ));
    }

    pub unsafe fn init_double_string_cache_map(&self) {
        // DCHECK(!name##_);
        self.m().double_string_cache_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().double_string_cache_map(),
        ));
    }

    pub unsafe fn init_e_string(&self) {
        // DCHECK(!name##_);
        self.m().e_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().e_string(),
        ));
    }

    pub unsafe fn init_embedder_data_array_map(&self) {
        // DCHECK(!name##_);
        self.m().embedder_data_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().embedder_data_array_map(),
        ));
    }

    pub unsafe fn init_empty_array_boilerplate_description(&self) {
        // DCHECK(!name##_);
        self.m().empty_array_boilerplate_description =
            OptionalArrayBoilerplateDescriptionRef::from_ref_array_boilerplate_description_ref(
                make_ref_assume_memory_fence_handle(
                    self.p(),
                    self.isolate().factory().empty_array_boilerplate_description(),
                ),
            );
    }

    pub unsafe fn init_empty_array_list(&self) {
        // DCHECK(!name##_);
        self.m().empty_array_list = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().empty_array_list()),
        );
    }

    pub unsafe fn init_empty_byte_array(&self) {
        // DCHECK(!name##_);
        self.m().empty_byte_array = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().empty_byte_array()),
        );
    }

    pub unsafe fn init_empty_closure_feedback_cell_array(&self) {
        // DCHECK(!name##_);
        self.m().empty_closure_feedback_cell_array = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().empty_closure_feedback_cell_array()),
        );
    }

    pub unsafe fn init_empty_descriptor_array(&self) {
        // DCHECK(!name##_);
        self.m().empty_descriptor_array = OptionalDescriptorArrayRef::from_ref_descriptor_array_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().empty_descriptor_array()),
        );
    }

    pub unsafe fn init_empty_enum_cache(&self) {
        // DCHECK(!name##_);
        self.m().empty_enum_cache = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().empty_enum_cache()),
        );
    }

    pub unsafe fn init_empty_feedback_metadata(&self) {
        // DCHECK(!name##_);
        self.m().empty_feedback_metadata = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().empty_feedback_metadata()),
        );
    }

    pub unsafe fn init_empty_fixed_array(&self) {
        // DCHECK(!name##_);
        self.m().empty_fixed_array = OptionalFixedArrayRef::from_ref_fixed_array_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().empty_fixed_array()),
        );
    }

    pub unsafe fn init_empty_function_scope_info(&self) {
        // DCHECK(!name##_);
        self.m().empty_function_scope_info = OptionalScopeInfoRef::from_ref_scope_info_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().empty_function_scope_info()),
        );
    }

    pub unsafe fn init_empty_object_boilerplate_description(&self) {
        // DCHECK(!name##_);
        self.m().empty_object_boilerplate_description =
            OptionalObjectBoilerplateDescriptionRef::from_ref_object_boilerplate_description_ref(
                make_ref_assume_memory_fence_handle(
                    self.p(),
                    self.isolate().factory().empty_object_boilerplate_description(),
                ),
            );
    }

    pub unsafe fn init_empty_ordered_hash_map(&self) {
        // DCHECK(!name##_);
        self.m().empty_ordered_hash_map = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().empty_ordered_hash_map()),
        );
    }

    pub unsafe fn init_empty_ordered_hash_set(&self) {
        // DCHECK(!name##_);
        self.m().empty_ordered_hash_set = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().empty_ordered_hash_set()),
        );
    }

    pub unsafe fn init_empty_ordered_property_dictionary(&self) {
        // DCHECK(!name##_);
        self.m().empty_ordered_property_dictionary = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().empty_ordered_property_dictionary()),
        );
    }

    pub unsafe fn init_empty_property_array(&self) {
        // DCHECK(!name##_);
        self.m().empty_property_array = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().empty_property_array()),
        );
    }

    pub unsafe fn init_empty_property_dictionary(&self) {
        // DCHECK(!name##_);
        self.m().empty_property_dictionary = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().empty_property_dictionary()),
        );
    }

    pub unsafe fn init_empty_scope_info(&self) {
        // DCHECK(!name##_);
        self.m().empty_scope_info = OptionalScopeInfoRef::from_ref_scope_info_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().empty_scope_info(),
        ));
    }

    pub unsafe fn init_empty_slow_element_dictionary(&self) {
        // DCHECK(!name##_);
        self.m().empty_slow_element_dictionary = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().empty_slow_element_dictionary()),
        );
    }

    pub unsafe fn init_empty_swiss_property_dictionary(&self) {
        // DCHECK(!name##_);
        self.m().empty_swiss_property_dictionary = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().empty_swiss_property_dictionary()),
        );
    }

    pub unsafe fn init_empty_symbol_table(&self) {
        // DCHECK(!name##_);
        self.m().empty_symbol_table = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().empty_symbol_table()),
        );
    }

    pub unsafe fn init_empty_weak_array_list(&self) {
        // DCHECK(!name##_);
        self.m().empty_weak_array_list = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().empty_weak_array_list()),
        );
    }

    pub unsafe fn init_empty_weak_fixed_array(&self) {
        // DCHECK(!name##_);
        self.m().empty_weak_fixed_array = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().empty_weak_fixed_array()),
        );
    }

    pub unsafe fn init_enum_cache_map(&self) {
        // DCHECK(!name##_);
        self.m().enum_cache_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().enum_cache_map(),
        ));
    }

    pub unsafe fn init_ephemeron_hash_table_map(&self) {
        // DCHECK(!name##_);
        self.m().ephemeron_hash_table_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ephemeron_hash_table_map(),
        ));
    }

    pub unsafe fn init_error_stack_data_map(&self) {
        // DCHECK(!name##_);
        self.m().error_stack_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().error_stack_data_map(),
        ));
    }

    pub unsafe fn init_error_string(&self) {
        // DCHECK(!name##_);
        self.m().error_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().error_string(),
        ));
    }

    pub unsafe fn init_eval_error_string(&self) {
        // DCHECK(!name##_);
        self.m().eval_error_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().eval_error_string(),
        ));
    }

    pub unsafe fn init_exception(&self) {
        // DCHECK(!name##_);
        self.m().exception = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().exception(),
        ));
    }

    pub unsafe fn init_external_internalized_one_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().external_internalized_one_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().external_internalized_one_byte_string_map(),
            ));
    }

    pub unsafe fn init_external_internalized_two_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().external_internalized_two_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().external_internalized_two_byte_string_map(),
            ));
    }

    pub unsafe fn init_external_map(&self) {
        // DCHECK(!name##_);
        self.m().external_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().external_map(),
        ));
    }

    pub unsafe fn init_external_one_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().external_one_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().external_one_byte_string_map(),
        ));
    }

    pub unsafe fn init_external_two_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().external_two_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().external_two_byte_string_map(),
        ));
    }

    pub unsafe fn init_f_string(&self) {
        // DCHECK(!name##_);
        self.m().f_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().f_string(),
        ));
    }

    pub unsafe fn init_false_value(&self) {
        // DCHECK(!name##_);
        self.m().false_value = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().false_value(),
        ));
    }

    pub unsafe fn init_feedback_metadata_array_map(&self) {
        // DCHECK(!name##_);
        self.m().feedback_metadata_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().feedback_metadata_map(),
        ));
    }

    pub unsafe fn init_feedback_vector_map(&self) {
        // DCHECK(!name##_);
        self.m().feedback_vector_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().feedback_vector_map(),
        ));
    }

    pub unsafe fn init_finalization_registry_string(&self) {
        // DCHECK(!name##_);
        self.m().finalization_registry_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().finalization_registry_string()),
        );
    }

    pub unsafe fn init_fixed_array_map(&self) {
        // DCHECK(!name##_);
        self.m().fixed_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().fixed_array_map(),
        ));
    }

    pub unsafe fn init_fixed_cow_array_map(&self) {
        // DCHECK(!name##_);
        self.m().fixed_cow_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().fixed_cow_array_map(),
        ));
    }

    pub unsafe fn init_fixed_double_array_map(&self) {
        // DCHECK(!name##_);
        self.m().fixed_double_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().fixed_double_array_map(),
        ));
    }

    pub unsafe fn init_float16_array_string(&self) {
        // DCHECK(!name##_);
        self.m().float16_array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().float16_array_string(),
        ));
    }

    pub unsafe fn init_float32_array_string(&self) {
        // DCHECK(!name##_);
        self.m().float32_array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().float32_array_string(),
        ));
    }

    pub unsafe fn init_float64_array_string(&self) {
        // DCHECK(!name##_);
        self.m().float64_array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().float64_array_string(),
        ));
    }

    pub unsafe fn init_for_in_enumerator_holder_map(&self) {
        // DCHECK(!name##_);
        self.m().for_in_enumerator_holder_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().for_in_enumerator_holder_map(),
        ));
    }

    pub unsafe fn init_foreign_map(&self) {
        // DCHECK(!name##_);
        self.m().foreign_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().foreign_map(),
        ));
    }

    pub unsafe fn init_free_space_map(&self) {
        // DCHECK(!name##_);
        self.m().free_space_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().free_space_map(),
        ));
    }

    pub unsafe fn init_function_template_info_map(&self) {
        // DCHECK(!name##_);
        self.m().function_template_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().function_template_info_map(),
        ));
    }

    pub unsafe fn init_function_template_rare_data_map(&self) {
        // DCHECK(!name##_);
        self.m().function_template_rare_data_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().function_template_rare_data_map()),
        );
    }

    pub unsafe fn init_function_prototype_apply_string(&self) {
        // DCHECK(!name##_);
        self.m().function_prototype_apply_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().function_prototype_apply_string()),
        );
    }

    pub unsafe fn init_function_prototype_call_string(&self) {
        // DCHECK(!name##_);
        self.m().function_prototype_call_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().function_prototype_call_string()),
        );
    }

    pub unsafe fn init_function_string(&self) {
        // DCHECK(!name##_);
        self.m().function_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().function_string(),
        ));
    }

    pub unsafe fn init_g_string(&self) {
        // DCHECK(!name##_);
        self.m().g_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().g_string(),
        ));
    }

    pub unsafe fn init_generator_string(&self) {
        // DCHECK(!name##_);
        self.m().generator_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().generator_string(),
        ));
    }

    pub unsafe fn init_global_dictionary_map(&self) {
        // DCHECK(!name##_);
        self.m().global_dictionary_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().global_dictionary_map(),
        ));
    }

    pub unsafe fn init_global_property_cell_map(&self) {
        // DCHECK(!name##_);
        self.m().global_property_cell_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().global_property_cell_map(),
        ));
    }

    pub unsafe fn init_global_this_binding_scope_info(&self) {
        // DCHECK(!name##_);
        self.m().global_this_binding_scope_info = OptionalScopeInfoRef::from_ref_scope_info_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().global_this_binding_scope_info()),
        );
    }

    pub unsafe fn init_h_string(&self) {
        // DCHECK(!name##_);
        self.m().h_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().h_string(),
        ));
    }

    pub unsafe fn init_hash_seed(&self) {
        // DCHECK(!name##_);
        self.m().hash_seed = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().hash_seed(),
        ));
    }

    pub unsafe fn init_hash_seed_wrapper_map(&self) {
        // DCHECK(!name##_);
        self.m().hash_seed_wrapper_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().hash_seed_wrapper_map(),
        ));
    }

    pub unsafe fn init_hash_table_hole_value(&self) {
        // DCHECK(!name##_);
        self.m().hash_table_hole_value = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().hash_table_hole_value()),
        );
    }

    pub unsafe fn init_hash_table_map(&self) {
        // DCHECK(!name##_);
        self.m().hash_table_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().hash_table_map(),
        ));
    }

    pub unsafe fn init_heap_number_map(&self) {
        // DCHECK(!name##_);
        self.m().heap_number_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().heap_number_map(),
        ));
    }

    pub unsafe fn init_hole_map(&self) {
        // DCHECK(!name##_);
        self.m().hole_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().hole_map(),
        ));
    }

    pub unsafe fn init_hole_nan_value(&self) {
        // DCHECK(!name##_);
        self.m().hole_nan_value = OptionalHeapNumberRef::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().hole_nan_value(),
        ));
    }

    pub unsafe fn init_i_string(&self) {
        // DCHECK(!name##_);
        self.m().i_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().i_string(),
        ));
    }

    pub unsafe fn init_infinity_value(&self) {
        // DCHECK(!name##_);
        self.m().infinity_value = OptionalHeapNumberRef::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().infinity_value(),
        ));
    }

    pub unsafe fn init_infinity_string(&self) {
        // DCHECK(!name##_);
        self.m().infinity_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().infinity_string(),
        ));
    }

    pub unsafe fn init_instruction_stream_map(&self) {
        // DCHECK(!name##_);
        self.m().instruction_stream_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().instruction_stream_map(),
        ));
    }

    pub unsafe fn init_int16_array_string(&self) {
        // DCHECK(!name##_);
        self.m().int16_array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().int16_array_string(),
        ));
    }

    pub unsafe fn init_int32_array_string(&self) {
        // DCHECK(!name##_);
        self.m().int32_array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().int32_array_string(),
        ));
    }

    pub unsafe fn init_int8_array_string(&self) {
        // DCHECK(!name##_);
        self.m().int8_array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().int8_array_string(),
        ));
    }

    pub unsafe fn init_interceptor_info_map(&self) {
        // DCHECK(!name##_);
        self.m().interceptor_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().interceptor_info_map(),
        ));
    }

    pub unsafe fn init_internalized_one_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().internalized_one_byte_string_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().internalized_one_byte_string_map()),
        );
    }

    pub unsafe fn init_internalized_two_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().internalized_two_byte_string_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().internalized_two_byte_string_map()),
        );
    }

    pub unsafe fn init_interpreter_data_map(&self) {
        // DCHECK(!name##_);
        self.m().interpreter_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().interpreter_data_map(),
        ));
    }

    pub unsafe fn init_invalid_prototype_validity_cell(&self) {
        // DCHECK(!name##_);
        self.m().invalid_prototype_validity_cell = OptionalCellRef::from_ref_cell_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().invalid_prototype_validity_cell()),
        );
    }

    pub unsafe fn init_invalid_date_string(&self) {
        // DCHECK(!name##_);
        self.m().invalid_date_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().invalid_date_string(),
        ));
    }

    pub unsafe fn init_ir_regexp_data_map(&self) {
        // DCHECK(!name##_);
        self.m().ir_regexp_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ir_regexp_data_map(),
        ));
    }

    pub unsafe fn init_iterator_string(&self) {
        // DCHECK(!name##_);
        self.m().iterator_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().iterator_string(),
        ));
    }

    pub unsafe fn init_js_message_object_map(&self) {
        // DCHECK(!name##_);
        self.m().message_object_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().message_object_map(),
        ));
    }

    pub unsafe fn init_j_string(&self) {
        // DCHECK(!name##_);
        self.m().j_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().j_string(),
        ));
    }

    pub unsafe fn init_k_string(&self) {
        // DCHECK(!name##_);
        self.m().k_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().k_string(),
        ));
    }

    pub unsafe fn init_l_string(&self) {
        // DCHECK(!name##_);
        self.m().l_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().l_string(),
        ));
    }

    pub unsafe fn init_link_error_string(&self) {
        // DCHECK(!name##_);
        self.m().link_error_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().link_error_string(),
        ));
    }

    pub unsafe fn init_load_handler1_map(&self) {
        // DCHECK(!name##_);
        self.m().load_handler1_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().load_handler1_map(),
        ));
    }

    pub unsafe fn init_load_handler2_map(&self) {
        // DCHECK(!name##_);
        self.m().load_handler2_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().load_handler2_map(),
        ));
    }

    pub unsafe fn init_load_handler3_map(&self) {
        // DCHECK(!name##_);
        self.m().load_handler3_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().load_handler3_map(),
        ));
    }

    pub unsafe fn init_load_handler4_map(&self) {
        // DCHECK(!name##_);
        self.m().load_handler4_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().load_handler4_map(),
        ));
    }

    pub unsafe fn init_load_handler5_map(&self) {
        // DCHECK(!name##_);
        self.m().load_handler5_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().load_handler5_map(),
        ));
    }

    pub unsafe fn init_m_string(&self) {
        // DCHECK(!name##_);
        self.m().m_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().m_string(),
        ));
    }

    pub unsafe fn init_many_closures_cell(&self) {
        // DCHECK(!name##_);
        self.m().many_closures_cell = OptionalFeedbackCellRef::from_ref_feedback_cell_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().many_closures_cell()),
        );
    }

    pub unsafe fn init_many_closures_cell_map(&self) {
        // DCHECK(!name##_);
        self.m().many_closures_cell_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().many_closures_cell_map(),
        ));
    }

    pub unsafe fn init_map_iterator_string(&self) {
        // DCHECK(!name##_);
        self.m().map_iterator_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().map_iterator_string(),
        ));
    }

    pub unsafe fn init_map_string(&self) {
        // DCHECK(!name##_);
        self.m().map_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().map_string(),
        ));
    }

    pub unsafe fn init_max_safe_integer(&self) {
        // DCHECK(!name##_);
        self.m().max_safe_integer = OptionalHeapNumberRef::from_ref_heap_number_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().max_safe_integer()),
        );
    }

    pub unsafe fn init_max_uint32(&self) {
        // DCHECK(!name##_);
        self.m().max_uint_32 = OptionalHeapNumberRef::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().max_uint_32(),
        ));
    }

    pub unsafe fn init_mega_dom_handler_map(&self) {
        // DCHECK(!name##_);
        self.m().mega_dom_handler_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().mega_dom_handler_map(),
        ));
    }

    pub unsafe fn init_meta_map(&self) {
        // DCHECK(!name##_);
        self.m().meta_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().meta_map(),
        ));
    }

    pub unsafe fn init_minus_infinity_value(&self) {
        // DCHECK(!name##_);
        self.m().minus_infinity_value = OptionalHeapNumberRef::from_ref_heap_number_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().minus_infinity_value()),
        );
    }

    pub unsafe fn init_minus_zero_value(&self) {
        // DCHECK(!name##_);
        self.m().minus_zero_value = OptionalHeapNumberRef::from_ref_heap_number_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().minus_zero_value()),
        );
    }

    pub unsafe fn init_module_info_map(&self) {
        // DCHECK(!name##_);
        self.m().module_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().module_info_map(),
        ));
    }

    pub unsafe fn init_module_request_map(&self) {
        // DCHECK(!name##_);
        self.m().module_request_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().module_request_map(),
        ));
    }

    pub unsafe fn init_module_string(&self) {
        // DCHECK(!name##_);
        self.m().module_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().module_string(),
        ));
    }

    pub unsafe fn init_nfc_string(&self) {
        // DCHECK(!name##_);
        self.m().nfc_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().nfc_string(),
        ));
    }

    pub unsafe fn init_nfd_string(&self) {
        // DCHECK(!name##_);
        self.m().nfd_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().nfd_string(),
        ));
    }

    pub unsafe fn init_nfkc_string(&self) {
        // DCHECK(!name##_);
        self.m().nfkc_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().nfkc_string(),
        ));
    }

    pub unsafe fn init_nfkd_string(&self) {
        // DCHECK(!name##_);
        self.m().nfkd_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().nfkd_string(),
        ));
    }

    pub unsafe fn init_n_string(&self) {
        // DCHECK(!name##_);
        self.m().n_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().n_string(),
        ));
    }

    pub unsafe fn init_nan_string(&self) {
        // DCHECK(!name##_);
        self.m().nan_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().nan_string(),
        ));
    }

    pub unsafe fn init_name_dictionary_map(&self) {
        // DCHECK(!name##_);
        self.m().name_dictionary_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().name_dictionary_map(),
        ));
    }

    pub unsafe fn init_name_to_index_hash_table_map(&self) {
        // DCHECK(!name##_);
        self.m().name_to_index_hash_table_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().name_to_index_hash_table_map(),
        ));
    }

    pub unsafe fn init_nan_value(&self) {
        // DCHECK(!name##_);
        self.m().nan_value = OptionalHeapNumberRef::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().nan_value(),
        ));
    }

    pub unsafe fn init_native_scope_info(&self) {
        // DCHECK(!name##_);
        self.m().native_scope_info = OptionalScopeInfoRef::from_ref_scope_info_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().native_scope_info()),
        );
    }

    pub unsafe fn init_no_closures_cell_map(&self) {
        // DCHECK(!name##_);
        self.m().no_closures_cell_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().no_closures_cell_map(),
        ));
    }

    pub unsafe fn init_no_op_indexed_interceptor_info(&self) {
        // DCHECK(!name##_);
        self.m().noop_indexed_interceptor_info = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().noop_indexed_interceptor_info()),
        );
    }

    pub unsafe fn init_no_op_named_interceptor_info(&self) {
        // DCHECK(!name##_);
        self.m().noop_named_interceptor_info = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().noop_named_interceptor_info()),
        );
    }

    pub unsafe fn init_null_map(&self) {
        // DCHECK(!name##_);
        self.m().null_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().null_map(),
        ));
    }

    pub unsafe fn init_null_value(&self) {
        // DCHECK(!name##_);
        self.m().null_value = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().null_value(),
        ));
    }

    pub unsafe fn init_number_dictionary_map(&self) {
        // DCHECK(!name##_);
        self.m().number_dictionary_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().number_dictionary_map(),
        ));
    }

    pub unsafe fn init_number_string(&self) {
        // DCHECK(!name##_);
        self.m().number_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().number_string(),
        ));
    }

    pub unsafe fn init_o_string(&self) {
        // DCHECK(!name##_);
        self.m().o_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().o_string(),
        ));
    }

    pub unsafe fn init_object_boilerplate_description_map(&self) {
        // DCHECK(!name##_);
        self.m().object_boilerplate_description_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().object_boilerplate_description_map(),
            ));
    }

    pub unsafe fn init_object_template_info_map(&self) {
        // DCHECK(!name##_);
        self.m().object_template_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().object_template_info_map(),
        ));
    }

    pub unsafe fn init_object_prototype_string(&self) {
        // DCHECK(!name##_);
        self.m().object_prototype_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().object_prototype_string()),
        );
    }

    pub unsafe fn init_object_string(&self) {
        // DCHECK(!name##_);
        self.m().object_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().object_string(),
        ));
    }

    pub unsafe fn init_on_heap_basic_block_profiler_data_map(&self) {
        // DCHECK(!name##_);
        self.m().on_heap_basic_block_profiler_data_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().on_heap_basic_block_profiler_data_map(),
            ));
    }

    pub unsafe fn init_one_closure_cell_map(&self) {
        // DCHECK(!name##_);
        self.m().one_closure_cell_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().one_closure_cell_map(),
        ));
    }

    pub unsafe fn init_one_pointer_filler_map(&self) {
        // DCHECK(!name##_);
        self.m().one_pointer_filler_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().one_pointer_filler_map(),
        ));
    }

    pub unsafe fn init_optimized_out(&self) {
        // DCHECK(!name##_);
        self.m().optimized_out = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().optimized_out(),
        ));
    }

    pub unsafe fn init_ordered_hash_map_map(&self) {
        // DCHECK(!name##_);
        self.m().ordered_hash_map_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ordered_hash_map_map(),
        ));
    }

    pub unsafe fn init_ordered_hash_set_map(&self) {
        // DCHECK(!name##_);
        self.m().ordered_hash_set_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ordered_hash_set_map(),
        ));
    }

    pub unsafe fn init_ordered_name_dictionary_map(&self) {
        // DCHECK(!name##_);
        self.m().ordered_name_dictionary_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ordered_name_dictionary_map(),
        ));
    }

    pub unsafe fn init_p_string(&self) {
        // DCHECK(!name##_);
        self.m().p_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().p_string(),
        ));
    }

    pub unsafe fn init_preallocated_number_string_table(&self) {
        // DCHECK(!name##_);
        self.m().preallocated_number_string_table = OptionalFixedArrayRef::from_ref_fixed_array_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().preallocated_number_string_table()),
        );
    }

    pub unsafe fn init_preparse_data_map(&self) {
        // DCHECK(!name##_);
        self.m().preparse_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().preparse_data_map(),
        ));
    }

    pub unsafe fn init_promise_capability_map(&self) {
        // DCHECK(!name##_);
        self.m().promise_capability_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().promise_capability_map(),
        ));
    }

    pub unsafe fn init_promise_fulfill_reaction_job_task_map(&self) {
        // DCHECK(!name##_);
        self.m().promise_fulfill_reaction_job_task_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().promise_fulfill_reaction_job_task_map(),
            ));
    }

    pub unsafe fn init_promise_hole_value(&self) {
        // DCHECK(!name##_);
        self.m().promise_hole_value = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().promise_hole_value()),
        );
    }

    pub unsafe fn init_promise_reaction_map(&self) {
        // DCHECK(!name##_);
        self.m().promise_reaction_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().promise_reaction_map(),
        ));
    }

    pub unsafe fn init_promise_reject_reaction_job_task_map(&self) {
        // DCHECK(!name##_);
        self.m().promise_reject_reaction_job_task_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().promise_reject_reaction_job_task_map(),
            ));
    }

    pub unsafe fn init_promise_resolve_thenable_job_task_map(&self) {
        // DCHECK(!name##_);
        self.m().promise_resolve_thenable_job_task_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().promise_resolve_thenable_job_task_map(),
            ));
    }

    pub unsafe fn init_promise_string(&self) {
        // DCHECK(!name##_);
        self.m().promise_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().promise_string(),
        ));
    }

    pub unsafe fn init_property_array_map(&self) {
        // DCHECK(!name##_);
        self.m().property_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().property_array_map(),
        ));
    }

    pub unsafe fn init_property_cell_hole_value(&self) {
        // DCHECK(!name##_);
        self.m().property_cell_hole_value = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().property_cell_hole_value()),
        );
    }

    pub unsafe fn init_property_descriptor_object_map(&self) {
        // DCHECK(!name##_);
        self.m().property_descriptor_object_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().property_descriptor_object_map()),
        );
    }

    pub unsafe fn init_protected_fixed_array_map(&self) {
        // DCHECK(!name##_);
        self.m().protected_fixed_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().protected_fixed_array_map(),
        ));
    }

    pub unsafe fn init_protected_weak_fixed_array_map(&self) {
        // DCHECK(!name##_);
        self.m().protected_weak_fixed_array_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().protected_weak_fixed_array_map()),
        );
    }

    pub unsafe fn init_prototype_info_map(&self) {
        // DCHECK(!name##_);
        self.m().prototype_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().prototype_info_map(),
        ));
    }

    pub unsafe fn init_prototype_shared_closure_info_map(&self) {
        // DCHECK(!name##_);
        self.m().prototype_shared_closure_info_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().prototype_shared_closure_info_map()),
        );
    }

    pub unsafe fn init_proxy_string(&self) {
        // DCHECK(!name##_);
        self.m().proxy_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().proxy_string(),
        ));
    }

    pub unsafe fn init_q_string(&self) {
        // DCHECK(!name##_);
        self.m().q_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().q_string(),
        ));
    }

    pub unsafe fn init_r_string(&self) {
        // DCHECK(!name##_);
        self.m().r_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().r_string(),
        ));
    }

    pub unsafe fn init_range_error_string(&self) {
        // DCHECK(!name##_);
        self.m().range_error_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().range_error_string(),
        ));
    }

    pub unsafe fn init_reference_error_string(&self) {
        // DCHECK(!name##_);
        self.m().reference_error_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().reference_error_string()),
        );
    }

    pub unsafe fn init_reflect_get_string(&self) {
        // DCHECK(!name##_);
        self.m().reflect_get_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().reflect_get_string(),
        ));
    }

    pub unsafe fn init_reflect_has_string(&self) {
        // DCHECK(!name##_);
        self.m().reflect_has_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().reflect_has_string(),
        ));
    }

    pub unsafe fn init_regexp_boilerplate_description_map(&self) {
        // DCHECK(!name##_);
        self.m().regexp_boilerplate_description_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().regexp_boilerplate_description_map(),
            ));
    }

    pub unsafe fn init_regexp_data_map(&self) {
        // DCHECK(!name##_);
        self.m().regexp_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().regexp_data_map(),
        ));
    }

    pub unsafe fn init_regexp_data_wrapper_map(&self) {
        // DCHECK(!name##_);
        self.m().regexp_data_wrapper_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().regexp_data_wrapper_map(),
        ));
    }

    pub unsafe fn init_regexp_match_info_map(&self) {
        // DCHECK(!name##_);
        self.m().regexp_match_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().regexp_match_info_map(),
        ));
    }

    pub unsafe fn init_regexp_string(&self) {
        // DCHECK(!name##_);
        self.m().regexp_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().regexp_string(),
        ));
    }

    pub unsafe fn init_registered_symbol_table_map(&self) {
        // DCHECK(!name##_);
        self.m().registered_symbol_table_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().registered_symbol_table_map(),
        ));
    }

    pub unsafe fn init_resizable_array_buffer_string(&self) {
        // DCHECK(!name##_);
        self.m().resizable_array_buffer_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().resizable_array_buffer_string()),
        );
    }

    pub unsafe fn init_runtime_error_string(&self) {
        // DCHECK(!name##_);
        self.m().runtime_error_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().runtime_error_string(),
        ));
    }

    pub unsafe fn init_s_string(&self) {
        // DCHECK(!name##_);
        self.m().s_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().s_string(),
        ));
    }

    pub unsafe fn init_scope_info_map(&self) {
        // DCHECK(!name##_);
        self.m().scope_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().scope_info_map(),
        ));
    }

    pub unsafe fn init_script_context_table_map(&self) {
        // DCHECK(!name##_);
        self.m().script_context_table_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().script_context_table_map(),
        ));
    }

    pub unsafe fn init_script_map(&self) {
        // DCHECK(!name##_);
        self.m().script_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().script_map(),
        ));
    }

    pub unsafe fn init_script_or_module_map(&self) {
        // DCHECK(!name##_);
        self.m().script_or_module_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().script_or_module_map(),
        ));
    }

    pub unsafe fn init_script_string(&self) {
        // DCHECK(!name##_);
        self.m().script_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().script_string(),
        ));
    }

    pub unsafe fn init_segment_iterator_string(&self) {
        // DCHECK(!name##_);
        self.m().segment_iterator_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().segment_iterator_string()),
        );
    }

    pub unsafe fn init_segments_string(&self) {
        // DCHECK(!name##_);
        self.m().segments_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().segments_string(),
        ));
    }

    pub unsafe fn init_self_reference_marker(&self) {
        // DCHECK(!name##_);
        self.m().self_reference_marker = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().self_reference_marker()),
        );
    }

    pub unsafe fn init_seq_one_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().seq_one_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().seq_one_byte_string_map(),
        ));
    }

    pub unsafe fn init_seq_two_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().seq_two_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().seq_two_byte_string_map(),
        ));
    }

    pub unsafe fn init_set_iterator_string(&self) {
        // DCHECK(!name##_);
        self.m().set_iterator_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().set_iterator_string(),
        ));
    }

    pub unsafe fn init_set_string(&self) {
        // DCHECK(!name##_);
        self.m().set_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().set_string(),
        ));
    }

    pub unsafe fn init_shadow_realm_scope_info(&self) {
        // DCHECK(!name##_);
        self.m().shadow_realm_scope_info = OptionalScopeInfoRef::from_ref_scope_info_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().shadow_realm_scope_info()),
        );
    }

    pub unsafe fn init_shadow_realm_string(&self) {
        // DCHECK(!name##_);
        self.m().shadow_realm_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().shadow_realm_string(),
        ));
    }

    pub unsafe fn init_shared_array_buffer_string(&self) {
        // DCHECK(!name##_);
        self.m().shared_array_buffer_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().shared_array_buffer_string()),
        );
    }

    pub unsafe fn init_shared_external_one_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().shared_external_one_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().shared_external_one_byte_string_map(),
            ));
    }

    pub unsafe fn init_shared_external_two_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().shared_external_two_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().shared_external_two_byte_string_map(),
            ));
    }

    pub unsafe fn init_shared_function_info_map(&self) {
        // DCHECK(!name##_);
        self.m().shared_function_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().shared_function_info_map(),
        ));
    }

    pub unsafe fn init_shared_function_info_wrapper_map(&self) {
        // DCHECK(!name##_);
        self.m().shared_function_info_wrapper_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().shared_function_info_wrapper_map()),
        );
    }

    pub unsafe fn init_shared_seq_one_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().shared_seq_one_byte_string_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().shared_seq_one_byte_string_map()),
        );
    }

    pub unsafe fn init_shared_seq_two_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().shared_seq_two_byte_string_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().shared_seq_two_byte_string_map()),
        );
    }

    pub unsafe fn init_shared_uncached_external_one_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().shared_uncached_external_one_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().shared_uncached_external_one_byte_string_map(),
            ));
    }

    pub unsafe fn init_shared_uncached_external_two_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().shared_uncached_external_two_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().shared_uncached_external_two_byte_string_map(),
            ));
    }

    pub unsafe fn init_simple_name_dictionary_map(&self) {
        // DCHECK(!name##_);
        self.m().simple_name_dictionary_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().simple_name_dictionary_map(),
        ));
    }

    pub unsafe fn init_simple_number_dictionary_map(&self) {
        // DCHECK(!name##_);
        self.m().simple_number_dictionary_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().simple_number_dictionary_map(),
        ));
    }

    pub unsafe fn init_sliced_one_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().sliced_one_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().sliced_one_byte_string_map(),
        ));
    }

    pub unsafe fn init_sliced_two_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().sliced_two_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().sliced_two_byte_string_map(),
        ));
    }

    pub unsafe fn init_sloppy_arguments_elements_map(&self) {
        // DCHECK(!name##_);
        self.m().sloppy_arguments_elements_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().sloppy_arguments_elements_map(),
        ));
    }

    pub unsafe fn init_small_ordered_hash_map_map(&self) {
        // DCHECK(!name##_);
        self.m().small_ordered_hash_map_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().small_ordered_hash_map_map(),
        ));
    }

    pub unsafe fn init_small_ordered_hash_set_map(&self) {
        // DCHECK(!name##_);
        self.m().small_ordered_hash_set_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().small_ordered_hash_set_map(),
        ));
    }

    pub unsafe fn init_small_ordered_name_dictionary_map(&self) {
        // DCHECK(!name##_);
        self.m().small_ordered_name_dictionary_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().small_ordered_name_dictionary_map()),
        );
    }

    pub unsafe fn init_smi_max_value_plus_one(&self) {
        // DCHECK(!name##_);
        self.m().smi_max_value_plus_one = OptionalHeapNumberRef::from_ref_heap_number_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().smi_max_value_plus_one()),
        );
    }

    pub unsafe fn init_smi_min_value(&self) {
        // DCHECK(!name##_);
        self.m().smi_min_value = OptionalHeapNumberRef::from_ref_heap_number_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().smi_min_value(),
        ));
    }

    pub unsafe fn init_sort_state_map(&self) {
        // DCHECK(!name##_);
        self.m().sort_state_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().sort_state_map(),
        ));
    }

    pub unsafe fn init_source_text_module_info_entry_map(&self) {
        // DCHECK(!name##_);
        self.m().module_info_entry_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().module_info_entry_map(),
        ));
    }

    pub unsafe fn init_source_text_module_map(&self) {
        // DCHECK(!name##_);
        self.m().source_text_module_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().source_text_module_map(),
        ));
    }

    pub unsafe fn init_stack_frame_info_map(&self) {
        // DCHECK(!name##_);
        self.m().stack_frame_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().stack_frame_info_map(),
        ));
    }

    pub unsafe fn init_stack_trace_info_map(&self) {
        // DCHECK(!name##_);
        self.m().stack_trace_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().stack_trace_info_map(),
        ));
    }

    pub unsafe fn init_stale_register(&self) {
        // DCHECK(!name##_);
        self.m().stale_register = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().stale_register(),
        ));
    }

    pub unsafe fn init_store_handler0_map(&self) {
        // DCHECK(!name##_);
        self.m().store_handler0_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().store_handler0_map(),
        ));
    }

    pub unsafe fn init_store_handler1_map(&self) {
        // DCHECK(!name##_);
        self.m().store_handler1_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().store_handler1_map(),
        ));
    }

    pub unsafe fn init_store_handler2_map(&self) {
        // DCHECK(!name##_);
        self.m().store_handler2_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().store_handler2_map(),
        ));
    }

    pub unsafe fn init_store_handler3_map(&self) {
        // DCHECK(!name##_);
        self.m().store_handler3_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().store_handler3_map(),
        ));
    }

    pub unsafe fn init_string_string(&self) {
        // DCHECK(!name##_);
        self.m().string_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().string_string(),
        ));
    }

    pub unsafe fn init_suppressed_error_string(&self) {
        // DCHECK(!name##_);
        self.m().suppressed_error_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().suppressed_error_string()),
        );
    }

    pub unsafe fn init_suspend_error_string(&self) {
        // DCHECK(!name##_);
        self.m().suspend_error_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().suspend_error_string(),
        ));
    }

    pub unsafe fn init_swiss_name_dictionary_map(&self) {
        // DCHECK(!name##_);
        self.m().swiss_name_dictionary_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().swiss_name_dictionary_map(),
        ));
    }

    pub unsafe fn init_symbol_map(&self) {
        // DCHECK(!name##_);
        self.m().symbol_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().symbol_map(),
        ));
    }

    pub unsafe fn init_symbol_iterator_string(&self) {
        // DCHECK(!name##_);
        self.m().symbol_iterator_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().symbol_iterator_string()),
        );
    }

    pub unsafe fn init_symbol_match_all_string(&self) {
        // DCHECK(!name##_);
        self.m().symbol_match_all_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().symbol_match_all_string()),
        );
    }

    pub unsafe fn init_symbol_replace_string(&self) {
        // DCHECK(!name##_);
        self.m().symbol_replace_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().symbol_replace_string()),
        );
    }

    pub unsafe fn init_symbol_species_string(&self) {
        // DCHECK(!name##_);
        self.m().symbol_species_string_ = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().symbol_species_string()),
        );
    }

    pub unsafe fn init_symbol_split_string(&self) {
        // DCHECK(!name##_);
        self.m().symbol_split_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().symbol_split_string(),
        ));
    }

    pub unsafe fn init_symbol_string(&self) {
        // DCHECK(!name##_);
        self.m().symbol_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().symbol_string(),
        ));
    }

    pub unsafe fn init_syntax_error_string(&self) {
        // DCHECK(!name##_);
        self.m().syntax_error_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().syntax_error_string(),
        ));
    }

    pub unsafe fn init_synthetic_module_map(&self) {
        // DCHECK(!name##_);
        self.m().synthetic_module_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().synthetic_module_map(),
        ));
    }

    pub unsafe fn init_t_string(&self) {
        // DCHECK(!name##_);
        self.m().t_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().t_string(),
        ));
    }

    pub unsafe fn init_tdz_hole_value(&self) {
        // DCHECK(!name##_);
        self.m().tdz_hole_value = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().tdz_hole_value(),
        ));
    }

    pub unsafe fn init_template_object_description_map(&self) {
        // DCHECK(!name##_);
        self.m().template_object_description_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().template_object_description_map()),
        );
    }

    pub unsafe fn init_termination_exception(&self) {
        // DCHECK(!name##_);
        self.m().termination_exception = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().termination_exception()),
        );
    }

    pub unsafe fn init_the_hole_value(&self) {
        // DCHECK(!name##_);
        self.m().the_hole_value = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().the_hole_value(),
        ));
    }

    pub unsafe fn init_thin_one_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().thin_one_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().thin_one_byte_string_map(),
        ));
    }

    pub unsafe fn init_thin_two_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().thin_two_byte_string_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().thin_two_byte_string_map(),
        ));
    }

    pub unsafe fn init_transition_array_map(&self) {
        // DCHECK(!name##_);
        self.m().transition_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().transition_array_map(),
        ));
    }

    pub unsafe fn init_true_value(&self) {
        // DCHECK(!name##_);
        self.m().true_value = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().true_value(),
        ));
    }

    pub unsafe fn init_trusted_byte_array_map(&self) {
        // DCHECK(!name##_);
        self.m().trusted_byte_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().trusted_byte_array_map(),
        ));
    }

    pub unsafe fn init_trusted_fixed_array_map(&self) {
        // DCHECK(!name##_);
        self.m().trusted_fixed_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().trusted_fixed_array_map(),
        ));
    }

    pub unsafe fn init_trusted_foreign_map(&self) {
        // DCHECK(!name##_);
        self.m().trusted_foreign_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().trusted_foreign_map(),
        ));
    }

    pub unsafe fn init_trusted_weak_fixed_array_map(&self) {
        // DCHECK(!name##_);
        self.m().trusted_weak_fixed_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().trusted_weak_fixed_array_map(),
        ));
    }

    pub unsafe fn init_tuple2_map(&self) {
        // DCHECK(!name##_);
        self.m().tuple2_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().tuple2_map(),
        ));
    }

    pub unsafe fn init_turbofan_bitset_type_map(&self) {
        // DCHECK(!name##_);
        self.m().turbofan_bitset_type_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().turbofan_bitset_type_map(),
        ));
    }

    pub unsafe fn init_turbofan_heap_constant_type_map(&self) {
        // DCHECK(!name##_);
        self.m().turbofan_heap_constant_type_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().turbofan_heap_constant_type_map()),
        );
    }

    pub unsafe fn init_turbofan_other_number_constant_type_map(&self) {
        // DCHECK(!name##_);
        self.m().turbofan_other_number_constant_type_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().turbofan_other_number_constant_type_map(),
            ));
    }

    pub unsafe fn init_turbofan_range_type_map(&self) {
        // DCHECK(!name##_);
        self.m().turbofan_range_type_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().turbofan_range_type_map(),
        ));
    }

    pub unsafe fn init_turbofan_union_type_map(&self) {
        // DCHECK(!name##_);
        self.m().turbofan_union_type_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().turbofan_union_type_map(),
        ));
    }

    pub unsafe fn init_turboshaft_float64_range_type_map(&self) {
        // DCHECK(!name##_);
        self.m().turboshaft_float64range_type_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().turboshaft_float64range_type_map()),
        );
    }

    pub unsafe fn init_turboshaft_float64_set_type_map(&self) {
        // DCHECK(!name##_);
        self.m().turboshaft_float64set_type_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().turboshaft_float64set_type_map()),
        );
    }

    pub unsafe fn init_turboshaft_word32_range_type_map(&self) {
        // DCHECK(!name##_);
        self.m().turboshaft_word32range_type_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().turboshaft_word32range_type_map()),
        );
    }

    pub unsafe fn init_turboshaft_word32_set_type_map(&self) {
        // DCHECK(!name##_);
        self.m().turboshaft_word32set_type_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().turboshaft_word32set_type_map(),
        ));
    }

    pub unsafe fn init_turboshaft_word64_range_type_map(&self) {
        // DCHECK(!name##_);
        self.m().turboshaft_word64range_type_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().turboshaft_word64range_type_map()),
        );
    }

    pub unsafe fn init_turboshaft_word64_set_type_map(&self) {
        // DCHECK(!name##_);
        self.m().turboshaft_word64set_type_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().turboshaft_word64set_type_map(),
        ));
    }

    pub unsafe fn init_two_pointer_filler_map(&self) {
        // DCHECK(!name##_);
        self.m().two_pointer_filler_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().two_pointer_filler_map(),
        ));
    }

    pub unsafe fn init_type_error_string(&self) {
        // DCHECK(!name##_);
        self.m().type_error_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().type_error_string(),
        ));
    }

    pub unsafe fn init_typed_array_length_string(&self) {
        // DCHECK(!name##_);
        self.m().typed_array_length_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().typed_array_length_string()),
        );
    }

    pub unsafe fn init_uri_error_string(&self) {
        // DCHECK(!name##_);
        self.m().uri_error_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().uri_error_string(),
        ));
    }

    pub unsafe fn init_utc_string(&self) {
        // DCHECK(!name##_);
        self.m().utc_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().utc_string(),
        ));
    }

    pub unsafe fn init_u_string(&self) {
        // DCHECK(!name##_);
        self.m().u_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().u_string(),
        ));
    }

    pub unsafe fn init_uint16_array_string(&self) {
        // DCHECK(!name##_);
        self.m().uint16_array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().uint16_array_string(),
        ));
    }

    pub unsafe fn init_uint32_array_string(&self) {
        // DCHECK(!name##_);
        self.m().uint32_array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().uint32_array_string(),
        ));
    }

    pub unsafe fn init_uint8_array_string(&self) {
        // DCHECK(!name##_);
        self.m().uint8_array_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().uint8_array_string(),
        ));
    }

    pub unsafe fn init_uint8_clamped_array_string(&self) {
        // DCHECK(!name##_);
        self.m().uint8_clamped_array_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().uint8_clamped_array_string()),
        );
    }

    pub unsafe fn init_uncached_external_internalized_one_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().uncached_external_internalized_one_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().uncached_external_internalized_one_byte_string_map(),
            ));
    }

    pub unsafe fn init_uncached_external_internalized_two_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().uncached_external_internalized_two_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().uncached_external_internalized_two_byte_string_map(),
            ));
    }

    pub unsafe fn init_uncached_external_one_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().uncached_external_one_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().uncached_external_one_byte_string_map(),
            ));
    }

    pub unsafe fn init_uncached_external_two_byte_string_map(&self) {
        // DCHECK(!name##_);
        self.m().uncached_external_two_byte_string_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().uncached_external_two_byte_string_map(),
            ));
    }

    pub unsafe fn init_uncompiled_data_with_preparse_data_and_job_map(&self) {
        // DCHECK(!name##_);
        self.m().uncompiled_data_with_preparse_data_and_job_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().uncompiled_data_with_preparse_data_and_job_map(),
            ));
    }

    pub unsafe fn init_uncompiled_data_with_preparse_data_map(&self) {
        // DCHECK(!name##_);
        self.m().uncompiled_data_with_preparse_data_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().uncompiled_data_with_preparse_data_map(),
            ));
    }

    pub unsafe fn init_uncompiled_data_without_preparse_data_map(&self) {
        // DCHECK(!name##_);
        self.m().uncompiled_data_without_preparse_data_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().uncompiled_data_without_preparse_data_map(),
            ));
    }

    pub unsafe fn init_uncompiled_data_without_preparse_data_with_job_map(&self) {
        // DCHECK(!name##_);
        self.m().uncompiled_data_without_preparse_data_with_job_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().uncompiled_data_without_preparse_data_with_job_map(),
            ));
    }

    pub unsafe fn init_undefined_context_cell(&self) {
        // DCHECK(!name##_);
        self.m().undefined_context_cell = OptionalContextCellRef::from_ref_context_cell_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().undefined_context_cell()),
        );
    }

    pub unsafe fn init_undefined_map(&self) {
        // DCHECK(!name##_);
        self.m().undefined_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().undefined_map(),
        ));
    }

    pub unsafe fn init_undefined_nan_value(&self) {
        // DCHECK(!name##_);
        self.m().undefined_nan_value = OptionalHeapNumberRef::from_ref_heap_number_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().undefined_nan_value()),
        );
    }

    pub unsafe fn init_undefined_value(&self) {
        // DCHECK(!name##_);
        self.m().undefined_value = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().undefined_value()),
        );
    }

    pub unsafe fn init_uninitialized_heap_number_map(&self) {
        // DCHECK(!name##_);
        self.m().uninitialized_heap_number_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().uninitialized_heap_number_map(),
        ));
    }

    pub unsafe fn init_uninitialized_value(&self) {
        // DCHECK(!name##_);
        self.m().uninitialized_value = OptionalHeapObjectRef::from_ref_heap_object_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().uninitialized_value()),
        );
    }

    pub unsafe fn init_v_string(&self) {
        // DCHECK(!name##_);
        self.m().v_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().v_string(),
        ));
    }

    pub unsafe fn init_w_string(&self) {
        // DCHECK(!name##_);
        self.m().w_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().w_string(),
        ));
    }

    pub unsafe fn init_wasm_capi_function_data_map(&self) {
        // DCHECK(!name##_);
        self.m().wasm_capi_function_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().wasm_capi_function_data_map(),
        ));
    }

    pub unsafe fn init_wasm_continuation_object_map(&self) {
        // DCHECK(!name##_);
        self.m().wasm_continuation_object_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().wasm_continuation_object_map(),
        ));
    }

    pub unsafe fn init_wasm_dispatch_table_for_imports_map(&self) {
        // DCHECK(!name##_);
        self.m().wasm_dispatch_table_for_imports_map =
            OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().wasm_dispatch_table_for_imports_map(),
            ));
    }

    pub unsafe fn init_wasm_dispatch_table_map(&self) {
        // DCHECK(!name##_);
        self.m().wasm_dispatch_table_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().wasm_dispatch_table_map(),
        ));
    }

    pub unsafe fn init_wasm_exception_tag_map(&self) {
        // DCHECK(!name##_);
        self.m().wasm_exception_tag_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().wasm_exception_tag_map(),
        ));
    }

    pub unsafe fn init_wasm_exported_function_data_map(&self) {
        // DCHECK(!name##_);
        self.m().wasm_exported_function_data_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().wasm_exported_function_data_map()),
        );
    }

    pub unsafe fn init_wasm_fast_api_call_data_map(&self) {
        // DCHECK(!name##_);
        self.m().wasm_fast_api_call_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().wasm_fast_api_call_data_map(),
        ));
    }

    pub unsafe fn init_wasm_func_ref_map(&self) {
        // DCHECK(!name##_);
        self.m().wasm_func_ref_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().wasm_func_ref_map(),
        ));
    }

    pub unsafe fn init_wasm_import_data_map(&self) {
        // DCHECK(!name##_);
        self.m().wasm_import_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().wasm_import_data_map(),
        ));
    }

    pub unsafe fn init_wasm_internal_function_map(&self) {
        // DCHECK(!name##_);
        self.m().wasm_internal_function_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().wasm_internal_function_map(),
        ));
    }

    pub unsafe fn init_wasm_null(&self) {
        // DCHECK(!name##_);
        self.m().wasm_null = OptionalHeapObjectRef::from_ref_heap_object_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().wasm_null(),
        ));
    }

    pub unsafe fn init_wasm_null_map(&self) {
        // DCHECK(!name##_);
        self.m().wasm_null_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().wasm_null_map(),
        ));
    }

    pub unsafe fn init_wasm_resume_data_map(&self) {
        // DCHECK(!name##_);
        self.m().wasm_resume_data_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().wasm_resume_data_map(),
        ));
    }

    pub unsafe fn init_wasm_stack_object_map(&self) {
        // DCHECK(!name##_);
        self.m().wasm_stack_object_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().wasm_stack_object_map(),
        ));
    }

    pub unsafe fn init_wasm_string_view_iter_map(&self) {
        // DCHECK(!name##_);
        self.m().wasm_string_view_iter_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().wasm_string_view_iter_map(),
        ));
    }

    pub unsafe fn init_wasm_suspender_object_map(&self) {
        // DCHECK(!name##_);
        self.m().wasm_suspender_object_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().wasm_suspender_object_map(),
        ));
    }

    pub unsafe fn init_wasm_trusted_instance_data_map(&self) {
        // DCHECK(!name##_);
        self.m().wasm_trusted_instance_data_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().wasm_trusted_instance_data_map()),
        );
    }

    pub unsafe fn init_wasm_type_info_map(&self) {
        // DCHECK(!name##_);
        self.m().wasm_type_info_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().wasm_type_info_map(),
        ));
    }

    pub unsafe fn init_weak_array_list_map(&self) {
        // DCHECK(!name##_);
        self.m().weak_array_list_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().weak_array_list_map(),
        ));
    }

    pub unsafe fn init_weak_cell_map(&self) {
        // DCHECK(!name##_);
        self.m().weak_cell_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().weak_cell_map(),
        ));
    }

    pub unsafe fn init_weak_fixed_array_map(&self) {
        // DCHECK(!name##_);
        self.m().weak_fixed_array_map = OptionalMapRef::from_ref_map_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().weak_fixed_array_map(),
        ));
    }

    pub unsafe fn init_weak_homomorphic_fixed_array_map(&self) {
        // DCHECK(!name##_);
        self.m().weak_homomorphic_fixed_array_map = OptionalMapRef::from_ref_map_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().weak_homomorphic_fixed_array_map()),
        );
    }

    pub unsafe fn init_weak_map_string(&self) {
        // DCHECK(!name##_);
        self.m().weak_map_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().weak_map_string(),
        ));
    }

    pub unsafe fn init_weak_ref_string(&self) {
        // DCHECK(!name##_);
        self.m().weak_ref_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().weak_ref_string(),
        ));
    }

    pub unsafe fn init_weak_set_string(&self) {
        // DCHECK(!name##_);
        self.m().weak_set_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().weak_set_string(),
        ));
    }

    pub unsafe fn init_web_assembly_exception_string(&self) {
        // DCHECK(!name##_);
        self.m().web_assembly_exception_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().web_assembly_exception_string()),
        );
    }

    pub unsafe fn init_web_assembly_module_string(&self) {
        // DCHECK(!name##_);
        self.m().web_assembly_module_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().web_assembly_module_string()),
        );
    }

    pub unsafe fn init_x_string(&self) {
        // DCHECK(!name##_);
        self.m().x_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().x_string(),
        ));
    }

    pub unsafe fn init_y_string(&self) {
        // DCHECK(!name##_);
        self.m().y_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().y_string(),
        ));
    }

    pub unsafe fn init_z_string(&self) {
        // DCHECK(!name##_);
        self.m().z_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().z_string(),
        ));
    }

    pub unsafe fn inita_string(&self) {
        // DCHECK(!name##_);
        self.m().a_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().a_string_2(),
        ));
    }

    pub unsafe fn initaccounting_string(&self) {
        // DCHECK(!name##_);
        self.m().accounting_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().accounting_string(),
        ));
    }

    pub unsafe fn initadd_string(&self) {
        // DCHECK(!name##_);
        self.m().add_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().add_string(),
        ));
    }

    pub unsafe fn initadopt_text_string(&self) {
        // DCHECK(!name##_);
        self.m().adopt_text_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().adopt_text_string(),
        ));
    }

    pub unsafe fn initalphabet_string(&self) {
        // DCHECK(!name##_);
        self.m().alphabet_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().alphabet_string(),
        ));
    }

    pub unsafe fn initalways_string(&self) {
        // DCHECK(!name##_);
        self.m().always_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().always_string(),
        ));
    }

    pub unsafe fn initampersand_string(&self) {
        // DCHECK(!name##_);
        self.m().ampersand_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ampersand_string(),
        ));
    }

    pub unsafe fn initanonymous_string(&self) {
        // DCHECK(!name##_);
        self.m().anonymous_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().anonymous_string(),
        ));
    }

    pub unsafe fn initapply_string(&self) {
        // DCHECK(!name##_);
        self.m().apply_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().apply_string(),
        ));
    }

    pub unsafe fn initapproximately_sign_string(&self) {
        // DCHECK(!name##_);
        self.m().approximately_sign_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().approximately_sign_string()),
        );
    }

    pub unsafe fn initarguments_string(&self) {
        // DCHECK(!name##_);
        self.m().arguments_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().arguments_string_2(),
        ));
    }

    pub unsafe fn initarguments_to_string(&self) {
        // DCHECK(!name##_);
        self.m().arguments_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().arguments_to_string(),
        ));
    }

    pub unsafe fn initarray_buffer_wasm_memory_symbol(&self) {
        // DCHECK(!name##_);
        self.m().array_buffer_wasm_memory_symbol = OptionalSymbolRef::from_ref_symbol_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().array_buffer_wasm_memory_symbol()),
        );
    }

    pub unsafe fn initarray_to_string(&self) {
        // DCHECK(!name##_);
        self.m().array_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().array_to_string(),
        ));
    }

    pub unsafe fn initas_string(&self) {
        // DCHECK(!name##_);
        self.m().as_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().as_string(),
        ));
    }

    pub unsafe fn initascii_ack_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_ack_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_ack_string(),
        ));
    }

    pub unsafe fn initascii_bel_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_bel_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_bel_string(),
        ));
    }

    pub unsafe fn initascii_bs_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_bs_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_bs_string(),
        ));
    }

    pub unsafe fn initascii_can_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_can_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_can_string(),
        ));
    }

    pub unsafe fn initascii_cr_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_cr_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_cr_string(),
        ));
    }

    pub unsafe fn initascii_dc1_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_dc1_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_dc1_string(),
        ));
    }

    pub unsafe fn initascii_dc2_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_dc2_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_dc2_string(),
        ));
    }

    pub unsafe fn initascii_dc3_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_dc3_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_dc3_string(),
        ));
    }

    pub unsafe fn initascii_dc4_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_dc4_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_dc4_string(),
        ));
    }

    pub unsafe fn initascii_del_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_del_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_del_string(),
        ));
    }

    pub unsafe fn initascii_dle_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_dle_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_dle_string(),
        ));
    }

    pub unsafe fn initascii_em_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_em_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_em_string(),
        ));
    }

    pub unsafe fn initascii_enq_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_enq_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_enq_string(),
        ));
    }

    pub unsafe fn initascii_eot_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_eot_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_eot_string(),
        ));
    }

    pub unsafe fn initascii_esc_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_esc_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_esc_string(),
        ));
    }

    pub unsafe fn initascii_etb_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_etb_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_etb_string(),
        ));
    }

    pub unsafe fn initascii_etx_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_etx_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_etx_string(),
        ));
    }

    pub unsafe fn initascii_ff_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_ff_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_ff_string(),
        ));
    }

    pub unsafe fn initascii_fs_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_fs_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_fs_string(),
        ));
    }

    pub unsafe fn initascii_gs_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_gs_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_gs_string(),
        ));
    }

    pub unsafe fn initascii_ht_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_ht_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_ht_string(),
        ));
    }

    pub unsafe fn initascii_lf_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_lf_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_lf_string(),
        ));
    }

    pub unsafe fn initascii_nak_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_nak_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_nak_string(),
        ));
    }

    pub unsafe fn initascii_nul_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_nul_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_nul_string(),
        ));
    }

    pub unsafe fn initascii_rs_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_rs_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_rs_string(),
        ));
    }

    pub unsafe fn initascii_si_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_si_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_si_string(),
        ));
    }

    pub unsafe fn initascii_so_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_so_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_so_string(),
        ));
    }

    pub unsafe fn initascii_soh_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_soh_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_soh_string(),
        ));
    }

    pub unsafe fn initascii_stx_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_stx_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_stx_string(),
        ));
    }

    pub unsafe fn initascii_sub_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_sub_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_sub_string(),
        ));
    }

    pub unsafe fn initascii_syn_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_syn_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_syn_string(),
        ));
    }

    pub unsafe fn initascii_us_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_us_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_us_string(),
        ));
    }

    pub unsafe fn initascii_vt_string(&self) {
        // DCHECK(!name##_);
        self.m().ascii_vt_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ascii_vt_string(),
        ));
    }

    pub unsafe fn initassert_string(&self) {
        // DCHECK(!name##_);
        self.m().assert_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().assert_string(),
        ));
    }

    pub unsafe fn initasterisk_string(&self) {
        // DCHECK(!name##_);
        self.m().asterisk_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().asterisk_string(),
        ));
    }

    pub unsafe fn initasync_dispose_symbol(&self) {
        // DCHECK(!name##_);
        self.m().async_dispose_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().async_dispose_symbol(),
        ));
    }

    pub unsafe fn initasync_iterator_symbol(&self) {
        // DCHECK(!name##_);
        self.m().async_iterator_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().async_iterator_symbol(),
        ));
    }

    pub unsafe fn initasync_string(&self) {
        // DCHECK(!name##_);
        self.m().async_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().async_string(),
        ));
    }

    pub unsafe fn initat_sign_string(&self) {
        // DCHECK(!name##_);
        self.m().at_sign_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().at_sign_string(),
        ));
    }

    pub unsafe fn initauto_string(&self) {
        // DCHECK(!name##_);
        self.m().auto_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().auto_string(),
        ));
    }

    pub unsafe fn initb_string(&self) {
        // DCHECK(!name##_);
        self.m().b_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().b_string_2(),
        ));
    }

    pub unsafe fn initbackslash_string(&self) {
        // DCHECK(!name##_);
        self.m().backslash_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().backslash_string(),
        ));
    }

    pub unsafe fn initbacktick_string(&self) {
        // DCHECK(!name##_);
        self.m().backtick_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().backtick_string(),
        ));
    }

    pub unsafe fn initbase_name_string(&self) {
        // DCHECK(!name##_);
        self.m().base_name_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().base_name_string(),
        ));
    }

    pub unsafe fn initbigint_string(&self) {
        // DCHECK(!name##_);
        self.m().bigint_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().bigint_string_2(),
        ));
    }

    pub unsafe fn initbind_string(&self) {
        // DCHECK(!name##_);
        self.m().bind_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().bind_string(),
        ));
    }

    pub unsafe fn initblank_string(&self) {
        // DCHECK(!name##_);
        self.m().blank_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().blank_string(),
        ));
    }

    pub unsafe fn initboolean_string(&self) {
        // DCHECK(!name##_);
        self.m().boolean_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().boolean_string_2(),
        ));
    }

    pub unsafe fn initboolean_to_string(&self) {
        // DCHECK(!name##_);
        self.m().boolean_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().boolean_to_string(),
        ));
    }

    pub unsafe fn initbound_string(&self) {
        // DCHECK(!name##_);
        self.m().bound__string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().bound__string(),
        ));
    }

    pub unsafe fn initbreak_type_string(&self) {
        // DCHECK(!name##_);
        self.m().break_type_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().break_type_string(),
        ));
    }

    pub unsafe fn initbuffer_string(&self) {
        // DCHECK(!name##_);
        self.m().buffer_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().buffer_string(),
        ));
    }

    pub unsafe fn initbyte_length_string(&self) {
        // DCHECK(!name##_);
        self.m().byte_length_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().byte_length_string(),
        ));
    }

    pub unsafe fn initbyte_offset_string(&self) {
        // DCHECK(!name##_);
        self.m().byte_offset_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().byte_offset_string(),
        ));
    }

    pub unsafe fn initc_string(&self) {
        // DCHECK(!name##_);
        self.m().c_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().c_string_2(),
        ));
    }

    pub unsafe fn initcalendar_id_string(&self) {
        // DCHECK(!name##_);
        self.m().calendar_id_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().calendar_id_string(),
        ));
    }

    pub unsafe fn initcalendar_name_string(&self) {
        // DCHECK(!name##_);
        self.m().calendar_name_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().calendar_name_string(),
        ));
    }

    pub unsafe fn initcalendar_string(&self) {
        // DCHECK(!name##_);
        self.m().calendar_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().calendar_string(),
        ));
    }

    pub unsafe fn initcalendars_string(&self) {
        // DCHECK(!name##_);
        self.m().calendars_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().calendars_string(),
        ));
    }

    pub unsafe fn initcall_site_info_symbol(&self) {
        // DCHECK(!name##_);
        self.m().call_site_info_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().call_site_info_symbol(),
        ));
    }

    pub unsafe fn initcallee_string(&self) {
        // DCHECK(!name##_);
        self.m().callee_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().callee_string(),
        ));
    }

    pub unsafe fn initcaller_string(&self) {
        // DCHECK(!name##_);
        self.m().caller_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().caller_string(),
        ));
    }

    pub unsafe fn initcardinal_string(&self) {
        // DCHECK(!name##_);
        self.m().cardinal_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().cardinal_string(),
        ));
    }

    pub unsafe fn initcaret_string(&self) {
        // DCHECK(!name##_);
        self.m().caret_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().caret_string(),
        ));
    }

    pub unsafe fn initcase_first_string(&self) {
        // DCHECK(!name##_);
        self.m().case_first_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().case_first_string(),
        ));
    }

    pub unsafe fn initcause_string(&self) {
        // DCHECK(!name##_);
        self.m().cause_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().cause_string(),
        ));
    }

    pub unsafe fn initceil_string(&self) {
        // DCHECK(!name##_);
        self.m().ceil_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ceil_string(),
        ));
    }

    pub unsafe fn initcharacter_string(&self) {
        // DCHECK(!name##_);
        self.m().character_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().character_string(),
        ));
    }

    pub unsafe fn initclass_fields_symbol(&self) {
        // DCHECK(!name##_);
        self.m().class_fields_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().class_fields_symbol(),
        ));
    }

    pub unsafe fn initclass_positions_symbol(&self) {
        // DCHECK(!name##_);
        self.m().class_positions_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().class_positions_symbol(),
        ));
    }

    pub unsafe fn initclose_brace_string(&self) {
        // DCHECK(!name##_);
        self.m().close_brace_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().close_brace_string(),
        ));
    }

    pub unsafe fn initclose_bracket_string(&self) {
        // DCHECK(!name##_);
        self.m().close_bracket_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().close_bracket_string(),
        ));
    }

    pub unsafe fn initclose_parenthesis_string(&self) {
        // DCHECK(!name##_);
        self.m().close_parenthesis_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().close_parenthesis_string()),
        );
    }

    pub unsafe fn initcode_string(&self) {
        // DCHECK(!name##_);
        self.m().code_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().code_string(),
        ));
    }

    pub unsafe fn initcollation_string(&self) {
        // DCHECK(!name##_);
        self.m().collation_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().collation_string(),
        ));
    }

    pub unsafe fn initcollations_string(&self) {
        // DCHECK(!name##_);
        self.m().collations_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().collations_string(),
        ));
    }

    pub unsafe fn initcolon_string(&self) {
        // DCHECK(!name##_);
        self.m().colon_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().colon_string(),
        ));
    }

    pub unsafe fn initcolumn_string(&self) {
        // DCHECK(!name##_);
        self.m().column_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().column_string(),
        ));
    }

    pub unsafe fn initcomma_string(&self) {
        // DCHECK(!name##_);
        self.m().comma_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().comma_string(),
        ));
    }

    pub unsafe fn initcompact_display_string(&self) {
        // DCHECK(!name##_);
        self.m().compact_display_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().compact_display_string()),
        );
    }

    pub unsafe fn initcompact_string(&self) {
        // DCHECK(!name##_);
        self.m().compact_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().compact_string(),
        ));
    }

    pub unsafe fn initcompare_string(&self) {
        // DCHECK(!name##_);
        self.m().compare_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().compare_string(),
        ));
    }

    pub unsafe fn initcomputed_string(&self) {
        // DCHECK(!name##_);
        self.m().computed_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().computed_string(),
        ));
    }

    pub unsafe fn initconfigurable_string(&self) {
        // DCHECK(!name##_);
        self.m().configurable_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().configurable_string(),
        ));
    }

    pub unsafe fn initconjunction_string(&self) {
        // DCHECK(!name##_);
        self.m().conjunction_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().conjunction_string(),
        ));
    }

    pub unsafe fn initconsole_string(&self) {
        // DCHECK(!name##_);
        self.m().console_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().console_string(),
        ));
    }

    pub unsafe fn initconstrain_string(&self) {
        // DCHECK(!name##_);
        self.m().constrain_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().constrain_string(),
        ));
    }

    pub unsafe fn initconstruct_string(&self) {
        // DCHECK(!name##_);
        self.m().construct_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().construct_string(),
        ));
    }

    pub unsafe fn initconstructor_string(&self) {
        // DCHECK(!name##_);
        self.m().constructor_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().constructor_string(),
        ));
    }

    pub unsafe fn initcurrency_display_string(&self) {
        // DCHECK(!name##_);
        self.m().currency_display_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().currency_display_string()),
        );
    }

    pub unsafe fn initcurrency_sign_string(&self) {
        // DCHECK(!name##_);
        self.m().currency_sign_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().currency_sign_string(),
        ));
    }

    pub unsafe fn initcurrency_string(&self) {
        // DCHECK(!name##_);
        self.m().currency_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().currency_string(),
        ));
    }

    pub unsafe fn initcurrent_string(&self) {
        // DCHECK(!name##_);
        self.m().current_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().current_string(),
        ));
    }

    pub unsafe fn initd_string(&self) {
        // DCHECK(!name##_);
        self.m().d_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().d_string_2(),
        ));
    }

    pub unsafe fn initdate_add_string(&self) {
        // DCHECK(!name##_);
        self.m().date_add_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().date_add_string(),
        ));
    }

    pub unsafe fn initdate_from_fields_string(&self) {
        // DCHECK(!name##_);
        self.m().date_from_fields_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().date_from_fields_string()),
        );
    }

    pub unsafe fn initdate_style_string(&self) {
        // DCHECK(!name##_);
        self.m().date_style_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().date_style_string(),
        ));
    }

    pub unsafe fn initdate_time_field_string(&self) {
        // DCHECK(!name##_);
        self.m().date_time_field_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().date_time_field_string()),
        );
    }

    pub unsafe fn initdate_until_string(&self) {
        // DCHECK(!name##_);
        self.m().date_until_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().date_until_string(),
        ));
    }

    pub unsafe fn initdate_to_string(&self) {
        // DCHECK(!name##_);
        self.m().date_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().date_to_string(),
        ));
    }

    pub unsafe fn initday_of_week_string(&self) {
        // DCHECK(!name##_);
        self.m().day_of_week_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().day_of_week_string(),
        ));
    }

    pub unsafe fn initday_of_year_string(&self) {
        // DCHECK(!name##_);
        self.m().day_of_year_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().day_of_year_string(),
        ));
    }

    pub unsafe fn initday_period_string(&self) {
        // DCHECK(!name##_);
        self.m().day_period_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().day_period_string(),
        ));
    }

    pub unsafe fn initday_string(&self) {
        // DCHECK(!name##_);
        self.m().day_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().day_string(),
        ));
    }

    pub unsafe fn initdays_display_string(&self) {
        // DCHECK(!name##_);
        self.m().days_display_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().days_display_string(),
        ));
    }

    pub unsafe fn initdays_in_month_string(&self) {
        // DCHECK(!name##_);
        self.m().days_in_month_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().days_in_month_string(),
        ));
    }

    pub unsafe fn initdays_in_week_string(&self) {
        // DCHECK(!name##_);
        self.m().days_in_week_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().days_in_week_string(),
        ));
    }

    pub unsafe fn initdays_in_year_string(&self) {
        // DCHECK(!name##_);
        self.m().days_in_year_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().days_in_year_string(),
        ));
    }

    pub unsafe fn initdays_string(&self) {
        // DCHECK(!name##_);
        self.m().days_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().days_string(),
        ));
    }

    pub unsafe fn initdecimal_string(&self) {
        // DCHECK(!name##_);
        self.m().decimal_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().decimal_string(),
        ));
    }

    pub unsafe fn initdefault_string(&self) {
        // DCHECK(!name##_);
        self.m().default_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().default_string(),
        ));
    }

    pub unsafe fn initdefer_string(&self) {
        // DCHECK(!name##_);
        self.m().defer_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().defer_string(),
        ));
    }

    pub unsafe fn initdefine_property_string(&self) {
        // DCHECK(!name##_);
        self.m().define_property_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().define_property_string()),
        );
    }

    pub unsafe fn initdelete_property_string(&self) {
        // DCHECK(!name##_);
        self.m().delete_property_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().delete_property_string()),
        );
    }

    pub unsafe fn initdetached_string(&self) {
        // DCHECK(!name##_);
        self.m().detached_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().detached_string(),
        ));
    }

    pub unsafe fn initdetached_symbol(&self) {
        // DCHECK(!name##_);
        self.m().detached_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().detached_symbol(),
        ));
    }

    pub unsafe fn initdialect_string(&self) {
        // DCHECK(!name##_);
        self.m().dialect_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().dialect_string(),
        ));
    }

    pub unsafe fn initdigital_string(&self) {
        // DCHECK(!name##_);
        self.m().digital_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().digital_string(),
        ));
    }

    pub unsafe fn initdirection_string(&self) {
        // DCHECK(!name##_);
        self.m().direction_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().direction_string(),
        ));
    }

    pub unsafe fn initdisambiguation_string(&self) {
        // DCHECK(!name##_);
        self.m().disambiguation_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().disambiguation_string()),
        );
    }

    pub unsafe fn initdisjunction_string(&self) {
        // DCHECK(!name##_);
        self.m().disjunction_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().disjunction_string(),
        ));
    }

    pub unsafe fn initdispose_symbol(&self) {
        // DCHECK(!name##_);
        self.m().dispose_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().dispose_symbol(),
        ));
    }

    pub unsafe fn initdisposed_string(&self) {
        // DCHECK(!name##_);
        self.m().disposed_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().disposed_string(),
        ));
    }

    pub unsafe fn initdollar_string(&self) {
        // DCHECK(!name##_);
        self.m().dollar_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().dollar_string(),
        ));
    }

    pub unsafe fn initdone_string(&self) {
        // DCHECK(!name##_);
        self.m().done_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().done_string(),
        ));
    }

    pub unsafe fn initdot_all_string(&self) {
        // DCHECK(!name##_);
        self.m().dot_all_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().dot_all_string(),
        ));
    }

    pub unsafe fn initdot_brand_string(&self) {
        // DCHECK(!name##_);
        self.m().dot_brand_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().dot_brand_string(),
        ));
    }

    pub unsafe fn initdot_catch_string(&self) {
        // DCHECK(!name##_);
        self.m().dot_catch_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().dot_catch_string(),
        ));
    }

    pub unsafe fn initdot_default_string(&self) {
        // DCHECK(!name##_);
        self.m().dot_default_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().dot_default_string(),
        ));
    }

    pub unsafe fn initdot_for_string(&self) {
        // DCHECK(!name##_);
        self.m().dot_for_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().dot_for_string(),
        ));
    }

    pub unsafe fn initdot_generator_object_string(&self) {
        // DCHECK(!name##_);
        self.m().dot_generator_object_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().dot_generator_object_string()),
        );
    }

    pub unsafe fn initdot_home_object_string(&self) {
        // DCHECK(!name##_);
        self.m().dot_home_object_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().dot_home_object_string()),
        );
    }

    pub unsafe fn initdot_new_target_string(&self) {
        // DCHECK(!name##_);
        self.m().dot_new_target_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().dot_new_target_string()),
        );
    }

    pub unsafe fn initdot_repl_result_string(&self) {
        // DCHECK(!name##_);
        self.m().dot_repl_result_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().dot_repl_result_string()),
        );
    }

    pub unsafe fn initdot_result_string(&self) {
        // DCHECK(!name##_);
        self.m().dot_result_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().dot_result_string(),
        ));
    }

    pub unsafe fn initdot_static_home_object_string(&self) {
        // DCHECK(!name##_);
        self.m().dot_static_home_object_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().dot_static_home_object_string()),
        );
    }

    pub unsafe fn initdot_string(&self) {
        // DCHECK(!name##_);
        self.m().dot_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().dot_string(),
        ));
    }

    pub unsafe fn initdot_switch_tag_string(&self) {
        // DCHECK(!name##_);
        self.m().dot_switch_tag_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().dot_switch_tag_string()),
        );
    }

    pub unsafe fn initdot_this_function_string(&self) {
        // DCHECK(!name##_);
        self.m().dot_this_function_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().dot_this_function_string()),
        );
    }

    pub unsafe fn initdouble_quotes_string(&self) {
        // DCHECK(!name##_);
        self.m().double_quotes_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().double_quotes_string(),
        ));
    }

    pub unsafe fn inite_string(&self) {
        // DCHECK(!name##_);
        self.m().e_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().e_string_2(),
        ));
    }

    pub unsafe fn initeight_string(&self) {
        // DCHECK(!name##_);
        self.m().eight_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().eight_string(),
        ));
    }

    pub unsafe fn initelement_string(&self) {
        // DCHECK(!name##_);
        self.m().element_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().element_string(),
        ));
    }

    pub unsafe fn initelements_transition_symbol(&self) {
        // DCHECK(!name##_);
        self.m().elements_transition_symbol = OptionalSymbolRef::from_ref_symbol_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().elements_transition_symbol()),
        );
    }

    pub unsafe fn initempty_string(&self) {
        // DCHECK(!name##_);
        self.m().empty_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().empty_string(),
        ));
    }

    pub unsafe fn initend_range_string(&self) {
        // DCHECK(!name##_);
        self.m().end_range_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().end_range_string(),
        ));
    }

    pub unsafe fn initengineering_string(&self) {
        // DCHECK(!name##_);
        self.m().engineering_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().engineering_string(),
        ));
    }

    pub unsafe fn initenumerable_string(&self) {
        // DCHECK(!name##_);
        self.m().enumerable_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().enumerable_string(),
        ));
    }

    pub unsafe fn initepoch_milliseconds_string(&self) {
        // DCHECK(!name##_);
        self.m().epoch_milliseconds_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().epoch_milliseconds_string()),
        );
    }

    pub unsafe fn initepoch_nanoseconds_string(&self) {
        // DCHECK(!name##_);
        self.m().epoch_nanoseconds_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().epoch_nanoseconds_string()),
        );
    }

    pub unsafe fn initequals_string(&self) {
        // DCHECK(!name##_);
        self.m().equals_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().equals_string(),
        ));
    }

    pub unsafe fn initera_year_string(&self) {
        // DCHECK(!name##_);
        self.m().era_year_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().era_year_string(),
        ));
    }

    pub unsafe fn initera_string(&self) {
        // DCHECK(!name##_);
        self.m().era_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().era_string(),
        ));
    }

    pub unsafe fn initerror_end_pos_symbol(&self) {
        // DCHECK(!name##_);
        self.m().error_end_pos_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().error_end_pos_symbol(),
        ));
    }

    pub unsafe fn initerror_message_symbol(&self) {
        // DCHECK(!name##_);
        self.m().error_message_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().error_message_symbol(),
        ));
    }

    pub unsafe fn initerror_script_symbol(&self) {
        // DCHECK(!name##_);
        self.m().error_script_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().error_script_symbol(),
        ));
    }

    pub unsafe fn initerror_stack_symbol(&self) {
        // DCHECK(!name##_);
        self.m().error_stack_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().error_stack_symbol(),
        ));
    }

    pub unsafe fn initerror_start_pos_symbol(&self) {
        // DCHECK(!name##_);
        self.m().error_start_pos_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().error_start_pos_symbol(),
        ));
    }

    pub unsafe fn initerror_string(&self) {
        // DCHECK(!name##_);
        self.m().error_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().error_string_2(),
        ));
    }

    pub unsafe fn initerror_to_string(&self) {
        // DCHECK(!name##_);
        self.m().error_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().error_to_string(),
        ));
    }

    pub unsafe fn initerrors_string(&self) {
        // DCHECK(!name##_);
        self.m().errors_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().errors_string(),
        ));
    }

    pub unsafe fn initeval_string(&self) {
        // DCHECK(!name##_);
        self.m().eval_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().eval_string(),
        ));
    }

    pub unsafe fn initexcept_zero_string(&self) {
        // DCHECK(!name##_);
        self.m().except_zero_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().except_zero_string(),
        ));
    }

    pub unsafe fn initexception_string(&self) {
        // DCHECK(!name##_);
        self.m().exception_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().exception_string(),
        ));
    }

    pub unsafe fn initexclamation_mark_string(&self) {
        // DCHECK(!name##_);
        self.m().exclamation_mark_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().exclamation_mark_string()),
        );
    }

    pub unsafe fn initexec_string(&self) {
        // DCHECK(!name##_);
        self.m().exec_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().exec_string(),
        ));
    }

    pub unsafe fn initexpand_string(&self) {
        // DCHECK(!name##_);
        self.m().expand_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().expand_string(),
        ));
    }

    pub unsafe fn initexponent_integer_string(&self) {
        // DCHECK(!name##_);
        self.m().exponent_integer_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().exponent_integer_string()),
        );
    }

    pub unsafe fn initexponent_minus_sign_string(&self) {
        // DCHECK(!name##_);
        self.m().exponent_minus_sign_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().exponent_minus_sign_string()),
        );
    }

    pub unsafe fn initexponent_separator_string(&self) {
        // DCHECK(!name##_);
        self.m().exponent_separator_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().exponent_separator_string()),
        );
    }

    pub unsafe fn initf_string(&self) {
        // DCHECK(!name##_);
        self.m().f_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().f_string_2(),
        ));
    }

    pub unsafe fn initfallback_string(&self) {
        // DCHECK(!name##_);
        self.m().fallback_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().fallback_string(),
        ));
    }

    pub unsafe fn initfalse_string(&self) {
        // DCHECK(!name##_);
        self.m().false_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().false_string(),
        ));
    }

    pub unsafe fn initfields_string(&self) {
        // DCHECK(!name##_);
        self.m().fields_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().fields_string(),
        ));
    }

    pub unsafe fn initfirst_day_of_week_string(&self) {
        // DCHECK(!name##_);
        self.m().first_day_of_week_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().first_day_of_week_string()),
        );
    }

    pub unsafe fn initfirst_day_string(&self) {
        // DCHECK(!name##_);
        self.m().first_day_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().first_day_string(),
        ));
    }

    pub unsafe fn initfirst_string(&self) {
        // DCHECK(!name##_);
        self.m().first_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().first_string(),
        ));
    }

    pub unsafe fn initfive_string(&self) {
        // DCHECK(!name##_);
        self.m().five_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().five_string(),
        ));
    }

    pub unsafe fn initflags_string(&self) {
        // DCHECK(!name##_);
        self.m().flags_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().flags_string(),
        ));
    }

    pub unsafe fn initfloor_string(&self) {
        // DCHECK(!name##_);
        self.m().floor_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().floor_string(),
        ));
    }

    pub unsafe fn initformat_matcher_string(&self) {
        // DCHECK(!name##_);
        self.m().format_matcher_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().format_matcher_string()),
        );
    }

    pub unsafe fn initformat_string(&self) {
        // DCHECK(!name##_);
        self.m().format_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().format_string(),
        ));
    }

    pub unsafe fn initfour_string(&self) {
        // DCHECK(!name##_);
        self.m().four_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().four_string(),
        ));
    }

    pub unsafe fn initfraction_string(&self) {
        // DCHECK(!name##_);
        self.m().fraction_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().fraction_string(),
        ));
    }

    pub unsafe fn initfractional_digits_string(&self) {
        // DCHECK(!name##_);
        self.m().fractional_digits_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().fractional_digits_string()),
        );
    }

    pub unsafe fn initfractional_second_digits_string(&self) {
        // DCHECK(!name##_);
        self.m().fractional_second_digits_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().fractional_second_digits_string()),
        );
    }

    pub unsafe fn initfractional_second_string(&self) {
        // DCHECK(!name##_);
        self.m().fractional_second_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().fractional_second_string()),
        );
    }

    pub unsafe fn initfrom_string(&self) {
        // DCHECK(!name##_);
        self.m().from_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().from_string(),
        ));
    }

    pub unsafe fn initfrozen_symbol(&self) {
        // DCHECK(!name##_);
        self.m().frozen_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().frozen_symbol(),
        ));
    }

    pub unsafe fn initfull_string(&self) {
        // DCHECK(!name##_);
        self.m().full_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().full_string(),
        ));
    }

    pub unsafe fn initfunction_native_code_string(&self) {
        // DCHECK(!name##_);
        self.m().function_native_code_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().function_native_code_string()),
        );
    }

    pub unsafe fn initfunction_string(&self) {
        // DCHECK(!name##_);
        self.m().function_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().function_string_2(),
        ));
    }

    pub unsafe fn initfunction_to_string(&self) {
        // DCHECK(!name##_);
        self.m().function_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().function_to_string(),
        ));
    }

    pub unsafe fn initg_string(&self) {
        // DCHECK(!name##_);
        self.m().g_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().g_string_2(),
        ));
    }

    pub unsafe fn initget_offset_nanoseconds_for_string(&self) {
        // DCHECK(!name##_);
        self.m().get_offset_nanoseconds_for_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().get_offset_nanoseconds_for_string()),
        );
    }

    pub unsafe fn initget_own_property_descriptor_string(&self) {
        // DCHECK(!name##_);
        self.m().get_own_property_descriptor_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().get_own_property_descriptor_string(),
            ));
    }

    pub unsafe fn initget_possible_instants_for_string(&self) {
        // DCHECK(!name##_);
        self.m().get_possible_instants_for_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().get_possible_instants_for_string()),
        );
    }

    pub unsafe fn initget_prototype_of_string(&self) {
        // DCHECK(!name##_);
        self.m().get_prototype_of_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().get_prototype_of_string()),
        );
    }

    pub unsafe fn initget_time_zone_transition_string(&self) {
        // DCHECK(!name##_);
        self.m().get_time_zone_transition_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().get_time_zone_transition_string()),
        );
    }

    pub unsafe fn initget_space_string(&self) {
        // DCHECK(!name##_);
        self.m().get_space_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().get_space_string(),
        ));
    }

    pub unsafe fn initget_string(&self) {
        // DCHECK(!name##_);
        self.m().get_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().get_string(),
        ));
    }

    pub unsafe fn initglobal_this_string(&self) {
        // DCHECK(!name##_);
        self.m().global_this_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().global_this_string(),
        ));
    }

    pub unsafe fn initglobal_string(&self) {
        // DCHECK(!name##_);
        self.m().global_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().global_string(),
        ));
    }

    pub unsafe fn initgranularity_string(&self) {
        // DCHECK(!name##_);
        self.m().granularity_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().granularity_string(),
        ));
    }

    pub unsafe fn initgrapheme_string(&self) {
        // DCHECK(!name##_);
        self.m().grapheme_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().grapheme_string(),
        ));
    }

    pub unsafe fn initgreater_than_string(&self) {
        // DCHECK(!name##_);
        self.m().greater_than_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().greater_than_string(),
        ));
    }

    pub unsafe fn initgroup_string(&self) {
        // DCHECK(!name##_);
        self.m().group_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().group_string(),
        ));
    }

    pub unsafe fn initgroups_string(&self) {
        // DCHECK(!name##_);
        self.m().groups_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().groups_string(),
        ));
    }

    pub unsafe fn initgrowable_string(&self) {
        // DCHECK(!name##_);
        self.m().growable_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().growable_string(),
        ));
    }

    pub unsafe fn inith11_string(&self) {
        // DCHECK(!name##_);
        self.m().h11_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().h11_string(),
        ));
    }

    pub unsafe fn inith12_string(&self) {
        // DCHECK(!name##_);
        self.m().h12_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().h12_string(),
        ));
    }

    pub unsafe fn inith23_string(&self) {
        // DCHECK(!name##_);
        self.m().h23_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().h23_string(),
        ));
    }

    pub unsafe fn inith24_string(&self) {
        // DCHECK(!name##_);
        self.m().h24_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().h24_string(),
        ));
    }

    pub unsafe fn inith_string(&self) {
        // DCHECK(!name##_);
        self.m().h_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().h_string_2(),
        ));
    }

    pub unsafe fn inithalf_ceil_string(&self) {
        // DCHECK(!name##_);
        self.m().half_ceil_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().half_ceil_string(),
        ));
    }

    pub unsafe fn inithalf_even_string(&self) {
        // DCHECK(!name##_);
        self.m().half_even_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().half_even_string(),
        ));
    }

    pub unsafe fn inithalf_expand_string(&self) {
        // DCHECK(!name##_);
        self.m().half_expand_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().half_expand_string(),
        ));
    }

    pub unsafe fn inithalf_floor_string(&self) {
        // DCHECK(!name##_);
        self.m().half_floor_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().half_floor_string(),
        ));
    }

    pub unsafe fn inithalf_trunc_string(&self) {
        // DCHECK(!name##_);
        self.m().half_trunc_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().half_trunc_string(),
        ));
    }

    pub unsafe fn inithas_indices_string(&self) {
        // DCHECK(!name##_);
        self.m().has_indices_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().has_indices_string(),
        ));
    }

    pub unsafe fn inithas_instance_symbol(&self) {
        // DCHECK(!name##_);
        self.m().has_instance_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().has_instance_symbol(),
        ));
    }

    pub unsafe fn inithas_string(&self) {
        // DCHECK(!name##_);
        self.m().has_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().has_string(),
        ));
    }

    pub unsafe fn inithash_string(&self) {
        // DCHECK(!name##_);
        self.m().hash_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().hash_string(),
        ));
    }

    pub unsafe fn inithour12_string(&self) {
        // DCHECK(!name##_);
        self.m().hour12_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().hour12_string(),
        ));
    }

    pub unsafe fn inithour_cycle_string(&self) {
        // DCHECK(!name##_);
        self.m().hour_cycle_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().hour_cycle_string(),
        ));
    }

    pub unsafe fn inithour_cycles_string(&self) {
        // DCHECK(!name##_);
        self.m().hour_cycles_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().hour_cycles_string(),
        ));
    }

    pub unsafe fn inithour_string(&self) {
        // DCHECK(!name##_);
        self.m().hour_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().hour_string(),
        ));
    }

    pub unsafe fn inithours_display_string(&self) {
        // DCHECK(!name##_);
        self.m().hours_display_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().hours_display_string(),
        ));
    }

    pub unsafe fn inithours_in_day_string(&self) {
        // DCHECK(!name##_);
        self.m().hours_in_day_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().hours_in_day_string(),
        ));
    }

    pub unsafe fn inithours_string(&self) {
        // DCHECK(!name##_);
        self.m().hours_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().hours_string(),
        ));
    }

    pub unsafe fn initi_string(&self) {
        // DCHECK(!name##_);
        self.m().i_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().i_string_2(),
        ));
    }

    pub unsafe fn initid_string(&self) {
        // DCHECK(!name##_);
        self.m().id_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().id_string(),
        ));
    }

    pub unsafe fn initideo_string(&self) {
        // DCHECK(!name##_);
        self.m().ideo_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ideo_string(),
        ));
    }

    pub unsafe fn initignore_case_string(&self) {
        // DCHECK(!name##_);
        self.m().ignore_case_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ignore_case_string(),
        ));
    }

    pub unsafe fn initignore_punctuation_string(&self) {
        // DCHECK(!name##_);
        self.m().ignore_punctuation_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().ignore_punctuation_string()),
        );
    }

    pub unsafe fn initillegal_access_string(&self) {
        // DCHECK(!name##_);
        self.m().illegal_access_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().illegal_access_string()),
        );
    }

    pub unsafe fn initillegal_argument_string(&self) {
        // DCHECK(!name##_);
        self.m().illegal_argument_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().illegal_argument_string()),
        );
    }

    pub unsafe fn initimmutable_string(&self) {
        // DCHECK(!name##_);
        self.m().immutable_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().immutable_string(),
        ));
    }

    pub unsafe fn initin_leap_year_string(&self) {
        // DCHECK(!name##_);
        self.m().in_leap_year_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().in_leap_year_string(),
        ));
    }

    pub unsafe fn initindex_string(&self) {
        // DCHECK(!name##_);
        self.m().index_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().index_string(),
        ));
    }

    pub unsafe fn initindices_string(&self) {
        // DCHECK(!name##_);
        self.m().indices_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().indices_string(),
        ));
    }

    pub unsafe fn initinfinity_string(&self) {
        // DCHECK(!name##_);
        self.m().infinity_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().infinity_string_2(),
        ));
    }

    pub unsafe fn initinput_string(&self) {
        // DCHECK(!name##_);
        self.m().input_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().input_string(),
        ));
    }

    pub unsafe fn initinstance_members_initializer_string(&self) {
        // DCHECK(!name##_);
        self.m().instance_members_initializer_string =
            OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().instance_members_initializer_string(),
            ));
    }

    pub unsafe fn initinteger_string(&self) {
        // DCHECK(!name##_);
        self.m().integer_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().integer_string(),
        ));
    }

    pub unsafe fn initinterpreter_trampoline_symbol(&self) {
        // DCHECK(!name##_);
        self.m().interpreter_trampoline_symbol = OptionalSymbolRef::from_ref_symbol_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().interpreter_trampoline_symbol()),
        );
    }

    pub unsafe fn initintl_fallback_symbol(&self) {
        // DCHECK(!name##_);
        self.m().intl_fallback_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().intl_fallback_symbol(),
        ));
    }

    pub unsafe fn initis_extensible_string(&self) {
        // DCHECK(!name##_);
        self.m().is_extensible_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().is_extensible_string(),
        ));
    }

    pub unsafe fn initis_word_like_string(&self) {
        // DCHECK(!name##_);
        self.m().is_word_like_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().is_word_like_string(),
        ));
    }

    pub unsafe fn initis_concat_spreadable_symbol(&self) {
        // DCHECK(!name##_);
        self.m().is_concat_spreadable_symbol = OptionalSymbolRef::from_ref_symbol_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().is_concat_spreadable_symbol()),
        );
    }

    pub unsafe fn initiso8601_string(&self) {
        // DCHECK(!name##_);
        self.m().iso8601_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().iso8601_string(),
        ));
    }

    pub unsafe fn initiso_day_string(&self) {
        // DCHECK(!name##_);
        self.m().iso_day_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().iso_day_string(),
        ));
    }

    pub unsafe fn initiso_hour_string(&self) {
        // DCHECK(!name##_);
        self.m().iso_hour_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().iso_hour_string(),
        ));
    }

    pub unsafe fn initiso_microsecond_string(&self) {
        // DCHECK(!name##_);
        self.m().iso_microsecond_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().iso_microsecond_string()),
        );
    }

    pub unsafe fn initiso_millisecond_string(&self) {
        // DCHECK(!name##_);
        self.m().iso_millisecond_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().iso_millisecond_string()),
        );
    }

    pub unsafe fn initiso_minute_string(&self) {
        // DCHECK(!name##_);
        self.m().iso_minute_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().iso_minute_string(),
        ));
    }

    pub unsafe fn initiso_month_string(&self) {
        // DCHECK(!name##_);
        self.m().iso_month_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().iso_month_string(),
        ));
    }

    pub unsafe fn initiso_nanosecond_string(&self) {
        // DCHECK(!name##_);
        self.m().iso_nanosecond_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().iso_nanosecond_string()),
        );
    }

    pub unsafe fn initiso_second_string(&self) {
        // DCHECK(!name##_);
        self.m().iso_second_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().iso_second_string(),
        ));
    }

    pub unsafe fn initiso_year_string(&self) {
        // DCHECK(!name##_);
        self.m().iso_year_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().iso_year_string(),
        ));
    }

    pub unsafe fn inititerator_symbol(&self) {
        // DCHECK(!name##_);
        self.m().iterator_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().iterator_symbol(),
        ));
    }

    pub unsafe fn initj_string(&self) {
        // DCHECK(!name##_);
        self.m().j_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().j_string_2(),
        ));
    }

    pub unsafe fn initjs_memory_estimate_string(&self) {
        // DCHECK(!name##_);
        self.m().js_memory_estimate_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().js_memory_estimate_string()),
        );
    }

    pub unsafe fn initjs_memory_range_string(&self) {
        // DCHECK(!name##_);
        self.m().js_memory_range_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().js_memory_range_string()),
        );
    }

    pub unsafe fn initk_string(&self) {
        // DCHECK(!name##_);
        self.m().k_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().k_string_2(),
        ));
    }

    pub unsafe fn initkana_string(&self) {
        // DCHECK(!name##_);
        self.m().kana_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().kana_string(),
        ));
    }

    pub unsafe fn initkeys_string(&self) {
        // DCHECK(!name##_);
        self.m().keys_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().keys_string(),
        ));
    }

    pub unsafe fn initl_string(&self) {
        // DCHECK(!name##_);
        self.m().l_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().l_string_2(),
        ));
    }

    pub unsafe fn initlanguage_display_string(&self) {
        // DCHECK(!name##_);
        self.m().language_display_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().language_display_string()),
        );
    }

    pub unsafe fn initlanguage_string(&self) {
        // DCHECK(!name##_);
        self.m().language_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().language_string(),
        ));
    }

    pub unsafe fn initlargest_unit_string(&self) {
        // DCHECK(!name##_);
        self.m().largest_unit_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().largest_unit_string(),
        ));
    }

    pub unsafe fn initlast_index_string(&self) {
        // DCHECK(!name##_);
        self.m().last_index_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().last_index_string(),
        ));
    }

    pub unsafe fn initlast_chunk_handling_string(&self) {
        // DCHECK(!name##_);
        self.m().last_chunk_handling_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().last_chunk_handling_string()),
        );
    }

    pub unsafe fn initlatin1_80_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_80_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_80_string(),
        ));
    }

    pub unsafe fn initlatin1_81_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_81_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_81_string(),
        ));
    }

    pub unsafe fn initlatin1_82_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_82_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_82_string(),
        ));
    }

    pub unsafe fn initlatin1_83_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_83_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_83_string(),
        ));
    }

    pub unsafe fn initlatin1_84_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_84_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_84_string(),
        ));
    }

    pub unsafe fn initlatin1_85_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_85_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_85_string(),
        ));
    }

    pub unsafe fn initlatin1_86_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_86_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_86_string(),
        ));
    }

    pub unsafe fn initlatin1_87_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_87_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_87_string(),
        ));
    }

    pub unsafe fn initlatin1_88_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_88_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_88_string(),
        ));
    }

    pub unsafe fn initlatin1_89_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_89_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_89_string(),
        ));
    }

    pub unsafe fn initlatin1_8a_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_8a_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_8a_string(),
        ));
    }

    pub unsafe fn initlatin1_8b_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_8b_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_8b_string(),
        ));
    }

    pub unsafe fn initlatin1_8c_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_8c_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_8c_string(),
        ));
    }

    pub unsafe fn initlatin1_8d_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_8d_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_8d_string(),
        ));
    }

    pub unsafe fn initlatin1_8e_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_8e_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_8e_string(),
        ));
    }

    pub unsafe fn initlatin1_8f_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_8f_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_8f_string(),
        ));
    }

    pub unsafe fn initlatin1_90_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_90_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_90_string(),
        ));
    }

    pub unsafe fn initlatin1_91_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_91_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_91_string(),
        ));
    }

    pub unsafe fn initlatin1_92_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_92_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_92_string(),
        ));
    }

    pub unsafe fn initlatin1_93_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_93_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_93_string(),
        ));
    }

    pub unsafe fn initlatin1_94_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_94_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_94_string(),
        ));
    }

    pub unsafe fn initlatin1_95_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_95_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_95_string(),
        ));
    }

    pub unsafe fn initlatin1_96_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_96_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_96_string(),
        ));
    }

    pub unsafe fn initlatin1_97_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_97_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_97_string(),
        ));
    }

    pub unsafe fn initlatin1_98_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_98_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_98_string(),
        ));
    }

    pub unsafe fn initlatin1_99_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_99_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_99_string(),
        ));
    }

    pub unsafe fn initlatin1_9a_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_9a_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_9a_string(),
        ));
    }

    pub unsafe fn initlatin1_9b_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_9b_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_9b_string(),
        ));
    }

    pub unsafe fn initlatin1_9c_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_9c_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_9c_string(),
        ));
    }

    pub unsafe fn initlatin1_9d_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_9d_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_9d_string(),
        ));
    }

    pub unsafe fn initlatin1_9e_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_9e_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_9e_string(),
        ));
    }

    pub unsafe fn initlatin1_9f_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_9f_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_9f_string(),
        ));
    }

    pub unsafe fn initlatin1_a0_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_a0_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_a0_string(),
        ));
    }

    pub unsafe fn initlatin1_a1_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_a1_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_a1_string(),
        ));
    }

    pub unsafe fn initlatin1_a2_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_a2_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_a2_string(),
        ));
    }

    pub unsafe fn initlatin1_a3_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_a3_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_a3_string(),
        ));
    }

    pub unsafe fn initlatin1_a4_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_a4_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_a4_string(),
        ));
    }

    pub unsafe fn initlatin1_a5_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_a5_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_a5_string(),
        ));
    }

    pub unsafe fn initlatin1_a6_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_a6_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_a6_string(),
        ));
    }

    pub unsafe fn initlatin1_a7_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_a7_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_a7_string(),
        ));
    }

    pub unsafe fn initlatin1_a8_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_a8_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_a8_string(),
        ));
    }

    pub unsafe fn initlatin1_a9_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_a9_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_a9_string(),
        ));
    }

    pub unsafe fn initlatin1_aa_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_aa_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_aa_string(),
        ));
    }

    pub unsafe fn initlatin1_ab_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_ab_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_ab_string(),
        ));
    }

    pub unsafe fn initlatin1_ac_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_ac_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_ac_string(),
        ));
    }

    pub unsafe fn initlatin1_ad_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_ad_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_ad_string(),
        ));
    }

    pub unsafe fn initlatin1_ae_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_ae_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_ae_string(),
        ));
    }

    pub unsafe fn initlatin1_af_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_af_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_af_string(),
        ));
    }

    pub unsafe fn initlatin1_b0_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_b0_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_b0_string(),
        ));
    }

    pub unsafe fn initlatin1_b1_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_b1_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_b1_string(),
        ));
    }

    pub unsafe fn initlatin1_b2_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_b2_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_b2_string(),
        ));
    }

    pub unsafe fn initlatin1_b3_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_b3_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_b3_string(),
        ));
    }

    pub unsafe fn initlatin1_b4_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_b4_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_b4_string(),
        ));
    }

    pub unsafe fn initlatin1_b5_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_b5_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_b5_string(),
        ));
    }

    pub unsafe fn initlatin1_b6_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_b6_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_b6_string(),
        ));
    }

    pub unsafe fn initlatin1_b7_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_b7_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_b7_string(),
        ));
    }

    pub unsafe fn initlatin1_b8_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_b8_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_b8_string(),
        ));
    }

    pub unsafe fn initlatin1_b9_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_b9_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_b9_string(),
        ));
    }

    pub unsafe fn initlatin1_ba_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_ba_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_ba_string(),
        ));
    }

    pub unsafe fn initlatin1_bb_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_bb_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_bb_string(),
        ));
    }

    pub unsafe fn initlatin1_bc_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_bc_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_bc_string(),
        ));
    }

    pub unsafe fn initlatin1_bd_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_bd_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_bd_string(),
        ));
    }

    pub unsafe fn initlatin1_be_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_be_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_be_string(),
        ));
    }

    pub unsafe fn initlatin1_bf_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_bf_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_bf_string(),
        ));
    }

    pub unsafe fn initlatin1_c0_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_c0_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_c0_string(),
        ));
    }

    pub unsafe fn initlatin1_c1_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_c1_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_c1_string(),
        ));
    }

    pub unsafe fn initlatin1_c2_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_c2_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_c2_string(),
        ));
    }

    pub unsafe fn initlatin1_c3_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_c3_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_c3_string(),
        ));
    }

    pub unsafe fn initlatin1_c4_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_c4_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_c4_string(),
        ));
    }

    pub unsafe fn initlatin1_c5_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_c5_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_c5_string(),
        ));
    }

    pub unsafe fn initlatin1_c6_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_c6_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_c6_string(),
        ));
    }

    pub unsafe fn initlatin1_c7_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_c7_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_c7_string(),
        ));
    }

    pub unsafe fn initlatin1_c8_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_c8_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_c8_string(),
        ));
    }

    pub unsafe fn initlatin1_c9_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_c9_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_c9_string(),
        ));
    }

    pub unsafe fn initlatin1_ca_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_ca_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_ca_string(),
        ));
    }

    pub unsafe fn initlatin1_cb_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_cb_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_cb_string(),
        ));
    }

    pub unsafe fn initlatin1_cc_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_cc_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_cc_string(),
        ));
    }

    pub unsafe fn initlatin1_cd_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_cd_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_cd_string(),
        ));
    }

    pub unsafe fn initlatin1_ce_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_ce_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_ce_string(),
        ));
    }

    pub unsafe fn initlatin1_cf_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_cf_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_cf_string(),
        ));
    }

    pub unsafe fn initlatin1_d0_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_d0_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_d0_string(),
        ));
    }

    pub unsafe fn initlatin1_d1_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_d1_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_d1_string(),
        ));
    }

    pub unsafe fn initlatin1_d2_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_d2_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_d2_string(),
        ));
    }

    pub unsafe fn initlatin1_d3_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_d3_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_d3_string(),
        ));
    }

    pub unsafe fn initlatin1_d4_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_d4_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_d4_string(),
        ));
    }

    pub unsafe fn initlatin1_d5_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_d5_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_d5_string(),
        ));
    }

    pub unsafe fn initlatin1_d6_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_d6_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_d6_string(),
        ));
    }

    pub unsafe fn initlatin1_d7_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_d7_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_d7_string(),
        ));
    }

    pub unsafe fn initlatin1_d8_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_d8_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_d8_string(),
        ));
    }

    pub unsafe fn initlatin1_d9_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_d9_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_d9_string(),
        ));
    }

    pub unsafe fn initlatin1_da_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_da_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_da_string(),
        ));
    }

    pub unsafe fn initlatin1_db_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_db_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_db_string(),
        ));
    }

    pub unsafe fn initlatin1_dc_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_dc_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_dc_string(),
        ));
    }

    pub unsafe fn initlatin1_dd_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_dd_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_dd_string(),
        ));
    }

    pub unsafe fn initlatin1_de_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_de_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_de_string(),
        ));
    }

    pub unsafe fn initlatin1_df_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_df_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_df_string(),
        ));
    }

    pub unsafe fn initlatin1_e0_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_e0_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_e0_string(),
        ));
    }

    pub unsafe fn initlatin1_e1_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_e1_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_e1_string(),
        ));
    }

    pub unsafe fn initlatin1_e2_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_e2_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_e2_string(),
        ));
    }

    pub unsafe fn initlatin1_e3_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_e3_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_e3_string(),
        ));
    }

    pub unsafe fn initlatin1_e4_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_e4_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_e4_string(),
        ));
    }

    pub unsafe fn initlatin1_e5_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_e5_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_e5_string(),
        ));
    }

    pub unsafe fn initlatin1_e6_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_e6_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_e6_string(),
        ));
    }

    pub unsafe fn initlatin1_e7_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_e7_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_e7_string(),
        ));
    }

    pub unsafe fn initlatin1_e8_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_e8_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_e8_string(),
        ));
    }

    pub unsafe fn initlatin1_e9_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_e9_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_e9_string(),
        ));
    }

    pub unsafe fn initlatin1_ea_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_ea_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_ea_string(),
        ));
    }

    pub unsafe fn initlatin1_eb_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_eb_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_eb_string(),
        ));
    }

    pub unsafe fn initlatin1_ec_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_ec_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_ec_string(),
        ));
    }

    pub unsafe fn initlatin1_ed_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_ed_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_ed_string(),
        ));
    }

    pub unsafe fn initlatin1_ee_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_ee_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_ee_string(),
        ));
    }

    pub unsafe fn initlatin1_ef_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_ef_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_ef_string(),
        ));
    }

    pub unsafe fn initlatin1_f0_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_f0_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_f0_string(),
        ));
    }

    pub unsafe fn initlatin1_f1_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_f1_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_f1_string(),
        ));
    }

    pub unsafe fn initlatin1_f2_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_f2_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_f2_string(),
        ));
    }

    pub unsafe fn initlatin1_f3_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_f3_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_f3_string(),
        ));
    }

    pub unsafe fn initlatin1_f4_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_f4_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_f4_string(),
        ));
    }

    pub unsafe fn initlatin1_f5_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_f5_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_f5_string(),
        ));
    }

    pub unsafe fn initlatin1_f6_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_f6_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_f6_string(),
        ));
    }

    pub unsafe fn initlatin1_f7_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_f7_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_f7_string(),
        ));
    }

    pub unsafe fn initlatin1_f8_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_f8_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_f8_string(),
        ));
    }

    pub unsafe fn initlatin1_f9_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_f9_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_f9_string(),
        ));
    }

    pub unsafe fn initlatin1_fa_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_fa_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_fa_string(),
        ));
    }

    pub unsafe fn initlatin1_fb_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_fb_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_fb_string(),
        ));
    }

    pub unsafe fn initlatin1_fc_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_fc_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_fc_string(),
        ));
    }

    pub unsafe fn initlatin1_fd_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_fd_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_fd_string(),
        ));
    }

    pub unsafe fn initlatin1_fe_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_fe_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_fe_string(),
        ));
    }

    pub unsafe fn initlatin1_ff_string(&self) {
        // DCHECK(!name##_);
        self.m().latin1_ff_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().latin1_ff_string(),
        ));
    }

    pub unsafe fn initlength_string(&self) {
        // DCHECK(!name##_);
        self.m().length_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().length_string(),
        ));
    }

    pub unsafe fn initless_precision_string(&self) {
        // DCHECK(!name##_);
        self.m().less_precision_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().less_precision_string()),
        );
    }

    pub unsafe fn initless_than_string(&self) {
        // DCHECK(!name##_);
        self.m().less_than_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().less_than_string(),
        ));
    }

    pub unsafe fn initlet_string(&self) {
        // DCHECK(!name##_);
        self.m().let_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().let_string(),
        ));
    }

    pub unsafe fn initletter_string(&self) {
        // DCHECK(!name##_);
        self.m().letter_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().letter_string(),
        ));
    }

    pub unsafe fn initline_string(&self) {
        // DCHECK(!name##_);
        self.m().line_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().line_string(),
        ));
    }

    pub unsafe fn initlinear_string(&self) {
        // DCHECK(!name##_);
        self.m().linear_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().linear_string(),
        ));
    }

    pub unsafe fn initlist_string(&self) {
        // DCHECK(!name##_);
        self.m().list_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().list_string(),
        ));
    }

    pub unsafe fn initliteral_string(&self) {
        // DCHECK(!name##_);
        self.m().literal_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().literal_string(),
        ));
    }

    pub unsafe fn initlocale_matcher_string(&self) {
        // DCHECK(!name##_);
        self.m().locale_matcher_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().locale_matcher_string()),
        );
    }

    pub unsafe fn initlocale_string(&self) {
        // DCHECK(!name##_);
        self.m().locale_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().locale_string(),
        ));
    }

    pub unsafe fn initlong_string(&self) {
        // DCHECK(!name##_);
        self.m().long_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().long_string(),
        ));
    }

    pub unsafe fn initloose_string(&self) {
        // DCHECK(!name##_);
        self.m().loose_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().loose_string(),
        ));
    }

    pub unsafe fn initlower_string(&self) {
        // DCHECK(!name##_);
        self.m().lower_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().lower_string(),
        ));
    }

    pub unsafe fn initltr_string(&self) {
        // DCHECK(!name##_);
        self.m().ltr_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ltr_string(),
        ));
    }

    pub unsafe fn initm_string(&self) {
        // DCHECK(!name##_);
        self.m().m_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().m_string_2(),
        ));
    }

    pub unsafe fn initmatch_all_symbol(&self) {
        // DCHECK(!name##_);
        self.m().match_all_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().match_all_symbol(),
        ));
    }

    pub unsafe fn initmatch_symbol(&self) {
        // DCHECK(!name##_);
        self.m().match_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().match_symbol(),
        ));
    }

    pub unsafe fn initmax_byte_length_string(&self) {
        // DCHECK(!name##_);
        self.m().max_byte_length_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().max_byte_length_string()),
        );
    }

    pub unsafe fn initmaximum_fraction_digits_string(&self) {
        // DCHECK(!name##_);
        self.m().maximum_fraction_digits_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().maximum_fraction_digits_string()),
        );
    }

    pub unsafe fn initmaximum_significant_digits_string(&self) {
        // DCHECK(!name##_);
        self.m().maximum_significant_digits_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().maximum_significant_digits_string()),
        );
    }

    pub unsafe fn initmedium_string(&self) {
        // DCHECK(!name##_);
        self.m().medium_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().medium_string(),
        ));
    }

    pub unsafe fn initmega_dom_symbol(&self) {
        // DCHECK(!name##_);
        self.m().mega_dom_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().mega_dom_symbol(),
        ));
    }

    pub unsafe fn initmegamorphic_symbol(&self) {
        // DCHECK(!name##_);
        self.m().megamorphic_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().megamorphic_symbol(),
        ));
    }

    pub unsafe fn initmerge_fields_string(&self) {
        // DCHECK(!name##_);
        self.m().merge_fields_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().merge_fields_string(),
        ));
    }

    pub unsafe fn initmessage_string(&self) {
        // DCHECK(!name##_);
        self.m().message_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().message_string(),
        ));
    }

    pub unsafe fn initmeta_string(&self) {
        // DCHECK(!name##_);
        self.m().meta_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().meta_string(),
        ));
    }

    pub unsafe fn initmicrosecond_string(&self) {
        // DCHECK(!name##_);
        self.m().microsecond_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().microsecond_string(),
        ));
    }

    pub unsafe fn initmicroseconds_display_string(&self) {
        // DCHECK(!name##_);
        self.m().microseconds_display_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().microseconds_display_string()),
        );
    }

    pub unsafe fn initmicroseconds_string(&self) {
        // DCHECK(!name##_);
        self.m().microseconds_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().microseconds_string(),
        ));
    }

    pub unsafe fn initmillisecond_string(&self) {
        // DCHECK(!name##_);
        self.m().millisecond_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().millisecond_string(),
        ));
    }

    pub unsafe fn initmilliseconds_display_string(&self) {
        // DCHECK(!name##_);
        self.m().milliseconds_display_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().milliseconds_display_string()),
        );
    }

    pub unsafe fn initmilliseconds_string(&self) {
        // DCHECK(!name##_);
        self.m().milliseconds_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().milliseconds_string(),
        ));
    }

    pub unsafe fn initmin2_string(&self) {
        // DCHECK(!name##_);
        self.m().min2_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().min2_string(),
        ));
    }

    pub unsafe fn initminimal_days_string(&self) {
        // DCHECK(!name##_);
        self.m().minimal_days_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().minimal_days_string(),
        ));
    }

    pub unsafe fn initminimum_fraction_digits_string(&self) {
        // DCHECK(!name##_);
        self.m().minimum_fraction_digits_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().minimum_fraction_digits_string()),
        );
    }

    pub unsafe fn initminimum_integer_digits_string(&self) {
        // DCHECK(!name##_);
        self.m().minimum_integer_digits_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().minimum_integer_digits_string()),
        );
    }

    pub unsafe fn initminimum_significant_digits_string(&self) {
        // DCHECK(!name##_);
        self.m().minimum_significant_digits_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().minimum_significant_digits_string()),
        );
    }

    pub unsafe fn initminus_sign_string(&self) {
        // DCHECK(!name##_);
        self.m().minus_sign_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().minus_sign_string(),
        ));
    }

    pub unsafe fn initminus_0(&self) {
        // DCHECK(!name##_);
        self.m().minus_0 = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().minus_0(),
        ));
    }

    pub unsafe fn initminus_infinity_string(&self) {
        // DCHECK(!name##_);
        self.m().minus_infinity_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().minus_infinity_string()),
        );
    }

    pub unsafe fn initminus_string(&self) {
        // DCHECK(!name##_);
        self.m().minus_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().minus_string(),
        ));
    }

    pub unsafe fn initminute_string(&self) {
        // DCHECK(!name##_);
        self.m().minute_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().minute_string(),
        ));
    }

    pub unsafe fn initminutes_display_string(&self) {
        // DCHECK(!name##_);
        self.m().minutes_display_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().minutes_display_string()),
        );
    }

    pub unsafe fn initminutes_string(&self) {
        // DCHECK(!name##_);
        self.m().minutes_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().minutes_string(),
        ));
    }

    pub unsafe fn initmonth_code_string(&self) {
        // DCHECK(!name##_);
        self.m().month_code_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().month_code_string(),
        ));
    }

    pub unsafe fn initmonth_day_from_fields_string(&self) {
        // DCHECK(!name##_);
        self.m().month_day_from_fields_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().month_day_from_fields_string()),
        );
    }

    pub unsafe fn initmonth_string(&self) {
        // DCHECK(!name##_);
        self.m().month_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().month_string(),
        ));
    }

    pub unsafe fn initmonths_display_string(&self) {
        // DCHECK(!name##_);
        self.m().months_display_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().months_display_string()),
        );
    }

    pub unsafe fn initmonths_in_year_string(&self) {
        // DCHECK(!name##_);
        self.m().months_in_year_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().months_in_year_string()),
        );
    }

    pub unsafe fn initmonths_string(&self) {
        // DCHECK(!name##_);
        self.m().months_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().months_string(),
        ));
    }

    pub unsafe fn initmore_precision_string(&self) {
        // DCHECK(!name##_);
        self.m().more_precision_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().more_precision_string()),
        );
    }

    pub unsafe fn initmultiline_string(&self) {
        // DCHECK(!name##_);
        self.m().multiline_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().multiline_string(),
        ));
    }

    pub unsafe fn initn_string(&self) {
        // DCHECK(!name##_);
        self.m().n_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().n_string_2(),
        ));
    }

    pub unsafe fn initname_string(&self) {
        // DCHECK(!name##_);
        self.m().name_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().name_string(),
        ));
    }

    pub unsafe fn initnan_string(&self) {
        // DCHECK(!name##_);
        self.m().nan_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().nan_string_2(),
        ));
    }

    pub unsafe fn initnanosecond_string(&self) {
        // DCHECK(!name##_);
        self.m().nanosecond_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().nanosecond_string(),
        ));
    }

    pub unsafe fn initnanoseconds_display_string(&self) {
        // DCHECK(!name##_);
        self.m().nanoseconds_display_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().nanoseconds_display_string()),
        );
    }

    pub unsafe fn initnanoseconds_string(&self) {
        // DCHECK(!name##_);
        self.m().nanoseconds_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().nanoseconds_string(),
        ));
    }

    pub unsafe fn initnarrow_symbol_string(&self) {
        // DCHECK(!name##_);
        self.m().narrow_symbol_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().narrow_symbol_string(),
        ));
    }

    pub unsafe fn initnarrow_string(&self) {
        // DCHECK(!name##_);
        self.m().narrow_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().narrow_string(),
        ));
    }

    pub unsafe fn initnative_context_index_symbol(&self) {
        // DCHECK(!name##_);
        self.m().native_context_index_symbol = OptionalSymbolRef::from_ref_symbol_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().native_context_index_symbol()),
        );
    }

    pub unsafe fn initnative_string(&self) {
        // DCHECK(!name##_);
        self.m().native_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().native_string(),
        ));
    }

    pub unsafe fn initnegative_string(&self) {
        // DCHECK(!name##_);
        self.m().negative_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().negative_string(),
        ));
    }

    pub unsafe fn initnever_string(&self) {
        // DCHECK(!name##_);
        self.m().never_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().never_string(),
        ));
    }

    pub unsafe fn initnext_string(&self) {
        // DCHECK(!name##_);
        self.m().next_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().next_string(),
        ));
    }

    pub unsafe fn initnine_string(&self) {
        // DCHECK(!name##_);
        self.m().nine_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().nine_string(),
        ));
    }

    pub unsafe fn initnone_string(&self) {
        // DCHECK(!name##_);
        self.m().none_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().none_string(),
        ));
    }

    pub unsafe fn initnonextensible_symbol(&self) {
        // DCHECK(!name##_);
        self.m().nonextensible_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().nonextensible_symbol(),
        ));
    }

    pub unsafe fn initnormal_string(&self) {
        // DCHECK(!name##_);
        self.m().normal_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().normal_string(),
        ));
    }

    pub unsafe fn initnot_equal_string(&self) {
        // DCHECK(!name##_);
        self.m().not_equal_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().not_equal_string(),
        ));
    }

    pub unsafe fn initnot_mapped_symbol(&self) {
        // DCHECK(!name##_);
        self.m().not_mapped_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().not_mapped_symbol(),
        ));
    }

    pub unsafe fn initnotation_string(&self) {
        // DCHECK(!name##_);
        self.m().notation_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().notation_string(),
        ));
    }

    pub unsafe fn initnull_string(&self) {
        // DCHECK(!name##_);
        self.m().null_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().null_string(),
        ));
    }

    pub unsafe fn initnull_to_string(&self) {
        // DCHECK(!name##_);
        self.m().null_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().null_to_string(),
        ));
    }

    pub unsafe fn initnumber_string(&self) {
        // DCHECK(!name##_);
        self.m().number_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().number_string_2(),
        ));
    }

    pub unsafe fn initnumber_to_string(&self) {
        // DCHECK(!name##_);
        self.m().number_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().number_to_string(),
        ));
    }

    pub unsafe fn initnumbering_system_string(&self) {
        // DCHECK(!name##_);
        self.m().numbering_system_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().numbering_system_string()),
        );
    }

    pub unsafe fn initnumbering_systems_string(&self) {
        // DCHECK(!name##_);
        self.m().numbering_systems_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().numbering_systems_string()),
        );
    }

    pub unsafe fn initnumeric_string(&self) {
        // DCHECK(!name##_);
        self.m().numeric_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().numeric_string(),
        ));
    }

    pub unsafe fn inito_string(&self) {
        // DCHECK(!name##_);
        self.m().o_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().o_string_2(),
        ));
    }

    pub unsafe fn initobject_string(&self) {
        // DCHECK(!name##_);
        self.m().object_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().object_string_2(),
        ));
    }

    pub unsafe fn initobject_to_string(&self) {
        // DCHECK(!name##_);
        self.m().object_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().object_to_string(),
        ));
    }

    pub unsafe fn initoffset_nanoseconds_string(&self) {
        // DCHECK(!name##_);
        self.m().offset_nanoseconds_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().offset_nanoseconds_string()),
        );
    }

    pub unsafe fn initoffset_string(&self) {
        // DCHECK(!name##_);
        self.m().offset_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().offset_string(),
        ));
    }

    pub unsafe fn initok_string(&self) {
        // DCHECK(!name##_);
        self.m().ok_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ok_string(),
        ));
    }

    pub unsafe fn initone_string(&self) {
        // DCHECK(!name##_);
        self.m().one_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().one_string(),
        ));
    }

    pub unsafe fn initopen_brace_string(&self) {
        // DCHECK(!name##_);
        self.m().open_brace_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().open_brace_string(),
        ));
    }

    pub unsafe fn initopen_bracket_string(&self) {
        // DCHECK(!name##_);
        self.m().open_bracket_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().open_bracket_string(),
        ));
    }

    pub unsafe fn initopen_parenthesis_string(&self) {
        // DCHECK(!name##_);
        self.m().open_parenthesis_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().open_parenthesis_string()),
        );
    }

    pub unsafe fn initordinal_string(&self) {
        // DCHECK(!name##_);
        self.m().ordinal_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().ordinal_string(),
        ));
    }

    pub unsafe fn initother_string(&self) {
        // DCHECK(!name##_);
        self.m().other_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().other_string(),
        ));
    }

    pub unsafe fn initoverflow_string(&self) {
        // DCHECK(!name##_);
        self.m().overflow_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().overflow_string(),
        ));
    }

    pub unsafe fn initown_keys_string(&self) {
        // DCHECK(!name##_);
        self.m().own_keys_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().own_keys_string(),
        ));
    }

    pub unsafe fn initp_string(&self) {
        // DCHECK(!name##_);
        self.m().p_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().p_string_2(),
        ));
    }

    pub unsafe fn initpercent_sign_string(&self) {
        // DCHECK(!name##_);
        self.m().percent_sign_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().percent_sign_string(),
        ));
    }

    pub unsafe fn initpercent_sign_string_2(&self) {
        // DCHECK(!name##_);
        self.m().percent_sign_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().percent_sign_string_2(),
        ));
    }

    pub unsafe fn initpercent_string(&self) {
        // DCHECK(!name##_);
        self.m().percent_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().percent_string(),
        ));
    }

    pub unsafe fn initpipe_string(&self) {
        // DCHECK(!name##_);
        self.m().pipe_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().pipe_string(),
        ));
    }

    pub unsafe fn initplain_date_string(&self) {
        // DCHECK(!name##_);
        self.m().plain_date_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().plain_date_string(),
        ));
    }

    pub unsafe fn initplain_time_string(&self) {
        // DCHECK(!name##_);
        self.m().plain_time_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().plain_time_string(),
        ));
    }

    pub unsafe fn initplus_sign_string(&self) {
        // DCHECK(!name##_);
        self.m().plus_sign_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().plus_sign_string(),
        ));
    }

    pub unsafe fn initplus_string(&self) {
        // DCHECK(!name##_);
        self.m().plus_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().plus_string(),
        ));
    }

    pub unsafe fn initposition_string(&self) {
        // DCHECK(!name##_);
        self.m().position_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().position_string(),
        ));
    }

    pub unsafe fn initprevent_extensions_string(&self) {
        // DCHECK(!name##_);
        self.m().prevent_extensions_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().prevent_extensions_string()),
        );
    }

    pub unsafe fn initprivate_constructor_string(&self) {
        // DCHECK(!name##_);
        self.m().private_constructor_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().private_constructor_string()),
        );
    }

    pub unsafe fn initpromise_awaited_by_symbol(&self) {
        // DCHECK(!name##_);
        self.m().promise_awaited_by_symbol = OptionalSymbolRef::from_ref_symbol_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().promise_awaited_by_symbol()),
        );
    }

    pub unsafe fn initpromise_debug_message_symbol(&self) {
        // DCHECK(!name##_);
        self.m().promise_debug_message_symbol = OptionalSymbolRef::from_ref_symbol_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().promise_debug_message_symbol()),
        );
    }

    pub unsafe fn initpromise_forwarding_handler_symbol(&self) {
        // DCHECK(!name##_);
        self.m().promise_forwarding_handler_symbol = OptionalSymbolRef::from_ref_symbol_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().promise_forwarding_handler_symbol()),
        );
    }

    pub unsafe fn initpromise_handled_by_symbol(&self) {
        // DCHECK(!name##_);
        self.m().promise_handled_by_symbol = OptionalSymbolRef::from_ref_symbol_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().promise_handled_by_symbol()),
        );
    }

    pub unsafe fn initpromise_string(&self) {
        // DCHECK(!name##_);
        self.m().promise_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().promise_string_2(),
        ));
    }

    pub unsafe fn initproto_string(&self) {
        // DCHECK(!name##_);
        self.m().proto_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().proto_string(),
        ));
    }

    pub unsafe fn initprototype_string(&self) {
        // DCHECK(!name##_);
        self.m().prototype_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().prototype_string(),
        ));
    }

    pub unsafe fn initproxy_string(&self) {
        // DCHECK(!name##_);
        self.m().proxy_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().proxy_string_2(),
        ));
    }

    pub unsafe fn initq_string(&self) {
        // DCHECK(!name##_);
        self.m().q_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().q_string_2(),
        ));
    }

    pub unsafe fn initquarter_string(&self) {
        // DCHECK(!name##_);
        self.m().quarter_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().quarter_string(),
        ));
    }

    pub unsafe fn initquery_colon_string(&self) {
        // DCHECK(!name##_);
        self.m().query_colon_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().query_colon_string(),
        ));
    }

    pub unsafe fn initquestion_mark_string(&self) {
        // DCHECK(!name##_);
        self.m().question_mark_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().question_mark_string(),
        ));
    }

    pub unsafe fn initr_string(&self) {
        // DCHECK(!name##_);
        self.m().r_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().r_string_2(),
        ));
    }

    pub unsafe fn initraw_json_string(&self) {
        // DCHECK(!name##_);
        self.m().raw_json_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().raw_json_string(),
        ));
    }

    pub unsafe fn initraw_string(&self) {
        // DCHECK(!name##_);
        self.m().raw_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().raw_string(),
        ));
    }

    pub unsafe fn initread_string(&self) {
        // DCHECK(!name##_);
        self.m().read_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().read_string(),
        ));
    }

    pub unsafe fn initregexp_result_regexp_input_symbol(&self) {
        // DCHECK(!name##_);
        self.m().regexp_result_regexp_input_symbol = OptionalSymbolRef::from_ref_symbol_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().regexp_result_regexp_input_symbol()),
        );
    }

    pub unsafe fn initregexp_result_regexp_last_index_symbol(&self) {
        // DCHECK(!name##_);
        self.m().regexp_result_regexp_last_index_symbol =
            OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().regexp_result_regexp_last_index_symbol(),
            ));
    }

    pub unsafe fn initregexp_to_string(&self) {
        // DCHECK(!name##_);
        self.m().regexp_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().regexp_to_string(),
        ));
    }

    pub unsafe fn initregion_string(&self) {
        // DCHECK(!name##_);
        self.m().region_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().region_string(),
        ));
    }

    pub unsafe fn initreject_string(&self) {
        // DCHECK(!name##_);
        self.m().reject_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().reject_string(),
        ));
    }

    pub unsafe fn initrelated_year_string(&self) {
        // DCHECK(!name##_);
        self.m().related_year_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().related_year_string(),
        ));
    }

    pub unsafe fn initrelative_to_string(&self) {
        // DCHECK(!name##_);
        self.m().relative_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().relative_to_string(),
        ));
    }

    pub unsafe fn initreplace_symbol(&self) {
        // DCHECK(!name##_);
        self.m().replace_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().replace_symbol(),
        ));
    }

    pub unsafe fn initresizable_string(&self) {
        // DCHECK(!name##_);
        self.m().resizable_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().resizable_string(),
        ));
    }

    pub unsafe fn initresolve_string(&self) {
        // DCHECK(!name##_);
        self.m().resolve_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().resolve_string(),
        ));
    }

    pub unsafe fn initreturn_string(&self) {
        // DCHECK(!name##_);
        self.m().return_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().return_string(),
        ));
    }

    pub unsafe fn initrevoke_string(&self) {
        // DCHECK(!name##_);
        self.m().revoke_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().revoke_string(),
        ));
    }

    pub unsafe fn initrounding_increment_string(&self) {
        // DCHECK(!name##_);
        self.m().rounding_increment_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().rounding_increment_string()),
        );
    }

    pub unsafe fn initrounding_mode_string(&self) {
        // DCHECK(!name##_);
        self.m().rounding_mode_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().rounding_mode_string(),
        ));
    }

    pub unsafe fn initrounding_priority_string(&self) {
        // DCHECK(!name##_);
        self.m().rounding_priority_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().rounding_priority_string()),
        );
    }

    pub unsafe fn initrtl_string(&self) {
        // DCHECK(!name##_);
        self.m().rtl_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().rtl_string(),
        ));
    }

    pub unsafe fn inits_string(&self) {
        // DCHECK(!name##_);
        self.m().s_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().s_string_2(),
        ));
    }

    pub unsafe fn initscientific_string(&self) {
        // DCHECK(!name##_);
        self.m().scientific_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().scientific_string(),
        ));
    }

    pub unsafe fn initscript_string(&self) {
        // DCHECK(!name##_);
        self.m().script_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().script_string_2(),
        ));
    }

    pub unsafe fn initsealed_symbol(&self) {
        // DCHECK(!name##_);
        self.m().sealed_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().sealed_symbol(),
        ));
    }

    pub unsafe fn initsearch_symbol(&self) {
        // DCHECK(!name##_);
        self.m().search_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().search_symbol(),
        ));
    }

    pub unsafe fn initsecond_string(&self) {
        // DCHECK(!name##_);
        self.m().second_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().second_string(),
        ));
    }

    pub unsafe fn initseconds_display_string(&self) {
        // DCHECK(!name##_);
        self.m().seconds_display_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().seconds_display_string()),
        );
    }

    pub unsafe fn initseconds_string(&self) {
        // DCHECK(!name##_);
        self.m().seconds_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().seconds_string(),
        ));
    }

    pub unsafe fn initsegment_string(&self) {
        // DCHECK(!name##_);
        self.m().segment_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().segment_string(),
        ));
    }

    pub unsafe fn initsemicolon_string(&self) {
        // DCHECK(!name##_);
        self.m().semicolon_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().semicolon_string(),
        ));
    }

    pub unsafe fn initsensitivity_string(&self) {
        // DCHECK(!name##_);
        self.m().sensitivity_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().sensitivity_string(),
        ));
    }

    pub unsafe fn initsentence_string(&self) {
        // DCHECK(!name##_);
        self.m().sentence_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().sentence_string(),
        ));
    }

    pub unsafe fn initsep_string(&self) {
        // DCHECK(!name##_);
        self.m().sep_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().sep_string(),
        ));
    }

    pub unsafe fn initset_prototype_of_string(&self) {
        // DCHECK(!name##_);
        self.m().set_prototype_of_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().set_prototype_of_string()),
        );
    }

    pub unsafe fn initset_space_string(&self) {
        // DCHECK(!name##_);
        self.m().set_space_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().set_space_string(),
        ));
    }

    pub unsafe fn initset_string(&self) {
        // DCHECK(!name##_);
        self.m().set_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().set_string_2(),
        ));
    }

    pub unsafe fn initseven_string(&self) {
        // DCHECK(!name##_);
        self.m().seven_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().seven_string(),
        ));
    }

    pub unsafe fn initshared_string(&self) {
        // DCHECK(!name##_);
        self.m().shared_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().shared_string(),
        ));
    }

    pub unsafe fn initshort_string(&self) {
        // DCHECK(!name##_);
        self.m().short_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().short_string(),
        ));
    }

    pub unsafe fn initsign_display_string(&self) {
        // DCHECK(!name##_);
        self.m().sign_display_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().sign_display_string(),
        ));
    }

    pub unsafe fn initsign_string(&self) {
        // DCHECK(!name##_);
        self.m().sign_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().sign_string(),
        ));
    }

    pub unsafe fn initsingle_quote_string(&self) {
        // DCHECK(!name##_);
        self.m().single_quote_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().single_quote_string(),
        ));
    }

    pub unsafe fn initsix_string(&self) {
        // DCHECK(!name##_);
        self.m().six_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().six_string(),
        ));
    }

    pub unsafe fn initsize_string(&self) {
        // DCHECK(!name##_);
        self.m().size_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().size_string(),
        ));
    }

    pub unsafe fn initslash_string(&self) {
        // DCHECK(!name##_);
        self.m().slash_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().slash_string(),
        ));
    }

    pub unsafe fn initsmallest_unit_string(&self) {
        // DCHECK(!name##_);
        self.m().smallest_unit_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().smallest_unit_string(),
        ));
    }

    pub unsafe fn initsource_text_string(&self) {
        // DCHECK(!name##_);
        self.m().source_text_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().source_text_string(),
        ));
    }

    pub unsafe fn initsource_string(&self) {
        // DCHECK(!name##_);
        self.m().source_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().source_string(),
        ));
    }

    pub unsafe fn initspace_string(&self) {
        // DCHECK(!name##_);
        self.m().space_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().space_string(),
        ));
    }

    pub unsafe fn initspecies_symbol(&self) {
        // DCHECK(!name##_);
        self.m().species_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().species_symbol(),
        ));
    }

    pub unsafe fn initsplit_symbol(&self) {
        // DCHECK(!name##_);
        self.m().split_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().split_symbol(),
        ));
    }

    pub unsafe fn initstack_trace_limit_string(&self) {
        // DCHECK(!name##_);
        self.m().stack_trace_limit_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().stack_trace_limit_string()),
        );
    }

    pub unsafe fn initstack_string(&self) {
        // DCHECK(!name##_);
        self.m().stack_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().stack_string(),
        ));
    }

    pub unsafe fn initstandard_string(&self) {
        // DCHECK(!name##_);
        self.m().standard_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().standard_string(),
        ));
    }

    pub unsafe fn initstart_range_string(&self) {
        // DCHECK(!name##_);
        self.m().start_range_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().start_range_string(),
        ));
    }

    pub unsafe fn initstatic_initializer_string(&self) {
        // DCHECK(!name##_);
        self.m().static_initializer_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().static_initializer_string()),
        );
    }

    pub unsafe fn initsticky_string(&self) {
        // DCHECK(!name##_);
        self.m().sticky_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().sticky_string(),
        ));
    }

    pub unsafe fn initstrict_string(&self) {
        // DCHECK(!name##_);
        self.m().strict_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().strict_string(),
        ));
    }

    pub unsafe fn initstring_string(&self) {
        // DCHECK(!name##_);
        self.m().string_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().string_string_2(),
        ));
    }

    pub unsafe fn initstring_to_string(&self) {
        // DCHECK(!name##_);
        self.m().string_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().string_to_string(),
        ));
    }

    pub unsafe fn initstrip_if_integer_string(&self) {
        // DCHECK(!name##_);
        self.m().strip_if_integer_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().strip_if_integer_string()),
        );
    }

    pub unsafe fn initstyle_string(&self) {
        // DCHECK(!name##_);
        self.m().style_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().style_string(),
        ));
    }

    pub unsafe fn initsuppressed_string(&self) {
        // DCHECK(!name##_);
        self.m().suppressed_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().suppressed_string(),
        ));
    }

    pub unsafe fn initsymbol_species_string(&self) {
        // DCHECK(!name##_);
        self.m().symbol_species_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().symbol_species_string_2()),
        );
    }

    pub unsafe fn initsymbol_string(&self) {
        // DCHECK(!name##_);
        self.m().symbol_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().symbol_string_2(),
        ));
    }

    pub unsafe fn initt_string(&self) {
        // DCHECK(!name##_);
        self.m().t_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().t_string_2(),
        ));
    }

    pub unsafe fn inittarget_string(&self) {
        // DCHECK(!name##_);
        self.m().target_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().target_string(),
        ));
    }

    pub unsafe fn inittemplate_literal_function_literal_id_symbol(&self) {
        // DCHECK(!name##_);
        self.m().template_literal_function_literal_id_symbol =
            OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
                self.p(),
                self.isolate().factory().template_literal_function_literal_id_symbol(),
            ));
    }

    pub unsafe fn inittemplate_literal_slot_id_symbol(&self) {
        // DCHECK(!name##_);
        self.m().template_literal_slot_id_symbol = OptionalSymbolRef::from_ref_symbol_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().template_literal_slot_id_symbol()),
        );
    }

    pub unsafe fn initterm_string(&self) {
        // DCHECK(!name##_);
        self.m().term_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().term_string(),
        ));
    }

    pub unsafe fn inittext_info_string(&self) {
        // DCHECK(!name##_);
        self.m().text_info_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().text_info_string(),
        ));
    }

    pub unsafe fn initthen_string(&self) {
        // DCHECK(!name##_);
        self.m().then_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().then_string(),
        ));
    }

    pub unsafe fn initthis_string(&self) {
        // DCHECK(!name##_);
        self.m().this_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().this_string(),
        ));
    }

    pub unsafe fn initthree_string(&self) {
        // DCHECK(!name##_);
        self.m().three_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().three_string(),
        ));
    }

    pub unsafe fn initthrow_string(&self) {
        // DCHECK(!name##_);
        self.m().throw_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().throw_string(),
        ));
    }

    pub unsafe fn inittilde_string(&self) {
        // DCHECK(!name##_);
        self.m().tilde_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().tilde_string(),
        ));
    }

    pub unsafe fn inittime_style_string(&self) {
        // DCHECK(!name##_);
        self.m().time_style_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().time_style_string(),
        ));
    }

    pub unsafe fn inittime_zone_id_string(&self) {
        // DCHECK(!name##_);
        self.m().time_zone_id_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().time_zone_id_string(),
        ));
    }

    pub unsafe fn inittime_zone_name_string(&self) {
        // DCHECK(!name##_);
        self.m().time_zone_name_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().time_zone_name_string()),
        );
    }

    pub unsafe fn inittime_zone_string(&self) {
        // DCHECK(!name##_);
        self.m().time_zone_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().time_zone_string(),
        ));
    }

    pub unsafe fn inittime_zones_string(&self) {
        // DCHECK(!name##_);
        self.m().time_zones_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().time_zones_string(),
        ));
    }

    pub unsafe fn inittimed_out_string(&self) {
        // DCHECK(!name##_);
        self.m().timed_out_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().timed_out_string(),
        ));
    }

    pub unsafe fn initto_json_string(&self) {
        // DCHECK(!name##_);
        self.m().to_json_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().to_json_string(),
        ));
    }

    pub unsafe fn initto_string_string(&self) {
        // DCHECK(!name##_);
        self.m().to_string_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().to_string_string(),
        ));
    }

    pub unsafe fn initto_primitive_symbol(&self) {
        // DCHECK(!name##_);
        self.m().to_primitive_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().to_primitive_symbol(),
        ));
    }

    pub unsafe fn initto_string_tag_symbol(&self) {
        // DCHECK(!name##_);
        self.m().to_string_tag_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().to_string_tag_symbol(),
        ));
    }

    pub unsafe fn inittotal_string(&self) {
        // DCHECK(!name##_);
        self.m().total_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().total_string(),
        ));
    }

    pub unsafe fn inittrailing_zero_display_string(&self) {
        // DCHECK(!name##_);
        self.m().trailing_zero_display_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().trailing_zero_display_string()),
        );
    }

    pub unsafe fn inittrue_string(&self) {
        // DCHECK(!name##_);
        self.m().true_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().true_string(),
        ));
    }

    pub unsafe fn inittrunc_string(&self) {
        // DCHECK(!name##_);
        self.m().trunc_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().trunc_string(),
        ));
    }

    pub unsafe fn inittwo_digit_string(&self) {
        // DCHECK(!name##_);
        self.m().two_digit_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().two_digit_string(),
        ));
    }

    pub unsafe fn inittwo_string(&self) {
        // DCHECK(!name##_);
        self.m().two_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().two_string(),
        ));
    }

    pub unsafe fn inittype_string(&self) {
        // DCHECK(!name##_);
        self.m().type_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().type_string(),
        ));
    }

    pub unsafe fn initu_string(&self) {
        // DCHECK(!name##_);
        self.m().u_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().u_string_2(),
        ));
    }

    pub unsafe fn initundefined_string(&self) {
        // DCHECK(!name##_);
        self.m().undefined_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().undefined_string(),
        ));
    }

    pub unsafe fn initundefined_to_string(&self) {
        // DCHECK(!name##_);
        self.m().undefined_to_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().undefined_to_string(),
        ));
    }

    pub unsafe fn initunderscore_string(&self) {
        // DCHECK(!name##_);
        self.m().underscore_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().underscore_string(),
        ));
    }

    pub unsafe fn initunicode_sets_string(&self) {
        // DCHECK(!name##_);
        self.m().unicode_sets_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().unicode_sets_string(),
        ));
    }

    pub unsafe fn initunicode_string(&self) {
        // DCHECK(!name##_);
        self.m().unicode_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().unicode_string(),
        ));
    }

    pub unsafe fn inituninitialized_symbol(&self) {
        // DCHECK(!name##_);
        self.m().uninitialized_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().uninitialized_symbol(),
        ));
    }

    pub unsafe fn initunit_display_string(&self) {
        // DCHECK(!name##_);
        self.m().unit_display_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().unit_display_string(),
        ));
    }

    pub unsafe fn initunit_string(&self) {
        // DCHECK(!name##_);
        self.m().unit_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().unit_string(),
        ));
    }

    pub unsafe fn initunknown_string(&self) {
        // DCHECK(!name##_);
        self.m().unknown_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().unknown_string(),
        ));
    }

    pub unsafe fn initunscopables_symbol(&self) {
        // DCHECK(!name##_);
        self.m().unscopables_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().unscopables_symbol(),
        ));
    }

    pub unsafe fn initupper_string(&self) {
        // DCHECK(!name##_);
        self.m().upper_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().upper_string(),
        ));
    }

    pub unsafe fn initusage_string(&self) {
        // DCHECK(!name##_);
        self.m().usage_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().usage_string(),
        ));
    }

    pub unsafe fn inituse_grouping_string(&self) {
        // DCHECK(!name##_);
        self.m().use_grouping_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().use_grouping_string(),
        ));
    }

    pub unsafe fn initv_string(&self) {
        // DCHECK(!name##_);
        self.m().v_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().v_string_2(),
        ));
    }

    pub unsafe fn initvalue_of_string(&self) {
        // DCHECK(!name##_);
        self.m().value_of_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().value_of_string(),
        ));
    }

    pub unsafe fn initvalue_string(&self) {
        // DCHECK(!name##_);
        self.m().value_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().value_string(),
        ));
    }

    pub unsafe fn initvariants_string(&self) {
        // DCHECK(!name##_);
        self.m().variants_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().variants_string(),
        ));
    }

    pub unsafe fn initw_string(&self) {
        // DCHECK(!name##_);
        self.m().w_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().w_string_2(),
        ));
    }

    pub unsafe fn initwasm_cross_instance_call_symbol(&self) {
        // DCHECK(!name##_);
        self.m().wasm_cross_instance_call_symbol = OptionalSymbolRef::from_ref_symbol_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().wasm_cross_instance_call_symbol()),
        );
    }

    pub unsafe fn initwasm_debug_proxy_cache_symbol(&self) {
        // DCHECK(!name##_);
        self.m().wasm_debug_proxy_cache_symbol = OptionalSymbolRef::from_ref_symbol_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().wasm_debug_proxy_cache_symbol()),
        );
    }

    pub unsafe fn initwasm_debug_proxy_names_symbol(&self) {
        // DCHECK(!name##_);
        self.m().wasm_debug_proxy_names_symbol = OptionalSymbolRef::from_ref_symbol_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().wasm_debug_proxy_names_symbol()),
        );
    }

    pub unsafe fn initwasm_exception_tag_symbol(&self) {
        // DCHECK(!name##_);
        self.m().wasm_exception_tag_symbol = OptionalSymbolRef::from_ref_symbol_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().wasm_exception_tag_symbol()),
        );
    }

    pub unsafe fn initwasm_exception_values_symbol(&self) {
        // DCHECK(!name##_);
        self.m().wasm_exception_values_symbol = OptionalSymbolRef::from_ref_symbol_ref(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().wasm_exception_values_symbol()),
        );
    }

    pub unsafe fn initwasm_uncatchable_symbol(&self) {
        // DCHECK(!name##_);
        self.m().wasm_uncatchable_symbol = OptionalSymbolRef::from_ref_symbol_ref(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().wasm_uncatchable_symbol(),
        ));
    }

    pub unsafe fn initweek_info_string(&self) {
        // DCHECK(!name##_);
        self.m().week_info_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().week_info_string(),
        ));
    }

    pub unsafe fn initweek_of_year_string(&self) {
        // DCHECK(!name##_);
        self.m().week_of_year_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().week_of_year_string(),
        ));
    }

    pub unsafe fn initweek_string(&self) {
        // DCHECK(!name##_);
        self.m().week_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().week_string(),
        ));
    }

    pub unsafe fn initweekday_string(&self) {
        // DCHECK(!name##_);
        self.m().weekday_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().weekday_string(),
        ));
    }

    pub unsafe fn initweekend_string(&self) {
        // DCHECK(!name##_);
        self.m().weekend_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().weekend_string(),
        ));
    }

    pub unsafe fn initweeks_display_string(&self) {
        // DCHECK(!name##_);
        self.m().weeks_display_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().weeks_display_string(),
        ));
    }

    pub unsafe fn initweeks_string(&self) {
        // DCHECK(!name##_);
        self.m().weeks_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().weeks_string(),
        ));
    }

    pub unsafe fn initwith_string(&self) {
        // DCHECK(!name##_);
        self.m().with_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().with_string(),
        ));
    }

    pub unsafe fn initword_string(&self) {
        // DCHECK(!name##_);
        self.m().word_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().word_string(),
        ));
    }

    pub unsafe fn initwritable_string(&self) {
        // DCHECK(!name##_);
        self.m().writable_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().writable_string(),
        ));
    }

    pub unsafe fn initwritten_string(&self) {
        // DCHECK(!name##_);
        self.m().written_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().written_string(),
        ));
    }

    pub unsafe fn initx_string(&self) {
        // DCHECK(!name##_);
        self.m().x_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().x_string_2(),
        ));
    }

    pub unsafe fn inity_string(&self) {
        // DCHECK(!name##_);
        self.m().y_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().y_string_2(),
        ));
    }

    pub unsafe fn inityear_month_from_fields_string(&self) {
        // DCHECK(!name##_);
        self.m().year_month_from_fields_string = OptionalInternalizedStringRef::from_ref_2(
            make_ref_assume_memory_fence_handle(self.p(), self.isolate().factory().year_month_from_fields_string()),
        );
    }

    pub unsafe fn inityear_name_string(&self) {
        // DCHECK(!name##_);
        self.m().year_name_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().year_name_string(),
        ));
    }

    pub unsafe fn inityear_of_week_string(&self) {
        // DCHECK(!name##_);
        self.m().year_of_week_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().year_of_week_string(),
        ));
    }

    pub unsafe fn inityear_string(&self) {
        // DCHECK(!name##_);
        self.m().year_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().year_string(),
        ));
    }

    pub unsafe fn inityears_display_string(&self) {
        // DCHECK(!name##_);
        self.m().years_display_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().years_display_string(),
        ));
    }

    pub unsafe fn inityears_string(&self) {
        // DCHECK(!name##_);
        self.m().years_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().years_string(),
        ));
    }

    pub unsafe fn initz_string(&self) {
        // DCHECK(!name##_);
        self.m().z_string_ = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().z_string_2(),
        ));
    }

    pub unsafe fn initzero_string(&self) {
        // DCHECK(!name##_);
        self.m().zero_string = OptionalInternalizedStringRef::from_ref_2(make_ref_assume_memory_fence_handle(
            self.p(),
            self.isolate().factory().zero_string(),
        ));
    }
}

impl ProcessedFeedback {
    pub unsafe fn construct(&self, kind: ProcessedFeedbackKind, slot_kind: FeedbackSlotKind) {
        self.m().kind = kind;
        self.m().slot_kind = slot_kind;
    }
}

impl ElementAccessFeedback {
    pub unsafe fn keyed_mode(&self) -> KeyedAccessMode { self.keyed_mode }

    pub unsafe fn transition_groups(&self) -> Ptr<ZoneVector<ZoneVector<MapRef>>> { self.transition_groups.p() }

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
    pub unsafe fn refine(&self, broker: Ptr<JSHeapBroker>, inferred_maps: Ptr<ZoneVector<MapRef>>) -> Ptr<Self> {
        if inferred_maps.empty() {
            return broker.zone().make_element_access_feedback(
                broker.zone(),
                Ptr::to(&mut self.keyed_mode()),
                self.slot_kind(),
            );
        }
        let inferred = ZoneCompactSet::with_first(inferred_maps.begin(), inferred_maps.end(), broker.zone());
        self.refine_zone_compact_set(broker, inferred.p(), false)
    }

    pub unsafe fn refine_name_ref(&self, broker: Ptr<JSHeapBroker>, name: NameRef) -> Ptr<NamedAccessFeedback> {
        // Allow swapping megamorphic elements accesses for named accesses when the
        // key is know to be a known name.
        check!(self.transition_groups.empty(), c"transition_groups_.empty()");
        let maps = ZoneVector::<MapRef>::new(broker.zone());
        broker.zone().make_named_access_feedback_feedback_slot_kind(broker, name, maps.p(), self.slot_kind(), false)
    }

    pub unsafe fn refine_zone_compact_set(
        &self,
        broker: Ptr<JSHeapBroker>,
        inferred_maps: Ptr<ZoneCompactSet<MapRef>>,
        always_keep_group_target: bool,
    ) -> Ptr<Self> {
        let refined_feedback = broker.zone().make_element_access_feedback(
            broker.zone(),
            Ptr::to(&mut self.keyed_mode()),
            self.slot_kind(),
        );
        if inferred_maps.size() == 0 {
            return refined_feedback;
        }
        let range = self.transition_groups();
        for group in rt::each(range.begin(), range.end()) {
            // DCHECK(!group.empty());
            let mut new_group = ZoneVector::<MapRef>::new(broker.zone());
            let mut i: usize = 1;
            while i < group.size() {
                let source = *group.index(i);
                if inferred_maps.contains_handle(source) {
                    new_group.push_back_copy(source.p());
                }
                i += 1;
            }
            let target = *group.front();
            let keep_target = always_keep_group_target || inferred_maps.contains_handle(target) || new_group.size() > 1;
            if keep_target {
                new_group.push_back_copy(target.p());
                // The target must be at the front, the order of sources doesn't matter.
                swap_mut(new_group.index_mut(0), new_group.index_mut(new_group.size().wrapping_sub(1)));
            }
            if !new_group.empty() {
                // DCHECK(new_group.size() == 1 || new_group.front().equals(target));
                refined_feedback.transition_groups.push_back_map_ref(new_group.p());
            }
        }
        refined_feedback
    }
}

impl InsufficientFeedback {
    pub unsafe fn construct(&self, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::construct(self, ProcessedFeedbackKind::Insufficient, slot_kind);
    }
}

impl GlobalAccessFeedback {
    pub unsafe fn construct_with_cell(&self, cell: PropertyCellRef, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::construct(self, ProcessedFeedbackKind::GlobalAccess, slot_kind);
        self.m().cell_or_context = OptionalObjectRef::from_ref_property_cell_ref(cell);
        self.m().index_and_immutable = 0;
        // DCHECK(IsGlobalICKind(slot_kind));
    }

    /// Megamorphic
    pub unsafe fn construct(&self, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::construct(self, ProcessedFeedbackKind::GlobalAccess, slot_kind);
        self.m().cell_or_context = OptionalObjectRef::new();
        self.m().index_and_immutable = 0;
        // DCHECK(IsGlobalICKind(slot_kind));
    }

    pub unsafe fn construct_with_script_context(
        &self,
        script_context: ContextRef,
        slot_index: i32,
        immutable: bool,
        slot_kind: FeedbackSlotKind,
    ) {
        ProcessedFeedback::construct(self, ProcessedFeedbackKind::GlobalAccess, slot_kind);
        self.m().cell_or_context = OptionalObjectRef::from_ref_context_ref(script_context);
        self.m().index_and_immutable =
            (BitField::<u32, 12, 18, u32>::encode::<{ BitField::<u32, 12, 18, u32>::MAX }, { BIT_FIELD_SHIFT_12 }>(
                slot_index as u32,
            ) | <BitField<bool, 30, 1>>::encode::<{ BIT_FIELD_SHIFT_30 }>(immutable)) as i32;
        rt::dcheck!(self.slot_index() == slot_index);
        rt::dcheck!(self.immutable() == immutable);
        // DCHECK(IsGlobalICKind(slot_kind));
    }

    pub unsafe fn is_megamorphic(&self) -> bool { !self.cell_or_context.has_value() }

    pub unsafe fn is_property_cell(&self) -> bool {
        self.cell_or_context.has_value()
            && Ptr::to(&mut self.cell_or_context.arrow_object_ref()).arrow().is_property_cell()
    }

    pub unsafe fn is_script_context_slot(&self) -> bool {
        self.cell_or_context.has_value() && Ptr::to(&mut self.cell_or_context.arrow_object_ref()).arrow().is_context()
    }

    pub unsafe fn property_cell(&self) -> PropertyCellRef {
        check!(self.is_property_cell(), c"IsPropertyCell()");
        Ptr::to(&mut self.cell_or_context.arrow_object_ref()).arrow().as_property_cell()
    }

    pub unsafe fn script_context(&self) -> ContextRef {
        check!(self.is_script_context_slot(), c"IsScriptContextSlot()");
        Ptr::to(&mut self.cell_or_context.arrow_object_ref()).arrow().as_context()
    }

    // DCHECK(is_script_context_slot());
    pub unsafe fn slot_index(&self) -> i32 {
        BitField::<u32, 12, 18, u32>::decode::<{ BitField::<u32, 12, 18, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_12 }>(
            self.index_and_immutable as u32,
        ) as i32
    }

    // DCHECK(is_script_context_slot());
    pub unsafe fn immutable(&self) -> bool {
        <BitField<bool, 30, 1>>::decode::<{ <BitField<bool, 30, 1>>::MASK_BOOL }>(self.index_and_immutable as u32)
    }

    pub unsafe fn get_constant_hint(&self, broker: Ptr<JSHeapBroker>) -> OptionalObjectRef {
        if self.is_property_cell() {
            let cell_cached = self.property_cell().cache(broker);
            // Can't fail on the main thread.
            rt::check!(cell_cached, v8_fatal, c"cell_cached");
            OptionalObjectRef::from_ref_object_ref(self.property_cell().value(broker))
        } else if self.is_script_context_slot() && self.immutable() {
            self.script_context().get(broker, self.slot_index())
        } else {
            OptionalObjectRef::from_nullopt_t(NULLOPT)
        }
    }
}

impl KeyedAccessMode {
    pub unsafe fn from_nexus(nexus: Ptr<FeedbackNexus>) -> Self {
        let kind = nexus.kind();
        let string_keys_unsupported = false;
        if is_keyed_load_ic_kind(kind) {
            let string_keys = matches!(nexus.get_key_type(), IcCheckType::Property);
            rt::local!(v = Self::construct(AccessMode::Load, nexus.get_keyed_access_load_mode(), string_keys));
            return *v;
        }
        if is_keyed_has_ic_kind(kind) {
            rt::local!(
                v = Self::construct(AccessMode::Has, nexus.get_keyed_access_load_mode(), string_keys_unsupported)
            );
            return *v;
        }
        if is_define_keyed_own_ic_kind(kind) {
            rt::local!(
                v = Self::construct_with_store_mode(
                    AccessMode::Define,
                    nexus.get_keyed_access_store_mode(),
                    string_keys_unsupported
                )
            );
            return *v;
        }
        if is_keyed_store_ic_kind(kind) {
            let string_keys = matches!(nexus.get_key_type(), IcCheckType::Property);
            rt::local!(
                v = Self::construct_with_store_mode(
                    AccessMode::Store,
                    nexus.get_keyed_access_store_mode(),
                    string_keys
                )
            );
            return *v;
        }
        if is_store_in_array_literal_ic_kind(kind) || is_define_keyed_own_property_in_literal_kind(kind) {
            rt::local!(
                v = Self::construct_with_store_mode(
                    AccessMode::StoreInLiteral,
                    nexus.get_keyed_access_store_mode(),
                    string_keys_unsupported
                )
            );
            return *v;
        }
        unreachable!()
    }

    pub unsafe fn access_mode(&self) -> AccessMode { self.access_mode }

    pub unsafe fn is_load(&self) -> bool { matches!(self.access_mode, AccessMode::Load | AccessMode::Has) }

    pub unsafe fn is_store(&self) -> bool {
        matches!(self.access_mode, AccessMode::Store | AccessMode::Define | AccessMode::StoreInLiteral)
    }

    pub unsafe fn load_mode(&self) -> KeyedAccessLoadMode {
        check!(self.is_load(), c"IsLoad()");
        self.load_mode
    }

    pub unsafe fn store_mode(&self) -> KeyedAccessStoreMode {
        check!(self.is_store(), c"IsStore()");
        *self.store_mode_value()
    }

    pub unsafe fn construct(&self, access_mode: AccessMode, load_mode: KeyedAccessLoadMode, string_keys: bool) {
        self.m().access_mode = access_mode;
        self.m().load_mode = load_mode;
        self.m().string_keys = string_keys;
        check!(!self.is_store(), c"!IsStore()");
        check!(self.is_load(), c"IsLoad()");
    }

    pub unsafe fn construct_with_store_mode(
        &self,
        access_mode: AccessMode,
        store_mode: KeyedAccessStoreMode,
        string_keys: bool,
    ) {
        self.m().access_mode = access_mode;
        *self.store_mode_value().m() = store_mode;
        self.m().string_keys = string_keys;
        check!(!self.is_load(), c"!IsLoad()");
        check!(self.is_store(), c"IsStore()");
    }
}

impl ElementAccessFeedback {
    pub unsafe fn construct(&self, zone: Ptr<Zone>, keyed_mode: Ptr<KeyedAccessMode>, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::construct(self, ProcessedFeedbackKind::ElementAccess, slot_kind);
        self.m().keyed_mode = *keyed_mode;
        self.m().transition_groups = ZoneVector::<ZoneVector<MapRef>>::new(zone);
        rt::dcheck!(
            is_keyed_load_ic_kind(slot_kind)
                || is_keyed_has_ic_kind(slot_kind)
                || is_define_keyed_own_property_in_literal_kind(slot_kind)
                || is_keyed_store_ic_kind(slot_kind)
                || is_store_in_array_literal_ic_kind(slot_kind)
                || is_define_keyed_own_ic_kind(slot_kind)
        );
    }

    pub unsafe fn has_only_string_maps(&self, broker: Ptr<JSHeapBroker>) -> bool {
        let range = self.transition_groups();
        for group in rt::each(range.begin(), range.end()) {
            for map in rt::values(group.begin(), group.end()) {
                if !map.is_string_map() {
                    return false;
                }
            }
        }
        true
    }
}

impl HomomorphicPropertyAccessFeedback {
    pub unsafe fn construct(
        &self,
        name: NameRef,
        homomorphic_array: WeakHomomorphicFixedArrayRef,
        handler: TaggedSmi,
        slot_kind: FeedbackSlotKind,
    ) {
        ProcessedFeedback::construct(self, ProcessedFeedbackKind::HomomorphicPropertyAccess, slot_kind);
        self.m().name = name;
        self.m().homomorphic_array = homomorphic_array;
        self.m().handler = handler;
        rt::dcheck!(is_load_ic_kind(slot_kind));
    }
}

impl MegaDOMPropertyAccessFeedback {
    pub unsafe fn construct(&self, info_ref: FunctionTemplateInfoRef, slot_kind: FeedbackSlotKind) {
        ProcessedFeedback::construct(self, ProcessedFeedbackKind::MegaDOMPropertyAccess, slot_kind);
        self.m().info = info_ref;
        rt::dcheck!(is_load_ic_kind(slot_kind));
    }
}

impl NamedAccessFeedback {
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        name: NameRef,
        maps: Ptr<ZoneVector<MapRef>>,
        slot_kind: FeedbackSlotKind,
        has_deprecated_map_without_migration_target: bool,
    ) {
        self.construct_with_handlers(
            broker,
            name,
            maps,
            Ptr::to(&mut ZoneVector::<OptionalObjectRef>::new(broker.zone())),
            slot_kind,
            has_deprecated_map_without_migration_target,
        );
    }

    pub unsafe fn construct_with_handlers(
        &self,
        broker: Ptr<JSHeapBroker>,
        name: NameRef,
        maps: Ptr<ZoneVector<MapRef>>,
        handlers: Ptr<ZoneVector<OptionalObjectRef>>,
        slot_kind: FeedbackSlotKind,
        has_deprecated_map_without_migration_target: bool,
    ) {
        ProcessedFeedback::construct(self, ProcessedFeedbackKind::NamedAccess, slot_kind);
        self.m().name = name.unpack_if_thin(broker);
        self.maps.construct_copy(maps);
        self.handlers.construct_copy(handlers);
        self.m().has_deprecated_map_without_migration_target = has_deprecated_map_without_migration_target;
        // DCHECK_EQ(maps.size(), handlers.size());
        // DCHECK(is_load_ic_kind(slot_kind) || IsSetNamedICKind(slot_kind) || is_define_named_own_ic_kind(slot_kind) ||
        //     is_keyed_load_ic_kind(slot_kind) || is_keyed_has_ic_kind(slot_kind) || is_keyed_store_ic_kind(slot_kind) ||
        //     is_store_in_array_literal_ic_kind(slot_kind) || is_define_keyed_own_property_in_literal_kind(slot_kind) ||
        //     is_define_keyed_own_ic_kind(slot_kind));
    }
}

impl JSHeapBroker {
    pub unsafe fn set_feedback(&self, source: Ptr<FeedbackSource>, feedback: Ptr<ProcessedFeedback>) {
        check!(source.is_valid(), c"source.IsValid()");
        let insertion = self.feedback.insert_3(Ptr::to(&mut pair::with_u1(*source, feedback)));
        check!(insertion.second, c"insertion.second");
    }

    // DCHECK(source.is_valid());
    pub unsafe fn has_feedback(&self, source: Ptr<FeedbackSource>) -> bool {
        !eq_hash_const_iterator(self.feedback.find(source), self.feedback.end())
    }

    pub unsafe fn get_feedback(&self, source: Ptr<FeedbackSource>) -> Ptr<ProcessedFeedback> {
        rt::dcheck!(source.is_valid());
        let it = self.feedback.find(source);
        let _cmp = cmp_ne_impl_hash_value_type(it, self.feedback.end());
        rt::check!(_cmp, v8_fatal, c"it != feedback_.end()");
        it.second
    }

    pub unsafe fn get_feedback_slot_kind(&self, source: Ptr<FeedbackSource>) -> FeedbackSlotKind {
        if self.has_feedback(source) {
            return self.get_feedback(source).slot_kind();
        }
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                source.vector,
                source.slot,
                Ptr::to(&mut self.feedback_nexus_config())
            )
        );
        nexus.kind()
    }

    pub unsafe fn feedback_is_insufficient(&self, source: Ptr<FeedbackSource>) -> bool {
        if self.has_feedback(source) {
            return self.get_feedback(source).is_insufficient();
        }
        rt::local!(t, FeedbackNexus);
        let mut t_2 = rt::room!(NexusConfig);
        t.construct_with_vector(source.vector, source.slot, {
            t_2 = self.feedback_nexus_config();
            t_2.p()
        });
        t.is_uninitialized()
    }

    pub unsafe fn new_insufficient_feedback(&self, kind: FeedbackSlotKind) -> Ptr<ProcessedFeedback> {
        self.zone().make_insufficient_feedback(kind).cast()
    }

    pub unsafe fn read_feedback_for_property_access(
        &self,
        source: Ptr<FeedbackSource>,
        mode: AccessMode,
        static_name: OptionalNameRef,
        allow_homomorphic: bool,
    ) -> Ptr<ProcessedFeedback> {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                source.vector,
                source.slot,
                Ptr::to(&mut self.feedback_nexus_config())
            )
        );
        let kind = nexus.kind();
        if nexus.is_uninitialized() {
            return self.new_insufficient_feedback(kind);
        }
        let mut maps = ZoneVector::<MapRef>::new(self.zone());
        let mut handlers = ZoneVector::<OptionalObjectRef>::new(self.zone());
        let mut has_deprecated_map_without_migration_target = false;
        nexus.iterate_maps_with_uncleared_handler({
            let maps = maps.p();
            let handlers = handlers.p();
            let has_deprecated_map_without_migration_target = has_deprecated_map_without_migration_target.p();
            move |map_handle: DirectHandle<Map>, handler_obj: MaybeObjectDirectHandle| {
                let maybe_map_ref =
                    try_make_ref::<_, MapRef>(self.p(), map_handle.deref(), Flags::<u32, u32, u32>::new());
                if !maybe_map_ref.has_value() {
                    return;
                }
                let mut map = maybe_map_ref.value();
                // May change concurrently at any time - must be guarded by a
                // dependency if non-deprecation is important.
                if map.is_deprecated() {
                    // TODO(ishell): support fast map updating if we enable it.
                    check!(!FlagValues::FAST_MAP_UPDATE.to_value(), c"!v8_flags.fast_map_update");
                    let maybe_map = MapUpdater::try_update_no_lock(
                        self.isolate(),
                        map.object().deref(),
                        ConcurrencyMode::Concurrent,
                    );
                    if maybe_map.base.base.base.base.base.has_value() {
                        let maybe_updated_ref =
                            try_make_ref::<_, MapRef>(self.p(), *maybe_map.value_mut(), Flags::<u32, u32, u32>::new());
                        if !maybe_updated_ref.has_value() {
                            return;
                        }
                        map = maybe_updated_ref.value();
                    } else {
                        // Couldn't update the deprecated map.
                        return;
                    }
                    if !map.is_migration_target() {
                        // Maps are marked as migration targets only when an object
                        // migrates, so it's possible to have a deprecated map whose updated
                        // counterpart is not a migration target.
                        *has_deprecated_map_without_migration_target.m() = true;
                    }
                }
                if map.is_abandoned_prototype_map() {
                    return;
                }
                maps.push_back_copy(map.p());
                let mut handler = OptionalObjectRef::new();
                if !handler_obj.is_null() {
                    handler = try_make_ref_object(
                        self.p(),
                        handler_obj.object().deref_object(),
                        Flags::<u32, u32, u32>::new(),
                    );
                }
                handlers.push_back_copy(handler.p());
            }
        });
        let name: OptionalNameRef = if static_name.has_value() { static_name } else { self.get_name_feedback(nexus) };
        if matches!(nexus.ic_state(), InlineCacheState::MEGADOM) {
            // DCHECK(maps.empty());
            let maybe_handler = nexus.extract_mega_dom_handler();
            if maybe_handler.is_null() {
                return self.new_insufficient_feedback(kind);
            }
            let mut handler =
                <DirectHandle<MegaDomHandler>>::from_handle(
                    cast::<MegaDomHandler, Object, _, Handle_2<MegaDomHandler>>(maybe_handler.object()),
                );
            if handler.accessor(ACQUIRE_LOAD).is_cleared_weak() {
                return self.new_insufficient_feedback(kind);
            }
            let info = make_ref_assume_memory_fence::<FunctionTemplateInfo, _, FunctionTemplateInfoRef>(
                self.p(),
                cast::<FunctionTemplateInfo, HeapObject, _, Tagged<FunctionTemplateInfo>>(
                    handler.accessor(ACQUIRE_LOAD).get_heap_object_weak(),
                ),
            );
            return self.zone().make_mega_dom_property_access_feedback(info, kind).cast();
        }
        if allow_homomorphic && matches!(nexus.ic_state(), InlineCacheState::HOMOMORPHIC) {
            // DCHECK(maps.empty());
            let mut handler = TaggedSmi::new();
            if !try_cast_tagged_smi::<MaybeObject>(nexus.get_feedback_extra(), handler.p()) {
                return self.new_insufficient_feedback(kind);
            }
            let mut feedback_object = TaggedHeapObject::new();
            if !nexus.get_feedback().get_heap_object_if_strong_weak(feedback_object.p()) {
                return self.new_insufficient_feedback(kind);
            }
            let homomorphic_array =
                make_ref_assume_memory_fence::<WeakHomomorphicFixedArray, _, WeakHomomorphicFixedArrayRef>(
                    self.p(),
                    cast::<WeakHomomorphicFixedArray, HeapObject, _, Tagged<WeakHomomorphicFixedArray>>(
                        feedback_object,
                    ),
                );
            return self
                .zone()
                .make_homomorphic_property_access_feedback(static_name.deref(), homomorphic_array, handler, kind)
                .cast();
        }
        // If no maps were found for a non-megamorphic access, then our maps died
        // and we should soft-deopt.
        if maps.empty()
            && !matches!(nexus.ic_state(), InlineCacheState::MEGAMORPHIC)
            && !matches!(nexus.ic_state(), InlineCacheState::HOMOMORPHIC)
        {
            return self.new_insufficient_feedback(kind);
        }
        if name.has_value() {
            // We rely on this invariant in JSGenericLowering.
            // DCHECK_IMPLIES(maps.empty(), nexus.ic_state() == InlineCacheState::MEGAMORPHIC || nexus.ic_state() ==
            //     InlineCacheState::HOMOMORPHIC);
            // DCHECK_EQ(maps.size(), handlers.size());
            if matches!(mode, AccessMode::Load)
                && maps.size() == 1
                && maps.index_mut(0).instance_type() == instance_types::JS_PROXY_TYPE
                && handlers.index_mut(0).has_value()
                && handlers.index_mut(0).value_object_ref().is_data_handler()
            {
                let data_handler = handlers.index_mut(0).value_object_ref().as_data_handler();
                if data_handler.is_fast_proxy_handler() {
                    let target_map_obj = data_handler.data(self.p(), LoadHandler::PROXY_TARGET_MAP_DATA_INDEX);
                    let handler_map_obj = data_handler.data(self.p(), LoadHandler::PROXY_HANDLER_MAP_DATA_INDEX);
                    let trap_method = data_handler.data(self.p(), LoadHandler::PROXY_TRAP_METHOD_DATA_INDEX);
                    let smi_handler = data_handler.data(self.p(), LoadHandler::PROXY_GET_SMI_HANDLER_DATA_INDEX);
                    if target_map_obj.has_value()
                        && target_map_obj.value_object_ref().is_map()
                        && handler_map_obj.has_value()
                        && handler_map_obj.value_object_ref().is_map()
                        && trap_method.has_value()
                        && trap_method.value_object_ref().is_js_function()
                        && smi_handler.has_value()
                        && smi_handler.value_object_ref().is_smi()
                    {
                        let target_map = target_map_obj.value_object_ref().as_map();
                        let handler_map = handler_map_obj.value_object_ref().as_map();
                        if !target_map.is_deprecated() && !handler_map.is_deprecated() {
                            let count_obj = data_handler.data(self.p(), LoadHandler::PROXY_COUNTER_DATA_INDEX);
                            // DCHECK(count_obj.has_value() && count_obj.value().is_smi());
                            let count = count_obj.value_object_ref().as_smi();
                            let invocation_count = nexus.vector().invocation_count_with_relaxed_load_tag(RELAXED_LOAD);
                            let frequency = count as f32 / invocation_count.max(1) as f32;
                            let object = self.zone();
                            let t = name.arrow();
                            let a = t.arrow().unpack_if_thin(self.p());
                            let p = maps.index_mut(0);
                            let a_2 = trap_method.deref_object_ref();
                            let a_3 = smi_handler.value_object_ref().as_smi();
                            return object
                                .make_proxy_feedback(a, *p, target_map, handler_map, a_2, a_3, frequency, kind)
                                .cast();
                        }
                    }
                }
            }
            self.zone()
                .make_named_access_feedback_optional_object_ref(
                    self.p(),
                    name.deref(),
                    maps.p(),
                    handlers.p(),
                    kind,
                    has_deprecated_map_without_migration_target,
                )
                .cast()
        } else if matches!(nexus.get_key_type(), IcCheckType::Element) && !maps.empty() {
            self.process_feedback_maps_for_element_access(
                maps.p(),
                Ptr::to(&mut KeyedAccessMode::from_nexus(nexus)),
                kind,
            )
            .cast()
        } else if nexus.is_one_map_many_names() && maps.size() == 1 {
            self.process_feedback_maps_for_keyed_property_access(
                maps.p(),
                Ptr::to(&mut KeyedAccessMode::from_nexus(nexus)),
                kind,
            )
            .cast()
        } else {
            // No actionable feedback.
            // DCHECK(maps.empty());
            rt::dcheck!(matches!(nexus.ic_state(), InlineCacheState::MEGAMORPHIC));
            // TODO(neis): Using ElementAccessFeedback here is kind of an abuse.
            self.zone()
                .make_element_access_feedback(self.zone(), Ptr::to(&mut KeyedAccessMode::from_nexus(nexus)), kind)
                .cast()
        }
    }

    pub unsafe fn read_feedback_for_global_access(
        &self,
        broker: Ptr<Self>,
        source: Ptr<FeedbackSource>,
    ) -> Ptr<ProcessedFeedback> {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                source.vector,
                source.slot,
                Ptr::to(&mut self.feedback_nexus_config())
            )
        );
        rt::dcheck!(
            matches!(nexus.kind(), FeedbackSlotKind::LoadGlobalInsideTypeof)
                || matches!(nexus.kind(), FeedbackSlotKind::LoadGlobalNotInsideTypeof)
                || matches!(nexus.kind(), FeedbackSlotKind::StoreGlobalSloppy)
                || matches!(nexus.kind(), FeedbackSlotKind::StoreGlobalStrict)
        );
        if nexus.is_uninitialized() {
            return self.new_insufficient_feedback(nexus.kind());
        }
        if !matches!(nexus.ic_state(), InlineCacheState::MONOMORPHIC) || nexus.get_feedback().is_cleared_weak() {
            return self.zone().make_global_access_feedback_feedback_slot_kind(nexus.kind()).cast();
        }
        let feedback_value = self
            .canonical_persistent_handle::<Object, _, Handle<Object>>(nexus.get_feedback().get_heap_object_or_smi());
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
                self.p(),
                self.target_native_context()
                    .script_context_table(broker)
                    .object()
                    .get_with_tag(script_context_index, ACQUIRE_LOAD),
            );
            let contents = context.get(broker, context_slot_index);
            if contents.has_value() {
                check!(!Ptr::to(&mut contents.arrow_object_ref()).arrow().is_tdz_hole(), c"!contents->IsTdzHole()");
            }
            // Lexical script-context const slots can be mutated via the debugger.
            let immutable = <BitField<bool, 30, 1>>::decode::<{ <BitField<bool, 30, 1>>::MASK_BOOL }>(number as u32)
                && !self.isolate().is_context_slot_not_assigned_unreliable();
            return self
                .zone()
                .make_global_access_feedback_context_ref(context, context_slot_index, immutable, nexus.kind())
                .cast();
        }
        check!(is_property_cell(feedback_value.deref_object()), c"IsPropertyCell(*feedback_value)");
        // The wanted name belongs (or did belong) to a property on the global
        // object and the feedback is the cell holding its value.
        self.zone()
            .make_global_access_feedback_property_cell_ref(
                make_ref_assume_memory_fence_handle(
                    self.p(),
                    cast::<PropertyCell, Object, _, Handle_2<PropertyCell>>(feedback_value),
                ),
                nexus.kind(),
            )
            .cast()
    }

    pub unsafe fn read_feedback_for_binary_operation(&self, source: Ptr<FeedbackSource>) -> Ptr<ProcessedFeedback> {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                source.vector,
                source.slot,
                Ptr::to(&mut self.feedback_nexus_config())
            )
        );
        if nexus.is_uninitialized() {
            return self.new_insufficient_feedback(nexus.kind());
        }
        let hint = nexus.get_binary_operation_feedback();
        rt::dcheck!(!matches!(hint, BinaryOperationHint::None)); // Not uninitialized.
        self.zone().make_binary_operation_feedback(hint, nexus.kind()).cast()
    }

    pub unsafe fn read_feedback_for_type_of(&self, source: Ptr<FeedbackSource>) -> Ptr<ProcessedFeedback> {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                source.vector,
                source.slot,
                Ptr::to(&mut self.feedback_nexus_config())
            )
        );
        if nexus.is_uninitialized() {
            return self.new_insufficient_feedback(nexus.kind());
        }
        self.zone().make_type_of_op_feedback(nexus.get_type_of_feedback(), nexus.kind()).cast()
    }

    pub unsafe fn read_feedback_for_compare_operation(&self, source: Ptr<FeedbackSource>) -> Ptr<ProcessedFeedback> {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                source.vector,
                source.slot,
                Ptr::to(&mut self.feedback_nexus_config())
            )
        );
        if nexus.is_uninitialized() {
            return self.new_insufficient_feedback(nexus.kind());
        }
        let hint = nexus.get_compare_operation_feedback();
        rt::dcheck!(!matches!(hint, CompareOperationHint::None)); // Not uninitialized.
        self.zone().make_compare_operation_feedback(hint, nexus.kind()).cast()
    }

    pub unsafe fn read_feedback_for_for_in(&self, source: Ptr<FeedbackSource>) -> Ptr<ProcessedFeedback> {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                source.vector,
                source.slot,
                Ptr::to(&mut self.feedback_nexus_config())
            )
        );
        if nexus.is_uninitialized() {
            return self.new_insufficient_feedback(nexus.kind());
        }
        let hint = nexus.get_for_in_feedback();
        rt::dcheck!(!matches!(hint, ForInHint::None)); // Not uninitialized.
        self.zone().make_for_in_feedback(hint, nexus.kind()).cast()
    }

    pub unsafe fn read_feedback_for_instance_of(&self, source: Ptr<FeedbackSource>) -> Ptr<ProcessedFeedback> {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                source.vector,
                source.slot,
                Ptr::to(&mut self.feedback_nexus_config())
            )
        );
        if nexus.is_uninitialized() {
            return self.new_insufficient_feedback(nexus.kind());
        }
        let mut optional_constructor = OptionalJSObjectRef::new();
        let maybe_constructor = nexus.get_constructor_feedback();
        let mut constructor = <DirectHandle<JSObject>>::new();
        if maybe_constructor.to_handle(constructor.p()) {
            // Written by generated code so this needs TryMakeRef.
            optional_constructor =
                try_make_ref::<_, JSObjectRef>(self.p(), constructor.deref(), Flags::<u32, u32, u32>::new());
        }
        self.zone().make_instance_of_feedback(optional_constructor, nexus.kind()).cast()
    }

    pub unsafe fn read_feedback_for_jump_loop(&self, source: Ptr<FeedbackSource>) -> Ptr<ProcessedFeedback> {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                source.vector,
                source.slot,
                Ptr::to(&mut self.feedback_nexus_config())
            )
        );
        if nexus.is_uninitialized() {
            return self.new_insufficient_feedback(nexus.kind());
        }
        let mode = nexus.get_speculation_mode();
        self.zone().make_jump_loop_feedback(mode, nexus.kind()).cast()
    }

    /// Bottleneck FeedbackNexus access here, for storage in the broker
    /// or on-the-fly usage elsewhere in the compiler.
    pub unsafe fn read_feedback_for_array_or_object_literal(
        &self,
        source: Ptr<FeedbackSource>,
    ) -> Ptr<ProcessedFeedback> {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                source.vector,
                source.slot,
                Ptr::to(&mut self.feedback_nexus_config())
            )
        );
        if nexus.is_uninitialized() {
            return self.new_insufficient_feedback(nexus.kind());
        }
        let mut object = TaggedHeapObject::new();
        if !nexus.get_feedback().get_heap_object_with_result_weak(object.p()) {
            return self.new_insufficient_feedback(nexus.kind());
        }
        // Written by generated code so this needs TryMakeRef.
        let site = try_make_ref::<_, AllocationSiteRef>(
            self.p(),
            cast::<AllocationSite, HeapObject, _, Tagged<AllocationSite>>(object),
            Flags::<u32, u32, u32>::new(),
        );
        if !site.has_value() {
            return self.new_insufficient_feedback(nexus.kind());
        }
        self.zone().make_literal_feedback(site.deref(), nexus.kind()).cast()
    }

    pub unsafe fn read_feedback_for_regexp_literal(&self, source: Ptr<FeedbackSource>) -> Ptr<ProcessedFeedback> {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                source.vector,
                source.slot,
                Ptr::to(&mut self.feedback_nexus_config())
            )
        );
        if nexus.is_uninitialized() {
            return self.new_insufficient_feedback(nexus.kind());
        }
        let mut object = TaggedHeapObject::new();
        if !nexus.get_feedback().get_heap_object_with_result_weak(object.p()) {
            return self.new_insufficient_feedback(nexus.kind());
        }
        let boilerplate =
            make_ref_assume_memory_fence::<RegExpBoilerplateDescription, _, RegExpBoilerplateDescriptionRef>(
                self.p(),
                cast::<RegExpBoilerplateDescription, HeapObject, _, Tagged<RegExpBoilerplateDescription>>(object),
            );
        self.zone().make_regexp_literal_feedback(boilerplate, nexus.kind()).cast()
    }

    pub unsafe fn read_feedback_for_template_object(&self, source: Ptr<FeedbackSource>) -> Ptr<ProcessedFeedback> {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                source.vector,
                source.slot,
                Ptr::to(&mut self.feedback_nexus_config())
            )
        );
        if nexus.is_uninitialized() {
            return self.new_insufficient_feedback(nexus.kind());
        }
        let mut object = TaggedHeapObject::new();
        if !nexus.get_feedback().get_heap_object_with_result_weak(object.p()) {
            return self.new_insufficient_feedback(nexus.kind());
        }
        // Written by generated code so this needs TryMakeRef.
        let array = try_make_ref::<_, JSArrayRef>(
            self.p(),
            cast::<JSArray, HeapObject, _, Tagged<JSArray>>(object),
            Flags::<u32, u32, u32>::new(),
        );
        if !array.has_value() {
            return self.new_insufficient_feedback(nexus.kind());
        }
        self.zone().make_template_object_feedback(array.deref(), nexus.kind()).cast()
    }

    pub unsafe fn read_feedback_for_call(&self, source: Ptr<FeedbackSource>) -> Ptr<ProcessedFeedback> {
        rt::local!(
            nexus = FeedbackNexus::construct_with_vector(
                source.vector,
                source.slot,
                Ptr::to(&mut self.feedback_nexus_config())
            )
        );
        if nexus.is_uninitialized() {
            return self.new_insufficient_feedback(nexus.kind());
        }
        let mut target_ref = OptionalHeapObjectRef::new();
        let maybe_target = nexus.get_feedback();
        let mut target_object = TaggedHeapObject::new();
        // Eval mutates the context on the function, so block specializing for
        // these functions to avoid accidentally inlining the context as a
        // constant.
        if maybe_target.get_heap_object_with_result_weak(target_object.p())
            && (!is_js_function_heap_object(target_object)
                || cast::<JSFunction, HeapObject, _, Tagged<JSFunction>>(target_object)
                    .shared()
                    .function_literal_id(RELAXED_LOAD)
                    != 0)
        {
            target_ref = try_make_ref_heap_object(self.p(), target_object, Flags::<u32, u32, u32>::new());
        }
        let frequency = nexus.compute_call_frequency();
        let mode = nexus.get_speculation_mode();
        let mut content = CallFeedbackContent::Target;
        if target_ref.has_value() && Ptr::to(&mut target_ref.arrow()).arrow().map(self.p()).is_callable() {
            // DCHECK(target_ref->is_js_function() || target_ref->is_js_bound_function());
            content = nexus.get_call_feedback_content();
        }
        self.zone().make_call_feedback(target_ref, frequency, mode, content, nexus.kind()).cast()
    }

    /// Binary, comparison and for-in hints can be fully expressed via
    /// an enum. Insufficient feedback is signaled by <Hint enum>::kNone.
    pub unsafe fn get_feedback_for_binary_operation(&self, source: Ptr<FeedbackSource>) -> BinaryOperationHint {
        let feedback = self.process_feedback_for_binary_operation(source);
        if feedback.is_insufficient() { BinaryOperationHint::None } else { feedback.as_binary_operation().value() }
    }

    pub unsafe fn get_feedback_for_type_of(&self, source: Ptr<FeedbackSource>) -> TypeOfFeedbackResult {
        let feedback = self.process_feedback_for_type_of(source);
        if feedback.is_insufficient() { TypeOfFeedback::NONE } else { feedback.as_type_of().value() }
    }

    pub unsafe fn get_feedback_for_compare_operation(&self, source: Ptr<FeedbackSource>) -> CompareOperationHint {
        let feedback = self.process_feedback_for_compare_operation(source);
        if feedback.is_insufficient() { CompareOperationHint::None } else { feedback.as_compare_operation().value() }
    }

    pub unsafe fn get_feedback_for_for_in(&self, source: Ptr<FeedbackSource>) -> ForInHint {
        let feedback = self.process_feedback_for_for_in(source);
        if feedback.is_insufficient() { ForInHint::None } else { feedback.as_for_in().value() }
    }

    pub unsafe fn get_feedback_for_jump_loop(&self, source: Ptr<FeedbackSource>) -> SpeculationMode {
        let feedback = self.process_feedback_for_jump_loop(source);
        if feedback.is_insufficient() { SpeculationMode::AllowSpeculation } else { feedback.as_jump_loop().value() }
    }

    pub unsafe fn get_feedback_for_array_or_object_literal(
        &self,
        source: Ptr<FeedbackSource>,
    ) -> Ptr<ProcessedFeedback> {
        if self.has_feedback(source) {
            return self.get_feedback(source);
        }
        let feedback = self.read_feedback_for_array_or_object_literal(source);
        self.set_feedback(source, feedback);
        feedback
    }

    pub unsafe fn get_feedback_for_regexp_literal(&self, source: Ptr<FeedbackSource>) -> Ptr<ProcessedFeedback> {
        if self.has_feedback(source) {
            return self.get_feedback(source);
        }
        let feedback = self.read_feedback_for_regexp_literal(source);
        self.set_feedback(source, feedback);
        feedback
    }

    pub unsafe fn get_feedback_for_template_object(&self, source: Ptr<FeedbackSource>) -> Ptr<ProcessedFeedback> {
        if self.has_feedback(source) {
            return self.get_feedback(source);
        }
        let feedback = self.read_feedback_for_template_object(source);
        self.set_feedback(source, feedback);
        feedback
    }

    pub unsafe fn process_feedback_for_type_of(&self, source: Ptr<FeedbackSource>) -> Ptr<ProcessedFeedback> {
        if self.has_feedback(source) {
            return self.get_feedback(source);
        }
        let feedback = self.read_feedback_for_type_of(source);
        self.set_feedback(source, feedback);
        feedback
    }

    pub unsafe fn process_feedback_for_binary_operation(&self, source: Ptr<FeedbackSource>) -> Ptr<ProcessedFeedback> {
        if self.has_feedback(source) {
            return self.get_feedback(source);
        }
        let feedback = self.read_feedback_for_binary_operation(source);
        self.set_feedback(source, feedback);
        feedback
    }

    pub unsafe fn process_feedback_for_compare_operation(&self, source: Ptr<FeedbackSource>) -> Ptr<ProcessedFeedback> {
        if self.has_feedback(source) {
            return self.get_feedback(source);
        }
        let feedback = self.read_feedback_for_compare_operation(source);
        self.set_feedback(source, feedback);
        feedback
    }

    pub unsafe fn process_feedback_for_for_in(&self, source: Ptr<FeedbackSource>) -> Ptr<ProcessedFeedback> {
        if self.has_feedback(source) {
            return self.get_feedback(source);
        }
        let feedback = self.read_feedback_for_for_in(source);
        self.set_feedback(source, feedback);
        feedback
    }

    pub unsafe fn get_feedback_for_property_access(
        &self,
        source: Ptr<FeedbackSource>,
        mode: AccessMode,
        static_name: OptionalNameRef,
        allow_homomorphic: bool,
    ) -> Ptr<ProcessedFeedback> {
        if self.has_feedback(source) {
            return self.get_feedback(source);
        }
        let feedback = self.read_feedback_for_property_access(source, mode, static_name, allow_homomorphic);
        self.set_feedback(source, feedback);
        feedback
    }

    pub unsafe fn get_feedback_for_instance_of(&self, source: Ptr<FeedbackSource>) -> Ptr<ProcessedFeedback> {
        if self.has_feedback(source) {
            return self.get_feedback(source);
        }
        let feedback = self.read_feedback_for_instance_of(source);
        self.set_feedback(source, feedback);
        feedback
    }

    pub unsafe fn process_feedback_for_jump_loop(&self, source: Ptr<FeedbackSource>) -> Ptr<ProcessedFeedback> {
        if self.has_feedback(source) {
            return self.get_feedback(source);
        }
        let feedback = self.read_feedback_for_jump_loop(source);
        self.set_feedback(source, feedback);
        feedback
    }

    pub unsafe fn get_feedback_for_call(&self, source: Ptr<FeedbackSource>) -> Ptr<ProcessedFeedback> {
        if self.has_feedback(source) {
            let feedback = self.get_feedback(source);
            if matches!(feedback.kind(), ProcessedFeedbackKind::Proxy) {
                let proxy = feedback.as_proxy();
                return self
                    .zone()
                    .make_call_feedback(
                        OptionalHeapObjectRef::from_ref_heap_object_ref(proxy.trap_method().as_heap_object()),
                        proxy.frequency(),
                        SpeculationMode::DisallowSpeculation,
                        CallFeedbackContent::Target,
                        FeedbackSlotKind::Call,
                    )
                    .cast();
            }
            return feedback;
        }
        let feedback = self.read_feedback_for_call(source);
        self.set_feedback(source, feedback);
        feedback
    }

    pub unsafe fn get_feedback_for_global_access(&self, source: Ptr<FeedbackSource>) -> Ptr<ProcessedFeedback> {
        if self.has_feedback(source) {
            return self.get_feedback(source);
        }
        let feedback = self.read_feedback_for_global_access(self.p(), source);
        self.set_feedback(source, feedback);
        feedback
    }

    pub unsafe fn process_feedback_maps_for_keyed_property_access(
        &self,
        maps: Ptr<ZoneVector<MapRef>>,
        keyed_mode: Ptr<KeyedAccessMode>,
        slot_kind: FeedbackSlotKind,
    ) -> Ptr<ElementAccessFeedback> {
        // DCHECK_EQ(maps.size(), 1);
        // DCHECK(keyed_mode.string_keys());
        let result = self.zone().make_element_access_feedback(self.zone(), keyed_mode, slot_kind);
        result.add_group(Ptr::to(&mut ZoneVector::with_size_and_def(1, *maps.index_mut(0), self.zone())));
        result
    }

    pub unsafe fn process_feedback_maps_for_element_access(
        &self,
        maps: Ptr<ZoneVector<MapRef>>,
        keyed_mode: Ptr<KeyedAccessMode>,
        slot_kind: FeedbackSlotKind,
    ) -> Ptr<ElementAccessFeedback> {
        // DCHECK(!maps.empty());
        // DCHECK(!keyed_mode.string_keys());
        // Collect possible transition targets.
        rt::object!(MapHandles, possible_transition_targets = MapHandles::construct::<Isolate>(self.isolate()));
        possible_transition_targets.reserve(maps.size());
        for map in rt::each(maps.begin_mut(), maps.end_mut()) {
            if map.can_inline_element_access()
                && is_fast_elements_kind(map.elements_kind())
                && get_initial_fast_elements_kind() != map.elements_kind()
            {
                possible_transition_targets.push_back(<DirectHandle<Map>>::from_handle(map.object()));
            }
        }
        rt::object!(transition_groups = ZoneMapMapRefZoneVector::construct(self.zone()));
        // Separate the actual receiver maps and the possible transition sources.
        for map in rt::values(maps.begin_mut(), maps.end_mut()) {
            let mut transition_target = <Tagged<Map>>::new();
            // Don't generate elements kind transitions from stable maps.
            if !map.is_stable() {
                // The lock is needed for unused_property_fields (called deep inside
                // find_elements_kind_transitioned_map).
                rt::object!(mumd_scope = MapUpdaterGuardIfNeeded::construct(self.p()));
                transition_target = map.object().find_elements_kind_transitioned_map(
                    self.isolate(),
                    span::<DirectHandle<Map>>::from_value_map_handles(possible_transition_targets),
                    ConcurrencyMode::Concurrent,
                );
            }
            if transition_target.base.is_null() {
                let mut group = ZoneVector::with_size_and_def(1, map, self.zone());
                rt::local!(t, pair<MapRef, ZoneVector<MapRef>>);
                MapMapRefZoneVector::insert_pair_3(&*transition_groups, {
                    t.construct_with_u1_map_ref(map, group.p());
                    t
                });
            } else {
                let target = make_ref_assume_memory_fence::<Map, _, MapRef>(self.p(), transition_target);
                let mut new_group = ZoneVector::with_size_and_def(1, target, self.zone());
                let actual_group: Ptr<ZoneVector<MapRef>> = {
                    rt::local!(t, pair<MapRef, ZoneVector<MapRef>>);
                    MapMapRefZoneVector::insert_pair_3(&*transition_groups, {
                        t.construct_with_u1_map_ref(target, new_group.p());
                        t
                    })
                    .first
                    .second
                    .p()
                };
                actual_group.push_back_copy(map.p());
            }
        }
        let result = self.zone().make_element_access_feedback(self.zone(), keyed_mode, slot_kind);
        let begin = MapMapRefZoneVector::begin_mut(&*transition_groups);
        let end = MapMapRefZoneVector::end_mut(&*transition_groups);
        while ne(begin, end) {
            let entry = begin.deref();
            result.add_group(entry.second.p());
            begin.inc();
        }
        check!(!result.transition_groups().empty(), c"!result->transition_groups().empty()");
        result
    }
}

impl ElementAccessFeedback {
    pub unsafe fn add_group(&self, group: Ptr<ZoneVector<MapRef>>) {
        check!(!group.empty(), c"!group.empty()");
        self.transition_groups.push_back_map_ref(group);
    }
}

impl JSHeapBroker {
    pub unsafe fn get_name_feedback(&self, nexus: Ptr<FeedbackNexus>) -> OptionalNameRef {
        let raw_name = nexus.get_name();
        if raw_name.base.is_null() {
            return OptionalNameRef::from_nullopt_t(NULLOPT);
        }
        OptionalNameRef::from_ref_name_ref(make_ref_assume_memory_fence::<Name, _, _>(self.p(), raw_name))
    }

    pub unsafe fn get_property_access_info(
        &self,
        ret: Ptr<PropertyAccessInfo>,
        map: MapRef,
        name: NameRef,
        access_mode: AccessMode,
        handler: OptionalObjectRef,
    ) {
        rt::dcheck!(!self.dependencies.is_null());
        // Only include handler in the cache key for dictionary map loads.
        // For everything else, the handler doesn't affect the resulting
        // PropertyAccessInfo, and including it would cause a cache explosion.
        let cache_handler: OptionalObjectRef = if map.is_dictionary_map() && matches!(access_mode, AccessMode::Load) {
            handler
        } else {
            OptionalObjectRef::from_nullopt_t(NULLOPT)
        };
        let mut target = PropertyAccessTarget { map, name, mode: access_mode, handler: cache_handler };
        let it = self.property_access_infos.find_mut_3(target.p());
        if !unordered_map::eq(it, self.property_access_infos.end_mut()) {
            ret.construct_copy(it.second.p());
            return;
        }
        rt::local!(factory = AccessInfoFactory::construct(self.p(), self.zone()));
        factory.compute_property_access_info(ret, map, name, access_mode, handler);
        if self.tracing_enabled() && V8_FLAGS.trace_heap_broker_verbose.to_value() {
            rt::object!(t = StdoutStream::construct());
            rt::object!(string, t_2 = self.trace());
            shl_4(
                shl_map_ref(
                    shl::<_, 9>(
                        shl_name_ref(
                            shl::<_, 14>(
                                shl_3(
                                    shl::<_, 32>(
                                        shl_string_2(t, t_2),
                                        Ptr::new(rt::literal(b"Storing PropertyAccessInfo for \0")),
                                    ),
                                    access_mode,
                                ),
                                Ptr::new(rt::literal(b" of property \0")),
                            ),
                            name,
                        ),
                        Ptr::new(rt::literal(b" on map \0")),
                    ),
                    map,
                ),
                b'\n' as i8,
            );
        }
        rt::local!(t, pair<PropertyAccessTarget, PropertyAccessInfo>);
        self.property_access_infos.insert({
            t.construct_with_u1(target.p(), ret);
            t
        });
    }
}

impl ProcessedFeedback {
    pub unsafe fn as_type_of(&self) -> Ptr<TypeOfOpFeedback> {
        let _cmp = matches!(self.kind(), ProcessedFeedbackKind::TypeOf);
        rt::check!(_cmp, v8_fatal, c"kTypeOf == kind()");
        self.p().cast()
    }

    pub unsafe fn as_binary_operation(&self) -> Ptr<BinaryOperationFeedback> {
        let _cmp = matches!(self.kind(), ProcessedFeedbackKind::BinaryOperation);
        rt::check!(_cmp, v8_fatal, c"kBinaryOperation == kind()");
        self.p().cast()
    }

    pub unsafe fn as_call(&self) -> Ptr<CallFeedback> {
        let _cmp = matches!(self.kind(), ProcessedFeedbackKind::Call);
        rt::check!(_cmp, v8_fatal, c"kCall == kind()");
        self.p().cast()
    }

    pub unsafe fn as_compare_operation(&self) -> Ptr<CompareOperationFeedback> {
        let _cmp = matches!(self.kind(), ProcessedFeedbackKind::CompareOperation);
        rt::check!(_cmp, v8_fatal, c"kCompareOperation == kind()");
        self.p().cast()
    }

    pub unsafe fn as_element_access(&self) -> Ptr<ElementAccessFeedback> {
        let _cmp = matches!(self.kind(), ProcessedFeedbackKind::ElementAccess);
        rt::check!(_cmp, v8_fatal, c"kElementAccess == kind()");
        self.p().cast()
    }

    pub unsafe fn as_for_in(&self) -> Ptr<ForInFeedback> {
        let _cmp = matches!(self.kind(), ProcessedFeedbackKind::ForIn);
        rt::check!(_cmp, v8_fatal, c"kForIn == kind()");
        self.p().cast()
    }

    pub unsafe fn as_global_access(&self) -> Ptr<GlobalAccessFeedback> {
        let _cmp = matches!(self.kind(), ProcessedFeedbackKind::GlobalAccess);
        rt::check!(_cmp, v8_fatal, c"kGlobalAccess == kind()");
        self.p().cast()
    }

    pub unsafe fn as_instance_of(&self) -> Ptr<InstanceOfFeedback> {
        let _cmp = matches!(self.kind(), ProcessedFeedbackKind::InstanceOf);
        rt::check!(_cmp, v8_fatal, c"kInstanceOf == kind()");
        self.p().cast()
    }

    pub unsafe fn as_jump_loop(&self) -> Ptr<JumpLoopFeedback> {
        let _cmp = matches!(self.kind(), ProcessedFeedbackKind::JumpLoop);
        rt::check!(_cmp, v8_fatal, c"kJumpLoop == kind()");
        self.p().cast()
    }

    pub unsafe fn as_named_access(&self) -> Ptr<NamedAccessFeedback> {
        let _cmp = matches!(self.kind(), ProcessedFeedbackKind::NamedAccess);
        rt::check!(_cmp, v8_fatal, c"kNamedAccess == kind()");
        self.p().cast()
    }

    pub unsafe fn as_proxy(&self) -> Ptr<ProxyFeedback> {
        let _cmp = matches!(self.kind(), ProcessedFeedbackKind::Proxy);
        rt::check!(_cmp, v8_fatal, c"kProxy == kind()");
        self.p().cast()
    }

    pub unsafe fn as_homomorphic_property_access(&self) -> Ptr<HomomorphicPropertyAccessFeedback> {
        let _cmp = matches!(self.kind(), ProcessedFeedbackKind::HomomorphicPropertyAccess);
        rt::check!(_cmp, v8_fatal, c"kHomomorphicPropertyAccess == kind()");
        self.p().cast()
    }

    pub unsafe fn as_mega_dom_property_access(&self) -> Ptr<MegaDOMPropertyAccessFeedback> {
        let _cmp = matches!(self.kind(), ProcessedFeedbackKind::MegaDOMPropertyAccess);
        rt::check!(_cmp, v8_fatal, c"kMegaDOMPropertyAccess == kind()");
        self.p().cast()
    }

    pub unsafe fn as_literal(&self) -> Ptr<LiteralFeedback> {
        let _cmp = matches!(self.kind(), ProcessedFeedbackKind::Literal);
        rt::check!(_cmp, v8_fatal, c"kLiteral == kind()");
        self.p().cast()
    }

    pub unsafe fn as_regexp_literal(&self) -> Ptr<RegExpLiteralFeedback> {
        let _cmp = matches!(self.kind(), ProcessedFeedbackKind::RegExpLiteral);
        rt::check!(_cmp, v8_fatal, c"kRegExpLiteral == kind()");
        self.p().cast()
    }

    pub unsafe fn as_template_object(&self) -> Ptr<TemplateObjectFeedback> {
        let _cmp = matches!(self.kind(), ProcessedFeedbackKind::TemplateObject);
        rt::check!(_cmp, v8_fatal, c"kTemplateObject == kind()");
        self.p().cast()
    }
}
