// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/heap-snapshot-generator.cc, src/profiler/heap-snapshot-generator.h

use crate::instance_types;
use crate::imports::strcmp;
use crate::include::{v8_context, v8_internal, v8_isolate, v8_profiler};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_data::Data;
use crate::include::v8_internal::{
    ANY_FOREIGN_EXTERNAL_POINTER_TAG_RANGE, ANY_MANAGED_EXTERNAL_POINTER_TAG_RANGE, ManagedTypeId, NULL_ADDRESS,
};
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{ExternalStringResourceBase, SharedMemoryUsageRecorder};
use crate::include::v8_profiler::{
    ActivityControl, ControlOption, EmbedderGraph, EmbedderGraphNode, HeapProfilerContextNameResolver, HeapStatsUpdate,
    NodeDetachedness, OutputStream, WriteResult,
};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::bit_reference::__bit_reference;
use crate::lib::deque::{__deque_iterator, deque, eq, eq_2};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::hash_table::{HashNodeUsizeVoid_2, __hash_iterator};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, sub_wrap_iter_ptr_ptr};
use crate::lib::memory::{Delete, NewWithEntryIndex, UniquePtrArray_2, allocator, default_delete, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::span::span;
use crate::lib::string::{strchr_str, string};
use crate::lib::string_view::string_view;
use crate::lib::type_traits::CallWithRet;
use crate::lib::unordered_map::{
    UnorderedMapI32SmallVector, UnorderedMapNativeContextTagInfo, UnorderedMapUsizeVoid_2, UnorderedMapVoidUsize,
    __hash_map_iterator, unordered_map,
};
use crate::lib::unordered_set::UnorderedSetNativeContext;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorContextPair, VectorEmbedderGraphNode, VectorScriptHandle, vector};
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::api::api::Utils;
use crate::src::ast::ast::{FunctionLiteral, UnresolvedNext, VariableProxy};
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::strong_alias;
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_3, BIT_FIELD_MASK_4, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_48,
    BitField,
};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::GCFlags;
use crate::src::base::hashmap::{
    CustomMatcherHashMap, DEFAULT_HASH_MAP_CAPACITY, DefaultAllocationPolicy, HashMap,
    TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy,
    TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy,
};
use crate::src::base::logging::{check, cmp_eq_impl_i32_2, unreachable, v8_fatal};
use crate::src::base::numerics::safe_conversions::{SATURATE_FAST_OP_IS_SUPPORTED_2, SaturateFastOp, saturated_cast};
use crate::src::base::numerics::safe_conversions_impl::DstRangeRelationToSrcRangeImplSigned;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strings::sn_print_f;
use crate::src::base::strong_alias::{JSDispatchHandle, ReportStatisticsMode, SafeHeapObjectSize};
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator, UnresolvedList};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::array_vector;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::reloc_info::{RelocInfo, RelocIterator, RelocIteratorBase};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ACQUIRE_LOAD, GarbageCollectionReason, HeapObjectReferenceType, NULL_JS_DISPATCH_HANDLE, PtrComprCageBase,
    RELAXED_LOAD, SYSTEM_POINTER_SIZE, TAGGED_SIZE, TrustedPointerMode, WhereToStart,
};
use crate::src::common::ptr_compr::{DecompressTagged, ExternalCodeCompressionScheme, TrustedSpaceCompressionScheme};
use crate::src::copies::base::logging::cmp_le_impl_compressed_maybe_object_slot;
use crate::src::copies::lib::algorithm::sort_with_comp_variable;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged, handle};
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::combined_heap::CombinedHeapObjectIterator;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::cppgc_js::cpp_snapshot::CppGraphBuilder;
use crate::src::heap::heap::{
    CompleteSweepingReason, EmbedderStackStateOrigin, EmbedderStackStateScope, GCFlag, Heap, HeapObjectsFiltering,
    IterateRootsMode, SkipRoot,
};
use crate::src::heap::heap_layout::{HeapLayout, TrustedHeapLayout};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::safepoint::{GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE, SafepointScope};
use crate::src::heap::visit_object::visit_object;
use crate::src::numbers::conversions::{double_to_string_view, int_to_string_view};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::{heap_object, map, objects, scope_info, script};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{CastTraitsImpl, cast, checked_cast, is, trusted_cast};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind_to_string};
use crate::src::objects::compressed_slots::{
    CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot, OffHeapCompressedObjectSlot,
    OffHeapObjectSlot, ProtectedMaybeObjectSlot, ProtectedPointerSlot,
};
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
use crate::src::objects::deoptimization_data::DeoptimizationData;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{
    Dictionary, GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape, NumberDictionary,
    NumberDictionaryShape,
};
use crate::src::objects::elements_kind::elements_kind_to_string;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, TrustedFixedArray, WeakArrayList, WeakFixedArray};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::hash_table::{
    ELEMENTS_START_INDEX, ENTRY_KEY_INDEX, ENTRY_SIZE, EphemeronHashTable, EphemeronHashTableShape, HashTable,
    HashTableBase, ObjectHashTableBase,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, is_accessor_info_heap_object, is_accessor_pair, is_accessor_pair_heap_object,
    is_allocation_site_heap_object, is_array_boilerplate_description_heap_object, is_cell_heap_object,
    is_code_heap_object, is_cons_string, is_context_heap_object, is_cpp_gc_managed_base_heap_object,
    is_cpp_heap_external_object_heap_object, is_descriptor_array_heap_object, is_ephemeron_hash_table,
    is_external_one_byte_string_heap_object, is_external_string_heap_object, is_feedback_cell_heap_object,
    is_feedback_vector_heap_object, is_fixed_array_exact, is_fixed_array_exact_heap_object, is_fixed_array_heap_object,
    is_function_template_info, is_heap_number_heap_object, is_js_api_wrapper_object, is_js_array_buffer_heap_object,
    is_js_array_buffer_view_heap_object, is_js_array_heap_object, is_js_bound_function_heap_object,
    is_js_disposable_stack_base, is_js_finalization_registry, is_js_function_heap_object,
    is_js_generator_object_heap_object, is_js_global_object_heap_object, is_js_global_proxy_heap_object,
    is_js_map_heap_object, is_js_object_heap_object, is_js_promise_heap_object, is_js_receiver_heap_object,
    is_js_set_heap_object, is_js_weak_map_heap_object, is_js_weak_ref_heap_object, is_js_weak_set_heap_object,
    is_map_heap_object, is_name_dictionary, is_native_context_heap_object, is_number_dictionary,
    is_property_cell_heap_object, is_prototype_info_heap_object, is_regexp_boilerplate_description_heap_object,
    is_scope_info_heap_object, is_script_heap_object, is_shared_function_info_heap_object,
    is_sliced_string_heap_object, is_string_heap_object, is_symbol_heap_object, is_thin_string_heap_object,
    is_tuple2_heap_object, is_wasm_array_heap_object, is_wasm_custom_map_heap_object,
    is_wasm_instance_object_heap_object, is_wasm_module_object_heap_object, is_wasm_struct_heap_object,
    is_wasm_type_info, is_weak_array_list_heap_object, is_weak_cell, is_weak_fixed_array_heap_object,
};
use crate::src::objects::instance_type::{
    is_allocation_site, is_any_wasm_object_map, is_array_boilerplate_description, is_bigint, is_byte_array,
    is_bytecode_array, is_bytecode_wrapper, is_closure_feedback_cell_array, is_code, is_code_wrapper, is_context,
    is_context_map, is_cpp_gc_managed_base, is_cpp_heap_external_object, is_descriptor_array, is_enum_cache,
    is_feedback_cell, is_feedback_metadata, is_feedback_vector, is_fixed_array, is_fixed_double_array, is_foreign,
    is_heap_number, is_instruction_stream, is_interpreter_data, is_js_bound_function, is_js_function,
    is_js_global_object, is_js_global_proxy, is_js_object, is_js_object_map, is_js_regexp, is_load_handler, is_map,
    is_native_context, is_object_boilerplate_description, is_oddball, is_preparse_data, is_prototype_info,
    is_regexp_boilerplate_description, is_scope_info, is_script, is_shared_function_info, is_store_handler, is_string,
    is_symbol, is_template_object_description, is_transition_array, is_turbofan_type, is_uncompiled_data,
    is_wasm_object,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView};
use crate::src::objects::js_collection::{JSCollection, JSMap, JSSet, JSWeakCollection, JSWeakMap, JSWeakSet};
use crate::src::objects::js_disposable_stack::JSDisposableStackBase;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSFunctionWithPrototype};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSWeakRef, WeakCell};
use crate::src::objects::literal_objects::{ArrayBoilerplateDescription, RegExpBoilerplateDescription};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedBase, CppGCManagedWrapper, TypeIdForManaged};
use crate::src::objects::managed_type_id::to_string;
use crate::src::objects::map::{Map, is_meta_map};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::{is_heap_object, is_smi_object};
use crate::src::objects::objects::{
    CastTraitsBytecodeArray, CastTraitsCode, CastTraitsInstructionStream, CastTraitsTrustedFixedArray,
    CastTraitsWasmTrustedInstanceData, KeyEqualSafe, Object, ObjectHasher,
};
use crate::src::objects::objects_body_descriptors::InstructionStreamBodyDescriptor;
use crate::src::objects::oddball::{Oddball, Undefined};
use crate::src::objects::oddball_predicates::{
    is_any_hole, is_inaccessible, is_the_hole_object, is_the_hole_tagged, is_undefined_object, is_wasm_null_heap_object,
};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{PropertyKind, PropertyLocation};
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::{LocalNamesRange, LocalNamesRangeIterator, ScopeInfo};
use crate::src::objects::script::{
    OffsetFlag, Script, ScriptIterator, ScriptPositionInfo, ScriptType, to_string_compilation_kind,
    to_string_compilation_state,
};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{ExternalPointerSlot, FullObjectSlot, SLOT_DATA_SIZE_U32, SlotBase, TrustedPointerSlot};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ConsString, ExternalOneByteString, ExternalString, ExternalTwoByteString, InternalizedString, SlicedString, String,
    ThinString,
};
use crate::src::objects::struct_::{AccessorPair, Tuple2};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{JSPrototype, MaybeObject, Number, Union, UnionTransitionArray};
use crate::src::objects::visitors::{ObjectVisitor, ObjectVisitorWithCageBases, Root, RootVisitor, SyncTag};
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parsing::parse_program;
use crate::src::profiler::allocation_tracker::{
    AddressToTraceMap, AllocationTraceNode, AllocationTraceTree, AllocationTracker, AllocationTrackerFunctionInfo,
};
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::profiler::output_stream_writer::OutputStreamWriter;
use crate::src::profiler::strings_storage::StringsStorage;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable, get_read_only_roots, inc};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::utils::utils::{compute_address_hash, compute_pointer_hash, print_f};
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::names_provider::{CanonicalTypeNamesProvider, IndexAsComment};
use crate::src::wasm::string_builder::{StringBuilder, shl, shl_i8};
use crate::src::wasm::struct_types::{CanonicalStructType, StructTypeBase};
use crate::src::wasm::value_type::ValueKind;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::get_canonical_type_names_provider;
use crate::src::wasm::wasm_objects::{
    PROTECTED_FIELD_NAMES, PROTECTED_FIELD_OFFSETS, TAGGED_FIELD_NAMES, TAGGED_FIELD_OFFSETS, WasmArray, WasmCustomMap,
    WasmInstanceObject, WasmModuleObject, WasmStruct, WasmTrustedInstanceData, WasmTypeInfo,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapHeapEntryI32, FlatHashMapHeapEntryString, FlatHashMapHeapEntryU32, FlatHashMapPolicy,
    FlatHashMapPolicyBase,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetJSObject, FlatHashSetString};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorI32FlatHashMapPolicyHeapEntry, RawHashSetIteratorU32FlatHashMapPolicyHeapEntry,
    RawHashSetJSObject, RawHashSetObjectHasher, ne, raw_hash_set_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntrySourceLocation {
    pub entry_index: i32,
    pub script_entry_index: i32,
    pub script_id: i32,
    pub line: i32,
    pub col: i32,
}

impl EntrySourceLocation {
    #[inline]
    pub unsafe fn new(entry_index: i32, script_entry_index: i32, script_id: i32, line: i32, col: i32) -> Self {
        Self { entry_index, script_entry_index, script_id, line, col }
    }
}

rt::forward!(EntrySourceLocation as NewWithEntryIndex<i32, i32, i32, i32, i32>: new(entry_index: i32, script_entry_index: i32, script_id: i32, line: i32, col: i32) -> Self = Self::new);

/// Describes one scope of the scope tree of a script. Scopes are stored in one
/// flat vector in the snapshot, in pre-order of the scope tree. The tree
/// hierarchy is encoded through the depth of each scope.
///
/// The context variables declared by the scope and the uses of context
/// variables within the scope are stored in separate flat vectors in the
/// snapshot. Each scope owns the next scope_context_vars_count respectively
/// scope_uses_count entries of those vectors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceScopeInfo {
    /// The snapshot entry of the script this scope belongs to.
    pub script_entry: *mut HeapEntry,
    /// Scope id, unique within the script. Can be negative or zero.
    pub scope_id: i32,
    /// Depth within the scope tree of the script, the root scope has depth 0.
    pub depth: i32,
    pub scope_context_vars_count: u32,
    pub scope_uses_count: u32,
}

/// A use of a context-allocated variable: the variable is identified by the
/// scope that declares it together with its index in that scope's context.
/// Uses are collected per scope and stored in one flat vector in the snapshot,
/// see SourceScopeInfo::scope_uses_count.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceScopeUse {
    pub declaring_scope_id: i32,
    pub slot_index: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGraphEdge {
    pub bit_field: u32,
    pub to_entry: *mut HeapEntry,
    pub name: *const i8,
}

impl HeapGraphEdge {
    #[inline(always)]
    pub unsafe fn index_value(&self) -> *mut i32 { &raw const self.name as *mut i32 }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HeapGraphEdgeType {
    ContextVariable,
    Element,
    Property,
    Internal,
    Hidden,
    Shortcut,
    Weak,
}

impl HeapGraphEdgeType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::Weak as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl HeapGraphEdge {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> HeapGraphEdgeType {
        <BitField<HeapGraphEdgeType, 0, 3>>::decode((*this).bit_field)
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> i32 { *(*this).index_value() }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { (*this).name }

    #[inline]
    pub unsafe fn to(this: *const Self) -> *mut HeapEntry { (*this).to_entry }

    #[inline]
    pub unsafe fn from_index(this: *const Self) -> i32 {
        <BitField<i32, 3, 29>>::decode::<{ BIT_FIELD_MASK_3 }, { BIT_FIELD_SHIFT_3 }>((*this).bit_field)
    }
}

/// HeapEntry instances represent an entity from the heap (or a special
/// virtual node, e.g. root).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapEntry {
    pub type_and_index: u32,
    /// The count is used during the snapshot build phase,
    /// then it gets converted into the index by the |fill_children| function.
    pub children_count: u32,
    pub self_size_and_detachedness: usize,
    pub snapshot: *mut HeapSnapshot,
    pub name: *const i8,
    pub id: u32,
    /// id of allocation stack trace top node
    pub trace_node_id: u32,
}

impl HeapEntry {
    #[inline(always)]
    pub unsafe fn children_end_index(&self) -> *mut u32 { &raw const self.children_count as *mut u32 }
}
const _: () = assert!(HeapEntryType::NumTypes as i32 <= 1 << 4);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HeapEntryType {
    Hidden,
    Array,
    String,
    Object,
    Code,
    Closure,
    RegExp,
    HeapNumber,
    Native,
    Synthetic,
    ConsString,
    SlicedString,
    Symbol,
    BigInt,
    ObjectShape,
    NumTypes,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReferenceVerification {
    /// Verify that the reference can be found via marking, if verification is
    /// enabled.
    Verify,
    // Skip verifying that the reference can be found via marking, for any of
    // the following reasons:
    Ephemeron,
    OffHeapPointer,
    CustomWeakPointer,
}

impl HeapEntryType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::NumTypes as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl HeapEntry {
    #[inline]
    pub unsafe fn snapshot(this: *mut Self) -> *mut HeapSnapshot { (*this).snapshot }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> HeapEntryType {
        HeapEntryType::from_raw(BitField::<u32, 0, 4, u32>::decode::<
            { BitField::<u32, 0, 4, u32>::MASK_U32 },
            { BIT_FIELD_SHIFT_0 },
        >((*this).type_and_index))
    }

    #[inline]
    pub unsafe fn set_type(this: *mut Self, type_: HeapEntryType) {
        (*this).type_and_index = BitField::<u32, 0, 4, u32>::update_u32::<
            { BitField::<u32, 0, 4, u32>::MASK_U32 },
            { BitField::<u32, 0, 4, u32>::MAX },
            { BIT_FIELD_SHIFT_0 },
        >((*this).type_and_index, type_ as u32);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { (*this).name }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, name: *const i8) { (*this).name = name; }

    #[inline]
    pub unsafe fn id(this: *const Self) -> u32 { (*this).id }

    #[inline]
    pub unsafe fn self_size(this: *const Self) -> usize {
        BitField::<usize, 0, 48, usize>::decode::<{ BitField::<usize, 0, 48, usize>::MASK_USIZE }, { BIT_FIELD_SHIFT_0 }>(
            (*this).self_size_and_detachedness,
        )
    }

    #[inline]
    pub unsafe fn add_self_size(this: *mut Self, size: usize) {
        (*this).self_size_and_detachedness =
            BitField::<usize, 0, 48, usize>::update::<{ BitField::<usize, 0, 48, usize>::MASK_USIZE }, 0, 0>(
                (*this).self_size_and_detachedness,
                Self::self_size(this).wrapping_add(size),
            );
    }

    #[inline]
    pub unsafe fn trace_node_id(this: *const Self) -> u32 { (*this).trace_node_id }

    #[inline]
    pub unsafe fn index(this: *const Self) -> i32 {
        BitField::<u32, 4, 28, u32>::decode::<{ BIT_FIELD_MASK_4 }, { BIT_FIELD_SHIFT_4 }>((*this).type_and_index)
            as i32
    }

    #[inline]
    pub unsafe fn set_detachedness(this: *mut Self, value: NodeDetachedness) {
        (*this).self_size_and_detachedness =
            BitField::<u8, 48, 8, usize>::update_48((*this).self_size_and_detachedness, value as u8);
    }

    #[inline]
    pub unsafe fn detachedness(this: *const Self) -> u8 {
        BitField::<u8, 48, 8, usize>::decode::<{ BitField::<u8, 48, 8, usize>::MASK_U8 }, { BIT_FIELD_SHIFT_48 }>(
            (*this).self_size_and_detachedness,
        )
    }

    #[inline]
    pub unsafe fn set_indexed_auto_index_reference(
        this: *mut Self,
        type_: HeapGraphEdgeType,
        child: *mut Self,
        generator: *mut HeapSnapshotGenerator,
        verification: ReferenceVerification,
    ) {
        Self::set_indexed_reference(
            this,
            type_,
            (*this).children_count.wrapping_add(1) as i32,
            child,
            generator,
            verification,
        );
    }
}

/// HeapSnapshot represents a single heap snapshot. It is stored in
/// HeapProfiler, which is also a factory for
/// HeapSnapshots. All HeapSnapshots share strings copied from JS heap
/// to be able to return them even if they were collected.
/// HeapSnapshotGenerator fills in a HeapSnapshot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshot {
    pub profiler: *mut HeapProfiler,
    pub root_entry: *mut HeapEntry,
    pub gc_roots_entry: *mut HeapEntry,
    pub gc_subroot_entries: [*mut HeapEntry; Root::NumberOfRoots as usize],
    /// For |entries| we rely on the deque property, that it never reallocates
    /// backing storage, thus all entry pointers remain valid for the duration
    /// of snapshotting.
    pub entries: deque<HeapEntry>,
    pub edges: deque<HeapGraphEdge>,
    pub children: vector<*mut HeapGraphEdge, allocator<*mut HeapGraphEdge>>,
    /// Lookup cache that is lazily initialized on first use.
    pub entries_by_id_cache: FlatHashMapHeapEntryU32,
    pub locations: vector<EntrySourceLocation, allocator<EntrySourceLocation>>,
    pub max_snapshot_js_object_id: u32,
    pub extra_native_bytes: usize,
    pub scripts_line_ends_map: UnorderedMapI32SmallVector,
    pub source_scopes: vector<SourceScopeInfo, allocator<SourceScopeInfo>>,
    pub source_scope_context_vars: vector<*const i8, allocator<*const i8>>,
    pub source_scope_uses: vector<SourceScopeUse, allocator<SourceScopeUse>>,
}

impl HeapSnapshot {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<SourceScopeUse, allocator<SourceScopeUse>>::destroy(&raw mut (*this).source_scope_uses);
        vector::<*const i8, allocator<*const i8>>::destroy(&raw mut (*this).source_scope_context_vars);
        vector::<SourceScopeInfo, allocator<SourceScopeInfo>>::destroy(&raw mut (*this).source_scopes);
        UnorderedMapI32SmallVector::destroy_2(&raw mut (*this).scripts_line_ends_map);
        vector::<EntrySourceLocation, allocator<EntrySourceLocation>>::destroy(&raw mut (*this).locations);
        FlatHashMapHeapEntryU32::destroy::<16>(&raw mut (*this).entries_by_id_cache);
        vector::<*mut HeapGraphEdge, allocator<*mut HeapGraphEdge>>::destroy(&raw mut (*this).children);
        deque::<HeapGraphEdge>::destroy::<21, 21>(&raw mut (*this).edges);
        deque::<HeapEntry>::destroy::<12, 12>(&raw mut (*this).entries);
    }
}

rt::forward!(HeapSnapshot as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl HeapSnapshot {
    #[inline]
    pub unsafe fn profiler(this: *const Self) -> *mut HeapProfiler { (*this).profiler }

    #[inline]
    pub unsafe fn root(this: *const Self) -> *mut HeapEntry { (*this).root_entry }

    #[inline]
    pub unsafe fn gc_roots(this: *const Self) -> *mut HeapEntry { (*this).gc_roots_entry }

    #[inline]
    pub unsafe fn gc_subroot(this: *const Self, root: Root) -> *mut HeapEntry {
        *(&raw const (*this).gc_subroot_entries as *const *mut HeapEntry).offset(root as isize)
    }

    #[inline]
    pub unsafe fn entries_mut(this: *mut Self) -> *mut deque<HeapEntry> { &raw mut (*this).entries }

    #[inline]
    pub unsafe fn entries(this: *const Self) -> *const deque<HeapEntry> { &raw const (*this).entries }

    #[inline]
    pub unsafe fn edges_mut(this: *mut Self) -> *mut deque<HeapGraphEdge> { &raw mut (*this).edges }

    #[inline]
    pub unsafe fn edges(this: *const Self) -> *const deque<HeapGraphEdge> { &raw const (*this).edges }

    #[inline]
    pub unsafe fn children(this: *mut Self) -> *mut vector<*mut HeapGraphEdge, allocator<*mut HeapGraphEdge>> {
        &raw mut (*this).children
    }

    #[inline]
    pub unsafe fn locations(this: *const Self) -> *const vector<EntrySourceLocation, allocator<EntrySourceLocation>> {
        &raw const (*this).locations
    }

    #[inline]
    pub unsafe fn max_snapshot_js_object_id(this: *const Self) -> u32 { (*this).max_snapshot_js_object_id }

    #[inline]
    pub unsafe fn is_complete(this: *const Self) -> bool {
        !vector::<*mut HeapGraphEdge, allocator<*mut HeapGraphEdge>>::empty(&raw const (*this).children)
    }

    #[inline]
    pub unsafe fn extra_native_bytes(this: *const Self) -> usize { (*this).extra_native_bytes }

    #[inline]
    pub unsafe fn set_extra_native_bytes(this: *mut Self, bytes: usize) { (*this).extra_native_bytes = bytes; }

    #[inline]
    pub unsafe fn add_source_scope(this: *mut Self, info: *const SourceScopeInfo) {
        vector::<SourceScopeInfo, allocator<SourceScopeInfo>>::push_back_copy_6(&raw mut (*this).source_scopes, info);
    }

    #[inline]
    pub unsafe fn add_source_scope_context_var(this: *mut Self, name: *const i8) {
        vector::<*const i8, allocator<*const i8>>::push_back_copy(&raw mut (*this).source_scope_context_vars, name);
    }

    #[inline]
    pub unsafe fn add_source_scope_use(this: *mut Self, use_: SourceScopeUse) {
        vector::<SourceScopeUse, allocator<SourceScopeUse>>::push_back_copy(&raw mut (*this).source_scope_uses, use_);
    }

    #[inline]
    pub unsafe fn source_scopes(this: *const Self) -> *const vector<SourceScopeInfo, allocator<SourceScopeInfo>> {
        &raw const (*this).source_scopes
    }

    #[inline]
    pub unsafe fn source_scope_context_vars(this: *const Self) -> *const vector<*const i8, allocator<*const i8>> {
        &raw const (*this).source_scope_context_vars
    }

    #[inline]
    pub unsafe fn source_scope_uses(this: *const Self) -> *const vector<SourceScopeUse, allocator<SourceScopeUse>> {
        &raw const (*this).source_scope_uses
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectsMap {
    pub next_id: u32,
    pub next_native_id: u32,
    /// TODO(jkummerow): Use a map that uses {Address} as the key type.
    pub entries_map: HashMap,
    pub entries: vector<EntryInfo, allocator<EntryInfo>>,
    pub time_intervals: vector<TimeInterval, allocator<TimeInterval>>,
    /// Map from NativeObject to EntryInfo index in entries.
    pub merged_native_entries_map: UnorderedMapUsizeVoid_2,
    pub heap: *mut Heap,
}

impl HeapObjectsMap {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapUsizeVoid_2::destroy(&raw mut (*this).merged_native_entries_map);
        vector::<TimeInterval, allocator<TimeInterval>>::destroy(&raw mut (*this).time_intervals);
        vector::<EntryInfo, allocator<EntryInfo>>::destroy(&raw mut (*this).entries);
        HashMap::destroy(&raw mut (*this).entries_map);
    }
}

rt::forward!(HeapObjectsMap as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeInterval {
    pub id: u32,
    pub size: u32,
    pub count: u32,
    pub timestamp: TimeTicks,
}

impl TimeInterval {
    #[inline]
    pub unsafe fn new(id: u32) -> Self { Self { id, size: 0, count: 0, timestamp: TimeTicks::now() } }

    #[inline]
    pub unsafe fn last_assigned_id(this: *const Self) -> u32 {
        (*this).id.wrapping_sub(HeapObjectsMap::OBJECT_ID_STEP as u32)
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MarkEntryAccessed {
    No,
    Yes,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IsNativeObject {
    No,
    Yes,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryInfo {
    pub id: u32,
    pub addr: usize,
    pub size: u32,
    pub accessed: bool,
}

impl EntryInfo {
    #[inline]
    pub unsafe fn new(id: u32, addr: usize, size: u32, accessed: bool) -> Self { Self { id, addr, size, accessed } }
}

impl HeapObjectsMap {
    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { (*this).heap }

    #[inline]
    pub unsafe fn last_assigned_id(this: *const Self) -> u32 {
        (*this).next_id.wrapping_sub(Self::OBJECT_ID_STEP as u32)
    }

    #[inline]
    pub unsafe fn get_next_id(this: *mut Self) -> u32 {
        (*this).next_id = (*this).next_id.wrapping_add(Self::OBJECT_ID_STEP as u32);
        (*this).next_id.wrapping_sub(Self::OBJECT_ID_STEP as u32)
    }

    #[inline]
    pub unsafe fn get_next_native_id(this: *mut Self) -> u32 {
        (*this).next_native_id = (*this).next_native_id.wrapping_add(Self::OBJECT_ID_STEP as u32);
        (*this).next_native_id.wrapping_sub(Self::OBJECT_ID_STEP as u32)
    }

    #[inline]
    pub unsafe fn samples(this: *const Self) -> *const vector<TimeInterval, allocator<TimeInterval>> {
        &raw const (*this).time_intervals
    }

    pub const OBJECT_ID_STEP: i32 = 2;
}

impl EntryInfo {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).id = (*other).id;
        (*this).addr = (*other).addr;
        (*this).size = (*other).size;
        (*this).accessed = (*other).accessed;
        this
    }
}

rt::forward!(TimeInterval as NewWithZone<u32, (), false, (), (), false>: new(id: u32) -> Self = Self::new);

/// An interface that creates HeapEntries by HeapThings.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapEntriesAllocator {
    pub vptr: *const rt::Table,
}

impl HeapEntriesAllocator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(HEAP_ENTRIES_ALLOCATOR_VTABLE) } }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const HeapEntriesAllocatorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn allocate_entry(this: *mut Self, ptr: *mut rt::c_void) -> *mut HeapEntry {
        ((**(this as *const *const HeapEntriesAllocatorVtable)).allocate_entry)(this, ptr)
    }

    #[inline(always)]
    pub unsafe fn allocate_entry_smi(this: *mut Self, smi: TaggedSmi) -> *mut HeapEntry {
        ((**(this as *const *const HeapEntriesAllocatorVtable)).allocate_entry_2)(this, rt::same_bytes(smi))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapEntriesAllocatorVtable {
    pub destroy: unsafe fn(*mut HeapEntriesAllocator),
    pub delete: unsafe fn(*mut HeapEntriesAllocator),
    pub allocate_entry: unsafe fn(*mut HeapEntriesAllocator, *mut rt::c_void) -> *mut HeapEntry,
    pub allocate_entry_2: unsafe fn(*mut HeapEntriesAllocator, usize) -> *mut HeapEntry,
}

pub static HEAP_ENTRIES_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<HeapEntriesAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapEntriesAllocatorVtable {
            destroy: HeapEntriesAllocator::destroy,
            delete: |p0| unsafe {
                HeapEntriesAllocator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            allocate_entry: |p0, p1| rt::pure_virtual(),
            allocate_entry_2: |p0, p1| rt::pure_virtual(),
        },
    },));

rt::forward!(HeapEntriesAllocator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshottingProgressReportingInterface {
    pub vptr: *const rt::Table,
}

impl SnapshottingProgressReportingInterface {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(SNAPSHOTTING_PROGRESS_REPORTING_INTERFACE_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshottingProgressReportingInterfaceVtable {
    pub destroy: unsafe fn(*mut SnapshottingProgressReportingInterface),
    pub delete: unsafe fn(*mut SnapshottingProgressReportingInterface),
    pub progress_step: unsafe fn(*mut SnapshottingProgressReportingInterface),
    pub progress_report: unsafe fn(*mut SnapshottingProgressReportingInterface, bool) -> bool,
}

pub static SNAPSHOTTING_PROGRESS_REPORTING_INTERFACE_VTABLE: rt::Const<(
    rt::VTable<SnapshottingProgressReportingInterfaceVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SnapshottingProgressReportingInterfaceVtable {
        destroy: SnapshottingProgressReportingInterface::destroy,
        delete: |p0| unsafe {
            SnapshottingProgressReportingInterface::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        progress_step: |p0| rt::pure_virtual(),
        progress_report: |p0, p1| rt::pure_virtual(),
    },
},));

/// An implementation of V8 heap graph extractor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapExplorer {
    pub base: HeapEntriesAllocator,
    pub heap: *mut Heap,
    pub snapshot: *mut HeapSnapshot,
    pub names: *mut StringsStorage,
    pub heap_object_map: *mut HeapObjectsMap,
    pub progress: *mut SnapshottingProgressReportingInterface,
    pub generator: *mut HeapSnapshotGenerator,
    pub native_context_tag_map: UnorderedMapNativeContextTagInfo,
    pub strong_gc_subroot_names: unordered_map<TaggedHeapObject, *const i8, ObjectHasher, KeyEqualSafe>,
    pub user_roots: UnorderedSetNativeContext,
    pub script_sources: FlatHashSetString,
    pub native_context_name_resolver: *mut HeapProfilerContextNameResolver,
    pub visited_fields: VectorBool,
    pub max_pointers: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContextTagInfo {
    /// The tag is an addition provided by the embedder to identify the context.
    /// Typically it's the URL of the iframe or the main thread.
    pub tag: *const i8,
    /// The postfix gives additional internal information about the object, e.g.
    /// that this object is a prototype ("prototype"), or this object is not yet
    /// used but already exists in an internal cache ("internal cache").
    pub postfix: *const i8,
}

impl V8HeapExplorer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(V8_HEAP_EXPLORER_VTABLE);
        VectorBool::destroy(&raw mut (*this).visited_fields);
        FlatHashSetString::destroy_2::<0>(&raw mut (*this).script_sources);
        UnorderedSetNativeContext::destroy(&raw mut (*this).user_roots);
        unordered_map::<TaggedHeapObject, *const i8, ObjectHasher, KeyEqualSafe>::destroy(
            &raw mut (*this).strong_gc_subroot_names,
        );
        UnorderedMapNativeContextTagInfo::destroy(&raw mut (*this).native_context_tag_map);
        HeapEntriesAllocator::destroy(this as *mut HeapEntriesAllocator);
    }

    #[inline(always)]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { Isolate::from_heap((*this).heap) }

    #[inline]
    pub unsafe fn is_script_source(this: *const Self, string: Tagged<String>) -> bool {
        RawHashSetObjectHasher::contains(&raw const (*this).script_sources.base, &raw const string)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapExplorerVtable {
    pub destroy: unsafe fn(*mut V8HeapExplorer),
    pub delete: unsafe fn(*mut V8HeapExplorer),
    pub allocate_entry: unsafe fn(*mut V8HeapExplorer, *mut rt::c_void) -> *mut HeapEntry,
    pub allocate_entry_2: unsafe fn(*mut V8HeapExplorer, usize) -> *mut HeapEntry,
}

pub static V8_HEAP_EXPLORER_VTABLE: rt::Const<(rt::VTable<V8HeapExplorerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: V8HeapExplorerVtable {
        destroy: V8HeapExplorer::destroy,
        delete: |p0| unsafe {
            V8HeapExplorer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        allocate_entry: V8HeapExplorer::allocate_entry,
        allocate_entry_2: |p0, p1| unsafe { V8HeapExplorer::allocate_entry_smi(p0, rt::same_bytes(p1)) },
    },
},));

/// An implementation of retained native objects extractor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeObjectsExplorer {
    pub isolate: *mut Isolate,
    pub snapshot: *mut HeapSnapshot,
    pub names: *mut StringsStorage,
    pub heap_object_map: *mut HeapObjectsMap,
    pub embedder_graph_entries_allocator: unique_ptr<HeapEntriesAllocator, default_delete<HeapEntriesAllocator>>,
    /// Used during references extraction.
    pub generator: *mut HeapSnapshotGenerator,
}

impl NativeObjectsExplorer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<HeapEntriesAllocator, default_delete<HeapEntriesAllocator>>::destroy::<(), (), ()>(
            &raw mut (*this).embedder_graph_entries_allocator,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotGenerator {
    pub base: SnapshottingProgressReportingInterface,
    pub snapshot: *mut HeapSnapshot,
    pub heap_object_map: *mut HeapObjectsMap,
    pub names: *mut StringsStorage,
    pub control: *mut ActivityControl,
    pub v8_heap_explorer: V8HeapExplorer,
    pub dom_explorer: NativeObjectsExplorer,
    /// Mapping from HeapThing pointers to HeapEntry indices.
    pub entries_map: HashMap,
    pub smis_map: FlatHashMapHeapEntryI32,
    pub int_entries: FlatHashMapHeapEntryI32,
    pub bool_entries: [*mut HeapEntry; 2],
    pub string_entries: FlatHashMapHeapEntryString,
    /// Used during snapshot generation.
    pub progress_counter: u32,
    pub progress_total: u32,
    pub heap: *mut Heap,
    pub stack_state: EmbedderStackState,
    pub cpp_heap_wrappers: FlatHashSetJSObject,
}

impl HeapSnapshotGenerator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(HEAP_SNAPSHOT_GENERATOR_VTABLE);
        FlatHashSetJSObject::destroy_2::<0>(&raw mut (*this).cpp_heap_wrappers);
        FlatHashMapHeapEntryString::destroy_2(&raw mut (*this).string_entries);
        FlatHashMapHeapEntryI32::destroy::<16>(&raw mut (*this).int_entries);
        FlatHashMapHeapEntryI32::destroy::<16>(&raw mut (*this).smis_map);
        HashMap::destroy(&raw mut (*this).entries_map);
        NativeObjectsExplorer::destroy(&raw mut (*this).dom_explorer);
        V8HeapExplorer::destroy(&raw mut (*this).v8_heap_explorer);
        SnapshottingProgressReportingInterface::destroy(this as *mut SnapshottingProgressReportingInterface);
    }

    #[inline]
    pub unsafe fn find_entry(this: *mut Self, ptr: *mut rt::c_void) -> *mut HeapEntry {
        let entry = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup(
            &raw const (*this).entries_map.base,
            &raw const ptr,
            compute_pointer_hash(ptr),
        );
        if !entry.is_null() { (*entry).value as *mut HeapEntry } else { std::ptr::null_mut::<HeapEntry>() }
    }

    #[inline]
    pub unsafe fn find_entry_smi(this: *mut Self, smi: TaggedSmi) -> *mut HeapEntry {
        let it = raw_hash_set_2::<FlatHashMapPolicy<i32, *mut HeapEntry>>::find_mut::<
            i32,
            map_slot_type<i32, *mut HeapEntry>,
            (),
            (),
            Hash<i32>,
        >(&raw mut (*this).smis_map.base.base, &smi.value());
        if ne::<FlatHashMapPolicy<i32, *mut HeapEntry>, map_slot_type<i32, *mut HeapEntry>>(
            &raw const it,
            &raw_hash_set_2::<FlatHashMapPolicy<i32, *mut HeapEntry>>::end_mut::<map_slot_type<i32, *mut HeapEntry>>(
                &raw mut (*this).smis_map.base.base,
            ),
        ) {
            (*RawHashSetIteratorI32FlatHashMapPolicyHeapEntry::arrow(&raw const it)).second
        } else {
            std::ptr::null_mut::<HeapEntry>()
        }
    }

    #[inline]
    pub unsafe fn snapshot(this: *const Self) -> *mut HeapSnapshot { (*this).snapshot }

    #[inline]
    pub unsafe fn add_entry(this: *mut Self, smi: TaggedSmi, allocator: *mut HeapEntriesAllocator) -> *mut HeapEntry {
        (*RawHashSetIteratorI32FlatHashMapPolicyHeapEntry::arrow(
            &raw_hash_set_2::<FlatHashMapPolicy<i32, *mut HeapEntry>>::emplace::<
                *mut i32,
                *mut HeapEntry,
                i32,
                *mut HeapEntry,
                (),
            >(
                &raw mut (*this).smis_map.base.base,
                &mut smi.value(),
                &mut HeapEntriesAllocator::allocate_entry_smi(allocator, smi),
            )
            .first,
        ))
        .second
    }

    #[inline]
    pub unsafe fn find_or_add_entry(
        this: *mut Self,
        ptr: *mut rt::c_void,
        allocator: *mut HeapEntriesAllocator,
    ) -> *mut HeapEntry {
        let entry = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup_or_insert_void(
            &raw mut (*this).entries_map.base,
            &raw const ptr,
            compute_pointer_hash(ptr),
        );
        if !(*entry).value.is_null() {
            return (*entry).value as *mut HeapEntry;
        }
        let result = HeapEntriesAllocator::allocate_entry(allocator, ptr);
        (*entry).value = result as *mut rt::c_void;
        result
    }

    #[inline]
    pub unsafe fn find_or_add_entry_smi(
        this: *mut Self,
        smi: TaggedSmi,
        allocator: *mut HeapEntriesAllocator,
    ) -> *mut HeapEntry {
        let entry = Self::find_entry_smi(this, smi);
        if !entry.is_null() { entry } else { Self::add_entry(this, smi, allocator) }
    }

    #[inline]
    pub unsafe fn get_cpp_heap_wrappers(this: *mut Self) -> *mut FlatHashSetJSObject {
        &raw mut (*this).cpp_heap_wrappers
    }

    #[inline]
    pub unsafe fn take_cpp_heap_wrappers(ret: *mut FlatHashSetJSObject, this: *mut Self) {
        *ret = FlatHashSetJSObject::new_move::<false, (), (), (), false>(&raw mut (*this).cpp_heap_wrappers);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotGeneratorVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotGenerator),
    pub delete: unsafe fn(*mut HeapSnapshotGenerator),
    pub progress_step: unsafe fn(*mut HeapSnapshotGenerator),
    pub progress_report: unsafe fn(*mut HeapSnapshotGenerator, bool) -> bool,
}

impl rt::Destroy for HeapSnapshotGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeapSnapshotGenerator) { HeapSnapshotGenerator::destroy(this) }
}

pub static HEAP_SNAPSHOT_GENERATOR_VTABLE: rt::Const<(rt::VTable<HeapSnapshotGeneratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapSnapshotGeneratorVtable {
            destroy: HeapSnapshotGenerator::destroy,
            delete: |p0| unsafe {
                HeapSnapshotGenerator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            progress_step: HeapSnapshotGenerator::progress_step,
            progress_report: HeapSnapshotGenerator::progress_report,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotJSONSerializer {
    pub snapshot: *mut HeapSnapshot,
    pub strings: CustomMatcherHashMap,
    pub next_node_id: i32,
    pub next_string_id: i32,
    pub writer: *mut OutputStreamWriter,
    pub trace_function_count: u32,
}

impl HeapSnapshotJSONSerializer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CustomMatcherHashMap::destroy(&raw mut (*this).strings); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, snapshot: *mut HeapSnapshot) {
        (*this).snapshot = snapshot;
        CustomMatcherHashMap::construct(
            &raw mut (*this).strings,
            Some(Self::strings_match),
            DEFAULT_HASH_MAP_CAPACITY,
            rt::zeroed!(DefaultAllocationPolicy),
        );
        (*this).next_node_id = 1;
        (*this).next_string_id = 1;
        (*this).writer = std::ptr::null_mut::<OutputStreamWriter>();
        (*this).trace_function_count = 0;
    }

    #[inline(always)]
    pub unsafe fn strings_match(key1: *mut rt::c_void, key2: *mut rt::c_void) -> bool {
        strcmp(key1 as *const i8, key2 as *const i8) == 0
    }
}

impl rt::Destroy for HeapSnapshotJSONSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeapSnapshotJSONSerializer) { HeapSnapshotJSONSerializer::destroy(this) }
}

pub unsafe fn collect_scope_tree(
    scope: *mut Scope,
    depth: i32,
    script_entry: *mut HeapEntry,
    names: *mut StringsStorage,
    snapshot: *mut HeapSnapshot,
) {
    let mut info = rt::room!(SourceScopeInfo);
    info.script_entry = script_entry;
    info.scope_id = Scope::unique_id_in_script(scope);
    // We use the depth here to encode the tree hierarchy. The more natural way
    // would be to use the scope id of the parent scope. However, the scope id can
    // be negative (currently -1 or -2) or zero, the values we would usually as
    // "no parent" marker for the root scope. Using depth avois defining such a
    // magic marker as e.g. -3 or MAX_INT.
    info.depth = depth;
    rt::scoped!(
        vector<*mut Variable, allocator<*mut Variable>>,
        context_vars = vector::<*mut Variable, allocator<*mut Variable>>::new()
    );
    if Scope::is_script_scope(scope) {
        // Script scopes contain global lexical variables (let/const) that can be
        // accessed across different scripts, for which uses are not tracked. Omit
        // context variables to disable dead context analysis.
    } else if Scope::is_class_scope(scope) {
        // Class scopes contain private fields and methods for which uses across
        // closures are currently not tracked. Omit context variables to disable
        // dead context analysis.
    } else if Scope::inner_scope_calls_eval(scope) {
        // If this scope or any of its inner scopes contains a direct eval call,
        // variables might be dynamically accessed at runtime. Omit context
        // variables to disable dead context analysis.
    } else {
        // In all other cases record the context-allocated variables.
        let range = Scope::locals(scope);
        let mut begin = <ThreadedListBase<Variable>>::begin_mut(range);
        let end = <ThreadedListBase<Variable>>::end_mut(range);
        while !begin.eq(end) {
            let mut var = *<ThreadedListBaseIterator<Variable>>::deref(&raw mut begin);
            if Variable::is_context_slot(var) {
                vector::<*mut Variable, allocator<*mut Variable>>::push_back_copy(&raw mut context_vars, var);
            }
            <ThreadedListBaseIterator<Variable>>::inc(&raw mut begin);
        }
        sort_with_comp_variable(
            vector::<*mut Variable, allocator<*mut Variable>>::begin_mut(&raw mut context_vars),
            vector::<*mut Variable, allocator<*mut Variable>>::end_mut(&raw mut context_vars),
            |a: *mut Variable, b: *mut Variable| Variable::index(a) < Variable::index(b),
        );
    }
    info.scope_context_vars_count =
        vector::<*mut Variable, allocator<*mut Variable>>::size(&raw const context_vars) as u32;
    for var in rt::values(
        vector::<*mut Variable, allocator<*mut Variable>>::begin_mut(&raw mut context_vars).__i,
        vector::<*mut Variable, allocator<*mut Variable>>::end_mut(&raw mut context_vars).__i,
    ) {
        HeapSnapshot::add_source_scope_context_var(
            snapshot,
            StringsStorage::get_copy_ast_raw_string(names, Variable::raw_name(var)),
        );
    }
    // Collect all uses of context variables in this scope. Each use is a pair of
    // declaring scope id and context slot index.
    let uses_start =
        vector::<SourceScopeUse, allocator<SourceScopeUse>>::size(HeapSnapshot::source_scope_uses(snapshot));
    // `this` references are tracked on DeclarationScope via has_this_reference()
    // rather than remaining in unresolved_list(). If this declaration scope
    // accesses `this` and it was allocated to a context slot by the receiver
    // scope, record it as a context variable use.
    if Scope::is_declaration_scope(scope)
        && DeclarationScope::has_this_reference(Scope::as_declaration_scope_mut(scope))
    {
        let receiver_scope = Scope::get_receiver_scope(Scope::as_declaration_scope_mut(scope) as *mut Scope);
        let receiver_var = DeclarationScope::receiver(receiver_scope);
        if !receiver_var.is_null()
            && Variable::is_context_slot(receiver_var)
            && !Variable::scope(receiver_var).is_null()
        {
            let decl_scope = Variable::scope(receiver_var);
            let slot_index = Variable::index(receiver_var).wrapping_sub(Scope::context_header_length(decl_scope));
            HeapSnapshot::add_source_scope_use(
                snapshot,
                SourceScopeUse { declaring_scope_id: Scope::unique_id_in_script(decl_scope), slot_index },
            );
        }
    }
    let range = Scope::unresolved_list(scope);
    let mut begin = UnresolvedList::begin_mut_variable_proxy(range);
    let end = UnresolvedList::end_mut(range);
    while !begin.eq(end) {
        'next: {
            let proxy = *ThreadedListBaseIterator::<VariableProxy, UnresolvedNext>::deref(&raw mut begin);
            if VariableProxy::is_removed_from_unresolved(proxy) {
                break 'next;
            }
            if VariableProxy::is_resolved(proxy) && !VariableProxy::var(proxy).is_null() {
                let mut var = VariableProxy::var(proxy);
                // Lookups passing through an intervening scope (e.g. a `with` scope)
                // are resolved dynamically, but track the outer local variable via
                // local_if_not_shadowed(). Use the underlying local variable to record
                // the context use.
                if Variable::is_dynamic(var) && Variable::has_local_if_not_shadowed(var) {
                    var = Variable::local_if_not_shadowed(var);
                }
                if Variable::is_context_slot(var) && !Variable::scope(var).is_null() {
                    let decl_scope = Variable::scope(var);
                    let slot_index = Variable::index(var).wrapping_sub(Scope::context_header_length(decl_scope));
                    HeapSnapshot::add_source_scope_use(
                        snapshot,
                        SourceScopeUse { declaring_scope_id: Scope::unique_id_in_script(decl_scope), slot_index },
                    );
                }
            }
        }
        ThreadedListBaseIterator::<VariableProxy, UnresolvedNext>::inc(&raw mut begin);
    }
    info.scope_uses_count =
        vector::<SourceScopeUse, allocator<SourceScopeUse>>::size(HeapSnapshot::source_scope_uses(snapshot))
            .wrapping_sub(uses_start) as u32;
    HeapSnapshot::add_source_scope(snapshot, &raw const info);
    // Recurse children
    let mut child = Scope::inner_scope(scope);
    while !child.is_null() {
        collect_scope_tree(child, depth.wrapping_add(1), script_entry, names, snapshot);
        child = Scope::sibling(child);
    }
}

impl HeapGraphEdge {
    pub unsafe fn construct(
        this: *mut Self,
        type_: HeapGraphEdgeType,
        name: *const i8,
        from: *mut HeapEntry,
        to: *mut HeapEntry,
    ) {
        (*this).bit_field = <BitField<HeapGraphEdgeType, 0, 3>>::encode(type_)
            | <BitField<i32, 3, 29>>::encode::<{ <BitField<i32, 3, 29>>::MAX }, { BIT_FIELD_SHIFT_3 }>(
                HeapEntry::index(from),
            );
        (*this).to_entry = to;
        (*this).name = name;
    }

    pub unsafe fn construct_with_index(
        this: *mut Self,
        type_: HeapGraphEdgeType,
        index: i32,
        from: *mut HeapEntry,
        to: *mut HeapEntry,
    ) {
        (*this).bit_field = <BitField<HeapGraphEdgeType, 0, 3>>::encode(type_)
            | <BitField<i32, 3, 29>>::encode::<{ <BitField<i32, 3, 29>>::MAX }, { BIT_FIELD_SHIFT_3 }>(
                HeapEntry::index(from),
            );
        (*this).to_entry = to;
        *(*this).index_value() = index;
    }

    pub unsafe fn from(this: *const Self) -> *mut HeapEntry {
        deque::<HeapEntry>::index_mut::<12>(
            HeapSnapshot::entries_mut(Self::snapshot(this)),
            Self::from_index(this) as usize,
        )
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { HeapEntry::isolate((*this).to_entry) }

    pub unsafe fn snapshot(this: *const Self) -> *mut HeapSnapshot { HeapEntry::snapshot((*this).to_entry) }
}

impl HeapEntry {
    pub unsafe fn construct(
        this: *mut Self,
        snapshot: *mut HeapSnapshot,
        index: i32,
        type_: HeapEntryType,
        name: *const i8,
        id: u32,
        self_size: usize,
        trace_node_id: u32,
    ) {
        (*this).type_and_index =
            BitField::<u32, 0, 4, u32>::encode::<{ BitField::<u32, 0, 4, u32>::MAX }, { BIT_FIELD_SHIFT_0 }>(
                type_ as u32,
            ) | BitField::<u32, 4, 28, u32>::encode::<{ BitField::<u32, 4, 28, u32>::MAX }, { BIT_FIELD_SHIFT_4 }>(
                index as u32,
            );
        (*this).children_count = 0;
        (*this).self_size_and_detachedness = BitField::<usize, 0, 48, usize>::encode(self_size);
        (*this).snapshot = snapshot;
        (*this).name = name;
        (*this).id = id;
        (*this).trace_node_id = trace_node_id;
    }

    pub unsafe fn set_children_index(this: *mut Self, index: i32) -> i32 {
        // Note: children_count and children_end_index are parts of a union.
        let next_index = index.wrapping_add((*this).children_count as i32);
        *(*this).children_end_index() = index as u32;
        next_index
    }

    pub unsafe fn add_child(this: *mut Self, edge: *mut HeapGraphEdge) {
        *vector::<*mut HeapGraphEdge, allocator<*mut HeapGraphEdge>>::index_mut(
            HeapSnapshot::children((*this).snapshot),
            {
                let p = (*this).children_end_index();
                let v = *p;
                *p = v.wrapping_add(1);
                v
            } as usize,
        ) = edge;
    }

    pub unsafe fn child_mut(this: *mut Self, i: i32) -> *mut HeapGraphEdge {
        *Self::children_begin(this).index(i as isize)
    }

    pub unsafe fn child(this: *const Self, i: i32) -> *const HeapGraphEdge {
        *Self::children_begin(this).index(i as isize)
    }

    pub unsafe fn children_begin(this: *const Self) -> __wrap_iter<*mut *mut HeapGraphEdge> {
        if Self::index(this) == 0 {
            vector::<*mut HeapGraphEdge, allocator<*mut HeapGraphEdge>>::begin_mut(HeapSnapshot::children(
                (*this).snapshot,
            ))
        } else {
            Self::children_end(deque::<Self>::index_mut::<12>(
                HeapSnapshot::entries_mut((*this).snapshot),
                Self::index(this).wrapping_sub(1) as usize,
            ))
        }
    }

    pub unsafe fn children_end(this: *const Self) -> __wrap_iter<*mut *mut HeapGraphEdge> {
        vector::<*mut HeapGraphEdge, allocator<*mut HeapGraphEdge>>::begin_mut(HeapSnapshot::children((*this).snapshot))
            .add(*(*this).children_end_index() as isize)
    }

    pub unsafe fn children_count(this: *const Self) -> i32 {
        sub_wrap_iter_ptr_ptr::<*mut HeapGraphEdge>(Self::children_end(this), Self::children_begin(this)) as i32
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate {
        HeapProfiler::isolate(HeapSnapshot::profiler((*this).snapshot))
    }

    pub unsafe fn verify_reference(
        this: *mut Self,
        type_: HeapGraphEdgeType,
        entry: *mut Self,
        generator: *mut HeapSnapshotGenerator,
        verification: ReferenceVerification,
    ) {
    }

    pub unsafe fn set_named_reference(
        this: *mut Self,
        mut type_: HeapGraphEdgeType,
        mut name: *const i8,
        mut entry: *mut Self,
        generator: *mut HeapSnapshotGenerator,
        verification: ReferenceVerification,
    ) {
        (*this).children_count = (*this).children_count.wrapping_add(1);
        deque::<HeapGraphEdge>::emplace_back_heap_graph_edge_type::<*const i8>(
            HeapSnapshot::edges_mut((*this).snapshot),
            &raw mut type_,
            &raw mut name,
            &mut { this },
            &raw mut entry,
        );
        Self::verify_reference(this, type_, entry, generator, verification);
    }

    pub unsafe fn set_indexed_reference(
        this: *mut Self,
        mut type_: HeapGraphEdgeType,
        mut index: i32,
        mut entry: *mut Self,
        generator: *mut HeapSnapshotGenerator,
        verification: ReferenceVerification,
    ) {
        (*this).children_count = (*this).children_count.wrapping_add(1);
        deque::<HeapGraphEdge>::emplace_back_heap_graph_edge_type::<i32>(
            HeapSnapshot::edges_mut((*this).snapshot),
            &raw mut type_,
            &raw mut index,
            &mut { this },
            &raw mut entry,
        );
        Self::verify_reference(this, type_, entry, generator, verification);
    }

    pub unsafe fn set_named_auto_index_reference(
        this: *mut Self,
        type_: HeapGraphEdgeType,
        description: *const i8,
        child: *mut Self,
        names: *mut StringsStorage,
        generator: *mut HeapSnapshotGenerator,
        verification: ReferenceVerification,
    ) {
        let index = (*this).children_count.wrapping_add(1) as i32;
        let name: *const i8 = if !description.is_null() {
            StringsStorage::get_formatted(names, c"%d / %s".as_ptr(), rt::va!(index, description))
        } else {
            StringsStorage::get_name_i32(names, index)
        };
        Self::set_named_reference(this, type_, name, child, generator, verification);
    }

    pub unsafe fn print(
        this: *const Self,
        prefix: *const i8,
        mut edge_name: *const i8,
        mut max_depth: i32,
        indent: i32,
    ) {
        OS::print(
            c"%6zu @%6u %*c %s%s: ".as_ptr(),
            rt::va!(Self::self_size(this), Self::id(this), indent, b' ' as i32, prefix, edge_name),
        );
        if !matches!(Self::type_(this), HeapEntryType::String) {
            OS::print(c"%s %.40s\n".as_ptr(), rt::va!(Self::type_as_string(this), (*this).name));
        } else {
            OS::print(c"\"".as_ptr(), rt::va!());
            let mut c = (*this).name;
            while *c != 0 && rt::ptr_diff(c, (*this).name) <= 40 {
                if *c as u8 != b'\n' {
                    OS::print(c"%c".as_ptr(), rt::va!(*c as i32));
                } else {
                    OS::print(c"\\n".as_ptr(), rt::va!());
                }
                c = c.add(1);
            }
            OS::print(c"\"\n".as_ptr(), rt::va!());
        }
        max_depth = max_depth.wrapping_sub(1);
        if max_depth == 0 {
            return;
        }
        let mut i = Self::children_begin(this);
        while !{
            let a = Self::children_end(this);
            eq_wrap_iter::<*mut HeapGraphEdge>(i, a)
        } {
            {
                let edge = *i.deref();
                let mut edge_prefix: *const i8 = rt::EMPTY.as_ptr();
                rt::local!(index, array<i8, 64>);
                edge_name = array::<i8, 64>::data_mut(index);
                match HeapGraphEdge::type_(edge) {
                    HeapGraphEdgeType::ContextVariable => {
                        edge_prefix = c"#".as_ptr();
                        edge_name = HeapGraphEdge::name(edge);
                    }
                    HeapGraphEdgeType::Element => {
                        sn_print_f(
                            <span<i8>>::from_array_mut::<array<i8, 64>, 64>(index),
                            c"%d".as_ptr(),
                            rt::va!(HeapGraphEdge::index(edge)),
                        );
                    }
                    HeapGraphEdgeType::Internal => {
                        edge_prefix = c"$".as_ptr();
                        edge_name = HeapGraphEdge::name(edge);
                    }
                    HeapGraphEdgeType::Property => {
                        edge_name = HeapGraphEdge::name(edge);
                    }
                    HeapGraphEdgeType::Hidden => {
                        edge_prefix = c"$".as_ptr();
                        sn_print_f(
                            <span<i8>>::from_array_mut::<array<i8, 64>, 64>(index),
                            c"%d".as_ptr(),
                            rt::va!(HeapGraphEdge::index(edge)),
                        );
                    }
                    HeapGraphEdgeType::Shortcut => {
                        edge_prefix = c"^".as_ptr();
                        edge_name = HeapGraphEdge::name(edge);
                    }
                    HeapGraphEdgeType::Weak => {
                        edge_prefix = c"w".as_ptr();
                        edge_name = HeapGraphEdge::name(edge);
                    }
                }
                Self::print(HeapGraphEdge::to(edge), edge_prefix, edge_name, max_depth, indent.wrapping_add(2));
            }
            __wrap_iter::<*mut *mut HeapGraphEdge>::inc(&raw mut i);
        }
    }

    pub unsafe fn type_as_string(this: *const Self) -> *const i8 {
        match Self::type_(this) {
            HeapEntryType::Hidden => c"/hidden/".as_ptr(),
            HeapEntryType::Object => c"/object/".as_ptr(),
            HeapEntryType::Closure => c"/closure/".as_ptr(),
            HeapEntryType::String => c"/string/".as_ptr(),
            HeapEntryType::Code => c"/code/".as_ptr(),
            HeapEntryType::Array => c"/array/".as_ptr(),
            HeapEntryType::RegExp => c"/regexp/".as_ptr(),
            HeapEntryType::HeapNumber => c"/number/".as_ptr(),
            HeapEntryType::Native => c"/native/".as_ptr(),
            HeapEntryType::Synthetic => c"/synthetic/".as_ptr(),
            HeapEntryType::ConsString => c"/concatenated string/".as_ptr(),
            HeapEntryType::SlicedString => c"/sliced string/".as_ptr(),
            HeapEntryType::Symbol => c"/symbol/".as_ptr(),
            HeapEntryType::BigInt => c"/bigint/".as_ptr(),
            HeapEntryType::ObjectShape => c"/object shape/".as_ptr(),
            _ => c"???".as_ptr(),
        }
    }
}

impl HeapSnapshot {
    pub unsafe fn construct(this: *mut Self, profiler: *mut HeapProfiler) {
        (*this).profiler = profiler;
        (*this).root_entry = std::ptr::null_mut::<HeapEntry>();
        (*this).gc_roots_entry = std::ptr::null_mut::<HeapEntry>();
        (*this).entries = deque::<HeapEntry>::new();
        (*this).edges = deque::<HeapGraphEdge>::new();
        (*this).children = vector::<*mut HeapGraphEdge, allocator<*mut HeapGraphEdge>>::new();
        (*this).entries_by_id_cache = FlatHashMapHeapEntryU32::new();
        (*this).locations = vector::<EntrySourceLocation, allocator<EntrySourceLocation>>::new();
        (*this).max_snapshot_js_object_id = u32::MAX;
        (*this).extra_native_bytes = 0;
        (*this).scripts_line_ends_map = UnorderedMapI32SmallVector::new();
        (*this).source_scopes = vector::<SourceScopeInfo, allocator<SourceScopeInfo>>::new();
        (*this).source_scope_context_vars = vector::<*const i8, allocator<*const i8>>::new();
        (*this).source_scope_uses = vector::<SourceScopeUse, allocator<SourceScopeUse>>::new();
        // It is very important to keep objects that form a heap snapshot
        // as small as possible. Check assumptions about data structure sizes.
        const { assert!(SYSTEM_POINTER_SIZE != 4 || size_of::<HeapGraphEdge>() == 12) };
        const { assert!(SYSTEM_POINTER_SIZE != 8 || size_of::<HeapGraphEdge>() == 24) };
        const { assert!(SYSTEM_POINTER_SIZE != 4 || size_of::<HeapEntry>() == 32) };
        const { assert!(SYSTEM_POINTER_SIZE != 8 || size_of::<HeapEntry>() == 40) };
        rt::memset_inline(
            &raw mut (*this).gc_subroot_entries as *mut rt::c_void,
            0i32,
            size_of::<[*mut HeapEntry; Root::NumberOfRoots as usize]>(),
        );
    }

    pub unsafe fn delete(this: *mut Self) { HeapProfiler::remove_snapshot((*this).profiler, this); }

    pub unsafe fn remember_last_js_object_id(this: *mut Self) {
        (*this).max_snapshot_js_object_id =
            HeapObjectsMap::last_assigned_id(HeapProfiler::heap_object_map((*this).profiler));
    }

    pub unsafe fn add_synthetic_root_entries(this: *mut Self) {
        Self::add_root_entry(this);
        Self::add_gc_roots_entry(this);
        let mut id = *GC_ROOTS_FIRST_SUBROOT_ID.p();
        for root in 0..Root::NumberOfRoots as i32 {
            Self::add_gc_subroot_entry(this, Root::from_raw(root), id);
            id = id.wrapping_add(HeapObjectsMap::OBJECT_ID_STEP as u32);
        }
    }

    pub unsafe fn add_root_entry(this: *mut Self) {
        (*this).root_entry =
            Self::add_entry(this, HeapEntryType::Synthetic, rt::EMPTY.as_ptr(), *INTERNAL_ROOT_OBJECT_ID.p(), 0, 0);
    }

    pub unsafe fn add_gc_roots_entry(this: *mut Self) {
        (*this).gc_roots_entry =
            Self::add_entry(this, HeapEntryType::Synthetic, c"(GC roots)".as_ptr(), *GC_ROOTS_OBJECT_ID.p(), 0, 0);
    }

    pub unsafe fn add_gc_subroot_entry(this: *mut Self, root: Root, id: u32) {
        *(&raw mut (*this).gc_subroot_entries as *mut *mut HeapEntry).offset(root as isize) =
            Self::add_entry(this, HeapEntryType::Synthetic, RootVisitor::root_name(root), id, 0, 0);
    }

    pub unsafe fn add_location(
        this: *mut Self,
        entry: *mut HeapEntry,
        script_entry: *mut HeapEntry,
        script_id: i32,
        line: i32,
        col: i32,
    ) {
        vector::<EntrySourceLocation, allocator<EntrySourceLocation>>::emplace_back_ref::<
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            *mut i32,
            *mut i32,
        >(
            &raw mut (*this).locations, HeapEntry::index(entry), HeapEntry::index(script_entry), script_id, line, col
        );
    }

    pub unsafe fn add_entry(
        this: *mut Self,
        mut type_: HeapEntryType,
        mut name: *const i8,
        mut id: u32,
        mut size: usize,
        mut trace_node_id: u32,
    ) -> *mut HeapEntry {
        deque::<HeapEntry>::emplace_back_heap_snapshot(
            &raw mut (*this).entries,
            &mut { this },
            &mut (deque::<HeapEntry>::size(&raw const (*this).entries) as i32),
            &raw mut type_,
            &raw mut name,
            &raw mut id,
            &raw mut size,
            &raw mut trace_node_id,
        );
        deque::<HeapEntry>::back_mut::<12>(&raw mut (*this).entries)
    }

    pub unsafe fn add_script_line_ends(this: *mut Self, mut script_id: i32, line_ends: *mut SmallVector<i32, 32>) {
        UnorderedMapI32SmallVector::emplace::<
            *mut i32,
            *mut SmallVector<i32, 32>,
            *mut i32,
            SmallVector<i32, 32>,
            *mut i32,
            *mut SmallVector<i32, 32>,
        >(&raw mut (*this).scripts_line_ends_map, &raw mut script_id, line_ends);
    }

    pub unsafe fn get_script_line_ends(this: *mut Self, script_id: i32) -> *mut SmallVector<i32, 32> {
        UnorderedMapI32SmallVector::index_copy(&raw mut (*this).scripts_line_ends_map, &raw const script_id)
    }

    pub unsafe fn fill_children(this: *mut Self) {
        let mut children_index: i32 = 0;
        let range = Self::entries_mut(this);
        let mut begin = deque::<HeapEntry>::begin_mut::<12>(range);
        let end = deque::<HeapEntry>::end_mut::<12>(range);
        while !eq::<HeapEntry>(begin, end) {
            let entry = begin.deref();
            children_index = HeapEntry::set_children_index(entry, children_index);
            __deque_iterator::<HeapEntry, *mut HeapEntry, *mut *mut HeapEntry>::inc::<12>(&raw mut begin);
        }
        vector::<*mut HeapGraphEdge, allocator<*mut HeapGraphEdge>>::resize(
            Self::children(this),
            deque::<HeapGraphEdge>::size(Self::edges_mut(this)),
        );
        let range_2 = Self::edges_mut(this);
        let mut begin_2 = deque::<HeapGraphEdge>::begin_mut::<21>(range_2);
        let end_2 = deque::<HeapGraphEdge>::end_mut::<21>(range_2);
        while !eq::<HeapGraphEdge>(begin_2, end_2) {
            let edge = begin_2.deref();
            HeapEntry::add_child(HeapGraphEdge::from(edge), edge);
            __deque_iterator::<HeapGraphEdge, *mut HeapGraphEdge, *mut *mut HeapGraphEdge>::inc::<21>(&raw mut begin_2);
        }
    }

    pub unsafe fn get_entry_by_id(this: *const Self, id: u32) -> *const HeapEntry {
        if raw_hash_set_2::<FlatHashMapPolicy<u32, *mut HeapEntry>>::empty(
            &raw const (*(this as *mut Self)).entries_by_id_cache.base.base,
        ) {
            check!(Self::is_complete(this), c"is_complete()");
            raw_hash_set_2::<FlatHashMapPolicy<u32, *mut HeapEntry>>::reserve(
                &raw mut (*(this as *mut Self)).entries_by_id_cache.base.base,
                deque::<HeapEntry>::size(&raw const (*this).entries),
            );
            let mut begin = deque::<HeapEntry>::begin::<12>(&raw const (*this).entries);
            let end = deque::<HeapEntry>::end::<12>(&raw const (*this).entries);
            while !eq_2::<HeapEntry>(begin, end) {
                let entry = begin.deref();
                raw_hash_set_2::<FlatHashMapPolicy<u32, *mut HeapEntry>>::emplace::<
                    *mut u32,
                    *mut HeapEntry,
                    u32,
                    *mut HeapEntry,
                    *mut HeapEntry,
                >(
                    &raw mut (*(this as *mut Self)).entries_by_id_cache.base.base,
                    &mut HeapEntry::id(entry),
                    &mut (entry as *mut HeapEntry),
                );
                __deque_iterator::<HeapEntry, *const HeapEntry, *const *const HeapEntry>::inc::<12>(&raw mut begin);
            }
        }
        let it = raw_hash_set_2::<FlatHashMapPolicy<u32, *mut HeapEntry>>::find_mut::<
            u32,
            map_slot_type<u32, *mut HeapEntry>,
            pair<u32, *mut HeapEntry>,
            FlatHashMapPolicyBase,
            Hash<u32>,
        >(&raw mut (*(this as *mut Self)).entries_by_id_cache.base.base, &raw const id);
        if ne::<FlatHashMapPolicy<u32, *mut HeapEntry>, map_slot_type<u32, *mut HeapEntry>>(
            &raw const it,
            &raw_hash_set_2::<FlatHashMapPolicy<u32, *mut HeapEntry>>::end_mut::<map_slot_type<u32, *mut HeapEntry>>(
                &raw mut (*(this as *mut Self)).entries_by_id_cache.base.base,
            ),
        ) {
            (*RawHashSetIteratorU32FlatHashMapPolicyHeapEntry::arrow(&raw const it)).second
        } else {
            std::ptr::null_mut::<HeapEntry>()
        }
    }

    pub unsafe fn get_entry_by_id_mut(this: *mut Self, id: u32) -> *mut HeapEntry {
        Self::get_entry_by_id(this, id) as *mut HeapEntry
    }

    pub unsafe fn print(this: *mut Self, max_depth: i32) {
        HeapEntry::print(Self::root(this), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr(), max_depth, 0);
    }
}

/// We split IDs on evens for embedder objects (see
/// HeapObjectsMap::GenerateId) and odds for native objects.
pub static INTERNAL_ROOT_OBJECT_ID: rt::Const<u32> = rt::Const::new(1);

pub static GC_ROOTS_OBJECT_ID: rt::Const<u32> = rt::Const::new(3);

pub static GC_ROOTS_FIRST_SUBROOT_ID: rt::Const<u32> = rt::Const::new(5);

pub static FIRST_AVAILABLE_OBJECT_ID: rt::Const<u32> = rt::Const::new(59);

pub static FIRST_AVAILABLE_NATIVE_ID: rt::Const<u32> = rt::Const::new(2);

pub unsafe fn get_external_string_resource(object: Tagged<ExternalString>) -> *const ExternalStringResourceBase {
    if is_external_one_byte_string_heap_object(object.base) {
        return ExternalOneByteString::resource(
            cast::<Tagged<ExternalString>, Tagged<ExternalOneByteString>, ExternalOneByteString, ExternalString>(
                object,
            )
            .arrow(),
        ) as *const ExternalStringResourceBase;
    }
    ExternalTwoByteString::resource(
        cast::<Tagged<ExternalString>, Tagged<ExternalTwoByteString>, ExternalTwoByteString, ExternalString>(object)
            .arrow(),
    ) as *const ExternalStringResourceBase
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn external_string_size_for_snapshot(object: Tagged<ExternalString>) -> i32 {
    let resource = get_external_string_resource(object);
    let external_string_size: usize =
        if !resource.is_null() { ExternalStringResourceBase::dyn_estimate_memory_usage(resource) } else { 0 };
    if external_string_size == ExternalStringResourceBase::DEFAULT_MEMORY_ESTIMATE {
        return ExternalString::external_payload_size(object.arrow());
    }
    saturated_cast::<
        usize,
        i32,
        { SATURATE_FAST_OP_IS_SUPPORTED_2 },
        SaturateFastOp<i32, usize>,
        DstRangeRelationToSrcRangeImplSigned<i32, usize>,
    >(external_string_size)
}

pub unsafe fn size_for_snapshot(object: TaggedHeapObject) -> i32 {
    // Since read-only space can be shared among Isolates, and JS developers have
    // no control over the size of read-only space, we represent read-only objects
    // as having zero size.
    if HeapLayout::in_read_only_space(object) {
        return 0;
    }
    let mut size = HeapObject::size(object.arrow());
    if is_external_string_heap_object(object) {
        size = size.wrapping_add(external_string_size_for_snapshot(cast::<
            TaggedHeapObject,
            Tagged<ExternalString>,
            ExternalString,
            HeapObject,
        >(object)));
    }
    size
}

impl HeapObjectsMap {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        (*this).next_id = *FIRST_AVAILABLE_OBJECT_ID.p();
        (*this).next_native_id = *FIRST_AVAILABLE_NATIVE_ID.p();
        HashMap::construct(
            &raw mut (*this).entries_map,
            DEFAULT_HASH_MAP_CAPACITY,
            rt::zeroed!(DefaultAllocationPolicy),
        );
        (*this).entries = vector::<EntryInfo, allocator<EntryInfo>>::new();
        (*this).time_intervals = vector::<TimeInterval, allocator<TimeInterval>>::new();
        (*this).merged_native_entries_map = UnorderedMapUsizeVoid_2::new();
        (*this).heap = heap;
        // The dummy element at zero index is needed as entries_map cannot hold
        // an entry with zero value. Otherwise it's impossible to tell if
        // lookup_or_insert has added a new item or just returning exisiting one
        // having the value of zero.
        vector::<EntryInfo, allocator<EntryInfo>>::emplace_back_i32(&raw mut (*this).entries, 0, NULL_ADDRESS, 0, true);
    }

    pub unsafe fn contains_entry_with_id_for_testing(this: *const Self, id: u32) -> bool {
        for entry in rt::each(
            vector::<EntryInfo, allocator<EntryInfo>>::begin(&raw const (*this).entries).__i,
            vector::<EntryInfo, allocator<EntryInfo>>::end(&raw const (*this).entries).__i,
        ) {
            if (*entry).id == id {
                return true;
            }
        }
        false
    }

    pub unsafe fn move_object(this: *mut Self, from: usize, to: usize, object_size: i32) -> bool {
        if from == to {
            return false;
        }
        let from_value = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::remove_key(
            &raw mut (*this).entries_map.base,
            &(from as *mut rt::c_void),
            compute_address_hash(from),
        );
        if from_value.is_null() {
            // It may occur that some untracked object moves to an address X and there
            // is a tracked object at that address. In this case we should remove the
            // entry as we know that the object has died.
            let to_value = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::remove_key(
                &raw mut (*this).entries_map.base,
                &(to as *mut rt::c_void),
                compute_address_hash(to),
            );
            if !to_value.is_null() {
                let to_entry_info_index = to_value as usize as i32;
                (*vector::<EntryInfo, allocator<EntryInfo>>::at_mut(
                    &raw mut (*this).entries,
                    to_entry_info_index as usize,
                ))
                .addr = NULL_ADDRESS;
            }
        } else {
            let to_entry = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup_or_insert_void(
                &raw mut (*this).entries_map.base,
                &(to as *mut rt::c_void),
                compute_address_hash(to),
            );
            if !(*to_entry).value.is_null() {
                // We found the existing entry with to address for an old object.
                // Without this operation we will have two EntryInfo's with the same
                // value in addr field. It is bad because later at remove_dead_entries
                // one of this entry will be removed with the corresponding entries_map
                // entry.
                let to_entry_info_index = (*to_entry).value as usize as i32;
                (*vector::<EntryInfo, allocator<EntryInfo>>::at_mut(
                    &raw mut (*this).entries,
                    to_entry_info_index as usize,
                ))
                .addr = NULL_ADDRESS;
            }
            let from_entry_info_index = from_value as usize as i32;
            (*vector::<EntryInfo, allocator<EntryInfo>>::at_mut(
                &raw mut (*this).entries,
                from_entry_info_index as usize,
            ))
            .addr = to;
            // Size of an object can change during its life, so to keep information
            // about the object in entries consistent, we have to adjust size when the
            // object is migrated.
            if V8_FLAGS.heap_profiler_trace_objects.to_bool() {
                print_f(
                    c"Move object from %p to %p old size %6d new size %6d\n".as_ptr(),
                    rt::va!(
                        from as *mut rt::c_void,
                        to as *mut rt::c_void,
                        (*vector::<EntryInfo, allocator<EntryInfo>>::at_mut(
                            &raw mut (*this).entries,
                            from_entry_info_index as usize
                        ))
                        .size,
                        object_size
                    ),
                );
            }
            (*vector::<EntryInfo, allocator<EntryInfo>>::at_mut(
                &raw mut (*this).entries,
                from_entry_info_index as usize,
            ))
            .size = object_size as u32;
            (*to_entry).value = from_value;
        }
        !from_value.is_null()
    }

    pub unsafe fn update_object_size(this: *mut Self, addr: usize, size: i32) {
        Self::find_or_add_entry(this, addr, size as u32, MarkEntryAccessed::No, IsNativeObject::No);
    }

    pub unsafe fn find_entry(this: *mut Self, addr: usize) -> u32 {
        let entry = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup(
            &raw const (*this).entries_map.base,
            &(addr as *mut rt::c_void),
            compute_address_hash(addr),
        );
        if entry.is_null() {
            return v8_profiler::HeapProfiler::UNKNOWN_OBJECT_ID;
        }
        let entry_index = (*entry).value as usize as i32;
        let entry_info =
            vector::<EntryInfo, allocator<EntryInfo>>::at_mut(&raw mut (*this).entries, entry_index as usize);
        (*entry_info).id
    }

    pub unsafe fn find_or_add_entry(
        this: *mut Self,
        addr: usize,
        size: u32,
        accessed: MarkEntryAccessed,
        is_native_object: IsNativeObject,
    ) -> u32 {
        let accessed_bool = matches!(accessed, MarkEntryAccessed::Yes);
        let is_native_object_bool = matches!(is_native_object, IsNativeObject::Yes);
        let entry = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup_or_insert_void(
            &raw mut (*this).entries_map.base,
            &(addr as *mut rt::c_void),
            compute_address_hash(addr),
        );
        if !(*entry).value.is_null() {
            let entry_index = (*entry).value as usize as i32;
            let entry_info =
                vector::<EntryInfo, allocator<EntryInfo>>::at_mut(&raw mut (*this).entries, entry_index as usize);
            (*entry_info).accessed = accessed_bool;
            if V8_FLAGS.heap_profiler_trace_objects.to_bool() {
                print_f(
                    c"Update object size : %p with old size %d and new size %d\n".as_ptr(),
                    rt::va!(addr as *mut rt::c_void, (*entry_info).size, size),
                );
            }
            (*entry_info).size = size;
            return (*entry_info).id;
        }
        (*entry).value = vector::<EntryInfo, allocator<EntryInfo>>::size(&raw const (*this).entries) as *mut rt::c_void;
        let id: u32 = if is_native_object_bool { Self::get_next_native_id(this) } else { Self::get_next_id(this) };
        vector::<EntryInfo, allocator<EntryInfo>>::push_back_move_4(
            &raw mut (*this).entries,
            &mut EntryInfo::new(id, addr, size, accessed_bool),
        );
        id
    }

    pub unsafe fn find_merged_native_entry(this: *mut Self, addr: *mut rt::c_void) -> u32 {
        let it = UnorderedMapUsizeVoid_2::find_mut(&raw mut (*this).merged_native_entries_map, &raw const addr);
        if crate::lib::unordered_map::eq::<*mut rt::c_void, usize>(
            it,
            UnorderedMapUsizeVoid_2::end_mut(&raw mut (*this).merged_native_entries_map),
        ) {
            return v8_profiler::HeapProfiler::UNKNOWN_OBJECT_ID;
        }
        (*vector::<EntryInfo, allocator<EntryInfo>>::index_mut(&raw mut (*this).entries, (*it.arrow()).second)).id
    }

    pub unsafe fn add_merged_native_entry(this: *mut Self, addr: *mut rt::c_void, canonical_addr: usize) {
        let entry = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup(
            &raw const (*this).entries_map.base,
            &(canonical_addr as *mut rt::c_void),
            compute_address_hash(canonical_addr),
        );
        UnorderedMapUsizeVoid_2::insert_move::<pair<*mut rt::c_void, usize>>(
            &raw mut (*this).merged_native_entries_map,
            &mut pair::<*mut rt::c_void, usize>::with_u1(addr, (*entry).value as usize),
        );
    }

    pub unsafe fn clear_merged_native_entries(this: *mut Self) {
        UnorderedMapUsizeVoid_2::clear_2(&raw mut (*this).merged_native_entries_map);
    }

    pub unsafe fn stop_heap_objects_tracking(this: *mut Self) {
        vector::<TimeInterval, allocator<TimeInterval>>::clear(&raw mut (*this).time_intervals);
    }

    pub unsafe fn update_heap_objects_map(this: *mut Self) {
        if V8_FLAGS.heap_profiler_trace_objects.to_bool() {
            print_f(
                c"Begin HeapObjectsMap::UpdateHeapObjectsMap. map has %d entries.\n".as_ptr(),
                rt::va!(TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::occupancy(
                    &raw const (*this).entries_map.base
                )),
            );
        }
        Heap::precise_collect_all_garbage(
            (*this).heap,
            GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
            GarbageCollectionReason::HeapProfiler,
            NO_GC_CALLBACK_FLAGS,
        );
        rt::object!(iterator = CombinedHeapObjectIterator::construct((*this).heap, HeapObjectsFiltering::NoFiltering));
        let mut obj = CombinedHeapObjectIterator::next(iterator);
        while !obj.is_null() {
            'next: {
                Self::find_or_add_entry(
                    this,
                    obj.address(),
                    size_for_snapshot(obj) as u32,
                    MarkEntryAccessed::Yes,
                    IsNativeObject::No,
                );
                if V8_FLAGS.heap_profiler_trace_objects.to_bool() {
                    if is_inaccessible(obj) {
                        break 'next;
                    }
                    let object_size = HeapObject::size(obj.arrow());
                    print_f(
                        c"Update object      : %p %6d. Next address is %p\n".as_ptr(),
                        rt::va!(
                            obj.address() as *mut rt::c_void,
                            object_size,
                            obj.address().wrapping_add(object_size as usize) as *mut rt::c_void
                        ),
                    );
                }
            }
            obj = CombinedHeapObjectIterator::next(iterator);
        }
        Self::remove_dead_entries(this);
        if V8_FLAGS.heap_profiler_trace_objects.to_bool() {
            print_f(
                c"End HeapObjectsMap::UpdateHeapObjectsMap. map has %d entries.\n".as_ptr(),
                rt::va!(TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::occupancy(
                    &raw const (*this).entries_map.base
                )),
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn push_heap_objects_stats(this: *mut Self, stream: *mut OutputStream, timestamp_us: *mut isize) -> u32 {
        Self::update_heap_objects_map(this);
        vector::<TimeInterval, allocator<TimeInterval>>::emplace_back_10::<u32>(
            &raw mut (*this).time_intervals,
            (*this).next_id,
        );
        let prefered_chunk_size = OutputStream::dyn_get_chunk_size(stream);
        rt::scoped!(vector<HeapStatsUpdate, allocator<HeapStatsUpdate>>, stats_buffer = vector::<HeapStatsUpdate, allocator<HeapStatsUpdate>>::new());
        let mut entry_info = vector::<EntryInfo, allocator<EntryInfo>>::front_mut(&raw mut (*this).entries);
        let end_entry_info = vector::<EntryInfo, allocator<EntryInfo>>::back_mut(&raw mut (*this).entries).add(1);
        let mut time_interval_index: usize = 0;
        while time_interval_index
            < vector::<TimeInterval, allocator<TimeInterval>>::size(&raw const (*this).time_intervals)
        {
            let time_interval = vector::<TimeInterval, allocator<TimeInterval>>::index_mut(
                &raw mut (*this).time_intervals,
                time_interval_index,
            );
            let time_interval_id = (*time_interval).id;
            let mut entries_size: u32 = 0;
            let start_entry_info = entry_info;
            while entry_info < end_entry_info && (*entry_info).id < time_interval_id {
                entries_size = entries_size.wrapping_add((*entry_info).size);
                entry_info = entry_info.add(1);
            }
            let entries_count = rt::ptr_diff(entry_info, start_entry_info) as u32;
            if (*time_interval).count != entries_count || (*time_interval).size != entries_size {
                let a = time_interval_index as u32;
                (*time_interval).count = entries_count;
                let p = &raw mut (*time_interval).count;
                (*time_interval).size = entries_size;
                let p_2 = &raw mut (*time_interval).size;
                vector::<HeapStatsUpdate, allocator<HeapStatsUpdate>>::emplace_back_5::<u32, u32, u32>(
                    &raw mut stats_buffer,
                    a,
                    *p,
                    *p_2,
                );
                if vector::<HeapStatsUpdate, allocator<HeapStatsUpdate>>::size(&raw const stats_buffer) as i32
                    >= prefered_chunk_size
                {
                    let result = OutputStream::dyn_write_heap_stats_chunk(
                        stream,
                        vector::<HeapStatsUpdate, allocator<HeapStatsUpdate>>::front_mut(&raw mut stats_buffer),
                        vector::<HeapStatsUpdate, allocator<HeapStatsUpdate>>::size(&raw const stats_buffer) as i32,
                    );
                    if matches!(result, WriteResult::Abort) {
                        return Self::last_assigned_id(this);
                    }
                    vector::<HeapStatsUpdate, allocator<HeapStatsUpdate>>::clear(&raw mut stats_buffer);
                }
            }
            time_interval_index += 1;
        }
        if !vector::<HeapStatsUpdate, allocator<HeapStatsUpdate>>::empty(&raw const stats_buffer) {
            let result = OutputStream::dyn_write_heap_stats_chunk(
                stream,
                vector::<HeapStatsUpdate, allocator<HeapStatsUpdate>>::front_mut(&raw mut stats_buffer),
                vector::<HeapStatsUpdate, allocator<HeapStatsUpdate>>::size(&raw const stats_buffer) as i32,
            );
            if matches!(result, WriteResult::Abort) {
                return Self::last_assigned_id(this);
            }
        }
        OutputStream::end_of_stream(stream);
        if !timestamp_us.is_null() {
            *timestamp_us = TimeDelta::in_microseconds(
                &(*vector::<TimeInterval, allocator<TimeInterval>>::back_mut(&raw mut (*this).time_intervals))
                    .timestamp
                    .base
                    .sub(
                        (*vector::<TimeInterval, allocator<TimeInterval>>::front_mut(&raw mut (*this).time_intervals))
                            .timestamp,
                    ),
            );
        }
        Self::last_assigned_id(this)
    }

    pub unsafe fn remove_dead_entries(this: *mut Self) {
        // Build up temporary reverse map.
        rt::scoped!(UnorderedMapVoidUsize, reverse_merged_native_entries_map = UnorderedMapVoidUsize::new());
        let mut begin = UnorderedMapUsizeVoid_2::begin_mut(&raw mut (*this).merged_native_entries_map);
        let end = UnorderedMapUsizeVoid_2::end_mut(&raw mut (*this).merged_native_entries_map);
        while !crate::lib::unordered_map::eq::<*mut rt::c_void, usize>(begin, end) {
            let it = begin.deref() as *const pair<*mut rt::c_void, usize>;
            UnorderedMapVoidUsize::emplace::<
                *const usize,
                *const *mut rt::c_void,
                *const usize,
                *const *mut rt::c_void,
                usize,
                *mut rt::c_void,
            >(&raw mut reverse_merged_native_entries_map, &raw const (*it).second, &raw const (*it).first);
            __hash_map_iterator::<__hash_iterator<*mut HashNodeUsizeVoid_2>>::inc(&raw mut begin);
        }
        let mut first_free_entry: usize = 1;
        let mut i: usize = 1;
        while i < vector::<EntryInfo, allocator<EntryInfo>>::size(&raw const (*this).entries) {
            let entry_info = vector::<EntryInfo, allocator<EntryInfo>>::at_mut(&raw mut (*this).entries, i);
            let merged_reverse_it =
                UnorderedMapVoidUsize::find_mut(&raw mut reverse_merged_native_entries_map, &raw const i);
            if (*entry_info).accessed {
                if first_free_entry != i {
                    EntryInfo::assign(
                        vector::<EntryInfo, allocator<EntryInfo>>::at_mut(&raw mut (*this).entries, first_free_entry),
                        entry_info,
                    );
                }
                (*vector::<EntryInfo, allocator<EntryInfo>>::at_mut(&raw mut (*this).entries, first_free_entry))
                    .accessed = false;
                let entry = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup(
                    &raw const (*this).entries_map.base,
                    &((*entry_info).addr as *mut rt::c_void),
                    compute_address_hash((*entry_info).addr),
                );
                (*entry).value = first_free_entry as *mut rt::c_void;
                if !crate::lib::unordered_map::eq::<usize, *mut rt::c_void>(
                    merged_reverse_it,
                    UnorderedMapVoidUsize::end_mut(&raw mut reverse_merged_native_entries_map),
                ) {
                    let it = UnorderedMapUsizeVoid_2::find_mut(
                        &raw mut (*this).merged_native_entries_map,
                        &raw const (*merged_reverse_it.arrow()).second,
                    );
                    (*it.arrow()).second = first_free_entry;
                }
                first_free_entry = first_free_entry.wrapping_add(1);
            } else if (*entry_info).addr != 0 {
                TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::remove_key(
                    &raw mut (*this).entries_map.base,
                    &((*entry_info).addr as *mut rt::c_void),
                    compute_address_hash((*entry_info).addr),
                );
                if !crate::lib::unordered_map::eq::<usize, *mut rt::c_void>(
                    merged_reverse_it,
                    UnorderedMapVoidUsize::end_mut(&raw mut reverse_merged_native_entries_map),
                ) {
                    UnorderedMapUsizeVoid_2::erase_k(
                        &raw mut (*this).merged_native_entries_map,
                        &raw const (*merged_reverse_it.arrow()).second,
                    );
                }
            }
            i = i.wrapping_add(1);
        }
        vector::<EntryInfo, allocator<EntryInfo>>::erase_wrap_iter_ptr___wrap_iter_2::<21>(
            &raw mut (*this).entries,
            __wrap_iter::<*const EntryInfo>::from_ptr(
                vector::<EntryInfo, allocator<EntryInfo>>::begin_mut(&raw mut (*this).entries)
                    .add(first_free_entry as isize),
            ),
            __wrap_iter::<*const EntryInfo>::from_ptr(vector::<EntryInfo, allocator<EntryInfo>>::end_mut(
                &raw mut (*this).entries,
            )),
        );
    }
}

impl V8HeapExplorer {
    pub unsafe fn construct(
        this: *mut Self,
        snapshot: *mut HeapSnapshot,
        progress: *mut SnapshottingProgressReportingInterface,
        resolver: *mut HeapProfilerContextNameResolver,
    ) {
        *(this as *mut HeapEntriesAllocator) = HeapEntriesAllocator::new();
        (*this).base.vptr = rt::table!(V8_HEAP_EXPLORER_VTABLE);
        (*this).heap = HeapObjectsMap::heap(HeapProfiler::heap_object_map(HeapSnapshot::profiler(snapshot)));
        (*this).snapshot = snapshot;
        (*this).names = HeapProfiler::names(HeapSnapshot::profiler((*this).snapshot));
        (*this).heap_object_map = HeapProfiler::heap_object_map(HeapSnapshot::profiler((*this).snapshot));
        (*this).progress = progress;
        (*this).generator = std::ptr::null_mut::<HeapSnapshotGenerator>();
        (*this).native_context_tag_map = UnorderedMapNativeContextTagInfo::new();
        (*this).strong_gc_subroot_names =
            unordered_map::<TaggedHeapObject, *const i8, ObjectHasher, KeyEqualSafe>::new();
        (*this).user_roots = UnorderedSetNativeContext::new();
        (*this).script_sources = FlatHashSetString::new();
        (*this).native_context_name_resolver = resolver;
        (*this).visited_fields = VectorBool::new();
    }

    pub unsafe fn allocate_entry(this: *mut Self, ptr: *mut rt::c_void) -> *mut HeapEntry {
        Self::add_entry(
            this,
            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(ptr as usize)),
        )
    }

    pub unsafe fn allocate_entry_smi(this: *mut Self, smi: TaggedSmi) -> *mut HeapEntry {
        let id = HeapObjectsMap::get_next_id((*this).heap_object_map);
        let entry =
            HeapSnapshot::add_entry((*this).snapshot, HeapEntryType::HeapNumber, c"smi number".as_ptr(), id, 0, 0);
        // XXX: Smis do not appear in CombinedHeapObjectIterator, so we need to
        // extract the references here
        Self::extract_number_reference(this, entry, TaggedObject::from_tagged_impl(smi.base));
        entry
    }

    pub unsafe fn get_location_function(this: *mut Self, object: TaggedHeapObject) -> Tagged<JSFunction> {
        if is_js_function_heap_object(object) {
            return cast::<TaggedHeapObject, Tagged<JSFunction>, JSFunction, HeapObject>(object);
        } else if is_js_generator_object_heap_object(object) {
            let gen_ = cast::<TaggedHeapObject, Tagged<JSGeneratorObject>, JSGeneratorObject, HeapObject>(object);
            return JSGeneratorObject::function(gen_.arrow());
        } else if is_js_object_heap_object(object) {
            let obj = cast::<TaggedHeapObject, Tagged<JSObject>, JSObject, HeapObject>(object);
            let maybe_constructor =
                Self::get_constructor(Heap::isolate((*this).heap), <Tagged<JSReceiver>>::from_tagged::<JSObject>(obj));
            return maybe_constructor;
        }
        <Tagged<JSFunction>>::new()
    }

    pub unsafe fn extract_location(this: *mut Self, entry: *mut HeapEntry, object: TaggedHeapObject) {
        let func = Self::get_location_function(this, object);
        if !func.base.is_null() {
            Self::extract_location_for_js_function(this, entry, func);
        }
    }

    pub unsafe fn extract_location_for_js_function(this: *mut Self, entry: *mut HeapEntry, func: Tagged<JSFunction>) {
        if !is_script_heap_object(SharedFunctionInfo::script(JSFunction::shared(func.arrow()).arrow())) {
            return;
        }
        let script = cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
            JSFunction::shared(func.arrow()).arrow(),
        ));
        let script_id = Script::id(script.arrow());
        let start = SharedFunctionInfo::start_position(JSFunction::shared(func.arrow()).arrow());
        let mut info = ScriptPositionInfo::new();
        if Script::has_line_ends(script.arrow()) {
            Script::get_position_info(script.arrow(), start, &raw mut info, OffsetFlag::WithOffset);
        } else {
            Script::get_position_info_with_line_ends(
                script.arrow(),
                start,
                &raw mut info,
                HeapSnapshot::get_script_line_ends((*this).snapshot, Script::id(script.arrow())),
                OffsetFlag::WithOffset,
            );
        }
        let script_entry = Self::get_entry(this, TaggedObject::from_tagged_impl(script.base.base));
        HeapSnapshot::add_location((*this).snapshot, entry, script_entry, script_id, info.line, info.column);
    }

    pub unsafe fn add_entry(this: *mut Self, object: TaggedHeapObject) -> *mut HeapEntry {
        if is_wasm_null_heap_object(object) {
            return Self::add_entry_with_type(this, object, HeapEntryType::Native, c"null (wasm)".as_ptr());
        }
        let instance_type = Map::instance_type(HeapObject::map(object.arrow()).arrow());
        if is_js_object(instance_type) {
            if is_js_function(instance_type) {
                let func = cast::<TaggedHeapObject, Tagged<JSFunction>, JSFunction, HeapObject>(object);
                let shared = JSFunction::shared(func.arrow());
                let mut name = StringsStorage::get_name(
                    (*this).names,
                    <Tagged<Name>>::from_tagged::<String>(SharedFunctionInfo::name(shared.arrow())),
                );
                return Self::add_entry_with_type(this, object, HeapEntryType::Closure, name);
            } else if is_js_bound_function(instance_type) {
                return Self::add_entry_with_type(this, object, HeapEntryType::Closure, c"native_bind".as_ptr());
            }
            if is_js_regexp(instance_type) {
                let re = cast::<TaggedHeapObject, Tagged<JSRegExp>, JSRegExp, HeapObject>(object);
                let mut name: *const i8 = if JSRegExp::has_data(re.arrow()) {
                    StringsStorage::get_name(
                        (*this).names,
                        <Tagged<Name>>::from_tagged::<String>(JSRegExp::source(
                            re.arrow(),
                            IsolateForSandbox::new::<Isolate>(Self::isolate(this)),
                        )),
                    )
                } else {
                    c"JSRegExp (uninitialized)".as_ptr()
                };
                return Self::add_entry_with_type(this, object, HeapEntryType::RegExp, name);
            }
            // TODO(v8:12674) Fix and run full gcmole.
            let mut name = StringsStorage::get_name(
                (*this).names,
                <Tagged<Name>>::from_tagged::<String>(Self::get_constructor_name(
                    Heap::isolate((*this).heap),
                    cast::<TaggedHeapObject, Tagged<JSObject>, JSObject, HeapObject>(object),
                )),
            );
            if is_js_global_object(instance_type) {
                let mut maybe_context = JSReceiver::get_creation_context(
                    cast::<TaggedHeapObject, Tagged<JSGlobalObject>, JSGlobalObject, HeapObject>(object).arrow()
                        as *const JSReceiver,
                );
                check!(maybe_context.base.base.base.base.base.has_value(), c"maybe_context.has_value()");
                let it = UnorderedMapNativeContextTagInfo::find_mut(
                    &raw mut (*this).native_context_tag_map,
                    &cast::<Tagged<NativeContext>, TaggedHeapObject, HeapObject, NativeContext>(*optional::<
                        Tagged<NativeContext>,
                    >::value_mut(
                        &raw mut maybe_context,
                    )),
                );
                if !crate::lib::unordered_map::eq::<TaggedHeapObject, NativeContextTagInfo>(
                    it,
                    UnorderedMapNativeContextTagInfo::end_mut(&raw mut (*this).native_context_tag_map),
                ) && !(*it.arrow()).second.tag.is_null()
                {
                    name = StringsStorage::get_formatted(
                        (*this).names,
                        c"%s [JSGlobalObject] / %s".as_ptr(),
                        rt::va!(name, (*it.arrow()).second.tag),
                    );
                } else {
                    name = StringsStorage::get_formatted((*this).names, c"%s [JSGlobalObject]".as_ptr(), rt::va!(name));
                }
            } else if is_js_global_proxy(instance_type) {
                let mut maybe_context = JSReceiver::get_creation_context(
                    cast::<TaggedHeapObject, Tagged<JSGlobalProxy>, JSGlobalProxy, HeapObject>(object).arrow()
                        as *const JSReceiver,
                );
                if maybe_context.base.base.base.base.base.has_value() {
                    let it = UnorderedMapNativeContextTagInfo::find_mut(
                        &raw mut (*this).native_context_tag_map,
                        &cast::<Tagged<NativeContext>, TaggedHeapObject, HeapObject, NativeContext>(*optional::<
                            Tagged<NativeContext>,
                        >::value_mut(
                            &raw mut maybe_context,
                        )),
                    );
                    if !crate::lib::unordered_map::eq::<TaggedHeapObject, NativeContextTagInfo>(
                        it,
                        UnorderedMapNativeContextTagInfo::end_mut(&raw mut (*this).native_context_tag_map),
                    ) && !(*it.arrow()).second.tag.is_null()
                    {
                        name = StringsStorage::get_formatted(
                            (*this).names,
                            c"%s [JSGlobalProxy] / %s".as_ptr(),
                            rt::va!(name, (*it.arrow()).second.tag),
                        );
                    } else {
                        name =
                            StringsStorage::get_formatted((*this).names, c"%s [JSGlobalProxy]".as_ptr(), rt::va!(name));
                    }
                } else {
                    name = StringsStorage::get_formatted(
                        (*this).names,
                        c"%s [JSGlobalProxy] / <detached>".as_ptr(),
                        rt::va!(name),
                    );
                }
            }
            let it = UnorderedMapNativeContextTagInfo::find_mut(
                &raw mut (*this).native_context_tag_map,
                &cast::<TaggedHeapObject, TaggedHeapObject, HeapObject, HeapObject>(object),
            );
            if !crate::lib::unordered_map::eq::<TaggedHeapObject, NativeContextTagInfo>(
                it,
                UnorderedMapNativeContextTagInfo::end_mut(&raw mut (*this).native_context_tag_map),
            ) {
                if !(*it.arrow()).second.tag.is_null() {
                    name = StringsStorage::get_formatted(
                        (*this).names,
                        c"%s (%s) / %s".as_ptr(),
                        rt::va!(name, (*it.arrow()).second.postfix, (*it.arrow()).second.tag),
                    );
                } else {
                    name = StringsStorage::get_formatted(
                        (*this).names,
                        c"%s (%s)".as_ptr(),
                        rt::va!(name, (*it.arrow()).second.postfix),
                    );
                }
            }
            return Self::add_entry_with_type(this, object, HeapEntryType::Object, name);
        } else if is_string(instance_type) {
            let string = cast::<TaggedHeapObject, Tagged<String>, String, HeapObject>(object);
            if is_cons_string(string.base) {
                return Self::add_entry_with_type(
                    this,
                    object,
                    HeapEntryType::ConsString,
                    c"(concatenated string)".as_ptr(),
                );
            } else if is_sliced_string_heap_object(string.base) {
                return Self::add_entry_with_type(
                    this,
                    object,
                    HeapEntryType::SlicedString,
                    c"(sliced string)".as_ptr(),
                );
            } else {
                let mut name: *const i8 = if Self::is_script_source(this, string) {
                    StringsStorage::get_untruncated((*this).names, string)
                } else {
                    StringsStorage::get_name((*this).names, <Tagged<Name>>::from_tagged::<String>(string))
                };
                return Self::add_entry_with_type(this, object, HeapEntryType::String, name);
            }
        } else if is_symbol(instance_type) {
            if Symbol::is_any_private(cast::<TaggedHeapObject, Tagged<Symbol>, Symbol, HeapObject>(object).arrow()) {
                return Self::add_entry_with_type(this, object, HeapEntryType::Symbol, c"private symbol".as_ptr());
            } else {
                return Self::add_entry_with_type(this, object, HeapEntryType::Symbol, c"symbol".as_ptr());
            }
        } else if is_bigint(instance_type) {
            return Self::add_entry_with_type(this, object, HeapEntryType::BigInt, c"bigint".as_ptr());
        } else if is_instruction_stream(instance_type) {
            return Self::add_entry_with_type(
                this,
                object,
                HeapEntryType::Code,
                c"system / InstructionStream".as_ptr(),
            );
        } else if is_code(instance_type) {
            return Self::add_entry_with_type(this, object, HeapEntryType::Code, c"system / Code".as_ptr());
        } else if is_shared_function_info(instance_type) {
            let mut name: *const i8 = c"system / SharedFunctionInfo".as_ptr();
            let shared_name = SharedFunctionInfo::name(
                cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(object).arrow(),
            );
            if String::length(shared_name.arrow()) > 0 {
                name = StringsStorage::get_formatted(
                    (*this).names,
                    c"%s / %s".as_ptr(),
                    rt::va!(
                        name,
                        StringsStorage::get_name((*this).names, <Tagged<Name>>::from_tagged::<String>(shared_name))
                    ),
                );
            }
            return Self::add_entry_with_type(this, object, HeapEntryType::Code, name);
        } else if is_script(instance_type) {
            let name_obj = Script::name(cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(object).arrow());
            let mut name: *const i8 = c"system / Script".as_ptr();
            if heap_object::is_string(name_obj) {
                name = StringsStorage::get_formatted(
                    (*this).names,
                    c"%s / %s".as_ptr(),
                    rt::va!(
                        name,
                        StringsStorage::get_name(
                            (*this).names,
                            <Tagged<Name>>::from_tagged::<String>(
                                cast::<TaggedObject, Tagged<String>, String, Object>(name_obj)
                            )
                        )
                    ),
                );
            }
            return Self::add_entry_with_type(this, object, HeapEntryType::Code, name);
        } else if is_native_context(instance_type) {
            let mut name: *const i8 = c"system / NativeContext".as_ptr();
            let it = UnorderedMapNativeContextTagInfo::find_mut(
                &raw mut (*this).native_context_tag_map,
                &cast::<TaggedHeapObject, TaggedHeapObject, HeapObject, HeapObject>(object),
            );
            if !crate::lib::unordered_map::eq::<TaggedHeapObject, NativeContextTagInfo>(
                it,
                UnorderedMapNativeContextTagInfo::end_mut(&raw mut (*this).native_context_tag_map),
            ) && !(*it.arrow()).second.tag.is_null()
            {
                name = StringsStorage::get_formatted(
                    (*this).names,
                    c"%s / %s".as_ptr(),
                    rt::va!(name, (*it.arrow()).second.tag),
                );
            }
            return Self::add_entry_with_type(this, object, HeapEntryType::Native, name);
        } else if is_context(instance_type) {
            let context = cast::<TaggedHeapObject, Tagged<Context>, Context, HeapObject>(object);
            let scope_info = cast::<TaggedObject, Tagged<ScopeInfo>, ScopeInfo, Object>(Context::get(
                context.arrow(),
                ContextField::SCOPE_INFO_INDEX as i32,
                RELAXED_LOAD,
            ));
            let scope_info_id = HeapObjectsMap::find_or_add_entry(
                (*this).heap_object_map,
                scope_info.base.address(),
                size_for_snapshot(scope_info.base) as u32,
                MarkEntryAccessed::Yes,
                IsNativeObject::No,
            );
            return Self::add_entry_with_type(
                this,
                object,
                HeapEntryType::Object,
                StringsStorage::get_formatted(
                    (*this).names,
                    c"system / Context / scope @%u".as_ptr(),
                    rt::va!(scope_info_id),
                ),
            );
        } else if is_heap_number(instance_type) {
            return Self::add_entry_with_type(this, object, HeapEntryType::HeapNumber, c"heap number".as_ptr());
        } else if is_oddball(instance_type) {
            let mut name =
                Oddball::to_string(cast::<TaggedHeapObject, Tagged<Oddball>, Oddball, HeapObject>(object).arrow());
            return Self::add_entry_with_type(
                this,
                object,
                HeapEntryType::Native,
                StringsStorage::get_name((*this).names, <Tagged<Name>>::from_tagged::<String>(name)),
            );
        } else if is_cpp_heap_external_object(instance_type) {
            return Self::add_entry_with_type(
                this,
                object,
                HeapEntryType::Object,
                c"system / CppHeapExternal".as_ptr(),
            );
        }
        if is_wasm_object(instance_type) {
            let info = Map::wasm_type_info(HeapObject::map(object.arrow()).arrow());
            rt::object!(sb = StringBuilder::construct());
            CanonicalTypeNamesProvider::print_type_name(
                get_canonical_type_names_provider(),
                sb,
                WasmTypeInfo::type_index(info.arrow()),
                IndexAsComment::DontPrintIndex,
            );
            shl_i8(shl(sb, c" (wasm)".as_ptr()), 0);
            let mut name = StringsStorage::get_copy((*this).names, StringBuilder::start(sb));
            return Self::add_entry_with_type(this, object, HeapEntryType::Object, name);
        }
        if is_cpp_gc_managed_base(instance_type) {
            let mut size = size_for_snapshot(object) as usize;
            let managed = cast::<TaggedHeapObject, Tagged<CppGCManagedBase>, CppGCManagedBase, HeapObject>(object);
            let tag_name = to_string(CppGCManagedWrapper::type_id(CppGCManagedBase::get_wrapper(managed.arrow())));
            let mut name =
                StringsStorage::get_formatted((*this).names, c"system / CppGCManaged (%s)".as_ptr(), rt::va!(tag_name));
            if matches!(
                CppGCManagedWrapper::type_id(CppGCManagedBase::get_wrapper(managed.arrow())),
                ManagedTypeId::WasmNativeModule
            ) {
                let no_gc = DisallowGarbageCollection::new();
                size = NativeModule::estimate_current_memory_consumption(CppGCManaged::<NativeModule>::raw::<
                    { TypeIdForManaged::<NativeModule>::VALUE as u32 },
                >(
                    cast::<
                        Tagged<CppGCManagedBase>,
                        Tagged<CppGCManaged<NativeModule>>,
                        CppGCManaged<NativeModule>,
                        CppGCManagedBase,
                    >(managed)
                    .arrow(),
                    no_gc,
                ));
            }
            return Self::add_entry_usize(this, object.address(), HeapEntryType::Native, name, size);
        }
        if is_foreign(instance_type) {
            let foreign = cast::<TaggedHeapObject, Tagged<Foreign>, Foreign, HeapObject>(object);
            let tag = Foreign::get_tag(foreign.arrow());
            let mut size = size_for_snapshot(object) as usize;
            let mut name: *const i8 = c"system / Foreign".as_ptr();
            if ANY_MANAGED_EXTERNAL_POINTER_TAG_RANGE.contains(tag) {
                let tag_name = v8_internal::to_string(tag);
                name =
                    StringsStorage::get_formatted((*this).names, c"system / Managed (%s)".as_ptr(), rt::va!(tag_name));
            } else if ANY_FOREIGN_EXTERNAL_POINTER_TAG_RANGE.contains(tag) {
                // Only pointer-compression configurations set tags properly, so we cannot
                // CHECK here but merely improve the tag if present.
                let tag_name = v8_internal::to_string(tag);
                name =
                    StringsStorage::get_formatted((*this).names, c"system / Foreign (%s)".as_ptr(), rt::va!(tag_name));
            }
            return Self::add_entry_usize(this, object.address(), HeapEntryType::Native, name, size);
        }
        Self::add_entry_with_type(
            this,
            object,
            Self::get_system_entry_type(this, object),
            Self::get_system_entry_name(this, object),
        )
    }

    pub unsafe fn add_entry_with_type(
        this: *mut Self,
        object: TaggedHeapObject,
        type_: HeapEntryType,
        name: *const i8,
    ) -> *mut HeapEntry {
        Self::add_entry_usize(this, object.address(), type_, name, size_for_snapshot(object) as usize)
    }

    pub unsafe fn add_entry_usize(
        this: *mut Self,
        address: usize,
        type_: HeapEntryType,
        name: *const i8,
        size: usize,
    ) -> *mut HeapEntry {
        let object_id = HeapObjectsMap::find_or_add_entry(
            (*this).heap_object_map,
            address,
            size as u32,
            MarkEntryAccessed::Yes,
            IsNativeObject::No,
        );
        let mut trace_node_id: u32 = 0;
        let allocation_tracker = HeapProfiler::allocation_tracker(HeapSnapshot::profiler((*this).snapshot));
        if !allocation_tracker.is_null() {
            trace_node_id =
                AddressToTraceMap::get_trace_node_id(AllocationTracker::address_to_trace(allocation_tracker), address);
        }
        HeapSnapshot::add_entry((*this).snapshot, type_, name, object_id, size, trace_node_id)
    }

    pub unsafe fn get_system_entry_name(this: *mut Self, object: TaggedHeapObject) -> *const i8 {
        if is_map_heap_object(object) {
            match Map::instance_type(cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(object).arrow()) {
                instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE => {
                    return c"system / Map (SharedSeqTwoByteString)".as_ptr();
                }
                instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE => {
                    return c"system / Map (SharedSeqOneByteString)".as_ptr();
                }
                instance_types::SEQ_TWO_BYTE_STRING_TYPE => return c"system / Map (SeqTwoByteString)".as_ptr(),
                instance_types::SEQ_ONE_BYTE_STRING_TYPE => return c"system / Map (SeqOneByteString)".as_ptr(),
                instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE => {
                    return c"system / Map (InternalizedTwoByteString)".as_ptr();
                }
                instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE => {
                    return c"system / Map (InternalizedOneByteString)".as_ptr();
                }
                instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE => {
                    return c"system / Map (ExternalInternalizedTwoByteString)".as_ptr();
                }
                instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE => {
                    return c"system / Map (ExternalInternalizedOneByteString)".as_ptr();
                }
                instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE => {
                    return c"system / Map (UncachedExternalInternalizedTwoByteString)".as_ptr();
                }
                instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE => {
                    return c"system / Map (UncachedExternalInternalizedOneByteString)".as_ptr();
                }
                instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
                    return c"system / Map (UncachedExternalTwoByteString)".as_ptr();
                }
                instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
                    return c"system / Map (UncachedExternalOneByteString)".as_ptr();
                }
                instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
                    return c"system / Map (SharedUncachedExternalTwoByteString)".as_ptr();
                }
                instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
                    return c"system / Map (SharedUncachedExternalOneByteString)".as_ptr();
                }
                instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
                    return c"system / Map (SharedExternalTwoByteString)".as_ptr();
                }
                instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
                    return c"system / Map (SharedExternalOneByteString)".as_ptr();
                }
                instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE => {
                    return c"system / Map (ExternalTwoByteString)".as_ptr();
                }
                instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE => {
                    return c"system / Map (ExternalOneByteString)".as_ptr();
                }
                instance_types::CONS_TWO_BYTE_STRING_TYPE => return c"system / Map (ConsTwoByteString)".as_ptr(),
                instance_types::CONS_ONE_BYTE_STRING_TYPE => return c"system / Map (ConsOneByteString)".as_ptr(),
                instance_types::SLICED_TWO_BYTE_STRING_TYPE => return c"system / Map (SlicedTwoByteString)".as_ptr(),
                instance_types::SLICED_ONE_BYTE_STRING_TYPE => return c"system / Map (SlicedOneByteString)".as_ptr(),
                instance_types::THIN_TWO_BYTE_STRING_TYPE => return c"system / Map (ThinTwoByteString)".as_ptr(),
                instance_types::THIN_ONE_BYTE_STRING_TYPE => return c"system / Map (ThinOneByteString)".as_ptr(),
                _ => return c"system / Map".as_ptr(),
            }
        }
        let type_ = Map::instance_type(HeapObject::map(object.arrow()).arrow());
        // Empty string names are special: tag_object can overwrite them, and devtools
        // will report them as "(internal array)".
        if is_fixed_array(type_) || is_fixed_double_array(type_) || is_byte_array(type_) {
            return rt::EMPTY.as_ptr();
        }
        match type_ {
            instance_types::SYMBOL_TYPE => return c"system / Symbol".as_ptr(),
            instance_types::BIG_INT_BASE_TYPE => return c"system / BigIntBase".as_ptr(),
            instance_types::HEAP_NUMBER_TYPE => return c"system / HeapNumber".as_ptr(),
            instance_types::ODDBALL_TYPE => return c"system / Oddball".as_ptr(),
            instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE => {
                return c"system / PromiseFulfillReactionJobTask".as_ptr();
            }
            instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE => {
                return c"system / PromiseRejectReactionJobTask".as_ptr();
            }
            instance_types::ASYNC_RESUME_TASK_TYPE => return c"system / AsyncResumeTask".as_ptr(),
            instance_types::CALLABLE_TASK_TYPE => return c"system / CallableTask".as_ptr(),
            instance_types::CALLBACK_TASK_TYPE => return c"system / CallbackTask".as_ptr(),
            instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE => {
                return c"system / PromiseResolveThenableJobTask".as_ptr();
            }
            instance_types::LOAD_HANDLER_TYPE => return c"system / LoadHandler".as_ptr(),
            instance_types::STORE_HANDLER_TYPE => return c"system / StoreHandler".as_ptr(),
            instance_types::ACCESS_CHECK_INFO_TYPE => return c"system / AccessCheckInfo".as_ptr(),
            instance_types::ACCESSOR_PAIR_TYPE => return c"system / AccessorPair".as_ptr(),
            instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE => return c"system / AliasedArgumentsEntry".as_ptr(),
            instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE => {
                return c"system / ArrayBoilerplateDescription".as_ptr();
            }
            instance_types::ASYNC_GENERATOR_REQUEST_TYPE => return c"system / AsyncGeneratorRequest".as_ptr(),
            instance_types::BREAK_POINT_TYPE => return c"system / BreakPoint".as_ptr(),
            instance_types::BREAK_POINT_INFO_TYPE => return c"system / BreakPointInfo".as_ptr(),
            instance_types::BYTECODE_WRAPPER_TYPE => return c"system / BytecodeWrapper".as_ptr(),
            instance_types::CALL_SITE_INFO_TYPE => return c"system / CallSiteInfo".as_ptr(),
            instance_types::CLASS_BOILERPLATE_TYPE => return c"system / ClassBoilerplate".as_ptr(),
            instance_types::CLASS_POSITIONS_TYPE => return c"system / ClassPositions".as_ptr(),
            instance_types::CODE_WRAPPER_TYPE => return c"system / CodeWrapper".as_ptr(),
            instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE => return c"system / DebugScriptScopeInfo".as_ptr(),
            instance_types::ENUM_CACHE_TYPE => return c"system / EnumCache".as_ptr(),
            instance_types::ERROR_STACK_DATA_TYPE => return c"system / ErrorStackData".as_ptr(),
            instance_types::FEEDBACK_CELL_TYPE => return c"system / FeedbackCell".as_ptr(),
            instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE => return c"system / ForInEnumeratorHolder".as_ptr(),
            instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE => return c"system / FunctionTemplateRareData".as_ptr(),
            instance_types::MODULE_REQUEST_TYPE => return c"system / ModuleRequest".as_ptr(),
            instance_types::PROMISE_CAPABILITY_TYPE => return c"system / PromiseCapability".as_ptr(),
            instance_types::PROMISE_REACTION_TYPE => return c"system / PromiseReaction".as_ptr(),
            instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE => return c"system / PropertyDescriptorObject".as_ptr(),
            instance_types::PROTOTYPE_INFO_TYPE => return c"system / PrototypeInfo".as_ptr(),
            instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE => {
                return c"system / PrototypeSharedClosureInfo".as_ptr();
            }
            instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE => {
                return c"system / RegExpBoilerplateDescription".as_ptr();
            }
            instance_types::REG_EXP_DATA_WRAPPER_TYPE => return c"system / RegExpDataWrapper".as_ptr(),
            instance_types::SCRIPT_TYPE => return c"system / Script".as_ptr(),
            instance_types::SCRIPT_OR_MODULE_TYPE => return c"system / ScriptOrModule".as_ptr(),
            instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE => {
                return c"system / SourceTextModuleInfoEntry".as_ptr();
            }
            instance_types::STACK_FRAME_INFO_TYPE => return c"system / StackFrameInfo".as_ptr(),
            instance_types::STACK_TRACE_INFO_TYPE => return c"system / StackTraceInfo".as_ptr(),
            instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE => return c"system / TemplateObjectDescription".as_ptr(),
            instance_types::TUPLE2_TYPE => return c"system / Tuple2".as_ptr(),
            instance_types::WASM_EXCEPTION_TAG_TYPE => return c"system / WasmExceptionTag".as_ptr(),
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE => {
                return c"system / UncompiledDataWithPreparseDataAndJob".as_ptr();
            }
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE => {
                return c"system / UncompiledDataWithoutPreparseDataWithJob".as_ptr();
            }
            instance_types::ATOM_REG_EXP_DATA_TYPE => return c"system / AtomRegExpData".as_ptr(),
            instance_types::IR_REG_EXP_DATA_TYPE => return c"system / IrRegExpData".as_ptr(),
            instance_types::WASM_CAPI_FUNCTION_DATA_TYPE => return c"system / WasmCapiFunctionData".as_ptr(),
            instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE => return c"system / WasmExportedFunctionData".as_ptr(),
            instance_types::BYTECODE_ARRAY_TYPE => return c"system / BytecodeArray".as_ptr(),
            instance_types::CODE_TYPE => return c"system / Code".as_ptr(),
            instance_types::DEBUG_INFO_TYPE => return c"system / DebugInfo".as_ptr(),
            instance_types::INTERPRETER_DATA_TYPE => return c"system / InterpreterData".as_ptr(),
            instance_types::WASM_DISPATCH_TABLE_TYPE => return c"system / WasmDispatchTable".as_ptr(),
            instance_types::WASM_INTERNAL_FUNCTION_TYPE => return c"system / WasmInternalFunction".as_ptr(),
            instance_types::WASM_SUSPENDER_OBJECT_TYPE => return c"system / WasmSuspenderObject".as_ptr(),
            instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE => return c"system / WasmTrustedInstanceData".as_ptr(),
            instance_types::PROTECTED_FIXED_ARRAY_TYPE => return c"system / ProtectedFixedArray".as_ptr(),
            instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE => return c"system / ProtectedWeakFixedArray".as_ptr(),
            instance_types::TRUSTED_BYTE_ARRAY_TYPE => return c"system / TrustedByteArray".as_ptr(),
            instance_types::TRUSTED_FIXED_ARRAY_TYPE => return c"system / TrustedFixedArray".as_ptr(),
            instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE => return c"system / TrustedWeakFixedArray".as_ptr(),
            instance_types::INSTRUCTION_STREAM_TYPE => return c"system / InstructionStream".as_ptr(),
            instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE => return c"system / SharedFunctionInfoWrapper".as_ptr(),
            instance_types::TRUSTED_FOREIGN_TYPE => return c"system / TrustedForeign".as_ptr(),
            instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE => {
                return c"system / WasmDispatchTableForImports".as_ptr();
            }
            instance_types::WASM_IMPORT_DATA_TYPE => return c"system / WasmImportData".as_ptr(),
            instance_types::WASM_CUSTOM_MAP_TYPE => return c"system / WasmCustomMap".as_ptr(),
            instance_types::FOREIGN_TYPE => return c"system / Foreign".as_ptr(),
            instance_types::EPHEMERON_HASH_TABLE_TYPE => return c"system / EphemeronHashTable".as_ptr(),
            instance_types::GLOBAL_DICTIONARY_TYPE => return c"system / GlobalDictionary".as_ptr(),
            instance_types::NAME_DICTIONARY_TYPE => return c"system / NameDictionary".as_ptr(),
            instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE => return c"system / NameToIndexHashTable".as_ptr(),
            instance_types::NUMBER_DICTIONARY_TYPE => return c"system / NumberDictionary".as_ptr(),
            instance_types::REGISTERED_SYMBOL_TABLE_TYPE => return c"system / RegisteredSymbolTable".as_ptr(),
            instance_types::SIMPLE_NAME_DICTIONARY_TYPE => return c"system / SimpleNameDictionary".as_ptr(),
            instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE => return c"system / SimpleNumberDictionary".as_ptr(),
            instance_types::ORDERED_HASH_MAP_TYPE => return c"system / OrderedHashMap".as_ptr(),
            instance_types::ORDERED_HASH_SET_TYPE => return c"system / OrderedHashSet".as_ptr(),
            instance_types::ORDERED_NAME_DICTIONARY_TYPE => return c"system / OrderedNameDictionary".as_ptr(),
            instance_types::TRANSITION_ARRAY_TYPE => return c"system / TransitionArray".as_ptr(),
            instance_types::BYTE_ARRAY_TYPE => return c"system / ByteArray".as_ptr(),
            instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE => return c"system / ClosureFeedbackCellArray".as_ptr(),
            instance_types::FIXED_DOUBLE_ARRAY_TYPE => return c"system / FixedDoubleArray".as_ptr(),
            instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE => {
                return c"system / ObjectBoilerplateDescription".as_ptr();
            }
            instance_types::REG_EXP_MATCH_INFO_TYPE => return c"system / RegExpMatchInfo".as_ptr(),
            instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE => return c"system / SloppyArgumentsElements".as_ptr(),
            instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE => return c"system / WeakHomomorphicFixedArray".as_ptr(),
            instance_types::AWAIT_CONTEXT_TYPE => return c"system / AwaitContext".as_ptr(),
            instance_types::BLOCK_CONTEXT_TYPE => return c"system / BlockContext".as_ptr(),
            instance_types::CATCH_CONTEXT_TYPE => return c"system / CatchContext".as_ptr(),
            instance_types::DEBUG_EVALUATE_CONTEXT_TYPE => return c"system / DebugEvaluateContext".as_ptr(),
            instance_types::EVAL_CONTEXT_TYPE => return c"system / EvalContext".as_ptr(),
            instance_types::FUNCTION_CONTEXT_TYPE => return c"system / FunctionContext".as_ptr(),
            instance_types::MODULE_CONTEXT_TYPE => return c"system / ModuleContext".as_ptr(),
            instance_types::NATIVE_CONTEXT_TYPE => return c"system / NativeContext".as_ptr(),
            instance_types::SCRIPT_CONTEXT_TYPE => return c"system / ScriptContext".as_ptr(),
            instance_types::WITH_CONTEXT_TYPE => return c"system / WithContext".as_ptr(),
            instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE => {
                return c"system / TurboshaftFloat64RangeType".as_ptr();
            }
            instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE => return c"system / TurboshaftFloat64SetType".as_ptr(),
            instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE => return c"system / TurboshaftWord32RangeType".as_ptr(),
            instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE => return c"system / TurboshaftWord32SetType".as_ptr(),
            instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE => return c"system / TurboshaftWord64RangeType".as_ptr(),
            instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE => return c"system / TurboshaftWord64SetType".as_ptr(),
            instance_types::TURBOFAN_BITSET_TYPE_TYPE => return c"system / TurbofanBitsetType".as_ptr(),
            instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE => return c"system / TurbofanHeapConstantType".as_ptr(),
            instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE => {
                return c"system / TurbofanOtherNumberConstantType".as_ptr();
            }
            instance_types::TURBOFAN_RANGE_TYPE_TYPE => return c"system / TurbofanRangeType".as_ptr(),
            instance_types::TURBOFAN_UNION_TYPE_TYPE => return c"system / TurbofanUnionType".as_ptr(),
            instance_types::SMALL_ORDERED_HASH_MAP_TYPE => return c"system / SmallOrderedHashMap".as_ptr(),
            instance_types::SMALL_ORDERED_HASH_SET_TYPE => return c"system / SmallOrderedHashSet".as_ptr(),
            instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE => {
                return c"system / SmallOrderedNameDictionary".as_ptr();
            }
            instance_types::FUNCTION_TEMPLATE_INFO_TYPE => return c"system / FunctionTemplateInfo".as_ptr(),
            instance_types::OBJECT_TEMPLATE_INFO_TYPE => return c"system / ObjectTemplateInfo".as_ptr(),
            instance_types::DICTIONARY_TEMPLATE_INFO_TYPE => return c"system / DictionaryTemplateInfo".as_ptr(),
            instance_types::SOURCE_TEXT_MODULE_TYPE => return c"system / SourceTextModule".as_ptr(),
            instance_types::SYNTHETIC_MODULE_TYPE => return c"system / SyntheticModule".as_ptr(),
            instance_types::ACCESSOR_INFO_TYPE => return c"system / AccessorInfo".as_ptr(),
            instance_types::ALLOCATION_SITE_TYPE => return c"system / AllocationSite".as_ptr(),
            instance_types::ARRAY_LIST_TYPE => return c"system / ArrayList".as_ptr(),
            instance_types::CELL_TYPE => return c"system / Cell".as_ptr(),
            instance_types::CONTEXT_CELL_TYPE => return c"system / ContextCell".as_ptr(),
            instance_types::COVERAGE_INFO_TYPE => return c"system / CoverageInfo".as_ptr(),
            instance_types::CPP_GCMANAGED_BASE_TYPE => return c"system / CppGCManagedBase".as_ptr(),
            instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE => return c"system / CppHeapExternalObject".as_ptr(),
            instance_types::DESCRIPTOR_ARRAY_TYPE => return c"system / DescriptorArray".as_ptr(),
            instance_types::DOUBLE_STRING_CACHE_TYPE => return c"system / DoubleStringCache".as_ptr(),
            instance_types::EMBEDDER_DATA_ARRAY_TYPE => return c"system / EmbedderDataArray".as_ptr(),
            instance_types::FEEDBACK_METADATA_TYPE => return c"system / FeedbackMetadata".as_ptr(),
            instance_types::FEEDBACK_VECTOR_TYPE => return c"system / FeedbackVector".as_ptr(),
            instance_types::FILLER_TYPE => return c"system / Filler".as_ptr(),
            instance_types::FREE_SPACE_TYPE => return c"system / FreeSpace".as_ptr(),
            instance_types::HASH_SEED_WRAPPER_TYPE => return c"system / HashSeedWrapper".as_ptr(),
            instance_types::HOLE_TYPE => return c"system / Hole".as_ptr(),
            instance_types::INTERCEPTOR_INFO_TYPE => return c"system / InterceptorInfo".as_ptr(),
            instance_types::MEGA_DOM_HANDLER_TYPE => return c"system / MegaDomHandler".as_ptr(),
            instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE => {
                return c"system / OnHeapBasicBlockProfilerData".as_ptr();
            }
            instance_types::PREPARSE_DATA_TYPE => return c"system / PreparseData".as_ptr(),
            instance_types::PROPERTY_ARRAY_TYPE => return c"system / PropertyArray".as_ptr(),
            instance_types::PROPERTY_CELL_TYPE => return c"system / PropertyCell".as_ptr(),
            instance_types::SCOPE_INFO_TYPE => return c"system / ScopeInfo".as_ptr(),
            instance_types::SCRIPT_CONTEXT_TABLE_TYPE => return c"system / ScriptContextTable".as_ptr(),
            instance_types::SHARED_FUNCTION_INFO_TYPE => return c"system / SharedFunctionInfo".as_ptr(),
            instance_types::SORT_STATE_TYPE => return c"system / SortState".as_ptr(),
            instance_types::SWISS_NAME_DICTIONARY_TYPE => return c"system / SwissNameDictionary".as_ptr(),
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE => return c"system / UninitializedHeapNumber".as_ptr(),
            instance_types::WASM_CONTINUATION_OBJECT_TYPE => return c"system / WasmContinuationObject".as_ptr(),
            instance_types::WASM_FAST_API_CALL_DATA_TYPE => return c"system / WasmFastApiCallData".as_ptr(),
            instance_types::WASM_FUNC_REF_TYPE => return c"system / WasmFuncRef".as_ptr(),
            instance_types::WASM_RESUME_DATA_TYPE => return c"system / WasmResumeData".as_ptr(),
            instance_types::WASM_STACK_OBJECT_TYPE => return c"system / WasmStackObject".as_ptr(),
            instance_types::WASM_STRING_VIEW_ITER_TYPE => return c"system / WasmStringViewIter".as_ptr(),
            instance_types::WASM_TYPE_INFO_TYPE => return c"system / WasmTypeInfo".as_ptr(),
            instance_types::WEAK_ARRAY_LIST_TYPE => return c"system / WeakArrayList".as_ptr(),
            instance_types::WEAK_CELL_TYPE => return c"system / WeakCell".as_ptr(),
            instance_types::WASM_ARRAY_TYPE => return c"system / WasmArray".as_ptr(),
            instance_types::WASM_STRUCT_TYPE => return c"system / WasmStruct".as_ptr(),
            instance_types::JS_PROXY_TYPE => return c"system / JSProxy".as_ptr(),
            instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE => return c"system / JSDeferredModuleNamespace".as_ptr(),
            instance_types::JS_GLOBAL_OBJECT_TYPE => return c"system / JSGlobalObject".as_ptr(),
            instance_types::JS_GLOBAL_PROXY_TYPE => return c"system / JSGlobalProxy".as_ptr(),
            instance_types::JS_SPECIAL_API_OBJECT_TYPE => return c"system / JSSpecialApiObject".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => return c"system / JSPrimitiveWrapper".as_ptr(),
            instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE => return c"system / JSLastDummyApiObject".as_ptr(),
            instance_types::JS_DATA_VIEW_TYPE => return c"system / JSDataView".as_ptr(),
            instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE => return c"system / JSRabGsabDataView".as_ptr(),
            instance_types::JS_DETACHED_TYPED_ARRAY_TYPE => return c"system / JSDetachedTypedArray".as_ptr(),
            instance_types::JS_ARRAY_BUFFER_TYPE => return c"system / JSArrayBuffer".as_ptr(),
            instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE => {
                return c"system / JSFunctionWithoutPrototype".as_ptr();
            }
            instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
                return c"system / Bigint64TypedArrayConstructor".as_ptr();
            }
            instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
                return c"system / Biguint64TypedArrayConstructor".as_ptr();
            }
            instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
                return c"system / Float16TypedArrayConstructor".as_ptr();
            }
            instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
                return c"system / Float32TypedArrayConstructor".as_ptr();
            }
            instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
                return c"system / Float64TypedArrayConstructor".as_ptr();
            }
            instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
                return c"system / Int16TypedArrayConstructor".as_ptr();
            }
            instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
                return c"system / Int32TypedArrayConstructor".as_ptr();
            }
            instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"system / Int8TypedArrayConstructor".as_ptr(),
            instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
                return c"system / Uint16TypedArrayConstructor".as_ptr();
            }
            instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
                return c"system / Uint32TypedArrayConstructor".as_ptr();
            }
            instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
                return c"system / Uint8ClampedTypedArrayConstructor".as_ptr();
            }
            instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
                return c"system / Uint8TypedArrayConstructor".as_ptr();
            }
            instance_types::JS_ARRAY_CONSTRUCTOR_TYPE => return c"system / JSArrayConstructor".as_ptr(),
            instance_types::JS_PROMISE_CONSTRUCTOR_TYPE => return c"system / JSPromiseConstructor".as_ptr(),
            instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE => return c"system / JSRegExpConstructor".as_ptr(),
            instance_types::JS_CLASS_CONSTRUCTOR_TYPE => return c"system / JSClassConstructor".as_ptr(),
            instance_types::JS_BOUND_FUNCTION_TYPE => return c"system / JSBoundFunction".as_ptr(),
            instance_types::JS_WRAPPED_FUNCTION_TYPE => return c"system / JSWrappedFunction".as_ptr(),
            instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE => return c"system / JSArrayIteratorPrototype".as_ptr(),
            instance_types::JS_ITERATOR_PROTOTYPE_TYPE => return c"system / JSIteratorPrototype".as_ptr(),
            instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE => return c"system / JSMapIteratorPrototype".as_ptr(),
            instance_types::JS_OBJECT_PROTOTYPE_TYPE => return c"system / JSObjectPrototype".as_ptr(),
            instance_types::JS_PROMISE_PROTOTYPE_TYPE => return c"system / JSPromisePrototype".as_ptr(),
            instance_types::JS_REG_EXP_PROTOTYPE_TYPE => return c"system / JSRegExpPrototype".as_ptr(),
            instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE => return c"system / JSSetIteratorPrototype".as_ptr(),
            instance_types::JS_SET_PROTOTYPE_TYPE => return c"system / JSSetPrototype".as_ptr(),
            instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE => return c"system / JSStringIteratorPrototype".as_ptr(),
            instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE => return c"system / JSTypedArrayPrototype".as_ptr(),
            instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE => return c"system / JSIteratorConcatHelper".as_ptr(),
            instance_types::JS_ITERATOR_DROP_HELPER_TYPE => return c"system / JSIteratorDropHelper".as_ptr(),
            instance_types::JS_ITERATOR_FILTER_HELPER_TYPE => return c"system / JSIteratorFilterHelper".as_ptr(),
            instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE => return c"system / JSIteratorFlatMapHelper".as_ptr(),
            instance_types::JS_ITERATOR_MAP_HELPER_TYPE => return c"system / JSIteratorMapHelper".as_ptr(),
            instance_types::JS_ITERATOR_TAKE_HELPER_TYPE => return c"system / JSIteratorTakeHelper".as_ptr(),
            instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE => return c"system / JSIteratorZipKeyedHelper".as_ptr(),
            instance_types::JS_MAP_KEY_ITERATOR_TYPE => return c"system / JSMapKeyIterator".as_ptr(),
            instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE => return c"system / JSMapKeyValueIterator".as_ptr(),
            instance_types::JS_MAP_VALUE_ITERATOR_TYPE => return c"system / JSMapValueIterator".as_ptr(),
            instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE => return c"system / JSSetKeyValueIterator".as_ptr(),
            instance_types::JS_SET_VALUE_ITERATOR_TYPE => return c"system / JSSetValueIterator".as_ptr(),
            instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE => return c"system / JSAsyncDisposableStack".as_ptr(),
            instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE => return c"system / JSSyncDisposableStack".as_ptr(),
            instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE => return c"system / JSAsyncFunctionObject".as_ptr(),
            instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE => return c"system / JSAsyncGeneratorObject".as_ptr(),
            instance_types::JS_MAP_TYPE => return c"system / JSMap".as_ptr(),
            instance_types::JS_SET_TYPE => return c"system / JSSet".as_ptr(),
            instance_types::JS_PROMISE_TYPE => return c"system / JSPromise".as_ptr(),
            instance_types::JS_WEAK_MAP_TYPE => return c"system / JSWeakMap".as_ptr(),
            instance_types::JS_WEAK_SET_TYPE => return c"system / JSWeakSet".as_ptr(),
            instance_types::JS_ARGUMENTS_OBJECT_TYPE => return c"system / JSArgumentsObject".as_ptr(),
            instance_types::JS_ARRAY_TYPE => return c"system / JSArray".as_ptr(),
            instance_types::JS_ARRAY_ITERATOR_TYPE => return c"system / JSArrayIterator".as_ptr(),
            instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE => return c"system / JSAsyncFromSyncIterator".as_ptr(),
            instance_types::JS_COLLATOR_TYPE => return c"system / JSCollator".as_ptr(),
            instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE => return c"system / JSContextExtensionObject".as_ptr(),
            instance_types::JS_DATE_TYPE => return c"system / JSDate".as_ptr(),
            instance_types::JS_DATE_TIME_FORMAT_TYPE => return c"system / JSDateTimeFormat".as_ptr(),
            instance_types::JS_DISPLAY_NAMES_TYPE => return c"system / JSDisplayNames".as_ptr(),
            instance_types::JS_DURATION_FORMAT_TYPE => return c"system / JSDurationFormat".as_ptr(),
            instance_types::JS_ERROR_TYPE => return c"system / JSError".as_ptr(),
            instance_types::JS_EXTERNAL_OBJECT_TYPE => return c"system / JSExternalObject".as_ptr(),
            instance_types::JS_FINALIZATION_REGISTRY_TYPE => return c"system / JSFinalizationRegistry".as_ptr(),
            instance_types::JS_LIST_FORMAT_TYPE => return c"system / JSListFormat".as_ptr(),
            instance_types::JS_LOCALE_TYPE => return c"system / JSLocale".as_ptr(),
            instance_types::JS_MESSAGE_OBJECT_TYPE => return c"system / JSMessageObject".as_ptr(),
            instance_types::JS_NUMBER_FORMAT_TYPE => return c"system / JSNumberFormat".as_ptr(),
            instance_types::JS_PLURAL_RULES_TYPE => return c"system / JSPluralRules".as_ptr(),
            instance_types::JS_RAW_JSON_TYPE => return c"system / JSRawJson".as_ptr(),
            instance_types::JS_REG_EXP_TYPE => return c"system / JSRegExp".as_ptr(),
            instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE => return c"system / JSRegExpStringIterator".as_ptr(),
            instance_types::JS_RELATIVE_TIME_FORMAT_TYPE => return c"system / JSRelativeTimeFormat".as_ptr(),
            instance_types::JS_SEGMENT_ITERATOR_TYPE => return c"system / JSSegmentIterator".as_ptr(),
            instance_types::JS_SEGMENTER_TYPE => return c"system / JSSegmenter".as_ptr(),
            instance_types::JS_SEGMENTS_TYPE => return c"system / JSSegments".as_ptr(),
            instance_types::JS_SHADOW_REALM_TYPE => return c"system / JSShadowRealm".as_ptr(),
            instance_types::JS_STRING_ITERATOR_TYPE => return c"system / JSStringIterator".as_ptr(),
            instance_types::JS_TEMPORAL_DURATION_TYPE => return c"system / JSTemporalDuration".as_ptr(),
            instance_types::JS_TEMPORAL_INSTANT_TYPE => return c"system / JSTemporalInstant".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE => return c"system / JSTemporalPlainDate".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE => return c"system / JSTemporalPlainDateTime".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE => return c"system / JSTemporalPlainMonthDay".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE => return c"system / JSTemporalPlainTime".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE => return c"system / JSTemporalPlainYearMonth".as_ptr(),
            instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE => return c"system / JSTemporalZonedDateTime".as_ptr(),
            instance_types::JS_V8_BREAK_ITERATOR_TYPE => return c"system / JSV8BreakIterator".as_ptr(),
            instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE => return c"system / JSValidIteratorWrapper".as_ptr(),
            instance_types::JS_WEAK_REF_TYPE => return c"system / JSWeakRef".as_ptr(),
            instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE => return c"system / WasmCustomMapWrapper".as_ptr(),
            instance_types::WASM_EXCEPTION_PACKAGE_TYPE => return c"system / WasmExceptionPackage".as_ptr(),
            instance_types::WASM_GLOBAL_OBJECT_TYPE => return c"system / WasmGlobalObject".as_ptr(),
            instance_types::WASM_INSTANCE_OBJECT_TYPE => return c"system / WasmInstanceObject".as_ptr(),
            instance_types::WASM_MEMORY_OBJECT_TYPE => return c"system / WasmMemoryObject".as_ptr(),
            instance_types::WASM_MODULE_OBJECT_TYPE => return c"system / WasmModuleObject".as_ptr(),
            instance_types::WASM_SUSPENDING_OBJECT_TYPE => return c"system / WasmSuspendingObject".as_ptr(),
            instance_types::WASM_TABLE_OBJECT_TYPE => return c"system / WasmTableObject".as_ptr(),
            instance_types::WASM_TAG_OBJECT_TYPE => return c"system / WasmTagObject".as_ptr(),
            instance_types::WASM_VALUE_OBJECT_TYPE => return c"system / WasmValueObject".as_ptr(),
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE => {
                return c"system / UncompiledDataWithPreparseData".as_ptr();
            }
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE => {
                return c"system / UncompiledDataWithoutPreparseData".as_ptr();
            }
            instance_types::REG_EXP_DATA_TYPE => return c"system / RegExpData".as_ptr(),
            instance_types::WASM_FUNCTION_DATA_TYPE => return c"system / WasmFunctionData".as_ptr(),
            instance_types::MAP_TYPE => return c"system / Map".as_ptr(),
            instance_types::FIXED_ARRAY_TYPE => return c"system / FixedArray".as_ptr(),
            instance_types::HASH_TABLE_TYPE => return c"system / HashTable".as_ptr(),
            instance_types::WEAK_FIXED_ARRAY_TYPE => return c"system / WeakFixedArray".as_ptr(),
            instance_types::JS_OBJECT_TYPE => return c"system / JSObject".as_ptr(),
            instance_types::JS_MODULE_NAMESPACE_TYPE => return c"system / JSModuleNamespace".as_ptr(),
            instance_types::JS_API_OBJECT_TYPE => return c"system / JSApiObject".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE => return c"system / JSTypedArray".as_ptr(),
            instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE => return c"system / JSFunctionWithPrototype".as_ptr(),
            instance_types::JS_ITERATOR_ZIP_HELPER_TYPE => return c"system / JSIteratorZipHelper".as_ptr(),
            instance_types::JS_DISPOSABLE_STACK_BASE_TYPE => return c"system / JSDisposableStackBase".as_ptr(),
            instance_types::JS_GENERATOR_OBJECT_TYPE => return c"system / JSGeneratorObject".as_ptr(),
            instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE => {
                return c"system / JSObjectWithEmbedderSlots".as_ptr();
            }
            instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::SEQ_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::SEQ_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::CONS_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::CONS_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::SLICED_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::SLICED_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::THIN_TWO_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::THIN_ONE_BYTE_STRING_TYPE => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            instance_types::WASM_NULL_TYPE => return c"system / WasmNull".as_ptr(),
            _ => {}
        }
        // Avoid undefined behavior for enum values not handled by the exhaustive
        // switch, since they're read from inside the sandbox.
        unreachable!()
    }

    pub unsafe fn get_system_entry_type(this: *mut Self, object: TaggedHeapObject) -> HeapEntryType {
        let type_ = Map::instance_type(HeapObject::map(object.arrow()).arrow());
        if is_allocation_site(type_)
            || is_array_boilerplate_description(type_)
            || is_bytecode_array(type_)
            || is_bytecode_wrapper(type_)
            || is_closure_feedback_cell_array(type_)
            || is_code(type_)
            || is_code_wrapper(type_)
            || is_feedback_cell(type_)
            || is_feedback_metadata(type_)
            || is_feedback_vector(type_)
            || is_instruction_stream(type_)
            || is_interpreter_data(type_)
            || is_load_handler(type_)
            || is_object_boilerplate_description(type_)
            || is_preparse_data(type_)
            || is_regexp_boilerplate_description(type_)
            || is_scope_info(type_)
            || is_store_handler(type_)
            || is_template_object_description(type_)
            || is_turbofan_type(type_)
            || is_uncompiled_data(type_)
        {
            return HeapEntryType::Code;
        }
        // This check must come second, because some subtypes of FixedArray are
        // determined above to represent code content.
        if is_fixed_array(type_) || is_fixed_double_array(type_) || is_byte_array(type_) {
            return HeapEntryType::Array;
        }
        // Maps in read-only space are for internal V8 data, not user-defined object
        // shapes.
        if (is_map(type_) && !MemoryChunk::in_read_only_space(MemoryChunk::from_heap_object_heap_object(object)))
            || is_descriptor_array(type_)
            || is_transition_array(type_)
            || is_prototype_info(type_)
            || is_enum_cache(type_)
        {
            return HeapEntryType::ObjectShape;
        }
        HeapEntryType::Native
    }

    pub unsafe fn populate_line_ends(this: *mut Self) {
        rt::scoped!(VectorScriptHandle, scripts = VectorScriptHandle::new());
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        {
            rt::local!(iterator = ScriptIterator::construct(Self::isolate(this)));
            let mut script = ScriptIterator::next(iterator);
            while !script.base.is_null() {
                if !Script::has_line_ends(script.arrow()) {
                    VectorScriptHandle::push_back_move(
                        &raw mut scripts,
                        handle::<Tagged<Script>, Script>(script, Self::isolate(this)),
                    );
                }
                script = ScriptIterator::next(iterator);
            }
        }
        for script in rt::each(
            VectorScriptHandle::begin_mut(&raw mut scripts).__i,
            VectorScriptHandle::end_mut(&raw mut scripts).__i,
        ) {
            let no_gc = DisallowGarbageCollection::new();
            {
                rt::temp!(t, SmallVector<i32, 32>);
                HeapSnapshot::add_script_line_ends((*this).snapshot, Script::id((*script).arrow().arrow()), {
                    Script::get_line_ends(t.p(), (*script).arrow().arrow(), &raw const no_gc);
                    t.live()
                });
            }
        }
    }

    pub unsafe fn record_script_sources(this: *mut Self) {
        rt::local!(iterator = ScriptIterator::construct(Self::isolate(this)));
        let mut script = ScriptIterator::next(iterator);
        while !script.base.is_null() {
            'next: {
                let source = TaggedObject::from_tagged_impl(Script::source(script.arrow()).base.base);
                if !heap_object::is_string(source) {
                    break 'next;
                }
                // While script sources are flattened, the source isn't guaranteed to be a
                // sequential string. A ConsString for example flattens to
                // ConsString(<flattened>, "").
                let mut current = cast::<TaggedObject, Tagged<String>, String, Object>(source);
                while RawHashSetObjectHasher::insert_value(&raw mut (*this).script_sources.base, current).second {
                    if is_cons_string(current.base) {
                        current = ConsString::first(
                            cast::<Tagged<String>, Tagged<ConsString>, ConsString, String>(current).arrow(),
                        );
                    } else if is_sliced_string_heap_object(current.base) {
                        current = SlicedString::parent(
                            cast::<Tagged<String>, Tagged<SlicedString>, SlicedString, String>(current).arrow(),
                        );
                    } else if is_thin_string_heap_object(current.base) {
                        <Tagged<String>>::assign::<Tagged<InternalizedString>, InternalizedString>(
                            &raw mut current,
                            ThinString::actual(
                                cast::<Tagged<String>, Tagged<ThinString>, ThinString, String>(current).arrow(),
                            ),
                        );
                    } else {
                        break;
                    }
                }
            }
            script = ScriptIterator::next(iterator);
        }
    }

    pub unsafe fn estimate_objects_count(this: *mut Self) -> u32 {
        rt::object!(it = CombinedHeapObjectIterator::construct((*this).heap, HeapObjectsFiltering::NoFiltering));
        let mut objects_count: u32 = 0;
        // Avoid overflowing the objects count. In worst case, we will show the same
        // progress for a longer period of time, but we do not expect to have that
        // many objects.
        while !CombinedHeapObjectIterator::next(it).is_null() && objects_count != u32::MAX {
            objects_count = objects_count.wrapping_add(1);
        }
        objects_count
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedReferencesExtractor {
    pub base: ObjectVisitorWithCageBases,
    pub generator: *mut V8HeapExplorer,
    pub parent_obj: TaggedHeapObject,
    pub parent_start: CompressedMaybeObjectSlot,
    pub parent_end: CompressedMaybeObjectSlot,
    pub parent: *mut HeapEntry,
    pub next_index: i32,
}

impl IndexedReferencesExtractor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ObjectVisitorWithCageBases::destroy(this as *mut ObjectVisitorWithCageBases);
    }

    #[inline]
    pub unsafe fn new(generator: *mut V8HeapExplorer, parent_obj: TaggedHeapObject, parent: *mut HeapEntry) -> Self {
        let mut this = Self {
            base: ObjectVisitorWithCageBases::new(V8HeapExplorer::isolate(generator)),
            generator,
            parent_obj,
            parent_start: rt::room!(CompressedMaybeObjectSlot),
            parent_end: rt::room!(CompressedMaybeObjectSlot),
            parent: std::ptr::null_mut::<HeapEntry>(),
            next_index: 0,
        };
        this.base.base.vptr = rt::table!(INDEXED_REFERENCES_EXTRACTOR_VTABLE);
        this.parent_start = HeapObject::raw_maybe_weak_field(this.parent_obj.arrow(), 0);
        this.parent_end =
            HeapObject::raw_maybe_weak_field(this.parent_obj.arrow(), HeapObject::size(this.parent_obj.arrow()));
        this.parent = parent;
        this.next_index = 0;
        this
    }

    #[inline]
    pub unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::visit_pointers_compressed_maybe_object_slot(
            this,
            host,
            CompressedMaybeObjectSlot::from_slot_base::<CompressedObjectSlot>(start.base),
            CompressedMaybeObjectSlot::from_slot_base::<CompressedObjectSlot>(end.base),
        );
    }

    #[inline]
    pub unsafe fn visit_map_pointer(this: *mut Self, object: TaggedHeapObject) {
        Self::visit_slot_impl_compressed_object_slot(
            this,
            ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases),
            HeapObject::map_slot(object.arrow()),
        );
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        // [start,end) must be a sub-region of [parent_start, parent_end), i.e.
        // all the slots must point inside the object.
        let _cmp = cmp_le_impl_compressed_maybe_object_slot((*this).parent_start, start);
        rt::check!(_cmp, v8_fatal, c"parent_start_ <= start");
        let _cmp = cmp_le_impl_compressed_maybe_object_slot(end, (*this).parent_end);
        rt::check!(_cmp, v8_fatal, c"end <= parent_end_");
        let mut slot = start;
        while slot.base.lt(end.base) {
            Self::visit_slot_impl_compressed_maybe_object_slot(
                this,
                ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases),
                slot,
            );
            SlotBase::<CompressedMaybeObjectSlot, u32, 4>::inc(&raw mut slot.base);
        }
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(this: *mut Self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        Self::visit_slot_impl::<ExternalCodeCompressionScheme>(
            this,
            ObjectVisitorWithCageBases::code_cage_base(this as *const ObjectVisitorWithCageBases),
            slot,
        );
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        Self::visit_slot_impl_trusted_pointer_slot(this, V8HeapExplorer::isolate((*this).generator), slot);
    }

    #[inline]
    pub unsafe fn visit_protected_pointer(this: *mut Self, host: Tagged<TrustedObject>, slot: ProtectedPointerSlot) {
        // TODO(saelo): the cage base doesn't currently matter as it isn't used,
        // but technically we should either use the trusted cage base here or
        // remove the cage_base parameter.
        let unused_cage_base = PtrComprCageBase::new(NULL_ADDRESS);
        Self::visit_slot_impl::<TrustedSpaceCompressionScheme>(this, unused_cage_base, slot);
    }

    #[inline]
    pub unsafe fn visit_protected_pointer_protected_maybe_object_slot(
        this: *mut Self,
        host: Tagged<TrustedObject>,
        slot: ProtectedMaybeObjectSlot,
    ) {
        // TODO(saelo): the cage base doesn't currently matter as it isn't used,
        // but technically we should either use the trusted cage base here or
        // remove the cage_base parameter.
        let unused_cage_base = PtrComprCageBase::new(NULL_ADDRESS);
        Self::visit_slot_impl_protected_maybe_object_slot(this, unused_cage_base, slot);
    }

    #[inline]
    pub unsafe fn visit_js_dispatch_table_entry(this: *mut Self, host: TaggedHeapObject, handle: JSDispatchHandle) {
        // TODO(saelo): implement proper support for these fields here, similar to
        // how we handle indirect pointer or protected pointer fields.
        // Currently we only expect to see FeedbackCells or JSFunctions here.
        if is_js_function_heap_object(host) {
            let field_index = (offset_of!(JSFunction, dispatch_handle) / TAGGED_SIZE as usize) as i32;
            rt::check!(
                VectorBool::index_mut(&raw mut (*(*this).generator).visited_fields, field_index as usize).to_bool(),
                v8_fatal,
                c"generator_->visited_fields_[field_index]"
            );
            __bit_reference::<VectorBool>::assign(
                &mut VectorBool::index_mut(&raw mut (*(*this).generator).visited_fields, field_index as usize),
                false,
            );
        } else if is_code_heap_object(host)
            || is_feedback_cell_heap_object(host)
            || heap_object::is_instruction_stream(host)
        {
            // Nothing to do: the Code object is tracked as part of the JSFunction.
        } else {
            unreachable!();
        }
    }

    #[inline(always)]
    pub unsafe fn visit_slot_impl_trusted_pointer_slot(
        this: *mut Self,
        isolate_or_cage_base: *mut Isolate,
        slot: TrustedPointerSlot,
    ) {
        let field_index = (slot.base.address().wrapping_sub((*this).parent_start.base.address()) as i32 as usize
            / SLOT_DATA_SIZE_U32) as i32;
        if VectorBool::index_mut(&raw mut (*(*this).generator).visited_fields, field_index as usize).to_bool() {
            __bit_reference::<VectorBool>::assign(
                &mut VectorBool::index_mut(&raw mut (*(*this).generator).visited_fields, field_index as usize),
                false,
            );
        } else {
            let mut heap_object = TaggedHeapObject::new();
            let loaded_value =
                TrustedPointerSlot::load(&raw const slot, IsolateForSandbox::new::<Isolate>(isolate_or_cage_base));
            if loaded_value.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::CAN_BE_WEAK_STRONG }>(&raw mut heap_object) {
                Self::visit_heap_object_impl(this, heap_object, field_index);
            } else if loaded_value.base.get_heap_object_if_weak_strong(&raw mut heap_object) {
                V8HeapExplorer::set_weak_reference((*this).generator, (*this).parent, {
                    let v = (*this).next_index;
                    (*this).next_index = v.wrapping_add(1);
                    v
                }, TaggedObject::from_tagged_impl(heap_object.base), optional::<i32>::new_2());
            }
        }
    }

    #[inline(always)]
    pub unsafe fn visit_slot_impl_compressed_maybe_object_slot(
        this: *mut Self,
        isolate_or_cage_base: PtrComprCageBase,
        slot: CompressedMaybeObjectSlot,
    ) {
        let field_index = (slot.base.address().wrapping_sub((*this).parent_start.base.address()) as i32 as usize
            / SLOT_DATA_SIZE_U32) as i32;
        if VectorBool::index_mut(&raw mut (*(*this).generator).visited_fields, field_index as usize).to_bool() {
            __bit_reference::<VectorBool>::assign(
                &mut VectorBool::index_mut(&raw mut (*(*this).generator).visited_fields, field_index as usize),
                false,
            );
        } else {
            let mut heap_object = TaggedHeapObject::new();
            let loaded_value = slot.load_with_cage_base(isolate_or_cage_base);
            if loaded_value.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>(&raw mut heap_object) {
                Self::visit_heap_object_impl(this, heap_object, field_index);
            } else if loaded_value.base.get_heap_object_if_weak_weak(&raw mut heap_object) {
                V8HeapExplorer::set_weak_reference((*this).generator, (*this).parent, {
                    let v = (*this).next_index;
                    (*this).next_index = v.wrapping_add(1);
                    v
                }, TaggedObject::from_tagged_impl(heap_object.base), optional::<i32>::new_2());
            }
        }
    }

    #[inline(always)]
    pub unsafe fn visit_slot_impl_compressed_object_slot(
        this: *mut Self,
        isolate_or_cage_base: PtrComprCageBase,
        slot: CompressedObjectSlot,
    ) {
        let field_index = (slot.base.address().wrapping_sub((*this).parent_start.base.address()) as i32 as usize
            / SLOT_DATA_SIZE_U32) as i32;
        if VectorBool::index_mut(&raw mut (*(*this).generator).visited_fields, field_index as usize).to_bool() {
            __bit_reference::<VectorBool>::assign(
                &mut VectorBool::index_mut(&raw mut (*(*this).generator).visited_fields, field_index as usize),
                false,
            );
        } else {
            let mut heap_object = TaggedHeapObject::new();
            let loaded_value = slot.load_with_cage_base(isolate_or_cage_base);
            if loaded_value.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::CAN_BE_WEAK_STRONG }>(&raw mut heap_object) {
                Self::visit_heap_object_impl(this, heap_object, field_index);
            } else if loaded_value.base.get_heap_object_if_weak_strong(&raw mut heap_object) {
                V8HeapExplorer::set_weak_reference((*this).generator, (*this).parent, {
                    let v = (*this).next_index;
                    (*this).next_index = v.wrapping_add(1);
                    v
                }, TaggedObject::from_tagged_impl(heap_object.base), optional::<i32>::new_2());
            }
        }
    }

    #[inline(always)]
    pub unsafe fn visit_slot_impl_protected_maybe_object_slot(
        this: *mut Self,
        isolate_or_cage_base: PtrComprCageBase,
        slot: ProtectedMaybeObjectSlot,
    ) {
        let field_index = (slot.base.base.address().wrapping_sub((*this).parent_start.base.address()) as i32 as usize
            / SLOT_DATA_SIZE_U32) as i32;
        if VectorBool::index_mut(&raw mut (*(*this).generator).visited_fields, field_index as usize).to_bool() {
            __bit_reference::<VectorBool>::assign(
                &mut VectorBool::index_mut(&raw mut (*(*this).generator).visited_fields, field_index as usize),
                false,
            );
        } else {
            let mut heap_object = TaggedHeapObject::new();
            let loaded_value = slot.base.load_with_cage_base(isolate_or_cage_base);
            if loaded_value.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>(&raw mut heap_object) {
                Self::visit_heap_object_impl(this, heap_object, field_index);
            } else if loaded_value.base.get_heap_object_if_weak_weak(&raw mut heap_object) {
                V8HeapExplorer::set_weak_reference((*this).generator, (*this).parent, {
                    let v = (*this).next_index;
                    (*this).next_index = v.wrapping_add(1);
                    v
                }, TaggedObject::from_tagged_impl(heap_object.base), optional::<i32>::new_2());
            }
        }
    }

    #[inline(always)]
    pub unsafe fn visit_slot_impl<T: Copy>(
        this: *mut Self,
        isolate_or_cage_base: PtrComprCageBase,
        slot: OffHeapCompressedObjectSlot<T>,
    ) where
        T: DecompressTagged,
    {
        let field_index = (slot.base.base.address().wrapping_sub((*this).parent_start.base.address()) as i32 as usize
            / SLOT_DATA_SIZE_U32) as i32;
        if VectorBool::index_mut(&raw mut (*(*this).generator).visited_fields, field_index as usize).to_bool() {
            __bit_reference::<VectorBool>::assign(
                &mut VectorBool::index_mut(&raw mut (*(*this).generator).visited_fields, field_index as usize),
                false,
            );
        } else {
            let mut heap_object = TaggedHeapObject::new();
            let loaded_value = slot.base.load_with_cage_base(isolate_or_cage_base);
            if loaded_value.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::CAN_BE_WEAK_STRONG }>(&raw mut heap_object) {
                Self::visit_heap_object_impl(this, heap_object, field_index);
            } else if loaded_value.base.get_heap_object_if_weak_strong(&raw mut heap_object) {
                V8HeapExplorer::set_weak_reference((*this).generator, (*this).parent, {
                    let v = (*this).next_index;
                    (*this).next_index = v.wrapping_add(1);
                    v
                }, TaggedObject::from_tagged_impl(heap_object.base), optional::<i32>::new_2());
            }
        }
    }

    #[inline(always)]
    pub unsafe fn visit_heap_object_impl(this: *mut Self, heap_object: TaggedHeapObject, field_index: i32) {
        // The last parameter {field_offset} is only used to check some well-known
        // skipped references, so passing -1 * TAGGED_SIZE for objects embedded
        // into code is fine.
        V8HeapExplorer::set_hidden_reference(
            (*this).generator,
            (*this).parent_obj,
            (*this).parent,
            {
                let v = (*this).next_index;
                (*this).next_index = v.wrapping_add(1);
                v
            },
            TaggedObject::from_tagged_impl(heap_object.base),
            field_index.wrapping_mul(TAGGED_SIZE),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedReferencesExtractorVtable {
    pub destroy: unsafe fn(*mut IndexedReferencesExtractor),
    pub delete: unsafe fn(*mut IndexedReferencesExtractor),
    pub visit_pointers: unsafe fn(*mut IndexedReferencesExtractor, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut IndexedReferencesExtractor, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut IndexedReferencesExtractor, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut IndexedReferencesExtractor, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut IndexedReferencesExtractor, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut IndexedReferencesExtractor, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut IndexedReferencesExtractor, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut IndexedReferencesExtractor, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut IndexedReferencesExtractor, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut IndexedReferencesExtractor, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut IndexedReferencesExtractor, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut IndexedReferencesExtractor, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut IndexedReferencesExtractor, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut IndexedReferencesExtractor, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut IndexedReferencesExtractor, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut IndexedReferencesExtractor, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut IndexedReferencesExtractor, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut IndexedReferencesExtractor, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut IndexedReferencesExtractor, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut IndexedReferencesExtractor, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut IndexedReferencesExtractor, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut IndexedReferencesExtractor, usize),
}

pub static INDEXED_REFERENCES_EXTRACTOR_VTABLE: rt::Const<(rt::VTable<IndexedReferencesExtractorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IndexedReferencesExtractorVtable {
            destroy: IndexedReferencesExtractor::destroy,
            delete: |p0| unsafe {
                IndexedReferencesExtractor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                IndexedReferencesExtractor::visit_pointers(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                IndexedReferencesExtractor::visit_pointers_compressed_maybe_object_slot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                IndexedReferencesExtractor::visit_instruction_stream_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::visit_custom_weak_pointers(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_pointer_compressed_maybe_object_slot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_custom_weak_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_custom_weak_pointer(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
                ObjectVisitor::visit_ephemeron(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_code_target: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_code_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_embedded_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_external_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_internal_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_off_heap_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_external_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_external_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_cpp_heap_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                IndexedReferencesExtractor::visit_trusted_pointer(
                    p0,
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                IndexedReferencesExtractor::visit_protected_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                IndexedReferencesExtractor::visit_protected_pointer_protected_maybe_object_slot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_trusted_pointer_table_entry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                IndexedReferencesExtractor::visit_js_dispatch_table_entry(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_js_dispatch_table_entry_instruction_stream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_map_pointer: |p0, p1| unsafe {
                IndexedReferencesExtractor::visit_map_pointer(p0, rt::same_bytes(p1))
            },
        },
    },));

impl V8HeapExplorer {
    pub unsafe fn extract_references(this: *mut Self, entry: *mut HeapEntry, obj: TaggedHeapObject) {
        if is_js_global_proxy_heap_object(obj) {
            Self::extract_js_global_proxy_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<JSGlobalProxy>, JSGlobalProxy, HeapObject>(obj),
            );
        } else if is_js_array_buffer_heap_object(obj) {
            Self::extract_js_array_buffer_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<JSArrayBuffer>, JSArrayBuffer, HeapObject>(obj),
            );
        } else if is_js_object_heap_object(obj) {
            if is_js_weak_set_heap_object(obj) {
                Self::extract_js_weak_collection_references(
                    this,
                    entry,
                    <Tagged<JSWeakCollection>>::from_tagged::<JSWeakSet>(cast::<
                        TaggedHeapObject,
                        Tagged<JSWeakSet>,
                        JSWeakSet,
                        HeapObject,
                    >(obj)),
                );
            } else if is_js_weak_map_heap_object(obj) {
                Self::extract_js_weak_collection_references(
                    this,
                    entry,
                    <Tagged<JSWeakCollection>>::from_tagged::<JSWeakMap>(cast::<
                        TaggedHeapObject,
                        Tagged<JSWeakMap>,
                        JSWeakMap,
                        HeapObject,
                    >(obj)),
                );
            } else if is_js_set_heap_object(obj) {
                Self::extract_js_collection_references(
                    this,
                    entry,
                    <Tagged<JSCollection>>::from_tagged::<JSSet>(cast::<
                        TaggedHeapObject,
                        Tagged<JSSet>,
                        JSSet,
                        HeapObject,
                    >(obj)),
                );
            } else if is_js_map_heap_object(obj) {
                Self::extract_js_collection_references(
                    this,
                    entry,
                    <Tagged<JSCollection>>::from_tagged::<JSMap>(cast::<
                        TaggedHeapObject,
                        Tagged<JSMap>,
                        JSMap,
                        HeapObject,
                    >(obj)),
                );
            } else if is_js_promise_heap_object(obj) {
                Self::extract_js_promise_references(
                    this,
                    entry,
                    cast::<TaggedHeapObject, Tagged<JSPromise>, JSPromise, HeapObject>(obj),
                );
            } else if is_js_generator_object_heap_object(obj) {
                Self::extract_js_generator_object_references(
                    this,
                    entry,
                    cast::<TaggedHeapObject, Tagged<JSGeneratorObject>, JSGeneratorObject, HeapObject>(obj),
                );
            } else if is_js_weak_ref_heap_object(obj) {
                Self::extract_js_weak_ref_references(
                    this,
                    entry,
                    cast::<TaggedHeapObject, Tagged<JSWeakRef>, JSWeakRef, HeapObject>(obj),
                );
            } else if is_js_disposable_stack_base(obj) {
                Self::extract_js_disposable_stack_references(
                    this,
                    entry,
                    cast::<TaggedHeapObject, Tagged<JSDisposableStackBase>, JSDisposableStackBase, HeapObject>(obj),
                );
            } else if is_wasm_instance_object_heap_object(obj) {
                Self::extract_wasm_instance_object_references(
                    this,
                    cast::<TaggedHeapObject, Tagged<WasmInstanceObject>, WasmInstanceObject, HeapObject>(obj),
                    entry,
                );
            } else if is_wasm_module_object_heap_object(obj) {
                Self::extract_wasm_module_object_references(
                    this,
                    cast::<TaggedHeapObject, Tagged<WasmModuleObject>, WasmModuleObject, HeapObject>(obj),
                    entry,
                );
            }
            Self::extract_js_object_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<JSObject>, JSObject, HeapObject>(obj),
            );
        } else if is_string_heap_object(obj) {
            Self::extract_string_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<String>, String, HeapObject>(obj),
            );
        } else if is_symbol_heap_object(obj) {
            Self::extract_symbol_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<Symbol>, Symbol, HeapObject>(obj),
            );
        } else if is_wasm_custom_map_heap_object(obj) {
            // Must check this before {is_map} below due to instance type ranges.
            Self::extract_wasm_custom_map_references(
                this,
                cast::<TaggedHeapObject, Tagged<WasmCustomMap>, WasmCustomMap, HeapObject>(obj),
                entry,
            );
        } else if is_map_heap_object(obj) {
            Self::extract_map_references(this, entry, cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(obj));
        } else if is_shared_function_info_heap_object(obj) {
            Self::extract_shared_function_info_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(obj),
            );
        } else if is_script_heap_object(obj) {
            Self::extract_script_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(obj),
            );
        } else if is_accessor_info_heap_object(obj) {
            Self::extract_accessor_info_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<AccessorInfo>, AccessorInfo, HeapObject>(obj),
            );
        } else if is_accessor_pair_heap_object(obj) {
            Self::extract_accessor_pair_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<AccessorPair>, AccessorPair, HeapObject>(obj),
            );
        } else if is::<
            TaggedHeapObject,
            CastTraitsImpl<Code>,
            HeapObject,
            CastTraitsCode,
            (),
            false,
            (),
            CastTraitsCode,
            (),
            false,
            (),
            (),
            (),
            (),
        >(obj)
        {
            Self::extract_code_references(
                this,
                entry,
                trusted_cast::<TaggedHeapObject, Tagged<Code>, Code, HeapObject>(obj),
            );
        } else if is::<
            TaggedHeapObject,
            CastTraitsImpl<InstructionStream>,
            HeapObject,
            CastTraitsInstructionStream,
            (),
            false,
            (),
            CastTraitsInstructionStream,
            (),
            false,
            (),
            (),
            (),
            (),
        >(obj)
        {
            Self::extract_instruction_stream_references(
                this,
                entry,
                trusted_cast::<TaggedHeapObject, Tagged<InstructionStream>, InstructionStream, HeapObject>(obj),
            );
        } else if is_cell_heap_object(obj) {
            Self::extract_cell_references(this, entry, cast::<TaggedHeapObject, Tagged<Cell>, Cell, HeapObject>(obj));
        } else if is_feedback_cell_heap_object(obj) {
            Self::extract_feedback_cell_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<FeedbackCell>, FeedbackCell, HeapObject>(obj),
            );
        } else if is_property_cell_heap_object(obj) {
            Self::extract_property_cell_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<PropertyCell>, PropertyCell, HeapObject>(obj),
            );
        } else if is_prototype_info_heap_object(obj) {
            Self::extract_prototype_info_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<PrototypeInfo>, PrototypeInfo, HeapObject>(obj),
            );
        } else if is_allocation_site_heap_object(obj) {
            Self::extract_allocation_site_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<AllocationSite>, AllocationSite, HeapObject>(obj),
            );
        } else if is_array_boilerplate_description_heap_object(obj) {
            Self::extract_array_boilerplate_description_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<ArrayBoilerplateDescription>, ArrayBoilerplateDescription, HeapObject>(
                    obj,
                ),
            );
        } else if is_regexp_boilerplate_description_heap_object(obj) {
            Self::extract_regexp_boilerplate_description_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<RegExpBoilerplateDescription>, RegExpBoilerplateDescription, HeapObject>(
                    obj,
                ),
            );
        } else if is_feedback_vector_heap_object(obj) {
            Self::extract_feedback_vector_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<FeedbackVector>, FeedbackVector, HeapObject>(obj),
            );
        } else if is_descriptor_array_heap_object(obj) {
            Self::extract_descriptor_array_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<DescriptorArray>, DescriptorArray, HeapObject>(obj),
            );
        } else if heap_object::is_enum_cache(obj) {
            Self::extract_enum_cache_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<EnumCache>, EnumCache, HeapObject>(obj),
            );
        } else if heap_object::is_transition_array(obj) {
            Self::extract_transition_array_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<TransitionArray>, TransitionArray, HeapObject>(obj),
            );
        } else if is_weak_fixed_array_heap_object(obj) {
            Self::extract_weak_array_references_weak_fixed_array(
                this,
                WeakFixedArray::offset_of_data_start_weak_fixed_array(),
                entry,
                cast::<TaggedHeapObject, Tagged<WeakFixedArray>, WeakFixedArray, HeapObject>(obj),
            );
        } else if is_weak_array_list_heap_object(obj) {
            Self::extract_weak_array_references_weak_array_list(
                this,
                WeakArrayList::HEADER_SIZE as i32,
                entry,
                cast::<TaggedHeapObject, Tagged<WeakArrayList>, WeakArrayList, HeapObject>(obj),
            );
        } else if is_context_heap_object(obj) {
            Self::extract_context_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<Context>, Context, HeapObject>(obj),
            );
        } else if is_ephemeron_hash_table(obj) {
            Self::extract_ephemeron_hash_table_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<EphemeronHashTable>, EphemeronHashTable, HeapObject>(obj),
            );
        } else if is_fixed_array_heap_object(obj) {
            Self::extract_fixed_array_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(obj),
            );
        } else if is_weak_cell(obj) {
            Self::extract_weak_cell_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<WeakCell>, WeakCell, HeapObject>(obj),
            );
        } else if is_heap_number_heap_object(obj) {
            Self::extract_number_reference(this, entry, TaggedObject::from_tagged_impl(obj.base));
        } else if is::<
            TaggedHeapObject,
            CastTraitsImpl<BytecodeArray>,
            HeapObject,
            CastTraitsBytecodeArray,
            (),
            false,
            (),
            CastTraitsBytecodeArray,
            (),
            false,
            (),
            (),
            (),
            (),
        >(obj)
        {
            Self::extract_bytecode_array_references(
                this,
                entry,
                trusted_cast::<TaggedHeapObject, Tagged<BytecodeArray>, BytecodeArray, HeapObject>(obj),
            );
        } else if is_scope_info_heap_object(obj) {
            Self::extract_scope_info_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<ScopeInfo>, ScopeInfo, HeapObject>(obj),
            );
        } else if is_cpp_heap_external_object_heap_object(obj) {
            Self::extract_cpp_heap_external_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<CppHeapExternalObject>, CppHeapExternalObject, HeapObject>(obj),
            );
        } else if is_cpp_gc_managed_base_heap_object(obj) {
            Self::extract_cpp_gc_managed_base_references(
                this,
                entry,
                cast::<TaggedHeapObject, Tagged<CppGCManagedBase>, CppGCManagedBase, HeapObject>(obj),
            );
        } else if is_wasm_struct_heap_object(obj) {
            Self::extract_wasm_struct_references(
                this,
                cast::<TaggedHeapObject, Tagged<WasmStruct>, WasmStruct, HeapObject>(obj),
                entry,
            );
        } else if is_wasm_array_heap_object(obj) {
            Self::extract_wasm_array_references(
                this,
                cast::<TaggedHeapObject, Tagged<WasmArray>, WasmArray, HeapObject>(obj),
                entry,
            );
        } else if is::<
            TaggedHeapObject,
            CastTraitsImpl<WasmTrustedInstanceData>,
            HeapObject,
            CastTraitsWasmTrustedInstanceData,
            (),
            false,
            (),
            CastTraitsWasmTrustedInstanceData,
            (),
            false,
            (),
            (),
            (),
            (),
        >(obj)
        {
            Self::extract_wasm_trusted_instance_data_references(
                this,
                trusted_cast::<TaggedHeapObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, HeapObject>(
                    obj,
                ),
                entry,
            );
        }
    }

    pub unsafe fn extract_js_global_proxy_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        proxy: Tagged<JSGlobalProxy>,
    ) {
        let mut maybe_context = JSReceiver::get_creation_context(proxy.arrow() as *const JSReceiver);
        if !maybe_context.base.base.base.base.base.has_value() {
            return;
        }
        let native_context = *optional::<Tagged<NativeContext>>::value_mut(&raw mut maybe_context);
        Self::set_shortcut_reference(
            this,
            entry,
            c"native_context".as_ptr(),
            TaggedObject::from_tagged_impl(native_context.base.base),
        );
        Self::set_shortcut_reference(
            this,
            entry,
            c"global_object".as_ptr(),
            TaggedObject::from_tagged_impl(NativeContext::global_object(native_context.arrow()).base.base),
        );
    }

    pub unsafe fn extract_js_object_references(this: *mut Self, entry: *mut HeapEntry, js_obj: Tagged<JSObject>) {
        let obj = js_obj.base;
        Self::extract_property_references(this, js_obj, entry);
        Self::extract_element_references(this, js_obj, entry);
        Self::extract_internal_references(this, js_obj, entry);
        let isolate = Isolate::from_heap((*this).heap);
        rt::local!(
            iter = PrototypeIterator::construct_tagged(
                isolate,
                <Tagged<JSReceiver>>::from_tagged::<JSObject>(js_obj),
                WhereToStart::StartAtPrototype,
                WhereToEnd::END_AT_NULL
            )
        );
        let roots = ReadOnlyRoots::from_isolate(isolate);
        Self::set_property_reference(
            this,
            entry,
            <Tagged<Name>>::from_tagged_internalized_string(roots.proto_string()),
            TaggedObject::from_tagged_impl(
                PrototypeIterator::get_current::<TaggedUnion<JSPrototype>, JSPrototype>(iter).base.base,
            ),
            std::ptr::null::<i8>(),
            -1,
        );
        if is_js_bound_function_heap_object(obj) {
            let js_fun = cast::<TaggedHeapObject, Tagged<JSBoundFunction>, JSBoundFunction, HeapObject>(obj);
            Self::tag_object(
                this,
                TaggedObject::from_tagged_impl(JSBoundFunction::bound_arguments(js_fun.arrow()).base.base),
                c"(bound arguments)".as_ptr(),
                optional::<HeapEntryType>::new_heap_entry_type(),
                false,
            );
            Self::set_internal_reference(
                this,
                entry,
                c"bindings".as_ptr(),
                TaggedObject::from_tagged_impl(JSBoundFunction::bound_arguments(js_fun.arrow()).base.base),
                offset_of!(JSBoundFunction, bound_arguments) as i32,
            );
            Self::set_internal_reference(
                this,
                entry,
                c"bound_this".as_ptr(),
                JSBoundFunction::bound_this(js_fun.arrow()).base,
                offset_of!(JSBoundFunction, bound_this) as i32,
            );
            Self::set_internal_reference(
                this,
                entry,
                c"bound_function".as_ptr(),
                TaggedObject::from_tagged_impl(JSBoundFunction::bound_target_function(js_fun.arrow()).base.base),
                offset_of!(JSBoundFunction, bound_target_function) as i32,
            );
            let bindings = JSBoundFunction::bound_arguments(js_fun.arrow());
            let bindings_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                bindings.arrow() as *const FixedArrayBase
            ));
            for i in 0..bindings_len {
                let reference_name =
                    StringsStorage::get_formatted((*this).names, c"bound_argument_%d".as_ptr(), rt::va!(i));
                Self::set_shortcut_reference(
                    this,
                    entry,
                    reference_name,
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        bindings.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                );
            }
        } else if is_js_function_heap_object(obj) {
            let js_fun = cast::<Tagged<JSObject>, Tagged<JSFunction>, JSFunction, JSObject>(js_obj);
            if JSFunction::has_prototype_slot(js_fun.arrow()) {
                let proto_or_map = JSFunction::prototype_or_initial_map(js_fun.arrow(), ACQUIRE_LOAD).base;
                if is_js_receiver_heap_object(proto_or_map) {
                    // The field contains the "prototype" property value.
                    Self::set_property_reference(
                        this,
                        entry,
                        <Tagged<Name>>::from_tagged_internalized_string(roots.prototype_string()),
                        JSFunction::prototype(js_fun.arrow()).base,
                        std::ptr::null::<i8>(),
                        offset_of!(JSFunctionWithPrototype, prototype_or_initial_map) as i32,
                    );
                } else if !is_the_hole_tagged(proto_or_map) {
                    // The function's "prototype" property value is stored indirectly
                    // (either in initial map or in Tuple2).
                    Self::set_property_reference(
                        this,
                        entry,
                        <Tagged<Name>>::from_tagged_internalized_string(roots.prototype_string()),
                        JSFunction::prototype(js_fun.arrow()).base,
                        std::ptr::null::<i8>(),
                        -1,
                    );
                    if is_tuple2_heap_object(proto_or_map) {
                        let tuple = cast::<TaggedHeapObject, Tagged<Tuple2>, Tuple2, HeapObject>(proto_or_map);
                        Self::tag_object(
                            this,
                            TaggedObject::from_tagged_impl(tuple.base.base),
                            c"(non-instance prototype tuple)".as_ptr(),
                            optional::<HeapEntryType>::new_heap_entry_type(),
                            false,
                        );
                        Self::set_internal_reference(
                            this,
                            entry,
                            c"non_instance_prototype_tuple".as_ptr(),
                            TaggedObject::from_tagged_impl(tuple.base.base),
                            offset_of!(JSFunctionWithPrototype, prototype_or_initial_map) as i32,
                        );
                    } else {
                        Self::set_internal_reference(
                            this,
                            entry,
                            c"initial_map".as_ptr(),
                            TaggedObject::from_tagged_impl(proto_or_map.base),
                            offset_of!(JSFunctionWithPrototype, prototype_or_initial_map) as i32,
                        );
                    }
                }
            }
            let shared_info = JSFunction::shared(js_fun.arrow());
            Self::tag_object(
                this,
                TaggedObject::from_tagged_impl(JSFunction::raw_feedback_cell(js_fun.arrow()).base.base),
                c"(function feedback cell)".as_ptr(),
                optional::<HeapEntryType>::new_heap_entry_type(),
                false,
            );
            Self::set_internal_reference(
                this,
                entry,
                c"feedback_cell".as_ptr(),
                TaggedObject::from_tagged_impl(JSFunction::raw_feedback_cell(js_fun.arrow()).base.base),
                offset_of!(JSFunction, feedback_cell) as i32,
            );
            Self::tag_object(
                this,
                TaggedObject::from_tagged_impl(shared_info.base.base),
                c"(shared function info)".as_ptr(),
                optional::<HeapEntryType>::new_heap_entry_type(),
                false,
            );
            Self::set_internal_reference(
                this,
                entry,
                c"shared".as_ptr(),
                TaggedObject::from_tagged_impl(shared_info.base.base),
                offset_of!(JSFunction, shared_function_info) as i32,
            );
            Self::tag_object(
                this,
                TaggedObject::from_tagged_impl(JSFunction::context(js_fun.arrow()).base.base),
                c"(context)".as_ptr(),
                optional::<HeapEntryType>::new_heap_entry_type(),
                false,
            );
            Self::set_internal_reference(
                this,
                entry,
                c"context".as_ptr(),
                TaggedObject::from_tagged_impl(JSFunction::context(js_fun.arrow()).base.base),
                offset_of!(JSFunction, context) as i32,
            );
            let handle = JSFunction::dispatch_handle(js_fun.arrow());
            if !strong_alias::eq_2::<JSDispatchHandleAliasTag>(handle, NULL_JS_DISPATCH_HANDLE) {
                Self::set_internal_reference(
                    this,
                    entry,
                    c"code".as_ptr(),
                    TaggedObject::from_tagged_impl(
                        JSFunction::code(js_fun.arrow(), IsolateForSandbox::new::<Isolate>(isolate)).base.base,
                    ),
                    offset_of!(JSFunction, dispatch_handle) as i32,
                );
            } else {
                Self::mark_visited_field(this, offset_of!(JSFunction, dispatch_handle) as i32);
            }
        } else if is_js_global_object_heap_object(obj) {
            let global_obj = cast::<TaggedHeapObject, Tagged<JSGlobalObject>, JSGlobalObject, HeapObject>(obj);
            Self::set_internal_reference(
                this,
                entry,
                c"global_proxy".as_ptr(),
                TaggedObject::from_tagged_impl(JSGlobalObject::raw_global_proxy(global_obj.arrow()).base),
                offset_of!(JSGlobalObject, global_proxy) as i32,
            );
        } else if is_js_array_buffer_view_heap_object(obj) {
            let view = cast::<TaggedHeapObject, Tagged<JSArrayBufferView>, JSArrayBufferView, HeapObject>(obj);
            Self::set_internal_reference(
                this,
                entry,
                c"buffer".as_ptr(),
                TaggedObject::from_tagged_impl(JSArrayBufferView::buffer(view.arrow()).base.base),
                offset_of!(JSArrayBufferView, buffer) as i32,
            );
        }
        Self::tag_object(
            this,
            JSReceiver::raw_properties_or_hash(js_obj.arrow() as *const JSReceiver).base,
            c"(object properties)".as_ptr(),
            optional::<HeapEntryType>::new_heap_entry_type(),
            false,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"properties".as_ptr(),
            JSReceiver::raw_properties_or_hash(js_obj.arrow() as *const JSReceiver).base,
            offset_of!(JSObject, base.properties_or_hash) as i32,
        );
        Self::tag_object(
            this,
            TaggedObject::from_tagged_impl(JSObject::elements(js_obj.arrow()).base.base),
            c"(object elements)".as_ptr(),
            optional::<HeapEntryType>::new_heap_entry_type(),
            false,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"elements".as_ptr(),
            TaggedObject::from_tagged_impl(JSObject::elements(js_obj.arrow()).base.base),
            offset_of!(JSObject, elements) as i32,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalDataEntryAllocator {
    pub base: HeapEntriesAllocator,
    pub size: usize,
    pub explorer: *mut V8HeapExplorer,
    pub name: *const i8,
}

impl ExternalDataEntryAllocator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapEntriesAllocator::destroy(this as *mut HeapEntriesAllocator); }

    #[inline]
    pub unsafe fn new(size: usize, explorer: *mut V8HeapExplorer, name: *const i8) -> Self {
        let mut this = Self { base: HeapEntriesAllocator::new(), size, explorer, name };
        this.base.vptr = rt::table!(EXTERNAL_DATA_ENTRY_ALLOCATOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn allocate_entry(this: *mut Self, ptr: *mut rt::c_void) -> *mut HeapEntry {
        V8HeapExplorer::add_entry_usize(
            (*this).explorer,
            ptr as usize,
            HeapEntryType::Native,
            (*this).name,
            (*this).size,
        )
    }

    #[inline]
    pub unsafe fn allocate_entry_smi(this: *mut Self, smi: TaggedSmi) -> *mut HeapEntry { unreachable!() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalDataEntryAllocatorVtable {
    pub destroy: unsafe fn(*mut ExternalDataEntryAllocator),
    pub delete: unsafe fn(*mut ExternalDataEntryAllocator),
    pub allocate_entry: unsafe fn(*mut ExternalDataEntryAllocator, *mut rt::c_void) -> *mut HeapEntry,
    pub allocate_entry_2: unsafe fn(*mut ExternalDataEntryAllocator, usize) -> *mut HeapEntry,
}

pub static EXTERNAL_DATA_ENTRY_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<ExternalDataEntryAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExternalDataEntryAllocatorVtable {
            destroy: ExternalDataEntryAllocator::destroy,
            delete: |p0| unsafe {
                ExternalDataEntryAllocator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            allocate_entry: ExternalDataEntryAllocator::allocate_entry,
            allocate_entry_2: |p0, p1| unsafe {
                ExternalDataEntryAllocator::allocate_entry_smi(p0, rt::same_bytes(p1))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringRecorder {
    pub base: SharedMemoryUsageRecorder,
    pub entry: *mut HeapEntry,
    pub explorer: *mut V8HeapExplorer,
    pub generator: *mut HeapSnapshotGenerator,
    pub names: *mut StringsStorage,
    pub next_index: i32,
}

impl ExternalStringRecorder {
    #[inline]
    pub unsafe fn new(
        entry: *mut HeapEntry,
        explorer: *mut V8HeapExplorer,
        generator: *mut HeapSnapshotGenerator,
        names: *mut StringsStorage,
    ) -> Self {
        let mut this =
            Self { base: SharedMemoryUsageRecorder::new(), entry, explorer, generator, names, next_index: 1 };
        this.base.vptr = rt::table!(EXTERNAL_STRING_RECORDER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn record_shared_memory_usage(this: *mut Self, location: *const rt::c_void, size: usize) {
        let mut allocator =
            ExternalDataEntryAllocator::new(size, (*this).explorer, c"system / ExternalStringData".as_ptr());
        let data_entry = HeapSnapshotGenerator::find_or_add_entry(
            (*this).generator,
            location as *mut rt::c_void,
            &raw mut allocator as *mut HeapEntriesAllocator,
        );
        let name = StringsStorage::get_formatted(
            (*this).names,
            c"%d / backing_store".as_ptr(),
            rt::va!({
                let v = (*this).next_index;
                (*this).next_index = v.wrapping_add(1);
                v
            }),
        );
        HeapEntry::set_named_reference(
            (*this).entry,
            HeapGraphEdgeType::Internal,
            name,
            data_entry,
            (*this).generator,
            ReferenceVerification::OffHeapPointer,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringRecorderVtable {
    pub record_shared_memory_usage: unsafe fn(*mut ExternalStringRecorder, *const rt::c_void, usize),
}

#[cfg(not(feature = "libv8.so"))]
pub static EXTERNAL_STRING_RECORDER_VTABLE: rt::Const<(rt::VTable<ExternalStringRecorderVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExternalStringRecorderVtable {
            record_shared_memory_usage: ExternalStringRecorder::record_shared_memory_usage,
        },
    },));

impl V8HeapExplorer {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn extract_string_references(this: *mut Self, entry: *mut HeapEntry, string: Tagged<String>) {
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"length".as_ptr(),
            String::length(string.arrow()) as i32,
        );
        if StringsStorage::needs_truncation((*this).names, String::length(string.arrow()))
            && !Self::is_script_source(this, string)
        {
            Self::add_bool_edge(this, entry, HeapGraphEdgeType::Internal, c"truncated".as_ptr(), true);
            Self::add_int_edge(
                this,
                entry,
                HeapGraphEdgeType::Internal,
                c"hash".as_ptr(),
                Name::ensure_hash(string.arrow() as *mut Name) as i32,
            );
        }
        if !String::is_one_byte_representation(string.arrow()) {
            Self::add_bool_edge(this, entry, HeapGraphEdgeType::Internal, c"two_byte_representation".as_ptr(), true);
        }
        if is_cons_string(string.base) {
            let cs = cast::<Tagged<String>, Tagged<ConsString>, ConsString, String>(string);
            Self::set_internal_reference(
                this,
                entry,
                c"first".as_ptr(),
                TaggedObject::from_tagged_impl(ConsString::first(cs.arrow()).base.base),
                offset_of!(ConsString, first) as i32,
            );
            Self::set_internal_reference(
                this,
                entry,
                c"second".as_ptr(),
                TaggedObject::from_tagged_impl(ConsString::second(cs.arrow()).base.base),
                offset_of!(ConsString, second) as i32,
            );
        } else if is_sliced_string_heap_object(string.base) {
            let ss = cast::<Tagged<String>, Tagged<SlicedString>, SlicedString, String>(string);
            Self::set_internal_reference(
                this,
                entry,
                c"parent".as_ptr(),
                TaggedObject::from_tagged_impl(SlicedString::parent(ss.arrow()).base.base),
                offset_of!(SlicedString, parent) as i32,
            );
            Self::add_int_edge(
                this,
                entry,
                HeapGraphEdgeType::Internal,
                c"offset".as_ptr(),
                SlicedString::offset(ss.arrow()),
            );
        } else if is_thin_string_heap_object(string.base) {
            let ts = cast::<Tagged<String>, Tagged<ThinString>, ThinString, String>(string);
            Self::set_internal_reference(
                this,
                entry,
                c"actual".as_ptr(),
                TaggedObject::from_tagged_impl(ThinString::actual(ts.arrow()).base.base),
                offset_of!(ThinString, actual) as i32,
            );
        } else if is_external_string_heap_object(string.base) {
            let es = cast::<Tagged<String>, Tagged<ExternalString>, ExternalString, String>(string);
            RawHashSetJSObject::insert::<ExternalString>(
                HeapSnapshotGenerator::get_cpp_heap_wrappers((*this).generator) as *mut RawHashSetJSObject,
                &raw const es,
            );
            let resource = get_external_string_resource(es);
            if !resource.is_null() {
                let mut recorder = ExternalStringRecorder::new(entry, this, (*this).generator, (*this).names);
                ExternalStringResourceBase::dyn_estimate_shared_memory_usage(
                    resource,
                    &raw mut recorder as *mut SharedMemoryUsageRecorder,
                );
            }
        }
    }

    pub unsafe fn extract_symbol_references(this: *mut Self, entry: *mut HeapEntry, symbol: Tagged<Symbol>) {
        Self::set_internal_reference(
            this,
            entry,
            c"name".as_ptr(),
            TaggedObject::from_tagged_impl(Symbol::description(symbol.arrow()).base.base),
            offset_of!(Symbol, description) as i32,
        );
    }

    pub unsafe fn extract_js_collection_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        collection: Tagged<JSCollection>,
    ) {
        Self::set_internal_reference(
            this,
            entry,
            c"table".as_ptr(),
            JSCollection::table(collection.arrow()),
            offset_of!(JSCollection, table) as i32,
        );
    }

    pub unsafe fn extract_js_weak_collection_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        obj: Tagged<JSWeakCollection>,
    ) {
        Self::set_internal_reference(
            this,
            entry,
            c"table".as_ptr(),
            JSWeakCollection::table(obj.arrow()),
            offset_of!(JSWeakCollection, table) as i32,
        );
    }

    pub unsafe fn extract_ephemeron_hash_table_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        table: Tagged<EphemeronHashTable>,
    ) {
        let mut range = HashTableBase::iterate_entries(table.arrow() as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            let key_index = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
                { ENTRY_SIZE },
                { ELEMENTS_START_INDEX },
            >(i) + ENTRY_KEY_INDEX;
            let value_index =
                ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_value_index(i);
            let key = <TaggedArrayBase<FixedArray, Object>>::get(
                table.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                key_index as u32,
            );
            let value = <TaggedArrayBase<FixedArray, Object>>::get(
                table.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                value_index as u32,
            );
            // This stops auto-generating edges for the key and value from the table.
            // All edges are create by CreateEphmeronEdges() below.
            Self::mark_visited_field(this, <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(key_index));
            Self::mark_visited_field(this, <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(value_index));
            let key_entry = Self::get_entry(this, key);
            let value_entry = Self::get_entry(this, value);
            let table_entry = Self::get_entry(this, TaggedObject::from_tagged_impl(table.base.base));
            if !key_entry.is_null() && !is_undefined_object(key) {
                if !value_entry.is_null() {
                    HeapSnapshotGenerator::create_ephemeron_edges(
                        (*this).generator,
                        table_entry,
                        key_entry,
                        value_entry,
                    );
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
    }

    pub unsafe fn extract_js_disposable_stack_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        disposable_stack: Tagged<JSDisposableStackBase>,
    ) {
        Self::set_internal_reference(
            this,
            entry,
            c"stack".as_ptr(),
            TaggedObject::from_tagged_impl(JSDisposableStackBase::stack(disposable_stack.arrow()).base.base),
            offset_of!(JSDisposableStackBase, stack) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"error".as_ptr(),
            JSDisposableStackBase::error(disposable_stack.arrow()).base,
            offset_of!(JSDisposableStackBase, error) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"error_message".as_ptr(),
            JSDisposableStackBase::error_message(disposable_stack.arrow()).base,
            offset_of!(JSDisposableStackBase, error_message) as i32,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Struct {
    pub index: i32,
    pub name: *const i8,
}

/// These static arrays are used to prevent excessive code-size in
/// extract_context_references below, which would happen if we called
/// set_internal_reference for every native context field in a macro.
pub static NATIVE_CONTEXT_NAMES: rt::Const<[Struct; 299]> = rt::Const::new([
    Struct { index: ContextField::GLOBAL_PROXY_INDEX as i32, name: c"global_proxy_object".as_ptr() },
    Struct { index: ContextField::EMBEDDER_DATA_INDEX as i32, name: c"embedder_data".as_ptr() },
    Struct {
        index: ContextField::CONTINUATION_PRESERVED_EMBEDDER_DATA_INDEX as i32,
        name: c"continuation_preserved_embedder_data".as_ptr(),
    },
    Struct { index: ContextField::GENERATOR_NEXT_INTERNAL as i32, name: c"generator_next_internal".as_ptr() },
    Struct {
        index: ContextField::ASYNC_MODULE_EVALUATE_INTERNAL as i32,
        name: c"async_module_evaluate_internal".as_ptr(),
    },
    Struct { index: ContextField::REFLECT_APPLY_INDEX as i32, name: c"reflect_apply".as_ptr() },
    Struct { index: ContextField::REFLECT_CONSTRUCT_INDEX as i32, name: c"reflect_construct".as_ptr() },
    Struct { index: ContextField::PERFORM_PROMISE_THEN_INDEX as i32, name: c"perform_promise_then".as_ptr() },
    Struct { index: ContextField::PROMISE_THEN_INDEX as i32, name: c"promise_then".as_ptr() },
    Struct { index: ContextField::PROMISE_RESOLVE_INDEX as i32, name: c"promise_resolve".as_ptr() },
    Struct { index: ContextField::FUNCTION_PROTOTYPE_APPLY_INDEX as i32, name: c"function_prototype_apply".as_ptr() },
    Struct { index: ContextField::UINT8_ARRAY_FUN_INDEX as i32, name: c"uint8_array_fun".as_ptr() },
    Struct { index: ContextField::INT8_ARRAY_FUN_INDEX as i32, name: c"int8_array_fun".as_ptr() },
    Struct { index: ContextField::UINT16_ARRAY_FUN_INDEX as i32, name: c"uint16_array_fun".as_ptr() },
    Struct { index: ContextField::INT16_ARRAY_FUN_INDEX as i32, name: c"int16_array_fun".as_ptr() },
    Struct { index: ContextField::UINT32_ARRAY_FUN_INDEX as i32, name: c"uint32_array_fun".as_ptr() },
    Struct { index: ContextField::INT32_ARRAY_FUN_INDEX as i32, name: c"int32_array_fun".as_ptr() },
    Struct { index: ContextField::BIGUINT64_ARRAY_FUN_INDEX as i32, name: c"biguint64_array_fun".as_ptr() },
    Struct { index: ContextField::BIGINT64_ARRAY_FUN_INDEX as i32, name: c"bigint64_array_fun".as_ptr() },
    Struct { index: ContextField::UINT8_CLAMPED_ARRAY_FUN_INDEX as i32, name: c"uint8_clamped_array_fun".as_ptr() },
    Struct { index: ContextField::FLOAT32_ARRAY_FUN_INDEX as i32, name: c"float32_array_fun".as_ptr() },
    Struct { index: ContextField::FLOAT64_ARRAY_FUN_INDEX as i32, name: c"float64_array_fun".as_ptr() },
    Struct { index: ContextField::FLOAT16_ARRAY_FUN_INDEX as i32, name: c"float16_array_fun".as_ptr() },
    Struct { index: ContextField::RAB_GSAB_UINT8_ARRAY_MAP_INDEX as i32, name: c"rab_gsab_uint8_array_map".as_ptr() },
    Struct { index: ContextField::RAB_GSAB_INT8_ARRAY_MAP_INDEX as i32, name: c"rab_gsab_int8_array_map".as_ptr() },
    Struct { index: ContextField::RAB_GSAB_UINT16_ARRAY_MAP_INDEX as i32, name: c"rab_gsab_uint16_array_map".as_ptr() },
    Struct { index: ContextField::RAB_GSAB_INT16_ARRAY_MAP_INDEX as i32, name: c"rab_gsab_int16_array_map".as_ptr() },
    Struct { index: ContextField::RAB_GSAB_UINT32_ARRAY_MAP_INDEX as i32, name: c"rab_gsab_uint32_array_map".as_ptr() },
    Struct { index: ContextField::RAB_GSAB_INT32_ARRAY_MAP_INDEX as i32, name: c"rab_gsab_int32_array_map".as_ptr() },
    Struct {
        index: ContextField::RAB_GSAB_BIGUINT64_ARRAY_MAP_INDEX as i32,
        name: c"rab_gsab_biguint64_array_map".as_ptr(),
    },
    Struct {
        index: ContextField::RAB_GSAB_BIGINT64_ARRAY_MAP_INDEX as i32,
        name: c"rab_gsab_bigint64_array_map".as_ptr(),
    },
    Struct {
        index: ContextField::RAB_GSAB_UINT8_CLAMPED_ARRAY_MAP_INDEX as i32,
        name: c"rab_gsab_uint8_clamped_array_map".as_ptr(),
    },
    Struct {
        index: ContextField::RAB_GSAB_FLOAT32_ARRAY_MAP_INDEX as i32,
        name: c"rab_gsab_float32_array_map".as_ptr(),
    },
    Struct {
        index: ContextField::RAB_GSAB_FLOAT64_ARRAY_MAP_INDEX as i32,
        name: c"rab_gsab_float64_array_map".as_ptr(),
    },
    Struct {
        index: ContextField::RAB_GSAB_FLOAT16_ARRAY_MAP_INDEX as i32,
        name: c"rab_gsab_float16_array_map".as_ptr(),
    },
    Struct {
        index: ContextField::ABSTRACT_MODULE_SOURCE_FUNCTION_INDEX as i32,
        name: c"abstract_module_source_function".as_ptr(),
    },
    Struct {
        index: ContextField::ABSTRACT_MODULE_SOURCE_PROTOTYPE_INDEX as i32,
        name: c"abstract_module_source_prototype".as_ptr(),
    },
    Struct {
        index: ContextField::ACCESSOR_PROPERTY_DESCRIPTOR_MAP_INDEX as i32,
        name: c"accessor_property_descriptor_map".as_ptr(),
    },
    Struct {
        index: ContextField::ALLOW_CODE_GEN_FROM_STRINGS_INDEX as i32,
        name: c"allow_code_gen_from_strings".as_ptr(),
    },
    Struct { index: ContextField::ARRAY_BUFFER_FUN_INDEX as i32, name: c"array_buffer_fun".as_ptr() },
    Struct { index: ContextField::ARRAY_BUFFER_MAP_INDEX as i32, name: c"array_buffer_map".as_ptr() },
    Struct { index: ContextField::ARRAY_BUFFER_NOINIT_FUN_INDEX as i32, name: c"array_buffer_noinit_fun".as_ptr() },
    Struct { index: ContextField::ARRAY_FUNCTION_INDEX as i32, name: c"array_function".as_ptr() },
    Struct { index: ContextField::ARRAY_JOIN_STACK_INDEX as i32, name: c"array_join_stack".as_ptr() },
    Struct { index: ContextField::ARRAY_FROM_ASYNC_INDEX as i32, name: c"from_async".as_ptr() },
    Struct {
        index: ContextField::ASYNC_FROM_SYNC_ITERATOR_MAP_INDEX as i32,
        name: c"async_from_sync_iterator_map".as_ptr(),
    },
    Struct { index: ContextField::ASYNC_FUNCTION_FUNCTION_INDEX as i32, name: c"async_function_constructor".as_ptr() },
    Struct { index: ContextField::ASYNC_FUNCTION_OBJECT_MAP_INDEX as i32, name: c"async_function_object_map".as_ptr() },
    Struct {
        index: ContextField::ASYNC_GENERATOR_FUNCTION_FUNCTION_INDEX as i32,
        name: c"async_generator_function_function".as_ptr(),
    },
    Struct { index: ContextField::BIGINT_FUNCTION_INDEX as i32, name: c"bigint_function".as_ptr() },
    Struct { index: ContextField::BOOLEAN_FUNCTION_INDEX as i32, name: c"boolean_function".as_ptr() },
    Struct {
        index: ContextField::BOUND_FUNCTION_WITH_CONSTRUCTOR_MAP_INDEX as i32,
        name: c"bound_function_with_constructor_map".as_ptr(),
    },
    Struct {
        index: ContextField::BOUND_FUNCTION_WITHOUT_CONSTRUCTOR_MAP_INDEX as i32,
        name: c"bound_function_without_constructor_map".as_ptr(),
    },
    Struct {
        index: ContextField::CALL_AS_CONSTRUCTOR_DELEGATE_INDEX as i32,
        name: c"call_as_constructor_delegate".as_ptr(),
    },
    Struct { index: ContextField::CALL_AS_FUNCTION_DELEGATE_INDEX as i32, name: c"call_as_function_delegate".as_ptr() },
    Struct { index: ContextField::CALLSITE_FUNCTION_INDEX as i32, name: c"callsite_function".as_ptr() },
    Struct {
        index: ContextField::CONTEXT_EXTENSION_FUNCTION_INDEX as i32,
        name: c"context_extension_function".as_ptr(),
    },
    Struct {
        index: ContextField::DATA_PROPERTY_DESCRIPTOR_MAP_INDEX as i32,
        name: c"data_property_descriptor_map".as_ptr(),
    },
    Struct { index: ContextField::DATA_VIEW_FUN_INDEX as i32, name: c"data_view_fun".as_ptr() },
    Struct { index: ContextField::DATE_FUNCTION_INDEX as i32, name: c"date_function".as_ptr() },
    Struct { index: ContextField::DEBUG_CONTEXT_ID_INDEX as i32, name: c"debug_context_id".as_ptr() },
    Struct { index: ContextField::EMPTY_FUNCTION_INDEX as i32, name: c"empty_function".as_ptr() },
    Struct {
        index: ContextField::ERROR_MESSAGE_FOR_CODE_GEN_FROM_STRINGS_INDEX as i32,
        name: c"error_message_for_code_gen_from_strings".as_ptr(),
    },
    Struct {
        index: ContextField::ERROR_MESSAGE_FOR_WASM_CODE_GEN_INDEX as i32,
        name: c"error_message_for_wasm_code_gen".as_ptr(),
    },
    Struct { index: ContextField::ERRORS_THROWN_INDEX as i32, name: c"errors_thrown".as_ptr() },
    Struct { index: ContextField::EXTRAS_BINDING_OBJECT_INDEX as i32, name: c"extras_binding_object".as_ptr() },
    Struct {
        index: ContextField::FAST_ALIASED_ARGUMENTS_MAP_INDEX as i32,
        name: c"fast_aliased_arguments_map".as_ptr(),
    },
    Struct {
        index: ContextField::FAST_TEMPLATE_INSTANTIATIONS_CACHE_INDEX as i32,
        name: c"fast_template_instantiations_cache".as_ptr(),
    },
    Struct { index: ContextField::FUNCTION_FUNCTION_INDEX as i32, name: c"function_function".as_ptr() },
    Struct { index: ContextField::FUNCTION_PROTOTYPE_INDEX as i32, name: c"function_prototype".as_ptr() },
    Struct {
        index: ContextField::GENERATOR_FUNCTION_FUNCTION_INDEX as i32,
        name: c"generator_function_function".as_ptr(),
    },
    Struct {
        index: ContextField::GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX as i32,
        name: c"generator_object_prototype_map".as_ptr(),
    },
    Struct {
        index: ContextField::ASYNC_GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX as i32,
        name: c"async_generator_object_prototype_map".as_ptr(),
    },
    Struct {
        index: ContextField::INITIAL_ARRAY_ITERATOR_MAP_INDEX as i32,
        name: c"initial_array_iterator_map".as_ptr(),
    },
    Struct {
        index: ContextField::INITIAL_ARRAY_ITERATOR_PROTOTYPE_INDEX as i32,
        name: c"initial_array_iterator_prototype".as_ptr(),
    },
    Struct { index: ContextField::INITIAL_ARRAY_PROTOTYPE_INDEX as i32, name: c"initial_array_prototype".as_ptr() },
    Struct { index: ContextField::INITIAL_ERROR_PROTOTYPE_INDEX as i32, name: c"initial_error_prototype".as_ptr() },
    Struct {
        index: ContextField::INITIAL_GENERATOR_PROTOTYPE_INDEX as i32,
        name: c"initial_generator_prototype".as_ptr(),
    },
    Struct {
        index: ContextField::INITIAL_ASYNC_ITERATOR_PROTOTYPE_INDEX as i32,
        name: c"initial_async_iterator_prototype".as_ptr(),
    },
    Struct {
        index: ContextField::INITIAL_ASYNC_GENERATOR_PROTOTYPE_INDEX as i32,
        name: c"initial_async_generator_prototype".as_ptr(),
    },
    Struct { index: ContextField::INITIAL_ITERATOR_FUNCTION_INDEX as i32, name: c"initial_iterator_function".as_ptr() },
    Struct {
        index: ContextField::INITIAL_ITERATOR_HELPER_PROTOTYPE_INDEX as i32,
        name: c"initial_iterator_helper_prototype".as_ptr(),
    },
    Struct {
        index: ContextField::INITIAL_ITERATOR_PROTOTYPE_INDEX as i32,
        name: c"initial_iterator_prototype".as_ptr(),
    },
    Struct {
        index: ContextField::INITIAL_DISPOSABLE_STACK_PROTOTYPE_INDEX as i32,
        name: c"initial_disposable_stack_prototype".as_ptr(),
    },
    Struct {
        index: ContextField::INITIAL_MAP_ITERATOR_PROTOTYPE_INDEX as i32,
        name: c"initial_map_iterator_prototype".as_ptr(),
    },
    Struct { index: ContextField::INITIAL_MAP_PROTOTYPE_MAP_INDEX as i32, name: c"initial_map_prototype_map".as_ptr() },
    Struct { index: ContextField::INITIAL_OBJECT_PROTOTYPE_INDEX as i32, name: c"initial_object_prototype".as_ptr() },
    Struct {
        index: ContextField::INITIAL_SET_ITERATOR_PROTOTYPE_INDEX as i32,
        name: c"initial_set_iterator_prototype".as_ptr(),
    },
    Struct { index: ContextField::INITIAL_SET_PROTOTYPE_INDEX as i32, name: c"initial_set_prototype".as_ptr() },
    Struct { index: ContextField::INITIAL_SET_PROTOTYPE_MAP_INDEX as i32, name: c"initial_set_prototype_map".as_ptr() },
    Struct {
        index: ContextField::INITIAL_STRING_ITERATOR_MAP_INDEX as i32,
        name: c"initial_string_iterator_map".as_ptr(),
    },
    Struct {
        index: ContextField::INITIAL_STRING_ITERATOR_PROTOTYPE_INDEX as i32,
        name: c"initial_string_iterator_prototype".as_ptr(),
    },
    Struct { index: ContextField::INITIAL_STRING_PROTOTYPE_INDEX as i32, name: c"initial_string_prototype".as_ptr() },
    Struct {
        index: ContextField::INITIAL_WEAKMAP_PROTOTYPE_MAP_INDEX as i32,
        name: c"initial_weakmap_prototype_map".as_ptr(),
    },
    Struct {
        index: ContextField::INITIAL_WEAKSET_PROTOTYPE_MAP_INDEX as i32,
        name: c"initial_weakset_prototype_map".as_ptr(),
    },
    Struct { index: ContextField::INTL_COLLATOR_FUNCTION_INDEX as i32, name: c"intl_collator_function".as_ptr() },
    Struct {
        index: ContextField::INTL_DATE_TIME_FORMAT_FUNCTION_INDEX as i32,
        name: c"intl_date_time_format_function".as_ptr(),
    },
    Struct {
        index: ContextField::INTL_DISPLAY_NAMES_FUNCTION_INDEX as i32,
        name: c"intl_display_names_function".as_ptr(),
    },
    Struct {
        index: ContextField::INTL_DURATION_FORMAT_FUNCTION_INDEX as i32,
        name: c"intl_duration_format_function".as_ptr(),
    },
    Struct {
        index: ContextField::INTL_NUMBER_FORMAT_FUNCTION_INDEX as i32,
        name: c"intl_number_format_function".as_ptr(),
    },
    Struct { index: ContextField::INTL_LOCALE_FUNCTION_INDEX as i32, name: c"intl_locale_function".as_ptr() },
    Struct { index: ContextField::INTL_LIST_FORMAT_FUNCTION_INDEX as i32, name: c"intl_list_format_function".as_ptr() },
    Struct {
        index: ContextField::INTL_PLURAL_RULES_FUNCTION_INDEX as i32,
        name: c"intl_plural_rules_function".as_ptr(),
    },
    Struct {
        index: ContextField::INTL_RELATIVE_TIME_FORMAT_FUNCTION_INDEX as i32,
        name: c"intl_relative_time_format_function".as_ptr(),
    },
    Struct { index: ContextField::INTL_SEGMENTER_FUNCTION_INDEX as i32, name: c"intl_segmenter_function".as_ptr() },
    Struct { index: ContextField::INTL_SEGMENTS_MAP_INDEX as i32, name: c"intl_segments_map".as_ptr() },
    Struct {
        index: ContextField::INTL_SEGMENT_DATA_OBJECT_MAP_INDEX as i32,
        name: c"intl_segment_data_object_map".as_ptr(),
    },
    Struct {
        index: ContextField::INTL_SEGMENT_DATA_OBJECT_WORDLIKE_MAP_INDEX as i32,
        name: c"intl_segment_data_object_wordlike_map".as_ptr(),
    },
    Struct { index: ContextField::INTL_SEGMENT_ITERATOR_MAP_INDEX as i32, name: c"intl_segment_iterator_map".as_ptr() },
    Struct {
        index: ContextField::ITERATOR_FILTER_HELPER_MAP_INDEX as i32,
        name: c"iterator_filter_helper_map".as_ptr(),
    },
    Struct { index: ContextField::ITERATOR_MAP_HELPER_MAP_INDEX as i32, name: c"iterator_map_helper_map".as_ptr() },
    Struct { index: ContextField::ITERATOR_TAKE_HELPER_MAP_INDEX as i32, name: c"iterator_take_helper_map".as_ptr() },
    Struct { index: ContextField::ITERATOR_DROP_HELPER_MAP_INDEX as i32, name: c"iterator_drop_helper_map".as_ptr() },
    Struct {
        index: ContextField::ITERATOR_FLAT_MAP_HELPER_MAP_INDEX as i32,
        name: c"iterator_flatMap_helper_map".as_ptr(),
    },
    Struct {
        index: ContextField::ITERATOR_CONCAT_HELPER_MAP_INDEX as i32,
        name: c"iterator_concat_helper_map".as_ptr(),
    },
    Struct { index: ContextField::ITERATOR_ZIP_HELPER_MAP_INDEX as i32, name: c"iterator_zip_helper_map".as_ptr() },
    Struct {
        index: ContextField::ITERATOR_ZIP_KEYED_HELPER_MAP_INDEX as i32,
        name: c"iterator_zip_keyed_helper_map".as_ptr(),
    },
    Struct { index: ContextField::ITERATOR_FUNCTION_INDEX as i32, name: c"iterator_function".as_ptr() },
    Struct {
        index: ContextField::VALID_ITERATOR_WRAPPER_MAP_INDEX as i32,
        name: c"valid_iterator_wrapper_map".as_ptr(),
    },
    Struct { index: ContextField::ITERATOR_RESULT_MAP_INDEX as i32, name: c"iterator_result_map".as_ptr() },
    Struct {
        index: ContextField::JS_ARRAY_PACKED_SMI_ELEMENTS_MAP_INDEX as i32,
        name: c"js_array_packed_smi_elements_map".as_ptr(),
    },
    Struct {
        index: ContextField::JS_ARRAY_HOLEY_SMI_ELEMENTS_MAP_INDEX as i32,
        name: c"js_array_holey_smi_elements_map".as_ptr(),
    },
    Struct {
        index: ContextField::JS_ARRAY_PACKED_ELEMENTS_MAP_INDEX as i32,
        name: c"js_array_packed_elements_map".as_ptr(),
    },
    Struct {
        index: ContextField::JS_ARRAY_HOLEY_ELEMENTS_MAP_INDEX as i32,
        name: c"js_array_holey_elements_map".as_ptr(),
    },
    Struct {
        index: ContextField::JS_ARRAY_PACKED_DOUBLE_ELEMENTS_MAP_INDEX as i32,
        name: c"js_array_packed_double_elements_map".as_ptr(),
    },
    Struct {
        index: ContextField::JS_ARRAY_HOLEY_DOUBLE_ELEMENTS_MAP_INDEX as i32,
        name: c"js_array_holey_double_elements_map".as_ptr(),
    },
    Struct {
        index: ContextField::JS_ARRAY_TEMPLATE_LITERAL_OBJECT_MAP as i32,
        name: c"js_array_template_literal_object_map".as_ptr(),
    },
    Struct {
        index: ContextField::JS_DISPOSABLE_STACK_FUNCTION_INDEX as i32,
        name: c"js_disposable_stack_function".as_ptr(),
    },
    Struct {
        index: ContextField::JS_ASYNC_DISPOSABLE_STACK_FUNCTION_INDEX as i32,
        name: c"js_async_disposable_stack_function".as_ptr(),
    },
    Struct { index: ContextField::JS_DISPOSABLE_STACK_MAP_INDEX as i32, name: c"js_disposable_stack_map".as_ptr() },
    Struct { index: ContextField::JS_MAP_FUN_INDEX as i32, name: c"js_map_fun".as_ptr() },
    Struct { index: ContextField::JS_MAP_MAP_INDEX as i32, name: c"js_map_map".as_ptr() },
    Struct { index: ContextField::JS_MODULE_NAMESPACE_MAP as i32, name: c"js_module_namespace_map".as_ptr() },
    Struct {
        index: ContextField::JS_DEFERRED_MODULE_NAMESPACE_MAP as i32,
        name: c"js_deferred_module_namespace_map".as_ptr(),
    },
    Struct { index: ContextField::JS_RAW_JSON_MAP as i32, name: c"js_raw_json_map".as_ptr() },
    Struct { index: ContextField::JS_SET_FUN_INDEX as i32, name: c"js_set_fun".as_ptr() },
    Struct { index: ContextField::JS_SET_MAP_INDEX as i32, name: c"js_set_map".as_ptr() },
    Struct { index: ContextField::JS_WEAK_MAP_FUN_INDEX as i32, name: c"js_weak_map_fun".as_ptr() },
    Struct { index: ContextField::JS_WEAK_SET_FUN_INDEX as i32, name: c"js_weak_set_fun".as_ptr() },
    Struct { index: ContextField::JS_WEAK_REF_FUNCTION_INDEX as i32, name: c"js_weak_ref_fun".as_ptr() },
    Struct {
        index: ContextField::JS_FINALIZATION_REGISTRY_FUNCTION_INDEX as i32,
        name: c"js_finalization_registry_fun".as_ptr(),
    },
    Struct { index: ContextField::JSON_OBJECT as i32, name: c"json_object".as_ptr() },
    Struct {
        index: ContextField::PROMISE_WITHRESOLVERS_RESULT_MAP_INDEX as i32,
        name: c"promise_withresolvers_result_map".as_ptr(),
    },
    Struct { index: ContextField::META_MAP_INDEX as i32, name: c"meta_map".as_ptr() },
    Struct { index: ContextField::FUNCTION_CONTEXT_MAP_INDEX as i32, name: c"function_context_map".as_ptr() },
    Struct { index: ContextField::MODULE_CONTEXT_MAP_INDEX as i32, name: c"module_context_map".as_ptr() },
    Struct { index: ContextField::EVAL_CONTEXT_MAP_INDEX as i32, name: c"eval_context_map".as_ptr() },
    Struct { index: ContextField::SCRIPT_CONTEXT_MAP_INDEX as i32, name: c"script_context_map".as_ptr() },
    Struct { index: ContextField::AWAIT_CONTEXT_MAP_INDEX as i32, name: c"await_context_map".as_ptr() },
    Struct { index: ContextField::BLOCK_CONTEXT_MAP_INDEX as i32, name: c"block_context_map".as_ptr() },
    Struct { index: ContextField::CATCH_CONTEXT_MAP_INDEX as i32, name: c"catch_context_map".as_ptr() },
    Struct { index: ContextField::WITH_CONTEXT_MAP_INDEX as i32, name: c"with_context_map".as_ptr() },
    Struct {
        index: ContextField::DEBUG_EVALUATE_CONTEXT_MAP_INDEX as i32,
        name: c"debug_evaluate_context_map".as_ptr(),
    },
    Struct { index: ContextField::JS_RAB_GSAB_DATA_VIEW_MAP_INDEX as i32, name: c"js_rab_gsab_data_view_map".as_ptr() },
    Struct { index: ContextField::MAP_CACHE_INDEX as i32, name: c"map_cache".as_ptr() },
    Struct { index: ContextField::MAP_KEY_ITERATOR_MAP_INDEX as i32, name: c"map_key_iterator_map".as_ptr() },
    Struct {
        index: ContextField::MAP_KEY_VALUE_ITERATOR_MAP_INDEX as i32,
        name: c"map_key_value_iterator_map".as_ptr(),
    },
    Struct { index: ContextField::MAP_VALUE_ITERATOR_MAP_INDEX as i32, name: c"map_value_iterator_map".as_ptr() },
    Struct { index: ContextField::MATH_RANDOM_INDEX_INDEX as i32, name: c"math_random_index".as_ptr() },
    Struct { index: ContextField::MATH_RANDOM_STATE_INDEX as i32, name: c"math_random_state".as_ptr() },
    Struct { index: ContextField::MATH_RANDOM_CACHE_INDEX as i32, name: c"math_random_cache".as_ptr() },
    Struct { index: ContextField::NORMALIZED_MAP_CACHE_INDEX as i32, name: c"normalized_map_cache".as_ptr() },
    Struct { index: ContextField::NUMBER_FUNCTION_INDEX as i32, name: c"number_function".as_ptr() },
    Struct { index: ContextField::OBJECT_FUNCTION_INDEX as i32, name: c"object_function".as_ptr() },
    Struct { index: ContextField::OBJECT_FUNCTION_PROTOTYPE_INDEX as i32, name: c"object_function_prototype".as_ptr() },
    Struct {
        index: ContextField::OBJECT_FUNCTION_PROTOTYPE_MAP_INDEX as i32,
        name: c"object_function_prototype_map".as_ptr(),
    },
    Struct {
        index: ContextField::PROMISE_HOOK_INIT_FUNCTION_INDEX as i32,
        name: c"promise_hook_init_function".as_ptr(),
    },
    Struct {
        index: ContextField::PROMISE_HOOK_BEFORE_FUNCTION_INDEX as i32,
        name: c"promise_hook_before_function".as_ptr(),
    },
    Struct {
        index: ContextField::PROMISE_HOOK_AFTER_FUNCTION_INDEX as i32,
        name: c"promise_hook_after_function".as_ptr(),
    },
    Struct {
        index: ContextField::PROMISE_HOOK_RESOLVE_FUNCTION_INDEX as i32,
        name: c"promise_hook_resolve_function".as_ptr(),
    },
    Struct { index: ContextField::PROXY_CALLABLE_MAP_INDEX as i32, name: c"proxy_callable_map".as_ptr() },
    Struct { index: ContextField::PROXY_CONSTRUCTOR_MAP_INDEX as i32, name: c"proxy_constructor_map".as_ptr() },
    Struct { index: ContextField::PROXY_FUNCTION_INDEX as i32, name: c"proxy_function".as_ptr() },
    Struct { index: ContextField::PROXY_MAP_INDEX as i32, name: c"proxy_map".as_ptr() },
    Struct {
        index: ContextField::PROXY_REVOCABLE_RESULT_MAP_INDEX as i32,
        name: c"proxy_revocable_result_map".as_ptr(),
    },
    Struct { index: ContextField::PROMISE_PROTOTYPE_INDEX as i32, name: c"promise_prototype".as_ptr() },
    Struct { index: ContextField::RECORDER_CONTEXT_ID as i32, name: c"recorder_context_id".as_ptr() },
    Struct { index: ContextField::REGEXP_EXEC_FUNCTION_INDEX as i32, name: c"regexp_exec_function".as_ptr() },
    Struct { index: ContextField::REGEXP_FUNCTION_INDEX as i32, name: c"regexp_function".as_ptr() },
    Struct { index: ContextField::REGEXP_LAST_MATCH_INFO_INDEX as i32, name: c"regexp_last_match_info".as_ptr() },
    Struct { index: ContextField::REGEXP_MATCH_ALL_FUNCTION_INDEX as i32, name: c"regexp_match_all_function".as_ptr() },
    Struct { index: ContextField::REGEXP_MATCH_FUNCTION_INDEX as i32, name: c"regexp_match_function".as_ptr() },
    Struct { index: ContextField::REGEXP_PROTOTYPE_INDEX as i32, name: c"regexp_prototype".as_ptr() },
    Struct { index: ContextField::REGEXP_PROTOTYPE_MAP_INDEX as i32, name: c"regexp_prototype_map".as_ptr() },
    Struct { index: ContextField::REGEXP_REPLACE_FUNCTION_INDEX as i32, name: c"regexp_replace_function".as_ptr() },
    Struct { index: ContextField::REGEXP_RESULT_MAP_INDEX as i32, name: c"regexp_result_map".as_ptr() },
    Struct {
        index: ContextField::REGEXP_RESULT_WITH_INDICES_MAP_INDEX as i32,
        name: c"regexp_result_with_indices_map".as_ptr(),
    },
    Struct { index: ContextField::REGEXP_RESULT_INDICES_MAP_INDEX as i32, name: c"regexp_result_indices_map".as_ptr() },
    Struct { index: ContextField::REGEXP_SEARCH_FUNCTION_INDEX as i32, name: c"regexp_search_function".as_ptr() },
    Struct { index: ContextField::REGEXP_SPLIT_FUNCTION_INDEX as i32, name: c"regexp_split_function".as_ptr() },
    Struct {
        index: ContextField::INITIAL_REGEXP_STRING_ITERATOR_PROTOTYPE_MAP_INDEX as i32,
        name: c"initial_regexp_string_iterator_prototype_map".as_ptr(),
    },
    Struct { index: ContextField::SCRIPT_CONTEXT_TABLE_INDEX as i32, name: c"script_context_table".as_ptr() },
    Struct { index: ContextField::SCRIPT_EXECUTION_CALLBACK_INDEX as i32, name: c"script_execution_callback".as_ptr() },
    Struct {
        index: ContextField::TEMPORAL_GET_EPOCH_NANOSECONDS_CALLBACK_INDEX as i32,
        name: c"temporal_get_epoch_nanoseconds_callback".as_ptr(),
    },
    Struct { index: ContextField::SECURITY_TOKEN_INDEX as i32, name: c"security_token".as_ptr() },
    Struct { index: ContextField::SERIALIZED_OBJECTS as i32, name: c"serialized_objects".as_ptr() },
    Struct { index: ContextField::SET_VALUE_ITERATOR_MAP_INDEX as i32, name: c"set_value_iterator_map".as_ptr() },
    Struct {
        index: ContextField::SET_KEY_VALUE_ITERATOR_MAP_INDEX as i32,
        name: c"set_key_value_iterator_map".as_ptr(),
    },
    Struct { index: ContextField::SHARED_ARRAY_BUFFER_FUN_INDEX as i32, name: c"shared_array_buffer_fun".as_ptr() },
    Struct { index: ContextField::SLOPPY_ARGUMENTS_MAP_INDEX as i32, name: c"sloppy_arguments_map".as_ptr() },
    Struct {
        index: ContextField::SLOW_ALIASED_ARGUMENTS_MAP_INDEX as i32,
        name: c"slow_aliased_arguments_map".as_ptr(),
    },
    Struct { index: ContextField::STRICT_ARGUMENTS_MAP_INDEX as i32, name: c"strict_arguments_map".as_ptr() },
    Struct {
        index: ContextField::SLOW_OBJECT_WITH_NULL_PROTOTYPE_MAP as i32,
        name: c"slow_object_with_null_prototype_map".as_ptr(),
    },
    Struct {
        index: ContextField::SLOW_OBJECT_WITH_OBJECT_PROTOTYPE_MAP as i32,
        name: c"slow_object_with_object_prototype_map".as_ptr(),
    },
    Struct {
        index: ContextField::SLOW_TEMPLATE_INSTANTIATIONS_CACHE_INDEX as i32,
        name: c"slow_template_instantiations_cache".as_ptr(),
    },
    Struct { index: ContextField::ATOMICS_WAITASYNC_PROMISES as i32, name: c"atomics_waitasync_promises".as_ptr() },
    Struct { index: ContextField::SET_UINT8_ARRAY_RESULT_MAP as i32, name: c"set_unit8_array_result_map".as_ptr() },
    Struct { index: ContextField::WASM_DEBUG_MAPS as i32, name: c"wasm_debug_maps".as_ptr() },
    Struct {
        index: ContextField::INITIAL_ARRAY_PROTOTYPE_VALIDITY_CELL_INDEX as i32,
        name: c"initial_array_prototype_validity_cell".as_ptr(),
    },
    Struct { index: ContextField::FUNCTION_MAP_INDEX as i32, name: c"function_map".as_ptr() },
    Struct { index: ContextField::FUNCTION_WITH_NAME_MAP_INDEX as i32, name: c"function_with_name_map".as_ptr() },
    Struct {
        index: ContextField::FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX as i32,
        name: c"function_without_prototype_map".as_ptr(),
    },
    Struct { index: ContextField::METHOD_WITH_NAME_MAP_INDEX as i32, name: c"method_with_name_map".as_ptr() },
    Struct {
        index: ContextField::FUNCTION_WITH_READONLY_PROTOTYPE_MAP_INDEX as i32,
        name: c"function_with_readonly_prototype_map".as_ptr(),
    },
    Struct { index: ContextField::ASYNC_FUNCTION_MAP_INDEX as i32, name: c"async_function_map".as_ptr() },
    Struct {
        index: ContextField::ASYNC_FUNCTION_WITH_NAME_MAP_INDEX as i32,
        name: c"async_function_with_name_map".as_ptr(),
    },
    Struct { index: ContextField::GENERATOR_FUNCTION_MAP_INDEX as i32, name: c"generator_function_map".as_ptr() },
    Struct {
        index: ContextField::GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX as i32,
        name: c"generator_function_with_name_map".as_ptr(),
    },
    Struct {
        index: ContextField::ASYNC_GENERATOR_FUNCTION_MAP_INDEX as i32,
        name: c"async_generator_function_map".as_ptr(),
    },
    Struct {
        index: ContextField::ASYNC_GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX as i32,
        name: c"async_generator_function_with_name_map".as_ptr(),
    },
    Struct { index: ContextField::CLASS_FUNCTION_MAP_INDEX as i32, name: c"class_function_map".as_ptr() },
    Struct { index: ContextField::STRING_FUNCTION_INDEX as i32, name: c"string_function".as_ptr() },
    Struct {
        index: ContextField::STRING_FUNCTION_PROTOTYPE_MAP_INDEX as i32,
        name: c"string_function_prototype_map".as_ptr(),
    },
    Struct { index: ContextField::SYMBOL_FUNCTION_INDEX as i32, name: c"symbol_function".as_ptr() },
    Struct { index: ContextField::IS_WASM_JS_INSTALLED_INDEX as i32, name: c"is_wasm_js_installed".as_ptr() },
    Struct { index: ContextField::IS_WASM_JSPI_INSTALLED_INDEX as i32, name: c"is_wasm_jspi_installed".as_ptr() },
    Struct { index: ContextField::WASM_WEBASSEMBLY_OBJECT_INDEX as i32, name: c"wasm_webassembly_object".as_ptr() },
    Struct {
        index: ContextField::WASM_EXPORTED_FUNCTION_MAP_INDEX as i32,
        name: c"wasm_exported_function_map".as_ptr(),
    },
    Struct { index: ContextField::WASM_TAG_CONSTRUCTOR_INDEX as i32, name: c"wasm_tag_constructor".as_ptr() },
    Struct {
        index: ContextField::WASM_EXCEPTION_CONSTRUCTOR_INDEX as i32,
        name: c"wasm_exception_constructor".as_ptr(),
    },
    Struct { index: ContextField::WASM_GLOBAL_CONSTRUCTOR_INDEX as i32, name: c"wasm_global_constructor".as_ptr() },
    Struct { index: ContextField::WASM_INSTANCE_CONSTRUCTOR_INDEX as i32, name: c"wasm_instance_constructor".as_ptr() },
    Struct { index: ContextField::WASM_JS_TAG_INDEX as i32, name: c"wasm_js_tag".as_ptr() },
    Struct { index: ContextField::WASM_MEMORY_CONSTRUCTOR_INDEX as i32, name: c"wasm_memory_constructor".as_ptr() },
    Struct { index: ContextField::WASM_MODULE_CONSTRUCTOR_INDEX as i32, name: c"wasm_module_constructor".as_ptr() },
    Struct { index: ContextField::WASM_TABLE_CONSTRUCTOR_INDEX as i32, name: c"wasm_table_constructor".as_ptr() },
    Struct {
        index: ContextField::WASM_SUSPENDING_CONSTRUCTOR_INDEX as i32,
        name: c"wasm_suspending_constructor".as_ptr(),
    },
    Struct {
        index: ContextField::WASM_SUSPENDER_CONSTRUCTOR_INDEX as i32,
        name: c"wasm_suspender_constructor".as_ptr(),
    },
    Struct { index: ContextField::WASM_SUSPENDING_MAP as i32, name: c"wasm_suspending_map".as_ptr() },
    Struct { index: ContextField::WASM_SUSPENDING_PROTOTYPE as i32, name: c"wasm_suspending_prototype".as_ptr() },
    Struct {
        index: ContextField::WASM_MEMORY_MAP_DESCRIPTOR_TEMPLATE_INDEX as i32,
        name: c"wasm_memory_map_descriptor_template".as_ptr(),
    },
    Struct {
        index: ContextField::WASM_MEMORY_MAP_DESCRIPTOR_CONSTRUCTOR_INDEX as i32,
        name: c"wasm_memory_map_descriptor_constructor".as_ptr(),
    },
    Struct { index: ContextField::TEMPLATE_WEAKMAP_INDEX as i32, name: c"template_weakmap".as_ptr() },
    Struct { index: ContextField::TYPED_ARRAY_FUN_INDEX as i32, name: c"typed_array_function".as_ptr() },
    Struct { index: ContextField::TYPED_ARRAY_PROTOTYPE_INDEX as i32, name: c"typed_array_prototype".as_ptr() },
    Struct { index: ContextField::ARRAY_ENTRIES_ITERATOR_INDEX as i32, name: c"array_entries_iterator".as_ptr() },
    Struct { index: ContextField::ARRAY_FOR_EACH_ITERATOR_INDEX as i32, name: c"array_for_each_iterator".as_ptr() },
    Struct { index: ContextField::ARRAY_KEYS_ITERATOR_INDEX as i32, name: c"array_keys_iterator".as_ptr() },
    Struct { index: ContextField::ARRAY_VALUES_ITERATOR_INDEX as i32, name: c"array_values_iterator".as_ptr() },
    Struct { index: ContextField::ERROR_FUNCTION_INDEX as i32, name: c"error_function".as_ptr() },
    Struct { index: ContextField::ERROR_TO_STRING as i32, name: c"error_to_string".as_ptr() },
    Struct { index: ContextField::EVAL_ERROR_FUNCTION_INDEX as i32, name: c"eval_error_function".as_ptr() },
    Struct { index: ContextField::AGGREGATE_ERROR_FUNCTION_INDEX as i32, name: c"aggregate_error_function".as_ptr() },
    Struct { index: ContextField::GLOBAL_EVAL_FUN_INDEX as i32, name: c"global_eval_fun".as_ptr() },
    Struct { index: ContextField::GLOBAL_PARSE_FLOAT_FUN_INDEX as i32, name: c"global_parse_float_fun".as_ptr() },
    Struct { index: ContextField::GLOBAL_PARSE_INT_FUN_INDEX as i32, name: c"global_parse_int_fun".as_ptr() },
    Struct { index: ContextField::GLOBAL_PROXY_FUNCTION_INDEX as i32, name: c"global_proxy_function".as_ptr() },
    Struct { index: ContextField::MAP_DELETE_INDEX as i32, name: c"map_delete".as_ptr() },
    Struct { index: ContextField::MAP_GET_INDEX as i32, name: c"map_get".as_ptr() },
    Struct { index: ContextField::MAP_HAS_INDEX as i32, name: c"map_has".as_ptr() },
    Struct { index: ContextField::MAP_SET_INDEX as i32, name: c"map_set".as_ptr() },
    Struct { index: ContextField::FUNCTION_HAS_INSTANCE_INDEX as i32, name: c"function_has_instance".as_ptr() },
    Struct { index: ContextField::FUNCTION_TO_STRING_INDEX as i32, name: c"function_to_string".as_ptr() },
    Struct { index: ContextField::OBJECT_TO_STRING as i32, name: c"object_to_string".as_ptr() },
    Struct { index: ContextField::OBJECT_VALUE_OF_FUNCTION_INDEX as i32, name: c"object_value_of_function".as_ptr() },
    Struct { index: ContextField::PROMISE_ALL_INDEX as i32, name: c"promise_all".as_ptr() },
    Struct { index: ContextField::PROMISE_ALL_SETTLED_INDEX as i32, name: c"promise_all_settled".as_ptr() },
    Struct { index: ContextField::PROMISE_ANY_INDEX as i32, name: c"promise_any".as_ptr() },
    Struct { index: ContextField::PROMISE_FUNCTION_INDEX as i32, name: c"promise_function".as_ptr() },
    Struct { index: ContextField::RANGE_ERROR_FUNCTION_INDEX as i32, name: c"range_error_function".as_ptr() },
    Struct { index: ContextField::REFERENCE_ERROR_FUNCTION_INDEX as i32, name: c"reference_error_function".as_ptr() },
    Struct { index: ContextField::SET_ADD_INDEX as i32, name: c"set_add".as_ptr() },
    Struct { index: ContextField::SET_DELETE_INDEX as i32, name: c"set_delete".as_ptr() },
    Struct { index: ContextField::SET_HAS_INDEX as i32, name: c"set_has".as_ptr() },
    Struct {
        index: ContextField::SHADOW_REALM_IMPORT_VALUE_REJECTED_INDEX as i32,
        name: c"shadow_realm_import_value_rejected".as_ptr(),
    },
    Struct { index: ContextField::SUPPRESSED_ERROR_FUNCTION_INDEX as i32, name: c"suppressed_error_function".as_ptr() },
    Struct { index: ContextField::SYNTAX_ERROR_FUNCTION_INDEX as i32, name: c"syntax_error_function".as_ptr() },
    Struct { index: ContextField::TYPE_ERROR_FUNCTION_INDEX as i32, name: c"type_error_function".as_ptr() },
    Struct { index: ContextField::URI_ERROR_FUNCTION_INDEX as i32, name: c"uri_error_function".as_ptr() },
    Struct {
        index: ContextField::WASM_COMPILE_ERROR_FUNCTION_INDEX as i32,
        name: c"wasm_compile_error_function".as_ptr(),
    },
    Struct { index: ContextField::WASM_LINK_ERROR_FUNCTION_INDEX as i32, name: c"wasm_link_error_function".as_ptr() },
    Struct {
        index: ContextField::WASM_SUSPEND_ERROR_FUNCTION_INDEX as i32,
        name: c"wasm_suspend_error_function".as_ptr(),
    },
    Struct {
        index: ContextField::WASM_RUNTIME_ERROR_FUNCTION_INDEX as i32,
        name: c"wasm_runtime_error_function".as_ptr(),
    },
    Struct { index: ContextField::WEAKMAP_SET_INDEX as i32, name: c"weakmap_set".as_ptr() },
    Struct { index: ContextField::WEAKMAP_GET_INDEX as i32, name: c"weakmap_get".as_ptr() },
    Struct { index: ContextField::WEAKMAP_DELETE_INDEX as i32, name: c"weakmap_delete".as_ptr() },
    Struct { index: ContextField::WEAKSET_ADD_INDEX as i32, name: c"weakset_add".as_ptr() },
    Struct { index: ContextField::WRAPPED_FUNCTION_MAP_INDEX as i32, name: c"wrapped_function_map".as_ptr() },
    Struct { index: ContextField::RETAINED_MAPS as i32, name: c"retained_maps".as_ptr() },
    Struct {
        index: ContextField::JS_TEMPORAL_DURATION_FUNCTION_INDEX as i32,
        name: c"temporal_duration_function".as_ptr(),
    },
    Struct {
        index: ContextField::JS_TEMPORAL_INSTANT_FUNCTION_INDEX as i32,
        name: c"temporal_instant_function".as_ptr(),
    },
    Struct {
        index: ContextField::JS_TEMPORAL_PLAIN_DATE_FUNCTION_INDEX as i32,
        name: c"temporal_plain_date_function".as_ptr(),
    },
    Struct {
        index: ContextField::JS_TEMPORAL_PLAIN_DATE_TIME_FUNCTION_INDEX as i32,
        name: c"temporal_plain_date_time_function".as_ptr(),
    },
    Struct {
        index: ContextField::JS_TEMPORAL_PLAIN_MONTH_DAY_FUNCTION_INDEX as i32,
        name: c"temporal_plain_month_day_function".as_ptr(),
    },
    Struct {
        index: ContextField::JS_TEMPORAL_PLAIN_TIME_FUNCTION_INDEX as i32,
        name: c"temporal_plain_time_function".as_ptr(),
    },
    Struct {
        index: ContextField::JS_TEMPORAL_PLAIN_YEAR_MONTH_FUNCTION_INDEX as i32,
        name: c"temporal_plain_year_month_function".as_ptr(),
    },
    Struct {
        index: ContextField::JS_TEMPORAL_TIME_ZONE_FUNCTION_INDEX as i32,
        name: c"temporal_time_zone_function".as_ptr(),
    },
    Struct {
        index: ContextField::JS_TEMPORAL_ZONED_DATE_TIME_FUNCTION_INDEX as i32,
        name: c"temporal_zoned_date_time_function".as_ptr(),
    },
    Struct { index: ContextField::TEMPORAL_OBJECT_INDEX as i32, name: c"temporal_object".as_ptr() },
]);

impl V8HeapExplorer {
    pub unsafe fn extract_context_references(this: *mut Self, entry: *mut HeapEntry, context: Tagged<Context>) {
        let no_gc = DisallowGarbageCollection::new();
        if !is_native_context_heap_object(context.base) {
            let scope_info = Context::scope_info(context.arrow());
            // Add context allocated locals.
            let range = ScopeInfo::iterate_local_names_tagged(scope_info, no_gc);
            let mut begin = LocalNamesRange::<Tagged<ScopeInfo>>::begin(&raw const range);
            let end = LocalNamesRange::<Tagged<ScopeInfo>>::end(&raw const range);
            while scope_info::ne::<Tagged<ScopeInfo>>(begin, end) {
                let it = LocalNamesRangeIterator::<Tagged<ScopeInfo>>::deref(&raw const begin);
                let idx =
                    ScopeInfo::context_header_length(scope_info.arrow())
                        .wrapping_add(LocalNamesRangeIterator::<Tagged<ScopeInfo>>::index(it));
                Self::set_context_reference(
                    this,
                    entry,
                    LocalNamesRangeIterator::<Tagged<ScopeInfo>>::name(it),
                    Context::get(context.arrow(), idx, RELAXED_LOAD),
                    Context::offset_of_element_at(idx),
                );
                LocalNamesRangeIterator::<Tagged<ScopeInfo>>::inc(&raw mut begin);
            }
            if ScopeInfo::has_context_allocated_function_name(scope_info.arrow()) {
                let name =
                    cast::<TaggedUnion<Union<Smi, String>, TaggedObject>, Tagged<String>, String, Union<Smi, String>>(
                        ScopeInfo::function_name(scope_info.arrow()),
                    );
                let idx = ScopeInfo::function_context_slot_index_with_name(scope_info.arrow(), name);
                if idx >= 0 {
                    Self::set_context_reference(
                        this,
                        entry,
                        name,
                        Context::get(context.arrow(), idx, RELAXED_LOAD),
                        Context::offset_of_element_at(idx),
                    );
                }
            }
        }
        Self::set_internal_reference(
            this,
            entry,
            c"scope_info".as_ptr(),
            Context::get(context.arrow(), ContextField::SCOPE_INFO_INDEX as i32, RELAXED_LOAD),
            Context::offset_of_element_at(ContextField::SCOPE_INFO_INDEX as i32),
        );
        Self::set_internal_reference(
            this,
            entry,
            c"previous".as_ptr(),
            Context::get(context.arrow(), ContextField::PREVIOUS_INDEX as i32, RELAXED_LOAD),
            Context::offset_of_element_at(ContextField::PREVIOUS_INDEX as i32),
        );
        if is_native_context_heap_object(context.base) {
            Self::tag_object(
                this,
                Context::normalized_map_cache(context.arrow()),
                c"(context norm. map cache)".as_ptr(),
                optional::<HeapEntryType>::new_heap_entry_type(),
                false,
            );
            Self::tag_object(
                this,
                TaggedObject::from_tagged_impl(Context::embedder_data(context.arrow()).base),
                c"(context data)".as_ptr(),
                optional::<HeapEntryType>::new_heap_entry_type(),
                false,
            );
            Self::set_internal_reference(
                this,
                entry,
                c"global_object".as_ptr(),
                Context::get(context.arrow(), ContextField::EXTENSION_INDEX as i32, RELAXED_LOAD),
                Context::offset_of_element_at(ContextField::EXTENSION_INDEX as i32),
            );
            let mut i: usize = 0;
            while i < rt::len(NATIVE_CONTEXT_NAMES.p()) {
                let index = (*(NATIVE_CONTEXT_NAMES.p() as *const Struct).add(i)).index;
                let name = (*(NATIVE_CONTEXT_NAMES.p() as *const Struct).add(i)).name;
                Self::set_internal_reference(
                    this,
                    entry,
                    name,
                    Context::get(context.arrow(), index, RELAXED_LOAD),
                    Context::offset_of_element_at(index),
                );
                i += 1;
            }
            const { assert!(ContextField::NEXT_CONTEXT_LINK as i32 == ContextField::FIRST_WEAK_SLOT as i32) };
            const { assert!(ContextField::FIRST_WEAK_SLOT as i32 + 1 == ContextField::NATIVE_CONTEXT_SLOTS as i32) };
        } else if Context::has_extension(context.arrow()) {
            Self::set_internal_reference(
                this,
                entry,
                c"extension".as_ptr(),
                Context::get(context.arrow(), ContextField::EXTENSION_INDEX as i32, RELAXED_LOAD),
                Context::offset_of_element_at(ContextField::EXTENSION_INDEX as i32),
            );
        }
    }

    pub unsafe fn extract_map_references(this: *mut Self, entry: *mut HeapEntry, map: Tagged<Map>) {
        let maybe_raw_transitions_or_prototype_info = TaggedUnion::<
            MaybeObject,
            TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
        >::from_tagged_union_3::<UnionTransitionArray>(
            Map::raw_transitions(map.arrow())
        );
        let mut raw_transitions_or_prototype_info = TaggedHeapObject::new();
        if maybe_raw_transitions_or_prototype_info
            .base
            .get_heap_object_if_weak_weak(&raw mut raw_transitions_or_prototype_info)
        {
            Self::set_weak_reference_str(
                this,
                entry,
                c"transition".as_ptr(),
                TaggedObject::from_tagged_impl(raw_transitions_or_prototype_info.base),
                offset_of!(Map, transitions_or_prototype_info) as i32,
                ReferenceVerification::Verify,
            );
        } else if maybe_raw_transitions_or_prototype_info.base.get_heap_object_if_strong::<{
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK
        }>(&raw mut raw_transitions_or_prototype_info)
        {
            if heap_object::is_transition_array(raw_transitions_or_prototype_info) {
                let transitions = cast::<TaggedHeapObject, Tagged<TransitionArray>, TransitionArray, HeapObject>(
                    raw_transitions_or_prototype_info,
                );
                if Map::can_transition(map.arrow()) && TransitionArray::has_prototype_transitions(transitions.arrow()) {
                    Self::tag_object(
                        this,
                        TaggedObject::from_tagged_impl(
                            TransitionArray::get_prototype_transitions(transitions.arrow()).base.base,
                        ),
                        c"(prototype transitions)".as_ptr(),
                        optional::<HeapEntryType>::new_heap_entry_type(),
                        false,
                    );
                }
                Self::tag_object(
                    this,
                    TaggedObject::from_tagged_impl(transitions.base.base),
                    c"(transition array)".as_ptr(),
                    optional::<HeapEntryType>::new_heap_entry_type(),
                    false,
                );
                Self::set_internal_reference(
                    this,
                    entry,
                    c"transitions".as_ptr(),
                    TaggedObject::from_tagged_impl(transitions.base.base),
                    offset_of!(Map, transitions_or_prototype_info) as i32,
                );
            } else if is_fixed_array_heap_object(raw_transitions_or_prototype_info) {
                Self::tag_object(
                    this,
                    TaggedObject::from_tagged_impl(raw_transitions_or_prototype_info.base),
                    c"(transition)".as_ptr(),
                    optional::<HeapEntryType>::new_heap_entry_type(),
                    false,
                );
                Self::set_internal_reference(
                    this,
                    entry,
                    c"transition".as_ptr(),
                    TaggedObject::from_tagged_impl(raw_transitions_or_prototype_info.base),
                    offset_of!(Map, transitions_or_prototype_info) as i32,
                );
            } else if Map::is_prototype_map(map.arrow()) {
                Self::tag_object(
                    this,
                    TaggedObject::from_tagged_impl(raw_transitions_or_prototype_info.base),
                    c"prototype_info".as_ptr(),
                    optional::<HeapEntryType>::new_heap_entry_type(),
                    false,
                );
                Self::set_internal_reference(
                    this,
                    entry,
                    c"prototype_info".as_ptr(),
                    TaggedObject::from_tagged_impl(raw_transitions_or_prototype_info.base),
                    offset_of!(Map, transitions_or_prototype_info) as i32,
                );
            }
        }
        if is_js_object_map(map) {
            let descriptors = Map::instance_descriptors(map.arrow());
            Self::tag_object(
                this,
                TaggedObject::from_tagged_impl(descriptors.base.base),
                c"(map descriptors)".as_ptr(),
                optional::<HeapEntryType>::new_heap_entry_type(),
                false,
            );
            Self::set_internal_reference(
                this,
                entry,
                c"descriptors".as_ptr(),
                TaggedObject::from_tagged_impl(descriptors.base.base),
                offset_of!(Map, instance_descriptors) as i32,
            );
        }
        Self::set_internal_reference(
            this,
            entry,
            c"prototype".as_ptr(),
            TaggedObject::from_tagged_impl(Map::prototype(map.arrow()).base.base),
            offset_of!(Map, prototype) as i32,
        );
        if is_context_map(map) || is_meta_map(map) {
            let native_context = Map::native_context_or_null(map.arrow());
            Self::tag_object(
                this,
                native_context,
                c"(native context)".as_ptr(),
                optional::<HeapEntryType>::new_heap_entry_type(),
                false,
            );
            Self::set_internal_reference(
                this,
                entry,
                c"native_context".as_ptr(),
                native_context,
                offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32,
            );
        } else {
            let constructor_or_back_pointer = Map::constructor_or_back_pointer(map.arrow());
            if heap_object::is_map(constructor_or_back_pointer) {
                Self::tag_object(
                    this,
                    constructor_or_back_pointer,
                    c"(back pointer)".as_ptr(),
                    optional::<HeapEntryType>::new_heap_entry_type(),
                    false,
                );
                Self::set_internal_reference(
                    this,
                    entry,
                    c"back_pointer".as_ptr(),
                    constructor_or_back_pointer,
                    offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32,
                );
            } else if is_function_template_info(constructor_or_back_pointer) {
                Self::tag_object(
                    this,
                    constructor_or_back_pointer,
                    c"(constructor function data)".as_ptr(),
                    optional::<HeapEntryType>::new_heap_entry_type(),
                    false,
                );
                Self::set_internal_reference(
                    this,
                    entry,
                    c"constructor_function_data".as_ptr(),
                    constructor_or_back_pointer,
                    offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32,
                );
            } else if is_wasm_type_info(constructor_or_back_pointer) {
                Self::tag_object(
                    this,
                    constructor_or_back_pointer,
                    c"(wasm type info)".as_ptr(),
                    optional::<HeapEntryType>::new_heap_entry_type(),
                    false,
                );
                Self::set_internal_reference(
                    this,
                    entry,
                    c"wasm_type_info".as_ptr(),
                    constructor_or_back_pointer,
                    offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32,
                );
            } else {
                Self::set_internal_reference(
                    this,
                    entry,
                    c"constructor".as_ptr(),
                    constructor_or_back_pointer,
                    offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32,
                );
            }
        }
        Self::tag_object(
            this,
            TaggedObject::from_tagged_impl(Map::dependent_code(map.arrow()).base.base),
            c"(dependent code)".as_ptr(),
            optional::<HeapEntryType>::new_heap_entry_type(),
            false,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"dependent_code".as_ptr(),
            TaggedObject::from_tagged_impl(Map::dependent_code(map.arrow()).base.base),
            offset_of!(Map, dependent_code) as i32,
        );
        // Wasm object maps overload the dependent_code field to store the
        // immediate supertype map. Emit without field offset to avoid
        // double-marking the slot.
        if is_any_wasm_object_map(map) && Map::has_immediate_supertype_map(map.arrow()) {
            Self::tag_object(
                this,
                TaggedObject::from_tagged_impl(Map::immediate_supertype_map(map.arrow()).base.base),
                c"(immediate supertype map)".as_ptr(),
                optional::<HeapEntryType>::new_heap_entry_type(),
                false,
            );
            Self::set_internal_reference(
                this,
                entry,
                c"immediate_supertype_map".as_ptr(),
                TaggedObject::from_tagged_impl(Map::immediate_supertype_map(map.arrow()).base.base),
                -1,
            );
        }
        Self::tag_object(
            this,
            Map::prototype_validity_cell(map.arrow(), RELAXED_LOAD).base,
            c"(prototype validity cell)".as_ptr(),
            optional::<HeapEntryType>::from_v(HeapEntryType::ObjectShape),
            false,
        );
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"instance_type".as_ptr(),
            Map::instance_type(map.arrow()) as i32,
        );
        {
            rt::temp!(t, string);
            Self::add_string_edge(
                this,
                entry,
                HeapGraphEdgeType::Internal,
                c"instance_type_name".as_ptr(),
                string::c_str({
                    objects::to_string(t.p(), Map::instance_type(map.arrow()));
                    t.live()
                }),
            );
        }
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"instance_size".as_ptr(),
            Map::instance_size(map.arrow()),
        );
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"visitor_id".as_ptr(),
            Map::visitor_id(map.arrow()) as i32,
        );
        Self::add_string_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"visitor_name".as_ptr(),
            map::to_string(Map::visitor_id(map.arrow())),
        );
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"elements_kind".as_ptr(),
            Map::elements_kind(map.arrow()) as i32,
        );
        Self::add_string_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"elements_kind_name".as_ptr(),
            elements_kind_to_string(Map::elements_kind(map.arrow())),
        );
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"enum_length".as_ptr(),
            Map::enum_length(map.arrow()),
        );
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"number_of_own_descriptors".as_ptr(),
            Map::number_of_own_descriptors(map.arrow()),
        );
    }

    pub unsafe fn extract_shared_function_info_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        shared: Tagged<SharedFunctionInfo>,
    ) {
        Self::tag_object(
            this,
            TaggedObject::from_tagged_impl(shared.base.base),
            c"(shared function info)".as_ptr(),
            optional::<HeapEntryType>::new_heap_entry_type(),
            false,
        );
        // Wasm functions store their wrapper Code on the JSFunction's
        // JSDispatchTable entry rather than on the SharedFunctionInfo, so
        // SharedFunctionInfo::get_code is not applicable to WasmFunctionData.
        // V8_ENABLE_WEBASSEMBLY
        if !SharedFunctionInfo::has_wasm_function_data(
            shared.arrow(),
            IsolateForSandbox::new::<Isolate>(Self::isolate(this)),
        ) {
            rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, name = SharedFunctionInfo::debug_name_c_str(shared.arrow()));
            let code = SharedFunctionInfo::get_code(shared.arrow(), Self::isolate(this));
            Self::tag_object(
                this,
                TaggedObject::from_tagged_impl(code.base.base),
                if *name.index(0) != 0 {
                    StringsStorage::get_formatted((*this).names, c"(code for %s)".as_ptr(), rt::va!(name.get()))
                } else {
                    StringsStorage::get_formatted(
                        (*this).names,
                        c"(%s code)".as_ptr(),
                        rt::va!(code_kind_to_string(Code::kind(code.arrow()))),
                    )
                },
                optional::<HeapEntryType>::new_heap_entry_type(),
                false,
            );
            if Code::has_instruction_stream(code.arrow()) {
                Self::tag_object(
                    this,
                    TaggedObject::from_tagged_impl(Code::instruction_stream(code.arrow()).base.base),
                    if *name.index(0) != 0 {
                        StringsStorage::get_formatted(
                            (*this).names,
                            c"(instruction stream for %s)".as_ptr(),
                            rt::va!(name.get()),
                        )
                    } else {
                        StringsStorage::get_formatted(
                            (*this).names,
                            c"(%s instruction stream)".as_ptr(),
                            rt::va!(code_kind_to_string(Code::kind(code.arrow()))),
                        )
                    },
                    optional::<HeapEntryType>::new_heap_entry_type(),
                    false,
                );
            }
        }
        let name_or_scope_info = SharedFunctionInfo::name_or_scope_info(shared.arrow(), ACQUIRE_LOAD).base;
        if heap_object::is_scope_info(name_or_scope_info) {
            Self::tag_object(
                this,
                name_or_scope_info,
                c"(function scope info)".as_ptr(),
                optional::<HeapEntryType>::new_heap_entry_type(),
                false,
            );
        }
        Self::set_internal_reference(
            this,
            entry,
            c"name_or_scope_info".as_ptr(),
            name_or_scope_info,
            offset_of!(SharedFunctionInfo, name_or_scope_info) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"script".as_ptr(),
            TaggedObject::from_tagged_impl(
                SharedFunctionInfo::script_with_acquire_load_tag(shared.arrow(), ACQUIRE_LOAD).base,
            ),
            offset_of!(SharedFunctionInfo, script) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"trusted_function_data".as_ptr(),
            SharedFunctionInfo::get_trusted_data(
                shared.arrow(),
                IsolateForSandbox::new::<Isolate>(Self::isolate(this)),
            )
            .base,
            offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"untrusted_function_data".as_ptr(),
            SharedFunctionInfo::get_untrusted_data(shared.arrow()),
            offset_of!(SharedFunctionInfo, untrusted_function_data) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"raw_outer_scope_info_or_feedback_metadata".as_ptr(),
            TaggedObject::from_tagged_impl(
                SharedFunctionInfo::raw_outer_scope_info_or_feedback_metadata(shared.arrow()).base.base,
            ),
            offset_of!(SharedFunctionInfo, outer_scope_info_or_feedback_metadata) as i32,
        );
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"start_position".as_ptr(),
            SharedFunctionInfo::start_position(shared.arrow()),
        );
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"end_position".as_ptr(),
            SharedFunctionInfo::end_position(shared.arrow()),
        );
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"function_literal_id".as_ptr(),
            SharedFunctionInfo::function_literal_id(shared.arrow(), RELAXED_LOAD),
        );
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"scope_id".as_ptr(),
            SharedFunctionInfo::unique_id_in_script(shared.arrow()),
        );
        if SharedFunctionInfo::has_builtin_id(shared.arrow()) {
            Self::add_int_edge(
                this,
                entry,
                HeapGraphEdgeType::Internal,
                c"builtin_id".as_ptr(),
                SharedFunctionInfo::builtin_id(shared.arrow()),
            );
            Self::add_string_edge(
                this,
                entry,
                HeapGraphEdgeType::Internal,
                c"builtin_name".as_ptr(),
                Builtins::name(SharedFunctionInfo::builtin_id(shared.arrow())),
            );
        }
    }

    pub unsafe fn parse_script_scopes(this: *mut Self, entry: *mut HeapEntry, script: Tagged<Script>) {
        if matches!(Script::type_(script.arrow()), ScriptType::Wasm) {
            return;
        }
        if !is_string_heap_object(Script::source(script.arrow()).base) {
            return;
        }
        let source_str = cast::<TaggedUnion<Union<String, Undefined>>, Tagged<String>, String, Union<String, Undefined>>(
            Script::source(script.arrow()),
        );
        if String::length(source_str.arrow()) == 0 {
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let script_handle = DirectHandle::<Script>::with_object(script, Self::isolate(this));
        let mut flags = UnoptimizedCompileFlags::for_script_compile(Self::isolate(this), script_handle.deref());
        UnoptimizedCompileFlags::set_allow_lazy_parsing(&raw mut flags, false);
        UnoptimizedCompileFlags::set_is_eager(&raw mut flags, true);
        UnoptimizedCompileFlags::set_is_reparse(&raw mut flags, true);
        UnoptimizedCompileFlags::set_allow_heap_allocation(&raw mut flags, false);
        rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
        rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(Self::isolate(this)));
        rt::object!(info = ParseInfo::construct(Self::isolate(this), flags, &raw mut compile_state, reusable_state));
        if parse_program(info, script_handle, Self::isolate(this), ReportStatisticsMode::new(false)) {
            if !ParseInfo::literal(info).is_null() && !FunctionLiteral::scope(ParseInfo::literal(info)).is_null() {
                collect_scope_tree(
                    FunctionLiteral::scope(ParseInfo::literal(info)) as *mut Scope,
                    0,
                    entry,
                    (*this).names,
                    (*this).snapshot,
                );
            }
        }
    }

    pub unsafe fn extract_script_references(this: *mut Self, entry: *mut HeapEntry, script: Tagged<Script>) {
        // Parse the script and add its scopes to the heap snapshot.
        Self::parse_script_scopes(this, entry, script);
        Self::add_int_edge(this, entry, HeapGraphEdgeType::Internal, c"id".as_ptr(), Script::id(script.arrow()));
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"line_offset".as_ptr(),
            Script::line_offset(script.arrow()),
        );
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"column_offset".as_ptr(),
            Script::column_offset(script.arrow()),
        );
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"script_type".as_ptr(),
            Script::type_(script.arrow()) as i32,
        );
        Self::add_string_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"script_type_name".as_ptr(),
            script::to_string(Script::type_(script.arrow())),
        );
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"compilation_kind".as_ptr(),
            Script::compilation_kind(script.arrow()) as i32,
        );
        Self::add_string_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"compilation_kind_name".as_ptr(),
            to_string_compilation_kind(Script::compilation_kind(script.arrow())),
        );
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"compilation_state".as_ptr(),
            Script::compilation_state(script.arrow()) as i32,
        );
        Self::add_string_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"compilation_state_name".as_ptr(),
            to_string_compilation_state(Script::compilation_state(script.arrow())),
        );
        Self::add_bool_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"is_repl_mode".as_ptr(),
            Script::is_repl_mode(script.arrow()),
        );
        Self::add_bool_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"break_on_entry".as_ptr(),
            Script::break_on_entry(script.arrow()),
        );
        Self::add_bool_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"produce_compile_hints".as_ptr(),
            Script::produce_compile_hints(script.arrow()),
        );
        Self::add_bool_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"deserialized".as_ptr(),
            Script::deserialized(script.arrow()),
        );
        let origin_options = Script::origin_options(script.arrow());
        Self::add_bool_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"origin_is_shared_cross_origin".as_ptr(),
            origin_options.is_shared_cross_origin(),
        );
        Self::add_bool_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"origin_is_opaque".as_ptr(),
            origin_options.is_opaque(),
        );
        Self::add_bool_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"origin_is_wasm".as_ptr(),
            origin_options.is_wasm(),
        );
        Self::add_bool_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"origin_is_module".as_ptr(),
            origin_options.is_module(),
        );
        Self::set_internal_reference(
            this,
            entry,
            c"source".as_ptr(),
            TaggedObject::from_tagged_impl(Script::source(script.arrow()).base.base),
            offset_of!(Script, source) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"name".as_ptr(),
            Script::name(script.arrow()),
            offset_of!(Script, name) as i32,
        );
        Self::tag_object(
            this,
            Script::line_ends(script.arrow()).base,
            c"(script line ends)".as_ptr(),
            optional::<HeapEntryType>::from_v(HeapEntryType::Code),
            false,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"line_ends".as_ptr(),
            Script::line_ends(script.arrow()).base,
            offset_of!(Script, line_ends) as i32,
        );
        Self::tag_object(
            this,
            TaggedObject::from_tagged_impl(Script::infos(script.arrow()).base.base),
            c"(infos)".as_ptr(),
            optional::<HeapEntryType>::from_v(HeapEntryType::Code),
            false,
        );
        Self::tag_object(
            this,
            TaggedObject::from_tagged_impl(Script::host_defined_options(script.arrow()).base.base),
            c"(host-defined options)".as_ptr(),
            optional::<HeapEntryType>::from_v(HeapEntryType::Code),
            false,
        );
        if matches!(Script::type_(script.arrow()), ScriptType::Wasm) {
            // Wasm reuses some otherwise unused fields for wasm-specific information.
            Self::set_internal_reference(
                this,
                entry,
                c"wasm_breakpoint_infos".as_ptr(),
                TaggedObject::from_tagged_impl(Script::wasm_breakpoint_infos(script.arrow()).base.base),
                offset_of!(Script, eval_from_shared_or_wrapped_arguments) as i32,
            );
            Self::set_internal_reference(
                this,
                entry,
                c"wasm_managed_native_module".as_ptr(),
                Script::wasm_managed_native_module(script.arrow()),
                offset_of!(Script, eval_from_position) as i32,
            );
            Self::set_internal_reference(
                this,
                entry,
                c"wasm_weak_instance_list".as_ptr(),
                TaggedObject::from_tagged_impl(Script::wasm_weak_instance_list(script.arrow()).base.base),
                offset_of!(Script, infos) as i32,
            );
        } else {
            Self::set_internal_reference(
                this,
                entry,
                c"eval_from_shared_or_wrapped_arguments".as_ptr(),
                TaggedObject::from_tagged_impl(Script::eval_from_shared_or_wrapped_arguments(script.arrow()).base.base),
                offset_of!(Script, eval_from_shared_or_wrapped_arguments) as i32,
            );
            Self::set_internal_reference(
                this,
                entry,
                c"infos".as_ptr(),
                TaggedObject::from_tagged_impl(Script::infos(script.arrow()).base.base),
                offset_of!(Script, infos) as i32,
            );
        }
        Self::set_internal_reference(
            this,
            entry,
            c"eval_from_scope_info".as_ptr(),
            Script::eval_from_scope_info(script.arrow()),
            offset_of!(Script, eval_from_scope_info) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"compiled_lazy_function_positions".as_ptr(),
            TaggedObject::from_tagged_impl(Script::compiled_lazy_function_positions(script.arrow()).base.base),
            offset_of!(Script, compiled_lazy_function_positions) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"source_url".as_ptr(),
            TaggedObject::from_tagged_impl(Script::source_url(script.arrow()).base.base),
            offset_of!(Script, source_url) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"source_mapping_url".as_ptr(),
            Script::source_mapping_url(script.arrow()),
            offset_of!(Script, source_mapping_url) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"debug_id".as_ptr(),
            TaggedObject::from_tagged_impl(Script::debug_id(script.arrow()).base.base),
            offset_of!(Script, debug_id) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"host_defined_options".as_ptr(),
            TaggedObject::from_tagged_impl(Script::host_defined_options(script.arrow()).base.base),
            offset_of!(Script, host_defined_options) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"source_hash".as_ptr(),
            TaggedObject::from_tagged_impl(Script::source_hash(script.arrow()).base.base),
            offset_of!(Script, source_hash) as i32,
        );
    }

    pub unsafe fn extract_accessor_info_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        accessor_info: Tagged<AccessorInfo>,
    ) {
        Self::set_internal_reference(
            this,
            entry,
            c"name".as_ptr(),
            TaggedObject::from_tagged_impl(AccessorInfo::name(accessor_info.arrow()).base.base),
            offset_of!(AccessorInfo, name) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"data".as_ptr(),
            AccessorInfo::data(accessor_info.arrow()),
            offset_of!(AccessorInfo, data) as i32,
        );
    }

    pub unsafe fn extract_accessor_pair_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        accessors: Tagged<AccessorPair>,
    ) {
        Self::set_internal_reference(
            this,
            entry,
            c"getter".as_ptr(),
            AccessorPair::getter(accessors.arrow()),
            offset_of!(AccessorPair, getter) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"setter".as_ptr(),
            AccessorPair::setter(accessors.arrow()),
            offset_of!(AccessorPair, setter) as i32,
        );
    }

    pub unsafe fn extract_js_weak_ref_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        js_weak_ref: Tagged<JSWeakRef>,
    ) {
        Self::set_weak_reference_str(
            this,
            entry,
            c"target".as_ptr(),
            TaggedObject::from_tagged_impl(JSWeakRef::target(js_weak_ref.arrow()).base.base),
            offset_of!(JSWeakRef, target) as i32,
            ReferenceVerification::Verify,
        );
    }

    pub unsafe fn extract_weak_cell_references(this: *mut Self, entry: *mut HeapEntry, weak_cell: Tagged<WeakCell>) {
        Self::set_weak_reference_str(
            this,
            entry,
            c"target".as_ptr(),
            TaggedObject::from_tagged_impl(WeakCell::target(weak_cell.arrow()).base.base),
            offset_of!(WeakCell, target) as i32,
            ReferenceVerification::Verify,
        );
        Self::set_weak_reference_str(
            this,
            entry,
            c"unregister_token".as_ptr(),
            TaggedObject::from_tagged_impl(WeakCell::unregister_token(weak_cell.arrow()).base.base),
            offset_of!(WeakCell, unregister_token) as i32,
            ReferenceVerification::Verify,
        );
    }

    pub unsafe fn tag_builtin_code_object(this: *mut Self, code: Tagged<Code>, name: *const i8) {
        Self::tag_object(
            this,
            TaggedObject::from_tagged_impl(code.base.base),
            StringsStorage::get_formatted((*this).names, c"system / Code / %s (builtin)".as_ptr(), rt::va!(name)),
            optional::<HeapEntryType>::new_heap_entry_type(),
            true,
        );
        if Code::has_instruction_stream(code.arrow()) {
            Self::tag_object(
                this,
                TaggedObject::from_tagged_impl(Code::instruction_stream(code.arrow()).base.base),
                StringsStorage::get_formatted(
                    (*this).names,
                    c"system / InstructionStream / %s (builtin)".as_ptr(),
                    rt::va!(name),
                ),
                optional::<HeapEntryType>::new_heap_entry_type(),
                true,
            );
        }
    }

    pub unsafe fn extract_code_references(this: *mut Self, entry: *mut HeapEntry, code: Tagged<Code>) {
        if !Code::has_instruction_stream(code.arrow()) {
            return;
        }
        Self::set_internal_reference(
            this,
            entry,
            c"instruction_stream".as_ptr(),
            TaggedObject::from_tagged_impl(Code::instruction_stream(code.arrow()).base.base),
            Code::INSTRUCTION_STREAM_OFFSET as i32,
        );
        if matches!(Code::kind(code.arrow()), CodeKind::BASELINE) {
            Self::tag_object(
                this,
                TaggedObject::from_tagged_impl(Code::bytecode_or_interpreter_data(code.arrow()).base.base),
                c"(interpreter data)".as_ptr(),
                optional::<HeapEntryType>::new_heap_entry_type(),
                false,
            );
            Self::set_internal_reference(
                this,
                entry,
                c"interpreter_data".as_ptr(),
                TaggedObject::from_tagged_impl(Code::bytecode_or_interpreter_data(code.arrow()).base.base),
                Code::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            );
            Self::tag_object(
                this,
                TaggedObject::from_tagged_impl(Code::bytecode_offset_table(code.arrow()).base.base),
                c"(bytecode offset table)".as_ptr(),
                optional::<HeapEntryType>::from_v(HeapEntryType::Code),
                false,
            );
            Self::set_internal_reference(
                this,
                entry,
                c"bytecode_offset_table".as_ptr(),
                TaggedObject::from_tagged_impl(Code::bytecode_offset_table(code.arrow()).base.base),
                Code::POSITION_TABLE_OFFSET as i32,
            );
        } else if Code::uses_deoptimization_data(code.arrow()) {
            let deoptimization_data = Code::deoptimization_data(code.arrow());
            Self::tag_object(
                this,
                TaggedObject::from_tagged_impl(deoptimization_data.base.base),
                c"(code deopt data)".as_ptr(),
                optional::<HeapEntryType>::from_v(HeapEntryType::Code),
                false,
            );
            Self::set_internal_reference(
                this,
                entry,
                c"deoptimization_data".as_ptr(),
                TaggedObject::from_tagged_impl(deoptimization_data.base.base),
                Code::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            );
            if *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
                deoptimization_data.arrow() as *const TrustedFixedArrayBase
            )) > 0
            {
                Self::tag_object(
                    this,
                    TaggedObject::from_tagged_impl(
                        DeoptimizationData::frame_translation(deoptimization_data.arrow()).base.base,
                    ),
                    c"(code deopt data)".as_ptr(),
                    optional::<HeapEntryType>::from_v(HeapEntryType::Code),
                    false,
                );
                Self::tag_object(
                    this,
                    TaggedObject::from_tagged_impl(
                        DeoptimizationData::literal_array(deoptimization_data.arrow()).base.base,
                    ),
                    c"(code deopt data)".as_ptr(),
                    optional::<HeapEntryType>::from_v(HeapEntryType::Code),
                    false,
                );
                Self::tag_object(
                    this,
                    TaggedObject::from_tagged_impl(
                        DeoptimizationData::inlining_positions(deoptimization_data.arrow()).base.base,
                    ),
                    c"(code deopt data)".as_ptr(),
                    optional::<HeapEntryType>::from_v(HeapEntryType::Code),
                    false,
                );
            }
            Self::tag_object(
                this,
                TaggedObject::from_tagged_impl(Code::source_position_table(code.arrow()).base.base),
                c"(source position table)".as_ptr(),
                optional::<HeapEntryType>::from_v(HeapEntryType::Code),
                false,
            );
            Self::set_internal_reference(
                this,
                entry,
                c"source_position_table".as_ptr(),
                TaggedObject::from_tagged_impl(Code::source_position_table(code.arrow()).base.base),
                Code::POSITION_TABLE_OFFSET as i32,
            );
        }
    }

    pub unsafe fn extract_instruction_stream_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        istream: Tagged<InstructionStream>,
    ) {
        let mut code = <Tagged<Code>>::new();
        if !InstructionStream::try_get_code(istream.arrow(), &raw mut code, ACQUIRE_LOAD) {
            // Not yet initialized.
            return;
        }
        Self::tag_object(
            this,
            TaggedObject::from_tagged_impl(code.base.base),
            c"(code)".as_ptr(),
            optional::<HeapEntryType>::from_v(HeapEntryType::Code),
            false,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"code".as_ptr(),
            TaggedObject::from_tagged_impl(code.base.base),
            InstructionStream::CODE_OFFSET as i32,
        );
        Self::tag_object(
            this,
            TaggedObject::from_tagged_impl(InstructionStream::relocation_info(istream.arrow()).base.base),
            c"(code relocation info)".as_ptr(),
            optional::<HeapEntryType>::from_v(HeapEntryType::Code),
            false,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"relocation_info".as_ptr(),
            TaggedObject::from_tagged_impl(InstructionStream::relocation_info(istream.arrow()).base.base),
            InstructionStream::RELOCATION_INFO_OFFSET as i32,
        );
        if InstructionStream::is_fully_initialized(istream.arrow()) {
            let mut reloc_index: i32 = 0;
            {
                rt::local!(
                    it = RelocIterator::construct_with_istream(
                        istream,
                        InstructionStreamBodyDescriptor::RELOC_MODE_MASK
                    )
                );
                while !RelocIteratorBase::<RelocInfo>::done(it as *const RelocIteratorBase<RelocInfo>) {
                    let rinfo = RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>);
                    if RelocInfo::is_code_target_mode(RelocInfo::rmode(rinfo)) {
                        let target = InstructionStream::from_target_address(RelocInfo::target_address(rinfo));
                        Self::set_hidden_reference(
                            this,
                            istream.base,
                            entry,
                            reloc_index,
                            TaggedObject::from_tagged_impl(target.base.base),
                            -1 * TAGGED_SIZE,
                        );
                        reloc_index = reloc_index.wrapping_add(1);
                    } else if RelocInfo::is_embedded_object_mode(RelocInfo::rmode(rinfo)) {
                        let object = RelocInfo::target_object(rinfo);
                        if Code::is_weak_object(code.arrow(), object) {
                            Self::set_weak_reference(
                                this,
                                entry,
                                reloc_index,
                                TaggedObject::from_tagged_impl(object.base),
                                optional::<i32>::new_2(),
                            );
                            reloc_index = reloc_index.wrapping_add(1);
                        } else {
                            Self::set_hidden_reference(
                                this,
                                istream.base,
                                entry,
                                reloc_index,
                                TaggedObject::from_tagged_impl(object.base),
                                -1 * TAGGED_SIZE,
                            );
                            reloc_index = reloc_index.wrapping_add(1);
                        }
                    }
                    RelocIteratorBase::<RelocInfo>::next(it as *mut RelocIteratorBase<RelocInfo>);
                }
            }
        }
    }

    pub unsafe fn extract_cell_references(this: *mut Self, entry: *mut HeapEntry, cell: Tagged<Cell>) {
        let maybe_value = Cell::maybe_value(cell.arrow());
        let mut heap_object = TaggedHeapObject::new();
        let mut reference_type = HeapObjectReferenceType::WEAK;
        if TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::get_heap_object_with_result_and_reference_type_weak(&raw const maybe_value.base, &raw mut heap_object, &raw mut reference_type) {
            if matches!(reference_type, HeapObjectReferenceType::WEAK) {
                Self::set_weak_reference_str(this, entry, c"value".as_ptr(), TaggedObject::from_tagged_impl(heap_object.base), offset_of!(Cell, maybe_value) as i32, ReferenceVerification::Verify);
            } else {
                Self::set_internal_reference(this, entry, c"value".as_ptr(), TaggedObject::from_tagged_impl(heap_object.base), offset_of!(Cell, maybe_value) as i32);
            }
        }
    }

    pub unsafe fn extract_feedback_cell_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        feedback_cell: Tagged<FeedbackCell>,
    ) {
        Self::tag_object(
            this,
            TaggedObject::from_tagged_impl(feedback_cell.base.base),
            c"(feedback cell)".as_ptr(),
            optional::<HeapEntryType>::new_heap_entry_type(),
            false,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"value".as_ptr(),
            TaggedObject::from_tagged_impl(FeedbackCell::value(feedback_cell.arrow()).base.base),
            offset_of!(FeedbackCell, value) as i32,
        );
    }

    pub unsafe fn extract_property_cell_references(this: *mut Self, entry: *mut HeapEntry, cell: Tagged<PropertyCell>) {
        Self::set_internal_reference(
            this,
            entry,
            c"value".as_ptr(),
            PropertyCell::value(cell.arrow()),
            offset_of!(PropertyCell, value) as i32,
        );
        Self::tag_object(
            this,
            TaggedObject::from_tagged_impl(PropertyCell::dependent_code(cell.arrow()).base.base),
            c"(dependent code)".as_ptr(),
            optional::<HeapEntryType>::new_heap_entry_type(),
            false,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"dependent_code".as_ptr(),
            TaggedObject::from_tagged_impl(PropertyCell::dependent_code(cell.arrow()).base.base),
            offset_of!(PropertyCell, dependent_code) as i32,
        );
    }

    pub unsafe fn extract_prototype_info_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        info: Tagged<PrototypeInfo>,
    ) {
        Self::tag_object(
            this,
            PrototypeInfo::prototype_chain_enum_cache(info.arrow()).base,
            c"(prototype chain enum cache)".as_ptr(),
            optional::<HeapEntryType>::from_v(HeapEntryType::ObjectShape),
            false,
        );
        Self::tag_object(
            this,
            PrototypeInfo::prototype_users(info.arrow()).base,
            c"(prototype users)".as_ptr(),
            optional::<HeapEntryType>::from_v(HeapEntryType::ObjectShape),
            false,
        );
    }

    pub unsafe fn extract_allocation_site_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        site: Tagged<AllocationSite>,
    ) {
        Self::set_internal_reference(
            this,
            entry,
            c"transition_info".as_ptr(),
            AllocationSite::transition_info_or_boilerplate(site.arrow()).base,
            offset_of!(AllocationSite, transition_info_or_boilerplate) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"nested_site".as_ptr(),
            AllocationSite::nested_site(site.arrow()).base,
            offset_of!(AllocationSite, nested_site) as i32,
        );
        Self::tag_object(
            this,
            TaggedObject::from_tagged_impl(AllocationSite::dependent_code(site.arrow()).base.base),
            c"(dependent code)".as_ptr(),
            optional::<HeapEntryType>::from_v(HeapEntryType::Code),
            false,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"dependent_code".as_ptr(),
            TaggedObject::from_tagged_impl(AllocationSite::dependent_code(site.arrow()).base.base),
            offset_of!(AllocationSite, dependent_code) as i32,
        );
    }

    pub unsafe fn extract_array_boilerplate_description_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        value: Tagged<ArrayBoilerplateDescription>,
    ) {
        let constant_elements = ArrayBoilerplateDescription::constant_elements(value.arrow());
        Self::set_internal_reference(
            this,
            entry,
            c"constant_elements".as_ptr(),
            TaggedObject::from_tagged_impl(constant_elements.base.base),
            offset_of!(ArrayBoilerplateDescription, constant_elements) as i32,
        );
        Self::tag_object(
            this,
            TaggedObject::from_tagged_impl(constant_elements.base.base),
            c"(constant elements)".as_ptr(),
            optional::<HeapEntryType>::from_v(HeapEntryType::Code),
            false,
        );
    }

    pub unsafe fn extract_regexp_boilerplate_description_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        value: Tagged<RegExpBoilerplateDescription>,
    ) {
        Self::tag_object(
            this,
            TaggedObject::from_tagged_impl(
                RegExpBoilerplateDescription::data(
                    value.arrow(),
                    IsolateForSandbox::new::<Isolate>(Self::isolate(this)),
                )
                .base
                .base,
            ),
            c"(RegExpData)".as_ptr(),
            optional::<HeapEntryType>::from_v(HeapEntryType::Code),
            false,
        );
    }

    pub unsafe fn extract_js_array_buffer_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        buffer: Tagged<JSArrayBuffer>,
    ) {
        // Setup a reference to a native memory backing_store object.
        if JSArrayBuffer::backing_store(buffer.arrow()).is_null() {
            return;
        }
        let data_size = JSArrayBuffer::get_byte_length(buffer.arrow());
        let mut allocator = ExternalDataEntryAllocator::new(data_size, this, c"system / JSArrayBufferData".as_ptr());
        let data_entry = HeapSnapshotGenerator::find_or_add_entry(
            (*this).generator,
            JSArrayBuffer::backing_store(buffer.arrow()),
            &raw mut allocator as *mut HeapEntriesAllocator,
        );
        HeapEntry::set_named_reference(
            entry,
            HeapGraphEdgeType::Internal,
            c"backing_store".as_ptr(),
            data_entry,
            (*this).generator,
            ReferenceVerification::OffHeapPointer,
        );
    }

    pub unsafe fn extract_js_promise_references(this: *mut Self, entry: *mut HeapEntry, promise: Tagged<JSPromise>) {
        Self::set_internal_reference(
            this,
            entry,
            c"reactions_or_result".as_ptr(),
            JSPromise::reactions_or_result(promise.arrow()).base,
            offset_of!(JSPromise, reactions_or_result) as i32,
        );
    }

    pub unsafe fn extract_js_generator_object_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        generator: Tagged<JSGeneratorObject>,
    ) {
        Self::set_internal_reference(
            this,
            entry,
            c"function".as_ptr(),
            TaggedObject::from_tagged_impl(JSGeneratorObject::function(generator.arrow()).base.base),
            offset_of!(JSGeneratorObject, function) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"context".as_ptr(),
            TaggedObject::from_tagged_impl(JSGeneratorObject::context(generator.arrow()).base.base),
            offset_of!(JSGeneratorObject, context) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"receiver".as_ptr(),
            JSGeneratorObject::receiver(generator.arrow()).base,
            offset_of!(JSGeneratorObject, receiver) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"parameters_and_registers".as_ptr(),
            TaggedObject::from_tagged_impl(JSGeneratorObject::parameters_and_registers(generator.arrow()).base.base),
            offset_of!(JSGeneratorObject, parameters_and_registers) as i32,
        );
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"continuation".as_ptr(),
            JSGeneratorObject::continuation(generator.arrow()),
        );
    }

    pub unsafe fn extract_fixed_array_references(this: *mut Self, entry: *mut HeapEntry, array: Tagged<FixedArray>) {
        let array_len =
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(array.arrow() as *const FixedArrayBase));
        let mut i: u32 = 0;
        let l = array_len;
        while i < l {
            Self::set_internal_reference_i32(
                this,
                entry,
                i as i32,
                <TaggedArrayBase<FixedArray, Object>>::get(
                    array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(i as i32),
            );
            i += 1;
        }
    }

    pub unsafe fn extract_number_reference(this: *mut Self, entry: *mut HeapEntry, number: TaggedObject) {
        // Must be large enough to fit any double, int, or size_t.
        rt::local!(arr, [i8; 32]);
        let buffer = array_vector::<i8, 32>(arr);
        let string: string_view = if is_smi_object(number) {
            let int_value = Smi::to_int(number);
            int_to_string_view(int_value, buffer)
        } else {
            let double_value =
                HeapNumber::value(cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(number).arrow());
            double_to_string_view(double_value, buffer)
        };
        // get_copy() requires a null-terminated C-String, as the underlying hash map
        // uses strcmp.
        let name = StringsStorage::get_copy(
            (*this).names,
            string::c_str(&rt::scoped(string::with_t(string, rt::zeroed!(allocator<i8>))).0),
        );
        let id = HeapObjectsMap::get_next_id((*this).heap_object_map);
        let child_entry = HeapSnapshot::add_entry((*this).snapshot, HeapEntryType::String, name, id, 0, 0);
        HeapEntry::set_named_reference(
            entry,
            HeapGraphEdgeType::Internal,
            c"value".as_ptr(),
            child_entry,
            (*this).generator,
            ReferenceVerification::Verify,
        );
    }

    pub unsafe fn extract_bytecode_array_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        bytecode: Tagged<BytecodeArray>,
    ) {
        Self::recursively_tag_constant_pool(
            this,
            TaggedObject::from_tagged_impl(BytecodeArray::constant_pool(bytecode.arrow()).base.base),
            c"(constant pool)".as_ptr(),
            HeapEntryType::Code,
            3,
        );
        Self::tag_object(
            this,
            TaggedObject::from_tagged_impl(BytecodeArray::handler_table(bytecode.arrow()).base.base),
            c"(handler table)".as_ptr(),
            optional::<HeapEntryType>::from_v(HeapEntryType::Code),
            false,
        );
        Self::tag_object(
            this,
            BytecodeArray::raw_source_position_table(bytecode.arrow(), ACQUIRE_LOAD).base,
            c"(source position table)".as_ptr(),
            optional::<HeapEntryType>::from_v(HeapEntryType::Code),
            false,
        );
    }

    pub unsafe fn extract_scope_info_references(this: *mut Self, entry: *mut HeapEntry, info: Tagged<ScopeInfo>) {
        // Empty ScopeInfo is used for builtins and NativeContexts and does not have
        // any of the following fields.
        if ScopeInfo::is_empty(info.arrow()) {
            return;
        }
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"scope_type".as_ptr(),
            ScopeInfo::scope_type(info.arrow()) as i32,
        );
        Self::add_string_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"scope_type_name".as_ptr(),
            scope_info::to_string(ScopeInfo::scope_type(info.arrow())),
        );
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"scope_id".as_ptr(),
            ScopeInfo::unique_id_in_script(info.arrow()),
        );
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"context_local_count".as_ptr(),
            ScopeInfo::context_local_count(info.arrow()),
        );
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"parameter_count".as_ptr(),
            ScopeInfo::parameter_count(info.arrow()),
        );
        if ScopeInfo::has_outer_scope_info(info.arrow()) {
            Self::set_internal_reference(
                this,
                entry,
                c"outer_scope_info".as_ptr(),
                TaggedObject::from_tagged_impl(ScopeInfo::outer_scope_info_2(info.arrow()).base.base),
                ScopeInfo::outer_scope_info_offset(info.arrow()),
            );
        }
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"start_position".as_ptr(),
            ScopeInfo::start_position(info.arrow()),
        );
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"end_position".as_ptr(),
            ScopeInfo::end_position(info.arrow()),
        );
        if !ScopeInfo::has_inlined_local_names(info.arrow()) {
            Self::tag_object(
                this,
                TaggedObject::from_tagged_impl(ScopeInfo::context_local_names_hashtable(info.arrow()).base.base),
                c"(context local names)".as_ptr(),
                optional::<HeapEntryType>::from_v(HeapEntryType::Code),
                false,
            );
        }
    }

    pub unsafe fn extract_feedback_vector_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        feedback_vector: Tagged<FeedbackVector>,
    ) {
        let mut i: u32 = 0;
        while i < *SafeHeapObjectSize::value_move(&mut FeedbackVector::length(feedback_vector.arrow())) {
            let maybe_entry = FeedbackVector::slots_start(feedback_vector.arrow()).base.add(i).deref();
            let mut entry_obj = TaggedHeapObject::new();
            if maybe_entry.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>(&raw mut entry_obj) && (Map::instance_type(HeapObject::map(entry_obj.arrow()).arrow()) == instance_types::WEAK_FIXED_ARRAY_TYPE || is_fixed_array_exact_heap_object(entry_obj)) {
                Self::tag_object(this, TaggedObject::from_tagged_impl(entry_obj.base), c"(feedback)".as_ptr(), optional::<HeapEntryType>::from_v(HeapEntryType::Code), false);
            }
            i += 1;
        }
    }

    pub unsafe fn extract_descriptor_array_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        array: Tagged<DescriptorArray>,
    ) {
        Self::set_internal_reference(
            this,
            entry,
            c"enum_cache".as_ptr(),
            TaggedObject::from_tagged_impl(DescriptorArray::enum_cache(array.arrow()).base.base),
            offset_of!(DescriptorArray, enum_cache) as i32,
        );
        let start = CompressedMaybeObjectSlot::from_slot_base::<CompressedObjectSlot>(
            DescriptorArray::get_descriptor_slot(array.arrow(), 0).base,
        );
        let end = CompressedMaybeObjectSlot::from_slot_base::<CompressedObjectSlot>(
            DescriptorArray::get_descriptor_slot(
                array.arrow(),
                DescriptorArray::number_of_all_descriptors(array.arrow()) as i32,
            )
            .base,
        );
        let mut i: i32 = 0;
        while start.base.add(i as u32).base.lt(end.base) {
            let slot = start.base.add(i as u32);
            let offset = slot.base.address().wrapping_sub(array.base.address()) as i32;
            let object = slot.deref();
            let mut heap_object = TaggedHeapObject::new();
            if object.base.get_heap_object_if_weak_weak(&raw mut heap_object) {
                Self::set_weak_reference(this, entry, i, TaggedObject::from_tagged_impl(heap_object.base), optional::<i32>::from_v_ref(offset));
            } else if object.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>(&raw mut heap_object) {
                Self::set_internal_reference_i32(this, entry, i, TaggedObject::from_tagged_impl(heap_object.base), offset);
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn extract_enum_cache_references(this: *mut Self, entry: *mut HeapEntry, cache: Tagged<EnumCache>) {
        Self::tag_object(
            this,
            TaggedObject::from_tagged_impl(EnumCache::keys(cache.arrow()).base.base),
            c"(enum cache)".as_ptr(),
            optional::<HeapEntryType>::from_v(HeapEntryType::ObjectShape),
            false,
        );
        Self::tag_object(
            this,
            TaggedObject::from_tagged_impl(EnumCache::indices(cache.arrow()).base.base),
            c"(enum cache)".as_ptr(),
            optional::<HeapEntryType>::from_v(HeapEntryType::ObjectShape),
            false,
        );
    }

    pub unsafe fn extract_transition_array_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        transitions: Tagged<TransitionArray>,
    ) {
        if TransitionArray::has_prototype_transitions(transitions.arrow()) {
            Self::tag_object(
                this,
                TaggedObject::from_tagged_impl(
                    TransitionArray::get_prototype_transitions(transitions.arrow()).base.base,
                ),
                c"(prototype transitions)".as_ptr(),
                optional::<HeapEntryType>::from_v(HeapEntryType::ObjectShape),
                false,
            );
        }
    }

    pub unsafe fn extract_weak_array_references_weak_array_list(
        this: *mut Self,
        header_size: i32,
        entry: *mut HeapEntry,
        array: Tagged<WeakArrayList>,
    ) {
        let array_len = *SafeHeapObjectSize::value_move(&mut WeakArrayList::ulength(array.arrow()));
        for i in 0..array_len {
            let object = TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                i,
            );
            let mut heap_object = TaggedHeapObject::new();
            if object.base.get_heap_object_if_weak_weak(&raw mut heap_object) {
                Self::set_weak_reference(this, entry, i as i32, TaggedObject::from_tagged_impl(heap_object.base), optional::<i32>::from_v_u32((header_size as u32).wrapping_add(i.wrapping_mul(TAGGED_SIZE as u32))));
            } else if object.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>(&raw mut heap_object) {
                Self::set_internal_reference_i32(this, entry, i as i32, TaggedObject::from_tagged_impl(heap_object.base), header_size.wrapping_add((i as i32).wrapping_mul(TAGGED_SIZE)));
            }
        }
    }

    pub unsafe fn extract_weak_array_references_weak_fixed_array(
        this: *mut Self,
        header_size: i32,
        entry: *mut HeapEntry,
        array: Tagged<WeakFixedArray>,
    ) {
        let array_len =
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(array.arrow() as *const FixedArrayBase));
        for i in 0..array_len {
            let object = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                array.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                i,
            );
            let mut heap_object = TaggedHeapObject::new();
            if object.base.get_heap_object_if_weak_weak(&raw mut heap_object) {
                Self::set_weak_reference(this, entry, i as i32, TaggedObject::from_tagged_impl(heap_object.base), optional::<i32>::from_v_u32((header_size as u32).wrapping_add(i.wrapping_mul(TAGGED_SIZE as u32))));
            } else if object.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>(&raw mut heap_object) {
                Self::set_internal_reference_i32(this, entry, i as i32, TaggedObject::from_tagged_impl(heap_object.base), header_size.wrapping_add((i as i32).wrapping_mul(TAGGED_SIZE)));
            }
        }
    }

    pub unsafe fn extract_property_references(this: *mut Self, js_obj: Tagged<JSObject>, entry: *mut HeapEntry) {
        let isolate = Isolate::Current();
        if JSReceiver::has_fast_properties(js_obj.arrow() as *const JSReceiver) {
            let descs = Map::instance_descriptors(HeapObject::map(js_obj.arrow() as *const HeapObject).arrow());
            let mut range = Map::iterate_own_descriptors(HeapObject::map(js_obj.arrow() as *const HeapObject).arrow());
            let mut begin = InternalIndexRange::begin(&raw mut range);
            let end = InternalIndexRange::end(&raw mut range);
            while begin.ne(end) {
                let i = InternalIndex::deref(&raw mut begin);
                let details = DescriptorArray::get_details(descs.arrow(), i);
                match details.location() {
                    PropertyLocation::Field => {
                        let k = DescriptorArray::get_key(descs.arrow(), i);
                        let field_index =
                            FieldIndex::for_details(HeapObject::map(js_obj.arrow() as *const HeapObject), details);
                        let value = JSObject::raw_fast_property_at(js_obj.arrow(), field_index).base;
                        let field_offset: i32 = if field_index.is_inobject() { field_index.offset() } else { -1 };
                        Self::set_data_or_accessor_property_reference(
                            this,
                            details.kind(),
                            entry,
                            k,
                            value,
                            std::ptr::null::<i8>(),
                            field_offset,
                        );
                    }
                    PropertyLocation::Descriptor => {
                        Self::set_data_or_accessor_property_reference(
                            this,
                            details.kind(),
                            entry,
                            DescriptorArray::get_key(descs.arrow(), i),
                            DescriptorArray::get_strong_value(descs.arrow(), i),
                            std::ptr::null::<i8>(),
                            -1,
                        );
                    }
                }
                InternalIndex::inc(&raw mut begin);
            }
        } else if is_js_global_object_heap_object(js_obj.base) {
            // We assume that global objects can only have slow properties.
            let dictionary = JSGlobalObject::global_dictionary(
                cast::<Tagged<JSObject>, Tagged<JSGlobalObject>, JSGlobalObject, JSObject>(js_obj).arrow(),
                ACQUIRE_LOAD,
            );
            let roots = ReadOnlyRoots::from_isolate(isolate);
            let mut range = HashTableBase::iterate_entries(dictionary.arrow() as *const HashTableBase);
            let mut begin = InternalIndexRange::begin(&raw mut range);
            let end = InternalIndexRange::end(&raw mut range);
            while begin.ne(end) {
                'next: {
                    let i = InternalIndex::deref(&raw mut begin);
                    if !HashTable::<GlobalDictionary, GlobalDictionaryShape>::is_key(
                        roots,
                        HashTable::<GlobalDictionary, GlobalDictionaryShape>::key_at(
                            dictionary.arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
                            i,
                        ),
                    ) {
                        break 'next;
                    }
                    let cell = GlobalDictionary::cell_at(dictionary.arrow(), i);
                    let name = PropertyCell::name(cell.arrow());
                    let value = PropertyCell::value(cell.arrow());
                    let details = PropertyCell::property_details(cell.arrow());
                    Self::set_data_or_accessor_property_reference(
                        this,
                        details.kind(),
                        entry,
                        name,
                        value,
                        std::ptr::null::<i8>(),
                        -1,
                    );
                }
                InternalIndex::inc(&raw mut begin);
            }
        } else {
            let dictionary = JSReceiver::property_dictionary(js_obj.arrow() as *const JSReceiver);
            let roots = ReadOnlyRoots::from_isolate(isolate);
            let mut range = HashTableBase::iterate_entries(dictionary.arrow() as *const HashTableBase);
            let mut begin = InternalIndexRange::begin(&raw mut range);
            let end = InternalIndexRange::end(&raw mut range);
            while begin.ne(end) {
                'next: {
                    let i = InternalIndex::deref(&raw mut begin);
                    let k = HashTable::<NameDictionary, NameDictionaryShape>::key_at(
                        dictionary.arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
                        i,
                    );
                    if !HashTable::<NameDictionary, NameDictionaryShape>::is_key(roots, k) {
                        break 'next;
                    }
                    let value = Dictionary::<NameDictionary, NameDictionaryShape>::value_at::<
                        { NameDictionary::ENTRY_VALUE_INDEX },
                    >(
                        dictionary.arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, i
                    );
                    let details = Dictionary::<NameDictionary, NameDictionaryShape>::details_at_name_dictionary(
                        dictionary.arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                        i,
                    );
                    Self::set_data_or_accessor_property_reference(
                        this,
                        details.kind(),
                        entry,
                        cast::<TaggedObject, Tagged<Name>, Name, Object>(k),
                        value,
                        std::ptr::null::<i8>(),
                        -1,
                    );
                }
                InternalIndex::inc(&raw mut begin);
            }
        }
    }

    pub unsafe fn extract_accessor_pair_property(
        this: *mut Self,
        entry: *mut HeapEntry,
        key: Tagged<Name>,
        callback_obj: TaggedObject,
        field_offset: i32,
    ) {
        if !is_accessor_pair(callback_obj) {
            return;
        }
        let accessors = cast::<TaggedObject, Tagged<AccessorPair>, AccessorPair, Object>(callback_obj);
        Self::set_property_reference(
            this,
            entry,
            key,
            TaggedObject::from_tagged_impl(accessors.base.base),
            std::ptr::null::<i8>(),
            field_offset,
        );
        let getter = AccessorPair::getter(accessors.arrow());
        if !heap_object::is_oddball(getter) {
            Self::set_property_reference(this, entry, key, getter, c"get %s".as_ptr(), -1);
        }
        let setter = AccessorPair::setter(accessors.arrow());
        if !heap_object::is_oddball(setter) {
            Self::set_property_reference(this, entry, key, setter, c"set %s".as_ptr(), -1);
        }
    }

    pub unsafe fn extract_element_references(this: *mut Self, js_obj: Tagged<JSObject>, entry: *mut HeapEntry) {
        let roots = get_read_only_roots();
        if JSObject::has_object_elements(js_obj.arrow()) {
            let elements = cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(
                JSObject::elements(js_obj.arrow()),
            );
            let length: u32 = if is_js_array_heap_object(js_obj.base) {
                Smi::to_uint(
                    JSArray::length(cast::<Tagged<JSObject>, Tagged<JSArray>, JSArray, JSObject>(js_obj).arrow()).base,
                )
            } else {
                *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(elements.arrow() as *const FixedArrayBase))
            };
            for i in 0..length {
                if !is_the_hole_object(<TaggedArrayBase<FixedArray, Object>>::get(
                    elements.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )) {
                    Self::set_element_reference(
                        this,
                        entry,
                        i as i32,
                        <TaggedArrayBase<FixedArray, Object>>::get(
                            elements.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                            i,
                        ),
                    );
                }
            }
        } else if JSObject::has_dictionary_elements(js_obj.arrow()) {
            let dictionary = JSObject::element_dictionary(js_obj.arrow());
            let mut range = HashTableBase::iterate_entries(dictionary.arrow() as *const HashTableBase);
            let mut begin = InternalIndexRange::begin(&raw mut range);
            let end = InternalIndexRange::end(&raw mut range);
            while begin.ne(end) {
                'next: {
                    let i = InternalIndex::deref(&raw mut begin);
                    let k = HashTable::<NumberDictionary, NumberDictionaryShape>::key_at(
                        dictionary.arrow() as *mut HashTable<NumberDictionary, NumberDictionaryShape>,
                        i,
                    );
                    if !HashTable::<NumberDictionary, NumberDictionaryShape>::is_key(roots, k) {
                        break 'next;
                    }
                    let index: u32 = rt::f64_to_u32(Object::number_value(cast::<
                        TaggedObject,
                        TaggedUnion<Number, TaggedObject>,
                        Number,
                        Object,
                    >(k)));
                    Self::set_element_reference(
                        this,
                        entry,
                        index as i32,
                        Dictionary::<NumberDictionary, NumberDictionaryShape>::value_at::<
                            { NumberDictionary::ENTRY_VALUE_INDEX },
                        >(
                            dictionary.arrow() as *mut Dictionary<NumberDictionary, NumberDictionaryShape>, i
                        ),
                    );
                }
                InternalIndex::inc(&raw mut begin);
            }
        }
    }

    pub unsafe fn extract_internal_references(this: *mut Self, js_obj: Tagged<JSObject>, entry: *mut HeapEntry) {
        let length = JSObject::get_embedder_field_count(js_obj.arrow());
        for i in 0..length {
            let o = JSObject::get_embedder_field(js_obj.arrow(), i);
            Self::set_internal_reference_i32(this, entry, i, o, JSObject::get_embedder_field_offset(js_obj.arrow(), i));
        }
        if is_js_api_wrapper_object(js_obj.base) {
            RawHashSetJSObject::insert::<JSObject>(
                HeapSnapshotGenerator::get_cpp_heap_wrappers((*this).generator) as *mut RawHashSetJSObject,
                &raw const js_obj,
            );
        }
    }

    pub unsafe fn extract_cpp_heap_external_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        obj: Tagged<CppHeapExternalObject>,
    ) {
        RawHashSetJSObject::insert::<CppHeapExternalObject>(
            HeapSnapshotGenerator::get_cpp_heap_wrappers((*this).generator) as *mut RawHashSetJSObject,
            &raw const obj,
        );
    }

    pub unsafe fn extract_cpp_gc_managed_base_references(
        this: *mut Self,
        entry: *mut HeapEntry,
        obj: Tagged<CppGCManagedBase>,
    ) {
        RawHashSetJSObject::insert::<CppGCManagedBase>(
            HeapSnapshotGenerator::get_cpp_heap_wrappers((*this).generator) as *mut RawHashSetJSObject,
            &raw const obj,
        );
    }

    pub unsafe fn extract_wasm_struct_references(this: *mut Self, obj: Tagged<WasmStruct>, entry: *mut HeapEntry) {
        let info = Map::wasm_type_info(HeapObject::map(obj.arrow() as *const HeapObject).arrow());
        let type_ = TypeCanonicalizer::lookup_struct(get_type_canonicalizer(), WasmTypeInfo::type_index(info.arrow()));
        let names = get_canonical_type_names_provider();
        let isolate = Heap::isolate((*this).heap);
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            {
                rt::object!(sb = StringBuilder::construct());
                CanonicalTypeNamesProvider::print_field_name(names, sb, WasmTypeInfo::type_index(info.arrow()), i);
                shl_i8(sb, 0);
                let field_name = StringsStorage::get_copy((*this).names, StringBuilder::start(sb));
                match CanonicalStructType::field(type_, i).base.kind() {
                    ValueKind::I8
                    | ValueKind::I16
                    | ValueKind::I32
                    | ValueKind::I64
                    | ValueKind::F16
                    | ValueKind::F32
                    | ValueKind::F64
                    | ValueKind::S128 => {
                        let mut value_string = rt::room!(string);
                        WasmValue::to_string(&raw mut value_string, &WasmStruct::get_field_value(obj.arrow(), i));
                        let _value_string = rt::guard(&raw mut value_string);
                        let value_name =
                            StringsStorage::get_copy((*this).names, string::c_str(&raw const value_string));
                        let id = HeapObjectsMap::get_next_id((*this).heap_object_map);
                        let child_entry =
                            HeapSnapshot::add_entry((*this).snapshot, HeapEntryType::String, value_name, id, 0, 0);
                        HeapEntry::set_named_reference(
                            entry,
                            HeapGraphEdgeType::Internal,
                            field_name,
                            child_entry,
                            (*this).generator,
                            ReferenceVerification::Verify,
                        );
                    }
                    ValueKind::Ref | ValueKind::RefNull => {
                        let field_offset = StructTypeBase::field_offset(type_ as *const StructTypeBase, i) as i32;
                        let value = WasmStruct::raw_field(obj.arrow(), field_offset)
                            .load_with_cage_base(PtrComprCageBase::from_isolate(isolate));
                        // We could consider hiding {null} fields by default (like we do for
                        // arrays, see below), but for now we always include them, in the hope
                        // that they might help identify opportunities for struct size
                        // reductions.
                        let value_entry = Self::get_entry(this, value);
                        HeapEntry::set_named_reference(
                            entry,
                            HeapGraphEdgeType::Property,
                            field_name,
                            value_entry,
                            (*this).generator,
                            ReferenceVerification::Verify,
                        );
                        Self::mark_visited_field(this, WasmStruct::HEADER_SIZE.wrapping_add(field_offset));
                    }
                    ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
                        unreachable!();
                    }
                }
            }
            i += 1;
        }
    }

    pub unsafe fn extract_wasm_custom_map_references(
        this: *mut Self,
        obj: Tagged<WasmCustomMap>,
        entry: *mut HeapEntry,
    ) {
        // Inherited from extract_map_references:
        Self::extract_map_references(this, entry, <Tagged<Map>>::from_tagged::<WasmCustomMap>(obj));
        // Inherited from extract_wasm_struct_references:
        // TODO(jkummerow): Deduplicate.
        let info = Map::wasm_type_info(HeapObject::map(obj.arrow() as *const HeapObject).arrow());
        let type_ = TypeCanonicalizer::lookup_struct(get_type_canonicalizer(), WasmTypeInfo::type_index(info.arrow()));
        let names = get_canonical_type_names_provider();
        let isolate = Heap::isolate((*this).heap);
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            {
                rt::object!(sb = StringBuilder::construct());
                CanonicalTypeNamesProvider::print_field_name(names, sb, WasmTypeInfo::type_index(info.arrow()), i);
                shl_i8(sb, 0);
                let field_name = StringsStorage::get_copy((*this).names, StringBuilder::start(sb));
                match CanonicalStructType::field(type_, i).base.kind() {
                    ValueKind::I8
                    | ValueKind::I16
                    | ValueKind::I32
                    | ValueKind::I64
                    | ValueKind::F16
                    | ValueKind::F32
                    | ValueKind::F64
                    | ValueKind::S128 => {
                        let mut value_string = rt::room!(string);
                        WasmValue::to_string(&raw mut value_string, &WasmCustomMap::get_field_value(obj.arrow(), i));
                        let _value_string = rt::guard(&raw mut value_string);
                        let value_name =
                            StringsStorage::get_copy((*this).names, string::c_str(&raw const value_string));
                        let id = HeapObjectsMap::get_next_id((*this).heap_object_map);
                        let child_entry =
                            HeapSnapshot::add_entry((*this).snapshot, HeapEntryType::String, value_name, id, 0, 0);
                        HeapEntry::set_named_reference(
                            entry,
                            HeapGraphEdgeType::Internal,
                            field_name,
                            child_entry,
                            (*this).generator,
                            ReferenceVerification::Verify,
                        );
                    }
                    ValueKind::Ref | ValueKind::RefNull => {
                        let field_offset = StructTypeBase::field_offset(type_ as *const StructTypeBase, i) as i32;
                        let value = WasmCustomMap::raw_field(obj.arrow(), field_offset)
                            .load_with_cage_base(PtrComprCageBase::from_isolate(isolate));
                        // We could consider hiding {null} fields by default (like we do for
                        // arrays, see below), but for now we always include them, in the hope
                        // that they might help identify opportunities for struct size
                        // reductions.
                        let value_entry = Self::get_entry(this, value);
                        HeapEntry::set_named_reference(
                            entry,
                            HeapGraphEdgeType::Property,
                            field_name,
                            value_entry,
                            (*this).generator,
                            ReferenceVerification::Verify,
                        );
                        Self::mark_visited_field(this, WasmCustomMap::HEADER_SIZE.wrapping_add(field_offset));
                    }
                    ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
                        unreachable!();
                    }
                }
            }
            i += 1;
        }
    }

    pub unsafe fn extract_wasm_array_references(this: *mut Self, obj: Tagged<WasmArray>, entry: *mut HeapEntry) {
        let element_type = WasmTypeInfo::element_type(
            Map::wasm_type_info(HeapObject::map(obj.arrow() as *const HeapObject).arrow()).arrow(),
        );
        if !element_type.base.is_ref() {
            return;
        }
        let isolate = Heap::isolate((*this).heap);
        let mut i: u32 = 0;
        while i < WasmArray::length(obj.arrow()) {
            let value =
                WasmArray::element_slot(obj.arrow(), i).load_with_cage_base(PtrComprCageBase::from_isolate(isolate));
            Self::set_element_reference(this, entry, i as i32, value);
            Self::mark_visited_field(this, WasmArray::element_offset(obj.arrow(), i) as i32);
            i += 1;
        }
    }

    pub unsafe fn extract_wasm_trusted_instance_data_references(
        this: *mut Self,
        trusted_data: Tagged<WasmTrustedInstanceData>,
        entry: *mut HeapEntry,
    ) {
        for i in 0..13usize {
            let offset = *array::<u16, 13>::index(TAGGED_FIELD_OFFSETS.p(), i);
            Self::set_internal_reference(
                this,
                entry,
                *array::<*const i8, 13>::index(TAGGED_FIELD_NAMES.p(), i),
                <TaggedField<Object>>::load_2::<TaggedObject>(trusted_data.base, offset as i32),
                offset as i32,
            );
        }
        for i in 0..8usize {
            let offset = *array::<u16, 8>::index(PROTECTED_FIELD_OFFSETS.p(), i);
            Self::set_internal_reference(
                this,
                entry,
                *array::<*const i8, 8>::index(PROTECTED_FIELD_NAMES.p(), i),
                TrustedObject::raw_protected_pointer_field(trusted_data.arrow() as *const TrustedObject, offset as i32)
                    .base
                    .load_with_cage_base(PtrComprCageBase::from_isolate(Heap::isolate((*this).heap))),
                offset as i32,
            );
        }
    }

    pub unsafe fn extract_wasm_instance_object_references(
        this: *mut Self,
        instance_object: Tagged<WasmInstanceObject>,
        entry: *mut HeapEntry,
    ) {
        Self::set_internal_reference(
            this,
            entry,
            c"trusted_data".as_ptr(),
            TaggedObject::from_tagged_impl(
                WasmInstanceObject::trusted_data_allow_unpublished(
                    instance_object.arrow(),
                    IsolateForSandbox::new::<Isolate>(Heap::isolate((*this).heap)),
                )
                .base
                .base,
            ),
            offset_of!(WasmInstanceObject, trusted_data) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"module_object".as_ptr(),
            TaggedObject::from_tagged_impl(WasmInstanceObject::module_object(instance_object.arrow()).base.base),
            offset_of!(WasmInstanceObject, module_object) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"exports".as_ptr(),
            TaggedObject::from_tagged_impl(WasmInstanceObject::exports_object(instance_object.arrow()).base.base),
            offset_of!(WasmInstanceObject, exports_object) as i32,
        );
    }

    pub unsafe fn extract_wasm_module_object_references(
        this: *mut Self,
        module_object: Tagged<WasmModuleObject>,
        entry: *mut HeapEntry,
    ) {
        Self::set_internal_reference(
            this,
            entry,
            c"managed_native_module".as_ptr(),
            TaggedObject::from_tagged_impl(WasmModuleObject::managed_native_module(module_object.arrow()).base.base),
            offset_of!(WasmModuleObject, managed_native_module) as i32,
        );
        Self::set_internal_reference(
            this,
            entry,
            c"script".as_ptr(),
            TaggedObject::from_tagged_impl(WasmModuleObject::script(module_object.arrow()).base.base),
            offset_of!(WasmModuleObject, script) as i32,
        );
    }

    pub unsafe fn get_constructor(isolate: *mut Isolate, receiver: Tagged<JSReceiver>) -> Tagged<JSFunction> {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let maybe_constructor = JSReceiver::get_constructor(
            isolate,
            direct_handle_tagged::<Tagged<JSReceiver>, JSReceiver>(receiver, isolate),
        );
        if maybe_constructor.is_null() {
            return <Tagged<JSFunction>>::new();
        }
        maybe_constructor.to_handle_checked().deref()
    }

    pub unsafe fn get_constructor_name(isolate: *mut Isolate, object: Tagged<JSObject>) -> Tagged<String> {
        let _scope = rt::scoped(HandleScope::new(isolate));
        JSReceiver::get_constructor_name(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(
                direct_handle_tagged::<Tagged<JSObject>, JSObject>(object, isolate),
            ),
        )
        .deref()
    }

    pub unsafe fn get_entry(this: *mut Self, obj: TaggedObject) -> *mut HeapEntry {
        if is_heap_object(obj) {
            return HeapSnapshotGenerator::find_or_add_entry(
                (*this).generator,
                obj.base.ptr() as *mut rt::c_void,
                this as *mut HeapEntriesAllocator,
            );
        }
        HeapSnapshotGenerator::find_or_add_entry_smi(
            (*this).generator,
            cast::<TaggedObject, TaggedSmi, Smi, Object>(obj),
            this as *mut HeapEntriesAllocator,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsReferencesExtractor {
    pub base: RootVisitor,
    pub explorer: *mut V8HeapExplorer,
    pub visiting_weak_roots: bool,
}

impl RootsReferencesExtractor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RootVisitor::destroy(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn new(explorer: *mut V8HeapExplorer) -> Self {
        let mut this = Self { base: RootVisitor::new(), explorer, visiting_weak_roots: false };
        this.base.vptr = rt::table!(ROOTS_REFERENCES_EXTRACTOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn set_visiting_weak_roots(this: *mut Self) { (*this).visiting_weak_roots = true; }

    #[inline]
    pub unsafe fn visit_root_pointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        let object = p.deref();
        if matches!(root, Root::Builtins) {
            V8HeapExplorer::tag_builtin_code_object(
                (*this).explorer,
                checked_cast::<TaggedObject, Tagged<Code>, Code, Object, (), (), (), (), (), (), false>(object),
                description,
            );
        }
        V8HeapExplorer::set_gc_subroot_reference(
            (*this).explorer,
            root,
            description,
            (*this).visiting_weak_roots,
            object,
        );
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.lt(end.base) {
            Self::visit_root_pointer(this, root, description, p);
            SlotBase::<FullObjectSlot, usize, 8>::inc(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn visit_compressed_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        let cage_base = PtrComprCageBase::from_isolate(Heap::isolate((*(*this).explorer).heap));
        let mut p = start;
        while p.base.base.lt(end.base.base) {
            V8HeapExplorer::set_gc_subroot_reference(
                (*this).explorer,
                root,
                description,
                (*this).visiting_weak_roots,
                p.base.load_with_cage_base(cage_base),
            );
            SlotBase::<OffHeapObjectSlot, u32, 4>::inc(&raw mut p.base.base);
        }
    }

    /// Keep this synced with
    /// MarkCompactCollector::RootMarkingVisitor::visit_running_code.
    #[inline]
    pub unsafe fn visit_running_code(
        this: *mut Self,
        code_slot: FullObjectSlot,
        istream_or_smi_zero_slot: FullObjectSlot,
    ) {
        let istream_or_smi_zero = istream_or_smi_zero_slot.deref();
        if istream_or_smi_zero.base.ne(Smi::zero().base) {
            let code = checked_cast::<TaggedObject, Tagged<Code>, Code, Object, (), (), (), (), (), (), false>(
                code_slot.deref(),
            );
            Code::iterate_deoptimization_literals(code.arrow(), this as *mut RootVisitor);
            Self::visit_root_pointer(this, Root::StackRoots, std::ptr::null::<i8>(), istream_or_smi_zero_slot);
        }
        Self::visit_root_pointer(this, Root::StackRoots, std::ptr::null::<i8>(), code_slot);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsReferencesExtractorVtable {
    pub destroy: unsafe fn(*mut RootsReferencesExtractor),
    pub delete: unsafe fn(*mut RootsReferencesExtractor),
    pub visit_root_pointers: unsafe fn(*mut RootsReferencesExtractor, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut RootsReferencesExtractor, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut RootsReferencesExtractor, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut RootsReferencesExtractor, usize, usize),
    pub synchronize: unsafe fn(*mut RootsReferencesExtractor, u32),
    pub collector: unsafe fn(*const RootsReferencesExtractor) -> i32,
}

pub static ROOTS_REFERENCES_EXTRACTOR_VTABLE: rt::Const<(rt::VTable<RootsReferencesExtractorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RootsReferencesExtractorVtable {
            destroy: RootsReferencesExtractor::destroy,
            delete: |p0| unsafe {
                RootsReferencesExtractor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootsReferencesExtractor::visit_root_pointers(
                    p0,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootsReferencesExtractor::visit_root_pointer(p0, Root::from_raw(p1), p2, rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootsReferencesExtractor::visit_compressed_root_pointers(
                    p0,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootsReferencesExtractor::visit_running_code(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

impl V8HeapExplorer {
    pub unsafe fn iterate_and_extract_references(this: *mut Self, generator: *mut HeapSnapshotGenerator) -> bool {
        (*this).generator = generator;
        // Create references to the synthetic roots.
        Self::set_root_gc_roots_reference(this);
        for root in 0..Root::NumberOfRoots as i32 {
            Self::set_gc_roots_reference(this, Root::from_raw(root));
        }
        // Make sure builtin code objects get their builtin tags
        // first. Otherwise a particular JSFunction object could set
        // its custom name to a generic builtin.
        let mut extractor = RootsReferencesExtractor::new(this);
        ReadOnlyRoots::iterate(&mut ReadOnlyRoots::from_heap((*this).heap), &raw mut extractor as *mut RootVisitor);
        Heap::iterate_roots(
            (*this).heap,
            &raw mut extractor as *mut RootVisitor,
            EnumSet::<SkipRoot, i32> { bits: 132, _of: std::marker::PhantomData },
            IterateRootsMode::MainIsolate,
        );
        RootsReferencesExtractor::set_visiting_weak_roots(&raw mut extractor);
        Heap::iterate_weak_roots((*this).heap, &raw mut extractor as *mut RootVisitor, <EnumSet<SkipRoot>>::new());
        GlobalHandles::iterate_weak_roots(
            Isolate::global_handles(Heap::isolate((*this).heap)),
            &raw mut extractor as *mut RootVisitor,
        );
        let mut interrupted = false;
        rt::object!(iterator = CombinedHeapObjectIterator::construct((*this).heap, HeapObjectsFiltering::NoFiltering));
        // Heap iteration need not be finished but progress reporting may depend on
        // it being finished.
        let mut obj = CombinedHeapObjectIterator::next(iterator);
        while !obj.is_null() {
            'next: {
                if interrupted {
                    break 'next;
                }
                // There's nothing interesting to see for inaccessible objects anyway.
                if is_inaccessible(obj) {
                    break 'next;
                }
                (*this).max_pointers = (HeapObject::size(obj.arrow()) / TAGGED_SIZE) as usize;
                if (*this).max_pointers > VectorBool::size(&raw const (*this).visited_fields) {
                    // Reallocate to right size.
                    VectorBool::resize(&raw mut (*this).visited_fields, (*this).max_pointers, false);
                }
                let entry = Self::get_entry(this, TaggedObject::from_tagged_impl(obj.base));
                Self::extract_references(this, entry, obj);
                Self::set_internal_reference(
                    this,
                    entry,
                    c"map".as_ptr(),
                    TaggedObject::from_tagged_impl(HeapObject::map(obj.arrow()).base.base),
                    offset_of!(HeapObject, map) as i32,
                );
                // Extract unvisited fields as hidden references and restore tags
                // of visited fields.
                let mut refs_extractor = IndexedReferencesExtractor::new(this, obj, entry);
                visit_object(Heap::isolate((*this).heap), obj, &raw mut refs_extractor as *mut ObjectVisitor);
                // Extract location for specific object types
                Self::extract_location(this, entry, obj);
                if !HeapSnapshotGenerator::progress_report((*this).progress as *mut HeapSnapshotGenerator, false) {
                    interrupted = true;
                }
            }
            obj = CombinedHeapObjectIterator::next(iterator);
            HeapSnapshotGenerator::progress_step((*this).progress as *mut HeapSnapshotGenerator);
        }
        (*this).generator = std::ptr::null_mut::<HeapSnapshotGenerator>();
        if interrupted {
            false
        } else {
            HeapSnapshotGenerator::progress_report((*this).progress as *mut HeapSnapshotGenerator, true)
        }
    }

    pub unsafe fn is_essential_object(this: *mut Self, object: TaggedObject) -> bool {
        if !is_heap_object(object) {
            return false;
        }
        // Avoid comparing objects in other pointer compression cages to objects
        // inside the main cage as the comparison may only look at the lower 32 bits.
        if TrustedHeapLayout::in_code_space(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object))
            || TrustedHeapLayout::in_trusted_space(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object))
        {
            return true;
        }
        let isolate = Heap::isolate((*this).heap);
        let roots = ReadOnlyRoots::from_isolate(isolate);
        !is_inaccessible(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object))
            && !is_any_hole(object)
            && !heap_object::is_oddball(object)
            && object.base.ne(roots.empty_byte_array().base.base.base)
            && object.base.ne(roots.empty_fixed_array().base.base.base)
            && object.base.ne(roots.empty_weak_fixed_array().base.base.base)
            && object.base.ne(roots.empty_descriptor_array().base.base.base)
            && object.base.ne(roots.fixed_array_map().base.base.base)
            && object.base.ne(roots.cell_map().base.base.base)
            && object.base.ne(roots.global_property_cell_map().base.base.base)
            && object.base.ne(roots.shared_function_info_map().base.base.base)
            && object.base.ne(roots.free_space_map().base.base.base)
            && object.base.ne(roots.one_pointer_filler_map().base.base.base)
            && object.base.ne(roots.two_pointer_filler_map().base.base.base)
    }

    pub unsafe fn is_essential_hidden_reference(this: *mut Self, parent: TaggedObject, field_offset: i32) -> bool {
        if heap_object::is_context(parent)
            && field_offset == Context::offset_of_element_at(ContextField::NEXT_CONTEXT_LINK as i32)
        {
            return false;
        }
        if is_js_finalization_registry(parent)
            && field_offset as usize == offset_of!(JSFinalizationRegistry, next_dirty)
        {
            return false;
        }
        true
    }

    pub unsafe fn set_context_reference(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        reference_name: Tagged<String>,
        child_obj: TaggedObject,
        field_offset: i32,
    ) {
        let child_entry = Self::get_entry(this, child_obj);
        if child_entry.is_null() {
            return;
        }
        HeapEntry::set_named_reference(
            parent_entry,
            HeapGraphEdgeType::ContextVariable,
            StringsStorage::get_name((*this).names, <Tagged<Name>>::from_tagged::<String>(reference_name)),
            child_entry,
            (*this).generator,
            ReferenceVerification::Verify,
        );
        Self::mark_visited_field(this, field_offset);
    }

    pub unsafe fn mark_visited_field(this: *mut Self, offset: i32) {
        if offset < 0 {
            return;
        }
        let index = offset / TAGGED_SIZE;
        __bit_reference::<VectorBool>::assign(
            &mut VectorBool::index_mut(&raw mut (*this).visited_fields, index as usize),
            true,
        );
    }

    pub unsafe fn set_shortcut_reference(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        reference_name: *const i8,
        child_obj: TaggedObject,
    ) {
        let child_entry = Self::get_entry(this, child_obj);
        if child_entry.is_null() {
            return;
        }
        HeapEntry::set_named_reference(
            parent_entry,
            HeapGraphEdgeType::Shortcut,
            reference_name,
            child_entry,
            (*this).generator,
            ReferenceVerification::Verify,
        );
    }

    pub unsafe fn set_element_reference(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        index: i32,
        child_obj: TaggedObject,
    ) {
        let child_entry = Self::get_entry(this, child_obj);
        if child_entry.is_null() {
            return;
        }
        HeapEntry::set_indexed_reference(
            parent_entry,
            HeapGraphEdgeType::Element,
            index,
            child_entry,
            (*this).generator,
            ReferenceVerification::Verify,
        );
    }

    pub unsafe fn add_int_edge(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        type_: HeapGraphEdgeType,
        reference_name: *const i8,
        value: i32,
    ) {
        HeapEntry::set_named_reference(
            parent_entry,
            type_,
            reference_name,
            HeapSnapshotGenerator::find_or_create_int_entry((*this).generator, value),
            (*this).generator,
            ReferenceVerification::Verify,
        );
    }

    pub unsafe fn add_bool_edge(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        type_: HeapGraphEdgeType,
        reference_name: *const i8,
        value: bool,
    ) {
        HeapEntry::set_named_reference(
            parent_entry,
            type_,
            reference_name,
            HeapSnapshotGenerator::find_or_create_bool_entry((*this).generator, value),
            (*this).generator,
            ReferenceVerification::Verify,
        );
    }

    pub unsafe fn add_string_edge(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        type_: HeapGraphEdgeType,
        reference_name: *const i8,
        value: *const i8,
    ) {
        HeapEntry::set_named_reference(
            parent_entry,
            type_,
            reference_name,
            HeapSnapshotGenerator::find_or_create_string_entry((*this).generator, value),
            (*this).generator,
            ReferenceVerification::Verify,
        );
    }

    pub unsafe fn set_internal_reference(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        reference_name: *const i8,
        child_obj: TaggedObject,
        field_offset: i32,
    ) {
        if !Self::is_essential_object(this, child_obj) {
            return;
        }
        let child_entry = Self::get_entry(this, child_obj);
        HeapEntry::set_named_reference(
            parent_entry,
            HeapGraphEdgeType::Internal,
            reference_name,
            child_entry,
            (*this).generator,
            ReferenceVerification::Verify,
        );
        Self::mark_visited_field(this, field_offset);
    }

    pub unsafe fn set_internal_reference_i32(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        index: i32,
        child_obj: TaggedObject,
        field_offset: i32,
    ) {
        if !Self::is_essential_object(this, child_obj) {
            return;
        }
        let child_entry = Self::get_entry(this, child_obj);
        HeapEntry::set_named_reference(
            parent_entry,
            HeapGraphEdgeType::Internal,
            StringsStorage::get_name_i32((*this).names, index),
            child_entry,
            (*this).generator,
            ReferenceVerification::Verify,
        );
        Self::mark_visited_field(this, field_offset);
    }

    pub unsafe fn set_hidden_reference(
        this: *mut Self,
        parent_obj: TaggedHeapObject,
        parent_entry: *mut HeapEntry,
        index: i32,
        child_obj: TaggedObject,
        field_offset: i32,
    ) {
        if !Self::is_essential_object(this, child_obj) {
            return;
        }
        let child_entry = Self::get_entry(this, child_obj);
        if Self::is_essential_hidden_reference(this, TaggedObject::from_tagged_impl(parent_obj.base), field_offset) {
            HeapEntry::set_indexed_reference(
                parent_entry,
                HeapGraphEdgeType::Hidden,
                index,
                child_entry,
                (*this).generator,
                ReferenceVerification::Verify,
            );
        }
    }

    pub unsafe fn set_weak_reference_str(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        reference_name: *const i8,
        child_obj: TaggedObject,
        field_offset: i32,
        verification: ReferenceVerification,
    ) {
        if !Self::is_essential_object(this, child_obj) {
            return;
        }
        let child_entry = Self::get_entry(this, child_obj);
        HeapEntry::set_named_reference(
            parent_entry,
            HeapGraphEdgeType::Weak,
            reference_name,
            child_entry,
            (*this).generator,
            verification,
        );
        Self::mark_visited_field(this, field_offset);
    }

    pub unsafe fn set_weak_reference(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        index: i32,
        child_obj: TaggedObject,
        mut field_offset: optional<i32>,
    ) {
        if !Self::is_essential_object(this, child_obj) {
            return;
        }
        let child_entry = Self::get_entry(this, child_obj);
        HeapEntry::set_named_reference(
            parent_entry,
            HeapGraphEdgeType::Weak,
            StringsStorage::get_formatted((*this).names, c"%d".as_ptr(), rt::va!(index)),
            child_entry,
            (*this).generator,
            ReferenceVerification::Verify,
        );
        if field_offset.base.base.base.base.base.has_value() {
            Self::mark_visited_field(this, *optional::<i32>::deref_mut(&raw mut field_offset));
        }
    }

    pub unsafe fn set_data_or_accessor_property_reference(
        this: *mut Self,
        kind: PropertyKind,
        parent_entry: *mut HeapEntry,
        reference_name: Tagged<Name>,
        child_obj: TaggedObject,
        name_format_string: *const i8,
        field_offset: i32,
    ) {
        if matches!(kind, PropertyKind::Accessor) {
            Self::extract_accessor_pair_property(this, parent_entry, reference_name, child_obj, field_offset);
        } else {
            Self::set_property_reference(
                this,
                parent_entry,
                reference_name,
                child_obj,
                name_format_string,
                field_offset,
            );
        }
    }

    pub unsafe fn set_property_reference(
        this: *mut Self,
        parent_entry: *mut HeapEntry,
        reference_name: Tagged<Name>,
        child_obj: TaggedObject,
        name_format_string: *const i8,
        field_offset: i32,
    ) {
        let child_entry = Self::get_entry(this, child_obj);
        if child_entry.is_null() {
            return;
        }
        let type_: HeapGraphEdgeType = if is_symbol_heap_object(reference_name.base)
            || String::length(cast::<Tagged<Name>, Tagged<String>, String, Name>(reference_name).arrow()) > 0
        {
            HeapGraphEdgeType::Property
        } else {
            HeapGraphEdgeType::Internal
        };
        let name: *const i8 = if !name_format_string.is_null() && is_string_heap_object(reference_name.base) {
            StringsStorage::get_formatted(
                (*this).names,
                name_format_string,
                rt::va!(
                    rt::scoped(String::to_c_string(
                        cast::<Tagged<Name>, Tagged<String>, String, Name>(reference_name).arrow(),
                        std::ptr::null_mut::<usize>()
                    ))
                    .0
                    .get()
                ),
            )
        } else {
            StringsStorage::get_name((*this).names, reference_name)
        };
        HeapEntry::set_named_reference(
            parent_entry,
            type_,
            name,
            child_entry,
            (*this).generator,
            ReferenceVerification::Verify,
        );
        Self::mark_visited_field(this, field_offset);
    }

    pub unsafe fn set_root_gc_roots_reference(this: *mut Self) {
        HeapEntry::set_indexed_auto_index_reference(
            HeapSnapshot::root((*this).snapshot),
            HeapGraphEdgeType::Element,
            HeapSnapshot::gc_roots((*this).snapshot),
            (*this).generator,
            ReferenceVerification::Verify,
        );
    }

    pub unsafe fn set_gc_roots_reference(this: *mut Self, root: Root) {
        HeapEntry::set_indexed_auto_index_reference(
            HeapSnapshot::gc_roots((*this).snapshot),
            HeapGraphEdgeType::Element,
            HeapSnapshot::gc_subroot((*this).snapshot, root),
            (*this).generator,
            ReferenceVerification::Verify,
        );
    }

    pub unsafe fn set_gc_subroot_reference(
        this: *mut Self,
        root: Root,
        description: *const i8,
        is_weak: bool,
        child_obj: TaggedObject,
    ) {
        if is_smi_object(child_obj) {
            // TODO(arenevier): if we handle smis here, the snapshot gets 2 to 3 times
            // slower on large heaps. According to perf, The bulk of the extra works
            // happens in TemplateHashMapImpl::Probe method, when tyring to get
            // names->get_formatted("%d / %s", index, description)
            return;
        }
        let child_entry = Self::get_entry(this, child_obj);
        if child_entry.is_null() {
            return;
        }
        let child_heap_obj = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(child_obj);
        let name = Self::get_strong_gc_subroot_name(this, child_heap_obj);
        let edge_type: HeapGraphEdgeType = if is_weak { HeapGraphEdgeType::Weak } else { HeapGraphEdgeType::Internal };
        if !name.is_null() {
            HeapEntry::set_named_reference(
                HeapSnapshot::gc_subroot((*this).snapshot, root),
                edge_type,
                name,
                child_entry,
                (*this).generator,
                ReferenceVerification::Verify,
            );
        } else {
            HeapEntry::set_named_auto_index_reference(
                HeapSnapshot::gc_subroot((*this).snapshot, root),
                edge_type,
                description,
                child_entry,
                (*this).names,
                (*this).generator,
                ReferenceVerification::Verify,
            );
        }
    }

    pub unsafe fn get_strong_gc_subroot_name(this: *mut Self, object: TaggedHeapObject) -> *const i8 {
        if unordered_map::<TaggedHeapObject, *const i8, ObjectHasher, KeyEqualSafe>::empty(
            &raw const (*this).strong_gc_subroot_names,
        ) {
            let isolate = Isolate::from_heap((*this).heap);
            let mut root_index = RootIndex::FIRST_STRONG_OR_READ_ONLY_ROOT;
            while root_index as u16 <= RootIndex::LAST_STRONG_OR_READ_ONLY_ROOT as u16 {
                let mut name = RootsTable::name(root_index);
                let root = Isolate::root(isolate, root_index);
                check!(!is_smi_object(root), c"!IsSmi(root)");
                unordered_map::<TaggedHeapObject, *const i8, ObjectHasher, KeyEqualSafe>::emplace::<
                    *mut TaggedHeapObject,
                    *mut *const i8,
                    TaggedHeapObject,
                    *mut *const i8,
                    TaggedHeapObject,
                    *const i8,
                >(
                    &raw mut (*this).strong_gc_subroot_names,
                    &mut cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(root),
                    &raw mut name,
                );
                inc(&raw mut root_index);
            }
            check!(
                !unordered_map::<TaggedHeapObject, *const i8, ObjectHasher, KeyEqualSafe>::empty(
                    &raw const (*this).strong_gc_subroot_names
                ),
                c"!strong_gc_subroot_names_.empty()"
            );
        }
        let it = unordered_map::<TaggedHeapObject, *const i8, ObjectHasher, KeyEqualSafe>::find_mut(
            &raw mut (*this).strong_gc_subroot_names,
            &raw const object,
        );
        if !crate::lib::unordered_map::eq::<TaggedHeapObject, *const i8>(
            it,
            unordered_map::<TaggedHeapObject, *const i8, ObjectHasher, KeyEqualSafe>::end_mut(
                &raw mut (*this).strong_gc_subroot_names,
            ),
        ) {
            (*it.arrow()).second
        } else {
            std::ptr::null::<i8>()
        }
    }

    pub unsafe fn tag_object(
        this: *mut Self,
        obj: TaggedObject,
        tag: *const i8,
        mut type_: optional<HeapEntryType>,
        overwrite_existing_name: bool,
    ) {
        if Self::is_essential_object(this, obj) {
            let entry = Self::get_entry(this, obj);
            if overwrite_existing_name || *HeapEntry::name(entry).add(0) == 0 {
                HeapEntry::set_name(entry, tag);
            }
            if type_.base.base.base.base.base.has_value() {
                HeapEntry::set_type(entry, *optional::<HeapEntryType>::deref_mut(&raw mut type_));
            }
        }
    }

    pub unsafe fn recursively_tag_constant_pool(
        this: *mut Self,
        obj: TaggedObject,
        tag: *const i8,
        type_: HeapEntryType,
        mut recursion_limit: i32,
    ) {
        recursion_limit = recursion_limit.wrapping_sub(1);
        if is_fixed_array_exact(obj) {
            let arr = cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(obj);
            Self::tag_object(
                this,
                TaggedObject::from_tagged_impl(arr.base.base),
                tag,
                optional::<HeapEntryType>::from_v_ref(type_),
                false,
            );
            if recursion_limit <= 0 {
                return;
            }
            let arr_len =
                *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(arr.arrow() as *const FixedArrayBase));
            for i in 0..arr_len {
                Self::recursively_tag_constant_pool(
                    this,
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        arr.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                    tag,
                    type_,
                    recursion_limit,
                );
            }
        } else if is::<
            TaggedObject,
            CastTraitsImpl<TrustedFixedArray>,
            Object,
            CastTraitsTrustedFixedArray,
            (),
            false,
            (),
            CastTraitsTrustedFixedArray,
            (),
            false,
            (),
            (),
            (),
            (),
        >(obj)
        {
            let arr = trusted_cast::<TaggedObject, Tagged<TrustedFixedArray>, TrustedFixedArray, Object>(obj);
            Self::tag_object(
                this,
                TaggedObject::from_tagged_impl(arr.base.base),
                tag,
                optional::<HeapEntryType>::from_v_ref(type_),
                /* overwrite_existing_name= */ true,
            );
            if recursion_limit <= 0 {
                return;
            }
            let arr_len = *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
                arr.arrow() as *const TrustedFixedArrayBase
            ));
            for i in 0..arr_len {
                Self::recursively_tag_constant_pool(
                    this,
                    TaggedArrayBase::<TrustedFixedArray, Object, TrustedFixedArrayBase>::get(
                        arr.arrow() as *const TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase>,
                        i,
                    ),
                    tag,
                    type_,
                    recursion_limit,
                );
            }
        } else if is_name_dictionary(obj) || is_number_dictionary(obj) {
            Self::tag_object(this, obj, tag, optional::<HeapEntryType>::from_v_ref(type_), false);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContextEnumerator {
    pub base: RootVisitor,
    pub isolate: *mut Isolate,
    pub handler: function<*const __policy_storage, *mut Handle<NativeContext>>,
}

impl NativeContextEnumerator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(NATIVE_CONTEXT_ENUMERATOR_VTABLE);
        function::<*const __policy_storage, *mut Handle<NativeContext>>::destroy(&raw mut (*this).handler);
        RootVisitor::destroy(this as *mut RootVisitor);
    }

    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        handler: *mut function<*const __policy_storage, *mut Handle<NativeContext>>,
    ) -> Self {
        let mut this = Self {
            base: RootVisitor::new(),
            isolate,
            handler: function::<*const __policy_storage, *mut Handle<NativeContext>>::new_copy(handler),
        };
        this.base.vptr = rt::table!(NATIVE_CONTEXT_ENUMERATOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        Self::visit_root_pointers_impl_full_object_slot(this, root, description, start, end);
    }

    #[inline]
    pub unsafe fn visit_compressed_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        Self::visit_root_pointers_impl_off_heap_object_slot(this, root, description, start, end);
    }

    #[inline]
    pub unsafe fn visit_root_pointers_impl_full_object_slot(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.lt(end.base) {
            'next: {
                let o = p.load_with_cage_base(PtrComprCageBase::from_isolate((*this).isolate));
                if !heap_object::is_native_context(o) {
                    break 'next;
                }
                function::<*const __policy_storage, *mut Handle<NativeContext>>::call(
                    &raw const (*this).handler,
                    handle::<Tagged<NativeContext>, NativeContext>(
                        cast::<TaggedObject, Tagged<NativeContext>, NativeContext, Object>(o),
                        (*this).isolate,
                    ),
                );
            }
            SlotBase::<FullObjectSlot, usize, 8>::inc(&raw mut p as *mut SlotBase<FullObjectSlot, usize, 8>);
        }
    }

    #[inline]
    pub unsafe fn visit_root_pointers_impl_off_heap_object_slot(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        let mut p = start;
        while p.base.base.lt(end.base.base) {
            'next: {
                let o = p.base.load_with_cage_base(PtrComprCageBase::from_isolate((*this).isolate));
                if !heap_object::is_native_context(o) {
                    break 'next;
                }
                function::<*const __policy_storage, *mut Handle<NativeContext>>::call(
                    &raw const (*this).handler,
                    handle::<Tagged<NativeContext>, NativeContext>(
                        cast::<TaggedObject, Tagged<NativeContext>, NativeContext, Object>(o),
                        (*this).isolate,
                    ),
                );
            }
            SlotBase::<OffHeapObjectSlot, u32, 4>::inc(&raw mut p as *mut SlotBase<OffHeapObjectSlot, u32, 4>);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContextEnumeratorVtable {
    pub destroy: unsafe fn(*mut NativeContextEnumerator),
    pub delete: unsafe fn(*mut NativeContextEnumerator),
    pub visit_root_pointers: unsafe fn(*mut NativeContextEnumerator, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut NativeContextEnumerator, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut NativeContextEnumerator, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut NativeContextEnumerator, usize, usize),
    pub synchronize: unsafe fn(*mut NativeContextEnumerator, u32),
    pub collector: unsafe fn(*const NativeContextEnumerator) -> i32,
}

impl rt::Destroy for NativeContextEnumerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut NativeContextEnumerator) { NativeContextEnumerator::destroy(this) }
}

pub static NATIVE_CONTEXT_ENUMERATOR_VTABLE: rt::Const<(rt::VTable<NativeContextEnumeratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NativeContextEnumeratorVtable {
            destroy: NativeContextEnumerator::destroy,
            delete: |p0| unsafe {
                NativeContextEnumerator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                NativeContextEnumerator::visit_root_pointers(
                    p0,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::visit_root_pointer(p0 as *mut RootVisitor, Root::from_raw(p1), p2, rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                NativeContextEnumerator::visit_compressed_root_pointers(
                    p0,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

impl V8HeapExplorer {
    /// Modifies heap. Must not be run during heap traversal. Collects a temporary
    /// list of NativeContext objects and their tags. The list may be invalidated
    /// after running GC.
    pub unsafe fn collect_temporary_native_context_tags(ret: *mut VectorContextPair, this: *mut Self) {
        if (*this).native_context_name_resolver.is_null() {
            *ret = VectorContextPair::new();
            return;
        }
        let isolate = Heap::isolate((*this).heap);
        *ret = VectorContextPair::new();
        let _native_context_tags = rt::guard(ret);
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            NativeContextEnumerator,
            enumerator = {
                rt::temp!(t, function<*const __policy_storage, *mut Handle<NativeContext>>);
                function::<*const __policy_storage, *mut Handle<NativeContext>>::construct::<
                    CollectTemporaryNativeContextTagsClosure,
                >(
                    t.p(), CollectTemporaryNativeContextTagsClosure { this_: this, isolate, native_context_tags: ret }
                );
                NativeContextEnumerator::new(isolate, t.live())
            }
        );
        GlobalHandles::iterate_all_roots(Isolate::global_handles(isolate), &raw mut enumerator as *mut RootVisitor);
        TracedHandles::iterate(Isolate::traced_handles(isolate), &raw mut enumerator as *mut RootVisitor);
        core::mem::forget(_native_context_tags);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectTemporaryNativeContextTagsClosure {
    pub this_: *mut V8HeapExplorer,
    pub isolate: *mut Isolate,
    pub native_context_tags: *mut VectorContextPair,
}

#[cfg(not(feature = "libv8.so"))]
impl CollectTemporaryNativeContextTagsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, native_context: DirectHandle<NativeContext>) {
        let context = Utils::to_local_native_context(native_context);
        let mut tag = HeapProfilerContextNameResolver::get_name((*(*this).this_).native_context_name_resolver, context);
        VectorContextPair::emplace_back_context(
            (*this).native_context_tags,
            &mut rt::scoped(Global::<v8_context::Context>::with_isolate(
                (*this).isolate as *mut v8_isolate::Isolate,
                context,
            ))
            .0,
            &raw mut tag,
        );
        PersistentBase::<v8_context::Context>::set_weak(
            &raw mut (*VectorContextPair::back_mut((*this).native_context_tags)).first
                as *mut PersistentBase<v8_context::Context>,
        );
    }
}

rt::forward!(CollectTemporaryNativeContextTagsClosure as CallWithRet<DirectHandle<NativeContext>>: call(this: *const Self, native_context: DirectHandle<NativeContext>) = Self::call);

impl V8HeapExplorer {
    /// Converts the temporary list of NativeContext objects and their tags into
    /// a map that can be used throughout snapshot generation.
    pub unsafe fn make_native_context_tag_map(this: *mut Self, native_context_tags: *mut VectorContextPair) {
        let _scope = rt::scoped(HandleScope::new(Heap::isolate((*this).heap)));
        for pair in rt::each(
            VectorContextPair::begin_mut(native_context_tags).__i,
            VectorContextPair::end_mut(native_context_tags).__i,
        ) {
            if !(*pair).first.base.base.is_empty() {
                // Temporary local.
                let native_context =
                    cast::<Handle<Object>, Handle<NativeContext>, NativeContext, Object>(Utils::open_persistent::<
                        v8_context::Context,
                    >(
                        &raw const (*pair).first as *const PersistentBase<v8_context::Context>,
                    ));
                UnorderedMapNativeContextTagInfo::emplace::<
                    *mut TaggedHeapObject,
                    *mut NativeContextTagInfo,
                    TaggedHeapObject,
                    NativeContextTagInfo,
                    TaggedHeapObject,
                    NativeContextTagInfo,
                >(
                    &raw mut (*this).native_context_tag_map,
                    &mut cast::<Tagged<NativeContext>, TaggedHeapObject, HeapObject, NativeContext>(
                        native_context.deref(),
                    ),
                    &mut NativeContextTagInfo { tag: (*pair).second, postfix: rt::EMPTY.as_ptr() },
                );
                let mut cache =
                    Context::fast_template_instantiations_cache(native_context.arrow().arrow() as *const Context);
                let mut cache_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                    cache.arrow() as *const FixedArrayBase
                ));
                for i in 0..cache_len {
                    let element = <TaggedArrayBase<FixedArray, Object>>::get(
                        cache.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    );
                    if is_heap_object(element) && !is_any_hole(element) {
                        let mut heap_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(element);
                        UnorderedMapNativeContextTagInfo::emplace::<
                            *mut TaggedHeapObject,
                            *mut NativeContextTagInfo,
                            *mut TaggedHeapObject,
                            NativeContextTagInfo,
                            TaggedHeapObject,
                            NativeContextTagInfo,
                        >(
                            &raw mut (*this).native_context_tag_map,
                            &raw mut heap_object,
                            &mut NativeContextTagInfo { tag: (*pair).second, postfix: c"internal cache".as_ptr() },
                        );
                        UnorderedMapNativeContextTagInfo::emplace_native_context_tag_info(
                            &raw mut (*this).native_context_tag_map,
                            &mut Map::prototype(HeapObject::map(heap_object.arrow()).arrow()),
                            &mut NativeContextTagInfo { tag: (*pair).second, postfix: c"prototype".as_ptr() },
                        );
                    }
                }
                <Tagged<FixedArray>>::assign::<Tagged<EphemeronHashTable>, EphemeronHashTable>(
                    &raw mut cache,
                    Context::slow_template_instantiations_cache(native_context.arrow().arrow() as *const Context),
                );
                cache_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                    cache.arrow() as *const FixedArrayBase
                ));
                for i in 0..cache_len {
                    let element = <TaggedArrayBase<FixedArray, Object>>::get(
                        cache.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    );
                    if is_heap_object(element) && !is_any_hole(element) {
                        let mut heap_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(element);
                        UnorderedMapNativeContextTagInfo::emplace::<
                            *mut TaggedHeapObject,
                            *mut NativeContextTagInfo,
                            *mut TaggedHeapObject,
                            NativeContextTagInfo,
                            TaggedHeapObject,
                            NativeContextTagInfo,
                        >(
                            &raw mut (*this).native_context_tag_map,
                            &raw mut heap_object,
                            &mut NativeContextTagInfo { tag: (*pair).second, postfix: c"internal cache".as_ptr() },
                        );
                        UnorderedMapNativeContextTagInfo::emplace_native_context_tag_info(
                            &raw mut (*this).native_context_tag_map,
                            &mut Map::prototype(HeapObject::map(heap_object.arrow()).arrow()),
                            &mut NativeContextTagInfo { tag: (*pair).second, postfix: c"prototype".as_ptr() },
                        );
                    }
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphImpl {
    pub base: EmbedderGraph,
    pub nodes: VectorEmbedderGraphNode,
    pub edges: vector<EmbedderGraphImplEdge, allocator<EmbedderGraphImplEdge>>,
    pub native_size: usize,
}

impl EmbedderGraphImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: EmbedderGraph::new(),
            nodes: VectorEmbedderGraphNode::new(),
            edges: vector::<EmbedderGraphImplEdge, allocator<EmbedderGraphImplEdge>>::new(),
            native_size: 0,
        };
        this.base.vptr = rt::table!(EMBEDDER_GRAPH_IMPL_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(EMBEDDER_GRAPH_IMPL_VTABLE);
        vector::<EmbedderGraphImplEdge, allocator<EmbedderGraphImplEdge>>::destroy(&raw mut (*this).edges);
        VectorEmbedderGraphNode::destroy_2(&raw mut (*this).nodes);
        EmbedderGraph::destroy(this as *mut EmbedderGraph);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphImplEdge {
    pub from: *mut EmbedderGraphNode,
    pub to: *mut EmbedderGraphNode,
    pub name: *const i8,
    pub is_weak: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8NodeImpl {
    pub base: EmbedderGraphNode,
    pub object: TaggedObject,
}

impl V8NodeImpl {
    #[inline]
    pub unsafe fn new(object: TaggedObject) -> Self {
        let mut this = Self { base: EmbedderGraphNode::new(), object };
        this.base.vptr = rt::table!(V8_NODE_IMPL_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn get_object(this: *mut Self) -> TaggedObject { (*this).object }

    /// Node overrides.
    #[inline]
    pub unsafe fn is_embedder_node(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn name(this: *mut Self) -> *const i8 {
        // The name should be retrieved via get_object().
        unreachable!()
    }

    #[inline]
    pub unsafe fn size_in_bytes(this: *mut Self) -> usize {
        // The size should be retrieved via get_object().
        unreachable!()
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8NodeImplVtable {
    pub destroy: unsafe fn(*mut V8NodeImpl),
    pub delete: unsafe fn(*mut V8NodeImpl),
    pub name: unsafe fn(*mut V8NodeImpl) -> *const i8,
    pub size_in_bytes: unsafe fn(*mut V8NodeImpl) -> usize,
    pub wrapper_node: unsafe fn(*mut V8NodeImpl) -> *mut EmbedderGraphNode,
    pub is_root_node: unsafe fn(*mut V8NodeImpl) -> bool,
    pub is_embedder_node: unsafe fn(*mut V8NodeImpl) -> bool,
    pub name_prefix: unsafe fn(*mut V8NodeImpl) -> *const i8,
    pub get_native_object: unsafe fn(*mut V8NodeImpl) -> *mut rt::c_void,
    pub get_detachedness: unsafe fn(*mut V8NodeImpl) -> u8,
    pub get_address: unsafe fn(*mut V8NodeImpl) -> *const rt::c_void,
}

impl V8NodeImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EmbedderGraphNode::destroy(this as *mut EmbedderGraphNode); }
}

#[cfg(not(feature = "libv8.so"))]
pub static V8_NODE_IMPL_VTABLE: rt::Const<(rt::VTable<V8NodeImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: V8NodeImplVtable {
        destroy: V8NodeImpl::destroy,
        delete: |p0| unsafe {
            V8NodeImpl::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        name: V8NodeImpl::name,
        size_in_bytes: V8NodeImpl::size_in_bytes,
        wrapper_node: |p0| unsafe { EmbedderGraphNode::wrapper_node(p0 as *mut EmbedderGraphNode) },
        is_root_node: |p0| unsafe { EmbedderGraphNode::is_root_node(p0 as *mut EmbedderGraphNode) },
        is_embedder_node: V8NodeImpl::is_embedder_node,
        name_prefix: |p0| unsafe { EmbedderGraphNode::name_prefix(p0 as *mut EmbedderGraphNode) },
        get_native_object: |p0| unsafe { EmbedderGraphNode::get_native_object(p0 as *mut EmbedderGraphNode) },
        get_detachedness: |p0| unsafe { EmbedderGraphNode::get_detachedness(p0 as *mut EmbedderGraphNode) as u8 },
        get_address: |p0| unsafe { EmbedderGraphNode::get_address(p0 as *mut EmbedderGraphNode) },
    },
},));

impl EmbedderGraphImpl {
    #[inline]
    pub unsafe fn v8_node(this: *mut Self, value: *const Local<Value>) -> *mut EmbedderGraphNode {
        let data = Local::<Data>::from_local_value(*value);
        Self::v8_node_data(this, &raw const data)
    }

    #[inline]
    pub unsafe fn v8_node_data(this: *mut Self, data: *const Local<Data>) -> *mut EmbedderGraphNode {
        let object = Utils::open_direct_handle_data(Local::<Data>::deref(data));
        Self::add_node(
            this,
            unique_ptr::<EmbedderGraphNode, default_delete<EmbedderGraphNode>>::with_p(rt::new_at(
                rt::operator_new(size_of::<V8NodeImpl>()) as *mut V8NodeImpl,
                V8NodeImpl::new(object.deref_object()),
            )
                as *mut EmbedderGraphNode),
        )
    }

    #[inline]
    pub unsafe fn add_node(
        this: *mut Self,
        mut node: unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>,
    ) -> *mut EmbedderGraphNode {
        let _node = rt::guard(&raw mut node);
        let result = node.get();
        VectorEmbedderGraphNode::push_back(&raw mut (*this).nodes, &raw mut node);
        result
    }

    #[inline]
    pub unsafe fn add_edge(this: *mut Self, from: *mut EmbedderGraphNode, to: *mut EmbedderGraphNode, name: *const i8) {
        vector::<EmbedderGraphImplEdge, allocator<EmbedderGraphImplEdge>>::push_back_move_4(
            &raw mut (*this).edges,
            &mut EmbedderGraphImplEdge { from, to, name, is_weak: false },
        );
    }

    #[inline]
    pub unsafe fn add_weak_edge(
        this: *mut Self,
        from: *mut EmbedderGraphNode,
        to: *mut EmbedderGraphNode,
        name: *const i8,
    ) {
        vector::<EmbedderGraphImplEdge, allocator<EmbedderGraphImplEdge>>::push_back_move_4(
            &raw mut (*this).edges,
            &mut EmbedderGraphImplEdge { from, to, name, is_weak: true },
        );
    }

    #[inline]
    pub unsafe fn add_native_size(this: *mut Self, size: usize) {
        (*this).native_size = (*this).native_size.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn native_size(this: *const Self) -> usize { (*this).native_size }

    #[inline]
    pub unsafe fn nodes(this: *mut Self) -> *const VectorEmbedderGraphNode { &raw const (*this).nodes }

    #[inline]
    pub unsafe fn edges(this: *mut Self) -> *const vector<EmbedderGraphImplEdge, allocator<EmbedderGraphImplEdge>> {
        &raw const (*this).edges
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphImplVtable {
    pub v8_node: unsafe fn(*mut EmbedderGraphImpl, *const Local<Value>) -> *mut EmbedderGraphNode,
    pub v8_node_2: unsafe fn(*mut EmbedderGraphImpl, *const Local<Data>) -> *mut EmbedderGraphNode,
    pub add_node: unsafe fn(*mut EmbedderGraphImpl, usize) -> *mut EmbedderGraphNode,
    pub add_edge: unsafe fn(*mut EmbedderGraphImpl, *mut EmbedderGraphNode, *mut EmbedderGraphNode, *const i8),
    pub add_weak_edge: unsafe fn(*mut EmbedderGraphImpl, *mut EmbedderGraphNode, *mut EmbedderGraphNode, *const i8),
    pub add_native_size: unsafe fn(*mut EmbedderGraphImpl, usize),
    pub destroy: unsafe fn(*mut EmbedderGraphImpl),
    pub delete: unsafe fn(*mut EmbedderGraphImpl),
}

impl rt::Destroy for EmbedderGraphImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut EmbedderGraphImpl) { EmbedderGraphImpl::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static EMBEDDER_GRAPH_IMPL_VTABLE: rt::Const<(rt::VTable<EmbedderGraphImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderGraphImplVtable {
            v8_node: EmbedderGraphImpl::v8_node,
            v8_node_2: EmbedderGraphImpl::v8_node_data,
            add_node: |p0, p1| unsafe { EmbedderGraphImpl::add_node(p0, rt::same_bytes(p1)) },
            add_edge: EmbedderGraphImpl::add_edge,
            add_weak_edge: EmbedderGraphImpl::add_weak_edge,
            add_native_size: EmbedderGraphImpl::add_native_size,
            destroy: EmbedderGraphImpl::destroy,
            delete: |p0| unsafe {
                EmbedderGraphImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphEntriesAllocator {
    pub base: HeapEntriesAllocator,
    pub snapshot: *mut HeapSnapshot,
    pub names: *mut StringsStorage,
    pub heap_object_map: *mut HeapObjectsMap,
}

impl EmbedderGraphEntriesAllocator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapEntriesAllocator::destroy(this as *mut HeapEntriesAllocator); }

    #[inline]
    pub unsafe fn new(snapshot: *mut HeapSnapshot) -> Self {
        let mut this = Self {
            base: HeapEntriesAllocator::new(),
            snapshot,
            names: std::ptr::null_mut::<StringsStorage>(),
            heap_object_map: std::ptr::null_mut::<HeapObjectsMap>(),
        };
        this.base.vptr = rt::table!(EMBEDDER_GRAPH_ENTRIES_ALLOCATOR_VTABLE);
        this.names = HeapProfiler::names(HeapSnapshot::profiler(this.snapshot));
        this.heap_object_map = HeapProfiler::heap_object_map(HeapSnapshot::profiler(this.snapshot));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphEntriesAllocatorVtable {
    pub destroy: unsafe fn(*mut EmbedderGraphEntriesAllocator),
    pub delete: unsafe fn(*mut EmbedderGraphEntriesAllocator),
    pub allocate_entry: unsafe fn(*mut EmbedderGraphEntriesAllocator, *mut rt::c_void) -> *mut HeapEntry,
    pub allocate_entry_2: unsafe fn(*mut EmbedderGraphEntriesAllocator, usize) -> *mut HeapEntry,
}

pub static EMBEDDER_GRAPH_ENTRIES_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<EmbedderGraphEntriesAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderGraphEntriesAllocatorVtable {
            destroy: EmbedderGraphEntriesAllocator::destroy,
            delete: |p0| unsafe {
                EmbedderGraphEntriesAllocator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            allocate_entry: EmbedderGraphEntriesAllocator::allocate_entry,
            allocate_entry_2: |p0, p1| unsafe {
                EmbedderGraphEntriesAllocator::allocate_entry_smi(p0, rt::same_bytes(p1))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn embedder_graph_node_name(names: *mut StringsStorage, node: *mut EmbedderGraphNode) -> *const i8 {
    let prefix = EmbedderGraphNode::dyn_name_prefix(node);
    if !prefix.is_null() {
        StringsStorage::get_formatted(names, c"%s %s".as_ptr(), rt::va!(prefix, EmbedderGraphNode::name(node)))
    } else {
        StringsStorage::get_copy(names, EmbedderGraphNode::name(node))
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn embedder_graph_node_type(node: *mut EmbedderGraphNode) -> HeapEntryType {
    if EmbedderGraphNode::dyn_is_root_node(node) { HeapEntryType::Synthetic } else { HeapEntryType::Native }
}

impl HeapSnapshotGenerator {
    /// Merges the names of an embedder node and its wrapper node.
    /// If the wrapper node name contains a tag suffix (part after '/') then the
    /// result is the embedder node name concatenated with the tag suffix.
    /// Otherwise, the result is the embedder node name.
    pub unsafe fn merge_names(
        names: *mut StringsStorage,
        embedder_name: *const i8,
        wrapper_name: *const i8,
    ) -> *const i8 {
        let suffix = strchr_str(wrapper_name, b'/' as i32);
        if !suffix.is_null() {
            StringsStorage::get_formatted(names, c"%s %s".as_ptr(), rt::va!(embedder_name, suffix))
        } else {
            embedder_name
        }
    }

    pub unsafe fn create_ephemeron_edges(
        this: *mut Self,
        table_entry: *mut HeapEntry,
        key_entry: *mut HeapEntry,
        value_entry: *mut HeapEntry,
    ) {
        let edge_name = StringsStorage::get_formatted(
            (*this).names,
            c"part of key (%s @%u) -> value (%s @%u) pair in WeakMap (table @%u)".as_ptr(),
            rt::va!(
                HeapEntry::name(key_entry),
                HeapEntry::id(key_entry),
                HeapEntry::name(value_entry),
                HeapEntry::id(value_entry),
                HeapEntry::id(table_entry)
            ),
        );
        HeapEntry::set_named_auto_index_reference(
            key_entry,
            HeapGraphEdgeType::Internal,
            edge_name,
            value_entry,
            (*this).names,
            this,
            ReferenceVerification::Ephemeron,
        );
        HeapEntry::set_named_auto_index_reference(
            table_entry,
            HeapGraphEdgeType::Internal,
            edge_name,
            value_entry,
            (*this).names,
            this,
            ReferenceVerification::Ephemeron,
        );
    }
}

impl EmbedderGraphEntriesAllocator {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn allocate_entry(this: *mut Self, ptr: *mut rt::c_void) -> *mut HeapEntry {
        let node = ptr as *mut EmbedderGraphNode;
        let size = EmbedderGraphNode::size_in_bytes(node);
        let mut lookup_address = EmbedderGraphNode::dyn_get_native_object(node) as usize;
        let mut accessed = MarkEntryAccessed::Yes;
        let mut is_native_object = IsNativeObject::No;
        if lookup_address == 0 {
            // If there is not a native object associated with this embedder object,
            // then request the address of the embedder object.
            lookup_address = EmbedderGraphNode::get_address(node) as usize;
            is_native_object = IsNativeObject::Yes;
        }
        if lookup_address == 0 {
            // If the Node implementation did not provide either a native address or an
            // embedder address, then use the address of the Node itself for the lookup.
            // In this case, we'll set the "accessed" flag on the newly created
            // HeapEntry to false, to indicate that this entry should not persist for
            // future snapshots.
            lookup_address = node as usize;
            accessed = MarkEntryAccessed::No;
        }
        let id =
            HeapObjectsMap::find_or_add_entry((*this).heap_object_map, lookup_address, 0, accessed, is_native_object);
        let mut name = embedder_graph_node_name((*this).names, node);
        if strcmp(name, c"Window".as_ptr()) == 0 {
            // The name "Window" is confusing in the heap snapshot, as many JS objects
            // also have this name. To clearly mark the oilpan object, we append "
            // (cppgc)" to the name.
            // Note that the string "Window" that arrives here originates from generated
            // bindings code, so even though it is not nice to change the name here,
            // changing the name somewhere else is more complex.
            name = c"Window (cppgc)".as_ptr();
        }
        let heap_entry = HeapSnapshot::add_entry(
            (*this).snapshot,
            embedder_graph_node_type(node),
            name,
            id,
            size as i32 as usize,
            0,
        );
        HeapEntry::set_detachedness(heap_entry, EmbedderGraphNode::get_detachedness(node));
        heap_entry
    }

    pub unsafe fn allocate_entry_smi(this: *mut Self, smi: TaggedSmi) -> *mut HeapEntry {
        std::ptr::null_mut::<HeapEntry>()
    }
}

impl NativeObjectsExplorer {
    pub unsafe fn construct(
        this: *mut Self,
        snapshot: *mut HeapSnapshot,
        progress: *mut SnapshottingProgressReportingInterface,
    ) {
        (*this).isolate =
            Isolate::from_heap(HeapObjectsMap::heap(HeapProfiler::heap_object_map(HeapSnapshot::profiler(snapshot))));
        (*this).snapshot = snapshot;
        (*this).names = HeapProfiler::names(HeapSnapshot::profiler((*this).snapshot));
        (*this).heap_object_map = HeapProfiler::heap_object_map(HeapSnapshot::profiler((*this).snapshot));
        (*this).embedder_graph_entries_allocator =
            unique_ptr::<HeapEntriesAllocator, default_delete<HeapEntriesAllocator>>::with_p(rt::new_at(
                rt::operator_new(size_of::<EmbedderGraphEntriesAllocator>()) as *mut EmbedderGraphEntriesAllocator,
                EmbedderGraphEntriesAllocator::new(snapshot),
            )
                as *mut HeapEntriesAllocator);
        (*this).generator = std::ptr::null_mut::<HeapSnapshotGenerator>();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn merge_node_into_entry(
        this: *mut Self,
        entry: *mut HeapEntry,
        original_node: *mut EmbedderGraphNode,
        wrapper_node: *mut EmbedderGraphNode,
    ) {
        // The wrapper node may be an embedder node (for testing purposes) or a V8
        // node (production code).
        if !EmbedderGraphNode::dyn_is_embedder_node(wrapper_node) {
            // For V8 nodes only we can add a lookup.
            let v8_node = wrapper_node as *mut V8NodeImpl;
            let object = V8NodeImpl::get_object(v8_node);
            if !EmbedderGraphNode::dyn_get_native_object(original_node).is_null() {
                let heap_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object);
                HeapObjectsMap::add_merged_native_entry(
                    (*this).heap_object_map,
                    EmbedderGraphNode::dyn_get_native_object(original_node),
                    heap_object.address(),
                );
            }
        }
        HeapEntry::set_detachedness(entry, EmbedderGraphNode::get_detachedness(original_node));
        HeapEntry::set_name(
            entry,
            HeapSnapshotGenerator::merge_names(
                (*this).names,
                embedder_graph_node_name((*this).names, original_node),
                HeapEntry::name(entry),
            ),
        );
        HeapEntry::set_type(entry, embedder_graph_node_type(original_node));
        HeapEntry::add_self_size(entry, EmbedderGraphNode::size_in_bytes(original_node));
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns an entry for a given node, where node may be a V8 node or an
    /// embedder node. Returns the coresponding wrapper node if present.
    pub unsafe fn entry_for_embedder_graph_node(this: *mut Self, mut node: *mut EmbedderGraphNode) -> *mut HeapEntry {
        // Return the entry for the wrapper node if present.
        if !EmbedderGraphNode::dyn_wrapper_node(node).is_null() {
            node = EmbedderGraphNode::dyn_wrapper_node(node);
        }
        // Node is EmbedderNode.
        if EmbedderGraphNode::dyn_is_embedder_node(node) {
            return HeapSnapshotGenerator::find_or_add_entry(
                (*this).generator,
                node as *mut rt::c_void,
                (*this).embedder_graph_entries_allocator.get(),
            );
        }
        // Node is V8NodeImpl.
        let object = V8NodeImpl::get_object(node as *mut V8NodeImpl);
        if is_smi_object(object) {
            return std::ptr::null_mut::<HeapEntry>();
        }
        let entry = HeapSnapshotGenerator::find_entry(
            (*this).generator,
            cast::<TaggedObject, TaggedObject, Object, Object>(object).base.ptr() as *mut rt::c_void,
        );
        entry
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn iterate_and_extract_references(this: *mut Self, generator: *mut HeapSnapshotGenerator) -> bool {
        (*this).generator = generator;
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        // Native objects can be replaced while their JS wrapper survives.
        // Rebuild these associations each snapshot instead of retaining
        // stale native addresses for live wrapper entries.
        HeapObjectsMap::clear_merged_native_entries((*this).heap_object_map);
        {
            rt::temp!(t, FlatHashSetJSObject);
            CppGraphBuilder::run(
                CppHeap::from(Heap::cpp_heap(Isolate::heap_mut((*this).isolate))),
                (*this).generator,
                {
                    HeapSnapshotGenerator::take_cpp_heap_wrappers(t.p(), (*this).generator);
                    t.live()
                },
            );
        }
        if V8_FLAGS.heap_profiler_use_embedder_graph.to_bool()
            && HeapProfiler::has_build_embedder_graph_callback(HeapSnapshot::profiler((*this).snapshot))
        {
            rt::scoped!(EmbedderGraphImpl, graph = EmbedderGraphImpl::new());
            HeapProfiler::build_embedder_graph(
                HeapSnapshot::profiler((*this).snapshot),
                (*this).isolate,
                &raw mut graph as *mut EmbedderGraph,
            );
            let range = EmbedderGraphImpl::nodes(&raw mut graph);
            for node in rt::each(VectorEmbedderGraphNode::begin(range).__i, VectorEmbedderGraphNode::end(range).__i) {
                // Only add embedder nodes as V8 nodes have been added already by the
                // V8HeapExplorer.
                if !EmbedderGraphNode::dyn_is_embedder_node((*node).arrow()) {
                    continue;
                }
                let entry = Self::entry_for_embedder_graph_node(this, (*node).get());
                if !entry.is_null() {
                    if EmbedderGraphNode::dyn_is_root_node((*node).arrow()) {
                        HeapEntry::set_indexed_auto_index_reference(
                            HeapSnapshot::gc_roots((*this).snapshot),
                            HeapGraphEdgeType::Element,
                            entry,
                            (*this).generator,
                            ReferenceVerification::OffHeapPointer,
                        );
                    }
                    if !EmbedderGraphNode::dyn_wrapper_node((*node).arrow()).is_null() {
                        Self::merge_node_into_entry(
                            this,
                            entry,
                            (*node).get(),
                            EmbedderGraphNode::dyn_wrapper_node((*node).arrow()),
                        );
                    }
                }
            }
            // Fill edges of the graph.
            let range_2 = EmbedderGraphImpl::edges(&raw mut graph);
            for edge in rt::each(
                vector::<EmbedderGraphImplEdge, allocator<EmbedderGraphImplEdge>>::begin(range_2).__i,
                vector::<EmbedderGraphImplEdge, allocator<EmbedderGraphImplEdge>>::end(range_2).__i,
            ) {
                // |from| and |to| can be nullptr if the corresponding node is a V8 node
                // pointing to a Smi.
                let from = Self::entry_for_embedder_graph_node(this, (*edge).from);
                if from.is_null() {
                    continue;
                }
                let to = Self::entry_for_embedder_graph_node(this, (*edge).to);
                if to.is_null() {
                    continue;
                }
                if (*edge).is_weak {
                    if (*edge).name.is_null() {
                        // Unlike Element the edge type Weak requires a name, so we use
                        // set_named_auto_index_reference here to create a name for the index.
                        HeapEntry::set_named_auto_index_reference(
                            from,
                            HeapGraphEdgeType::Weak,
                            std::ptr::null::<i8>(),
                            to,
                            (*this).names,
                            (*this).generator,
                            ReferenceVerification::OffHeapPointer,
                        );
                    } else {
                        HeapEntry::set_named_reference(
                            from,
                            HeapGraphEdgeType::Weak,
                            StringsStorage::get_copy((*this).names, (*edge).name),
                            to,
                            (*this).generator,
                            ReferenceVerification::OffHeapPointer,
                        );
                    }
                } else if (*edge).name.is_null() {
                    HeapEntry::set_indexed_auto_index_reference(
                        from,
                        HeapGraphEdgeType::Element,
                        to,
                        (*this).generator,
                        ReferenceVerification::OffHeapPointer,
                    );
                } else {
                    HeapEntry::set_named_reference(
                        from,
                        HeapGraphEdgeType::Internal,
                        StringsStorage::get_copy((*this).names, (*edge).name),
                        to,
                        (*this).generator,
                        ReferenceVerification::OffHeapPointer,
                    );
                }
            }
            HeapSnapshot::set_extra_native_bytes((*this).snapshot, EmbedderGraphImpl::native_size(&raw const graph));
        }
        (*this).generator = std::ptr::null_mut::<HeapSnapshotGenerator>();
        true
    }
}

impl HeapSnapshotGenerator {
    pub unsafe fn construct(
        this: *mut Self,
        snapshot: *mut HeapSnapshot,
        control: *mut ActivityControl,
        resolver: *mut HeapProfilerContextNameResolver,
        heap: *mut Heap,
        stack_state: EmbedderStackState,
    ) {
        *(this as *mut SnapshottingProgressReportingInterface) = SnapshottingProgressReportingInterface::new();
        (*this).base.vptr = rt::table!(HEAP_SNAPSHOT_GENERATOR_VTABLE);
        (*this).snapshot = snapshot;
        (*this).heap_object_map = HeapProfiler::heap_object_map(HeapSnapshot::profiler(snapshot));
        (*this).names = HeapProfiler::names(HeapSnapshot::profiler(snapshot));
        (*this).control = control;
        V8HeapExplorer::construct(
            &raw mut (*this).v8_heap_explorer,
            (*this).snapshot,
            this as *mut SnapshottingProgressReportingInterface,
            resolver,
        );
        NativeObjectsExplorer::construct(
            &raw mut (*this).dom_explorer,
            (*this).snapshot,
            this as *mut SnapshottingProgressReportingInterface,
        );
        HashMap::construct(
            &raw mut (*this).entries_map,
            DEFAULT_HASH_MAP_CAPACITY,
            rt::zeroed!(DefaultAllocationPolicy),
        );
        (*this).smis_map = FlatHashMapHeapEntryI32::new();
        (*this).int_entries = FlatHashMapHeapEntryI32::new();
        (*this).bool_entries = [std::ptr::null_mut::<HeapEntry>(), std::ptr::null_mut::<HeapEntry>()];
        (*this).string_entries = FlatHashMapHeapEntryString::new();
        (*this).heap = heap;
        (*this).stack_state = stack_state;
        (*this).cpp_heap_wrappers = FlatHashSetJSObject::new();
    }

    pub unsafe fn find_or_create_int_entry(this: *mut Self, value: i32) -> *mut HeapEntry {
        let entry =
            raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<i32, *mut HeapEntry>>>::index_flat_hash_map_policy_2::<i32>(
                &raw mut (*this).int_entries.base,
                &raw const value,
            );
        if (*entry).is_null() {
            let value_entry = HeapSnapshot::add_entry(
                (*this).snapshot,
                HeapEntryType::String,
                StringsStorage::get_formatted((*this).names, c"%d".as_ptr(), rt::va!(value)),
                HeapObjectsMap::get_next_id((*this).heap_object_map),
                0,
                0,
            );
            *entry = HeapSnapshot::add_entry(
                (*this).snapshot,
                HeapEntryType::HeapNumber,
                c"int".as_ptr(),
                HeapObjectsMap::get_next_id((*this).heap_object_map),
                0,
                0,
            );
            HeapEntry::set_named_reference(
                *entry,
                HeapGraphEdgeType::Internal,
                c"value".as_ptr(),
                value_entry,
                this,
                ReferenceVerification::Verify,
            );
        }
        *entry
    }

    pub unsafe fn find_or_create_bool_entry(this: *mut Self, value: bool) -> *mut HeapEntry {
        let entry =
            (&raw mut (*this).bool_entries as *mut *mut HeapEntry).offset(if value { 1i32 } else { 0i32 } as isize);
        if (*entry).is_null() {
            let value_entry = HeapSnapshot::add_entry(
                (*this).snapshot,
                HeapEntryType::String,
                if value { c"true".as_ptr() } else { c"false".as_ptr() },
                HeapObjectsMap::get_next_id((*this).heap_object_map),
                0,
                0,
            );
            *entry = HeapSnapshot::add_entry(
                (*this).snapshot,
                HeapEntryType::HeapNumber,
                c"bool".as_ptr(),
                HeapObjectsMap::get_next_id((*this).heap_object_map),
                0,
                0,
            );
            HeapEntry::set_named_reference(
                *entry,
                HeapGraphEdgeType::Internal,
                c"value".as_ptr(),
                value_entry,
                this,
                ReferenceVerification::Verify,
            );
        }
        *entry
    }

    pub unsafe fn find_or_create_string_entry(this: *mut Self, string: *const i8) -> *mut HeapEntry {
        let entry =
            raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<string, *mut HeapEntry>>>::index_flat_hash_map_policy_str(
                &raw mut (*this).string_entries.base,
                &raw const string,
            );
        if (*entry).is_null() {
            *entry = HeapSnapshot::add_entry(
                (*this).snapshot,
                HeapEntryType::String,
                StringsStorage::get_copy((*this).names, string),
                HeapObjectsMap::get_next_id((*this).heap_object_map),
                0,
                0,
            );
        }
        *entry
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullContextForSnapshotScope {
    pub isolate: *mut Isolate,
    pub prev: Tagged<Context>,
}

impl NullContextForSnapshotScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { isolate, prev: Isolate::context(isolate) };
        Isolate::set_context(this.isolate, <Tagged<Context>>::new());
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Isolate::set_context((*this).isolate, (*this).prev); }
}

impl rt::Destroy for NullContextForSnapshotScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NullContextForSnapshotScope) { NullContextForSnapshotScope::destroy(this) }
}

impl HeapSnapshotGenerator {
    pub unsafe fn generate_snapshot(this: *mut Self) -> bool {
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::start(&raw mut timer);
        let isolate = Heap::isolate((*this).heap);
        rt::object!(
            scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                isolate,
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        rt::object!(
            VectorContextPair,
            temporary_native_context_tags =
                V8HeapExplorer::collect_temporary_native_context_tags(&raw mut (*this).v8_heap_explorer)
        );
        rt::object!(
            stack_scope = EmbedderStackStateScope::construct(
                (*this).heap,
                EmbedderStackStateOrigin::ImplicitThroughTask,
                (*this).stack_state
            )
        );
        Heap::collect_all_available_garbage((*this).heap, GarbageCollectionReason::HeapProfiler);
        Heap::complete_sweeping_full((*this).heap, CompleteSweepingReason::HeapSnapshot);
        // No allocation that could trigger GC from here onwards. We cannot use a
        // DisallowGarbageCollection scope as the HeapObjectIterator used during
        // snapshot creation enters a safepoint as well. However, in practice we
        // already enter a safepoint above so that should never trigger a GC.
        let _null_context_scope = rt::scoped(NullContextForSnapshotScope::new(isolate));
        V8HeapExplorer::make_native_context_tag_map(&raw mut (*this).v8_heap_explorer, temporary_native_context_tags);
        Self::init_progress_counter(this);
        HeapSnapshot::add_synthetic_root_entries((*this).snapshot);
        V8HeapExplorer::populate_line_ends(&raw mut (*this).v8_heap_explorer);
        V8HeapExplorer::record_script_sources(&raw mut (*this).v8_heap_explorer);
        if !Self::fill_references(this) {
            return false;
        }
        HeapSnapshot::fill_children((*this).snapshot);
        HeapSnapshot::remember_last_js_object_id((*this).snapshot);
        (*this).progress_counter = (*this).progress_total;
        if V8_FLAGS.profile_heap_snapshot.to_bool() {
            OS::print_error(
                c"[Heap snapshot took %0.3f ms]\n".as_ptr(),
                rt::va!(TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer))),
            );
        }
        ElapsedTimer::stop(&raw mut timer);
        if !Self::progress_report(this, true) {
            return false;
        }
        true
    }

    pub unsafe fn generate_snapshot_after_gc(this: *mut Self) -> bool {
        // Same as above, but no allocations, no GC run, and no progress report.
        rt::object!(
            scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                Heap::isolate((*this).heap),
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        // There is short gap between leaving the GC's safepoint and entering the
        // snapshot's safepoint above. It is necessary to not only complete sweeping,
        // but also ensure that linear allocation areas are iterable.
        Heap::make_heap_iterable((*this).heap, CompleteSweepingReason::HeapSnapshot);
        rt::object!(
            VectorContextPair,
            temporary_native_context_tags =
                V8HeapExplorer::collect_temporary_native_context_tags(&raw mut (*this).v8_heap_explorer)
        );
        let _null_context_scope = rt::scoped(NullContextForSnapshotScope::new(Heap::isolate((*this).heap)));
        V8HeapExplorer::make_native_context_tag_map(&raw mut (*this).v8_heap_explorer, temporary_native_context_tags);
        HeapSnapshot::add_synthetic_root_entries((*this).snapshot);
        V8HeapExplorer::populate_line_ends(&raw mut (*this).v8_heap_explorer);
        V8HeapExplorer::record_script_sources(&raw mut (*this).v8_heap_explorer);
        if !Self::fill_references(this) {
            return false;
        }
        HeapSnapshot::fill_children((*this).snapshot);
        HeapSnapshot::remember_last_js_object_id((*this).snapshot);
        true
    }

    pub unsafe fn progress_step(this: *mut Self) {
        // Only increment the progress_counter until
        // equal to progress_total -1 == progress_counter.
        // This ensures that intermediate progress_report calls will never signal
        // that the work is finished (i.e. progress_counter == progress_total).
        // Only the forced progress_report() at the end of generate_snapshot() should,
        // after setting progress_counter = progress_total, signal that the
        // work is finished because signalling finished twice
        // breaks the DevTools frontend.
        if !(*this).control.is_null() && (*this).progress_total > (*this).progress_counter.wrapping_add(1) {
            (*this).progress_counter = (*this).progress_counter.wrapping_add(1);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn progress_report(this: *mut Self, force: bool) -> bool {
        let progress_report_granularity: i32 = 10000;
        if !(*this).control.is_null() && (force || (*this).progress_counter % progress_report_granularity as u32 == 0) {
            return matches!(
                ActivityControl::report_progress_value(
                    (*this).control,
                    (*this).progress_counter,
                    (*this).progress_total
                ),
                ControlOption::Continue
            );
        }
        true
    }

    pub unsafe fn init_progress_counter(this: *mut Self) {
        if (*this).control.is_null() {
            return;
        }
        (*this).progress_total = V8HeapExplorer::estimate_objects_count(&raw mut (*this).v8_heap_explorer);
        (*this).progress_counter = 0;
    }

    pub unsafe fn fill_references(this: *mut Self) -> bool {
        V8HeapExplorer::iterate_and_extract_references(&raw mut (*this).v8_heap_explorer, this)
            && NativeObjectsExplorer::iterate_and_extract_references(&raw mut (*this).dom_explorer, this)
    }
}

impl HeapSnapshotJSONSerializer {
    pub unsafe fn string_hash(string: *const rt::c_void) -> u32 {
        let s = string as *const i8;
        let len = rt::strlen(s) as i32;
        StringHasher::hash_sequential_string_i8(
            s,
            len as u32,
            HashSeed::default(),
            std::ptr::null_mut::<optional<bool>>(),
        )
    }

    pub unsafe fn to_node_index(this: *mut Self, e: *const HeapEntry) -> i32 {
        Self::to_node_index_i32(this, HeapEntry::index(e))
    }

    pub unsafe fn to_node_index_i32(this: *mut Self, entry_index: i32) -> i32 {
        entry_index.wrapping_mul(if (*this).trace_function_count != 0 {
            *NODE_FIELDS_COUNT_WITH_TRACE_NODE_ID.p()
        } else {
            *NODE_FIELDS_COUNT_WITHOUT_TRACE_NODE_ID.p()
        })
    }
}

/// type, name, id, self_size, edge_count, trace_node_id, detachedness.
pub static NODE_FIELDS_COUNT_WITH_TRACE_NODE_ID: rt::Const<i32> = rt::Const::new(7);

pub static NODE_FIELDS_COUNT_WITHOUT_TRACE_NODE_ID: rt::Const<i32> = rt::Const::new(6);

impl HeapSnapshotJSONSerializer {
    pub unsafe fn serialize(this: *mut Self, stream: *mut OutputStream) {
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::start(&raw mut timer);
        (*this).writer = rt::new_at(
            rt::operator_new(size_of::<OutputStreamWriter>()) as *mut OutputStreamWriter,
            OutputStreamWriter::new(stream),
        );
        (*this).trace_function_count = 0;
        let tracker = HeapProfiler::allocation_tracker(HeapSnapshot::profiler((*this).snapshot));
        if !tracker.is_null() {
            (*this).trace_function_count = vector::<
                *mut AllocationTrackerFunctionInfo,
                allocator<*mut AllocationTrackerFunctionInfo>,
            >::size(AllocationTracker::function_info_list(tracker)) as u32;
        }
        Self::serialize_impl(this);
        if !(*this).writer.is_null() {
            OutputStreamWriter::destroy((*this).writer);
            rt::operator_delete((*this).writer as *mut rt::c_void);
        }
        (*this).writer = std::ptr::null_mut::<OutputStreamWriter>();
        if V8_FLAGS.profile_heap_snapshot.to_bool() {
            OS::print_error(
                c"[Serialization of heap snapshot took %0.3f ms]\n".as_ptr(),
                rt::va!(TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer))),
            );
        }
        ElapsedTimer::stop(&raw mut timer);
    }

    pub unsafe fn serialize_impl(this: *mut Self) {
        OutputStreamWriter::add_character((*this).writer, b'{' as i8);
        OutputStreamWriter::add_string((*this).writer, c"\"snapshot\":{".as_ptr());
        Self::serialize_snapshot(this);
        if OutputStreamWriter::aborted((*this).writer) {
            return;
        }
        OutputStreamWriter::add_string((*this).writer, c"},\n".as_ptr());
        OutputStreamWriter::add_string((*this).writer, c"\"nodes\":[".as_ptr());
        Self::serialize_nodes(this);
        if OutputStreamWriter::aborted((*this).writer) {
            return;
        }
        OutputStreamWriter::add_string((*this).writer, c"],\n".as_ptr());
        OutputStreamWriter::add_string((*this).writer, c"\"edges\":[".as_ptr());
        Self::serialize_edges(this);
        if OutputStreamWriter::aborted((*this).writer) {
            return;
        }
        OutputStreamWriter::add_string((*this).writer, c"],\n".as_ptr());
        OutputStreamWriter::add_string((*this).writer, c"\"trace_function_infos\":[".as_ptr());
        Self::serialize_trace_node_infos(this);
        if OutputStreamWriter::aborted((*this).writer) {
            return;
        }
        OutputStreamWriter::add_string((*this).writer, c"],\n".as_ptr());
        OutputStreamWriter::add_string((*this).writer, c"\"trace_tree\":[".as_ptr());
        Self::serialize_trace_tree(this);
        if OutputStreamWriter::aborted((*this).writer) {
            return;
        }
        OutputStreamWriter::add_string((*this).writer, c"],\n".as_ptr());
        OutputStreamWriter::add_string((*this).writer, c"\"samples\":[".as_ptr());
        Self::serialize_samples(this);
        if OutputStreamWriter::aborted((*this).writer) {
            return;
        }
        OutputStreamWriter::add_string((*this).writer, c"],\n".as_ptr());
        OutputStreamWriter::add_string((*this).writer, c"\"locations\":[".as_ptr());
        Self::serialize_locations(this);
        if OutputStreamWriter::aborted((*this).writer) {
            return;
        }
        OutputStreamWriter::add_string((*this).writer, c"],\n".as_ptr());
        OutputStreamWriter::add_string((*this).writer, c"\"scopes\":[".as_ptr());
        Self::serialize_scopes(this);
        if OutputStreamWriter::aborted((*this).writer) {
            return;
        }
        OutputStreamWriter::add_string((*this).writer, c"],\n".as_ptr());
        OutputStreamWriter::add_string((*this).writer, c"\"scope_context_vars\":[".as_ptr());
        Self::serialize_scope_context_vars(this);
        if OutputStreamWriter::aborted((*this).writer) {
            return;
        }
        OutputStreamWriter::add_string((*this).writer, c"],\n".as_ptr());
        OutputStreamWriter::add_string((*this).writer, c"\"scope_uses\":[".as_ptr());
        Self::serialize_scope_uses(this);
        if OutputStreamWriter::aborted((*this).writer) {
            return;
        }
        OutputStreamWriter::add_string((*this).writer, c"],\n".as_ptr());
        OutputStreamWriter::add_string((*this).writer, c"\"strings\":[".as_ptr());
        Self::serialize_strings(this);
        if OutputStreamWriter::aborted((*this).writer) {
            return;
        }
        OutputStreamWriter::add_character((*this).writer, b']' as i8);
        OutputStreamWriter::add_character((*this).writer, b'}' as i8);
        OutputStreamWriter::finalize((*this).writer);
    }

    pub unsafe fn get_string_id(this: *mut Self, s: *const i8) -> i32 {
        let cache_entry = TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::lookup_or_insert(
            &raw mut (*this).strings.base,
            &(s as *mut rt::c_void),
            Self::string_hash(s as *const rt::c_void),
        );
        if (*cache_entry).value.is_null() {
            let v = (*this).next_string_id;
            (*this).next_string_id = v.wrapping_add(1);
            (*cache_entry).value = v as usize as *mut rt::c_void;
        }
        (*cache_entry).value as usize as i32
    }

    pub unsafe fn serialize_edge(this: *mut Self, edge: *mut HeapGraphEdge, first_edge: bool) {
        let edge_name_or_index: i32 = if matches!(HeapGraphEdge::type_(edge), HeapGraphEdgeType::Element)
            || matches!(HeapGraphEdge::type_(edge), HeapGraphEdgeType::Hidden)
        {
            HeapGraphEdge::index(edge)
        } else {
            Self::get_string_id(this, HeapGraphEdge::name(edge))
        };
        if !first_edge {
            OutputStreamWriter::add_character((*this).writer, b',' as i8);
        }
        OutputStreamWriter::add_number::<i32>((*this).writer, HeapGraphEdge::type_(edge) as i32);
        OutputStreamWriter::add_character((*this).writer, b',' as i8);
        OutputStreamWriter::add_number::<i32>((*this).writer, edge_name_or_index);
        OutputStreamWriter::add_character((*this).writer, b',' as i8);
        OutputStreamWriter::add_number::<i32>((*this).writer, Self::to_node_index(this, HeapGraphEdge::to(edge)));
    }

    pub unsafe fn serialize_edges(this: *mut Self) {
        let edges = HeapSnapshot::children((*this).snapshot)
            as *const vector<*mut HeapGraphEdge, allocator<*mut HeapGraphEdge>>;
        let mut i: usize = 0;
        while i < vector::<*mut HeapGraphEdge, allocator<*mut HeapGraphEdge>>::size(edges) {
            Self::serialize_edge(
                this,
                *vector::<*mut HeapGraphEdge, allocator<*mut HeapGraphEdge>>::index(edges, i),
                i == 0,
            );
            if OutputStreamWriter::aborted((*this).writer) {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn serialize_node(this: *mut Self, entry: *const HeapEntry) {
        if Self::to_node_index(this, entry) != 0 {
            OutputStreamWriter::add_character((*this).writer, b',' as i8);
        }
        OutputStreamWriter::add_number::<i32>((*this).writer, HeapEntry::type_(entry) as i32);
        OutputStreamWriter::add_character((*this).writer, b',' as i8);
        OutputStreamWriter::add_number::<i32>((*this).writer, Self::get_string_id(this, HeapEntry::name(entry)));
        OutputStreamWriter::add_character((*this).writer, b',' as i8);
        OutputStreamWriter::add_number::<u32>((*this).writer, HeapEntry::id(entry));
        OutputStreamWriter::add_character((*this).writer, b',' as i8);
        OutputStreamWriter::add_number::<usize>((*this).writer, HeapEntry::self_size(entry));
        OutputStreamWriter::add_character((*this).writer, b',' as i8);
        OutputStreamWriter::add_number::<i32>((*this).writer, HeapEntry::children_count(entry));
        OutputStreamWriter::add_character((*this).writer, b',' as i8);
        if (*this).trace_function_count != 0 {
            OutputStreamWriter::add_number::<u32>((*this).writer, HeapEntry::trace_node_id(entry));
            OutputStreamWriter::add_character((*this).writer, b',' as i8);
        } else {
            let _cmp = cmp_eq_impl_i32_2(0, HeapEntry::trace_node_id(entry));
            rt::check!(_cmp, v8_fatal, c"0 == entry->trace_node_id()");
        }
        OutputStreamWriter::add_number::<u8>((*this).writer, HeapEntry::detachedness(entry));
    }

    pub unsafe fn serialize_nodes(this: *mut Self) {
        let entries = HeapSnapshot::entries_mut((*this).snapshot) as *const deque<HeapEntry>;
        let mut begin = deque::<HeapEntry>::begin::<12>(entries);
        let end = deque::<HeapEntry>::end::<12>(entries);
        while !eq_2::<HeapEntry>(begin, end) {
            let entry = begin.deref();
            Self::serialize_node(this, entry);
            if OutputStreamWriter::aborted((*this).writer) {
                return;
            }
            __deque_iterator::<HeapEntry, *const HeapEntry, *const *const HeapEntry>::inc::<12>(&raw mut begin);
        }
    }

    pub unsafe fn serialize_snapshot(this: *mut Self) {
        OutputStreamWriter::add_string((*this).writer, c"\"meta\":".as_ptr());
        // The object describing node serialization layout.
        // We use a set of macros to improve readability.

        // clang-format off

        OutputStreamWriter::add_string(
            (*this).writer,
            c"{\"node_fields\":[\"type\",\"name\",\"id\",\"self_size\",\"edge_count\",".as_ptr(),
        );
        if (*this).trace_function_count != 0 {
            OutputStreamWriter::add_string((*this).writer, c"\"trace_node_id\",".as_ptr());
        }
        OutputStreamWriter::add_string((*this).writer, c"\"detachedness\"],\"node_types\":[[\"hidden\",\"array\",\"string\",\"object\",\"code\",\"closure\",\"regexp\",\"number\",\"native\",\"synthetic\",\"concatenated string\",\"sliced string\",\"symbol\",\"bigint\",\"object shape\"],\"string\",".as_ptr());
        if (*this).trace_function_count != 0 {
            OutputStreamWriter::add_string((*this).writer, c"\"number\",".as_ptr());
        }
        OutputStreamWriter::add_string((*this).writer, c"\"number\",\"number\",\"number\",\"number\"],\"edge_fields\":[\"type\",\"name_or_index\",\"to_node\"],\"edge_types\":[[\"context\",\"element\",\"property\",\"internal\",\"hidden\",\"shortcut\",\"weak\"],\"string_or_number\",\"node\"],\"trace_function_info_fields\":[\"function_id\",\"name\",\"script_name\",\"script_id\",\"line\",\"column\"],\"trace_node_fields\":[\"id\",\"function_info_index\",\"count\",\"size\",\"children\"],\"sample_fields\":[\"timestamp_us\",\"last_assigned_id\"],\"location_fields\":[\"object_index\",\"script_id\",\"script_object_index\",\"line\",\"column\"],\"scope_fields\":[\"script_node_index\",\"scope_id\",\"depth\",\"scope_context_vars_count\",\"scope_uses_count\"],\"scope_context_var_fields\":[\"name\"],\"scope_use_fields\":[\"declaring_scope_id\",\"slot_index\"]}".as_ptr());
        // clang-format on

        OutputStreamWriter::add_string((*this).writer, c",\"node_count\":".as_ptr());
        OutputStreamWriter::add_number::<usize>(
            (*this).writer,
            deque::<HeapEntry>::size(HeapSnapshot::entries_mut((*this).snapshot)),
        );
        OutputStreamWriter::add_string((*this).writer, c",\"edge_count\":".as_ptr());
        OutputStreamWriter::add_number::<usize>(
            (*this).writer,
            deque::<HeapGraphEdge>::size(HeapSnapshot::edges_mut((*this).snapshot)),
        );
        OutputStreamWriter::add_string((*this).writer, c",\"trace_function_count\":".as_ptr());
        OutputStreamWriter::add_number::<u32>((*this).writer, (*this).trace_function_count);
        OutputStreamWriter::add_string((*this).writer, c",\"extra_native_bytes\":".as_ptr());
        OutputStreamWriter::add_number::<usize>((*this).writer, HeapSnapshot::extra_native_bytes((*this).snapshot));
    }

    pub unsafe fn serialize_trace_tree(this: *mut Self) {
        let tracker = HeapProfiler::allocation_tracker(HeapSnapshot::profiler((*this).snapshot));
        if tracker.is_null() {
            return;
        }
        let traces = AllocationTracker::trace_tree(tracker);
        Self::serialize_trace_node(this, AllocationTraceTree::root(traces));
    }

    pub unsafe fn serialize_trace_node(this: *mut Self, node: *mut AllocationTraceNode) {
        OutputStreamWriter::add_number::<u32>((*this).writer, AllocationTraceNode::id(node));
        OutputStreamWriter::add_character((*this).writer, b',' as i8);
        OutputStreamWriter::add_number::<u32>((*this).writer, AllocationTraceNode::function_info_index(node));
        OutputStreamWriter::add_character((*this).writer, b',' as i8);
        OutputStreamWriter::add_number::<u32>((*this).writer, AllocationTraceNode::allocation_count(node));
        OutputStreamWriter::add_character((*this).writer, b',' as i8);
        OutputStreamWriter::add_number::<u32>((*this).writer, AllocationTraceNode::allocation_size(node));
        OutputStreamWriter::add_character((*this).writer, b',' as i8);
        OutputStreamWriter::add_character((*this).writer, b'[' as i8);
        let mut i: i32 = 0;
        let range = AllocationTraceNode::children(node);
        for child in rt::values(
            vector::<*mut AllocationTraceNode, allocator<*mut AllocationTraceNode>>::begin(range).__i,
            vector::<*mut AllocationTraceNode, allocator<*mut AllocationTraceNode>>::end(range).__i,
        ) {
            let is = i > 0;
            i = i.wrapping_add(1);
            if is {
                OutputStreamWriter::add_character((*this).writer, b',' as i8);
            }
            Self::serialize_trace_node(this, child);
        }
        OutputStreamWriter::add_character((*this).writer, b']' as i8);
    }

    pub unsafe fn serialize_trace_node_infos(this: *mut Self) {
        let tracker = HeapProfiler::allocation_tracker(HeapSnapshot::profiler((*this).snapshot));
        if tracker.is_null() {
            return;
        }
        let mut i: i32 = 0;
        let range = AllocationTracker::function_info_list(tracker);
        for info in rt::values(
            vector::<*mut AllocationTrackerFunctionInfo, allocator<*mut AllocationTrackerFunctionInfo>>::begin(range)
                .__i,
            vector::<*mut AllocationTrackerFunctionInfo, allocator<*mut AllocationTrackerFunctionInfo>>::end(range).__i,
        ) {
            let is = i > 0;
            i = i.wrapping_add(1);
            if is {
                OutputStreamWriter::add_character((*this).writer, b',' as i8);
            }
            OutputStreamWriter::add_number::<u32>((*this).writer, (*info).function_id);
            OutputStreamWriter::add_character((*this).writer, b',' as i8);
            OutputStreamWriter::add_number::<i32>((*this).writer, Self::get_string_id(this, (*info).name));
            OutputStreamWriter::add_character((*this).writer, b',' as i8);
            OutputStreamWriter::add_number::<i32>((*this).writer, Self::get_string_id(this, (*info).script_name));
            OutputStreamWriter::add_character((*this).writer, b',' as i8);
            OutputStreamWriter::add_number::<i32>((*this).writer, (*info).script_id);
            // 0-based positions are converted to 1-based during serialization.
            OutputStreamWriter::add_character((*this).writer, b',' as i8);
            OutputStreamWriter::add_number::<i32>((*this).writer, (*info).line.wrapping_add(1));
            OutputStreamWriter::add_character((*this).writer, b',' as i8);
            OutputStreamWriter::add_number::<i32>((*this).writer, (*info).column.wrapping_add(1));
        }
    }

    pub unsafe fn serialize_samples(this: *mut Self) {
        let samples = HeapObjectsMap::samples(HeapProfiler::heap_object_map(HeapSnapshot::profiler((*this).snapshot)));
        if vector::<TimeInterval, allocator<TimeInterval>>::empty(samples) {
            return;
        }
        let start_time = (*vector::<TimeInterval, allocator<TimeInterval>>::index(samples, 0)).timestamp;
        let mut i: i32 = 0;
        for sample in rt::each(
            vector::<TimeInterval, allocator<TimeInterval>>::begin(samples).__i,
            vector::<TimeInterval, allocator<TimeInterval>>::end(samples).__i,
        ) {
            let is = i > 0;
            i = i.wrapping_add(1);
            if is {
                OutputStreamWriter::add_character((*this).writer, b',' as i8);
            }
            let time_delta = (*sample).timestamp.base.sub(start_time);
            OutputStreamWriter::add_number::<isize>((*this).writer, TimeDelta::in_microseconds(&raw const time_delta));
            OutputStreamWriter::add_character((*this).writer, b',' as i8);
            OutputStreamWriter::add_number::<u32>((*this).writer, TimeInterval::last_assigned_id(sample));
        }
    }

    pub unsafe fn serialize_strings(this: *mut Self) {
        let mut sorted_strings = rt::room!(UniqueArray<*const u8>);
        <UniqueArray<*const u8>>::new_for_overwrite(
            &raw mut sorted_strings,
            TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::occupancy(
                &raw const (*this).strings.base,
            )
            .wrapping_add(1) as usize,
        );
        let _sorted_strings = rt::guard(&raw mut sorted_strings);
        let mut entry = TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::start(
            &raw const (*this).strings.base,
        );
        while !entry.is_null() {
            let index = (*entry).value as usize as i32;
            *<UniqueArray<*const u8>>::index(&raw const sorted_strings, index as usize) = (*entry).key as *const u8;
            entry = TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::next(
                &raw const (*this).strings.base,
                entry,
            );
        }
        OutputStreamWriter::add_string((*this).writer, c"\"<dummy>\"".as_ptr());
        let mut i: usize = 1;
        while i < <UniqueArray<*const u8>>::size(&raw const sorted_strings) {
            OutputStreamWriter::add_character((*this).writer, b',' as i8);
            OutputStreamWriter::add_json_escaped_string(
                (*this).writer,
                *<UniqueArray<*const u8>>::index(&raw const sorted_strings, i),
            );
            if OutputStreamWriter::aborted((*this).writer) {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn serialize_location(this: *mut Self, location: *const EntrySourceLocation) {
        OutputStreamWriter::add_number::<i32>((*this).writer, Self::to_node_index_i32(this, (*location).entry_index));
        OutputStreamWriter::add_character((*this).writer, b',' as i8);
        OutputStreamWriter::add_number::<i32>((*this).writer, (*location).script_id);
        OutputStreamWriter::add_character((*this).writer, b',' as i8);
        OutputStreamWriter::add_number::<i32>(
            (*this).writer,
            Self::to_node_index_i32(this, (*location).script_entry_index),
        );
        OutputStreamWriter::add_character((*this).writer, b',' as i8);
        OutputStreamWriter::add_number::<i32>((*this).writer, (*location).line);
        OutputStreamWriter::add_character((*this).writer, b',' as i8);
        OutputStreamWriter::add_number::<i32>((*this).writer, (*location).col);
    }

    pub unsafe fn serialize_locations(this: *mut Self) {
        let locations = HeapSnapshot::locations((*this).snapshot);
        let mut i: usize = 0;
        while i < vector::<EntrySourceLocation, allocator<EntrySourceLocation>>::size(locations) {
            if i > 0 {
                OutputStreamWriter::add_character((*this).writer, b',' as i8);
            }
            Self::serialize_location(
                this,
                vector::<EntrySourceLocation, allocator<EntrySourceLocation>>::index(locations, i),
            );
            if OutputStreamWriter::aborted((*this).writer) {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn serialize_scopes(this: *mut Self) {
        let mut i: usize = 0;
        while i < vector::<SourceScopeInfo, allocator<SourceScopeInfo>>::size(HeapSnapshot::source_scopes(
            (*this).snapshot,
        )) {
            if i > 0 {
                OutputStreamWriter::add_character((*this).writer, b',' as i8);
            }
            let scope = vector::<SourceScopeInfo, allocator<SourceScopeInfo>>::index(
                HeapSnapshot::source_scopes((*this).snapshot),
                i,
            );
            OutputStreamWriter::add_number::<i32>((*this).writer, Self::to_node_index(this, (*scope).script_entry));
            OutputStreamWriter::add_character((*this).writer, b',' as i8);
            OutputStreamWriter::add_number::<i32>((*this).writer, (*scope).scope_id);
            OutputStreamWriter::add_character((*this).writer, b',' as i8);
            OutputStreamWriter::add_number::<i32>((*this).writer, (*scope).depth);
            OutputStreamWriter::add_character((*this).writer, b',' as i8);
            OutputStreamWriter::add_number::<u32>((*this).writer, (*scope).scope_context_vars_count);
            OutputStreamWriter::add_character((*this).writer, b',' as i8);
            OutputStreamWriter::add_number::<u32>((*this).writer, (*scope).scope_uses_count);
            if OutputStreamWriter::aborted((*this).writer) {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn serialize_scope_context_vars(this: *mut Self) {
        let mut i: usize = 0;
        while i < vector::<*const i8, allocator<*const i8>>::size(HeapSnapshot::source_scope_context_vars(
            (*this).snapshot,
        )) {
            if i > 0 {
                OutputStreamWriter::add_character((*this).writer, b',' as i8);
            }
            OutputStreamWriter::add_number::<i32>(
                (*this).writer,
                Self::get_string_id(
                    this,
                    *vector::<*const i8, allocator<*const i8>>::index(
                        HeapSnapshot::source_scope_context_vars((*this).snapshot),
                        i,
                    ),
                ),
            );
            if OutputStreamWriter::aborted((*this).writer) {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn serialize_scope_uses(this: *mut Self) {
        let mut i: usize = 0;
        while i < vector::<SourceScopeUse, allocator<SourceScopeUse>>::size(HeapSnapshot::source_scope_uses(
            (*this).snapshot,
        )) {
            if i > 0 {
                OutputStreamWriter::add_character((*this).writer, b',' as i8);
            }
            let use_ = vector::<SourceScopeUse, allocator<SourceScopeUse>>::index(
                HeapSnapshot::source_scope_uses((*this).snapshot),
                i,
            );
            OutputStreamWriter::add_number::<i32>((*this).writer, (*use_).declaring_scope_id);
            OutputStreamWriter::add_character((*this).writer, b',' as i8);
            OutputStreamWriter::add_number::<i32>((*this).writer, (*use_).slot_index);
            if OutputStreamWriter::aborted((*this).writer) {
                return;
            }
            i += 1;
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/profiler/heap_snapshot_generator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
