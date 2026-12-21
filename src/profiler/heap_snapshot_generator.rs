// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/heap-snapshot-generator.cc, src/profiler/heap-snapshot-generator.h

use std::marker::PhantomData;
use std::ptr;
use crate::instance_types;
use crate::imports::strcmp;
use crate::include::{v8_context, v8_internal, v8_profiler};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_data::Data;
use crate::include::v8_internal::{
    ANY_FOREIGN_EXTERNAL_POINTER_TAG_RANGE, ANY_MANAGED_EXTERNAL_POINTER_TAG_RANGE, ManagedTypeId, NULL_ADDRESS,
};
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{ExternalStringResourceBase, SharedMemoryUsageRecorder};
use crate::include::v8_profiler::{
    ActivityControl, ControlOption, EmbedderGraph, EmbedderGraphNode, HeapProfilerContextNameResolver, HeapStatsUpdate,
    NodeDetachedness, OutputStream, WriteResult,
};
use crate::include::v8_value::Value;
use crate::lib::algorithm::{__unwrap_iter_impl, sort_with_comp_2};
use crate::lib::array::array;
use crate::lib::deque::{deque, eq};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, sub_wrap_iter};
use crate::lib::memory::{DefaultDeleteArray, NewWithEntryIndex, UniquePtrArray, allocator, default_delete, unique_ptr};
use crate::lib::optional::optional_2;
use crate::lib::span::span;
use crate::lib::string::{strchr_str, string};
use crate::lib::string_view::string_view;
use crate::lib::unordered_map::{
    UnorderedMapI32SmallVector, UnorderedMapNativeContextTagInfo, UnorderedMapUsizeVoid, UnorderedMapVoidUsize,
    unordered_map,
};
use crate::lib::unordered_set::UnorderedSetNativeContext;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorContextPair, VectorEmbedderGraphNode, VectorScriptHandle, vector};
use crate::src::api::api::Utils;
use crate::src::ast::scopes::Scope;
use crate::src::ast::variables::Variable;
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
use crate::src::base::logging::{check, check_5, check_eq_4, unreachable, v8_fatal};
use crate::src::base::numerics::safe_conversions::{SATURATE_FAST_OP_IS_SUPPORTED_2, SaturateFastOp, saturated_cast};
use crate::src::base::numerics::safe_conversions_impl::DstRangeRelationToSrcRangeImplSigned;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strings::snprintf;
use crate::src::base::strong_alias::{JSDispatchHandle, ReportStatisticsMode, eq_2};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::array_vector;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::reloc_info::{RelocInfo, RelocIterator};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ACQUIRE_LOAD, GarbageCollectionReason, HeapObjectReferenceType, NULL_JS_DISPATCH_HANDLE, PtrComprCageBase,
    RELAXED_LOAD, SYSTEM_POINTER_SIZE, TAGGED_SIZE, TrustedPointerMode, WhereToStart,
};
use crate::src::common::ptr_compr::DecompressTagged;
use crate::src::copies::base::logging::cmp_le_impl;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2, direct_handle_tagged, handle};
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
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{
    GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape, NumberDictionary,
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
    ObjectHashTableBase,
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
use crate::src::objects::managed::{CppGCManaged, CppGCManagedBase, TypeIdForManaged};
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
use crate::src::objects::scope_info::{ScopeInfo, ne};
use crate::src::objects::script::{
    OffsetFlag, Script, ScriptIterator, ScriptPositionInfo, ScriptType, to_string_compilation_kind,
    to_string_compilation_state,
};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{
    ExternalPointerSlot, FullObjectSlot, SLOT_DATA_SIZE_U32, SLOT_DATA_SIZE_USIZE, SlotBase, TrustedPointerSlot,
};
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
use crate::src::profiler::allocation_tracker::AllocationTraceNode;
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::profiler::output_stream_writer::OutputStreamWriter;
use crate::src::profiler::strings_storage::StringsStorage;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable, get_read_only_roots, inc};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::utils::utils::{compute_address_hash, compute_pointer_hash, printf};
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::names_provider::IndexAsComment;
use crate::src::wasm::string_builder::{StringBuilder, shl, shl_i8};
use crate::src::wasm::value_type::ValueKind;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::get_canonical_type_names_provider;
use crate::src::wasm::wasm_objects::{
    PROTECTED_FIELD_NAMES, PROTECTED_FIELD_OFFSETS, TAGGED_FIELD_NAMES, TAGGED_FIELD_OFFSETS, WasmArray, WasmCustomMap,
    WasmInstanceObject, WasmModuleObject, WasmStruct, WasmTrustedInstanceData,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapHeapEntryI32, FlatHashMapHeapEntryString, FlatHashMapHeapEntryU32, FlatHashMapPolicy,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetJSObject, FlatHashSetString};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorI32FlatHashMapPolicyHeapEntry, RawHashSetIteratorStringFlatHashMapPolicyHeapEntry,
    RawHashSetJSObject, RawHashSetObjectHasher, ne_2, raw_hash_set_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::object_predicates::is_number};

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
    pub script_entry: Ptr<HeapEntry>,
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
    pub to_entry: Ptr<HeapEntry>,
    pub name: Ptr<i8>,
}

impl HeapGraphEdge {
    #[inline(always)]
    pub unsafe fn index_value(&self) -> Ptr<i32> { Ptr::new(&raw const self.name as *mut i32) }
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
    pub unsafe fn type_(&self) -> HeapGraphEdgeType { <BitField<HeapGraphEdgeType, 0, 3>>::decode(self.bit_field) }

    #[inline]
    // DCHECK(type() == Element || type() == Hidden);
    pub unsafe fn index(&self) -> i32 { *self.index_value() }

    #[inline]
    // DCHECK(type() == ContextVariable || type() == kProperty || type() == kInternal || type() == Shortcut ||
    //     type() == Weak);
    pub unsafe fn name(&self) -> Ptr<i8> { self.name }

    #[inline]
    pub unsafe fn to(&self) -> Ptr<HeapEntry> { self.to_entry }

    #[inline]
    pub unsafe fn from_index(&self) -> i32 {
        <BitField<i32, 3, 29>>::decode::<{ BIT_FIELD_MASK_3 }, { BIT_FIELD_SHIFT_3 }>(self.bit_field)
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
    pub snapshot: Ptr<HeapSnapshot>,
    pub name: Ptr<i8>,
    pub id: u32,
    /// id of allocation stack trace top node
    pub trace_node_id: u32,
}

impl HeapEntry {
    #[inline(always)]
    pub unsafe fn children_end_index(&self) -> Ptr<u32> { Ptr::new(&raw const self.children_count as *mut u32) }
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
    pub unsafe fn snapshot(&self) -> Ptr<HeapSnapshot> { self.snapshot }

    #[inline]
    pub unsafe fn type_(&self) -> HeapEntryType {
        HeapEntryType::from_raw(BitField::<u32, 0, 4, u32>::decode::<
            { BitField::<u32, 0, 4, u32>::MASK_U32 },
            { BIT_FIELD_SHIFT_0 },
        >(self.type_and_index))
    }

    #[inline]
    pub unsafe fn set_type(&self, type_: HeapEntryType) {
        self.m().type_and_index = BitField::<u32, 0, 4, u32>::update::<
            { BitField::<u32, 0, 4, u32>::MASK_U32 },
            { BitField::<u32, 0, 4, u32>::MAX },
            { BIT_FIELD_SHIFT_0 },
        >(self.type_and_index, type_ as u32);
    }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<i8> { self.name }

    #[inline]
    pub unsafe fn set_name(&self, name: Ptr<i8>) { self.m().name = name; }

    #[inline]
    pub unsafe fn id(&self) -> u32 { self.id }

    #[inline]
    pub unsafe fn self_size(&self) -> usize {
        BitField::<usize, 0, 48, usize>::decode::<{ BitField::<usize, 0, 48, usize>::MASK_USIZE }, { BIT_FIELD_SHIFT_0 }>(
            self.self_size_and_detachedness,
        )
    }

    #[inline]
    pub unsafe fn add_self_size(&self, size: usize) {
        self.m().self_size_and_detachedness =
            BitField::<usize, 0, 48, usize>::update::<
                { BitField::<usize, 0, 48, usize>::MASK_USIZE },
                { BitField::<usize, 0, 48, usize>::MAX },
                { BIT_FIELD_SHIFT_0 },
            >(self.self_size_and_detachedness, self.self_size().wrapping_add(size));
    }

    #[inline]
    pub unsafe fn trace_node_id(&self) -> u32 { self.trace_node_id }

    #[inline]
    pub unsafe fn index(&self) -> i32 {
        BitField::<u32, 4, 28, u32>::decode::<{ BIT_FIELD_MASK_4 }, { BIT_FIELD_SHIFT_4 }>(self.type_and_index) as i32
    }

    #[inline]
    pub unsafe fn set_detachedness(&self, value: NodeDetachedness) {
        self.m().self_size_and_detachedness =
            BitField::<u8, 48, 8, usize>::update_48(self.self_size_and_detachedness, value as u8);
    }

    #[inline]
    pub unsafe fn detachedness(&self) -> u8 {
        BitField::<u8, 48, 8, usize>::decode::<{ BitField::<u8, 48, 8, usize>::MASK_U8 }, { BIT_FIELD_SHIFT_48 }>(
            self.self_size_and_detachedness,
        )
    }

    #[inline]
    pub unsafe fn set_indexed_auto_index_reference(
        &self,
        type_: HeapGraphEdgeType,
        child: Ptr<Self>,
        generator: Ptr<HeapSnapshotGenerator>,
        verification: ReferenceVerification,
    ) {
        self.set_indexed_reference(type_, self.children_count.wrapping_add(1) as i32, child, generator, verification);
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
    pub profiler: Ptr<HeapProfiler>,
    pub root_entry: Ptr<HeapEntry>,
    pub gc_roots_entry: Ptr<HeapEntry>,
    pub gc_subroot_entries: [Ptr<HeapEntry>; Root::NumberOfRoots as usize],
    /// For |entries| we rely on the deque property, that it never reallocates
    /// backing storage, thus all entry pointers remain valid for the duration
    /// of snapshotting.
    pub entries: deque<HeapEntry>,
    pub edges: deque<HeapGraphEdge>,
    pub children: vector<Ptr<HeapGraphEdge>, allocator<Ptr<HeapGraphEdge>>>,
    /// Lookup cache that is lazily initialized on first use.
    pub entries_by_id_cache: FlatHashMapHeapEntryU32,
    pub locations: vector<EntrySourceLocation, allocator<EntrySourceLocation>>,
    pub max_snapshot_js_object_id: u32,
    pub extra_native_bytes: usize,
    pub scripts_line_ends_map: UnorderedMapI32SmallVector,
    pub source_scopes: vector<SourceScopeInfo, allocator<SourceScopeInfo>>,
    pub source_scope_context_vars: vector<Ptr<i8>, allocator<Ptr<i8>>>,
    pub source_scope_uses: vector<SourceScopeUse, allocator<SourceScopeUse>>,
}

impl HeapSnapshot {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.source_scope_uses.destroy();
        self.source_scope_context_vars.destroy();
        self.source_scopes.destroy();
        self.scripts_line_ends_map.destroy();
        self.locations.destroy();
        self.entries_by_id_cache.destroy::<16>();
        self.children.destroy();
        self.edges.destroy::<21, 21>();
        self.entries.destroy::<12, 12>();
    }

    #[inline]
    pub unsafe fn profiler(&self) -> Ptr<HeapProfiler> { self.profiler }

    #[inline]
    pub unsafe fn root(&self) -> Ptr<HeapEntry> { self.root_entry }

    #[inline]
    pub unsafe fn gc_roots(&self) -> Ptr<HeapEntry> { self.gc_roots_entry }

    #[inline]
    pub unsafe fn gc_subroot(&self, root: Root) -> Ptr<HeapEntry> {
        *self.gc_subroot_entries.p().cast::<Ptr<HeapEntry>>().offset(root as isize)
    }

    #[inline]
    pub unsafe fn entries_mut(&self) -> Ptr<deque<HeapEntry>> { self.entries.p() }

    #[inline]
    pub unsafe fn entries(&self) -> Ptr<deque<HeapEntry>> { self.entries.p() }

    #[inline]
    pub unsafe fn edges_mut(&self) -> Ptr<deque<HeapGraphEdge>> { self.edges.p() }

    #[inline]
    pub unsafe fn edges(&self) -> Ptr<deque<HeapGraphEdge>> { self.edges.p() }

    #[inline]
    pub unsafe fn children(&self) -> Ptr<vector<Ptr<HeapGraphEdge>, allocator<Ptr<HeapGraphEdge>>>> {
        self.children.p()
    }

    #[inline]
    pub unsafe fn locations(&self) -> Ptr<vector<EntrySourceLocation, allocator<EntrySourceLocation>>> {
        self.locations.p()
    }

    #[inline]
    pub unsafe fn max_snapshot_js_object_id(&self) -> u32 { self.max_snapshot_js_object_id }

    #[inline]
    pub unsafe fn is_complete(&self) -> bool { !self.children.empty() }

    #[inline]
    pub unsafe fn extra_native_bytes(&self) -> usize { self.extra_native_bytes }

    #[inline]
    pub unsafe fn set_extra_native_bytes(&self, bytes: usize) { self.m().extra_native_bytes = bytes; }

    #[inline]
    pub unsafe fn add_source_scope(&self, info: Ptr<SourceScopeInfo>) { self.source_scopes.push_back_copy_3(info); }

    #[inline]
    pub unsafe fn add_source_scope_context_var(&self, name: Ptr<i8>) {
        self.source_scope_context_vars.push_back_copy(name);
    }

    #[inline]
    pub unsafe fn add_source_scope_use(&self, use_: SourceScopeUse) { self.source_scope_uses.push_back_copy(use_); }

    #[inline]
    pub unsafe fn source_scopes(&self) -> Ptr<vector<SourceScopeInfo, allocator<SourceScopeInfo>>> {
        self.source_scopes.p()
    }

    #[inline]
    pub unsafe fn source_scope_context_vars(&self) -> Ptr<vector<Ptr<i8>, allocator<Ptr<i8>>>> {
        self.source_scope_context_vars.p()
    }

    #[inline]
    pub unsafe fn source_scope_uses(&self) -> Ptr<vector<SourceScopeUse, allocator<SourceScopeUse>>> {
        self.source_scope_uses.p()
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
    pub merged_native_entries_map: UnorderedMapUsizeVoid,
    pub heap: Ptr<Heap>,
}

impl HeapObjectsMap {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.merged_native_entries_map.destroy_2();
        self.time_intervals.destroy();
        self.entries.destroy();
        self.entries_map.destroy();
    }
}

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
    pub unsafe fn last_assigned_id(&self) -> u32 { self.id.wrapping_sub(HeapObjectsMap::OBJECT_ID_STEP as u32) }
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
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.heap }

    #[inline]
    pub unsafe fn last_assigned_id(&self) -> u32 { self.next_id.wrapping_sub(Self::OBJECT_ID_STEP as u32) }

    #[inline]
    pub unsafe fn get_next_id(&self) -> u32 {
        self.m().next_id = self.next_id.wrapping_add(Self::OBJECT_ID_STEP as u32);
        self.next_id.wrapping_sub(Self::OBJECT_ID_STEP as u32)
    }

    #[inline]
    pub unsafe fn get_next_native_id(&self) -> u32 {
        self.m().next_native_id = self.next_native_id.wrapping_add(Self::OBJECT_ID_STEP as u32);
        self.next_native_id.wrapping_sub(Self::OBJECT_ID_STEP as u32)
    }

    #[inline]
    pub unsafe fn samples(&self) -> Ptr<vector<TimeInterval, allocator<TimeInterval>>> { self.time_intervals.p() }

    pub const OBJECT_ID_STEP: i32 = 2;
}

impl EntryInfo {
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().id = other.id;
        self.m().addr = other.addr;
        self.m().size = other.size;
        self.m().accessed = other.accessed;
        self.p()
    }
}

rt::forward!(TimeInterval as NewWithZone<u32, false, (), (), (), false>: new(id: u32) -> Self = Self::new);

/// An interface that creates HeapEntries by HeapThings.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapEntriesAllocator {
    pub vptr: Ptr<rt::Table>,
}

impl HeapEntriesAllocator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(HEAP_ENTRIES_ALLOCATOR_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<HeapEntriesAllocatorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn allocate_entry(&self, ptr: Ptr<rt::c_void>) -> Ptr<HeapEntry> {
        Ptr::new(((*self.p().cast::<Ptr<HeapEntriesAllocatorVtable>>()).allocate_entry)(self.p().raw(), ptr.raw()))
    }

    #[inline(always)]
    pub unsafe fn allocate_entry_smi(&self, smi: TaggedSmi) -> Ptr<HeapEntry> {
        Ptr::new(((*self.p().cast::<Ptr<HeapEntriesAllocatorVtable>>()).allocate_entry_2)(
            self.p().raw(),
            rt::same_bytes(smi),
        ))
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
        type_info: ptr::null(),
        slots: HeapEntriesAllocatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            allocate_entry: |p0, p1| rt::pure_virtual(),
            allocate_entry_2: |p0, p1| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshottingProgressReportingInterface {
    pub vptr: Ptr<rt::Table>,
}

impl SnapshottingProgressReportingInterface {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(SNAPSHOTTING_PROGRESS_REPORTING_INTERFACE_VTABLE)) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
    type_info: ptr::null(),
    slots: SnapshottingProgressReportingInterfaceVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub heap: Ptr<Heap>,
    pub snapshot: Ptr<HeapSnapshot>,
    pub names: Ptr<StringsStorage>,
    pub heap_object_map: Ptr<HeapObjectsMap>,
    pub progress: Ptr<SnapshottingProgressReportingInterface>,
    pub generator: Ptr<HeapSnapshotGenerator>,
    pub native_context_tag_map: UnorderedMapNativeContextTagInfo,
    pub strong_gc_subroot_names: unordered_map<TaggedHeapObject, Ptr<i8>, ObjectHasher, KeyEqualSafe>,
    pub user_roots: UnorderedSetNativeContext,
    pub script_sources: FlatHashSetString,
    pub native_context_name_resolver: Ptr<HeapProfilerContextNameResolver>,
    pub visited_fields: VectorBool,
    pub max_pointers: usize,
}

rt::derives!(V8HeapExplorer, base: HeapEntriesAllocator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContextTagInfo {
    /// The tag is an addition provided by the embedder to identify the context.
    /// Typically it's the URL of the iframe or the main thread.
    pub tag: Ptr<i8>,
    /// The postfix gives additional internal information about the object, e.g.
    /// that this object is a prototype ("prototype"), or this object is not yet
    /// used but already exists in an internal cache ("internal cache").
    pub postfix: Ptr<i8>,
}

impl V8HeapExplorer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(V8_HEAP_EXPLORER_VTABLE));
        self.visited_fields.destroy();
        self.script_sources.destroy();
        self.user_roots.destroy();
        self.strong_gc_subroot_names.destroy_2();
        self.native_context_tag_map.destroy_2();
        HeapEntriesAllocator::destroy(self);
    }

    #[inline(always)]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { Isolate::from_heap(self.heap) }

    #[inline]
    pub unsafe fn is_script_source(&self, string: Tagged<String>) -> bool {
        RawHashSetObjectHasher::contains(&self.script_sources, string.p())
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
    type_info: ptr::null(),
    slots: V8HeapExplorerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        allocate_entry: |p0, p1| unsafe {
            let p_ = (*p0).allocate_entry(Ptr::new(p1));
            p_.raw()
        },
        allocate_entry_2: |p0, p1| unsafe {
            let p_ = (*p0).allocate_entry_smi(rt::same_bytes(p1));
            p_.raw()
        },
    },
},));

/// An implementation of retained native objects extractor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeObjectsExplorer {
    pub isolate: Ptr<Isolate>,
    pub snapshot: Ptr<HeapSnapshot>,
    pub names: Ptr<StringsStorage>,
    pub heap_object_map: Ptr<HeapObjectsMap>,
    pub embedder_graph_entries_allocator: unique_ptr<HeapEntriesAllocator, default_delete<HeapEntriesAllocator>>,
    /// Used during references extraction.
    pub generator: Ptr<HeapSnapshotGenerator>,
}

impl NativeObjectsExplorer {
    #[inline]
    pub unsafe fn destroy(&self) { self.embedder_graph_entries_allocator.destroy::<(), (), (), ()>(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotGenerator {
    pub base: SnapshottingProgressReportingInterface,
    pub snapshot: Ptr<HeapSnapshot>,
    pub heap_object_map: Ptr<HeapObjectsMap>,
    pub names: Ptr<StringsStorage>,
    pub control: Ptr<ActivityControl>,
    pub v8_heap_explorer: V8HeapExplorer,
    pub dom_explorer: NativeObjectsExplorer,
    /// Mapping from HeapThing pointers to HeapEntry indices.
    pub entries_map: HashMap,
    pub smis_map: FlatHashMapHeapEntryI32,
    pub int_entries: FlatHashMapHeapEntryI32,
    pub bool_entries: [Ptr<HeapEntry>; 2],
    pub string_entries: FlatHashMapHeapEntryString,
    /// Used during snapshot generation.
    pub progress_counter: u32,
    pub progress_total: u32,
    pub heap: Ptr<Heap>,
    pub stack_state: EmbedderStackState,
    pub cpp_heap_wrappers: FlatHashSetJSObject,
}

rt::derives!(HeapSnapshotGenerator, base: SnapshottingProgressReportingInterface);

impl HeapSnapshotGenerator {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(HEAP_SNAPSHOT_GENERATOR_VTABLE));
        self.cpp_heap_wrappers.destroy();
        self.string_entries.destroy_2();
        self.int_entries.destroy::<16>();
        self.smis_map.destroy::<16>();
        self.entries_map.destroy();
        self.dom_explorer.destroy();
        self.v8_heap_explorer.destroy();
        SnapshottingProgressReportingInterface::destroy(self);
    }

    #[inline]
    pub unsafe fn find_entry(&self, ptr: Ptr<rt::c_void>) -> Ptr<HeapEntry> {
        let entry = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup(
            &self.entries_map,
            ptr.p(),
            compute_pointer_hash(ptr),
        );
        if !entry.is_null() { entry.value.cast() } else { Ptr::null() }
    }

    #[inline]
    pub unsafe fn find_entry_smi(&self, smi: TaggedSmi) -> Ptr<HeapEntry> {
        let it = raw_hash_set_2::<FlatHashMapPolicy<i32, Ptr<HeapEntry>>>::find_mut::<
            i32,
            map_slot_type<i32, Ptr<HeapEntry>>,
            Hash<i32>,
        >(&self.smis_map, Ptr::to(&mut smi.value()));
        if ne_2(
            it.p(),
            Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<i32, Ptr<HeapEntry>>>::end_mut::<
                map_slot_type<i32, Ptr<HeapEntry>>,
            >(&self.smis_map)),
        ) {
            it.arrow().second
        } else {
            Ptr::null()
        }
    }

    #[inline]
    pub unsafe fn snapshot(&self) -> Ptr<HeapSnapshot> { self.snapshot }

    #[inline]
    pub unsafe fn add_entry(&self, smi: TaggedSmi, allocator: Ptr<HeapEntriesAllocator>) -> Ptr<HeapEntry> {
        raw_hash_set_2::<FlatHashMapPolicy<i32, Ptr<HeapEntry>>>::emplace::<
            i32,
            Ptr<HeapEntry>,
            Ptr<HeapEntry>,
            Hash<i32>,
        >(&self.smis_map, Ptr::to(&mut smi.value()), Ptr::to(&mut allocator.allocate_entry_smi(smi)))
        .first
        .arrow()
        .second
    }

    #[inline]
    pub unsafe fn find_or_add_entry(
        &self,
        ptr: Ptr<rt::c_void>,
        allocator: Ptr<HeapEntriesAllocator>,
    ) -> Ptr<HeapEntry> {
        let entry = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup_or_insert_void(
            &self.entries_map,
            ptr.p(),
            compute_pointer_hash(ptr),
        );
        if !entry.value.is_null() {
            return entry.value.cast();
        }
        let result = allocator.allocate_entry(ptr);
        entry.m().value = result.cast();
        result
    }

    #[inline]
    pub unsafe fn find_or_add_entry_smi(&self, smi: TaggedSmi, allocator: Ptr<HeapEntriesAllocator>) -> Ptr<HeapEntry> {
        let entry = self.find_entry_smi(smi);
        if !entry.is_null() { entry } else { self.add_entry(smi, allocator) }
    }

    #[inline]
    pub unsafe fn get_cpp_heap_wrappers(&self) -> Ptr<FlatHashSetJSObject> { self.cpp_heap_wrappers.p() }

    #[inline]
    pub unsafe fn take_cpp_heap_wrappers(&self, ret: Ptr<FlatHashSetJSObject>) {
        *ret.m() = FlatHashSetJSObject::new_move::<false, (), (), (), false>(self.cpp_heap_wrappers.p());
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
    unsafe fn destroy(this: *mut HeapSnapshotGenerator) { HeapSnapshotGenerator::destroy(&*this) }
}

pub static HEAP_SNAPSHOT_GENERATOR_VTABLE: rt::Const<(rt::VTable<HeapSnapshotGeneratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HeapSnapshotGeneratorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            progress_step: |p0| unsafe { (*p0).progress_step() },
            progress_report: |p0, p1| unsafe { (*p0).progress_report(p1) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotJSONSerializer {
    pub snapshot: Ptr<HeapSnapshot>,
    pub strings: CustomMatcherHashMap,
    pub next_node_id: i32,
    pub next_string_id: i32,
    pub writer: Ptr<OutputStreamWriter>,
    pub trace_function_count: u32,
}

impl HeapSnapshotJSONSerializer {
    #[inline]
    pub unsafe fn destroy(&self) { self.strings.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, snapshot: Ptr<HeapSnapshot>) {
        self.m().snapshot = snapshot;
        self.strings.construct(
            Some(Self::strings_match_plain),
            DEFAULT_HASH_MAP_CAPACITY,
            rt::zeroed!(DefaultAllocationPolicy),
        );
        self.m().next_node_id = 1;
        self.m().next_string_id = 1;
        self.m().writer = Ptr::null();
        self.m().trace_function_count = 0;
    }

    #[inline(always)]
    pub unsafe fn strings_match(key1: Ptr<rt::c_void>, key2: Ptr<rt::c_void>) -> bool {
        strcmp(key1.raw() as *const i8, key2.raw() as *const i8) == 0
    }

    pub unsafe fn strings_match_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) -> bool {
        Self::strings_match(Ptr::new(p0), Ptr::new(p1))
    }
}

impl rt::Destroy for HeapSnapshotJSONSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeapSnapshotJSONSerializer) { HeapSnapshotJSONSerializer::destroy(&*this) }
}

pub unsafe fn collect_scope_tree(
    scope: Ptr<Scope>,
    depth: i32,
    script_entry: Ptr<HeapEntry>,
    names: Ptr<StringsStorage>,
    snapshot: Ptr<HeapSnapshot>,
) {
    let mut info = rt::room!(SourceScopeInfo);
    info.script_entry = script_entry;
    info.scope_id = scope.unique_id_in_script();
    // We use the depth here to encode the tree hierarchy. The more natural way
    // would be to use the scope id of the parent scope. However, the scope id can
    // be negative (currently -1 or -2) or zero, the values we would usually as
    // "no parent" marker for the root scope. Using depth avois defining such a
    // magic marker as e.g. -3 or MAX_INT.
    info.depth = depth;
    rt::scoped!(
        vector<Ptr<Variable>, allocator<Ptr<Variable>>>,
        context_vars = vector::<Ptr<Variable>, allocator<Ptr<Variable>>>::new()
    );
    if scope.is_script_scope() {
        // Script scopes contain global lexical variables (let/const) that can be
        // accessed across different scripts, for which uses are not tracked. Omit
        // context variables to disable dead context analysis.
    } else if scope.is_class_scope() {
        // Class scopes contain private fields and methods for which uses across
        // closures are currently not tracked. Omit context variables to disable
        // dead context analysis.
    } else if scope.inner_scope_calls_eval() {
        // If this scope or any of its inner scopes contains a direct eval call,
        // variables might be dynamically accessed at runtime. Omit context
        // variables to disable dead context analysis.
    } else {
        // In all other cases record the context-allocated variables.
        let range = scope.locals();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let mut var = *begin.deref();
            if var.is_context_slot() {
                context_vars.push_back_copy(var);
            }
            begin.inc();
        }
        sort_with_comp_2::<_, Ptr<Variable>, Ptr<Ptr<Variable>>, __unwrap_iter_impl<__wrap_iter<Ptr<Ptr<Variable>>>>>(
            context_vars.begin_mut(),
            context_vars.end_mut(),
            |a: Ptr<Variable>, b: Ptr<Variable>| a.index() < b.index(),
        );
    }
    info.scope_context_vars_count = context_vars.size() as u32;
    for var in rt::values(context_vars.begin_mut().__i, context_vars.end_mut().__i) {
        snapshot.add_source_scope_context_var(names.get_copy_ast_raw_string(var.raw_name()));
    }
    // Collect all uses of context variables in this scope. Each use is a pair of
    // declaring scope id and context slot index.
    let uses_start = snapshot.source_scope_uses().size();
    // `this` references are tracked on DeclarationScope via has_this_reference()
    // rather than remaining in unresolved_list(). If this declaration scope
    // accesses `this` and it was allocated to a context slot by the receiver
    // scope, record it as a context variable use.
    if scope.is_declaration_scope() && scope.as_declaration_scope_mut().has_this_reference() {
        let receiver_scope = scope.as_declaration_scope_mut().get_receiver_scope();
        let receiver_var = receiver_scope.receiver();
        if !receiver_var.is_null() && receiver_var.is_context_slot() && !receiver_var.scope().is_null() {
            let decl_scope = receiver_var.scope();
            let slot_index = receiver_var.index().wrapping_sub(decl_scope.context_header_length());
            snapshot.add_source_scope_use(SourceScopeUse {
                declaring_scope_id: decl_scope.unique_id_in_script(),
                slot_index,
            });
        }
    }
    let range = scope.unresolved_list();
    let begin = range.begin_mut_variable_proxy();
    let end = range.end_mut();
    while !begin.eq(end) {
        'next: {
            let proxy = *begin.deref();
            if proxy.is_removed_from_unresolved() {
                break 'next;
            }
            if proxy.is_resolved() && !proxy.var().is_null() {
                let mut var = proxy.var();
                // Lookups passing through an intervening scope (e.g. a `with` scope)
                // are resolved dynamically, but track the outer local variable via
                // local_if_not_shadowed(). Use the underlying local variable to record
                // the context use.
                if var.is_dynamic() && var.has_local_if_not_shadowed() {
                    var = var.local_if_not_shadowed();
                }
                if var.is_context_slot() && !var.scope().is_null() {
                    let decl_scope = var.scope();
                    let slot_index = var.index().wrapping_sub(decl_scope.context_header_length());
                    snapshot.add_source_scope_use(SourceScopeUse {
                        declaring_scope_id: decl_scope.unique_id_in_script(),
                        slot_index,
                    });
                }
            }
        }
        begin.inc();
    }
    info.scope_uses_count = snapshot.source_scope_uses().size().wrapping_sub(uses_start) as u32;
    snapshot.add_source_scope(info.p());
    // Recurse children
    let mut child = scope.inner_scope();
    while !child.is_null() {
        collect_scope_tree(child, depth.wrapping_add(1), script_entry, names, snapshot);
        child = child.sibling();
    }
}

impl HeapGraphEdge {
    pub unsafe fn construct(&self, type_: HeapGraphEdgeType, name: Ptr<i8>, from: Ptr<HeapEntry>, to: Ptr<HeapEntry>) {
        self.m().bit_field = <BitField<HeapGraphEdgeType, 0, 3>>::encode(type_)
            | <BitField<i32, 3, 29>>::encode::<{ <BitField<i32, 3, 29>>::MAX }, { BIT_FIELD_SHIFT_3 }>(from.index());
        self.m().to_entry = to;
        self.m().name = name;
        rt::dcheck!(matches!(
            type_,
            HeapGraphEdgeType::ContextVariable
                | HeapGraphEdgeType::Property
                | HeapGraphEdgeType::Internal
                | HeapGraphEdgeType::Shortcut
                | HeapGraphEdgeType::Weak
        ));
    }

    pub unsafe fn construct_with_index(
        &self,
        type_: HeapGraphEdgeType,
        index: i32,
        from: Ptr<HeapEntry>,
        to: Ptr<HeapEntry>,
    ) {
        self.m().bit_field = <BitField<HeapGraphEdgeType, 0, 3>>::encode(type_)
            | <BitField<i32, 3, 29>>::encode::<{ <BitField<i32, 3, 29>>::MAX }, { BIT_FIELD_SHIFT_3 }>(from.index());
        self.m().to_entry = to;
        *self.index_value().m() = index;
        rt::dcheck!(matches!(type_, HeapGraphEdgeType::Element | HeapGraphEdgeType::Hidden));
    }

    pub unsafe fn from(&self) -> Ptr<HeapEntry> {
        self.snapshot().entries_mut().index_mut::<12>(self.from_index() as usize)
    }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.to_entry.isolate() }

    pub unsafe fn snapshot(&self) -> Ptr<HeapSnapshot> { self.to_entry.snapshot() }
}

impl HeapEntry {
    pub unsafe fn construct(
        &self,
        snapshot: Ptr<HeapSnapshot>,
        index: i32,
        type_: HeapEntryType,
        name: Ptr<i8>,
        id: u32,
        self_size: usize,
        trace_node_id: u32,
    ) {
        self.m().type_and_index =
            BitField::<u32, 0, 4, u32>::encode::<{ BitField::<u32, 0, 4, u32>::MAX }, { BIT_FIELD_SHIFT_0 }>(
                type_ as u32,
            ) | BitField::<u32, 4, 28, u32>::encode::<{ BitField::<u32, 4, 28, u32>::MAX }, { BIT_FIELD_SHIFT_4 }>(
                index as u32,
            );
        self.m().children_count = 0;
        self.m().self_size_and_detachedness = BitField::<usize, 0, 48, usize>::encode::<
            { BitField::<usize, 0, 48, usize>::MAX },
            { BIT_FIELD_SHIFT_0 },
        >(self_size);
        self.m().snapshot = snapshot;
        self.m().name = name;
        self.m().id = id;
        self.m().trace_node_id = trace_node_id;
        rt::dcheck!(index >= 0);
    }

    pub unsafe fn set_children_index(&self, index: i32) -> i32 {
        // Note: children_count and children_end_index are parts of a union.
        let next_index = index.wrapping_add(self.children_count as i32);
        *self.children_end_index().m() = index as u32;
        next_index
    }

    pub unsafe fn add_child(&self, edge: Ptr<HeapGraphEdge>) {
        *self
            .snapshot
            .children()
            .index_mut({
                let p = self.children_end_index();
                let v = *p;
                *p.m() = v.wrapping_add(1);
                v
            } as usize)
            .m() = edge;
    }

    pub unsafe fn child_mut(&self, i: i32) -> Ptr<HeapGraphEdge> { *self.children_begin().index(i as isize) }

    pub unsafe fn child(&self, i: i32) -> Ptr<HeapGraphEdge> { *self.children_begin().index(i as isize) }

    pub unsafe fn children_begin(&self) -> __wrap_iter<Ptr<Ptr<HeapGraphEdge>>> {
        if self.index() == 0 {
            self.snapshot.children().begin_mut()
        } else {
            self.snapshot.entries_mut().index_mut::<12>(self.index().wrapping_sub(1) as usize).children_end()
        }
    }

    // DCHECK_GE(children_end_index, 0);
    pub unsafe fn children_end(&self) -> __wrap_iter<Ptr<Ptr<HeapGraphEdge>>> {
        self.snapshot.children().begin_mut().add(*self.children_end_index() as isize)
    }

    pub unsafe fn children_count(&self) -> i32 { sub_wrap_iter(self.children_end(), self.children_begin()) as i32 }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.snapshot.profiler().isolate() }

    pub unsafe fn verify_reference(
        &self,
        type_: HeapGraphEdgeType,
        entry: Ptr<Self>,
        generator: Ptr<HeapSnapshotGenerator>,
        verification: ReferenceVerification,
    ) {
    }

    pub unsafe fn set_named_reference(
        &self,
        mut type_: HeapGraphEdgeType,
        mut name: Ptr<i8>,
        mut entry: Ptr<Self>,
        generator: Ptr<HeapSnapshotGenerator>,
        verification: ReferenceVerification,
    ) {
        self.m().children_count = self.children_count.wrapping_add(1);
        self.snapshot.edges_mut().emplace_back_ref::<Ptr<i8>>(
            type_.p(),
            name.p(),
            Ptr::to(&mut { self.p() }),
            entry.p(),
        );
        self.verify_reference(type_, entry, generator, verification);
    }

    pub unsafe fn set_indexed_reference(
        &self,
        mut type_: HeapGraphEdgeType,
        mut index: i32,
        mut entry: Ptr<Self>,
        generator: Ptr<HeapSnapshotGenerator>,
        verification: ReferenceVerification,
    ) {
        self.m().children_count = self.children_count.wrapping_add(1);
        self.snapshot.edges_mut().emplace_back_ref::<i32>(type_.p(), index.p(), Ptr::to(&mut { self.p() }), entry.p());
        self.verify_reference(type_, entry, generator, verification);
    }

    pub unsafe fn set_named_auto_index_reference(
        &self,
        type_: HeapGraphEdgeType,
        description: Ptr<i8>,
        child: Ptr<Self>,
        names: Ptr<StringsStorage>,
        generator: Ptr<HeapSnapshotGenerator>,
        verification: ReferenceVerification,
    ) {
        let index = self.children_count.wrapping_add(1) as i32;
        let name: Ptr<i8> = if !description.is_null() {
            names.get_formatted(c"%d / %s".p(), rt::va!(index, description))
        } else {
            names.get_name_i32(index)
        };
        self.set_named_reference(type_, name, child, generator, verification);
    }

    pub unsafe fn print(&self, prefix: Ptr<i8>, mut edge_name: Ptr<i8>, mut max_depth: i32, indent: i32) {
        OS::print(
            c"%6zu @%6u %*c %s%s: ".p(),
            rt::va!(self.self_size(), self.id(), indent, b' ' as i32, prefix, edge_name),
        );
        if !matches!(self.type_(), HeapEntryType::String) {
            OS::print(c"%s %.40s\n".p(), rt::va!(self.type_as_string(), self.name));
        } else {
            OS::print(c"\"".p(), rt::va!());
            let mut c = self.name;
            while *c != 0 && rt::ptr_diff(c, self.name) <= 40 {
                if *c as u8 != b'\n' {
                    OS::print(c"%c".p(), rt::va!(*c as i32));
                } else {
                    OS::print(c"\\n".p(), rt::va!());
                }
                c = c.add(1);
            }
            OS::print(c"\"\n".p(), rt::va!());
        }
        max_depth = max_depth.wrapping_sub(1);
        if max_depth == 0 {
            return;
        }
        let i = self.children_begin();
        while !{
            let a = self.children_end();
            eq_wrap_iter(i, a)
        } {
            {
                let edge = *i.deref();
                let mut edge_prefix = Ptr::new(rt::EMPTY.as_ptr());
                rt::local!(index, array<i8, 64>);
                edge_name = index.data_mut();
                match edge.type_() {
                    HeapGraphEdgeType::ContextVariable => {
                        edge_prefix = c"#".p();
                        edge_name = edge.name();
                    }
                    HeapGraphEdgeType::Element => {
                        snprintf(span::from_array_mut(index), c"%d".p(), rt::va!(edge.index()));
                    }
                    HeapGraphEdgeType::Internal => {
                        edge_prefix = c"$".p();
                        edge_name = edge.name();
                    }
                    HeapGraphEdgeType::Property => {
                        edge_name = edge.name();
                    }
                    HeapGraphEdgeType::Hidden => {
                        edge_prefix = c"$".p();
                        snprintf(span::from_array_mut(index), c"%d".p(), rt::va!(edge.index()));
                    }
                    HeapGraphEdgeType::Shortcut => {
                        edge_prefix = c"^".p();
                        edge_name = edge.name();
                    }
                    HeapGraphEdgeType::Weak => {
                        edge_prefix = c"w".p();
                        edge_name = edge.name();
                    }
                }
                edge.to().print(edge_prefix, edge_name, max_depth, indent.wrapping_add(2));
            }
            i.inc();
        }
    }

    pub unsafe fn type_as_string(&self) -> Ptr<i8> {
        match self.type_() {
            HeapEntryType::Hidden => c"/hidden/".p(),
            HeapEntryType::Object => c"/object/".p(),
            HeapEntryType::Closure => c"/closure/".p(),
            HeapEntryType::String => c"/string/".p(),
            HeapEntryType::Code => c"/code/".p(),
            HeapEntryType::Array => c"/array/".p(),
            HeapEntryType::RegExp => c"/regexp/".p(),
            HeapEntryType::HeapNumber => c"/number/".p(),
            HeapEntryType::Native => c"/native/".p(),
            HeapEntryType::Synthetic => c"/synthetic/".p(),
            HeapEntryType::ConsString => c"/concatenated string/".p(),
            HeapEntryType::SlicedString => c"/sliced string/".p(),
            HeapEntryType::Symbol => c"/symbol/".p(),
            HeapEntryType::BigInt => c"/bigint/".p(),
            HeapEntryType::ObjectShape => c"/object shape/".p(),
            _ => c"???".p(),
        }
    }
}

impl HeapSnapshot {
    pub unsafe fn construct(&self, profiler: Ptr<HeapProfiler>) {
        self.m().profiler = profiler;
        self.m().root_entry = Ptr::null();
        self.m().gc_roots_entry = Ptr::null();
        self.m().entries = deque::<HeapEntry>::new();
        self.m().edges = deque::<HeapGraphEdge>::new();
        self.m().children = vector::<Ptr<HeapGraphEdge>, allocator<Ptr<HeapGraphEdge>>>::new();
        self.m().entries_by_id_cache = FlatHashMapHeapEntryU32::new();
        self.m().locations = vector::<EntrySourceLocation, allocator<EntrySourceLocation>>::new();
        self.m().max_snapshot_js_object_id = u32::MAX;
        self.m().extra_native_bytes = 0;
        self.m().scripts_line_ends_map = UnorderedMapI32SmallVector::new();
        self.m().source_scopes = vector::<SourceScopeInfo, allocator<SourceScopeInfo>>::new();
        self.m().source_scope_context_vars = vector::<Ptr<i8>, allocator<Ptr<i8>>>::new();
        self.m().source_scope_uses = vector::<SourceScopeUse, allocator<SourceScopeUse>>::new();
        // It is very important to keep objects that form a heap snapshot
        // as small as possible. Check assumptions about data structure sizes.
        const { assert!(SYSTEM_POINTER_SIZE != 4 || size_of::<HeapGraphEdge>() == 12) };
        const { assert!(SYSTEM_POINTER_SIZE != 8 || size_of::<HeapGraphEdge>() == 24) };
        const { assert!(SYSTEM_POINTER_SIZE != 4 || size_of::<HeapEntry>() == 32) };
        const { assert!(SYSTEM_POINTER_SIZE != 8 || size_of::<HeapEntry>() == 40) };
        rt::memset_inline(
            self.gc_subroot_entries.p().cast::<rt::c_void>(),
            0i32,
            size_of::<[Ptr<HeapEntry>; Root::NumberOfRoots as usize]>(),
        );
    }

    pub unsafe fn delete(&self) { self.profiler.remove_snapshot(self.p()); }

    pub unsafe fn remember_last_js_object_id(&self) {
        self.m().max_snapshot_js_object_id = self.profiler.heap_object_map().last_assigned_id();
    }

    pub unsafe fn add_synthetic_root_entries(&self) {
        self.add_root_entry();
        self.add_gc_roots_entry();
        let mut id = *GC_ROOTS_FIRST_SUBROOT_ID.p();
        for root in 0..Root::NumberOfRoots as i32 {
            self.add_gc_subroot_entry(Root::from_raw(root), id);
            id = id.wrapping_add(HeapObjectsMap::OBJECT_ID_STEP as u32);
        }
        rt::dcheck!(*FIRST_AVAILABLE_OBJECT_ID.p() == id);
    }

    pub unsafe fn add_root_entry(&self) {
        rt::dcheck!(self.root_entry.is_null());
        // DCHECK(entries.empty());  // Root entry must be the first one.
        self.m().root_entry =
            self.add_entry(HeapEntryType::Synthetic, Ptr::new(rt::EMPTY.as_ptr()), *INTERNAL_ROOT_OBJECT_ID.p(), 0, 0);
        // DCHECK_EQ(1u, entries.size());
        // DCHECK_EQ(root_entry, &entries.front());
    }

    pub unsafe fn add_gc_roots_entry(&self) {
        rt::dcheck!(self.gc_roots_entry.is_null());
        self.m().gc_roots_entry =
            self.add_entry(HeapEntryType::Synthetic, c"(GC roots)".p(), *GC_ROOTS_OBJECT_ID.p(), 0, 0);
    }

    pub unsafe fn add_gc_subroot_entry(&self, root: Root, id: u32) {
        rt::dcheck!((*self.gc_subroot_entries.p().cast::<Ptr<HeapEntry>>().offset(root as isize)).is_null());
        *self.gc_subroot_entries.p().cast::<Ptr<HeapEntry>>().offset(root as isize).m() =
            self.add_entry(HeapEntryType::Synthetic, RootVisitor::root_name(root), id, 0, 0);
    }

    pub unsafe fn add_location(
        &self,
        entry: Ptr<HeapEntry>,
        script_entry: Ptr<HeapEntry>,
        script_id: i32,
        line: i32,
        col: i32,
    ) {
        self.locations.emplace_back_ref_2::<i32, i32, Ptr<i32>, Ptr<i32>, i32, i32, i32, i32, i32, i32>(
            entry.index(),
            script_entry.index(),
            script_id,
            line,
            col,
        );
    }

    pub unsafe fn add_entry(
        &self,
        mut type_: HeapEntryType,
        mut name: Ptr<i8>,
        mut id: u32,
        mut size: usize,
        mut trace_node_id: u32,
    ) -> Ptr<HeapEntry> {
        rt::dcheck!(!self.is_complete());
        self.entries.emplace_back_i32(
            Ptr::to(&mut { self.p() }),
            Ptr::to(&mut (self.entries.size() as i32)),
            type_.p(),
            name.p(),
            id.p(),
            size.p(),
            trace_node_id.p(),
        );
        self.entries.back_mut::<12>()
    }

    pub unsafe fn add_script_line_ends(&self, mut script_id: i32, line_ends: Ptr<SmallVector<i32, 32>>) {
        self.scripts_line_ends_map.emplace_ref(script_id.p(), line_ends);
    }

    // DCHECK(scripts_line_ends_map.find(script_id) != scripts_line_ends_map.end());
    pub unsafe fn get_script_line_ends(&self, script_id: i32) -> Ptr<SmallVector<i32, 32>> {
        self.scripts_line_ends_map.index_copy_5(script_id.p())
    }

    pub unsafe fn fill_children(&self) {
        // DCHECK(children().empty());
        let mut children_index: i32 = 0;
        let range = self.entries_mut();
        let begin = range.begin_mut::<12>();
        let end = range.end_mut::<12>();
        while !eq(begin, end) {
            let entry = begin.deref();
            children_index = entry.set_children_index(children_index);
            begin.inc::<12>();
        }
        // DCHECK_EQ(edges().size(), static_cast<size_t>(children_index));
        self.children().resize(self.edges_mut().size());
        let range_2 = self.edges_mut();
        let begin_2 = range_2.begin_mut::<21>();
        let end_2 = range_2.end_mut::<21>();
        while !eq(begin_2, end_2) {
            let edge = begin_2.deref();
            edge.from().add_child(edge);
            begin_2.inc::<21>();
        }
    }

    pub unsafe fn get_entry_by_id(&self, id: u32) -> Ptr<HeapEntry> {
        if raw_hash_set_2::<FlatHashMapPolicy<u32, Ptr<HeapEntry>>>::empty(&self.entries_by_id_cache) {
            check!(self.is_complete(), c"is_complete()");
            raw_hash_set_2::<FlatHashMapPolicy<u32, Ptr<HeapEntry>>>::reserve(
                &self.entries_by_id_cache,
                self.entries.size(),
            );
            let begin = self.entries.begin::<12>();
            let end = self.entries.end::<12>();
            while !eq(begin, end) {
                let entry = begin.deref();
                raw_hash_set_2::<FlatHashMapPolicy<u32, Ptr<HeapEntry>>>::emplace::<
                    u32,
                    Ptr<HeapEntry>,
                    Ptr<HeapEntry>,
                    Hash<u32>,
                >(&self.entries_by_id_cache, Ptr::to(&mut entry.id()), Ptr::to(&mut { entry }));
                begin.inc::<12>();
            }
        }
        let it = raw_hash_set_2::<FlatHashMapPolicy<u32, Ptr<HeapEntry>>>::find_mut::<
            u32,
            map_slot_type<u32, Ptr<HeapEntry>>,
            Hash<u32>,
        >(&self.entries_by_id_cache, id.p());
        if ne_2(
            it.p(),
            Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<u32, Ptr<HeapEntry>>>::end_mut::<
                map_slot_type<u32, Ptr<HeapEntry>>,
            >(&self.entries_by_id_cache)),
        ) {
            it.arrow().second
        } else {
            Ptr::null()
        }
    }

    pub unsafe fn get_entry_by_id_mut(&self, id: u32) -> Ptr<HeapEntry> { self.get_entry_by_id(id) }

    pub unsafe fn print(&self, max_depth: i32) {
        self.root().print(Ptr::new(rt::EMPTY.as_ptr()), Ptr::new(rt::EMPTY.as_ptr()), max_depth, 0);
    }
}

/// We split IDs on evens for embedder objects (see
/// HeapObjectsMap::GenerateId) and odds for native objects.
pub static INTERNAL_ROOT_OBJECT_ID: rt::Const<u32> = rt::Const::new(1);

pub static GC_ROOTS_OBJECT_ID: rt::Const<u32> = rt::Const::new(3);

pub static GC_ROOTS_FIRST_SUBROOT_ID: rt::Const<u32> = rt::Const::new(5);

pub static FIRST_AVAILABLE_OBJECT_ID: rt::Const<u32> = rt::Const::new(59);

pub static FIRST_AVAILABLE_NATIVE_ID: rt::Const<u32> = rt::Const::new(2);

pub unsafe fn get_external_string_resource(object: Tagged<ExternalString>) -> Ptr<ExternalStringResourceBase> {
    if is_external_one_byte_string_heap_object(object.base) {
        return cast::<ExternalOneByteString, ExternalString, _, Tagged<ExternalOneByteString>>(object)
            .resource()
            .cast();
    }
    cast::<ExternalTwoByteString, ExternalString, _, Tagged<ExternalTwoByteString>>(object).resource().cast()
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn external_string_size_for_snapshot(object: Tagged<ExternalString>) -> i32 {
    let resource = get_external_string_resource(object);
    let external_string_size: usize = if !resource.is_null() { resource.dyn_estimate_memory_usage() } else { 0 };
    if external_string_size == ExternalStringResourceBase::DEFAULT_MEMORY_ESTIMATE {
        return object.external_payload_size();
    }
    rt::dcheck!(external_string_size <= i32::MAX as usize);
    saturated_cast::<
        _,
        _,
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
    let mut size = object.size();
    if is_external_string_heap_object(object) {
        size = size.wrapping_add(external_string_size_for_snapshot(cast::<ExternalString, HeapObject, _, _>(object)));
    }
    size
}

impl HeapObjectsMap {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.m().next_id = *FIRST_AVAILABLE_OBJECT_ID.p();
        self.m().next_native_id = *FIRST_AVAILABLE_NATIVE_ID.p();
        self.entries_map.construct(DEFAULT_HASH_MAP_CAPACITY, rt::zeroed!(DefaultAllocationPolicy));
        self.m().entries = vector::<EntryInfo, allocator<EntryInfo>>::new();
        self.m().time_intervals = vector::<TimeInterval, allocator<TimeInterval>>::new();
        self.m().merged_native_entries_map = UnorderedMapUsizeVoid::new();
        self.m().heap = heap;
        // The dummy element at zero index is needed as entries_map cannot hold
        // an entry with zero value. Otherwise it's impossible to tell if
        // LookupOrInsert has added a new item or just returning exisiting one
        // having the value of zero.
        self.entries.emplace_back_i32(0, NULL_ADDRESS, 0, true);
    }

    pub unsafe fn contains_entry_with_id_for_testing(&self, id: u32) -> bool {
        for entry in rt::each(self.entries.begin().__i, self.entries.end().__i) {
            if entry.id == id {
                return true;
            }
        }
        false
    }

    pub unsafe fn move_object(&self, from: usize, to: usize, object_size: i32) -> bool {
        rt::dcheck!(NULL_ADDRESS != to);
        rt::dcheck!(NULL_ADDRESS != from);
        if from == to {
            return false;
        }
        let from_value = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::remove_key(
            &self.entries_map,
            Ptr::to(&mut Ptr::new(from as *mut rt::c_void)),
            compute_address_hash(from),
        );
        if from_value.is_null() {
            // It may occur that some untracked object moves to an address X and there
            // is a tracked object at that address. In this case we should remove the
            // entry as we know that the object has died.
            let to_value = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::remove_key(
                &self.entries_map,
                Ptr::to(&mut Ptr::new(to as *mut rt::c_void)),
                compute_address_hash(to),
            );
            if !to_value.is_null() {
                let to_entry_info_index = to_value.raw() as usize as i32;
                self.entries.at_mut(to_entry_info_index as usize).m().addr = NULL_ADDRESS;
            }
        } else {
            let to_entry = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup_or_insert_void(
                &self.entries_map,
                Ptr::to(&mut Ptr::new(to as *mut rt::c_void)),
                compute_address_hash(to),
            );
            if !to_entry.value.is_null() {
                // We found the existing entry with to address for an old object.
                // Without this operation we will have two EntryInfo's with the same
                // value in addr field. It is bad because later at remove_dead_entries
                // one of this entry will be removed with the corresponding entries_map
                // entry.
                let to_entry_info_index = to_entry.value.raw() as usize as i32;
                self.entries.at_mut(to_entry_info_index as usize).m().addr = NULL_ADDRESS;
            }
            let from_entry_info_index = from_value.raw() as usize as i32;
            self.entries.at_mut(from_entry_info_index as usize).m().addr = to;
            // Size of an object can change during its life, so to keep information
            // about the object in entries consistent, we have to adjust size when the
            // object is migrated.
            if V8_FLAGS.heap_profiler_trace_objects.to_value() {
                printf(
                    c"Move object from %p to %p old size %6d new size %6d\n".p(),
                    rt::va!(
                        Ptr::new(from as *mut rt::c_void),
                        Ptr::new(to as *mut rt::c_void),
                        self.entries.at_mut(from_entry_info_index as usize).size,
                        object_size
                    ),
                );
            }
            self.entries.at_mut(from_entry_info_index as usize).m().size = object_size as u32;
            to_entry.m().value = from_value;
        }
        !from_value.is_null()
    }

    pub unsafe fn update_object_size(&self, addr: usize, size: i32) {
        self.find_or_add_entry(addr, size as u32, MarkEntryAccessed::No, IsNativeObject::No);
    }

    pub unsafe fn find_entry(&self, addr: usize) -> u32 {
        let entry = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup(
            &self.entries_map,
            Ptr::to(&mut Ptr::new(addr as *mut rt::c_void)),
            compute_address_hash(addr),
        );
        if entry.is_null() {
            return v8_profiler::HeapProfiler::UNKNOWN_OBJECT_ID;
        }
        let entry_index = entry.value.raw() as usize as i32;
        let entry_info = self.entries.at_mut(entry_index as usize);
        // DCHECK(static_cast<uint32_t>(entries.size()) > entries_map.occupancy());
        entry_info.id
    }

    pub unsafe fn find_or_add_entry(
        &self,
        addr: usize,
        size: u32,
        accessed: MarkEntryAccessed,
        is_native_object: IsNativeObject,
    ) -> u32 {
        let accessed_bool = matches!(accessed, MarkEntryAccessed::Yes);
        let is_native_object_bool = matches!(is_native_object, IsNativeObject::Yes);
        // DCHECK(static_cast<uint32_t>(entries.size()) > entries_map.occupancy());
        let entry = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup_or_insert_void(
            &self.entries_map,
            Ptr::to(&mut Ptr::new(addr as *mut rt::c_void)),
            compute_address_hash(addr),
        );
        if !entry.value.is_null() {
            let entry_index = entry.value.raw() as usize as i32;
            let entry_info = self.entries.at_mut(entry_index as usize);
            entry_info.m().accessed = accessed_bool;
            if V8_FLAGS.heap_profiler_trace_objects.to_value() {
                printf(
                    c"Update object size : %p with old size %d and new size %d\n".p(),
                    rt::va!(Ptr::new(addr as *mut rt::c_void), entry_info.size, size),
                );
            }
            entry_info.m().size = size;
            return entry_info.id;
        }
        entry.m().value = Ptr::new(self.entries.size() as *mut rt::c_void);
        let id: u32 = if is_native_object_bool { self.get_next_native_id() } else { self.get_next_id() };
        self.entries.push_back(Ptr::to(&mut EntryInfo::new(id, addr, size, accessed_bool)));
        // DCHECK(static_cast<uint32_t>(entries.size()) > entries_map.occupancy());
        id
    }

    pub unsafe fn find_merged_native_entry(&self, addr: Ptr<rt::c_void>) -> u32 {
        let it = self.merged_native_entries_map.find_mut_2(addr.p());
        if crate::lib::unordered_map::eq(it, self.merged_native_entries_map.end_mut()) {
            return v8_profiler::HeapProfiler::UNKNOWN_OBJECT_ID;
        }
        self.entries.index_mut(it.second).id
    }

    pub unsafe fn add_merged_native_entry(&self, addr: Ptr<rt::c_void>, canonical_addr: usize) {
        let entry = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup(
            &self.entries_map,
            Ptr::to(&mut Ptr::new(canonical_addr as *mut rt::c_void)),
            compute_address_hash(canonical_addr),
        );
        self.merged_native_entries_map.insert_move(Ptr::to(&mut pair::with_u1(addr, entry.value.raw() as usize)));
        // DCHECK(result.second);
    }

    pub unsafe fn clear_merged_native_entries(&self) { self.merged_native_entries_map.clear_2(); }

    pub unsafe fn stop_heap_objects_tracking(&self) { self.time_intervals.clear(); }

    pub unsafe fn update_heap_objects_map(&self) {
        if V8_FLAGS.heap_profiler_trace_objects.to_value() {
            printf(
                c"Begin HeapObjectsMap::UpdateHeapObjectsMap. map has %d entries.\n".p(),
                rt::va!(TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::occupancy(&self.entries_map)),
            );
        }
        self.heap.precise_collect_all_garbage(
            GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
            GarbageCollectionReason::HeapProfiler,
            NO_GC_CALLBACK_FLAGS,
        );
        rt::object!(iterator = CombinedHeapObjectIterator::construct(self.heap, HeapObjectsFiltering::NoFiltering));
        let mut obj = iterator.next();
        while !obj.is_null() {
            'next: {
                self.find_or_add_entry(
                    obj.address(),
                    size_for_snapshot(obj) as u32,
                    MarkEntryAccessed::Yes,
                    IsNativeObject::No,
                );
                if V8_FLAGS.heap_profiler_trace_objects.to_value() {
                    if is_inaccessible(obj) {
                        break 'next;
                    }
                    let object_size = obj.size();
                    printf(
                        c"Update object      : %p %6d. Next address is %p\n".p(),
                        rt::va!(
                            Ptr::new(obj.address() as *mut rt::c_void),
                            object_size,
                            Ptr::new(obj.address().wrapping_add(object_size as usize) as *mut rt::c_void)
                        ),
                    );
                }
            }
            obj = iterator.next();
        }
        self.remove_dead_entries();
        if V8_FLAGS.heap_profiler_trace_objects.to_value() {
            printf(
                c"End HeapObjectsMap::UpdateHeapObjectsMap. map has %d entries.\n".p(),
                rt::va!(TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::occupancy(&self.entries_map)),
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn push_heap_objects_stats(&self, stream: Ptr<OutputStream>, timestamp_us: Ptr<isize>) -> u32 {
        self.update_heap_objects_map();
        self.time_intervals.emplace_back_with_arg::<Ptr<u32>, _>(self.next_id);
        let prefered_chunk_size = stream.dyn_get_chunk_size();
        rt::scoped!(vector<HeapStatsUpdate, allocator<HeapStatsUpdate>>, stats_buffer = vector::<HeapStatsUpdate, allocator<HeapStatsUpdate>>::new());
        // DCHECK(!entries.empty());
        let mut entry_info = self.entries.front_mut();
        let end_entry_info = self.entries.back_mut().add(1);
        let mut time_interval_index: usize = 0;
        while time_interval_index < self.time_intervals.size() {
            let time_interval = self.time_intervals.index_mut(time_interval_index);
            let time_interval_id = time_interval.id;
            let mut entries_size: u32 = 0;
            let start_entry_info = entry_info;
            while entry_info < end_entry_info && entry_info.id < time_interval_id {
                entries_size = entries_size.wrapping_add(entry_info.size);
                entry_info = entry_info.add(1);
            }
            let entries_count = rt::ptr_diff(entry_info, start_entry_info) as u32;
            if time_interval.count != entries_count || time_interval.size != entries_size {
                let time_interval_index_2 = time_interval_index as u32;
                time_interval.m().count = entries_count;
                let p = time_interval.count.p();
                time_interval.m().size = entries_size;
                let p_2 = time_interval.size.p();
                stats_buffer.emplace_back_with_3_args(time_interval_index_2, *p, *p_2);
                if stats_buffer.size() as i32 >= prefered_chunk_size {
                    let result =
                        stream.dyn_write_heap_stats_chunk(stats_buffer.front_mut(), stats_buffer.size() as i32);
                    if matches!(result, WriteResult::Abort) {
                        return self.last_assigned_id();
                    }
                    stats_buffer.clear();
                }
            }
            time_interval_index += 1;
        }
        rt::dcheck!(entry_info == end_entry_info);
        if !stats_buffer.empty() {
            let result = stream.dyn_write_heap_stats_chunk(stats_buffer.front_mut(), stats_buffer.size() as i32);
            if matches!(result, WriteResult::Abort) {
                return self.last_assigned_id();
            }
        }
        stream.end_of_stream();
        if !timestamp_us.is_null() {
            *timestamp_us.m() = self
                .time_intervals
                .back_mut()
                .timestamp
                .sub(self.time_intervals.front_mut().timestamp)
                .in_microseconds();
        }
        self.last_assigned_id()
    }

    pub unsafe fn remove_dead_entries(&self) {
        // DCHECK(entries.size() > 0 && entries.at(0).id == 0 && entries.at(0).addr == NULL_ADDRESS);
        // Build up temporary reverse map.
        rt::scoped!(UnorderedMapVoidUsize, reverse_merged_native_entries_map = UnorderedMapVoidUsize::new());
        let begin = self.merged_native_entries_map.begin_mut();
        let end = self.merged_native_entries_map.end_mut();
        while !crate::lib::unordered_map::eq(begin, end) {
            let it = begin.deref();
            reverse_merged_native_entries_map.emplace_usize(it.second.p(), it.first.p());
            // DCHECK(result.second);
            begin.inc();
        }
        let mut first_free_entry: usize = 1;
        let mut i: usize = 1;
        while i < self.entries.size() {
            let entry_info = self.entries.at_mut(i);
            let merged_reverse_it = reverse_merged_native_entries_map.find_mut_2(i.p());
            if entry_info.accessed {
                if first_free_entry != i {
                    self.entries.at_mut(first_free_entry).assign(entry_info);
                }
                self.entries.at_mut(first_free_entry).m().accessed = false;
                let entry = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup(
                    &self.entries_map,
                    Ptr::to(&mut Ptr::new(entry_info.addr as *mut rt::c_void)),
                    compute_address_hash(entry_info.addr),
                );
                rt::dcheck!(!entry.is_null());
                entry.m().value = Ptr::new(first_free_entry as *mut rt::c_void);
                if !crate::lib::unordered_map::eq(merged_reverse_it, reverse_merged_native_entries_map.end_mut()) {
                    let it = self.merged_native_entries_map.find_mut_2(merged_reverse_it.second.p());
                    // DCHECK_NE(merged_native_entries_map.end(), it);
                    it.m().second = first_free_entry;
                }
                first_free_entry = first_free_entry.wrapping_add(1);
            } else if entry_info.addr != 0 {
                TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::remove_key(
                    &self.entries_map,
                    Ptr::to(&mut Ptr::new(entry_info.addr as *mut rt::c_void)),
                    compute_address_hash(entry_info.addr),
                );
                if !crate::lib::unordered_map::eq(merged_reverse_it, reverse_merged_native_entries_map.end_mut()) {
                    self.merged_native_entries_map.erase_value(merged_reverse_it.second.p());
                }
            }
            i = i.wrapping_add(1);
        }
        self.entries.erase_wrap_iter_ptr___wrap_iter_2::<21>(
            __wrap_iter::from_ptr(self.entries.begin_mut().add(first_free_entry as isize)),
            __wrap_iter::from_ptr(self.entries.end_mut()),
        );
        // DCHECK(static_cast<uint32_t>(entries.size()) - 1 == entries_map.occupancy());
    }
}

impl V8HeapExplorer {
    pub unsafe fn construct(
        &self,
        snapshot: Ptr<HeapSnapshot>,
        progress: Ptr<SnapshottingProgressReportingInterface>,
        resolver: Ptr<HeapProfilerContextNameResolver>,
    ) {
        *self.p().cast::<HeapEntriesAllocator>().m() = HeapEntriesAllocator::new();
        self.m().vptr = Ptr::new(rt::table!(V8_HEAP_EXPLORER_VTABLE));
        self.m().heap = snapshot.profiler().heap_object_map().heap();
        self.m().snapshot = snapshot;
        self.m().names = self.snapshot.profiler().names();
        self.m().heap_object_map = self.snapshot.profiler().heap_object_map();
        self.m().progress = progress;
        self.m().generator = Ptr::null();
        self.m().native_context_tag_map = UnorderedMapNativeContextTagInfo::new();
        self.m().strong_gc_subroot_names =
            unordered_map::<TaggedHeapObject, Ptr<i8>, ObjectHasher, KeyEqualSafe>::new();
        self.m().user_roots = UnorderedSetNativeContext::new();
        self.m().script_sources = FlatHashSetString::new();
        self.m().native_context_name_resolver = resolver;
        self.m().visited_fields = VectorBool::new();
    }

    pub unsafe fn allocate_entry(&self, ptr: Ptr<rt::c_void>) -> Ptr<HeapEntry> {
        self.add_entry(cast::<HeapObject, Object, _, _>(TaggedObject::with_usize(ptr.raw() as usize)))
    }

    pub unsafe fn allocate_entry_smi(&self, smi: TaggedSmi) -> Ptr<HeapEntry> {
        let id = self.heap_object_map.get_next_id();
        let entry = self.snapshot.add_entry(HeapEntryType::HeapNumber, c"smi number".p(), id, 0, 0);
        // XXX: Smis do not appear in CombinedHeapObjectIterator, so we need to
        // extract the references here
        self.extract_number_reference(entry, TaggedObject::from_tagged_impl(smi.base));
        entry
    }

    pub unsafe fn get_location_function(&self, object: TaggedHeapObject) -> Tagged<JSFunction> {
        if is_js_function_heap_object(object) {
            return cast::<JSFunction, HeapObject, _, _>(object);
        } else if is_js_generator_object_heap_object(object) {
            let gen_ = cast::<JSGeneratorObject, HeapObject, _, Tagged<JSGeneratorObject>>(object);
            return gen_.function();
        } else if is_js_object_heap_object(object) {
            let obj = cast::<JSObject, HeapObject, _, Tagged<JSObject>>(object);
            let maybe_constructor = Self::get_constructor(self.heap.isolate(), Tagged::from_tagged(obj));
            return maybe_constructor;
        }
        Tagged::new()
    }

    pub unsafe fn extract_location(&self, entry: Ptr<HeapEntry>, object: TaggedHeapObject) {
        let func = self.get_location_function(object);
        if !func.base.is_null() {
            self.extract_location_for_js_function(entry, func);
        }
    }

    pub unsafe fn extract_location_for_js_function(&self, entry: Ptr<HeapEntry>, func: Tagged<JSFunction>) {
        if !is_script_heap_object(func.shared().script()) {
            return;
        }
        let script = cast::<Script, HeapObject, _, Tagged<Script>>(func.shared().script());
        let script_id = script.id();
        let start = func.shared().start_position();
        let mut info = ScriptPositionInfo::new();
        if script.has_line_ends() {
            script.get_position_info(start, info.p(), OffsetFlag::WithOffset);
        } else {
            script.get_position_info_with_line_ends(
                start,
                info.p(),
                self.snapshot.get_script_line_ends(script.id()),
                OffsetFlag::WithOffset,
            );
        }
        let script_entry = self.get_entry(TaggedObject::from_tagged_impl(script.base.base));
        self.snapshot.add_location(entry, script_entry, script_id, info.line, info.column);
    }

    pub unsafe fn add_entry(&self, object: TaggedHeapObject) -> Ptr<HeapEntry> {
        if is_wasm_null_heap_object(object) {
            return self.add_entry_with_type(object, HeapEntryType::Native, c"null (wasm)".p());
        }
        let instance_type = object.map().instance_type();
        if is_js_object(instance_type) {
            if is_js_function(instance_type) {
                let func = cast::<JSFunction, HeapObject, _, Tagged<JSFunction>>(object);
                let shared = func.shared();
                let mut name = self.names.get_name(Tagged::from_tagged(shared.name()));
                return self.add_entry_with_type(object, HeapEntryType::Closure, name);
            } else if is_js_bound_function(instance_type) {
                return self.add_entry_with_type(object, HeapEntryType::Closure, c"native_bind".p());
            }
            if is_js_regexp(instance_type) {
                let re = cast::<JSRegExp, HeapObject, _, Tagged<JSRegExp>>(object);
                let mut name: Ptr<i8> = if re.has_data() {
                    self.names.get_name(Tagged::from_tagged(re.source(IsolateForSandbox::from_isolate(self.isolate()))))
                } else {
                    c"JSRegExp (uninitialized)".p()
                };
                return self.add_entry_with_type(object, HeapEntryType::RegExp, name);
            }
            // TODO(v8:12674) Fix and run full gcmole.
            let mut name = self.names.get_name(Tagged::from_tagged(Self::get_constructor_name(
                self.heap.isolate(),
                cast::<JSObject, HeapObject, _, _>(object),
            )));
            if is_js_global_object(instance_type) {
                let maybe_context =
                    cast::<JSGlobalObject, HeapObject, _, Tagged<JSGlobalObject>>(object).get_creation_context();
                check!(maybe_context.base.base.base.base.base.has_value(), c"maybe_context.has_value()");
                let it = self.native_context_tag_map.find_mut_3(Ptr::to(&mut cast::<
                    HeapObject,
                    NativeContext,
                    _,
                    TaggedHeapObject,
                >(
                    *maybe_context.value_mut()
                )));
                if !crate::lib::unordered_map::eq(it, self.native_context_tag_map.end_mut()) && !it.second.tag.is_null()
                {
                    name = self.names.get_formatted(c"%s [JSGlobalObject] / %s".p(), rt::va!(name, it.second.tag));
                } else {
                    name = self.names.get_formatted(c"%s [JSGlobalObject]".p(), rt::va!(name));
                }
            } else if is_js_global_proxy(instance_type) {
                let maybe_context =
                    cast::<JSGlobalProxy, HeapObject, _, Tagged<JSGlobalProxy>>(object).get_creation_context();
                if maybe_context.base.base.base.base.base.has_value() {
                    let it = self.native_context_tag_map.find_mut_3(Ptr::to(&mut cast::<
                        HeapObject,
                        NativeContext,
                        _,
                        TaggedHeapObject,
                    >(
                        *maybe_context.value_mut()
                    )));
                    if !crate::lib::unordered_map::eq(it, self.native_context_tag_map.end_mut())
                        && !it.second.tag.is_null()
                    {
                        name = self.names.get_formatted(c"%s [JSGlobalProxy] / %s".p(), rt::va!(name, it.second.tag));
                    } else {
                        name = self.names.get_formatted(c"%s [JSGlobalProxy]".p(), rt::va!(name));
                    }
                } else {
                    name = self.names.get_formatted(c"%s [JSGlobalProxy] / <detached>".p(), rt::va!(name));
                }
            }
            let it =
                self.native_context_tag_map
                    .find_mut_3(Ptr::to(&mut cast::<HeapObject, HeapObject, _, TaggedHeapObject>(object)));
            if !crate::lib::unordered_map::eq(it, self.native_context_tag_map.end_mut()) {
                if !it.second.tag.is_null() {
                    name =
                        self.names.get_formatted(c"%s (%s) / %s".p(), rt::va!(name, it.second.postfix, it.second.tag));
                } else {
                    name = self.names.get_formatted(c"%s (%s)".p(), rt::va!(name, it.second.postfix));
                }
            }
            return self.add_entry_with_type(object, HeapEntryType::Object, name);
        } else if is_string(instance_type) {
            let string = cast::<String, HeapObject, _, Tagged<String>>(object);
            if is_cons_string(string.base) {
                return self.add_entry_with_type(object, HeapEntryType::ConsString, c"(concatenated string)".p());
            } else if is_sliced_string_heap_object(string.base) {
                return self.add_entry_with_type(object, HeapEntryType::SlicedString, c"(sliced string)".p());
            } else {
                let mut name: Ptr<i8> = if self.is_script_source(string) {
                    self.names.get_untruncated(string)
                } else {
                    self.names.get_name(Tagged::from_tagged(string))
                };
                return self.add_entry_with_type(object, HeapEntryType::String, name);
            }
        } else if is_symbol(instance_type) {
            if cast::<Symbol, HeapObject, _, Tagged<Symbol>>(object).is_any_private() {
                return self.add_entry_with_type(object, HeapEntryType::Symbol, c"private symbol".p());
            } else {
                return self.add_entry_with_type(object, HeapEntryType::Symbol, c"symbol".p());
            }
        } else if is_bigint(instance_type) {
            return self.add_entry_with_type(object, HeapEntryType::BigInt, c"bigint".p());
        } else if is_instruction_stream(instance_type) {
            return self.add_entry_with_type(object, HeapEntryType::Code, c"system / InstructionStream".p());
        } else if is_code(instance_type) {
            return self.add_entry_with_type(object, HeapEntryType::Code, c"system / Code".p());
        } else if is_shared_function_info(instance_type) {
            let mut name = c"system / SharedFunctionInfo".p();
            let shared_name = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(object).name();
            if shared_name.length() > 0 {
                name = self.names.get_formatted(
                    c"%s / %s".p(),
                    rt::va!(name, self.names.get_name(Tagged::from_tagged(shared_name))),
                );
            }
            return self.add_entry_with_type(object, HeapEntryType::Code, name);
        } else if is_script(instance_type) {
            let name_obj = cast::<Script, HeapObject, _, Tagged<Script>>(object).name();
            let mut name = c"system / Script".p();
            if heap_object::is_string(name_obj) {
                name = self.names.get_formatted(
                    c"%s / %s".p(),
                    rt::va!(
                        name,
                        self.names.get_name(Tagged::from_tagged(cast::<String, Object, _, Tagged<String>>(name_obj)))
                    ),
                );
            }
            return self.add_entry_with_type(object, HeapEntryType::Code, name);
        } else if is_native_context(instance_type) {
            let mut name = c"system / NativeContext".p();
            let it =
                self.native_context_tag_map
                    .find_mut_3(Ptr::to(&mut cast::<HeapObject, HeapObject, _, TaggedHeapObject>(object)));
            if !crate::lib::unordered_map::eq(it, self.native_context_tag_map.end_mut()) && !it.second.tag.is_null() {
                name = self.names.get_formatted(c"%s / %s".p(), rt::va!(name, it.second.tag));
            }
            return self.add_entry_with_type(object, HeapEntryType::Native, name);
        } else if is_context(instance_type) {
            let context = cast::<Context, HeapObject, _, Tagged<Context>>(object);
            let scope_info = cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(
                context.get(ContextField::SCOPE_INFO_INDEX as i32, RELAXED_LOAD),
            );
            let scope_info_id = self.heap_object_map.find_or_add_entry(
                scope_info.base.address(),
                size_for_snapshot(scope_info.base) as u32,
                MarkEntryAccessed::Yes,
                IsNativeObject::No,
            );
            return self.add_entry_with_type(
                object,
                HeapEntryType::Object,
                self.names.get_formatted(c"system / Context / scope @%u".p(), rt::va!(scope_info_id)),
            );
        } else if is_heap_number(instance_type) {
            return self.add_entry_with_type(object, HeapEntryType::HeapNumber, c"heap number".p());
        } else if is_oddball(instance_type) {
            let mut name = cast::<Oddball, HeapObject, _, Tagged<Oddball>>(object).to_string();
            return self.add_entry_with_type(
                object,
                HeapEntryType::Native,
                self.names.get_name(Tagged::from_tagged(name)),
            );
        } else if is_cpp_heap_external_object(instance_type) {
            return self.add_entry_with_type(object, HeapEntryType::Object, c"system / CppHeapExternal".p());
        }
        if is_wasm_object(instance_type) {
            let info = object.map().wasm_type_info();
            rt::object!(sb = StringBuilder::construct());
            get_canonical_type_names_provider().print_type_name(sb, info.type_index(), IndexAsComment::DontPrintIndex);
            shl_i8(shl(sb, c" (wasm)".p()), 0);
            let mut name = self.names.get_copy(sb.start());
            return self.add_entry_with_type(object, HeapEntryType::Object, name);
        }
        if is_cpp_gc_managed_base(instance_type) {
            let mut size = size_for_snapshot(object) as usize;
            let managed = cast::<CppGCManagedBase, HeapObject, _, Tagged<CppGCManagedBase>>(object);
            let tag_name = to_string(managed.get_wrapper().type_id());
            let mut name = self.names.get_formatted(c"system / CppGCManaged (%s)".p(), rt::va!(tag_name));
            if matches!(managed.get_wrapper().type_id(), ManagedTypeId::WasmNativeModule) {
                let no_gc = DisallowGarbageCollection::new();
                size = (*cast::<CppGCManaged<NativeModule>, CppGCManagedBase, _, Tagged<CppGCManaged<NativeModule>>>(
                    managed,
                )
                .arrow())
                .raw::<{ TypeIdForManaged::<NativeModule>::VALUE as u32 }>(no_gc)
                .estimate_current_memory_consumption();
            }
            return self.add_entry_usize(object.address(), HeapEntryType::Native, name, size);
        }
        if is_foreign(instance_type) {
            let foreign = cast::<Foreign, HeapObject, _, Tagged<Foreign>>(object);
            let tag = foreign.get_tag();
            let mut size = size_for_snapshot(object) as usize;
            let mut name = c"system / Foreign".p();
            if ANY_MANAGED_EXTERNAL_POINTER_TAG_RANGE.contains(tag) {
                let tag_name = v8_internal::to_string(tag);
                name = self.names.get_formatted(c"system / Managed (%s)".p(), rt::va!(tag_name));
            } else if ANY_FOREIGN_EXTERNAL_POINTER_TAG_RANGE.contains(tag) {
                // Only pointer-compression configurations set tags properly, so we cannot
                // CHECK here but merely improve the tag if present.
                let tag_name = v8_internal::to_string(tag);
                name = self.names.get_formatted(c"system / Foreign (%s)".p(), rt::va!(tag_name));
            }
            return self.add_entry_usize(object.address(), HeapEntryType::Native, name, size);
        }
        self.add_entry_with_type(object, self.get_system_entry_type(object), self.get_system_entry_name(object))
    }

    pub unsafe fn add_entry_with_type(
        &self,
        object: TaggedHeapObject,
        type_: HeapEntryType,
        name: Ptr<i8>,
    ) -> Ptr<HeapEntry> {
        self.add_entry_usize(object.address(), type_, name, size_for_snapshot(object) as usize)
    }

    pub unsafe fn add_entry_usize(
        &self,
        address: usize,
        type_: HeapEntryType,
        name: Ptr<i8>,
        size: usize,
    ) -> Ptr<HeapEntry> {
        rt::dcheck!(!matches!(type_, HeapEntryType::Hidden));
        let object_id =
            self.heap_object_map.find_or_add_entry(address, size as u32, MarkEntryAccessed::Yes, IsNativeObject::No);
        let mut trace_node_id: u32 = 0;
        let allocation_tracker = self.snapshot.profiler().allocation_tracker();
        if !allocation_tracker.is_null() {
            trace_node_id = allocation_tracker.address_to_trace().get_trace_node_id(address);
        }
        self.snapshot.add_entry(type_, name, object_id, size, trace_node_id)
    }

    pub unsafe fn get_system_entry_name(&self, object: TaggedHeapObject) -> Ptr<i8> {
        if is_map_heap_object(object) {
            match cast::<Map, HeapObject, _, Tagged<Map>>(object).instance_type() {
                instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE => return c"system / Map (SharedSeqTwoByteString)".p(),
                instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE => return c"system / Map (SharedSeqOneByteString)".p(),
                instance_types::SEQ_TWO_BYTE_STRING_TYPE => return c"system / Map (SeqTwoByteString)".p(),
                instance_types::SEQ_ONE_BYTE_STRING_TYPE => return c"system / Map (SeqOneByteString)".p(),
                instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE => {
                    return c"system / Map (InternalizedTwoByteString)".p();
                }
                instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE => {
                    return c"system / Map (InternalizedOneByteString)".p();
                }
                instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE => {
                    return c"system / Map (ExternalInternalizedTwoByteString)".p();
                }
                instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE => {
                    return c"system / Map (ExternalInternalizedOneByteString)".p();
                }
                instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE => {
                    return c"system / Map (UncachedExternalInternalizedTwoByteString)".p();
                }
                instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE => {
                    return c"system / Map (UncachedExternalInternalizedOneByteString)".p();
                }
                instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
                    return c"system / Map (UncachedExternalTwoByteString)".p();
                }
                instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
                    return c"system / Map (UncachedExternalOneByteString)".p();
                }
                instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
                    return c"system / Map (SharedUncachedExternalTwoByteString)".p();
                }
                instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
                    return c"system / Map (SharedUncachedExternalOneByteString)".p();
                }
                instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
                    return c"system / Map (SharedExternalTwoByteString)".p();
                }
                instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
                    return c"system / Map (SharedExternalOneByteString)".p();
                }
                instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE => return c"system / Map (ExternalTwoByteString)".p(),
                instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE => return c"system / Map (ExternalOneByteString)".p(),
                instance_types::CONS_TWO_BYTE_STRING_TYPE => return c"system / Map (ConsTwoByteString)".p(),
                instance_types::CONS_ONE_BYTE_STRING_TYPE => return c"system / Map (ConsOneByteString)".p(),
                instance_types::SLICED_TWO_BYTE_STRING_TYPE => return c"system / Map (SlicedTwoByteString)".p(),
                instance_types::SLICED_ONE_BYTE_STRING_TYPE => return c"system / Map (SlicedOneByteString)".p(),
                instance_types::THIN_TWO_BYTE_STRING_TYPE => return c"system / Map (ThinTwoByteString)".p(),
                instance_types::THIN_ONE_BYTE_STRING_TYPE => return c"system / Map (ThinOneByteString)".p(),
                _ => return c"system / Map".p(),
            }
        }
        let type_ = object.map().instance_type();
        // Empty string names are special: tag_object can overwrite them, and devtools
        // will report them as "(internal array)".
        if is_fixed_array(type_) || is_fixed_double_array(type_) || is_byte_array(type_) {
            return Ptr::new(rt::EMPTY.as_ptr());
        }
        match type_ {
            instance_types::SYMBOL_TYPE => return c"system / Symbol".p(),
            instance_types::BIG_INT_BASE_TYPE => return c"system / BigIntBase".p(),
            instance_types::HEAP_NUMBER_TYPE => return c"system / HeapNumber".p(),
            instance_types::ODDBALL_TYPE => return c"system / Oddball".p(),
            instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE => {
                return c"system / PromiseFulfillReactionJobTask".p();
            }
            instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE => {
                return c"system / PromiseRejectReactionJobTask".p();
            }
            instance_types::ASYNC_RESUME_TASK_TYPE => return c"system / AsyncResumeTask".p(),
            instance_types::CALLABLE_TASK_TYPE => return c"system / CallableTask".p(),
            instance_types::CALLBACK_TASK_TYPE => return c"system / CallbackTask".p(),
            instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE => {
                return c"system / PromiseResolveThenableJobTask".p();
            }
            instance_types::LOAD_HANDLER_TYPE => return c"system / LoadHandler".p(),
            instance_types::STORE_HANDLER_TYPE => return c"system / StoreHandler".p(),
            instance_types::ACCESS_CHECK_INFO_TYPE => return c"system / AccessCheckInfo".p(),
            instance_types::ACCESSOR_PAIR_TYPE => return c"system / AccessorPair".p(),
            instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE => return c"system / AliasedArgumentsEntry".p(),
            instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE => return c"system / ArrayBoilerplateDescription".p(),
            instance_types::ASYNC_GENERATOR_REQUEST_TYPE => return c"system / AsyncGeneratorRequest".p(),
            instance_types::BREAK_POINT_TYPE => return c"system / BreakPoint".p(),
            instance_types::BREAK_POINT_INFO_TYPE => return c"system / BreakPointInfo".p(),
            instance_types::BYTECODE_WRAPPER_TYPE => return c"system / BytecodeWrapper".p(),
            instance_types::CALL_SITE_INFO_TYPE => return c"system / CallSiteInfo".p(),
            instance_types::CLASS_BOILERPLATE_TYPE => return c"system / ClassBoilerplate".p(),
            instance_types::CLASS_POSITIONS_TYPE => return c"system / ClassPositions".p(),
            instance_types::CODE_WRAPPER_TYPE => return c"system / CodeWrapper".p(),
            instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE => return c"system / DebugScriptScopeInfo".p(),
            instance_types::ENUM_CACHE_TYPE => return c"system / EnumCache".p(),
            instance_types::ERROR_STACK_DATA_TYPE => return c"system / ErrorStackData".p(),
            instance_types::FEEDBACK_CELL_TYPE => return c"system / FeedbackCell".p(),
            instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE => return c"system / ForInEnumeratorHolder".p(),
            instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE => return c"system / FunctionTemplateRareData".p(),
            instance_types::MODULE_REQUEST_TYPE => return c"system / ModuleRequest".p(),
            instance_types::PROMISE_CAPABILITY_TYPE => return c"system / PromiseCapability".p(),
            instance_types::PROMISE_REACTION_TYPE => return c"system / PromiseReaction".p(),
            instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE => return c"system / PropertyDescriptorObject".p(),
            instance_types::PROTOTYPE_INFO_TYPE => return c"system / PrototypeInfo".p(),
            instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE => return c"system / PrototypeSharedClosureInfo".p(),
            instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE => {
                return c"system / RegExpBoilerplateDescription".p();
            }
            instance_types::REG_EXP_DATA_WRAPPER_TYPE => return c"system / RegExpDataWrapper".p(),
            instance_types::SCRIPT_TYPE => return c"system / Script".p(),
            instance_types::SCRIPT_OR_MODULE_TYPE => return c"system / ScriptOrModule".p(),
            instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE => return c"system / SourceTextModuleInfoEntry".p(),
            instance_types::STACK_FRAME_INFO_TYPE => return c"system / StackFrameInfo".p(),
            instance_types::STACK_TRACE_INFO_TYPE => return c"system / StackTraceInfo".p(),
            instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE => return c"system / TemplateObjectDescription".p(),
            instance_types::TUPLE2_TYPE => return c"system / Tuple2".p(),
            instance_types::WASM_EXCEPTION_TAG_TYPE => return c"system / WasmExceptionTag".p(),
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE => {
                return c"system / UncompiledDataWithPreparseDataAndJob".p();
            }
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE => {
                return c"system / UncompiledDataWithoutPreparseDataWithJob".p();
            }
            instance_types::ATOM_REG_EXP_DATA_TYPE => return c"system / AtomRegExpData".p(),
            instance_types::IR_REG_EXP_DATA_TYPE => return c"system / IrRegExpData".p(),
            instance_types::WASM_CAPI_FUNCTION_DATA_TYPE => return c"system / WasmCapiFunctionData".p(),
            instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE => return c"system / WasmExportedFunctionData".p(),
            instance_types::BYTECODE_ARRAY_TYPE => return c"system / BytecodeArray".p(),
            instance_types::CODE_TYPE => return c"system / Code".p(),
            instance_types::DEBUG_INFO_TYPE => return c"system / DebugInfo".p(),
            instance_types::INTERPRETER_DATA_TYPE => return c"system / InterpreterData".p(),
            instance_types::WASM_DISPATCH_TABLE_TYPE => return c"system / WasmDispatchTable".p(),
            instance_types::WASM_INTERNAL_FUNCTION_TYPE => return c"system / WasmInternalFunction".p(),
            instance_types::WASM_SUSPENDER_OBJECT_TYPE => return c"system / WasmSuspenderObject".p(),
            instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE => return c"system / WasmTrustedInstanceData".p(),
            instance_types::PROTECTED_FIXED_ARRAY_TYPE => return c"system / ProtectedFixedArray".p(),
            instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE => return c"system / ProtectedWeakFixedArray".p(),
            instance_types::TRUSTED_BYTE_ARRAY_TYPE => return c"system / TrustedByteArray".p(),
            instance_types::TRUSTED_FIXED_ARRAY_TYPE => return c"system / TrustedFixedArray".p(),
            instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE => return c"system / TrustedWeakFixedArray".p(),
            instance_types::INSTRUCTION_STREAM_TYPE => return c"system / InstructionStream".p(),
            instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE => return c"system / SharedFunctionInfoWrapper".p(),
            instance_types::TRUSTED_FOREIGN_TYPE => return c"system / TrustedForeign".p(),
            instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE => return c"system / WasmDispatchTableForImports".p(),
            instance_types::WASM_IMPORT_DATA_TYPE => return c"system / WasmImportData".p(),
            instance_types::WASM_CUSTOM_MAP_TYPE => return c"system / WasmCustomMap".p(),
            instance_types::FOREIGN_TYPE => return c"system / Foreign".p(),
            instance_types::EPHEMERON_HASH_TABLE_TYPE => return c"system / EphemeronHashTable".p(),
            instance_types::GLOBAL_DICTIONARY_TYPE => return c"system / GlobalDictionary".p(),
            instance_types::NAME_DICTIONARY_TYPE => return c"system / NameDictionary".p(),
            instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE => return c"system / NameToIndexHashTable".p(),
            instance_types::NUMBER_DICTIONARY_TYPE => return c"system / NumberDictionary".p(),
            instance_types::REGISTERED_SYMBOL_TABLE_TYPE => return c"system / RegisteredSymbolTable".p(),
            instance_types::SIMPLE_NAME_DICTIONARY_TYPE => return c"system / SimpleNameDictionary".p(),
            instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE => return c"system / SimpleNumberDictionary".p(),
            instance_types::ORDERED_HASH_MAP_TYPE => return c"system / OrderedHashMap".p(),
            instance_types::ORDERED_HASH_SET_TYPE => return c"system / OrderedHashSet".p(),
            instance_types::ORDERED_NAME_DICTIONARY_TYPE => return c"system / OrderedNameDictionary".p(),
            instance_types::TRANSITION_ARRAY_TYPE => return c"system / TransitionArray".p(),
            instance_types::BYTE_ARRAY_TYPE => return c"system / ByteArray".p(),
            instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE => return c"system / ClosureFeedbackCellArray".p(),
            instance_types::FIXED_DOUBLE_ARRAY_TYPE => return c"system / FixedDoubleArray".p(),
            instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE => return c"system / ObjectBoilerplateDescription".p(),
            instance_types::REG_EXP_MATCH_INFO_TYPE => return c"system / RegExpMatchInfo".p(),
            instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE => return c"system / SloppyArgumentsElements".p(),
            instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE => return c"system / WeakHomomorphicFixedArray".p(),
            instance_types::AWAIT_CONTEXT_TYPE => return c"system / AwaitContext".p(),
            instance_types::BLOCK_CONTEXT_TYPE => return c"system / BlockContext".p(),
            instance_types::CATCH_CONTEXT_TYPE => return c"system / CatchContext".p(),
            instance_types::DEBUG_EVALUATE_CONTEXT_TYPE => return c"system / DebugEvaluateContext".p(),
            instance_types::EVAL_CONTEXT_TYPE => return c"system / EvalContext".p(),
            instance_types::FUNCTION_CONTEXT_TYPE => return c"system / FunctionContext".p(),
            instance_types::MODULE_CONTEXT_TYPE => return c"system / ModuleContext".p(),
            instance_types::NATIVE_CONTEXT_TYPE => return c"system / NativeContext".p(),
            instance_types::SCRIPT_CONTEXT_TYPE => return c"system / ScriptContext".p(),
            instance_types::WITH_CONTEXT_TYPE => return c"system / WithContext".p(),
            instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE => return c"system / TurboshaftFloat64RangeType".p(),
            instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE => return c"system / TurboshaftFloat64SetType".p(),
            instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE => return c"system / TurboshaftWord32RangeType".p(),
            instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE => return c"system / TurboshaftWord32SetType".p(),
            instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE => return c"system / TurboshaftWord64RangeType".p(),
            instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE => return c"system / TurboshaftWord64SetType".p(),
            instance_types::TURBOFAN_BITSET_TYPE_TYPE => return c"system / TurbofanBitsetType".p(),
            instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE => return c"system / TurbofanHeapConstantType".p(),
            instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE => {
                return c"system / TurbofanOtherNumberConstantType".p();
            }
            instance_types::TURBOFAN_RANGE_TYPE_TYPE => return c"system / TurbofanRangeType".p(),
            instance_types::TURBOFAN_UNION_TYPE_TYPE => return c"system / TurbofanUnionType".p(),
            instance_types::SMALL_ORDERED_HASH_MAP_TYPE => return c"system / SmallOrderedHashMap".p(),
            instance_types::SMALL_ORDERED_HASH_SET_TYPE => return c"system / SmallOrderedHashSet".p(),
            instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE => return c"system / SmallOrderedNameDictionary".p(),
            instance_types::FUNCTION_TEMPLATE_INFO_TYPE => return c"system / FunctionTemplateInfo".p(),
            instance_types::OBJECT_TEMPLATE_INFO_TYPE => return c"system / ObjectTemplateInfo".p(),
            instance_types::DICTIONARY_TEMPLATE_INFO_TYPE => return c"system / DictionaryTemplateInfo".p(),
            instance_types::SOURCE_TEXT_MODULE_TYPE => return c"system / SourceTextModule".p(),
            instance_types::SYNTHETIC_MODULE_TYPE => return c"system / SyntheticModule".p(),
            instance_types::ACCESSOR_INFO_TYPE => return c"system / AccessorInfo".p(),
            instance_types::ALLOCATION_SITE_TYPE => return c"system / AllocationSite".p(),
            instance_types::ARRAY_LIST_TYPE => return c"system / ArrayList".p(),
            instance_types::CELL_TYPE => return c"system / Cell".p(),
            instance_types::CONTEXT_CELL_TYPE => return c"system / ContextCell".p(),
            instance_types::COVERAGE_INFO_TYPE => return c"system / CoverageInfo".p(),
            instance_types::CPP_GCMANAGED_BASE_TYPE => return c"system / CppGCManagedBase".p(),
            instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE => return c"system / CppHeapExternalObject".p(),
            instance_types::DESCRIPTOR_ARRAY_TYPE => return c"system / DescriptorArray".p(),
            instance_types::DOUBLE_STRING_CACHE_TYPE => return c"system / DoubleStringCache".p(),
            instance_types::EMBEDDER_DATA_ARRAY_TYPE => return c"system / EmbedderDataArray".p(),
            instance_types::FEEDBACK_METADATA_TYPE => return c"system / FeedbackMetadata".p(),
            instance_types::FEEDBACK_VECTOR_TYPE => return c"system / FeedbackVector".p(),
            instance_types::FILLER_TYPE => return c"system / Filler".p(),
            instance_types::FREE_SPACE_TYPE => return c"system / FreeSpace".p(),
            instance_types::HASH_SEED_WRAPPER_TYPE => return c"system / HashSeedWrapper".p(),
            instance_types::HOLE_TYPE => return c"system / Hole".p(),
            instance_types::INTERCEPTOR_INFO_TYPE => return c"system / InterceptorInfo".p(),
            instance_types::MEGA_DOM_HANDLER_TYPE => return c"system / MegaDomHandler".p(),
            instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE => {
                return c"system / OnHeapBasicBlockProfilerData".p();
            }
            instance_types::PREPARSE_DATA_TYPE => return c"system / PreparseData".p(),
            instance_types::PROPERTY_ARRAY_TYPE => return c"system / PropertyArray".p(),
            instance_types::PROPERTY_CELL_TYPE => return c"system / PropertyCell".p(),
            instance_types::SCOPE_INFO_TYPE => return c"system / ScopeInfo".p(),
            instance_types::SCRIPT_CONTEXT_TABLE_TYPE => return c"system / ScriptContextTable".p(),
            instance_types::SHARED_FUNCTION_INFO_TYPE => return c"system / SharedFunctionInfo".p(),
            instance_types::SORT_STATE_TYPE => return c"system / SortState".p(),
            instance_types::SWISS_NAME_DICTIONARY_TYPE => return c"system / SwissNameDictionary".p(),
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE => return c"system / UninitializedHeapNumber".p(),
            instance_types::WASM_CONTINUATION_OBJECT_TYPE => return c"system / WasmContinuationObject".p(),
            instance_types::WASM_FAST_API_CALL_DATA_TYPE => return c"system / WasmFastApiCallData".p(),
            instance_types::WASM_FUNC_REF_TYPE => return c"system / WasmFuncRef".p(),
            instance_types::WASM_RESUME_DATA_TYPE => return c"system / WasmResumeData".p(),
            instance_types::WASM_STACK_OBJECT_TYPE => return c"system / WasmStackObject".p(),
            instance_types::WASM_STRING_VIEW_ITER_TYPE => return c"system / WasmStringViewIter".p(),
            instance_types::WASM_TYPE_INFO_TYPE => return c"system / WasmTypeInfo".p(),
            instance_types::WEAK_ARRAY_LIST_TYPE => return c"system / WeakArrayList".p(),
            instance_types::WEAK_CELL_TYPE => return c"system / WeakCell".p(),
            instance_types::WASM_ARRAY_TYPE => return c"system / WasmArray".p(),
            instance_types::WASM_STRUCT_TYPE => return c"system / WasmStruct".p(),
            instance_types::JS_PROXY_TYPE => return c"system / JSProxy".p(),
            instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE => return c"system / JSDeferredModuleNamespace".p(),
            instance_types::JS_GLOBAL_OBJECT_TYPE => return c"system / JSGlobalObject".p(),
            instance_types::JS_GLOBAL_PROXY_TYPE => return c"system / JSGlobalProxy".p(),
            instance_types::JS_SPECIAL_API_OBJECT_TYPE => return c"system / JSSpecialApiObject".p(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => return c"system / JSPrimitiveWrapper".p(),
            instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE => return c"system / JSLastDummyApiObject".p(),
            instance_types::JS_DATA_VIEW_TYPE => return c"system / JSDataView".p(),
            instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE => return c"system / JSRabGsabDataView".p(),
            instance_types::JS_DETACHED_TYPED_ARRAY_TYPE => return c"system / JSDetachedTypedArray".p(),
            instance_types::JS_ARRAY_BUFFER_TYPE => return c"system / JSArrayBuffer".p(),
            instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE => return c"system / JSFunctionWithoutPrototype".p(),
            instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
                return c"system / Bigint64TypedArrayConstructor".p();
            }
            instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
                return c"system / Biguint64TypedArrayConstructor".p();
            }
            instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
                return c"system / Float16TypedArrayConstructor".p();
            }
            instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
                return c"system / Float32TypedArrayConstructor".p();
            }
            instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
                return c"system / Float64TypedArrayConstructor".p();
            }
            instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"system / Int16TypedArrayConstructor".p(),
            instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"system / Int32TypedArrayConstructor".p(),
            instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"system / Int8TypedArrayConstructor".p(),
            instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"system / Uint16TypedArrayConstructor".p(),
            instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"system / Uint32TypedArrayConstructor".p(),
            instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
                return c"system / Uint8ClampedTypedArrayConstructor".p();
            }
            instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE => return c"system / Uint8TypedArrayConstructor".p(),
            instance_types::JS_ARRAY_CONSTRUCTOR_TYPE => return c"system / JSArrayConstructor".p(),
            instance_types::JS_PROMISE_CONSTRUCTOR_TYPE => return c"system / JSPromiseConstructor".p(),
            instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE => return c"system / JSRegExpConstructor".p(),
            instance_types::JS_CLASS_CONSTRUCTOR_TYPE => return c"system / JSClassConstructor".p(),
            instance_types::JS_BOUND_FUNCTION_TYPE => return c"system / JSBoundFunction".p(),
            instance_types::JS_WRAPPED_FUNCTION_TYPE => return c"system / JSWrappedFunction".p(),
            instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE => return c"system / JSArrayIteratorPrototype".p(),
            instance_types::JS_ITERATOR_PROTOTYPE_TYPE => return c"system / JSIteratorPrototype".p(),
            instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE => return c"system / JSMapIteratorPrototype".p(),
            instance_types::JS_OBJECT_PROTOTYPE_TYPE => return c"system / JSObjectPrototype".p(),
            instance_types::JS_PROMISE_PROTOTYPE_TYPE => return c"system / JSPromisePrototype".p(),
            instance_types::JS_REG_EXP_PROTOTYPE_TYPE => return c"system / JSRegExpPrototype".p(),
            instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE => return c"system / JSSetIteratorPrototype".p(),
            instance_types::JS_SET_PROTOTYPE_TYPE => return c"system / JSSetPrototype".p(),
            instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE => return c"system / JSStringIteratorPrototype".p(),
            instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE => return c"system / JSTypedArrayPrototype".p(),
            instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE => return c"system / JSIteratorConcatHelper".p(),
            instance_types::JS_ITERATOR_DROP_HELPER_TYPE => return c"system / JSIteratorDropHelper".p(),
            instance_types::JS_ITERATOR_FILTER_HELPER_TYPE => return c"system / JSIteratorFilterHelper".p(),
            instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE => return c"system / JSIteratorFlatMapHelper".p(),
            instance_types::JS_ITERATOR_MAP_HELPER_TYPE => return c"system / JSIteratorMapHelper".p(),
            instance_types::JS_ITERATOR_TAKE_HELPER_TYPE => return c"system / JSIteratorTakeHelper".p(),
            instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE => return c"system / JSIteratorZipKeyedHelper".p(),
            instance_types::JS_MAP_KEY_ITERATOR_TYPE => return c"system / JSMapKeyIterator".p(),
            instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE => return c"system / JSMapKeyValueIterator".p(),
            instance_types::JS_MAP_VALUE_ITERATOR_TYPE => return c"system / JSMapValueIterator".p(),
            instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE => return c"system / JSSetKeyValueIterator".p(),
            instance_types::JS_SET_VALUE_ITERATOR_TYPE => return c"system / JSSetValueIterator".p(),
            instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE => return c"system / JSAsyncDisposableStack".p(),
            instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE => return c"system / JSSyncDisposableStack".p(),
            instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE => return c"system / JSAsyncFunctionObject".p(),
            instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE => return c"system / JSAsyncGeneratorObject".p(),
            instance_types::JS_MAP_TYPE => return c"system / JSMap".p(),
            instance_types::JS_SET_TYPE => return c"system / JSSet".p(),
            instance_types::JS_PROMISE_TYPE => return c"system / JSPromise".p(),
            instance_types::JS_WEAK_MAP_TYPE => return c"system / JSWeakMap".p(),
            instance_types::JS_WEAK_SET_TYPE => return c"system / JSWeakSet".p(),
            instance_types::JS_ARGUMENTS_OBJECT_TYPE => return c"system / JSArgumentsObject".p(),
            instance_types::JS_ARRAY_TYPE => return c"system / JSArray".p(),
            instance_types::JS_ARRAY_ITERATOR_TYPE => return c"system / JSArrayIterator".p(),
            instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE => return c"system / JSAsyncFromSyncIterator".p(),
            instance_types::JS_COLLATOR_TYPE => return c"system / JSCollator".p(),
            instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE => return c"system / JSContextExtensionObject".p(),
            instance_types::JS_DATE_TYPE => return c"system / JSDate".p(),
            instance_types::JS_DATE_TIME_FORMAT_TYPE => return c"system / JSDateTimeFormat".p(),
            instance_types::JS_DISPLAY_NAMES_TYPE => return c"system / JSDisplayNames".p(),
            instance_types::JS_DURATION_FORMAT_TYPE => return c"system / JSDurationFormat".p(),
            instance_types::JS_ERROR_TYPE => return c"system / JSError".p(),
            instance_types::JS_EXTERNAL_OBJECT_TYPE => return c"system / JSExternalObject".p(),
            instance_types::JS_FINALIZATION_REGISTRY_TYPE => return c"system / JSFinalizationRegistry".p(),
            instance_types::JS_LIST_FORMAT_TYPE => return c"system / JSListFormat".p(),
            instance_types::JS_LOCALE_TYPE => return c"system / JSLocale".p(),
            instance_types::JS_MESSAGE_OBJECT_TYPE => return c"system / JSMessageObject".p(),
            instance_types::JS_NUMBER_FORMAT_TYPE => return c"system / JSNumberFormat".p(),
            instance_types::JS_PLURAL_RULES_TYPE => return c"system / JSPluralRules".p(),
            instance_types::JS_RAW_JSON_TYPE => return c"system / JSRawJson".p(),
            instance_types::JS_REG_EXP_TYPE => return c"system / JSRegExp".p(),
            instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE => return c"system / JSRegExpStringIterator".p(),
            instance_types::JS_RELATIVE_TIME_FORMAT_TYPE => return c"system / JSRelativeTimeFormat".p(),
            instance_types::JS_SEGMENT_ITERATOR_TYPE => return c"system / JSSegmentIterator".p(),
            instance_types::JS_SEGMENTER_TYPE => return c"system / JSSegmenter".p(),
            instance_types::JS_SEGMENTS_TYPE => return c"system / JSSegments".p(),
            instance_types::JS_SHADOW_REALM_TYPE => return c"system / JSShadowRealm".p(),
            instance_types::JS_STRING_ITERATOR_TYPE => return c"system / JSStringIterator".p(),
            instance_types::JS_TEMPORAL_DURATION_TYPE => return c"system / JSTemporalDuration".p(),
            instance_types::JS_TEMPORAL_INSTANT_TYPE => return c"system / JSTemporalInstant".p(),
            instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE => return c"system / JSTemporalPlainDate".p(),
            instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE => return c"system / JSTemporalPlainDateTime".p(),
            instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE => return c"system / JSTemporalPlainMonthDay".p(),
            instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE => return c"system / JSTemporalPlainTime".p(),
            instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE => return c"system / JSTemporalPlainYearMonth".p(),
            instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE => return c"system / JSTemporalZonedDateTime".p(),
            instance_types::JS_V8_BREAK_ITERATOR_TYPE => return c"system / JSV8BreakIterator".p(),
            instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE => return c"system / JSValidIteratorWrapper".p(),
            instance_types::JS_WEAK_REF_TYPE => return c"system / JSWeakRef".p(),
            instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE => return c"system / WasmCustomMapWrapper".p(),
            instance_types::WASM_EXCEPTION_PACKAGE_TYPE => return c"system / WasmExceptionPackage".p(),
            instance_types::WASM_GLOBAL_OBJECT_TYPE => return c"system / WasmGlobalObject".p(),
            instance_types::WASM_INSTANCE_OBJECT_TYPE => return c"system / WasmInstanceObject".p(),
            instance_types::WASM_MEMORY_OBJECT_TYPE => return c"system / WasmMemoryObject".p(),
            instance_types::WASM_MODULE_OBJECT_TYPE => return c"system / WasmModuleObject".p(),
            instance_types::WASM_SUSPENDING_OBJECT_TYPE => return c"system / WasmSuspendingObject".p(),
            instance_types::WASM_TABLE_OBJECT_TYPE => return c"system / WasmTableObject".p(),
            instance_types::WASM_TAG_OBJECT_TYPE => return c"system / WasmTagObject".p(),
            instance_types::WASM_VALUE_OBJECT_TYPE => return c"system / WasmValueObject".p(),
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE => {
                return c"system / UncompiledDataWithPreparseData".p();
            }
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE => {
                return c"system / UncompiledDataWithoutPreparseData".p();
            }
            instance_types::REG_EXP_DATA_TYPE => return c"system / RegExpData".p(),
            instance_types::WASM_FUNCTION_DATA_TYPE => return c"system / WasmFunctionData".p(),
            instance_types::MAP_TYPE => return c"system / Map".p(),
            instance_types::FIXED_ARRAY_TYPE => return c"system / FixedArray".p(),
            instance_types::HASH_TABLE_TYPE => return c"system / HashTable".p(),
            instance_types::WEAK_FIXED_ARRAY_TYPE => return c"system / WeakFixedArray".p(),
            instance_types::JS_OBJECT_TYPE => return c"system / JSObject".p(),
            instance_types::JS_MODULE_NAMESPACE_TYPE => return c"system / JSModuleNamespace".p(),
            instance_types::JS_API_OBJECT_TYPE => return c"system / JSApiObject".p(),
            instance_types::JS_TYPED_ARRAY_TYPE => return c"system / JSTypedArray".p(),
            instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE => return c"system / JSFunctionWithPrototype".p(),
            instance_types::JS_ITERATOR_ZIP_HELPER_TYPE => return c"system / JSIteratorZipHelper".p(),
            instance_types::JS_DISPOSABLE_STACK_BASE_TYPE => return c"system / JSDisposableStackBase".p(),
            instance_types::JS_GENERATOR_OBJECT_TYPE => return c"system / JSGeneratorObject".p(),
            instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE => return c"system / JSObjectWithEmbedderSlots".p(),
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
            instance_types::WASM_NULL_TYPE => return c"system / WasmNull".p(),
            _ => {}
        }
        // Avoid undefined behavior for enum values not handled by the exhaustive
        // switch, since they're read from inside the sandbox.
        unreachable!()
    }

    pub unsafe fn get_system_entry_type(&self, object: TaggedHeapObject) -> HeapEntryType {
        let type_ = object.map().instance_type();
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
        if (is_map(type_) && !MemoryChunk::from_heap_object_heap_object(object).in_read_only_space())
            || is_descriptor_array(type_)
            || is_transition_array(type_)
            || is_prototype_info(type_)
            || is_enum_cache(type_)
        {
            return HeapEntryType::ObjectShape;
        }
        HeapEntryType::Native
    }

    pub unsafe fn populate_line_ends(&self) {
        rt::scoped!(VectorScriptHandle, scripts = VectorScriptHandle::new());
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        {
            rt::local!(iterator = ScriptIterator::construct(self.isolate()));
            let mut script = iterator.next();
            while !script.base.is_null() {
                if !script.has_line_ends() {
                    scripts.push_back_move(handle::<_, Handle_2<Script>>(script, self.isolate()));
                }
                script = iterator.next();
            }
        }
        for script in rt::each(scripts.begin_mut().__i, scripts.end_mut().__i) {
            let no_gc = DisallowGarbageCollection::new();
            rt::temp!(t, SmallVector<i32, 32>);
            self.snapshot.add_script_line_ends(script.id(), {
                script.get_line_ends(t.p(), no_gc.p());
                t.live()
            });
        }
    }

    pub unsafe fn record_script_sources(&self) {
        rt::local!(iterator = ScriptIterator::construct(self.isolate()));
        let mut script = iterator.next();
        while !script.base.is_null() {
            'next: {
                let source = TaggedObject::from_tagged_impl(script.source().base.base);
                if !heap_object::is_string(source) {
                    break 'next;
                }
                // While script sources are flattened, the source isn't guaranteed to be a
                // sequential string. A ConsString for example flattens to
                // ConsString(<flattened>, "").
                let mut current = cast::<String, Object, _, Tagged<String>>(source);
                while RawHashSetObjectHasher::insert_value(&self.script_sources, current).second {
                    if is_cons_string(current.base) {
                        current = cast::<ConsString, String, _, Tagged<ConsString>>(current).first();
                    } else if is_sliced_string_heap_object(current.base) {
                        current = cast::<SlicedString, String, _, Tagged<SlicedString>>(current).parent();
                    } else if is_thin_string_heap_object(current.base) {
                        current.assign::<InternalizedString, _>(
                            cast::<ThinString, String, _, Tagged<ThinString>>(current).actual(),
                        );
                    } else {
                        break;
                    }
                }
            }
            script = iterator.next();
        }
    }

    pub unsafe fn estimate_objects_count(&self) -> u32 {
        rt::object!(it = CombinedHeapObjectIterator::construct(self.heap, HeapObjectsFiltering::NoFiltering));
        let mut objects_count: u32 = 0;
        // Avoid overflowing the objects count. In worst case, we will show the same
        // progress for a longer period of time, but we do not expect to have that
        // many objects.
        while !it.next().is_null() && objects_count != u32::MAX {
            objects_count = objects_count.wrapping_add(1);
        }
        objects_count
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedReferencesExtractor {
    pub base: ObjectVisitorWithCageBases,
    pub generator: Ptr<V8HeapExplorer>,
    pub parent_obj: TaggedHeapObject,
    pub parent_start: CompressedMaybeObjectSlot,
    pub parent_end: CompressedMaybeObjectSlot,
    pub parent: Ptr<HeapEntry>,
    pub next_index: i32,
}

rt::derives!(IndexedReferencesExtractor, base: ObjectVisitorWithCageBases);

impl IndexedReferencesExtractor {
    #[inline]
    pub unsafe fn destroy(&self) { ObjectVisitorWithCageBases::destroy(self); }

    #[inline]
    pub unsafe fn new(generator: Ptr<V8HeapExplorer>, parent_obj: TaggedHeapObject, parent: Ptr<HeapEntry>) -> Self {
        let mut this = Self {
            base: ObjectVisitorWithCageBases::new(generator.isolate()),
            generator,
            parent_obj,
            parent_start: rt::room!(CompressedMaybeObjectSlot),
            parent_end: rt::room!(CompressedMaybeObjectSlot),
            parent: Ptr::null(),
            next_index: 0,
        };
        this.vptr = Ptr::new(rt::table!(INDEXED_REFERENCES_EXTRACTOR_VTABLE));
        this.parent_start = this.parent_obj.raw_maybe_weak_field(0);
        this.parent_end = this.parent_obj.raw_maybe_weak_field(this.parent_obj.size());
        this.parent = parent;
        this.next_index = 0;
        this
    }

    #[inline]
    pub unsafe fn visit_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        self.visit_pointers_compressed_maybe_object_slot(
            host,
            CompressedMaybeObjectSlot::from_slot_base(start.base),
            CompressedMaybeObjectSlot::from_slot_base(end.base),
        );
    }

    #[inline]
    pub unsafe fn visit_map_pointer(&self, object: TaggedHeapObject) {
        self.visit_slot_impl_compressed_object_slot(self.cage_base(), object.map_slot());
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        // [start,end) must be a sub-region of [parent_start, parent_end), i.e.
        // all the slots must point inside the object.
        let _cmp = cmp_le_impl(self.parent_start, start);
        rt::check!(_cmp, v8_fatal, c"parent_start_ <= start");
        let _cmp = cmp_le_impl(end, self.parent_end);
        rt::check!(_cmp, v8_fatal, c"end <= parent_end_");
        let slot = start;
        while slot.lt(end.base) {
            self.visit_slot_impl_compressed_maybe_object_slot(self.cage_base(), slot);
            slot.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(&self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        self.visit_slot_impl(self.code_cage_base(), slot);
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer(
        &self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        self.visit_slot_impl_trusted_pointer_slot(self.generator.isolate(), slot);
    }

    #[inline]
    pub unsafe fn visit_protected_pointer(&self, host: Tagged<TrustedObject>, slot: ProtectedPointerSlot) {
        // TODO(saelo): the cage base doesn't currently matter as it isn't used,
        // but technically we should either use the trusted cage base here or
        // remove the cage_base parameter.
        let unused_cage_base = PtrComprCageBase::new(NULL_ADDRESS);
        self.visit_slot_impl(unused_cage_base, slot);
    }

    #[inline]
    pub unsafe fn visit_protected_pointer_protected_maybe_object_slot(
        &self,
        host: Tagged<TrustedObject>,
        slot: ProtectedMaybeObjectSlot,
    ) {
        // TODO(saelo): the cage base doesn't currently matter as it isn't used,
        // but technically we should either use the trusted cage base here or
        // remove the cage_base parameter.
        let unused_cage_base = PtrComprCageBase::new(NULL_ADDRESS);
        self.visit_slot_impl_protected_maybe_object_slot(unused_cage_base, slot);
    }

    #[inline]
    pub unsafe fn visit_js_dispatch_table_entry(&self, host: TaggedHeapObject, handle: JSDispatchHandle) {
        // TODO(saelo): implement proper support for these fields here, similar to
        // how we handle indirect pointer or protected pointer fields.
        // Currently we only expect to see FeedbackCells or JSFunctions here.
        if is_js_function_heap_object(host) {
            let field_index = (offset_of!(JSFunction, dispatch_handle) / TAGGED_SIZE as usize) as i32;
            check_5!(
                self.generator.visited_fields.index_mut(field_index as usize),
                c"generator_->visited_fields_[field_index]"
            );
            Ptr::to(&mut self.generator.visited_fields.index_mut(field_index as usize)).assign(false);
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
        &self,
        isolate_or_cage_base: Ptr<Isolate>,
        slot: TrustedPointerSlot,
    ) {
        let field_index =
            (slot.address().wrapping_sub(self.parent_start.address()) as i32 as usize / SLOT_DATA_SIZE_U32) as i32;
        // DCHECK_GE(field_index, 0);
        if self.generator.visited_fields.index_mut(field_index as usize).to_bool() {
            Ptr::to(&mut self.generator.visited_fields.index_mut(field_index as usize)).assign(false);
        } else {
            let mut heap_object = TaggedHeapObject::new();
            let loaded_value = slot.load(IsolateForSandbox::from_isolate(isolate_or_cage_base));
            if loaded_value.get_heap_object_if_strong_strong(heap_object.p()) {
                self.visit_heap_object_impl(heap_object, field_index);
            } else if loaded_value.get_heap_object_if_weak_strong(heap_object.p()) {
                self.generator.set_weak_reference(
                    self.parent,
                    {
                        let v = self.next_index;
                        self.m().next_index = v.wrapping_add(1);
                        v
                    },
                    TaggedObject::from_tagged_impl(heap_object.base),
                    optional_2::new(),
                );
            }
        }
    }

    #[inline(always)]
    pub unsafe fn visit_slot_impl_compressed_maybe_object_slot(
        &self,
        isolate_or_cage_base: PtrComprCageBase,
        slot: CompressedMaybeObjectSlot,
    ) {
        let field_index =
            (slot.address().wrapping_sub(self.parent_start.address()) as i32 as usize / SLOT_DATA_SIZE_U32) as i32;
        // DCHECK_GE(field_index, 0);
        if self.generator.visited_fields.index_mut(field_index as usize).to_bool() {
            Ptr::to(&mut self.generator.visited_fields.index_mut(field_index as usize)).assign(false);
        } else {
            let mut heap_object = TaggedHeapObject::new();
            let loaded_value = slot.load_with_cage_base(isolate_or_cage_base);
            if loaded_value.get_heap_object_if_strong_weak(heap_object.p()) {
                self.visit_heap_object_impl(heap_object, field_index);
            } else if loaded_value.get_heap_object_if_weak_weak(heap_object.p()) {
                self.generator.set_weak_reference(
                    self.parent,
                    {
                        let v = self.next_index;
                        self.m().next_index = v.wrapping_add(1);
                        v
                    },
                    TaggedObject::from_tagged_impl(heap_object.base),
                    optional_2::new(),
                );
            }
        }
    }

    #[inline(always)]
    pub unsafe fn visit_slot_impl_compressed_object_slot(
        &self,
        isolate_or_cage_base: PtrComprCageBase,
        slot: CompressedObjectSlot,
    ) {
        let field_index =
            (slot.address().wrapping_sub(self.parent_start.address()) as i32 as usize / SLOT_DATA_SIZE_U32) as i32;
        // DCHECK_GE(field_index, 0);
        if self.generator.visited_fields.index_mut(field_index as usize).to_bool() {
            Ptr::to(&mut self.generator.visited_fields.index_mut(field_index as usize)).assign(false);
        } else {
            let mut heap_object = TaggedHeapObject::new();
            let loaded_value = slot.load_with_cage_base(isolate_or_cage_base);
            if loaded_value.get_heap_object_if_strong_strong(heap_object.p()) {
                self.visit_heap_object_impl(heap_object, field_index);
            } else if loaded_value.get_heap_object_if_weak_strong(heap_object.p()) {
                self.generator.set_weak_reference(
                    self.parent,
                    {
                        let v = self.next_index;
                        self.m().next_index = v.wrapping_add(1);
                        v
                    },
                    TaggedObject::from_tagged_impl(heap_object.base),
                    optional_2::new(),
                );
            }
        }
    }

    #[inline(always)]
    pub unsafe fn visit_slot_impl_protected_maybe_object_slot(
        &self,
        isolate_or_cage_base: PtrComprCageBase,
        slot: ProtectedMaybeObjectSlot,
    ) {
        let field_index = (slot.base.base.address().wrapping_sub(self.parent_start.address()) as i32 as usize
            / SLOT_DATA_SIZE_U32) as i32;
        // DCHECK_GE(field_index, 0);
        if self.generator.visited_fields.index_mut(field_index as usize).to_bool() {
            Ptr::to(&mut self.generator.visited_fields.index_mut(field_index as usize)).assign(false);
        } else {
            let mut heap_object = TaggedHeapObject::new();
            let loaded_value = slot.load_with_cage_base(isolate_or_cage_base);
            if loaded_value.get_heap_object_if_strong_weak(heap_object.p()) {
                self.visit_heap_object_impl(heap_object, field_index);
            } else if loaded_value.get_heap_object_if_weak_weak(heap_object.p()) {
                self.generator.set_weak_reference(
                    self.parent,
                    {
                        let v = self.next_index;
                        self.m().next_index = v.wrapping_add(1);
                        v
                    },
                    TaggedObject::from_tagged_impl(heap_object.base),
                    optional_2::new(),
                );
            }
        }
    }

    #[inline(always)]
    pub unsafe fn visit_slot_impl<T: Copy>(
        &self,
        isolate_or_cage_base: PtrComprCageBase,
        slot: OffHeapCompressedObjectSlot<T>,
    ) where
        T: DecompressTagged,
    {
        let field_index =
            (slot.address().wrapping_sub(self.parent_start.address()) as i32 as usize / SLOT_DATA_SIZE_U32) as i32;
        // DCHECK_GE(field_index, 0);
        if self.generator.visited_fields.index_mut(field_index as usize).to_bool() {
            Ptr::to(&mut self.generator.visited_fields.index_mut(field_index as usize)).assign(false);
        } else {
            let mut heap_object = TaggedHeapObject::new();
            let loaded_value = slot.load_with_cage_base(isolate_or_cage_base);
            if loaded_value.get_heap_object_if_strong_strong(heap_object.p()) {
                self.visit_heap_object_impl(heap_object, field_index);
            } else if loaded_value.get_heap_object_if_weak_strong(heap_object.p()) {
                self.generator.set_weak_reference(
                    self.parent,
                    {
                        let v = self.next_index;
                        self.m().next_index = v.wrapping_add(1);
                        v
                    },
                    TaggedObject::from_tagged_impl(heap_object.base),
                    optional_2::new(),
                );
            }
        }
    }

    #[inline(always)]
    pub unsafe fn visit_heap_object_impl(&self, heap_object: TaggedHeapObject, field_index: i32) {
        rt::dcheck!(-1 <= field_index);
        // The last parameter {field_offset} is only used to check some well-known
        // skipped references, so passing -1 * TAGGED_SIZE for objects embedded
        // into code is fine.
        self.generator.set_hidden_reference(
            self.parent_obj,
            self.parent,
            {
                let v = self.next_index;
                self.m().next_index = v.wrapping_add(1);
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
        type_info: ptr::null(),
        slots: IndexedReferencesExtractorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                (*p0).visit_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                (*p0).visit_pointers_compressed_maybe_object_slot(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointers(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_ephemeron(
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_code_target: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_code_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_external_pointer(rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                (*p0).visit_trusted_pointer(rt::same_bytes(p1), p2, TrustedPointerMode::from_raw(p3))
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                (*p0).visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                (*p0).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_map_pointer: |p0, p1| unsafe { (*p0).visit_map_pointer(rt::same_bytes(p1)) },
        },
    },));

impl V8HeapExplorer {
    pub unsafe fn extract_references(&self, entry: Ptr<HeapEntry>, obj: TaggedHeapObject) {
        if is_js_global_proxy_heap_object(obj) {
            self.extract_js_global_proxy_references(entry, cast::<JSGlobalProxy, HeapObject, _, _>(obj));
        } else if is_js_array_buffer_heap_object(obj) {
            self.extract_js_array_buffer_references(entry, cast::<JSArrayBuffer, HeapObject, _, _>(obj));
        } else if is_js_object_heap_object(obj) {
            if is_js_weak_set_heap_object(obj) {
                self.extract_js_weak_collection_references(
                    entry,
                    Tagged::from_tagged(cast::<JSWeakSet, HeapObject, _, Tagged<JSWeakSet>>(obj)),
                );
            } else if is_js_weak_map_heap_object(obj) {
                self.extract_js_weak_collection_references(
                    entry,
                    Tagged::from_tagged(cast::<JSWeakMap, HeapObject, _, Tagged<JSWeakMap>>(obj)),
                );
            } else if is_js_set_heap_object(obj) {
                self.extract_js_collection_references(
                    entry,
                    Tagged::from_tagged(cast::<JSSet, HeapObject, _, Tagged<JSSet>>(obj)),
                );
            } else if is_js_map_heap_object(obj) {
                self.extract_js_collection_references(
                    entry,
                    Tagged::from_tagged(cast::<JSMap, HeapObject, _, Tagged<JSMap>>(obj)),
                );
            } else if is_js_promise_heap_object(obj) {
                self.extract_js_promise_references(entry, cast::<JSPromise, HeapObject, _, _>(obj));
            } else if is_js_generator_object_heap_object(obj) {
                self.extract_js_generator_object_references(entry, cast::<JSGeneratorObject, HeapObject, _, _>(obj));
            } else if is_js_weak_ref_heap_object(obj) {
                self.extract_js_weak_ref_references(entry, cast::<JSWeakRef, HeapObject, _, _>(obj));
            } else if is_js_disposable_stack_base(obj) {
                self.extract_js_disposable_stack_references(
                    entry,
                    cast::<JSDisposableStackBase, HeapObject, _, _>(obj),
                );
            } else if is_wasm_instance_object_heap_object(obj) {
                self.extract_wasm_instance_object_references(cast::<WasmInstanceObject, HeapObject, _, _>(obj), entry);
            } else if is_wasm_module_object_heap_object(obj) {
                self.extract_wasm_module_object_references(cast::<WasmModuleObject, HeapObject, _, _>(obj), entry);
            }
            self.extract_js_object_references(entry, cast::<JSObject, HeapObject, _, _>(obj));
        } else if is_string_heap_object(obj) {
            self.extract_string_references(entry, cast::<String, HeapObject, _, _>(obj));
        } else if is_symbol_heap_object(obj) {
            self.extract_symbol_references(entry, cast::<Symbol, HeapObject, _, _>(obj));
        } else if is_wasm_custom_map_heap_object(obj) {
            // Must check this before {is_map} below due to instance type ranges.
            self.extract_wasm_custom_map_references(cast::<WasmCustomMap, HeapObject, _, _>(obj), entry);
        } else if is_map_heap_object(obj) {
            self.extract_map_references(entry, cast::<Map, HeapObject, _, _>(obj));
        } else if is_shared_function_info_heap_object(obj) {
            self.extract_shared_function_info_references(entry, cast::<SharedFunctionInfo, HeapObject, _, _>(obj));
        } else if is_script_heap_object(obj) {
            self.extract_script_references(entry, cast::<Script, HeapObject, _, _>(obj));
        } else if is_accessor_info_heap_object(obj) {
            self.extract_accessor_info_references(entry, cast::<AccessorInfo, HeapObject, _, _>(obj));
        } else if is_accessor_pair_heap_object(obj) {
            self.extract_accessor_pair_references(entry, cast::<AccessorPair, HeapObject, _, _>(obj));
        } else if is::<HeapObject, _, CastTraitsImpl<Code>, CastTraitsCode, (), _, CastTraitsCode, (), _, _, _, _>(obj)
        {
            self.extract_code_references(entry, trusted_cast::<Code, HeapObject, _, _>(obj));
        } else if is::<
            HeapObject,
            _,
            CastTraitsImpl<InstructionStream>,
            CastTraitsInstructionStream,
            (),
            _,
            CastTraitsInstructionStream,
            (),
            _,
            _,
            _,
            _,
        >(obj)
        {
            self.extract_instruction_stream_references(entry, trusted_cast::<InstructionStream, HeapObject, _, _>(obj));
        } else if is_cell_heap_object(obj) {
            self.extract_cell_references(entry, cast::<Cell, HeapObject, _, _>(obj));
        } else if is_feedback_cell_heap_object(obj) {
            self.extract_feedback_cell_references(entry, cast::<FeedbackCell, HeapObject, _, _>(obj));
        } else if is_property_cell_heap_object(obj) {
            self.extract_property_cell_references(entry, cast::<PropertyCell, HeapObject, _, _>(obj));
        } else if is_prototype_info_heap_object(obj) {
            self.extract_prototype_info_references(entry, cast::<PrototypeInfo, HeapObject, _, _>(obj));
        } else if is_allocation_site_heap_object(obj) {
            self.extract_allocation_site_references(entry, cast::<AllocationSite, HeapObject, _, _>(obj));
        } else if is_array_boilerplate_description_heap_object(obj) {
            self.extract_array_boilerplate_description_references(
                entry,
                cast::<ArrayBoilerplateDescription, HeapObject, _, _>(obj),
            );
        } else if is_regexp_boilerplate_description_heap_object(obj) {
            self.extract_regexp_boilerplate_description_references(
                entry,
                cast::<RegExpBoilerplateDescription, HeapObject, _, _>(obj),
            );
        } else if is_feedback_vector_heap_object(obj) {
            self.extract_feedback_vector_references(entry, cast::<FeedbackVector, HeapObject, _, _>(obj));
        } else if is_descriptor_array_heap_object(obj) {
            self.extract_descriptor_array_references(entry, cast::<DescriptorArray, HeapObject, _, _>(obj));
        } else if heap_object::is_enum_cache(obj) {
            self.extract_enum_cache_references(entry, cast::<EnumCache, HeapObject, _, _>(obj));
        } else if heap_object::is_transition_array(obj) {
            self.extract_transition_array_references(entry, cast::<TransitionArray, HeapObject, _, _>(obj));
        } else if is_weak_fixed_array_heap_object(obj) {
            self.extract_weak_array_references_weak_fixed_array(
                WeakFixedArray::offset_of_data_start_weak_fixed_array(),
                entry,
                cast::<WeakFixedArray, HeapObject, _, _>(obj),
            );
        } else if is_weak_array_list_heap_object(obj) {
            self.extract_weak_array_references_weak_array_list(
                WeakArrayList::HEADER_SIZE as i32,
                entry,
                cast::<WeakArrayList, HeapObject, _, _>(obj),
            );
        } else if is_context_heap_object(obj) {
            self.extract_context_references(entry, cast::<Context, HeapObject, _, _>(obj));
        } else if is_ephemeron_hash_table(obj) {
            self.extract_ephemeron_hash_table_references(entry, cast::<EphemeronHashTable, HeapObject, _, _>(obj));
        } else if is_fixed_array_heap_object(obj) {
            self.extract_fixed_array_references(entry, cast::<FixedArray, HeapObject, _, _>(obj));
        } else if is_weak_cell(obj) {
            self.extract_weak_cell_references(entry, cast::<WeakCell, HeapObject, _, _>(obj));
        } else if is_heap_number_heap_object(obj) {
            self.extract_number_reference(entry, TaggedObject::from_tagged_impl(obj.base));
        } else if is::<
            HeapObject,
            _,
            CastTraitsImpl<BytecodeArray>,
            CastTraitsBytecodeArray,
            (),
            _,
            CastTraitsBytecodeArray,
            (),
            _,
            _,
            _,
            _,
        >(obj)
        {
            self.extract_bytecode_array_references(entry, trusted_cast::<BytecodeArray, HeapObject, _, _>(obj));
        } else if is_scope_info_heap_object(obj) {
            self.extract_scope_info_references(entry, cast::<ScopeInfo, HeapObject, _, _>(obj));
        } else if is_cpp_heap_external_object_heap_object(obj) {
            self.extract_cpp_heap_external_references(entry, cast::<CppHeapExternalObject, HeapObject, _, _>(obj));
        } else if is_cpp_gc_managed_base_heap_object(obj) {
            self.extract_cpp_gc_managed_base_references(entry, cast::<CppGCManagedBase, HeapObject, _, _>(obj));
        } else if is_wasm_struct_heap_object(obj) {
            self.extract_wasm_struct_references(cast::<WasmStruct, HeapObject, _, _>(obj), entry);
        } else if is_wasm_array_heap_object(obj) {
            self.extract_wasm_array_references(cast::<WasmArray, HeapObject, _, _>(obj), entry);
        } else if is::<
            HeapObject,
            _,
            CastTraitsImpl<WasmTrustedInstanceData>,
            CastTraitsWasmTrustedInstanceData,
            (),
            _,
            CastTraitsWasmTrustedInstanceData,
            (),
            _,
            _,
            _,
            _,
        >(obj)
        {
            self.extract_wasm_trusted_instance_data_references(
                trusted_cast::<WasmTrustedInstanceData, HeapObject, _, _>(obj),
                entry,
            );
        }
    }

    pub unsafe fn extract_js_global_proxy_references(&self, entry: Ptr<HeapEntry>, proxy: Tagged<JSGlobalProxy>) {
        let maybe_context = proxy.get_creation_context();
        if !maybe_context.base.base.base.base.base.has_value() {
            return;
        }
        let native_context = *maybe_context.value_mut();
        self.set_shortcut_reference(
            entry,
            c"native_context".p(),
            TaggedObject::from_tagged_impl(native_context.base.base),
        );
        self.set_shortcut_reference(
            entry,
            c"global_object".p(),
            TaggedObject::from_tagged_impl(native_context.global_object().base.base),
        );
    }

    pub unsafe fn extract_js_object_references(&self, entry: Ptr<HeapEntry>, js_obj: Tagged<JSObject>) {
        let obj = js_obj.base;
        self.extract_property_references(js_obj, entry);
        self.extract_element_references(js_obj, entry);
        self.extract_internal_references(js_obj, entry);
        let isolate = Isolate::from_heap(self.heap);
        rt::local!(
            iter = PrototypeIterator::construct_tagged(
                isolate,
                Tagged::from_tagged(js_obj),
                WhereToStart::StartAtPrototype,
                WhereToEnd::END_AT_NULL
            )
        );
        let roots = ReadOnlyRoots::from_isolate(isolate);
        self.set_property_reference(
            entry,
            Tagged::from_tagged_internalized_string(roots.proto_string()),
            TaggedObject::from_tagged_impl(iter.get_current::<JSPrototype, TaggedUnion<JSPrototype>>().base.base),
            Ptr::null(),
            -1,
        );
        if is_js_bound_function_heap_object(obj) {
            let js_fun = cast::<JSBoundFunction, HeapObject, _, Tagged<JSBoundFunction>>(obj);
            self.tag_object(
                TaggedObject::from_tagged_impl(js_fun.bound_arguments().base.base),
                c"(bound arguments)".p(),
                optional_2::new(),
                false,
            );
            self.set_internal_reference(
                entry,
                c"bindings".p(),
                TaggedObject::from_tagged_impl(js_fun.bound_arguments().base.base),
                offset_of!(JSBoundFunction, bound_arguments) as i32,
            );
            self.set_internal_reference(
                entry,
                c"bound_this".p(),
                js_fun.bound_this().base,
                offset_of!(JSBoundFunction, bound_this) as i32,
            );
            self.set_internal_reference(
                entry,
                c"bound_function".p(),
                TaggedObject::from_tagged_impl(js_fun.bound_target_function().base.base),
                offset_of!(JSBoundFunction, bound_target_function) as i32,
            );
            let bindings = js_fun.bound_arguments();
            let bindings_len = *Ptr::to(&mut bindings.ulength()).value_move();
            for i in 0..bindings_len {
                let reference_name = self.names.get_formatted(c"bound_argument_%d".p(), rt::va!(i));
                self.set_shortcut_reference(entry, reference_name, bindings.get(i));
            }
        } else if is_js_function_heap_object(obj) {
            let js_fun = cast::<JSFunction, JSObject, _, Tagged<JSFunction>>(js_obj);
            if js_fun.has_prototype_slot() {
                let proto_or_map = js_fun.prototype_or_initial_map(ACQUIRE_LOAD).base;
                if is_js_receiver_heap_object(proto_or_map) {
                    // The field contains the "prototype" property value.
                    self.set_property_reference(
                        entry,
                        Tagged::from_tagged_internalized_string(roots.prototype_string()),
                        js_fun.prototype().base,
                        Ptr::null(),
                        offset_of!(JSFunctionWithPrototype, prototype_or_initial_map) as i32,
                    );
                } else if !is_the_hole_tagged(proto_or_map) {
                    // The function's "prototype" property value is stored indirectly
                    // (either in initial map or in Tuple2).
                    self.set_property_reference(
                        entry,
                        Tagged::from_tagged_internalized_string(roots.prototype_string()),
                        js_fun.prototype().base,
                        Ptr::null(),
                        -1,
                    );
                    if is_tuple2_heap_object(proto_or_map) {
                        let tuple = cast::<Tuple2, HeapObject, _, Tagged<Tuple2>>(proto_or_map);
                        self.tag_object(
                            TaggedObject::from_tagged_impl(tuple.base.base),
                            c"(non-instance prototype tuple)".p(),
                            optional_2::new(),
                            false,
                        );
                        self.set_internal_reference(
                            entry,
                            c"non_instance_prototype_tuple".p(),
                            TaggedObject::from_tagged_impl(tuple.base.base),
                            offset_of!(JSFunctionWithPrototype, prototype_or_initial_map) as i32,
                        );
                    } else {
                        rt::dcheck!(is_map_heap_object(proto_or_map));
                        self.set_internal_reference(
                            entry,
                            c"initial_map".p(),
                            TaggedObject::from_tagged_impl(proto_or_map.base),
                            offset_of!(JSFunctionWithPrototype, prototype_or_initial_map) as i32,
                        );
                    }
                }
            }
            let shared_info = js_fun.shared();
            self.tag_object(
                TaggedObject::from_tagged_impl(js_fun.raw_feedback_cell().base.base),
                c"(function feedback cell)".p(),
                optional_2::new(),
                false,
            );
            self.set_internal_reference(
                entry,
                c"feedback_cell".p(),
                TaggedObject::from_tagged_impl(js_fun.raw_feedback_cell().base.base),
                offset_of!(JSFunction, feedback_cell) as i32,
            );
            self.tag_object(
                TaggedObject::from_tagged_impl(shared_info.base.base),
                c"(shared function info)".p(),
                optional_2::new(),
                false,
            );
            self.set_internal_reference(
                entry,
                c"shared".p(),
                TaggedObject::from_tagged_impl(shared_info.base.base),
                offset_of!(JSFunction, shared_function_info) as i32,
            );
            self.tag_object(
                TaggedObject::from_tagged_impl(js_fun.context().base.base),
                c"(context)".p(),
                optional_2::new(),
                false,
            );
            self.set_internal_reference(
                entry,
                c"context".p(),
                TaggedObject::from_tagged_impl(js_fun.context().base.base),
                offset_of!(JSFunction, context) as i32,
            );
            let handle = js_fun.dispatch_handle();
            if !eq_2(handle, NULL_JS_DISPATCH_HANDLE) {
                self.set_internal_reference(
                    entry,
                    c"code".p(),
                    TaggedObject::from_tagged_impl(js_fun.code(IsolateForSandbox::from_isolate(isolate)).base.base),
                    offset_of!(JSFunction, dispatch_handle) as i32,
                );
            } else {
                self.mark_visited_field(offset_of!(JSFunction, dispatch_handle) as i32);
            }
        } else if is_js_global_object_heap_object(obj) {
            let global_obj = cast::<JSGlobalObject, HeapObject, _, Tagged<JSGlobalObject>>(obj);
            self.set_internal_reference(
                entry,
                c"global_proxy".p(),
                TaggedObject::from_tagged_impl(global_obj.raw_global_proxy().base),
                offset_of!(JSGlobalObject, global_proxy) as i32,
            );
        } else if is_js_array_buffer_view_heap_object(obj) {
            let view = cast::<JSArrayBufferView, HeapObject, _, Tagged<JSArrayBufferView>>(obj);
            self.set_internal_reference(
                entry,
                c"buffer".p(),
                TaggedObject::from_tagged_impl(view.buffer().base.base),
                offset_of!(JSArrayBufferView, buffer) as i32,
            );
        }
        self.tag_object(js_obj.raw_properties_or_hash().base, c"(object properties)".p(), optional_2::new(), false);
        self.set_internal_reference(
            entry,
            c"properties".p(),
            js_obj.raw_properties_or_hash().base,
            offset_of!(JSObject, base.properties_or_hash) as i32,
        );
        self.tag_object(
            TaggedObject::from_tagged_impl(js_obj.elements().base.base),
            c"(object elements)".p(),
            optional_2::new(),
            false,
        );
        self.set_internal_reference(
            entry,
            c"elements".p(),
            TaggedObject::from_tagged_impl(js_obj.elements().base.base),
            offset_of!(JSObject, elements) as i32,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalDataEntryAllocator {
    pub base: HeapEntriesAllocator,
    pub size: usize,
    pub explorer: Ptr<V8HeapExplorer>,
    pub name: Ptr<i8>,
}

rt::derives!(ExternalDataEntryAllocator, base: HeapEntriesAllocator);

impl ExternalDataEntryAllocator {
    #[inline]
    pub unsafe fn destroy(&self) { HeapEntriesAllocator::destroy(self); }

    #[inline]
    pub unsafe fn new(size: usize, explorer: Ptr<V8HeapExplorer>, name: Ptr<i8>) -> Self {
        let mut this = Self { base: HeapEntriesAllocator::new(), size, explorer, name };
        this.vptr = Ptr::new(rt::table!(EXTERNAL_DATA_ENTRY_ALLOCATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn allocate_entry(&self, ptr: Ptr<rt::c_void>) -> Ptr<HeapEntry> {
        self.explorer.add_entry_usize(ptr.raw() as usize, HeapEntryType::Native, self.name, self.size)
    }

    #[inline]
    pub unsafe fn allocate_entry_smi(&self, smi: TaggedSmi) -> Ptr<HeapEntry> { unreachable!() }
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
        type_info: ptr::null(),
        slots: ExternalDataEntryAllocatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            allocate_entry: |p0, p1| unsafe {
                let p_ = (*p0).allocate_entry(Ptr::new(p1));
                p_.raw()
            },
            allocate_entry_2: |p0, p1| unsafe {
                let p_ = (*p0).allocate_entry_smi(rt::same_bytes(p1));
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringRecorder {
    pub base: SharedMemoryUsageRecorder,
    pub entry: Ptr<HeapEntry>,
    pub explorer: Ptr<V8HeapExplorer>,
    pub generator: Ptr<HeapSnapshotGenerator>,
    pub names: Ptr<StringsStorage>,
    pub next_index: i32,
}

rt::derives!(ExternalStringRecorder, base: SharedMemoryUsageRecorder);

impl ExternalStringRecorder {
    #[inline]
    pub unsafe fn new(
        entry: Ptr<HeapEntry>,
        explorer: Ptr<V8HeapExplorer>,
        generator: Ptr<HeapSnapshotGenerator>,
        names: Ptr<StringsStorage>,
    ) -> Self {
        let mut this =
            Self { base: SharedMemoryUsageRecorder::new(), entry, explorer, generator, names, next_index: 1 };
        this.vptr = Ptr::new(rt::table!(EXTERNAL_STRING_RECORDER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn record_shared_memory_usage(&self, location: Ptr<rt::c_void>, size: usize) {
        let mut allocator = ExternalDataEntryAllocator::new(size, self.explorer, c"system / ExternalStringData".p());
        let data_entry = self.generator.find_or_add_entry(location, allocator.p().cast());
        let name = self.names.get_formatted(
            c"%d / backing_store".p(),
            rt::va!({
                let v = self.next_index;
                self.m().next_index = v.wrapping_add(1);
                v
            }),
        );
        self.entry.set_named_reference(
            HeapGraphEdgeType::Internal,
            name,
            data_entry,
            self.generator,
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
        type_info: ptr::null(),
        slots: ExternalStringRecorderVtable {
            record_shared_memory_usage: |p0, p1, p2| unsafe { (*p0).record_shared_memory_usage(Ptr::new(p1), p2) },
        },
    },));

impl V8HeapExplorer {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn extract_string_references(&self, entry: Ptr<HeapEntry>, string: Tagged<String>) {
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"length".p(), string.length() as i32);
        if self.names.needs_truncation(string.length()) && !self.is_script_source(string) {
            self.add_bool_edge(entry, HeapGraphEdgeType::Internal, c"truncated".p(), true);
            self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"hash".p(), string.ensure_hash() as i32);
        }
        if !string.is_one_byte_representation() {
            self.add_bool_edge(entry, HeapGraphEdgeType::Internal, c"two_byte_representation".p(), true);
        }
        if is_cons_string(string.base) {
            let cs = cast::<ConsString, String, _, Tagged<ConsString>>(string);
            self.set_internal_reference(
                entry,
                c"first".p(),
                TaggedObject::from_tagged_impl(cs.first().base.base),
                offset_of!(ConsString, first) as i32,
            );
            self.set_internal_reference(
                entry,
                c"second".p(),
                TaggedObject::from_tagged_impl(cs.second().base.base),
                offset_of!(ConsString, second) as i32,
            );
        } else if is_sliced_string_heap_object(string.base) {
            let ss = cast::<SlicedString, String, _, Tagged<SlicedString>>(string);
            self.set_internal_reference(
                entry,
                c"parent".p(),
                TaggedObject::from_tagged_impl(ss.parent().base.base),
                offset_of!(SlicedString, parent) as i32,
            );
            self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"offset".p(), (*ss.arrow()).offset());
        } else if is_thin_string_heap_object(string.base) {
            let ts = cast::<ThinString, String, _, Tagged<ThinString>>(string);
            self.set_internal_reference(
                entry,
                c"actual".p(),
                TaggedObject::from_tagged_impl(ts.actual().base.base),
                offset_of!(ThinString, actual) as i32,
            );
        } else if is_external_string_heap_object(string.base) {
            let es = cast::<ExternalString, String, _, Tagged<ExternalString>>(string);
            RawHashSetJSObject::insert::<ExternalString>(&*self.generator.get_cpp_heap_wrappers(), es.p());
            let resource = get_external_string_resource(es);
            if !resource.is_null() {
                let mut recorder = ExternalStringRecorder::new(entry, self.p(), self.generator, self.names);
                resource.dyn_estimate_shared_memory_usage(recorder.p().cast());
            }
        }
    }

    pub unsafe fn extract_symbol_references(&self, entry: Ptr<HeapEntry>, symbol: Tagged<Symbol>) {
        self.set_internal_reference(
            entry,
            c"name".p(),
            TaggedObject::from_tagged_impl(symbol.description().base.base),
            offset_of!(Symbol, description) as i32,
        );
    }

    pub unsafe fn extract_js_collection_references(&self, entry: Ptr<HeapEntry>, collection: Tagged<JSCollection>) {
        self.set_internal_reference(entry, c"table".p(), collection.table(), offset_of!(JSCollection, table) as i32);
    }

    pub unsafe fn extract_js_weak_collection_references(&self, entry: Ptr<HeapEntry>, obj: Tagged<JSWeakCollection>) {
        self.set_internal_reference(entry, c"table".p(), obj.table(), offset_of!(JSWeakCollection, table) as i32);
    }

    pub unsafe fn extract_ephemeron_hash_table_references(
        &self,
        entry: Ptr<HeapEntry>,
        table: Tagged<EphemeronHashTable>,
    ) {
        let range = table.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            let key_index = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
                { ENTRY_SIZE },
                { ELEMENTS_START_INDEX },
            >(i) + ENTRY_KEY_INDEX;
            let value_index =
                ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_value_index(i);
            let key = table.get(key_index as u32);
            let value = table.get(value_index as u32);
            // This stops auto-generating edges for the key and value from the table.
            // All edges are create by CreateEphmeronEdges() below.
            self.mark_visited_field(<TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(key_index));
            self.mark_visited_field(<TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(value_index));
            let key_entry = self.get_entry(key);
            let value_entry = self.get_entry(value);
            let table_entry = self.get_entry(TaggedObject::from_tagged_impl(table.base.base));
            if !key_entry.is_null() && !is_undefined_object(key) {
                if !value_entry.is_null() {
                    self.generator.create_ephemeron_edges(table_entry, key_entry, value_entry);
                }
            }
            begin.inc();
        }
    }

    pub unsafe fn extract_js_disposable_stack_references(
        &self,
        entry: Ptr<HeapEntry>,
        disposable_stack: Tagged<JSDisposableStackBase>,
    ) {
        self.set_internal_reference(
            entry,
            c"stack".p(),
            TaggedObject::from_tagged_impl(disposable_stack.stack().base.base),
            offset_of!(JSDisposableStackBase, stack) as i32,
        );
        self.set_internal_reference(
            entry,
            c"error".p(),
            disposable_stack.error().base,
            offset_of!(JSDisposableStackBase, error) as i32,
        );
        self.set_internal_reference(
            entry,
            c"error_message".p(),
            disposable_stack.error_message().base,
            offset_of!(JSDisposableStackBase, error_message) as i32,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Struct {
    pub index: i32,
    pub name: Ptr<i8>,
}

/// These static arrays are used to prevent excessive code-size in
/// extract_context_references below, which would happen if we called
/// set_internal_reference for every native context field in a macro.
pub static NATIVE_CONTEXT_NAMES: rt::Const<[Struct; 300]> = rt::Const::new([
    Struct { index: ContextField::GLOBAL_PROXY_INDEX as i32, name: Ptr::new(c"global_proxy_object".as_ptr()) },
    Struct { index: ContextField::EMBEDDER_DATA_INDEX as i32, name: Ptr::new(c"embedder_data".as_ptr()) },
    Struct {
        index: ContextField::CONTINUATION_PRESERVED_EMBEDDER_DATA_INDEX as i32,
        name: Ptr::new(c"continuation_preserved_embedder_data".as_ptr()),
    },
    Struct { index: ContextField::GENERATOR_NEXT_INTERNAL as i32, name: Ptr::new(c"generator_next_internal".as_ptr()) },
    Struct {
        index: ContextField::ASYNC_MODULE_EVALUATE_INTERNAL as i32,
        name: Ptr::new(c"async_module_evaluate_internal".as_ptr()),
    },
    Struct { index: ContextField::REFLECT_APPLY_INDEX as i32, name: Ptr::new(c"reflect_apply".as_ptr()) },
    Struct { index: ContextField::REFLECT_CONSTRUCT_INDEX as i32, name: Ptr::new(c"reflect_construct".as_ptr()) },
    Struct { index: ContextField::PERFORM_PROMISE_THEN_INDEX as i32, name: Ptr::new(c"perform_promise_then".as_ptr()) },
    Struct { index: ContextField::PROMISE_THEN_INDEX as i32, name: Ptr::new(c"promise_then".as_ptr()) },
    Struct { index: ContextField::PROMISE_RESOLVE_INDEX as i32, name: Ptr::new(c"promise_resolve".as_ptr()) },
    Struct {
        index: ContextField::FUNCTION_PROTOTYPE_APPLY_INDEX as i32,
        name: Ptr::new(c"function_prototype_apply".as_ptr()),
    },
    Struct { index: ContextField::UINT8_ARRAY_FUN_INDEX as i32, name: Ptr::new(c"uint8_array_fun".as_ptr()) },
    Struct { index: ContextField::INT8_ARRAY_FUN_INDEX as i32, name: Ptr::new(c"int8_array_fun".as_ptr()) },
    Struct { index: ContextField::UINT16_ARRAY_FUN_INDEX as i32, name: Ptr::new(c"uint16_array_fun".as_ptr()) },
    Struct { index: ContextField::INT16_ARRAY_FUN_INDEX as i32, name: Ptr::new(c"int16_array_fun".as_ptr()) },
    Struct { index: ContextField::UINT32_ARRAY_FUN_INDEX as i32, name: Ptr::new(c"uint32_array_fun".as_ptr()) },
    Struct { index: ContextField::INT32_ARRAY_FUN_INDEX as i32, name: Ptr::new(c"int32_array_fun".as_ptr()) },
    Struct { index: ContextField::BIGUINT64_ARRAY_FUN_INDEX as i32, name: Ptr::new(c"biguint64_array_fun".as_ptr()) },
    Struct { index: ContextField::BIGINT64_ARRAY_FUN_INDEX as i32, name: Ptr::new(c"bigint64_array_fun".as_ptr()) },
    Struct {
        index: ContextField::UINT8_CLAMPED_ARRAY_FUN_INDEX as i32,
        name: Ptr::new(c"uint8_clamped_array_fun".as_ptr()),
    },
    Struct { index: ContextField::FLOAT32_ARRAY_FUN_INDEX as i32, name: Ptr::new(c"float32_array_fun".as_ptr()) },
    Struct { index: ContextField::FLOAT64_ARRAY_FUN_INDEX as i32, name: Ptr::new(c"float64_array_fun".as_ptr()) },
    Struct { index: ContextField::FLOAT16_ARRAY_FUN_INDEX as i32, name: Ptr::new(c"float16_array_fun".as_ptr()) },
    Struct {
        index: ContextField::RAB_GSAB_UINT8_ARRAY_MAP_INDEX as i32,
        name: Ptr::new(c"rab_gsab_uint8_array_map".as_ptr()),
    },
    Struct {
        index: ContextField::RAB_GSAB_INT8_ARRAY_MAP_INDEX as i32,
        name: Ptr::new(c"rab_gsab_int8_array_map".as_ptr()),
    },
    Struct {
        index: ContextField::RAB_GSAB_UINT16_ARRAY_MAP_INDEX as i32,
        name: Ptr::new(c"rab_gsab_uint16_array_map".as_ptr()),
    },
    Struct {
        index: ContextField::RAB_GSAB_INT16_ARRAY_MAP_INDEX as i32,
        name: Ptr::new(c"rab_gsab_int16_array_map".as_ptr()),
    },
    Struct {
        index: ContextField::RAB_GSAB_UINT32_ARRAY_MAP_INDEX as i32,
        name: Ptr::new(c"rab_gsab_uint32_array_map".as_ptr()),
    },
    Struct {
        index: ContextField::RAB_GSAB_INT32_ARRAY_MAP_INDEX as i32,
        name: Ptr::new(c"rab_gsab_int32_array_map".as_ptr()),
    },
    Struct {
        index: ContextField::RAB_GSAB_BIGUINT64_ARRAY_MAP_INDEX as i32,
        name: Ptr::new(c"rab_gsab_biguint64_array_map".as_ptr()),
    },
    Struct {
        index: ContextField::RAB_GSAB_BIGINT64_ARRAY_MAP_INDEX as i32,
        name: Ptr::new(c"rab_gsab_bigint64_array_map".as_ptr()),
    },
    Struct {
        index: ContextField::RAB_GSAB_UINT8_CLAMPED_ARRAY_MAP_INDEX as i32,
        name: Ptr::new(c"rab_gsab_uint8_clamped_array_map".as_ptr()),
    },
    Struct {
        index: ContextField::RAB_GSAB_FLOAT32_ARRAY_MAP_INDEX as i32,
        name: Ptr::new(c"rab_gsab_float32_array_map".as_ptr()),
    },
    Struct {
        index: ContextField::RAB_GSAB_FLOAT64_ARRAY_MAP_INDEX as i32,
        name: Ptr::new(c"rab_gsab_float64_array_map".as_ptr()),
    },
    Struct {
        index: ContextField::RAB_GSAB_FLOAT16_ARRAY_MAP_INDEX as i32,
        name: Ptr::new(c"rab_gsab_float16_array_map".as_ptr()),
    },
    Struct {
        index: ContextField::ABSTRACT_MODULE_SOURCE_FUNCTION_INDEX as i32,
        name: Ptr::new(c"abstract_module_source_function".as_ptr()),
    },
    Struct {
        index: ContextField::ABSTRACT_MODULE_SOURCE_PROTOTYPE_INDEX as i32,
        name: Ptr::new(c"abstract_module_source_prototype".as_ptr()),
    },
    Struct {
        index: ContextField::ACCESSOR_PROPERTY_DESCRIPTOR_MAP_INDEX as i32,
        name: Ptr::new(c"accessor_property_descriptor_map".as_ptr()),
    },
    Struct {
        index: ContextField::ALLOW_CODE_GEN_FROM_STRINGS_INDEX as i32,
        name: Ptr::new(c"allow_code_gen_from_strings".as_ptr()),
    },
    Struct { index: ContextField::ARRAY_BUFFER_FUN_INDEX as i32, name: Ptr::new(c"array_buffer_fun".as_ptr()) },
    Struct { index: ContextField::ARRAY_BUFFER_MAP_INDEX as i32, name: Ptr::new(c"array_buffer_map".as_ptr()) },
    Struct {
        index: ContextField::ARRAY_BUFFER_NOINIT_FUN_INDEX as i32,
        name: Ptr::new(c"array_buffer_noinit_fun".as_ptr()),
    },
    Struct { index: ContextField::ARRAY_FUNCTION_INDEX as i32, name: Ptr::new(c"array_function".as_ptr()) },
    Struct { index: ContextField::ARRAY_JOIN_STACK_INDEX as i32, name: Ptr::new(c"array_join_stack".as_ptr()) },
    Struct { index: ContextField::ARRAY_FROM_ASYNC_INDEX as i32, name: Ptr::new(c"from_async".as_ptr()) },
    Struct {
        index: ContextField::ASYNC_FROM_SYNC_ITERATOR_MAP_INDEX as i32,
        name: Ptr::new(c"async_from_sync_iterator_map".as_ptr()),
    },
    Struct {
        index: ContextField::ASYNC_FUNCTION_FUNCTION_INDEX as i32,
        name: Ptr::new(c"async_function_constructor".as_ptr()),
    },
    Struct {
        index: ContextField::ASYNC_FUNCTION_OBJECT_MAP_INDEX as i32,
        name: Ptr::new(c"async_function_object_map".as_ptr()),
    },
    Struct {
        index: ContextField::ASYNC_GENERATOR_FUNCTION_FUNCTION_INDEX as i32,
        name: Ptr::new(c"async_generator_function_function".as_ptr()),
    },
    Struct { index: ContextField::BIGINT_FUNCTION_INDEX as i32, name: Ptr::new(c"bigint_function".as_ptr()) },
    Struct { index: ContextField::BOOLEAN_FUNCTION_INDEX as i32, name: Ptr::new(c"boolean_function".as_ptr()) },
    Struct {
        index: ContextField::BOUND_FUNCTION_WITH_CONSTRUCTOR_MAP_INDEX as i32,
        name: Ptr::new(c"bound_function_with_constructor_map".as_ptr()),
    },
    Struct {
        index: ContextField::BOUND_FUNCTION_WITHOUT_CONSTRUCTOR_MAP_INDEX as i32,
        name: Ptr::new(c"bound_function_without_constructor_map".as_ptr()),
    },
    Struct {
        index: ContextField::CALL_AS_CONSTRUCTOR_DELEGATE_INDEX as i32,
        name: Ptr::new(c"call_as_constructor_delegate".as_ptr()),
    },
    Struct {
        index: ContextField::CALL_AS_FUNCTION_DELEGATE_INDEX as i32,
        name: Ptr::new(c"call_as_function_delegate".as_ptr()),
    },
    Struct { index: ContextField::CALLSITE_FUNCTION_INDEX as i32, name: Ptr::new(c"callsite_function".as_ptr()) },
    Struct {
        index: ContextField::CONTEXT_EXTENSION_FUNCTION_INDEX as i32,
        name: Ptr::new(c"context_extension_function".as_ptr()),
    },
    Struct {
        index: ContextField::DATA_PROPERTY_DESCRIPTOR_MAP_INDEX as i32,
        name: Ptr::new(c"data_property_descriptor_map".as_ptr()),
    },
    Struct { index: ContextField::DATA_VIEW_FUN_INDEX as i32, name: Ptr::new(c"data_view_fun".as_ptr()) },
    Struct { index: ContextField::DATE_FUNCTION_INDEX as i32, name: Ptr::new(c"date_function".as_ptr()) },
    Struct { index: ContextField::DEBUG_CONTEXT_ID_INDEX as i32, name: Ptr::new(c"debug_context_id".as_ptr()) },
    Struct { index: ContextField::EMPTY_FUNCTION_INDEX as i32, name: Ptr::new(c"empty_function".as_ptr()) },
    Struct {
        index: ContextField::ERROR_MESSAGE_FOR_CODE_GEN_FROM_STRINGS_INDEX as i32,
        name: Ptr::new(c"error_message_for_code_gen_from_strings".as_ptr()),
    },
    Struct {
        index: ContextField::ERROR_MESSAGE_FOR_WASM_CODE_GEN_INDEX as i32,
        name: Ptr::new(c"error_message_for_wasm_code_gen".as_ptr()),
    },
    Struct { index: ContextField::ERRORS_THROWN_INDEX as i32, name: Ptr::new(c"errors_thrown".as_ptr()) },
    Struct {
        index: ContextField::EXTRAS_BINDING_OBJECT_INDEX as i32,
        name: Ptr::new(c"extras_binding_object".as_ptr()),
    },
    Struct {
        index: ContextField::FAST_ALIASED_ARGUMENTS_MAP_INDEX as i32,
        name: Ptr::new(c"fast_aliased_arguments_map".as_ptr()),
    },
    Struct {
        index: ContextField::FAST_TEMPLATE_INSTANTIATIONS_CACHE_INDEX as i32,
        name: Ptr::new(c"fast_template_instantiations_cache".as_ptr()),
    },
    Struct { index: ContextField::FUNCTION_FUNCTION_INDEX as i32, name: Ptr::new(c"function_function".as_ptr()) },
    Struct { index: ContextField::FUNCTION_PROTOTYPE_INDEX as i32, name: Ptr::new(c"function_prototype".as_ptr()) },
    Struct {
        index: ContextField::GENERATOR_FUNCTION_FUNCTION_INDEX as i32,
        name: Ptr::new(c"generator_function_function".as_ptr()),
    },
    Struct {
        index: ContextField::GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX as i32,
        name: Ptr::new(c"generator_object_prototype_map".as_ptr()),
    },
    Struct {
        index: ContextField::ASYNC_GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX as i32,
        name: Ptr::new(c"async_generator_object_prototype_map".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_ARRAY_ITERATOR_MAP_INDEX as i32,
        name: Ptr::new(c"initial_array_iterator_map".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_ARRAY_ITERATOR_PROTOTYPE_INDEX as i32,
        name: Ptr::new(c"initial_array_iterator_prototype".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_ARRAY_PROTOTYPE_INDEX as i32,
        name: Ptr::new(c"initial_array_prototype".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_ERROR_PROTOTYPE_INDEX as i32,
        name: Ptr::new(c"initial_error_prototype".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_GENERATOR_PROTOTYPE_INDEX as i32,
        name: Ptr::new(c"initial_generator_prototype".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_ASYNC_ITERATOR_PROTOTYPE_INDEX as i32,
        name: Ptr::new(c"initial_async_iterator_prototype".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_ASYNC_GENERATOR_PROTOTYPE_INDEX as i32,
        name: Ptr::new(c"initial_async_generator_prototype".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_ITERATOR_FUNCTION_INDEX as i32,
        name: Ptr::new(c"initial_iterator_function".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_ITERATOR_HELPER_PROTOTYPE_INDEX as i32,
        name: Ptr::new(c"initial_iterator_helper_prototype".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_ITERATOR_PROTOTYPE_INDEX as i32,
        name: Ptr::new(c"initial_iterator_prototype".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_DISPOSABLE_STACK_PROTOTYPE_INDEX as i32,
        name: Ptr::new(c"initial_disposable_stack_prototype".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_MAP_ITERATOR_PROTOTYPE_INDEX as i32,
        name: Ptr::new(c"initial_map_iterator_prototype".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_MAP_PROTOTYPE_MAP_INDEX as i32,
        name: Ptr::new(c"initial_map_prototype_map".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_OBJECT_PROTOTYPE_INDEX as i32,
        name: Ptr::new(c"initial_object_prototype".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_SET_ITERATOR_PROTOTYPE_INDEX as i32,
        name: Ptr::new(c"initial_set_iterator_prototype".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_SET_PROTOTYPE_INDEX as i32,
        name: Ptr::new(c"initial_set_prototype".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_SET_PROTOTYPE_MAP_INDEX as i32,
        name: Ptr::new(c"initial_set_prototype_map".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_STRING_ITERATOR_MAP_INDEX as i32,
        name: Ptr::new(c"initial_string_iterator_map".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_STRING_ITERATOR_PROTOTYPE_INDEX as i32,
        name: Ptr::new(c"initial_string_iterator_prototype".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_STRING_PROTOTYPE_INDEX as i32,
        name: Ptr::new(c"initial_string_prototype".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_WEAKMAP_PROTOTYPE_MAP_INDEX as i32,
        name: Ptr::new(c"initial_weakmap_prototype_map".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_WEAKSET_PROTOTYPE_MAP_INDEX as i32,
        name: Ptr::new(c"initial_weakset_prototype_map".as_ptr()),
    },
    Struct {
        index: ContextField::INTL_COLLATOR_FUNCTION_INDEX as i32,
        name: Ptr::new(c"intl_collator_function".as_ptr()),
    },
    Struct {
        index: ContextField::INTL_DATE_TIME_FORMAT_FUNCTION_INDEX as i32,
        name: Ptr::new(c"intl_date_time_format_function".as_ptr()),
    },
    Struct {
        index: ContextField::INTL_DISPLAY_NAMES_FUNCTION_INDEX as i32,
        name: Ptr::new(c"intl_display_names_function".as_ptr()),
    },
    Struct {
        index: ContextField::INTL_DURATION_FORMAT_FUNCTION_INDEX as i32,
        name: Ptr::new(c"intl_duration_format_function".as_ptr()),
    },
    Struct {
        index: ContextField::INTL_NUMBER_FORMAT_FUNCTION_INDEX as i32,
        name: Ptr::new(c"intl_number_format_function".as_ptr()),
    },
    Struct { index: ContextField::INTL_LOCALE_FUNCTION_INDEX as i32, name: Ptr::new(c"intl_locale_function".as_ptr()) },
    Struct {
        index: ContextField::INTL_LIST_FORMAT_FUNCTION_INDEX as i32,
        name: Ptr::new(c"intl_list_format_function".as_ptr()),
    },
    Struct {
        index: ContextField::INTL_PLURAL_RULES_FUNCTION_INDEX as i32,
        name: Ptr::new(c"intl_plural_rules_function".as_ptr()),
    },
    Struct {
        index: ContextField::INTL_RELATIVE_TIME_FORMAT_FUNCTION_INDEX as i32,
        name: Ptr::new(c"intl_relative_time_format_function".as_ptr()),
    },
    Struct {
        index: ContextField::INTL_SEGMENTER_FUNCTION_INDEX as i32,
        name: Ptr::new(c"intl_segmenter_function".as_ptr()),
    },
    Struct { index: ContextField::INTL_SEGMENTS_MAP_INDEX as i32, name: Ptr::new(c"intl_segments_map".as_ptr()) },
    Struct {
        index: ContextField::INTL_SEGMENT_DATA_OBJECT_MAP_INDEX as i32,
        name: Ptr::new(c"intl_segment_data_object_map".as_ptr()),
    },
    Struct {
        index: ContextField::INTL_SEGMENT_DATA_OBJECT_WORDLIKE_MAP_INDEX as i32,
        name: Ptr::new(c"intl_segment_data_object_wordlike_map".as_ptr()),
    },
    Struct {
        index: ContextField::INTL_SEGMENT_ITERATOR_MAP_INDEX as i32,
        name: Ptr::new(c"intl_segment_iterator_map".as_ptr()),
    },
    Struct {
        index: ContextField::ITERATOR_FILTER_HELPER_MAP_INDEX as i32,
        name: Ptr::new(c"iterator_filter_helper_map".as_ptr()),
    },
    Struct {
        index: ContextField::ITERATOR_MAP_HELPER_MAP_INDEX as i32,
        name: Ptr::new(c"iterator_map_helper_map".as_ptr()),
    },
    Struct {
        index: ContextField::ITERATOR_TAKE_HELPER_MAP_INDEX as i32,
        name: Ptr::new(c"iterator_take_helper_map".as_ptr()),
    },
    Struct {
        index: ContextField::ITERATOR_DROP_HELPER_MAP_INDEX as i32,
        name: Ptr::new(c"iterator_drop_helper_map".as_ptr()),
    },
    Struct {
        index: ContextField::ITERATOR_FLAT_MAP_HELPER_MAP_INDEX as i32,
        name: Ptr::new(c"iterator_flatMap_helper_map".as_ptr()),
    },
    Struct {
        index: ContextField::ITERATOR_CONCAT_HELPER_MAP_INDEX as i32,
        name: Ptr::new(c"iterator_concat_helper_map".as_ptr()),
    },
    Struct {
        index: ContextField::ITERATOR_ZIP_HELPER_MAP_INDEX as i32,
        name: Ptr::new(c"iterator_zip_helper_map".as_ptr()),
    },
    Struct {
        index: ContextField::ITERATOR_ZIP_KEYED_HELPER_MAP_INDEX as i32,
        name: Ptr::new(c"iterator_zip_keyed_helper_map".as_ptr()),
    },
    Struct { index: ContextField::ITERATOR_FUNCTION_INDEX as i32, name: Ptr::new(c"iterator_function".as_ptr()) },
    Struct {
        index: ContextField::VALID_ITERATOR_WRAPPER_MAP_INDEX as i32,
        name: Ptr::new(c"valid_iterator_wrapper_map".as_ptr()),
    },
    Struct { index: ContextField::ITERATOR_RESULT_MAP_INDEX as i32, name: Ptr::new(c"iterator_result_map".as_ptr()) },
    Struct {
        index: ContextField::JS_ARRAY_PACKED_SMI_ELEMENTS_MAP_INDEX as i32,
        name: Ptr::new(c"js_array_packed_smi_elements_map".as_ptr()),
    },
    Struct {
        index: ContextField::JS_ARRAY_HOLEY_SMI_ELEMENTS_MAP_INDEX as i32,
        name: Ptr::new(c"js_array_holey_smi_elements_map".as_ptr()),
    },
    Struct {
        index: ContextField::JS_ARRAY_PACKED_ELEMENTS_MAP_INDEX as i32,
        name: Ptr::new(c"js_array_packed_elements_map".as_ptr()),
    },
    Struct {
        index: ContextField::JS_ARRAY_HOLEY_ELEMENTS_MAP_INDEX as i32,
        name: Ptr::new(c"js_array_holey_elements_map".as_ptr()),
    },
    Struct {
        index: ContextField::JS_ARRAY_PACKED_DOUBLE_ELEMENTS_MAP_INDEX as i32,
        name: Ptr::new(c"js_array_packed_double_elements_map".as_ptr()),
    },
    Struct {
        index: ContextField::JS_ARRAY_HOLEY_DOUBLE_ELEMENTS_MAP_INDEX as i32,
        name: Ptr::new(c"js_array_holey_double_elements_map".as_ptr()),
    },
    Struct {
        index: ContextField::JS_ARRAY_TEMPLATE_LITERAL_OBJECT_MAP as i32,
        name: Ptr::new(c"js_array_template_literal_object_map".as_ptr()),
    },
    Struct {
        index: ContextField::JS_DISPOSABLE_STACK_FUNCTION_INDEX as i32,
        name: Ptr::new(c"js_disposable_stack_function".as_ptr()),
    },
    Struct {
        index: ContextField::JS_ASYNC_DISPOSABLE_STACK_FUNCTION_INDEX as i32,
        name: Ptr::new(c"js_async_disposable_stack_function".as_ptr()),
    },
    Struct {
        index: ContextField::JS_DISPOSABLE_STACK_MAP_INDEX as i32,
        name: Ptr::new(c"js_disposable_stack_map".as_ptr()),
    },
    Struct { index: ContextField::JS_MAP_FUN_INDEX as i32, name: Ptr::new(c"js_map_fun".as_ptr()) },
    Struct { index: ContextField::JS_MAP_MAP_INDEX as i32, name: Ptr::new(c"js_map_map".as_ptr()) },
    Struct { index: ContextField::JS_MODULE_NAMESPACE_MAP as i32, name: Ptr::new(c"js_module_namespace_map".as_ptr()) },
    Struct {
        index: ContextField::JS_DEFERRED_MODULE_NAMESPACE_MAP as i32,
        name: Ptr::new(c"js_deferred_module_namespace_map".as_ptr()),
    },
    Struct { index: ContextField::JS_RAW_JSON_MAP as i32, name: Ptr::new(c"js_raw_json_map".as_ptr()) },
    Struct { index: ContextField::JS_SET_FUN_INDEX as i32, name: Ptr::new(c"js_set_fun".as_ptr()) },
    Struct { index: ContextField::JS_SET_MAP_INDEX as i32, name: Ptr::new(c"js_set_map".as_ptr()) },
    Struct { index: ContextField::JS_WEAK_MAP_FUN_INDEX as i32, name: Ptr::new(c"js_weak_map_fun".as_ptr()) },
    Struct { index: ContextField::JS_WEAK_SET_FUN_INDEX as i32, name: Ptr::new(c"js_weak_set_fun".as_ptr()) },
    Struct { index: ContextField::JS_WEAK_REF_FUNCTION_INDEX as i32, name: Ptr::new(c"js_weak_ref_fun".as_ptr()) },
    Struct {
        index: ContextField::JS_FINALIZATION_REGISTRY_FUNCTION_INDEX as i32,
        name: Ptr::new(c"js_finalization_registry_fun".as_ptr()),
    },
    Struct { index: ContextField::JSON_OBJECT as i32, name: Ptr::new(c"json_object".as_ptr()) },
    Struct {
        index: ContextField::PROMISE_WITHRESOLVERS_RESULT_MAP_INDEX as i32,
        name: Ptr::new(c"promise_withresolvers_result_map".as_ptr()),
    },
    Struct { index: ContextField::META_MAP_INDEX as i32, name: Ptr::new(c"meta_map".as_ptr()) },
    Struct { index: ContextField::FUNCTION_CONTEXT_MAP_INDEX as i32, name: Ptr::new(c"function_context_map".as_ptr()) },
    Struct { index: ContextField::MODULE_CONTEXT_MAP_INDEX as i32, name: Ptr::new(c"module_context_map".as_ptr()) },
    Struct { index: ContextField::EVAL_CONTEXT_MAP_INDEX as i32, name: Ptr::new(c"eval_context_map".as_ptr()) },
    Struct { index: ContextField::SCRIPT_CONTEXT_MAP_INDEX as i32, name: Ptr::new(c"script_context_map".as_ptr()) },
    Struct { index: ContextField::AWAIT_CONTEXT_MAP_INDEX as i32, name: Ptr::new(c"await_context_map".as_ptr()) },
    Struct { index: ContextField::BLOCK_CONTEXT_MAP_INDEX as i32, name: Ptr::new(c"block_context_map".as_ptr()) },
    Struct { index: ContextField::CATCH_CONTEXT_MAP_INDEX as i32, name: Ptr::new(c"catch_context_map".as_ptr()) },
    Struct { index: ContextField::WITH_CONTEXT_MAP_INDEX as i32, name: Ptr::new(c"with_context_map".as_ptr()) },
    Struct {
        index: ContextField::DEBUG_EVALUATE_CONTEXT_MAP_INDEX as i32,
        name: Ptr::new(c"debug_evaluate_context_map".as_ptr()),
    },
    Struct {
        index: ContextField::JS_RAB_GSAB_DATA_VIEW_MAP_INDEX as i32,
        name: Ptr::new(c"js_rab_gsab_data_view_map".as_ptr()),
    },
    Struct { index: ContextField::JSON_MAP_CACHE_INDEX as i32, name: Ptr::new(c"json_map_cache".as_ptr()) },
    Struct { index: ContextField::MAP_CACHE_INDEX as i32, name: Ptr::new(c"map_cache".as_ptr()) },
    Struct { index: ContextField::MAP_KEY_ITERATOR_MAP_INDEX as i32, name: Ptr::new(c"map_key_iterator_map".as_ptr()) },
    Struct {
        index: ContextField::MAP_KEY_VALUE_ITERATOR_MAP_INDEX as i32,
        name: Ptr::new(c"map_key_value_iterator_map".as_ptr()),
    },
    Struct {
        index: ContextField::MAP_VALUE_ITERATOR_MAP_INDEX as i32,
        name: Ptr::new(c"map_value_iterator_map".as_ptr()),
    },
    Struct { index: ContextField::MATH_RANDOM_INDEX_INDEX as i32, name: Ptr::new(c"math_random_index".as_ptr()) },
    Struct { index: ContextField::MATH_RANDOM_STATE_INDEX as i32, name: Ptr::new(c"math_random_state".as_ptr()) },
    Struct { index: ContextField::MATH_RANDOM_CACHE_INDEX as i32, name: Ptr::new(c"math_random_cache".as_ptr()) },
    Struct { index: ContextField::NORMALIZED_MAP_CACHE_INDEX as i32, name: Ptr::new(c"normalized_map_cache".as_ptr()) },
    Struct { index: ContextField::NUMBER_FUNCTION_INDEX as i32, name: Ptr::new(c"number_function".as_ptr()) },
    Struct { index: ContextField::OBJECT_FUNCTION_INDEX as i32, name: Ptr::new(c"object_function".as_ptr()) },
    Struct {
        index: ContextField::OBJECT_FUNCTION_PROTOTYPE_INDEX as i32,
        name: Ptr::new(c"object_function_prototype".as_ptr()),
    },
    Struct {
        index: ContextField::OBJECT_FUNCTION_PROTOTYPE_MAP_INDEX as i32,
        name: Ptr::new(c"object_function_prototype_map".as_ptr()),
    },
    Struct {
        index: ContextField::PROMISE_HOOK_INIT_FUNCTION_INDEX as i32,
        name: Ptr::new(c"promise_hook_init_function".as_ptr()),
    },
    Struct {
        index: ContextField::PROMISE_HOOK_BEFORE_FUNCTION_INDEX as i32,
        name: Ptr::new(c"promise_hook_before_function".as_ptr()),
    },
    Struct {
        index: ContextField::PROMISE_HOOK_AFTER_FUNCTION_INDEX as i32,
        name: Ptr::new(c"promise_hook_after_function".as_ptr()),
    },
    Struct {
        index: ContextField::PROMISE_HOOK_RESOLVE_FUNCTION_INDEX as i32,
        name: Ptr::new(c"promise_hook_resolve_function".as_ptr()),
    },
    Struct { index: ContextField::PROXY_CALLABLE_MAP_INDEX as i32, name: Ptr::new(c"proxy_callable_map".as_ptr()) },
    Struct {
        index: ContextField::PROXY_CONSTRUCTOR_MAP_INDEX as i32,
        name: Ptr::new(c"proxy_constructor_map".as_ptr()),
    },
    Struct { index: ContextField::PROXY_FUNCTION_INDEX as i32, name: Ptr::new(c"proxy_function".as_ptr()) },
    Struct { index: ContextField::PROXY_MAP_INDEX as i32, name: Ptr::new(c"proxy_map".as_ptr()) },
    Struct {
        index: ContextField::PROXY_REVOCABLE_RESULT_MAP_INDEX as i32,
        name: Ptr::new(c"proxy_revocable_result_map".as_ptr()),
    },
    Struct { index: ContextField::PROMISE_PROTOTYPE_INDEX as i32, name: Ptr::new(c"promise_prototype".as_ptr()) },
    Struct { index: ContextField::RECORDER_CONTEXT_ID as i32, name: Ptr::new(c"recorder_context_id".as_ptr()) },
    Struct { index: ContextField::REGEXP_EXEC_FUNCTION_INDEX as i32, name: Ptr::new(c"regexp_exec_function".as_ptr()) },
    Struct { index: ContextField::REGEXP_FUNCTION_INDEX as i32, name: Ptr::new(c"regexp_function".as_ptr()) },
    Struct {
        index: ContextField::REGEXP_LAST_MATCH_INFO_INDEX as i32,
        name: Ptr::new(c"regexp_last_match_info".as_ptr()),
    },
    Struct {
        index: ContextField::REGEXP_MATCH_ALL_FUNCTION_INDEX as i32,
        name: Ptr::new(c"regexp_match_all_function".as_ptr()),
    },
    Struct {
        index: ContextField::REGEXP_MATCH_FUNCTION_INDEX as i32,
        name: Ptr::new(c"regexp_match_function".as_ptr()),
    },
    Struct { index: ContextField::REGEXP_PROTOTYPE_INDEX as i32, name: Ptr::new(c"regexp_prototype".as_ptr()) },
    Struct { index: ContextField::REGEXP_PROTOTYPE_MAP_INDEX as i32, name: Ptr::new(c"regexp_prototype_map".as_ptr()) },
    Struct {
        index: ContextField::REGEXP_REPLACE_FUNCTION_INDEX as i32,
        name: Ptr::new(c"regexp_replace_function".as_ptr()),
    },
    Struct { index: ContextField::REGEXP_RESULT_MAP_INDEX as i32, name: Ptr::new(c"regexp_result_map".as_ptr()) },
    Struct {
        index: ContextField::REGEXP_RESULT_WITH_INDICES_MAP_INDEX as i32,
        name: Ptr::new(c"regexp_result_with_indices_map".as_ptr()),
    },
    Struct {
        index: ContextField::REGEXP_RESULT_INDICES_MAP_INDEX as i32,
        name: Ptr::new(c"regexp_result_indices_map".as_ptr()),
    },
    Struct {
        index: ContextField::REGEXP_SEARCH_FUNCTION_INDEX as i32,
        name: Ptr::new(c"regexp_search_function".as_ptr()),
    },
    Struct {
        index: ContextField::REGEXP_SPLIT_FUNCTION_INDEX as i32,
        name: Ptr::new(c"regexp_split_function".as_ptr()),
    },
    Struct {
        index: ContextField::INITIAL_REGEXP_STRING_ITERATOR_PROTOTYPE_MAP_INDEX as i32,
        name: Ptr::new(c"initial_regexp_string_iterator_prototype_map".as_ptr()),
    },
    Struct { index: ContextField::SCRIPT_CONTEXT_TABLE_INDEX as i32, name: Ptr::new(c"script_context_table".as_ptr()) },
    Struct {
        index: ContextField::SCRIPT_EXECUTION_CALLBACK_INDEX as i32,
        name: Ptr::new(c"script_execution_callback".as_ptr()),
    },
    Struct {
        index: ContextField::TEMPORAL_GET_EPOCH_NANOSECONDS_CALLBACK_INDEX as i32,
        name: Ptr::new(c"temporal_get_epoch_nanoseconds_callback".as_ptr()),
    },
    Struct { index: ContextField::SECURITY_TOKEN_INDEX as i32, name: Ptr::new(c"security_token".as_ptr()) },
    Struct { index: ContextField::SERIALIZED_OBJECTS as i32, name: Ptr::new(c"serialized_objects".as_ptr()) },
    Struct {
        index: ContextField::SET_VALUE_ITERATOR_MAP_INDEX as i32,
        name: Ptr::new(c"set_value_iterator_map".as_ptr()),
    },
    Struct {
        index: ContextField::SET_KEY_VALUE_ITERATOR_MAP_INDEX as i32,
        name: Ptr::new(c"set_key_value_iterator_map".as_ptr()),
    },
    Struct {
        index: ContextField::SHARED_ARRAY_BUFFER_FUN_INDEX as i32,
        name: Ptr::new(c"shared_array_buffer_fun".as_ptr()),
    },
    Struct { index: ContextField::SLOPPY_ARGUMENTS_MAP_INDEX as i32, name: Ptr::new(c"sloppy_arguments_map".as_ptr()) },
    Struct {
        index: ContextField::SLOW_ALIASED_ARGUMENTS_MAP_INDEX as i32,
        name: Ptr::new(c"slow_aliased_arguments_map".as_ptr()),
    },
    Struct { index: ContextField::STRICT_ARGUMENTS_MAP_INDEX as i32, name: Ptr::new(c"strict_arguments_map".as_ptr()) },
    Struct {
        index: ContextField::SLOW_OBJECT_WITH_NULL_PROTOTYPE_MAP as i32,
        name: Ptr::new(c"slow_object_with_null_prototype_map".as_ptr()),
    },
    Struct {
        index: ContextField::SLOW_OBJECT_WITH_OBJECT_PROTOTYPE_MAP as i32,
        name: Ptr::new(c"slow_object_with_object_prototype_map".as_ptr()),
    },
    Struct {
        index: ContextField::SLOW_TEMPLATE_INSTANTIATIONS_CACHE_INDEX as i32,
        name: Ptr::new(c"slow_template_instantiations_cache".as_ptr()),
    },
    Struct {
        index: ContextField::ATOMICS_WAITASYNC_PROMISES as i32,
        name: Ptr::new(c"atomics_waitasync_promises".as_ptr()),
    },
    Struct {
        index: ContextField::SET_UINT8_ARRAY_RESULT_MAP as i32,
        name: Ptr::new(c"set_unit8_array_result_map".as_ptr()),
    },
    Struct { index: ContextField::WASM_DEBUG_MAPS as i32, name: Ptr::new(c"wasm_debug_maps".as_ptr()) },
    Struct {
        index: ContextField::INITIAL_ARRAY_PROTOTYPE_VALIDITY_CELL_INDEX as i32,
        name: Ptr::new(c"initial_array_prototype_validity_cell".as_ptr()),
    },
    Struct { index: ContextField::FUNCTION_MAP_INDEX as i32, name: Ptr::new(c"function_map".as_ptr()) },
    Struct {
        index: ContextField::FUNCTION_WITH_NAME_MAP_INDEX as i32,
        name: Ptr::new(c"function_with_name_map".as_ptr()),
    },
    Struct {
        index: ContextField::FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX as i32,
        name: Ptr::new(c"function_without_prototype_map".as_ptr()),
    },
    Struct { index: ContextField::METHOD_WITH_NAME_MAP_INDEX as i32, name: Ptr::new(c"method_with_name_map".as_ptr()) },
    Struct {
        index: ContextField::FUNCTION_WITH_READONLY_PROTOTYPE_MAP_INDEX as i32,
        name: Ptr::new(c"function_with_readonly_prototype_map".as_ptr()),
    },
    Struct { index: ContextField::ASYNC_FUNCTION_MAP_INDEX as i32, name: Ptr::new(c"async_function_map".as_ptr()) },
    Struct {
        index: ContextField::ASYNC_FUNCTION_WITH_NAME_MAP_INDEX as i32,
        name: Ptr::new(c"async_function_with_name_map".as_ptr()),
    },
    Struct {
        index: ContextField::GENERATOR_FUNCTION_MAP_INDEX as i32,
        name: Ptr::new(c"generator_function_map".as_ptr()),
    },
    Struct {
        index: ContextField::GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX as i32,
        name: Ptr::new(c"generator_function_with_name_map".as_ptr()),
    },
    Struct {
        index: ContextField::ASYNC_GENERATOR_FUNCTION_MAP_INDEX as i32,
        name: Ptr::new(c"async_generator_function_map".as_ptr()),
    },
    Struct {
        index: ContextField::ASYNC_GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX as i32,
        name: Ptr::new(c"async_generator_function_with_name_map".as_ptr()),
    },
    Struct { index: ContextField::CLASS_FUNCTION_MAP_INDEX as i32, name: Ptr::new(c"class_function_map".as_ptr()) },
    Struct { index: ContextField::STRING_FUNCTION_INDEX as i32, name: Ptr::new(c"string_function".as_ptr()) },
    Struct {
        index: ContextField::STRING_FUNCTION_PROTOTYPE_MAP_INDEX as i32,
        name: Ptr::new(c"string_function_prototype_map".as_ptr()),
    },
    Struct { index: ContextField::SYMBOL_FUNCTION_INDEX as i32, name: Ptr::new(c"symbol_function".as_ptr()) },
    Struct { index: ContextField::IS_WASM_JS_INSTALLED_INDEX as i32, name: Ptr::new(c"is_wasm_js_installed".as_ptr()) },
    Struct {
        index: ContextField::IS_WASM_JSPI_INSTALLED_INDEX as i32,
        name: Ptr::new(c"is_wasm_jspi_installed".as_ptr()),
    },
    Struct {
        index: ContextField::WASM_WEBASSEMBLY_OBJECT_INDEX as i32,
        name: Ptr::new(c"wasm_webassembly_object".as_ptr()),
    },
    Struct {
        index: ContextField::WASM_EXPORTED_FUNCTION_MAP_INDEX as i32,
        name: Ptr::new(c"wasm_exported_function_map".as_ptr()),
    },
    Struct { index: ContextField::WASM_TAG_CONSTRUCTOR_INDEX as i32, name: Ptr::new(c"wasm_tag_constructor".as_ptr()) },
    Struct {
        index: ContextField::WASM_EXCEPTION_CONSTRUCTOR_INDEX as i32,
        name: Ptr::new(c"wasm_exception_constructor".as_ptr()),
    },
    Struct {
        index: ContextField::WASM_GLOBAL_CONSTRUCTOR_INDEX as i32,
        name: Ptr::new(c"wasm_global_constructor".as_ptr()),
    },
    Struct {
        index: ContextField::WASM_INSTANCE_CONSTRUCTOR_INDEX as i32,
        name: Ptr::new(c"wasm_instance_constructor".as_ptr()),
    },
    Struct { index: ContextField::WASM_JS_TAG_INDEX as i32, name: Ptr::new(c"wasm_js_tag".as_ptr()) },
    Struct {
        index: ContextField::WASM_MEMORY_CONSTRUCTOR_INDEX as i32,
        name: Ptr::new(c"wasm_memory_constructor".as_ptr()),
    },
    Struct {
        index: ContextField::WASM_MODULE_CONSTRUCTOR_INDEX as i32,
        name: Ptr::new(c"wasm_module_constructor".as_ptr()),
    },
    Struct {
        index: ContextField::WASM_TABLE_CONSTRUCTOR_INDEX as i32,
        name: Ptr::new(c"wasm_table_constructor".as_ptr()),
    },
    Struct {
        index: ContextField::WASM_SUSPENDING_CONSTRUCTOR_INDEX as i32,
        name: Ptr::new(c"wasm_suspending_constructor".as_ptr()),
    },
    Struct {
        index: ContextField::WASM_SUSPENDER_CONSTRUCTOR_INDEX as i32,
        name: Ptr::new(c"wasm_suspender_constructor".as_ptr()),
    },
    Struct { index: ContextField::WASM_SUSPENDING_MAP as i32, name: Ptr::new(c"wasm_suspending_map".as_ptr()) },
    Struct {
        index: ContextField::WASM_SUSPENDING_PROTOTYPE as i32,
        name: Ptr::new(c"wasm_suspending_prototype".as_ptr()),
    },
    Struct {
        index: ContextField::WASM_MEMORY_MAP_DESCRIPTOR_TEMPLATE_INDEX as i32,
        name: Ptr::new(c"wasm_memory_map_descriptor_template".as_ptr()),
    },
    Struct {
        index: ContextField::WASM_MEMORY_MAP_DESCRIPTOR_CONSTRUCTOR_INDEX as i32,
        name: Ptr::new(c"wasm_memory_map_descriptor_constructor".as_ptr()),
    },
    Struct { index: ContextField::TEMPLATE_WEAKMAP_INDEX as i32, name: Ptr::new(c"template_weakmap".as_ptr()) },
    Struct { index: ContextField::TYPED_ARRAY_FUN_INDEX as i32, name: Ptr::new(c"typed_array_function".as_ptr()) },
    Struct {
        index: ContextField::TYPED_ARRAY_PROTOTYPE_INDEX as i32,
        name: Ptr::new(c"typed_array_prototype".as_ptr()),
    },
    Struct {
        index: ContextField::ARRAY_ENTRIES_ITERATOR_INDEX as i32,
        name: Ptr::new(c"array_entries_iterator".as_ptr()),
    },
    Struct {
        index: ContextField::ARRAY_FOR_EACH_ITERATOR_INDEX as i32,
        name: Ptr::new(c"array_for_each_iterator".as_ptr()),
    },
    Struct { index: ContextField::ARRAY_KEYS_ITERATOR_INDEX as i32, name: Ptr::new(c"array_keys_iterator".as_ptr()) },
    Struct {
        index: ContextField::ARRAY_VALUES_ITERATOR_INDEX as i32,
        name: Ptr::new(c"array_values_iterator".as_ptr()),
    },
    Struct { index: ContextField::ERROR_FUNCTION_INDEX as i32, name: Ptr::new(c"error_function".as_ptr()) },
    Struct { index: ContextField::ERROR_TO_STRING as i32, name: Ptr::new(c"error_to_string".as_ptr()) },
    Struct { index: ContextField::EVAL_ERROR_FUNCTION_INDEX as i32, name: Ptr::new(c"eval_error_function".as_ptr()) },
    Struct {
        index: ContextField::AGGREGATE_ERROR_FUNCTION_INDEX as i32,
        name: Ptr::new(c"aggregate_error_function".as_ptr()),
    },
    Struct { index: ContextField::GLOBAL_EVAL_FUN_INDEX as i32, name: Ptr::new(c"global_eval_fun".as_ptr()) },
    Struct {
        index: ContextField::GLOBAL_PARSE_FLOAT_FUN_INDEX as i32,
        name: Ptr::new(c"global_parse_float_fun".as_ptr()),
    },
    Struct { index: ContextField::GLOBAL_PARSE_INT_FUN_INDEX as i32, name: Ptr::new(c"global_parse_int_fun".as_ptr()) },
    Struct {
        index: ContextField::GLOBAL_PROXY_FUNCTION_INDEX as i32,
        name: Ptr::new(c"global_proxy_function".as_ptr()),
    },
    Struct { index: ContextField::MAP_DELETE_INDEX as i32, name: Ptr::new(c"map_delete".as_ptr()) },
    Struct { index: ContextField::MAP_GET_INDEX as i32, name: Ptr::new(c"map_get".as_ptr()) },
    Struct { index: ContextField::MAP_HAS_INDEX as i32, name: Ptr::new(c"map_has".as_ptr()) },
    Struct { index: ContextField::MAP_SET_INDEX as i32, name: Ptr::new(c"map_set".as_ptr()) },
    Struct {
        index: ContextField::FUNCTION_HAS_INSTANCE_INDEX as i32,
        name: Ptr::new(c"function_has_instance".as_ptr()),
    },
    Struct { index: ContextField::FUNCTION_TO_STRING_INDEX as i32, name: Ptr::new(c"function_to_string".as_ptr()) },
    Struct { index: ContextField::OBJECT_TO_STRING as i32, name: Ptr::new(c"object_to_string".as_ptr()) },
    Struct {
        index: ContextField::OBJECT_VALUE_OF_FUNCTION_INDEX as i32,
        name: Ptr::new(c"object_value_of_function".as_ptr()),
    },
    Struct { index: ContextField::PROMISE_ALL_INDEX as i32, name: Ptr::new(c"promise_all".as_ptr()) },
    Struct { index: ContextField::PROMISE_ALL_SETTLED_INDEX as i32, name: Ptr::new(c"promise_all_settled".as_ptr()) },
    Struct { index: ContextField::PROMISE_ANY_INDEX as i32, name: Ptr::new(c"promise_any".as_ptr()) },
    Struct { index: ContextField::PROMISE_FUNCTION_INDEX as i32, name: Ptr::new(c"promise_function".as_ptr()) },
    Struct { index: ContextField::RANGE_ERROR_FUNCTION_INDEX as i32, name: Ptr::new(c"range_error_function".as_ptr()) },
    Struct {
        index: ContextField::REFERENCE_ERROR_FUNCTION_INDEX as i32,
        name: Ptr::new(c"reference_error_function".as_ptr()),
    },
    Struct { index: ContextField::SET_ADD_INDEX as i32, name: Ptr::new(c"set_add".as_ptr()) },
    Struct { index: ContextField::SET_DELETE_INDEX as i32, name: Ptr::new(c"set_delete".as_ptr()) },
    Struct { index: ContextField::SET_HAS_INDEX as i32, name: Ptr::new(c"set_has".as_ptr()) },
    Struct {
        index: ContextField::SHADOW_REALM_IMPORT_VALUE_REJECTED_INDEX as i32,
        name: Ptr::new(c"shadow_realm_import_value_rejected".as_ptr()),
    },
    Struct {
        index: ContextField::SUPPRESSED_ERROR_FUNCTION_INDEX as i32,
        name: Ptr::new(c"suppressed_error_function".as_ptr()),
    },
    Struct {
        index: ContextField::SYNTAX_ERROR_FUNCTION_INDEX as i32,
        name: Ptr::new(c"syntax_error_function".as_ptr()),
    },
    Struct { index: ContextField::TYPE_ERROR_FUNCTION_INDEX as i32, name: Ptr::new(c"type_error_function".as_ptr()) },
    Struct { index: ContextField::URI_ERROR_FUNCTION_INDEX as i32, name: Ptr::new(c"uri_error_function".as_ptr()) },
    Struct {
        index: ContextField::WASM_COMPILE_ERROR_FUNCTION_INDEX as i32,
        name: Ptr::new(c"wasm_compile_error_function".as_ptr()),
    },
    Struct {
        index: ContextField::WASM_LINK_ERROR_FUNCTION_INDEX as i32,
        name: Ptr::new(c"wasm_link_error_function".as_ptr()),
    },
    Struct {
        index: ContextField::WASM_SUSPEND_ERROR_FUNCTION_INDEX as i32,
        name: Ptr::new(c"wasm_suspend_error_function".as_ptr()),
    },
    Struct {
        index: ContextField::WASM_RUNTIME_ERROR_FUNCTION_INDEX as i32,
        name: Ptr::new(c"wasm_runtime_error_function".as_ptr()),
    },
    Struct { index: ContextField::WEAKMAP_SET_INDEX as i32, name: Ptr::new(c"weakmap_set".as_ptr()) },
    Struct { index: ContextField::WEAKMAP_GET_INDEX as i32, name: Ptr::new(c"weakmap_get".as_ptr()) },
    Struct { index: ContextField::WEAKMAP_DELETE_INDEX as i32, name: Ptr::new(c"weakmap_delete".as_ptr()) },
    Struct { index: ContextField::WEAKSET_ADD_INDEX as i32, name: Ptr::new(c"weakset_add".as_ptr()) },
    Struct { index: ContextField::WRAPPED_FUNCTION_MAP_INDEX as i32, name: Ptr::new(c"wrapped_function_map".as_ptr()) },
    Struct { index: ContextField::RETAINED_MAPS as i32, name: Ptr::new(c"retained_maps".as_ptr()) },
    Struct {
        index: ContextField::JS_TEMPORAL_DURATION_FUNCTION_INDEX as i32,
        name: Ptr::new(c"temporal_duration_function".as_ptr()),
    },
    Struct {
        index: ContextField::JS_TEMPORAL_INSTANT_FUNCTION_INDEX as i32,
        name: Ptr::new(c"temporal_instant_function".as_ptr()),
    },
    Struct {
        index: ContextField::JS_TEMPORAL_PLAIN_DATE_FUNCTION_INDEX as i32,
        name: Ptr::new(c"temporal_plain_date_function".as_ptr()),
    },
    Struct {
        index: ContextField::JS_TEMPORAL_PLAIN_DATE_TIME_FUNCTION_INDEX as i32,
        name: Ptr::new(c"temporal_plain_date_time_function".as_ptr()),
    },
    Struct {
        index: ContextField::JS_TEMPORAL_PLAIN_MONTH_DAY_FUNCTION_INDEX as i32,
        name: Ptr::new(c"temporal_plain_month_day_function".as_ptr()),
    },
    Struct {
        index: ContextField::JS_TEMPORAL_PLAIN_TIME_FUNCTION_INDEX as i32,
        name: Ptr::new(c"temporal_plain_time_function".as_ptr()),
    },
    Struct {
        index: ContextField::JS_TEMPORAL_PLAIN_YEAR_MONTH_FUNCTION_INDEX as i32,
        name: Ptr::new(c"temporal_plain_year_month_function".as_ptr()),
    },
    Struct {
        index: ContextField::JS_TEMPORAL_TIME_ZONE_FUNCTION_INDEX as i32,
        name: Ptr::new(c"temporal_time_zone_function".as_ptr()),
    },
    Struct {
        index: ContextField::JS_TEMPORAL_ZONED_DATE_TIME_FUNCTION_INDEX as i32,
        name: Ptr::new(c"temporal_zoned_date_time_function".as_ptr()),
    },
    Struct { index: ContextField::TEMPORAL_OBJECT_INDEX as i32, name: Ptr::new(c"temporal_object".as_ptr()) },
]);

impl V8HeapExplorer {
    pub unsafe fn extract_context_references(&self, entry: Ptr<HeapEntry>, context: Tagged<Context>) {
        let no_gc = DisallowGarbageCollection::new();
        if !is_native_context_heap_object(context.base) {
            let scope_info = context.scope_info();
            // Add context allocated locals.
            let range = ScopeInfo::iterate_local_names_tagged(scope_info, no_gc);
            let begin = range.begin();
            let end = range.end();
            while ne(begin, end) {
                let it = begin.deref();
                let idx = scope_info.context_header_length().wrapping_add(it.index());
                self.set_context_reference(
                    entry,
                    it.name(),
                    context.get(idx, RELAXED_LOAD),
                    Context::offset_of_element_at(idx),
                );
                begin.inc();
            }
            if scope_info.has_context_allocated_function_name() {
                let name = cast::<String, Union<Smi, String>, _, Tagged<String>>(scope_info.function_name());
                let idx = scope_info.function_context_slot_index_with_name(name);
                if idx >= 0 {
                    self.set_context_reference(
                        entry,
                        name,
                        context.get(idx, RELAXED_LOAD),
                        Context::offset_of_element_at(idx),
                    );
                }
            }
        }
        self.set_internal_reference(
            entry,
            c"scope_info".p(),
            context.get(ContextField::SCOPE_INFO_INDEX as i32, RELAXED_LOAD),
            Context::offset_of_element_at(ContextField::SCOPE_INFO_INDEX as i32),
        );
        self.set_internal_reference(
            entry,
            c"previous".p(),
            context.get(ContextField::PREVIOUS_INDEX as i32, RELAXED_LOAD),
            Context::offset_of_element_at(ContextField::PREVIOUS_INDEX as i32),
        );
        if is_native_context_heap_object(context.base) {
            self.tag_object(context.normalized_map_cache(), c"(context norm. map cache)".p(), optional_2::new(), false);
            self.tag_object(
                TaggedObject::from_tagged_impl(context.embedder_data().base),
                c"(context data)".p(),
                optional_2::new(),
                false,
            );
            self.set_internal_reference(
                entry,
                c"global_object".p(),
                context.get(ContextField::EXTENSION_INDEX as i32, RELAXED_LOAD),
                Context::offset_of_element_at(ContextField::EXTENSION_INDEX as i32),
            );
            let mut i: usize = 0;
            while i < rt::len(NATIVE_CONTEXT_NAMES.p()) {
                let index = NATIVE_CONTEXT_NAMES.p().cast::<Struct>().add(i).index;
                let name = NATIVE_CONTEXT_NAMES.p().cast::<Struct>().add(i).name;
                self.set_internal_reference(
                    entry,
                    name,
                    context.get(index, RELAXED_LOAD),
                    Context::offset_of_element_at(index),
                );
                i += 1;
            }
            const { assert!(ContextField::NEXT_CONTEXT_LINK as i32 == ContextField::FIRST_WEAK_SLOT as i32) };
            const { assert!(ContextField::FIRST_WEAK_SLOT as i32 + 1 == ContextField::NATIVE_CONTEXT_SLOTS as i32) };
        } else if context.has_extension() {
            self.set_internal_reference(
                entry,
                c"extension".p(),
                context.get(ContextField::EXTENSION_INDEX as i32, RELAXED_LOAD),
                Context::offset_of_element_at(ContextField::EXTENSION_INDEX as i32),
            );
        }
    }

    pub unsafe fn extract_map_references(&self, entry: Ptr<HeapEntry>, map: Tagged<Map>) {
        let maybe_raw_transitions_or_prototype_info = TaggedUnion::<
            MaybeObject,
            TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
        >::from_tagged_union_2::<UnionTransitionArray>(
            map.raw_transitions()
        );
        let mut raw_transitions_or_prototype_info = TaggedHeapObject::new();
        if maybe_raw_transitions_or_prototype_info.get_heap_object_if_weak_weak(raw_transitions_or_prototype_info.p()) {
            rt::dcheck!(is_map_heap_object(raw_transitions_or_prototype_info));
            self.set_weak_reference_str(
                entry,
                c"transition".p(),
                TaggedObject::from_tagged_impl(raw_transitions_or_prototype_info.base),
                offset_of!(Map, transitions_or_prototype_info) as i32,
                ReferenceVerification::Verify,
            );
        } else if maybe_raw_transitions_or_prototype_info
            .get_heap_object_if_strong_weak(raw_transitions_or_prototype_info.p())
        {
            if heap_object::is_transition_array(raw_transitions_or_prototype_info) {
                let transitions =
                    cast::<TransitionArray, HeapObject, _, Tagged<TransitionArray>>(raw_transitions_or_prototype_info);
                if map.can_transition() && transitions.has_prototype_transitions() {
                    self.tag_object(
                        TaggedObject::from_tagged_impl(transitions.get_prototype_transitions().base.base),
                        c"(prototype transitions)".p(),
                        optional_2::new(),
                        false,
                    );
                }
                self.tag_object(
                    TaggedObject::from_tagged_impl(transitions.base.base),
                    c"(transition array)".p(),
                    optional_2::new(),
                    false,
                );
                self.set_internal_reference(
                    entry,
                    c"transitions".p(),
                    TaggedObject::from_tagged_impl(transitions.base.base),
                    offset_of!(Map, transitions_or_prototype_info) as i32,
                );
            } else if is_fixed_array_heap_object(raw_transitions_or_prototype_info) {
                self.tag_object(
                    TaggedObject::from_tagged_impl(raw_transitions_or_prototype_info.base),
                    c"(transition)".p(),
                    optional_2::new(),
                    false,
                );
                self.set_internal_reference(
                    entry,
                    c"transition".p(),
                    TaggedObject::from_tagged_impl(raw_transitions_or_prototype_info.base),
                    offset_of!(Map, transitions_or_prototype_info) as i32,
                );
            } else if map.is_prototype_map() {
                self.tag_object(
                    TaggedObject::from_tagged_impl(raw_transitions_or_prototype_info.base),
                    c"prototype_info".p(),
                    optional_2::new(),
                    false,
                );
                self.set_internal_reference(
                    entry,
                    c"prototype_info".p(),
                    TaggedObject::from_tagged_impl(raw_transitions_or_prototype_info.base),
                    offset_of!(Map, transitions_or_prototype_info) as i32,
                );
            }
        }
        if is_js_object_map(map) {
            let descriptors = map.instance_descriptors();
            self.tag_object(
                TaggedObject::from_tagged_impl(descriptors.base.base),
                c"(map descriptors)".p(),
                optional_2::new(),
                false,
            );
            self.set_internal_reference(
                entry,
                c"descriptors".p(),
                TaggedObject::from_tagged_impl(descriptors.base.base),
                offset_of!(Map, instance_descriptors) as i32,
            );
        }
        self.set_internal_reference(
            entry,
            c"prototype".p(),
            TaggedObject::from_tagged_impl(map.prototype().base.base),
            offset_of!(Map, prototype) as i32,
        );
        if is_context_map(map) || is_meta_map(map) {
            let native_context = map.native_context_or_null();
            self.tag_object(native_context, c"(native context)".p(), optional_2::new(), false);
            self.set_internal_reference(
                entry,
                c"native_context".p(),
                native_context,
                offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32,
            );
        } else {
            let constructor_or_back_pointer = map.constructor_or_back_pointer();
            if heap_object::is_map(constructor_or_back_pointer) {
                self.tag_object(constructor_or_back_pointer, c"(back pointer)".p(), optional_2::new(), false);
                self.set_internal_reference(
                    entry,
                    c"back_pointer".p(),
                    constructor_or_back_pointer,
                    offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32,
                );
            } else if is_function_template_info(constructor_or_back_pointer) {
                self.tag_object(
                    constructor_or_back_pointer,
                    c"(constructor function data)".p(),
                    optional_2::new(),
                    false,
                );
                self.set_internal_reference(
                    entry,
                    c"constructor_function_data".p(),
                    constructor_or_back_pointer,
                    offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32,
                );
            } else if is_wasm_type_info(constructor_or_back_pointer) {
                self.tag_object(constructor_or_back_pointer, c"(wasm type info)".p(), optional_2::new(), false);
                self.set_internal_reference(
                    entry,
                    c"wasm_type_info".p(),
                    constructor_or_back_pointer,
                    offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32,
                );
            } else {
                self.set_internal_reference(
                    entry,
                    c"constructor".p(),
                    constructor_or_back_pointer,
                    offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32,
                );
            }
        }
        self.tag_object(
            TaggedObject::from_tagged_impl(map.dependent_code().base.base),
            c"(dependent code)".p(),
            optional_2::new(),
            false,
        );
        self.set_internal_reference(
            entry,
            c"dependent_code".p(),
            TaggedObject::from_tagged_impl(map.dependent_code().base.base),
            offset_of!(Map, dependent_code) as i32,
        );
        // Wasm object maps overload the dependent_code field to store the
        // immediate supertype map. Emit without field offset to avoid
        // double-marking the slot.
        if is_any_wasm_object_map(map) && map.has_immediate_supertype_map() {
            self.tag_object(
                TaggedObject::from_tagged_impl(map.immediate_supertype_map().base.base),
                c"(immediate supertype map)".p(),
                optional_2::new(),
                false,
            );
            self.set_internal_reference(
                entry,
                c"immediate_supertype_map".p(),
                TaggedObject::from_tagged_impl(map.immediate_supertype_map().base.base),
                -1,
            );
        }
        self.tag_object(
            map.prototype_validity_cell(RELAXED_LOAD).base,
            c"(prototype validity cell)".p(),
            optional_2::from_value(HeapEntryType::ObjectShape),
            false,
        );
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"instance_type".p(), map.instance_type() as i32);
        {
            rt::object!(string, t = objects::to_string(map.instance_type()));
            self.add_string_edge(entry, HeapGraphEdgeType::Internal, c"instance_type_name".p(), t.c_str());
        }
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"instance_size".p(), map.instance_size());
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"visitor_id".p(), map.visitor_id() as i32);
        self.add_string_edge(entry, HeapGraphEdgeType::Internal, c"visitor_name".p(), map::to_string(map.visitor_id()));
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"elements_kind".p(), map.elements_kind() as i32);
        self.add_string_edge(
            entry,
            HeapGraphEdgeType::Internal,
            c"elements_kind_name".p(),
            elements_kind_to_string(map.elements_kind()),
        );
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"enum_length".p(), map.enum_length());
        self.add_int_edge(
            entry,
            HeapGraphEdgeType::Internal,
            c"number_of_own_descriptors".p(),
            map.number_of_own_descriptors(),
        );
    }

    pub unsafe fn extract_shared_function_info_references(
        &self,
        entry: Ptr<HeapEntry>,
        shared: Tagged<SharedFunctionInfo>,
    ) {
        self.tag_object(
            TaggedObject::from_tagged_impl(shared.base.base),
            c"(shared function info)".p(),
            optional_2::new(),
            false,
        );
        // Wasm functions store their wrapper Code on the JSFunction's
        // JSDispatchTable entry rather than on the SharedFunctionInfo, so
        // SharedFunctionInfo::get_code is not applicable to WasmFunctionData.
        // V8_ENABLE_WEBASSEMBLY
        if !shared.has_wasm_function_data(IsolateForSandbox::from_isolate(self.isolate())) {
            rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, name = shared.debug_name_c_str());
            let code = shared.get_code(self.isolate());
            self.tag_object(
                TaggedObject::from_tagged_impl(code.base.base),
                if *name.index(0) != 0 {
                    self.names.get_formatted(c"(code for %s)".p(), rt::va!(name.get()))
                } else {
                    self.names.get_formatted(c"(%s code)".p(), rt::va!(code_kind_to_string(code.kind())))
                },
                optional_2::new(),
                false,
            );
            if code.has_instruction_stream() {
                self.tag_object(
                    TaggedObject::from_tagged_impl(code.instruction_stream().base.base),
                    if *name.index(0) != 0 {
                        self.names.get_formatted(c"(instruction stream for %s)".p(), rt::va!(name.get()))
                    } else {
                        self.names
                            .get_formatted(c"(%s instruction stream)".p(), rt::va!(code_kind_to_string(code.kind())))
                    },
                    optional_2::new(),
                    false,
                );
            }
        }
        let name_or_scope_info = shared.name_or_scope_info(ACQUIRE_LOAD).base;
        if heap_object::is_scope_info(name_or_scope_info) {
            self.tag_object(name_or_scope_info, c"(function scope info)".p(), optional_2::new(), false);
        }
        self.set_internal_reference(
            entry,
            c"name_or_scope_info".p(),
            name_or_scope_info,
            offset_of!(SharedFunctionInfo, name_or_scope_info) as i32,
        );
        self.set_internal_reference(
            entry,
            c"script".p(),
            TaggedObject::from_tagged_impl(shared.script_with_acquire_load_tag(ACQUIRE_LOAD).base),
            offset_of!(SharedFunctionInfo, script) as i32,
        );
        self.set_internal_reference(
            entry,
            c"trusted_function_data".p(),
            shared.get_trusted_data(IsolateForSandbox::from_isolate(self.isolate())).base,
            offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
        );
        self.set_internal_reference(
            entry,
            c"untrusted_function_data".p(),
            shared.get_untrusted_data(),
            offset_of!(SharedFunctionInfo, untrusted_function_data) as i32,
        );
        self.set_internal_reference(
            entry,
            c"raw_outer_scope_info_or_feedback_metadata".p(),
            TaggedObject::from_tagged_impl(shared.raw_outer_scope_info_or_feedback_metadata().base.base),
            offset_of!(SharedFunctionInfo, outer_scope_info_or_feedback_metadata) as i32,
        );
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"start_position".p(), shared.start_position());
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"end_position".p(), shared.end_position());
        self.add_int_edge(
            entry,
            HeapGraphEdgeType::Internal,
            c"function_literal_id".p(),
            shared.function_literal_id(RELAXED_LOAD),
        );
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"scope_id".p(), shared.unique_id_in_script());
        if shared.has_builtin_id() {
            self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"builtin_id".p(), shared.builtin_id());
            self.add_string_edge(
                entry,
                HeapGraphEdgeType::Internal,
                c"builtin_name".p(),
                Builtins::name(shared.builtin_id()),
            );
        }
    }

    pub unsafe fn parse_script_scopes(&self, entry: Ptr<HeapEntry>, script: Tagged<Script>) {
        if matches!(script.type_(), ScriptType::Wasm) {
            return;
        }
        if !is_string_heap_object(script.source().base) {
            return;
        }
        let source_str = cast::<String, Union<String, Undefined>, _, Tagged<String>>(script.source());
        if source_str.length() == 0 {
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        let script_handle = <DirectHandle<Script>>::with_object(script, self.isolate());
        let flags = UnoptimizedCompileFlags::for_script_compile(self.isolate(), script_handle.deref());
        flags.set_allow_lazy_parsing(false);
        flags.set_is_eager(true);
        flags.set_is_reparse(true);
        flags.set_allow_heap_allocation(false);
        rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
        rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(self.isolate()));
        rt::object!(info = ParseInfo::construct(self.isolate(), flags, compile_state.p(), reusable_state));
        if parse_program(info, script_handle, self.isolate(), ReportStatisticsMode::new(false)) {
            if !info.literal().is_null() && !info.literal().scope().is_null() {
                collect_scope_tree(info.literal().scope().cast(), 0, entry, self.names, self.snapshot);
            }
        }
    }

    pub unsafe fn extract_script_references(&self, entry: Ptr<HeapEntry>, script: Tagged<Script>) {
        // Parse the script and add its scopes to the heap snapshot.
        self.parse_script_scopes(entry, script);
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"id".p(), script.id());
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"line_offset".p(), script.line_offset());
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"column_offset".p(), script.column_offset());
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"script_type".p(), script.type_() as i32);
        self.add_string_edge(
            entry,
            HeapGraphEdgeType::Internal,
            c"script_type_name".p(),
            script::to_string(script.type_()),
        );
        self.add_int_edge(
            entry,
            HeapGraphEdgeType::Internal,
            c"compilation_kind".p(),
            script.compilation_kind() as i32,
        );
        self.add_string_edge(
            entry,
            HeapGraphEdgeType::Internal,
            c"compilation_kind_name".p(),
            to_string_compilation_kind(script.compilation_kind()),
        );
        self.add_int_edge(
            entry,
            HeapGraphEdgeType::Internal,
            c"compilation_state".p(),
            script.compilation_state() as i32,
        );
        self.add_string_edge(
            entry,
            HeapGraphEdgeType::Internal,
            c"compilation_state_name".p(),
            to_string_compilation_state(script.compilation_state()),
        );
        self.add_bool_edge(entry, HeapGraphEdgeType::Internal, c"is_repl_mode".p(), script.is_repl_mode());
        self.add_bool_edge(entry, HeapGraphEdgeType::Internal, c"break_on_entry".p(), script.break_on_entry());
        self.add_bool_edge(
            entry,
            HeapGraphEdgeType::Internal,
            c"produce_compile_hints".p(),
            script.produce_compile_hints(),
        );
        self.add_bool_edge(entry, HeapGraphEdgeType::Internal, c"deserialized".p(), script.deserialized());
        let origin_options = script.origin_options();
        self.add_bool_edge(
            entry,
            HeapGraphEdgeType::Internal,
            c"origin_is_shared_cross_origin".p(),
            origin_options.is_shared_cross_origin(),
        );
        self.add_bool_edge(entry, HeapGraphEdgeType::Internal, c"origin_is_opaque".p(), origin_options.is_opaque());
        self.add_bool_edge(entry, HeapGraphEdgeType::Internal, c"origin_is_wasm".p(), origin_options.is_wasm());
        self.add_bool_edge(entry, HeapGraphEdgeType::Internal, c"origin_is_module".p(), origin_options.is_module());
        self.set_internal_reference(
            entry,
            c"source".p(),
            TaggedObject::from_tagged_impl(script.source().base.base),
            offset_of!(Script, source) as i32,
        );
        self.set_internal_reference(entry, c"name".p(), script.name(), offset_of!(Script, name) as i32);
        self.tag_object(
            script.line_ends().base,
            c"(script line ends)".p(),
            optional_2::from_value(HeapEntryType::Code),
            false,
        );
        self.set_internal_reference(
            entry,
            c"line_ends".p(),
            script.line_ends().base,
            offset_of!(Script, line_ends) as i32,
        );
        self.tag_object(
            TaggedObject::from_tagged_impl(script.infos().base.base),
            c"(infos)".p(),
            optional_2::from_value(HeapEntryType::Code),
            false,
        );
        self.tag_object(
            TaggedObject::from_tagged_impl(script.host_defined_options().base.base),
            c"(host-defined options)".p(),
            optional_2::from_value(HeapEntryType::Code),
            false,
        );
        if matches!(script.type_(), ScriptType::Wasm) {
            // Wasm reuses some otherwise unused fields for wasm-specific information.
            self.set_internal_reference(
                entry,
                c"wasm_breakpoint_infos".p(),
                TaggedObject::from_tagged_impl(script.wasm_breakpoint_infos().base.base),
                offset_of!(Script, eval_from_shared_or_wrapped_arguments) as i32,
            );
            self.set_internal_reference(
                entry,
                c"wasm_managed_native_module".p(),
                script.wasm_managed_native_module(),
                offset_of!(Script, eval_from_position) as i32,
            );
            self.set_internal_reference(
                entry,
                c"wasm_weak_instance_list".p(),
                TaggedObject::from_tagged_impl(script.wasm_weak_instance_list().base.base),
                offset_of!(Script, infos) as i32,
            );
        } else {
            self.set_internal_reference(
                entry,
                c"eval_from_shared_or_wrapped_arguments".p(),
                TaggedObject::from_tagged_impl(script.eval_from_shared_or_wrapped_arguments().base.base),
                offset_of!(Script, eval_from_shared_or_wrapped_arguments) as i32,
            );
            self.set_internal_reference(
                entry,
                c"infos".p(),
                TaggedObject::from_tagged_impl(script.infos().base.base),
                offset_of!(Script, infos) as i32,
            );
        }
        self.set_internal_reference(
            entry,
            c"eval_from_scope_info".p(),
            script.eval_from_scope_info(),
            offset_of!(Script, eval_from_scope_info) as i32,
        );
        self.set_internal_reference(
            entry,
            c"compiled_lazy_function_positions".p(),
            TaggedObject::from_tagged_impl(script.compiled_lazy_function_positions().base.base),
            offset_of!(Script, compiled_lazy_function_positions) as i32,
        );
        self.set_internal_reference(
            entry,
            c"source_url".p(),
            TaggedObject::from_tagged_impl(script.source_url().base.base),
            offset_of!(Script, source_url) as i32,
        );
        self.set_internal_reference(
            entry,
            c"source_mapping_url".p(),
            script.source_mapping_url(),
            offset_of!(Script, source_mapping_url) as i32,
        );
        self.set_internal_reference(
            entry,
            c"debug_id".p(),
            TaggedObject::from_tagged_impl(script.debug_id().base.base),
            offset_of!(Script, debug_id) as i32,
        );
        self.set_internal_reference(
            entry,
            c"host_defined_options".p(),
            TaggedObject::from_tagged_impl(script.host_defined_options().base.base),
            offset_of!(Script, host_defined_options) as i32,
        );
        self.set_internal_reference(
            entry,
            c"source_hash".p(),
            TaggedObject::from_tagged_impl(script.source_hash().base.base),
            offset_of!(Script, source_hash) as i32,
        );
    }

    pub unsafe fn extract_accessor_info_references(&self, entry: Ptr<HeapEntry>, accessor_info: Tagged<AccessorInfo>) {
        self.set_internal_reference(
            entry,
            c"name".p(),
            TaggedObject::from_tagged_impl(accessor_info.name().base.base),
            offset_of!(AccessorInfo, name) as i32,
        );
        self.set_internal_reference(entry, c"data".p(), accessor_info.data(), offset_of!(AccessorInfo, data) as i32);
    }

    pub unsafe fn extract_accessor_pair_references(&self, entry: Ptr<HeapEntry>, accessors: Tagged<AccessorPair>) {
        self.set_internal_reference(entry, c"getter".p(), accessors.getter(), offset_of!(AccessorPair, getter) as i32);
        self.set_internal_reference(entry, c"setter".p(), accessors.setter(), offset_of!(AccessorPair, setter) as i32);
    }

    pub unsafe fn extract_js_weak_ref_references(&self, entry: Ptr<HeapEntry>, js_weak_ref: Tagged<JSWeakRef>) {
        self.set_weak_reference_str(
            entry,
            c"target".p(),
            TaggedObject::from_tagged_impl(js_weak_ref.target().base.base),
            offset_of!(JSWeakRef, target) as i32,
            ReferenceVerification::Verify,
        );
    }

    pub unsafe fn extract_weak_cell_references(&self, entry: Ptr<HeapEntry>, weak_cell: Tagged<WeakCell>) {
        self.set_weak_reference_str(
            entry,
            c"target".p(),
            TaggedObject::from_tagged_impl(weak_cell.target().base.base),
            offset_of!(WeakCell, target) as i32,
            ReferenceVerification::Verify,
        );
        self.set_weak_reference_str(
            entry,
            c"unregister_token".p(),
            TaggedObject::from_tagged_impl(weak_cell.unregister_token().base.base),
            offset_of!(WeakCell, unregister_token) as i32,
            ReferenceVerification::Verify,
        );
    }

    pub unsafe fn tag_builtin_code_object(&self, code: Tagged<Code>, name: Ptr<i8>) {
        self.tag_object(
            TaggedObject::from_tagged_impl(code.base.base),
            self.names.get_formatted(c"system / Code / %s (builtin)".p(), rt::va!(name)),
            optional_2::new(),
            true,
        );
        if code.has_instruction_stream() {
            self.tag_object(
                TaggedObject::from_tagged_impl(code.instruction_stream().base.base),
                self.names.get_formatted(c"system / InstructionStream / %s (builtin)".p(), rt::va!(name)),
                optional_2::new(),
                true,
            );
        }
    }

    pub unsafe fn extract_code_references(&self, entry: Ptr<HeapEntry>, code: Tagged<Code>) {
        if !code.has_instruction_stream() {
            return;
        }
        self.set_internal_reference(
            entry,
            c"instruction_stream".p(),
            TaggedObject::from_tagged_impl(code.instruction_stream().base.base),
            Code::INSTRUCTION_STREAM_OFFSET as i32,
        );
        if matches!(code.kind(), CodeKind::BASELINE) {
            self.tag_object(
                TaggedObject::from_tagged_impl(code.bytecode_or_interpreter_data().base.base),
                c"(interpreter data)".p(),
                optional_2::new(),
                false,
            );
            self.set_internal_reference(
                entry,
                c"interpreter_data".p(),
                TaggedObject::from_tagged_impl(code.bytecode_or_interpreter_data().base.base),
                Code::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            );
            self.tag_object(
                TaggedObject::from_tagged_impl(code.bytecode_offset_table().base.base),
                c"(bytecode offset table)".p(),
                optional_2::from_value(HeapEntryType::Code),
                false,
            );
            self.set_internal_reference(
                entry,
                c"bytecode_offset_table".p(),
                TaggedObject::from_tagged_impl(code.bytecode_offset_table().base.base),
                Code::POSITION_TABLE_OFFSET as i32,
            );
        } else if code.uses_deoptimization_data() {
            let deoptimization_data = code.deoptimization_data();
            self.tag_object(
                TaggedObject::from_tagged_impl(deoptimization_data.base.base),
                c"(code deopt data)".p(),
                optional_2::from_value(HeapEntryType::Code),
                false,
            );
            self.set_internal_reference(
                entry,
                c"deoptimization_data".p(),
                TaggedObject::from_tagged_impl(deoptimization_data.base.base),
                Code::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            );
            if *Ptr::to(&mut TrustedFixedArrayBase::ulength(&deoptimization_data)).value_move() > 0 {
                self.tag_object(
                    TaggedObject::from_tagged_impl(deoptimization_data.frame_translation().base.base),
                    c"(code deopt data)".p(),
                    optional_2::from_value(HeapEntryType::Code),
                    false,
                );
                self.tag_object(
                    TaggedObject::from_tagged_impl(deoptimization_data.literal_array().base.base),
                    c"(code deopt data)".p(),
                    optional_2::from_value(HeapEntryType::Code),
                    false,
                );
                self.tag_object(
                    TaggedObject::from_tagged_impl(deoptimization_data.inlining_positions().base.base),
                    c"(code deopt data)".p(),
                    optional_2::from_value(HeapEntryType::Code),
                    false,
                );
            }
            self.tag_object(
                TaggedObject::from_tagged_impl(code.source_position_table().base.base),
                c"(source position table)".p(),
                optional_2::from_value(HeapEntryType::Code),
                false,
            );
            self.set_internal_reference(
                entry,
                c"source_position_table".p(),
                TaggedObject::from_tagged_impl(code.source_position_table().base.base),
                Code::POSITION_TABLE_OFFSET as i32,
            );
        }
    }

    pub unsafe fn extract_instruction_stream_references(
        &self,
        entry: Ptr<HeapEntry>,
        istream: Tagged<InstructionStream>,
    ) {
        let mut code = <Tagged<Code>>::new();
        if !istream.try_get_code(code.p(), ACQUIRE_LOAD) {
            // Not yet initialized.
            return;
        }
        self.tag_object(
            TaggedObject::from_tagged_impl(code.base.base),
            c"(code)".p(),
            optional_2::from_value(HeapEntryType::Code),
            false,
        );
        self.set_internal_reference(
            entry,
            c"code".p(),
            TaggedObject::from_tagged_impl(code.base.base),
            InstructionStream::CODE_OFFSET as i32,
        );
        self.tag_object(
            TaggedObject::from_tagged_impl(istream.relocation_info().base.base),
            c"(code relocation info)".p(),
            optional_2::from_value(HeapEntryType::Code),
            false,
        );
        self.set_internal_reference(
            entry,
            c"relocation_info".p(),
            TaggedObject::from_tagged_impl(istream.relocation_info().base.base),
            InstructionStream::RELOCATION_INFO_OFFSET as i32,
        );
        if istream.is_fully_initialized() {
            let mut reloc_index: i32 = 0;
            rt::local!(
                it = RelocIterator::construct_with_istream(istream, InstructionStreamBodyDescriptor::RELOC_MODE_MASK)
            );
            while !it.done() {
                let rinfo = it.rinfo();
                if RelocInfo::is_code_target_mode(rinfo.rmode()) {
                    let target = InstructionStream::from_target_address(rinfo.target_address());
                    self.set_hidden_reference(
                        istream.base,
                        entry,
                        reloc_index,
                        TaggedObject::from_tagged_impl(target.base.base),
                        -1 * TAGGED_SIZE,
                    );
                    reloc_index = reloc_index.wrapping_add(1);
                } else if RelocInfo::is_embedded_object_mode(rinfo.rmode()) {
                    let object = rinfo.target_object();
                    if code.is_weak_object(object) {
                        self.set_weak_reference(
                            entry,
                            reloc_index,
                            TaggedObject::from_tagged_impl(object.base),
                            optional_2::new(),
                        );
                        reloc_index = reloc_index.wrapping_add(1);
                    } else {
                        self.set_hidden_reference(
                            istream.base,
                            entry,
                            reloc_index,
                            TaggedObject::from_tagged_impl(object.base),
                            -1 * TAGGED_SIZE,
                        );
                        reloc_index = reloc_index.wrapping_add(1);
                    }
                }
                it.next();
            }
        }
    }

    pub unsafe fn extract_cell_references(&self, entry: Ptr<HeapEntry>, cell: Tagged<Cell>) {
        let maybe_value = cell.maybe_value();
        let mut heap_object = TaggedHeapObject::new();
        let mut reference_type = HeapObjectReferenceType::WEAK;
        if maybe_value.get_heap_object_with_result_and_reference_type(heap_object.p(), reference_type.p()) {
            if matches!(reference_type, HeapObjectReferenceType::WEAK) {
                self.set_weak_reference_str(
                    entry,
                    c"value".p(),
                    TaggedObject::from_tagged_impl(heap_object.base),
                    offset_of!(Cell, maybe_value) as i32,
                    ReferenceVerification::Verify,
                );
            } else {
                rt::dcheck!(matches!(reference_type, HeapObjectReferenceType::STRONG));
                self.set_internal_reference(
                    entry,
                    c"value".p(),
                    TaggedObject::from_tagged_impl(heap_object.base),
                    offset_of!(Cell, maybe_value) as i32,
                );
            }
        }
    }

    pub unsafe fn extract_feedback_cell_references(&self, entry: Ptr<HeapEntry>, feedback_cell: Tagged<FeedbackCell>) {
        self.tag_object(
            TaggedObject::from_tagged_impl(feedback_cell.base.base),
            c"(feedback cell)".p(),
            optional_2::new(),
            false,
        );
        self.set_internal_reference(
            entry,
            c"value".p(),
            TaggedObject::from_tagged_impl(feedback_cell.value().base.base),
            offset_of!(FeedbackCell, value) as i32,
        );
    }

    pub unsafe fn extract_property_cell_references(&self, entry: Ptr<HeapEntry>, cell: Tagged<PropertyCell>) {
        self.set_internal_reference(entry, c"value".p(), cell.value(), offset_of!(PropertyCell, value) as i32);
        self.tag_object(
            TaggedObject::from_tagged_impl(cell.dependent_code().base.base),
            c"(dependent code)".p(),
            optional_2::new(),
            false,
        );
        self.set_internal_reference(
            entry,
            c"dependent_code".p(),
            TaggedObject::from_tagged_impl(cell.dependent_code().base.base),
            offset_of!(PropertyCell, dependent_code) as i32,
        );
    }

    pub unsafe fn extract_prototype_info_references(&self, entry: Ptr<HeapEntry>, info: Tagged<PrototypeInfo>) {
        self.tag_object(
            info.prototype_chain_enum_cache().base,
            c"(prototype chain enum cache)".p(),
            optional_2::from_value(HeapEntryType::ObjectShape),
            false,
        );
        self.tag_object(
            info.prototype_users().base,
            c"(prototype users)".p(),
            optional_2::from_value(HeapEntryType::ObjectShape),
            false,
        );
    }

    pub unsafe fn extract_allocation_site_references(&self, entry: Ptr<HeapEntry>, site: Tagged<AllocationSite>) {
        self.set_internal_reference(
            entry,
            c"transition_info".p(),
            site.transition_info_or_boilerplate().base,
            offset_of!(AllocationSite, transition_info_or_boilerplate) as i32,
        );
        self.set_internal_reference(
            entry,
            c"nested_site".p(),
            site.nested_site().base,
            offset_of!(AllocationSite, nested_site) as i32,
        );
        self.tag_object(
            TaggedObject::from_tagged_impl(site.dependent_code().base.base),
            c"(dependent code)".p(),
            optional_2::from_value(HeapEntryType::Code),
            false,
        );
        self.set_internal_reference(
            entry,
            c"dependent_code".p(),
            TaggedObject::from_tagged_impl(site.dependent_code().base.base),
            offset_of!(AllocationSite, dependent_code) as i32,
        );
    }

    pub unsafe fn extract_array_boilerplate_description_references(
        &self,
        entry: Ptr<HeapEntry>,
        value: Tagged<ArrayBoilerplateDescription>,
    ) {
        let constant_elements = value.constant_elements();
        self.set_internal_reference(
            entry,
            c"constant_elements".p(),
            TaggedObject::from_tagged_impl(constant_elements.base.base),
            offset_of!(ArrayBoilerplateDescription, constant_elements) as i32,
        );
        self.tag_object(
            TaggedObject::from_tagged_impl(constant_elements.base.base),
            c"(constant elements)".p(),
            optional_2::from_value(HeapEntryType::Code),
            false,
        );
    }

    pub unsafe fn extract_regexp_boilerplate_description_references(
        &self,
        entry: Ptr<HeapEntry>,
        value: Tagged<RegExpBoilerplateDescription>,
    ) {
        self.tag_object(
            TaggedObject::from_tagged_impl(value.data(IsolateForSandbox::from_isolate(self.isolate())).base.base),
            c"(RegExpData)".p(),
            optional_2::from_value(HeapEntryType::Code),
            false,
        );
    }

    pub unsafe fn extract_js_array_buffer_references(&self, entry: Ptr<HeapEntry>, buffer: Tagged<JSArrayBuffer>) {
        // Setup a reference to a native memory backing_store object.
        if buffer.backing_store().is_null() {
            return;
        }
        let data_size = buffer.get_byte_length();
        let mut allocator = ExternalDataEntryAllocator::new(data_size, self.p(), c"system / JSArrayBufferData".p());
        let data_entry = self.generator.find_or_add_entry(buffer.backing_store(), allocator.p().cast());
        entry.set_named_reference(
            HeapGraphEdgeType::Internal,
            c"backing_store".p(),
            data_entry,
            self.generator,
            ReferenceVerification::OffHeapPointer,
        );
    }

    pub unsafe fn extract_js_promise_references(&self, entry: Ptr<HeapEntry>, promise: Tagged<JSPromise>) {
        self.set_internal_reference(
            entry,
            c"reactions_or_result".p(),
            promise.reactions_or_result().base,
            offset_of!(JSPromise, reactions_or_result) as i32,
        );
    }

    pub unsafe fn extract_js_generator_object_references(
        &self,
        entry: Ptr<HeapEntry>,
        generator: Tagged<JSGeneratorObject>,
    ) {
        self.set_internal_reference(
            entry,
            c"function".p(),
            TaggedObject::from_tagged_impl(generator.function().base.base),
            offset_of!(JSGeneratorObject, function) as i32,
        );
        self.set_internal_reference(
            entry,
            c"context".p(),
            TaggedObject::from_tagged_impl(generator.context().base.base),
            offset_of!(JSGeneratorObject, context) as i32,
        );
        self.set_internal_reference(
            entry,
            c"receiver".p(),
            generator.receiver().base,
            offset_of!(JSGeneratorObject, receiver) as i32,
        );
        self.set_internal_reference(
            entry,
            c"parameters_and_registers".p(),
            TaggedObject::from_tagged_impl(generator.parameters_and_registers().base.base),
            offset_of!(JSGeneratorObject, parameters_and_registers) as i32,
        );
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"continuation".p(), generator.continuation());
    }

    pub unsafe fn extract_fixed_array_references(&self, entry: Ptr<HeapEntry>, array: Tagged<FixedArray>) {
        let array_len = *Ptr::to(&mut array.ulength()).value_move();
        let mut i: u32 = 0;
        let l = array_len;
        while i < l {
            // DCHECK(!HasWeakHeapObjectTag(array->get(i)));
            self.set_internal_reference_i32(
                entry,
                i as i32,
                array.get(i),
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(i as i32),
            );
            i += 1;
        }
    }

    pub unsafe fn extract_number_reference(&self, entry: Ptr<HeapEntry>, number: TaggedObject) {
        rt::dcheck!(is_number(number));
        // Must be large enough to fit any double, int, or size_t.
        rt::local!(arr, [i8; 32]);
        let buffer = array_vector(arr);
        let string: string_view = if is_smi_object(number) {
            let int_value = Smi::to_int(number);
            int_to_string_view(int_value, buffer)
        } else {
            let double_value = cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(number).value();
            double_to_string_view(double_value, buffer)
        };
        // get_copy() requires a null-terminated C-String, as the underlying hash map
        // uses strcmp.
        let name =
            self.names.get_copy(rt::scoped(string::with_string_view(string, rt::zeroed!(allocator<i8>))).0.c_str());
        let id = self.heap_object_map.get_next_id();
        let child_entry = self.snapshot.add_entry(HeapEntryType::String, name, id, 0, 0);
        entry.set_named_reference(
            HeapGraphEdgeType::Internal,
            c"value".p(),
            child_entry,
            self.generator,
            ReferenceVerification::Verify,
        );
    }

    pub unsafe fn extract_bytecode_array_references(&self, entry: Ptr<HeapEntry>, bytecode: Tagged<BytecodeArray>) {
        self.recursively_tag_constant_pool(
            TaggedObject::from_tagged_impl(bytecode.constant_pool().base.base),
            c"(constant pool)".p(),
            HeapEntryType::Code,
            3,
        );
        self.tag_object(
            TaggedObject::from_tagged_impl(bytecode.handler_table().base.base),
            c"(handler table)".p(),
            optional_2::from_value(HeapEntryType::Code),
            false,
        );
        self.tag_object(
            bytecode.raw_source_position_table(ACQUIRE_LOAD).base,
            c"(source position table)".p(),
            optional_2::from_value(HeapEntryType::Code),
            false,
        );
    }

    pub unsafe fn extract_scope_info_references(&self, entry: Ptr<HeapEntry>, info: Tagged<ScopeInfo>) {
        // Empty ScopeInfo is used for builtins and NativeContexts and does not have
        // any of the following fields.
        if info.is_empty() {
            return;
        }
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"scope_type".p(), info.scope_type() as i32);
        self.add_string_edge(
            entry,
            HeapGraphEdgeType::Internal,
            c"scope_type_name".p(),
            scope_info::to_string(info.scope_type()),
        );
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"scope_id".p(), info.unique_id_in_script());
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"context_local_count".p(), info.context_local_count());
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"parameter_count".p(), info.parameter_count());
        if info.has_outer_scope_info() {
            self.set_internal_reference(
                entry,
                c"outer_scope_info".p(),
                TaggedObject::from_tagged_impl(info.outer_scope_info_2().base.base),
                info.outer_scope_info_offset(),
            );
        }
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"start_position".p(), info.start_position());
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"end_position".p(), info.end_position());
        if !info.has_inlined_local_names() {
            self.tag_object(
                TaggedObject::from_tagged_impl(info.context_local_names_hashtable().base.base),
                c"(context local names)".p(),
                optional_2::from_value(HeapEntryType::Code),
                false,
            );
        }
    }

    pub unsafe fn extract_feedback_vector_references(
        &self,
        entry: Ptr<HeapEntry>,
        feedback_vector: Tagged<FeedbackVector>,
    ) {
        let mut i: u32 = 0;
        while i < *Ptr::to(&mut feedback_vector.length()).value_move() {
            let maybe_entry = feedback_vector.slots_start().add(i).deref();
            let mut entry_obj = TaggedHeapObject::new();
            if maybe_entry.get_heap_object_if_strong_weak(entry_obj.p())
                && (entry_obj.map().instance_type() == instance_types::WEAK_FIXED_ARRAY_TYPE
                    || is_fixed_array_exact_heap_object(entry_obj))
            {
                self.tag_object(
                    TaggedObject::from_tagged_impl(entry_obj.base),
                    c"(feedback)".p(),
                    optional_2::from_value(HeapEntryType::Code),
                    false,
                );
            }
            i += 1;
        }
    }

    pub unsafe fn extract_descriptor_array_references(&self, entry: Ptr<HeapEntry>, array: Tagged<DescriptorArray>) {
        self.set_internal_reference(
            entry,
            c"enum_cache".p(),
            TaggedObject::from_tagged_impl(array.enum_cache().base.base),
            offset_of!(DescriptorArray, enum_cache) as i32,
        );
        let start = CompressedMaybeObjectSlot::from_slot_base(array.get_descriptor_slot(0).base);
        let end = CompressedMaybeObjectSlot::from_slot_base(
            array.get_descriptor_slot(array.number_of_all_descriptors() as i32).base,
        );
        let mut i: i32 = 0;
        while start.add(i as u32).lt(end.base) {
            let slot = start.add(i as u32);
            let offset = slot.address().wrapping_sub(array.base.address()) as i32;
            let object = slot.deref();
            let mut heap_object = TaggedHeapObject::new();
            if object.get_heap_object_if_weak_weak(heap_object.p()) {
                self.set_weak_reference(
                    entry,
                    i,
                    TaggedObject::from_tagged_impl(heap_object.base),
                    optional_2::from_value_2(offset),
                );
            } else if object.get_heap_object_if_strong_weak(heap_object.p()) {
                self.set_internal_reference_i32(entry, i, TaggedObject::from_tagged_impl(heap_object.base), offset);
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn extract_enum_cache_references(&self, entry: Ptr<HeapEntry>, cache: Tagged<EnumCache>) {
        self.tag_object(
            TaggedObject::from_tagged_impl(cache.keys().base.base),
            c"(enum cache)".p(),
            optional_2::from_value(HeapEntryType::ObjectShape),
            false,
        );
        self.tag_object(
            TaggedObject::from_tagged_impl(cache.indices().base.base),
            c"(enum cache)".p(),
            optional_2::from_value(HeapEntryType::ObjectShape),
            false,
        );
    }

    pub unsafe fn extract_transition_array_references(
        &self,
        entry: Ptr<HeapEntry>,
        transitions: Tagged<TransitionArray>,
    ) {
        if transitions.has_prototype_transitions() {
            self.tag_object(
                TaggedObject::from_tagged_impl(transitions.get_prototype_transitions().base.base),
                c"(prototype transitions)".p(),
                optional_2::from_value(HeapEntryType::ObjectShape),
                false,
            );
        }
    }

    pub unsafe fn extract_weak_array_references_weak_array_list(
        &self,
        header_size: i32,
        entry: Ptr<HeapEntry>,
        array: Tagged<WeakArrayList>,
    ) {
        let array_len = *Ptr::to(&mut array.ulength()).value_move();
        for i in 0..array_len {
            let object = TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, i);
            let mut heap_object = TaggedHeapObject::new();
            if object.get_heap_object_if_weak_weak(heap_object.p()) {
                self.set_weak_reference(
                    entry,
                    i as i32,
                    TaggedObject::from_tagged_impl(heap_object.base),
                    optional_2::<i32>::from_value_u32(
                        (header_size as u32).wrapping_add(i.wrapping_mul(TAGGED_SIZE as u32)),
                    ),
                );
            } else if object.get_heap_object_if_strong_weak(heap_object.p()) {
                self.set_internal_reference_i32(
                    entry,
                    i as i32,
                    TaggedObject::from_tagged_impl(heap_object.base),
                    header_size.wrapping_add((i as i32).wrapping_mul(TAGGED_SIZE)),
                );
            }
        }
    }

    pub unsafe fn extract_weak_array_references_weak_fixed_array(
        &self,
        header_size: i32,
        entry: Ptr<HeapEntry>,
        array: Tagged<WeakFixedArray>,
    ) {
        let array_len = *Ptr::to(&mut array.ulength()).value_move();
        for i in 0..array_len {
            let object = array.get(i);
            let mut heap_object = TaggedHeapObject::new();
            if object.get_heap_object_if_weak_weak(heap_object.p()) {
                self.set_weak_reference(
                    entry,
                    i as i32,
                    TaggedObject::from_tagged_impl(heap_object.base),
                    optional_2::<i32>::from_value_u32(
                        (header_size as u32).wrapping_add(i.wrapping_mul(TAGGED_SIZE as u32)),
                    ),
                );
            } else if object.get_heap_object_if_strong_weak(heap_object.p()) {
                self.set_internal_reference_i32(
                    entry,
                    i as i32,
                    TaggedObject::from_tagged_impl(heap_object.base),
                    header_size.wrapping_add((i as i32).wrapping_mul(TAGGED_SIZE)),
                );
            }
        }
    }

    pub unsafe fn extract_property_references(&self, js_obj: Tagged<JSObject>, entry: Ptr<HeapEntry>) {
        let isolate = Isolate::Current();
        if js_obj.has_fast_properties() {
            let descs = js_obj.map().instance_descriptors();
            let range = js_obj.map().iterate_own_descriptors();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let i = begin.deref();
                let details = descs.get_details(i);
                match details.location() {
                    PropertyLocation::Field => {
                        let k = descs.get_key(i);
                        let field_index = FieldIndex::for_details(js_obj.map(), details);
                        let value = js_obj.raw_fast_property_at(field_index).base;
                        let field_offset: i32 = if field_index.is_inobject() { field_index.offset() } else { -1 };
                        self.set_data_or_accessor_property_reference(
                            details.kind(),
                            entry,
                            k,
                            value,
                            Ptr::null(),
                            field_offset,
                        );
                    }
                    PropertyLocation::Descriptor => {
                        self.set_data_or_accessor_property_reference(
                            details.kind(),
                            entry,
                            descs.get_key(i),
                            descs.get_strong_value(i),
                            Ptr::null(),
                            -1,
                        );
                    }
                }
                begin.inc();
            }
        } else if is_js_global_object_heap_object(js_obj.base) {
            // We assume that global objects can only have slow properties.
            let dictionary =
                cast::<JSGlobalObject, JSObject, _, Tagged<JSGlobalObject>>(js_obj).global_dictionary(ACQUIRE_LOAD);
            let roots = ReadOnlyRoots::from_isolate(isolate);
            let range = dictionary.iterate_entries();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                'next: {
                    let i = begin.deref();
                    if !HashTable::<GlobalDictionary, GlobalDictionaryShape>::is_key(roots, dictionary.key_at::<{ HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }>(i)) {
                        break 'next;
                    }
                    let cell = dictionary.cell_at(i);
                    let name = cell.name();
                    let value = cell.value();
                    let details = cell.property_details();
                    self.set_data_or_accessor_property_reference(details.kind(), entry, name, value, Ptr::null(), -1);
                }
                begin.inc();
            }
        } else {
            let dictionary = js_obj.property_dictionary();
            let roots = ReadOnlyRoots::from_isolate(isolate);
            let range = dictionary.iterate_entries();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                'next: {
                    let i = begin.deref();
                    let k = dictionary.key_at::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }>(i);
                    if !HashTable::<NameDictionary, NameDictionaryShape>::is_key(roots, k) {
                        break 'next;
                    }
                    let value = dictionary.value_at(i);
                    let details = dictionary.details_at_name_dictionary(i);
                    self.set_data_or_accessor_property_reference(
                        details.kind(),
                        entry,
                        cast::<Name, Object, _, _>(k),
                        value,
                        Ptr::null(),
                        -1,
                    );
                }
                begin.inc();
            }
        }
    }

    pub unsafe fn extract_accessor_pair_property(
        &self,
        entry: Ptr<HeapEntry>,
        key: Tagged<Name>,
        callback_obj: TaggedObject,
        field_offset: i32,
    ) {
        if !is_accessor_pair(callback_obj) {
            return;
        }
        let accessors = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(callback_obj);
        self.set_property_reference(
            entry,
            key,
            TaggedObject::from_tagged_impl(accessors.base.base),
            Ptr::null(),
            field_offset,
        );
        let getter = accessors.getter();
        if !heap_object::is_oddball(getter) {
            self.set_property_reference(entry, key, getter, c"get %s".p(), -1);
        }
        let setter = accessors.setter();
        if !heap_object::is_oddball(setter) {
            self.set_property_reference(entry, key, setter, c"set %s".p(), -1);
        }
    }

    pub unsafe fn extract_element_references(&self, js_obj: Tagged<JSObject>, entry: Ptr<HeapEntry>) {
        let roots = get_read_only_roots();
        if js_obj.has_object_elements() {
            let elements = cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(js_obj.elements());
            let length: u32 = if is_js_array_heap_object(js_obj.base) {
                Smi::to_uint(cast::<JSArray, JSObject, _, Tagged<JSArray>>(js_obj).length().base)
            } else {
                *Ptr::to(&mut elements.ulength()).value_move()
            };
            for i in 0..length {
                if !is_the_hole_object(elements.get(i)) {
                    self.set_element_reference(entry, i as i32, elements.get(i));
                }
            }
        } else if js_obj.has_dictionary_elements() {
            let dictionary = js_obj.element_dictionary();
            let range = dictionary.iterate_entries();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                'next: {
                    let i = begin.deref();
                    let k = dictionary.key_at::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }>(i);
                    if !HashTable::<NumberDictionary, NumberDictionaryShape>::is_key(roots, k) {
                        break 'next;
                    }
                    let index: u32 = rt::f64_to_u32(Object::number_value(cast::<Number, Object, _, _>(k)));
                    self.set_element_reference(entry, index as i32, dictionary.value_at(i));
                }
                begin.inc();
            }
        }
    }

    pub unsafe fn extract_internal_references(&self, js_obj: Tagged<JSObject>, entry: Ptr<HeapEntry>) {
        let length = js_obj.get_embedder_field_count();
        for i in 0..length {
            let o = js_obj.get_embedder_field(i);
            self.set_internal_reference_i32(entry, i, o, js_obj.get_embedder_field_offset(i));
        }
        if is_js_api_wrapper_object(js_obj.base) {
            RawHashSetJSObject::insert::<JSObject>(&*self.generator.get_cpp_heap_wrappers(), js_obj.p());
        }
    }

    pub unsafe fn extract_cpp_heap_external_references(
        &self,
        entry: Ptr<HeapEntry>,
        obj: Tagged<CppHeapExternalObject>,
    ) {
        RawHashSetJSObject::insert::<CppHeapExternalObject>(&*self.generator.get_cpp_heap_wrappers(), obj.p());
    }

    pub unsafe fn extract_cpp_gc_managed_base_references(&self, entry: Ptr<HeapEntry>, obj: Tagged<CppGCManagedBase>) {
        RawHashSetJSObject::insert::<CppGCManagedBase>(&*self.generator.get_cpp_heap_wrappers(), obj.p());
    }

    pub unsafe fn extract_wasm_struct_references(&self, obj: Tagged<WasmStruct>, entry: Ptr<HeapEntry>) {
        let info = obj.map().wasm_type_info();
        let type_ = get_type_canonicalizer().lookup_struct(info.type_index());
        let names = get_canonical_type_names_provider();
        let isolate = self.heap.isolate();
        let mut i: u32 = 0;
        while i < type_.field_count() {
            {
                rt::object!(sb = StringBuilder::construct());
                names.print_field_name(sb, info.type_index(), i);
                shl_i8(sb, 0);
                let field_name = self.names.get_copy(sb.start());
                match type_.field(i).kind() {
                    ValueKind::I8
                    | ValueKind::I16
                    | ValueKind::I32
                    | ValueKind::I64
                    | ValueKind::F16
                    | ValueKind::F32
                    | ValueKind::F64
                    | ValueKind::S128 => {
                        rt::object!(string, mut value_string = obj.get_field_value(i).to_string());
                        let value_name = self.names.get_copy(value_string.c_str());
                        let id = self.heap_object_map.get_next_id();
                        let child_entry = self.snapshot.add_entry(HeapEntryType::String, value_name, id, 0, 0);
                        entry.set_named_reference(
                            HeapGraphEdgeType::Internal,
                            field_name,
                            child_entry,
                            self.generator,
                            ReferenceVerification::Verify,
                        );
                    }
                    ValueKind::Ref | ValueKind::RefNull => {
                        let field_offset = type_.field_offset(i) as i32;
                        let value =
                            obj.raw_field(field_offset).load_with_cage_base(PtrComprCageBase::from_isolate(isolate));
                        // We could consider hiding {null} fields by default (like we do for
                        // arrays, see below), but for now we always include them, in the hope
                        // that they might help identify opportunities for struct size
                        // reductions.
                        let value_entry = self.get_entry(value);
                        entry.set_named_reference(
                            HeapGraphEdgeType::Property,
                            field_name,
                            value_entry,
                            self.generator,
                            ReferenceVerification::Verify,
                        );
                        self.mark_visited_field(WasmStruct::HEADER_SIZE.wrapping_add(field_offset));
                    }
                    ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
                        unreachable!();
                    }
                }
            }
            i += 1;
        }
    }

    pub unsafe fn extract_wasm_custom_map_references(&self, obj: Tagged<WasmCustomMap>, entry: Ptr<HeapEntry>) {
        // Inherited from extract_map_references:
        self.extract_map_references(entry, Tagged::from_tagged(obj));
        // Inherited from extract_wasm_struct_references:
        // TODO(jkummerow): Deduplicate.
        let info = obj.map().wasm_type_info();
        let type_ = get_type_canonicalizer().lookup_struct(info.type_index());
        let names = get_canonical_type_names_provider();
        let isolate = self.heap.isolate();
        let mut i: u32 = 0;
        while i < type_.field_count() {
            {
                rt::object!(sb = StringBuilder::construct());
                names.print_field_name(sb, info.type_index(), i);
                shl_i8(sb, 0);
                let field_name = self.names.get_copy(sb.start());
                match type_.field(i).kind() {
                    ValueKind::I8
                    | ValueKind::I16
                    | ValueKind::I32
                    | ValueKind::I64
                    | ValueKind::F16
                    | ValueKind::F32
                    | ValueKind::F64
                    | ValueKind::S128 => {
                        rt::object!(string, mut value_string = obj.get_field_value(i).to_string());
                        let value_name = self.names.get_copy(value_string.c_str());
                        let id = self.heap_object_map.get_next_id();
                        let child_entry = self.snapshot.add_entry(HeapEntryType::String, value_name, id, 0, 0);
                        entry.set_named_reference(
                            HeapGraphEdgeType::Internal,
                            field_name,
                            child_entry,
                            self.generator,
                            ReferenceVerification::Verify,
                        );
                    }
                    ValueKind::Ref | ValueKind::RefNull => {
                        let field_offset = type_.field_offset(i) as i32;
                        let value =
                            obj.raw_field(field_offset).load_with_cage_base(PtrComprCageBase::from_isolate(isolate));
                        // We could consider hiding {null} fields by default (like we do for
                        // arrays, see below), but for now we always include them, in the hope
                        // that they might help identify opportunities for struct size
                        // reductions.
                        let value_entry = self.get_entry(value);
                        entry.set_named_reference(
                            HeapGraphEdgeType::Property,
                            field_name,
                            value_entry,
                            self.generator,
                            ReferenceVerification::Verify,
                        );
                        self.mark_visited_field(WasmCustomMap::HEADER_SIZE.wrapping_add(field_offset));
                    }
                    ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
                        unreachable!();
                    }
                }
            }
            i += 1;
        }
    }

    pub unsafe fn extract_wasm_array_references(&self, obj: Tagged<WasmArray>, entry: Ptr<HeapEntry>) {
        let element_type = obj.map().wasm_type_info().element_type();
        if !element_type.is_ref() {
            return;
        }
        let isolate = self.heap.isolate();
        let mut i: u32 = 0;
        while i < obj.length() {
            let value = obj.element_slot(i).load_with_cage_base(PtrComprCageBase::from_isolate(isolate));
            self.set_element_reference(entry, i as i32, value);
            self.mark_visited_field(obj.element_offset(i) as i32);
            i += 1;
        }
    }

    pub unsafe fn extract_wasm_trusted_instance_data_references(
        &self,
        trusted_data: Tagged<WasmTrustedInstanceData>,
        entry: Ptr<HeapEntry>,
    ) {
        for i in 0..13usize {
            let offset = *TAGGED_FIELD_OFFSETS.p().index(i);
            self.set_internal_reference(
                entry,
                *TAGGED_FIELD_NAMES.p().index(i),
                <TaggedField<Object>>::load_2(trusted_data.base, offset as i32),
                offset as i32,
            );
        }
        for i in 0..8usize {
            let offset = *PROTECTED_FIELD_OFFSETS.p().index(i);
            self.set_internal_reference(
                entry,
                *PROTECTED_FIELD_NAMES.p().index(i),
                trusted_data
                    .raw_protected_pointer_field(offset as i32)
                    .base
                    .load_with_cage_base(PtrComprCageBase::from_isolate(self.heap.isolate())),
                offset as i32,
            );
        }
    }

    pub unsafe fn extract_wasm_instance_object_references(
        &self,
        instance_object: Tagged<WasmInstanceObject>,
        entry: Ptr<HeapEntry>,
    ) {
        self.set_internal_reference(
            entry,
            c"trusted_data".p(),
            TaggedObject::from_tagged_impl(
                instance_object
                    .trusted_data_allow_unpublished(IsolateForSandbox::from_isolate(self.heap.isolate()))
                    .base
                    .base,
            ),
            offset_of!(WasmInstanceObject, trusted_data) as i32,
        );
        self.set_internal_reference(
            entry,
            c"module_object".p(),
            TaggedObject::from_tagged_impl(instance_object.module_object().base.base),
            offset_of!(WasmInstanceObject, module_object) as i32,
        );
        self.set_internal_reference(
            entry,
            c"exports".p(),
            TaggedObject::from_tagged_impl(instance_object.exports_object().base.base),
            offset_of!(WasmInstanceObject, exports_object) as i32,
        );
    }

    pub unsafe fn extract_wasm_module_object_references(
        &self,
        module_object: Tagged<WasmModuleObject>,
        entry: Ptr<HeapEntry>,
    ) {
        self.set_internal_reference(
            entry,
            c"managed_native_module".p(),
            TaggedObject::from_tagged_impl(module_object.managed_native_module().base.base),
            offset_of!(WasmModuleObject, managed_native_module) as i32,
        );
        self.set_internal_reference(
            entry,
            c"script".p(),
            TaggedObject::from_tagged_impl(module_object.script().base.base),
            offset_of!(WasmModuleObject, script) as i32,
        );
    }

    pub unsafe fn get_constructor(isolate: Ptr<Isolate>, receiver: Tagged<JSReceiver>) -> Tagged<JSFunction> {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let maybe_constructor = JSReceiver::get_constructor(isolate, direct_handle_tagged(receiver, isolate));
        if maybe_constructor.is_null() {
            return Tagged::new();
        }
        maybe_constructor.to_handle_checked().deref()
    }

    pub unsafe fn get_constructor_name(isolate: Ptr<Isolate>, object: Tagged<JSObject>) -> Tagged<String> {
        let _scope = rt::scoped(HandleScope::new(isolate));
        JSReceiver::get_constructor_name(
            isolate,
            DirectHandle::from_direct_handle_js_object(direct_handle_tagged(object, isolate)),
        )
        .deref()
    }

    pub unsafe fn get_entry(&self, obj: TaggedObject) -> Ptr<HeapEntry> {
        if is_heap_object(obj) {
            return self.generator.find_or_add_entry(Ptr::new(obj.ptr() as *mut rt::c_void), self.p().cast());
        }
        rt::dcheck!(is_smi_object(obj));
        self.generator.find_or_add_entry_smi(cast::<Smi, Object, _, _>(obj), self.p().cast())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsReferencesExtractor {
    pub base: RootVisitor,
    pub explorer: Ptr<V8HeapExplorer>,
    pub visiting_weak_roots: bool,
}

rt::derives!(RootsReferencesExtractor, base: RootVisitor);

impl RootsReferencesExtractor {
    #[inline]
    pub unsafe fn destroy(&self) { RootVisitor::destroy(self); }

    #[inline]
    pub unsafe fn new(explorer: Ptr<V8HeapExplorer>) -> Self {
        let mut this = Self { base: RootVisitor::new(), explorer, visiting_weak_roots: false };
        this.vptr = Ptr::new(rt::table!(ROOTS_REFERENCES_EXTRACTOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn set_visiting_weak_roots(&self) { self.m().visiting_weak_roots = true; }

    #[inline]
    pub unsafe fn visit_root_pointer(&self, root: Root, description: Ptr<i8>, p: FullObjectSlot) {
        let object = p.deref();
        if matches!(root, Root::Builtins) {
            self.explorer.tag_builtin_code_object(
                checked_cast::<
                    Code,
                    Object,
                    _,
                    _,
                    CastTraitsImpl<Code>,
                    CastTraitsCode,
                    (),
                    _,
                    CastTraitsCode,
                    (),
                    _,
                    _,
                    _,
                    _,
                >(object),
                description,
            );
        }
        self.explorer.set_gc_subroot_reference(root, description, self.visiting_weak_roots, object);
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let p = start;
        while p.lt(end.base) {
            // DCHECK(!MapWord::IsPacked(p.relaxed_load().ptr()));
            self.visit_root_pointer(root, description, p);
            p.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
    }

    #[inline]
    pub unsafe fn visit_compressed_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        let cage_base = PtrComprCageBase::from_isolate(self.explorer.heap.isolate());
        let p = start;
        while p.base.base.lt(end.base.base) {
            self.explorer.set_gc_subroot_reference(
                root,
                description,
                self.visiting_weak_roots,
                p.base.load_with_cage_base(cage_base),
            );
            SlotBase::<OffHeapObjectSlot, u32, 4>::inc::<{ SLOT_DATA_SIZE_U32 }>(&p);
        }
    }

    /// Keep this synced with
    /// MarkCompactCollector::RootMarkingVisitor::visit_running_code.
    #[inline]
    pub unsafe fn visit_running_code(&self, code_slot: FullObjectSlot, istream_or_smi_zero_slot: FullObjectSlot) {
        let istream_or_smi_zero = istream_or_smi_zero_slot.deref();
        if istream_or_smi_zero.ne(Smi::zero().base) {
            let code = checked_cast::<
                Code,
                Object,
                _,
                Tagged<Code>,
                CastTraitsImpl<Code>,
                CastTraitsCode,
                (),
                _,
                CastTraitsCode,
                (),
                _,
                _,
                _,
                _,
            >(code_slot.deref());
            code.iterate_deoptimization_literals(self.p().cast());
            self.visit_root_pointer(Root::StackRoots, Ptr::null(), istream_or_smi_zero_slot);
        }
        self.visit_root_pointer(Root::StackRoots, Ptr::null(), code_slot);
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
        type_info: ptr::null(),
        slots: RootsReferencesExtractorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_root_pointers(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3), rt::same_bytes(p4))
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                (*p0).visit_root_pointer(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_compressed_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                (*p0).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { Ptr::new(p0 as *mut RootVisitor).synchronize(SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        },
    },));

impl V8HeapExplorer {
    pub unsafe fn iterate_and_extract_references(&self, generator: Ptr<HeapSnapshotGenerator>) -> bool {
        self.m().generator = generator;
        // Create references to the synthetic roots.
        self.set_root_gc_roots_reference();
        for root in 0..Root::NumberOfRoots as i32 {
            self.set_gc_roots_reference(Root::from_raw(root));
        }
        // Make sure builtin code objects get their builtin tags
        // first. Otherwise a particular JSFunction object could set
        // its custom name to a generic builtin.
        let mut extractor = RootsReferencesExtractor::new(self.p());
        Ptr::to(&mut ReadOnlyRoots::from_heap(self.heap)).iterate(extractor.p().cast());
        self.heap.iterate_roots(
            extractor.p().cast(),
            EnumSet::<SkipRoot, i32> { bits: 132, _of: PhantomData },
            IterateRootsMode::MainIsolate,
        );
        extractor.set_visiting_weak_roots();
        self.heap.iterate_weak_roots(extractor.p().cast(), <EnumSet<SkipRoot>>::new());
        self.heap.isolate().global_handles().iterate_weak_roots(extractor.p().cast());
        let mut interrupted = false;
        rt::object!(iterator = CombinedHeapObjectIterator::construct(self.heap, HeapObjectsFiltering::NoFiltering));
        // Heap iteration need not be finished but progress reporting may depend on
        // it being finished.
        let mut obj = iterator.next();
        while !obj.is_null() {
            'next: {
                if interrupted {
                    break 'next;
                }
                // There's nothing interesting to see for inaccessible objects anyway.
                if is_inaccessible(obj) {
                    break 'next;
                }
                self.m().max_pointers = (obj.size() / TAGGED_SIZE) as usize;
                if self.max_pointers > self.visited_fields.size() {
                    // Reallocate to right size.
                    self.visited_fields.resize(self.max_pointers, false);
                }
                let entry = self.get_entry(TaggedObject::from_tagged_impl(obj.base));
                self.extract_references(entry, obj);
                self.set_internal_reference(
                    entry,
                    c"map".p(),
                    TaggedObject::from_tagged_impl(obj.map().base.base),
                    offset_of!(HeapObject, map) as i32,
                );
                // Extract unvisited fields as hidden references and restore tags
                // of visited fields.
                let mut refs_extractor = IndexedReferencesExtractor::new(self.p(), obj, entry);
                visit_object(self.heap.isolate(), obj, refs_extractor.p().cast());
                // Extract location for specific object types
                self.extract_location(entry, obj);
                if !self.progress.cast::<HeapSnapshotGenerator>().progress_report(false) {
                    interrupted = true;
                }
            }
            obj = iterator.next();
            self.progress.cast::<HeapSnapshotGenerator>().progress_step();
        }
        self.m().generator = Ptr::null();
        if interrupted { false } else { self.progress.cast::<HeapSnapshotGenerator>().progress_report(true) }
    }

    pub unsafe fn is_essential_object(&self, object: TaggedObject) -> bool {
        if !is_heap_object(object) {
            return false;
        }
        // Avoid comparing objects in other pointer compression cages to objects
        // inside the main cage as the comparison may only look at the lower 32 bits.
        if TrustedHeapLayout::in_code_space(cast::<HeapObject, Object, _, _>(object))
            || TrustedHeapLayout::in_trusted_space(cast::<HeapObject, Object, _, _>(object))
        {
            return true;
        }
        let isolate = self.heap.isolate();
        let roots = ReadOnlyRoots::from_isolate(isolate);
        !is_inaccessible(cast::<HeapObject, Object, _, _>(object))
            && !is_any_hole(object)
            && !heap_object::is_oddball(object)
            && object.ne(roots.empty_byte_array().base.base.base)
            && object.ne(roots.empty_fixed_array().base.base.base)
            && object.ne(roots.empty_weak_fixed_array().base.base.base)
            && object.ne(roots.empty_descriptor_array().base.base.base)
            && object.ne(roots.fixed_array_map().base.base.base)
            && object.ne(roots.cell_map().base.base.base)
            && object.ne(roots.global_property_cell_map().base.base.base)
            && object.ne(roots.shared_function_info_map().base.base.base)
            && object.ne(roots.free_space_map().base.base.base)
            && object.ne(roots.one_pointer_filler_map().base.base.base)
            && object.ne(roots.two_pointer_filler_map().base.base.base)
    }

    pub unsafe fn is_essential_hidden_reference(&self, parent: TaggedObject, field_offset: i32) -> bool {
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
        &self,
        parent_entry: Ptr<HeapEntry>,
        reference_name: Tagged<String>,
        child_obj: TaggedObject,
        field_offset: i32,
    ) {
        let child_entry = self.get_entry(child_obj);
        if child_entry.is_null() {
            return;
        }
        parent_entry.set_named_reference(
            HeapGraphEdgeType::ContextVariable,
            self.names.get_name(Tagged::from_tagged(reference_name)),
            child_entry,
            self.generator,
            ReferenceVerification::Verify,
        );
        self.mark_visited_field(field_offset);
    }

    pub unsafe fn mark_visited_field(&self, offset: i32) {
        if offset < 0 {
            return;
        }
        let index = offset / TAGGED_SIZE;
        rt::dcheck!((index as i128) < self.max_pointers as i128);
        // DCHECK(!visited_fields[index]);
        Ptr::to(&mut self.visited_fields.index_mut(index as usize)).assign(true);
    }

    pub unsafe fn set_shortcut_reference(
        &self,
        parent_entry: Ptr<HeapEntry>,
        reference_name: Ptr<i8>,
        child_obj: TaggedObject,
    ) {
        let child_entry = self.get_entry(child_obj);
        if child_entry.is_null() {
            return;
        }
        parent_entry.set_named_reference(
            HeapGraphEdgeType::Shortcut,
            reference_name,
            child_entry,
            self.generator,
            ReferenceVerification::Verify,
        );
    }

    pub unsafe fn set_element_reference(&self, parent_entry: Ptr<HeapEntry>, index: i32, child_obj: TaggedObject) {
        let child_entry = self.get_entry(child_obj);
        if child_entry.is_null() {
            return;
        }
        parent_entry.set_indexed_reference(
            HeapGraphEdgeType::Element,
            index,
            child_entry,
            self.generator,
            ReferenceVerification::Verify,
        );
    }

    pub unsafe fn add_int_edge(
        &self,
        parent_entry: Ptr<HeapEntry>,
        type_: HeapGraphEdgeType,
        reference_name: Ptr<i8>,
        value: i32,
    ) {
        parent_entry.set_named_reference(
            type_,
            reference_name,
            self.generator.find_or_create_int_entry(value),
            self.generator,
            ReferenceVerification::Verify,
        );
    }

    pub unsafe fn add_bool_edge(
        &self,
        parent_entry: Ptr<HeapEntry>,
        type_: HeapGraphEdgeType,
        reference_name: Ptr<i8>,
        value: bool,
    ) {
        parent_entry.set_named_reference(
            type_,
            reference_name,
            self.generator.find_or_create_bool_entry(value),
            self.generator,
            ReferenceVerification::Verify,
        );
    }

    pub unsafe fn add_string_edge(
        &self,
        parent_entry: Ptr<HeapEntry>,
        type_: HeapGraphEdgeType,
        reference_name: Ptr<i8>,
        value: Ptr<i8>,
    ) {
        parent_entry.set_named_reference(
            type_,
            reference_name,
            self.generator.find_or_create_string_entry(value),
            self.generator,
            ReferenceVerification::Verify,
        );
    }

    pub unsafe fn set_internal_reference(
        &self,
        parent_entry: Ptr<HeapEntry>,
        reference_name: Ptr<i8>,
        child_obj: TaggedObject,
        field_offset: i32,
    ) {
        if !self.is_essential_object(child_obj) {
            return;
        }
        let child_entry = self.get_entry(child_obj);
        rt::dcheck!(!child_entry.is_null());
        parent_entry.set_named_reference(
            HeapGraphEdgeType::Internal,
            reference_name,
            child_entry,
            self.generator,
            ReferenceVerification::Verify,
        );
        self.mark_visited_field(field_offset);
    }

    pub unsafe fn set_internal_reference_i32(
        &self,
        parent_entry: Ptr<HeapEntry>,
        index: i32,
        child_obj: TaggedObject,
        field_offset: i32,
    ) {
        if !self.is_essential_object(child_obj) {
            return;
        }
        let child_entry = self.get_entry(child_obj);
        rt::dcheck!(!child_entry.is_null());
        parent_entry.set_named_reference(
            HeapGraphEdgeType::Internal,
            self.names.get_name_i32(index),
            child_entry,
            self.generator,
            ReferenceVerification::Verify,
        );
        self.mark_visited_field(field_offset);
    }

    pub unsafe fn set_hidden_reference(
        &self,
        parent_obj: TaggedHeapObject,
        parent_entry: Ptr<HeapEntry>,
        index: i32,
        child_obj: TaggedObject,
        field_offset: i32,
    ) {
        rt::dcheck!(parent_entry == self.get_entry(TaggedObject::from_tagged_impl(parent_obj.base)));
        // DCHECK(!MapWord::IsPacked(child_obj.ptr()));
        if !self.is_essential_object(child_obj) {
            return;
        }
        let child_entry = self.get_entry(child_obj);
        rt::dcheck!(!child_entry.is_null());
        if self.is_essential_hidden_reference(TaggedObject::from_tagged_impl(parent_obj.base), field_offset) {
            parent_entry.set_indexed_reference(
                HeapGraphEdgeType::Hidden,
                index,
                child_entry,
                self.generator,
                ReferenceVerification::Verify,
            );
        }
    }

    pub unsafe fn set_weak_reference_str(
        &self,
        parent_entry: Ptr<HeapEntry>,
        reference_name: Ptr<i8>,
        child_obj: TaggedObject,
        field_offset: i32,
        verification: ReferenceVerification,
    ) {
        if !self.is_essential_object(child_obj) {
            return;
        }
        let child_entry = self.get_entry(child_obj);
        rt::dcheck!(!child_entry.is_null());
        parent_entry.set_named_reference(
            HeapGraphEdgeType::Weak,
            reference_name,
            child_entry,
            self.generator,
            verification,
        );
        self.mark_visited_field(field_offset);
    }

    pub unsafe fn set_weak_reference(
        &self,
        parent_entry: Ptr<HeapEntry>,
        index: i32,
        child_obj: TaggedObject,
        field_offset: optional_2<i32>,
    ) {
        if !self.is_essential_object(child_obj) {
            return;
        }
        let child_entry = self.get_entry(child_obj);
        rt::dcheck!(!child_entry.is_null());
        parent_entry.set_named_reference(
            HeapGraphEdgeType::Weak,
            self.names.get_formatted(c"%d".p(), rt::va!(index)),
            child_entry,
            self.generator,
            ReferenceVerification::Verify,
        );
        if field_offset.has_value() {
            self.mark_visited_field(*field_offset.deref_mut());
        }
    }

    pub unsafe fn set_data_or_accessor_property_reference(
        &self,
        kind: PropertyKind,
        parent_entry: Ptr<HeapEntry>,
        reference_name: Tagged<Name>,
        child_obj: TaggedObject,
        name_format_string: Ptr<i8>,
        field_offset: i32,
    ) {
        if matches!(kind, PropertyKind::Accessor) {
            self.extract_accessor_pair_property(parent_entry, reference_name, child_obj, field_offset);
        } else {
            self.set_property_reference(parent_entry, reference_name, child_obj, name_format_string, field_offset);
        }
    }

    pub unsafe fn set_property_reference(
        &self,
        parent_entry: Ptr<HeapEntry>,
        reference_name: Tagged<Name>,
        child_obj: TaggedObject,
        name_format_string: Ptr<i8>,
        field_offset: i32,
    ) {
        let child_entry = self.get_entry(child_obj);
        if child_entry.is_null() {
            return;
        }
        let type_: HeapGraphEdgeType = if is_symbol_heap_object(reference_name.base)
            || cast::<String, Name, _, Tagged<String>>(reference_name).length() > 0
        {
            HeapGraphEdgeType::Property
        } else {
            HeapGraphEdgeType::Internal
        };
        let name: Ptr<i8> = if !name_format_string.is_null() && is_string_heap_object(reference_name.base) {
            self.names.get_formatted(
                name_format_string,
                rt::va!(
                    rt::scoped(cast::<String, Name, _, Tagged<String>>(reference_name).to_c_string(Ptr::null()))
                        .0
                        .get()
                ),
            )
        } else {
            self.names.get_name(reference_name)
        };
        parent_entry.set_named_reference(type_, name, child_entry, self.generator, ReferenceVerification::Verify);
        self.mark_visited_field(field_offset);
    }

    pub unsafe fn set_root_gc_roots_reference(&self) {
        self.snapshot.root().set_indexed_auto_index_reference(
            HeapGraphEdgeType::Element,
            self.snapshot.gc_roots(),
            self.generator,
            ReferenceVerification::Verify,
        );
    }

    pub unsafe fn set_gc_roots_reference(&self, root: Root) {
        self.snapshot.gc_roots().set_indexed_auto_index_reference(
            HeapGraphEdgeType::Element,
            self.snapshot.gc_subroot(root),
            self.generator,
            ReferenceVerification::Verify,
        );
    }

    pub unsafe fn set_gc_subroot_reference(
        &self,
        root: Root,
        description: Ptr<i8>,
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
        let child_entry = self.get_entry(child_obj);
        if child_entry.is_null() {
            return;
        }
        let child_heap_obj = cast::<HeapObject, Object, _, TaggedHeapObject>(child_obj);
        let name = self.get_strong_gc_subroot_name(child_heap_obj);
        let edge_type: HeapGraphEdgeType = if is_weak { HeapGraphEdgeType::Weak } else { HeapGraphEdgeType::Internal };
        if !name.is_null() {
            self.snapshot.gc_subroot(root).set_named_reference(
                edge_type,
                name,
                child_entry,
                self.generator,
                ReferenceVerification::Verify,
            );
        } else {
            self.snapshot.gc_subroot(root).set_named_auto_index_reference(
                edge_type,
                description,
                child_entry,
                self.names,
                self.generator,
                ReferenceVerification::Verify,
            );
        }
    }

    pub unsafe fn get_strong_gc_subroot_name(&self, object: TaggedHeapObject) -> Ptr<i8> {
        if self.strong_gc_subroot_names.empty() {
            let isolate = Isolate::from_heap(self.heap);
            let mut root_index = RootIndex::FIRST_STRONG_OR_READ_ONLY_ROOT;
            while root_index as u16 <= RootIndex::LAST_STRONG_OR_READ_ONLY_ROOT as u16 {
                let mut name = RootsTable::name(root_index);
                let root = isolate.root(root_index);
                check!(!is_smi_object(root), c"!IsSmi(root)");
                self.strong_gc_subroot_names.emplace::<TaggedHeapObject, Ptr<Ptr<i8>>, Ptr<i8>>(
                    Ptr::to(&mut cast::<HeapObject, Object, _, TaggedHeapObject>(root)),
                    name.p(),
                );
                inc(root_index.p());
            }
            check!(!self.strong_gc_subroot_names.empty(), c"!strong_gc_subroot_names_.empty()");
        }
        let it = self.strong_gc_subroot_names.find_mut_2(object.p());
        if !crate::lib::unordered_map::eq(it, self.strong_gc_subroot_names.end_mut()) { it.second } else { Ptr::null() }
    }

    pub unsafe fn tag_object(
        &self,
        obj: TaggedObject,
        tag: Ptr<i8>,
        type_: optional_2<HeapEntryType>,
        overwrite_existing_name: bool,
    ) {
        if self.is_essential_object(obj) {
            let entry = self.get_entry(obj);
            if overwrite_existing_name || *entry.name().add(0) == 0 {
                entry.set_name(tag);
            }
            if type_.has_value() {
                entry.set_type(*type_.deref_mut());
            }
        }
    }

    pub unsafe fn recursively_tag_constant_pool(
        &self,
        obj: TaggedObject,
        tag: Ptr<i8>,
        type_: HeapEntryType,
        mut recursion_limit: i32,
    ) {
        recursion_limit = recursion_limit.wrapping_sub(1);
        if is_fixed_array_exact(obj) {
            let arr = cast::<FixedArray, Object, _, Tagged<FixedArray>>(obj);
            self.tag_object(TaggedObject::from_tagged_impl(arr.base.base), tag, optional_2::from_value_2(type_), false);
            if recursion_limit <= 0 {
                return;
            }
            let arr_len = *Ptr::to(&mut arr.ulength()).value_move();
            for i in 0..arr_len {
                self.recursively_tag_constant_pool(arr.get(i), tag, type_, recursion_limit);
            }
        } else if is::<
            Object,
            _,
            CastTraitsImpl<TrustedFixedArray>,
            CastTraitsTrustedFixedArray,
            (),
            _,
            CastTraitsTrustedFixedArray,
            (),
            _,
            _,
            _,
            _,
        >(obj)
        {
            let arr = trusted_cast::<TrustedFixedArray, Object, _, Tagged<TrustedFixedArray>>(obj);
            self.tag_object(
                TaggedObject::from_tagged_impl(arr.base.base),
                tag,
                optional_2::from_value_2(type_),
                /* overwrite_existing_name= */ true,
            );
            if recursion_limit <= 0 {
                return;
            }
            let arr_len = *Ptr::to(&mut arr.ulength()).value_move();
            for i in 0..arr_len {
                self.recursively_tag_constant_pool(arr.get(i), tag, type_, recursion_limit);
            }
        } else if is_name_dictionary(obj) || is_number_dictionary(obj) {
            self.tag_object(obj, tag, optional_2::from_value_2(type_), false);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContextEnumerator {
    pub base: RootVisitor,
    pub isolate: Ptr<Isolate>,
    pub handler: function<*const __policy_storage, *mut Handle_2<NativeContext>>,
}

rt::derives!(NativeContextEnumerator, base: RootVisitor);

impl NativeContextEnumerator {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(NATIVE_CONTEXT_ENUMERATOR_VTABLE));
        self.handler.destroy();
        RootVisitor::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        handler: Ptr<function<*const __policy_storage, *mut Handle_2<NativeContext>>>,
    ) -> Self {
        let mut this = Self { base: RootVisitor::new(), isolate, handler: function::new_copy(handler) };
        this.vptr = Ptr::new(rt::table!(NATIVE_CONTEXT_ENUMERATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        self.visit_root_pointers_impl_full_object_slot(root, description, start, end);
    }

    #[inline]
    pub unsafe fn visit_compressed_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        self.visit_root_pointers_impl_off_heap_object_slot(root, description, start, end);
    }

    #[inline]
    pub unsafe fn visit_root_pointers_impl_full_object_slot(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.lt(end.base) {
            'next: {
                // DCHECK(!MapWord::IsPacked(p.relaxed_load(isolate).ptr()));
                let o = p.load_with_cage_base(PtrComprCageBase::from_isolate(self.isolate));
                if !heap_object::is_native_context(o) {
                    break 'next;
                }
                self.handler.call_2(handle::<_, Handle_2<NativeContext>>(
                    cast::<NativeContext, Object, _, Tagged<NativeContext>>(o),
                    self.isolate,
                ));
            }
            p.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
    }

    #[inline]
    pub unsafe fn visit_root_pointers_impl_off_heap_object_slot(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        let mut p = start;
        while p.base.base.lt(end.base.base) {
            'next: {
                // DCHECK(!MapWord::IsPacked(p.relaxed_load(isolate).ptr()));
                let o = p.base.load_with_cage_base(PtrComprCageBase::from_isolate(self.isolate));
                if !heap_object::is_native_context(o) {
                    break 'next;
                }
                self.handler.call_2(handle::<_, Handle_2<NativeContext>>(
                    cast::<NativeContext, Object, _, Tagged<NativeContext>>(o),
                    self.isolate,
                ));
            }
            SlotBase::<OffHeapObjectSlot, u32, 4>::inc::<{ SLOT_DATA_SIZE_U32 }>(&p);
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
    unsafe fn destroy(this: *mut NativeContextEnumerator) { NativeContextEnumerator::destroy(&*this) }
}

pub static NATIVE_CONTEXT_ENUMERATOR_VTABLE: rt::Const<(rt::VTable<NativeContextEnumeratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: NativeContextEnumeratorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_root_pointers(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3), rt::same_bytes(p4))
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_root_pointer(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_compressed_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { Ptr::new(p0 as *mut RootVisitor).synchronize(SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        },
    },));

impl V8HeapExplorer {
    /// Modifies heap. Must not be run during heap traversal. Collects a temporary
    /// list of NativeContext objects and their tags. The list may be invalidated
    /// after running GC.
    pub unsafe fn collect_temporary_native_context_tags(&self, ret: Ptr<VectorContextPair>) {
        if self.native_context_name_resolver.is_null() {
            *ret.m() = VectorContextPair::new();
            return;
        }
        let isolate = self.heap.isolate();
        *ret.m() = VectorContextPair::new();
        let _native_context_tags = rt::guard(ret);
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            NativeContextEnumerator,
            enumerator = {
                rt::object!(
                    function<*const __policy_storage, *mut Handle_2<NativeContext>>,
                    t = function::<*const __policy_storage, *mut Handle_2<NativeContext>>::construct::<
                        CollectTemporaryNativeContextTagsClosure,
                    >(CollectTemporaryNativeContextTagsClosure {
                        this_: self.p(),
                        isolate,
                        native_context_tags: ret
                    })
                );
                NativeContextEnumerator::new(isolate, t)
            }
        );
        isolate.global_handles().iterate_all_roots(enumerator.p().cast());
        isolate.traced_handles().iterate(enumerator.p().cast());
        core::mem::forget(_native_context_tags);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectTemporaryNativeContextTagsClosure {
    pub this_: Ptr<V8HeapExplorer>,
    pub isolate: Ptr<Isolate>,
    pub native_context_tags: Ptr<VectorContextPair>,
}

#[cfg(not(feature = "libv8.so"))]
impl CollectTemporaryNativeContextTagsClosure {
    #[inline]
    pub unsafe fn call(&self, native_context: DirectHandle<NativeContext>) {
        let context = Utils::to_local_native_context(native_context);
        let mut tag = self.this_.native_context_name_resolver.get_name(context);
        self.native_context_tags.emplace_back_global::<Ptr<Ptr<i8>>>(
            Ptr::to(&mut rt::scoped(Global::with_isolate(self.isolate.cast(), context)).0),
            tag.p(),
        );
        self.native_context_tags.back_mut().first.set_weak();
    }
}

impl V8HeapExplorer {
    /// Converts the temporary list of NativeContext objects and their tags into
    /// a map that can be used throughout snapshot generation.
    pub unsafe fn make_native_context_tag_map(&self, native_context_tags: Ptr<VectorContextPair>) {
        let _scope = rt::scoped(HandleScope::new(self.heap.isolate()));
        for pair in rt::each(native_context_tags.begin_mut().__i, native_context_tags.end_mut().__i) {
            if !pair.first.is_empty() {
                // Temporary local.
                let native_context =
                    cast::<NativeContext, Object, _, Handle_2<NativeContext>>(Utils::open_persistent::<
                        v8_context::Context,
                    >(
                        pair.first.p().cast()
                    ));
                self.native_context_tag_map.emplace_heap_object(
                    Ptr::to(&mut cast::<HeapObject, NativeContext, _, TaggedHeapObject>(native_context.deref())),
                    Ptr::to(&mut NativeContextTagInfo { tag: pair.second, postfix: Ptr::new(rt::EMPTY.as_ptr()) }),
                );
                let cache = native_context.fast_template_instantiations_cache();
                let mut cache_len = *Ptr::to(&mut cache.ulength()).value_move();
                for i in 0..cache_len {
                    let element = cache.get(i);
                    if is_heap_object(element) && !is_any_hole(element) {
                        let mut heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(element);
                        self.native_context_tag_map.emplace_heap_object_ref(
                            heap_object.p(),
                            Ptr::to(&mut NativeContextTagInfo { tag: pair.second, postfix: c"internal cache".p() }),
                        );
                        self.native_context_tag_map.emplace_js_prototype(
                            Ptr::to(&mut heap_object.map().prototype()),
                            Ptr::to(&mut NativeContextTagInfo { tag: pair.second, postfix: c"prototype".p() }),
                        );
                    }
                }
                cache.assign::<EphemeronHashTable, _>(native_context.slow_template_instantiations_cache());
                cache_len = *Ptr::to(&mut cache.ulength()).value_move();
                for i in 0..cache_len {
                    let element = cache.get(i);
                    if is_heap_object(element) && !is_any_hole(element) {
                        let mut heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(element);
                        self.native_context_tag_map.emplace_heap_object_ref(
                            heap_object.p(),
                            Ptr::to(&mut NativeContextTagInfo { tag: pair.second, postfix: c"internal cache".p() }),
                        );
                        self.native_context_tag_map.emplace_js_prototype(
                            Ptr::to(&mut heap_object.map().prototype()),
                            Ptr::to(&mut NativeContextTagInfo { tag: pair.second, postfix: c"prototype".p() }),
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

rt::derives!(EmbedderGraphImpl, base: EmbedderGraph);

impl EmbedderGraphImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: EmbedderGraph::new(),
            nodes: VectorEmbedderGraphNode::new(),
            edges: vector::new(),
            native_size: 0,
        };
        this.vptr = Ptr::new(rt::table!(EMBEDDER_GRAPH_IMPL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(EMBEDDER_GRAPH_IMPL_VTABLE));
        self.edges.destroy();
        self.nodes.destroy_2();
        EmbedderGraph::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphImplEdge {
    pub from: Ptr<EmbedderGraphNode>,
    pub to: Ptr<EmbedderGraphNode>,
    pub name: Ptr<i8>,
    pub is_weak: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8NodeImpl {
    pub base: EmbedderGraphNode,
    pub object: TaggedObject,
}

rt::derives!(V8NodeImpl, base: EmbedderGraphNode);

impl V8NodeImpl {
    #[inline]
    pub unsafe fn new(object: TaggedObject) -> Self {
        let mut this = Self { base: EmbedderGraphNode::new(), object };
        this.vptr = Ptr::new(rt::table!(V8_NODE_IMPL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_object(&self) -> TaggedObject { self.object }

    /// Node overrides.
    #[inline]
    pub unsafe fn is_embedder_node(&self) -> bool { false }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<i8> {
        // The name should be retrieved via get_object().
        unreachable!()
    }

    #[inline]
    pub unsafe fn size_in_bytes(&self) -> usize {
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
    pub unsafe fn destroy(&self) { EmbedderGraphNode::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
pub static V8_NODE_IMPL_VTABLE: rt::Const<(rt::VTable<V8NodeImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: V8NodeImplVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        name: |p0| unsafe { (*p0).name().raw() as *const i8 },
        size_in_bytes: |p0| unsafe { (*p0).size_in_bytes() },
        wrapper_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut EmbedderGraphNode).wrapper_node();
            p_.raw()
        },
        is_root_node: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).is_root_node() },
        is_embedder_node: |p0| unsafe { (*p0).is_embedder_node() },
        name_prefix: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).name_prefix().raw() as *const i8 },
        get_native_object: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).get_native_object().raw() },
        get_detachedness: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).get_detachedness() as u8 },
        get_address: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).get_address().raw() as *const rt::c_void },
    },
},));

impl EmbedderGraphImpl {
    #[inline]
    pub unsafe fn v8_node(&self, value: Ptr<Local<Value>>) -> Ptr<EmbedderGraphNode> {
        let data = Local::<Data>::from_local_value(*value);
        self.v8_node_data(data.p())
    }

    #[inline]
    pub unsafe fn v8_node_data(&self, data: Ptr<Local<Data>>) -> Ptr<EmbedderGraphNode> {
        let object = Utils::open_direct_handle_data((*data).deref());
        // DCHECK(!object.is_null());
        self.add_node(unique_ptr::with_ptr(
            rt::new_at(
                rt::operator_new(size_of::<V8NodeImpl>()).cast::<V8NodeImpl>(),
                V8NodeImpl::new(object.deref_object()),
            )
            .cast(),
        ))
    }

    #[inline]
    pub unsafe fn add_node(
        &self,
        mut node: unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>,
    ) -> Ptr<EmbedderGraphNode> {
        let _node = rt::guard(node.p());
        let result = node.get();
        self.nodes.push_back(node.p());
        result
    }

    #[inline]
    pub unsafe fn add_edge(&self, from: Ptr<EmbedderGraphNode>, to: Ptr<EmbedderGraphNode>, name: Ptr<i8>) {
        self.edges.push_back(Ptr::to(&mut EmbedderGraphImplEdge { from, to, name, is_weak: false }));
    }

    #[inline]
    pub unsafe fn add_weak_edge(&self, from: Ptr<EmbedderGraphNode>, to: Ptr<EmbedderGraphNode>, name: Ptr<i8>) {
        self.edges.push_back(Ptr::to(&mut EmbedderGraphImplEdge { from, to, name, is_weak: true }));
    }

    #[inline]
    pub unsafe fn add_native_size(&self, size: usize) { self.m().native_size = self.native_size.wrapping_add(size); }

    #[inline]
    pub unsafe fn native_size(&self) -> usize { self.native_size }

    #[inline]
    pub unsafe fn nodes(&self) -> Ptr<VectorEmbedderGraphNode> { self.nodes.p() }

    #[inline]
    pub unsafe fn edges(&self) -> Ptr<vector<EmbedderGraphImplEdge, allocator<EmbedderGraphImplEdge>>> {
        self.edges.p()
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
    unsafe fn destroy(this: *mut EmbedderGraphImpl) { EmbedderGraphImpl::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static EMBEDDER_GRAPH_IMPL_VTABLE: rt::Const<(rt::VTable<EmbedderGraphImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EmbedderGraphImplVtable {
            v8_node: |p0, p1| unsafe {
                let p_ = (*p0).v8_node(Ptr::new(p1));
                p_.raw()
            },
            v8_node_2: |p0, p1| unsafe {
                let p_ = (*p0).v8_node_data(Ptr::new(p1));
                p_.raw()
            },
            add_node: |p0, p1| unsafe {
                let p_ = (*p0).add_node(rt::same_bytes(p1));
                p_.raw()
            },
            add_edge: |p0, p1, p2, p3| unsafe { (*p0).add_edge(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)) },
            add_weak_edge: |p0, p1, p2, p3| unsafe { (*p0).add_weak_edge(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)) },
            add_native_size: |p0, p1| unsafe { (*p0).add_native_size(p1) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphEntriesAllocator {
    pub base: HeapEntriesAllocator,
    pub snapshot: Ptr<HeapSnapshot>,
    pub names: Ptr<StringsStorage>,
    pub heap_object_map: Ptr<HeapObjectsMap>,
}

rt::derives!(EmbedderGraphEntriesAllocator, base: HeapEntriesAllocator);

impl EmbedderGraphEntriesAllocator {
    #[inline]
    pub unsafe fn destroy(&self) { HeapEntriesAllocator::destroy(self); }

    #[inline]
    pub unsafe fn new(snapshot: Ptr<HeapSnapshot>) -> Self {
        let mut this =
            Self { base: HeapEntriesAllocator::new(), snapshot, names: Ptr::null(), heap_object_map: Ptr::null() };
        this.vptr = Ptr::new(rt::table!(EMBEDDER_GRAPH_ENTRIES_ALLOCATOR_VTABLE));
        this.names = this.snapshot.profiler().names();
        this.heap_object_map = this.snapshot.profiler().heap_object_map();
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
        type_info: ptr::null(),
        slots: EmbedderGraphEntriesAllocatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            allocate_entry: |p0, p1| unsafe {
                let p_ = (*p0).allocate_entry(Ptr::new(p1));
                p_.raw()
            },
            allocate_entry_2: |p0, p1| unsafe {
                let p_ = (*p0).allocate_entry_smi(rt::same_bytes(p1));
                p_.raw()
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn embedder_graph_node_name(names: Ptr<StringsStorage>, node: Ptr<EmbedderGraphNode>) -> Ptr<i8> {
    let prefix = node.dyn_name_prefix();
    if !prefix.is_null() {
        names.get_formatted(c"%s %s".p(), rt::va!(prefix, node.name()))
    } else {
        names.get_copy(node.name())
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn embedder_graph_node_type(node: Ptr<EmbedderGraphNode>) -> HeapEntryType {
    if node.dyn_is_root_node() { HeapEntryType::Synthetic } else { HeapEntryType::Native }
}

impl HeapSnapshotGenerator {
    /// Merges the names of an embedder node and its wrapper node.
    /// If the wrapper node name contains a tag suffix (part after '/') then the
    /// result is the embedder node name concatenated with the tag suffix.
    /// Otherwise, the result is the embedder node name.
    pub unsafe fn merge_names(names: Ptr<StringsStorage>, embedder_name: Ptr<i8>, wrapper_name: Ptr<i8>) -> Ptr<i8> {
        let suffix = strchr_str(wrapper_name, b'/' as i32);
        if !suffix.is_null() {
            names.get_formatted(c"%s %s".p(), rt::va!(embedder_name, suffix))
        } else {
            embedder_name
        }
    }

    pub unsafe fn create_ephemeron_edges(
        &self,
        table_entry: Ptr<HeapEntry>,
        key_entry: Ptr<HeapEntry>,
        value_entry: Ptr<HeapEntry>,
    ) {
        let edge_name = self.names.get_formatted(
            c"part of key (%s @%u) -> value (%s @%u) pair in WeakMap (table @%u)".p(),
            rt::va!(key_entry.name(), key_entry.id(), value_entry.name(), value_entry.id(), table_entry.id()),
        );
        key_entry.set_named_auto_index_reference(
            HeapGraphEdgeType::Internal,
            edge_name,
            value_entry,
            self.names,
            self.p(),
            ReferenceVerification::Ephemeron,
        );
        table_entry.set_named_auto_index_reference(
            HeapGraphEdgeType::Internal,
            edge_name,
            value_entry,
            self.names,
            self.p(),
            ReferenceVerification::Ephemeron,
        );
    }
}

impl EmbedderGraphEntriesAllocator {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn allocate_entry(&self, ptr: Ptr<rt::c_void>) -> Ptr<HeapEntry> {
        let node = ptr.cast::<EmbedderGraphNode>();
        rt::dcheck!(node.dyn_is_embedder_node());
        let size = node.size_in_bytes();
        let mut lookup_address = node.dyn_get_native_object().raw() as usize;
        let mut accessed = MarkEntryAccessed::Yes;
        let mut is_native_object = IsNativeObject::No;
        if lookup_address == 0 {
            // If there is not a native object associated with this embedder object,
            // then request the address of the embedder object.
            lookup_address = node.get_address().raw() as usize;
            is_native_object = IsNativeObject::Yes;
        }
        if lookup_address == 0 {
            // If the Node implementation did not provide either a native address or an
            // embedder address, then use the address of the Node itself for the lookup.
            // In this case, we'll set the "accessed" flag on the newly created
            // HeapEntry to false, to indicate that this entry should not persist for
            // future snapshots.
            lookup_address = node.raw() as usize;
            accessed = MarkEntryAccessed::No;
        }
        let id = self.heap_object_map.find_or_add_entry(lookup_address, 0, accessed, is_native_object);
        let mut name = embedder_graph_node_name(self.names, node);
        if strcmp(name.raw(), c"Window".as_ptr()) == 0 {
            // The name "Window" is confusing in the heap snapshot, as many JS objects
            // also have this name. To clearly mark the oilpan object, we append "
            // (cppgc)" to the name.
            // Note that the string "Window" that arrives here originates from generated
            // bindings code, so even though it is not nice to change the name here,
            // changing the name somewhere else is more complex.
            name = c"Window (cppgc)".p();
        }
        let heap_entry = self.snapshot.add_entry(embedder_graph_node_type(node), name, id, size as i32 as usize, 0);
        heap_entry.set_detachedness(node.get_detachedness());
        heap_entry
    }

    // DCHECK(false);
    pub unsafe fn allocate_entry_smi(&self, smi: TaggedSmi) -> Ptr<HeapEntry> { Ptr::null() }
}

impl NativeObjectsExplorer {
    pub unsafe fn construct(&self, snapshot: Ptr<HeapSnapshot>, progress: Ptr<SnapshottingProgressReportingInterface>) {
        self.m().isolate = Isolate::from_heap(snapshot.profiler().heap_object_map().heap());
        self.m().snapshot = snapshot;
        self.m().names = self.snapshot.profiler().names();
        self.m().heap_object_map = self.snapshot.profiler().heap_object_map();
        self.m().embedder_graph_entries_allocator =
            unique_ptr::<HeapEntriesAllocator, default_delete<HeapEntriesAllocator>>::with_ptr(
                rt::new_at(
                    rt::operator_new(size_of::<EmbedderGraphEntriesAllocator>())
                        .cast::<EmbedderGraphEntriesAllocator>(),
                    EmbedderGraphEntriesAllocator::new(snapshot),
                )
                .cast(),
            );
        self.m().generator = Ptr::null();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn merge_node_into_entry(
        &self,
        entry: Ptr<HeapEntry>,
        original_node: Ptr<EmbedderGraphNode>,
        wrapper_node: Ptr<EmbedderGraphNode>,
    ) {
        // The wrapper node may be an embedder node (for testing purposes) or a V8
        // node (production code).
        if !wrapper_node.dyn_is_embedder_node() {
            // For V8 nodes only we can add a lookup.
            let v8_node = wrapper_node.cast::<V8NodeImpl>();
            let object = v8_node.get_object();
            rt::dcheck!(!is_smi_object(object));
            if !original_node.dyn_get_native_object().is_null() {
                let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
                self.heap_object_map
                    .add_merged_native_entry(original_node.dyn_get_native_object(), heap_object.address());
                rt::dcheck!(
                    entry.id() == self.heap_object_map.find_merged_native_entry(original_node.dyn_get_native_object())
                );
            }
        }
        entry.set_detachedness(original_node.get_detachedness());
        entry.set_name(HeapSnapshotGenerator::merge_names(
            self.names,
            embedder_graph_node_name(self.names, original_node),
            entry.name(),
        ));
        entry.set_type(embedder_graph_node_type(original_node));
        rt::dcheck!(entry.self_size().wrapping_add(original_node.size_in_bytes()) >= entry.self_size());
        entry.add_self_size(original_node.size_in_bytes());
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns an entry for a given node, where node may be a V8 node or an
    /// embedder node. Returns the coresponding wrapper node if present.
    pub unsafe fn entry_for_embedder_graph_node(&self, mut node: Ptr<EmbedderGraphNode>) -> Ptr<HeapEntry> {
        // Return the entry for the wrapper node if present.
        if !node.dyn_wrapper_node().is_null() {
            node = node.dyn_wrapper_node();
        }
        // Node is EmbedderNode.
        if node.dyn_is_embedder_node() {
            return self.generator.find_or_add_entry(node.cast(), self.embedder_graph_entries_allocator.get());
        }
        // Node is V8NodeImpl.
        let object = node.cast::<V8NodeImpl>().get_object();
        if is_smi_object(object) {
            return Ptr::null();
        }
        let entry = self
            .generator
            .find_entry(Ptr::new(cast::<Object, Object, _, TaggedObject>(object).ptr() as *mut rt::c_void));
        entry
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn iterate_and_extract_references(&self, generator: Ptr<HeapSnapshotGenerator>) -> bool {
        self.m().generator = generator;
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        // Native objects can be replaced while their JS wrapper survives.
        // Rebuild these associations each snapshot instead of retaining
        // stale native addresses for live wrapper entries.
        self.heap_object_map.clear_merged_native_entries();
        {
            let a = CppHeap::from(self.isolate.heap_mut().cpp_heap());
            let generator_2 = self.generator;
            rt::object!(FlatHashSetJSObject, t = self.generator.take_cpp_heap_wrappers());
            CppGraphBuilder::run(a, generator_2, t);
        }
        if V8_FLAGS.heap_profiler_use_embedder_graph.to_value()
            && self.snapshot.profiler().has_build_embedder_graph_callback()
        {
            rt::scoped!(EmbedderGraphImpl, graph = EmbedderGraphImpl::new());
            self.snapshot.profiler().build_embedder_graph(self.isolate, graph.p().cast());
            let range = graph.nodes();
            for node in rt::each(range.begin().__i, range.end().__i) {
                // Only add embedder nodes as V8 nodes have been added already by the
                // V8HeapExplorer.
                if !node.dyn_is_embedder_node() {
                    continue;
                }
                let entry = self.entry_for_embedder_graph_node(node.get());
                if !entry.is_null() {
                    if node.dyn_is_root_node() {
                        self.snapshot.gc_roots().set_indexed_auto_index_reference(
                            HeapGraphEdgeType::Element,
                            entry,
                            self.generator,
                            ReferenceVerification::OffHeapPointer,
                        );
                    }
                    if !node.dyn_wrapper_node().is_null() {
                        self.merge_node_into_entry(entry, node.get(), node.dyn_wrapper_node());
                    }
                }
            }
            // Fill edges of the graph.
            let range_2 = graph.edges();
            for edge in rt::each(range_2.begin().__i, range_2.end().__i) {
                // |from| and |to| can be nullptr if the corresponding node is a V8 node
                // pointing to a Smi.
                let from = self.entry_for_embedder_graph_node(edge.from);
                if from.is_null() {
                    continue;
                }
                let to = self.entry_for_embedder_graph_node(edge.to);
                if to.is_null() {
                    continue;
                }
                if edge.is_weak {
                    if edge.name.is_null() {
                        // Unlike Element the edge type Weak requires a name, so we use
                        // set_named_auto_index_reference here to create a name for the index.
                        from.set_named_auto_index_reference(
                            HeapGraphEdgeType::Weak,
                            Ptr::null(),
                            to,
                            self.names,
                            self.generator,
                            ReferenceVerification::OffHeapPointer,
                        );
                    } else {
                        from.set_named_reference(
                            HeapGraphEdgeType::Weak,
                            self.names.get_copy(edge.name),
                            to,
                            self.generator,
                            ReferenceVerification::OffHeapPointer,
                        );
                    }
                } else if edge.name.is_null() {
                    from.set_indexed_auto_index_reference(
                        HeapGraphEdgeType::Element,
                        to,
                        self.generator,
                        ReferenceVerification::OffHeapPointer,
                    );
                } else {
                    from.set_named_reference(
                        HeapGraphEdgeType::Internal,
                        self.names.get_copy(edge.name),
                        to,
                        self.generator,
                        ReferenceVerification::OffHeapPointer,
                    );
                }
            }
            self.snapshot.set_extra_native_bytes(graph.native_size());
        }
        self.m().generator = Ptr::null();
        true
    }
}

impl HeapSnapshotGenerator {
    pub unsafe fn construct(
        &self,
        snapshot: Ptr<HeapSnapshot>,
        control: Ptr<ActivityControl>,
        resolver: Ptr<HeapProfilerContextNameResolver>,
        heap: Ptr<Heap>,
        stack_state: EmbedderStackState,
    ) {
        *self.p().cast::<SnapshottingProgressReportingInterface>().m() = SnapshottingProgressReportingInterface::new();
        self.m().vptr = Ptr::new(rt::table!(HEAP_SNAPSHOT_GENERATOR_VTABLE));
        self.m().snapshot = snapshot;
        self.m().heap_object_map = snapshot.profiler().heap_object_map();
        self.m().names = snapshot.profiler().names();
        self.m().control = control;
        self.v8_heap_explorer.construct(self.snapshot, self.p().cast(), resolver);
        self.dom_explorer.construct(self.snapshot, self.p().cast());
        self.entries_map.construct(DEFAULT_HASH_MAP_CAPACITY, rt::zeroed!(DefaultAllocationPolicy));
        self.m().smis_map = FlatHashMapHeapEntryI32::new();
        self.m().int_entries = FlatHashMapHeapEntryI32::new();
        self.m().bool_entries = [Ptr::null(), Ptr::null()];
        self.m().string_entries = FlatHashMapHeapEntryString::new();
        self.m().heap = heap;
        self.m().stack_state = stack_state;
        self.m().cpp_heap_wrappers = FlatHashSetJSObject::new();
    }

    pub unsafe fn find_or_create_int_entry(&self, value: i32) -> Ptr<HeapEntry> {
        let entry = raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<i32, Ptr<HeapEntry>>>>::index_flat_hash_map_policy::<
            i32,
            Ptr<HeapEntry>,
            i32,
            RawHashSetIteratorI32FlatHashMapPolicyHeapEntry,
        >(&self.int_entries, value.p());
        if (*entry).is_null() {
            let value_entry = self.snapshot.add_entry(
                HeapEntryType::String,
                self.names.get_formatted(c"%d".p(), rt::va!(value)),
                self.heap_object_map.get_next_id(),
                0,
                0,
            );
            *entry.m() = self.snapshot.add_entry(
                HeapEntryType::HeapNumber,
                c"int".p(),
                self.heap_object_map.get_next_id(),
                0,
                0,
            );
            (*entry).set_named_reference(
                HeapGraphEdgeType::Internal,
                c"value".p(),
                value_entry,
                self.p(),
                ReferenceVerification::Verify,
            );
        }
        *entry
    }

    pub unsafe fn find_or_create_bool_entry(&self, value: bool) -> Ptr<HeapEntry> {
        let entry = self.bool_entries.p().cast::<Ptr<HeapEntry>>().offset(if value { 1i32 } else { 0i32 } as isize);
        if (*entry).is_null() {
            let value_entry = self.snapshot.add_entry(
                HeapEntryType::String,
                if value { c"true".p() } else { c"false".p() },
                self.heap_object_map.get_next_id(),
                0,
                0,
            );
            *entry.m() = self.snapshot.add_entry(
                HeapEntryType::HeapNumber,
                c"bool".p(),
                self.heap_object_map.get_next_id(),
                0,
                0,
            );
            (*entry).set_named_reference(
                HeapGraphEdgeType::Internal,
                c"value".p(),
                value_entry,
                self.p(),
                ReferenceVerification::Verify,
            );
        }
        *entry
    }

    pub unsafe fn find_or_create_string_entry(&self, string: Ptr<i8>) -> Ptr<HeapEntry> {
        let entry =
            raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<string, Ptr<HeapEntry>>>>::index_flat_hash_map_policy::<
                Ptr<i8>,
                Ptr<HeapEntry>,
                string,
                RawHashSetIteratorStringFlatHashMapPolicyHeapEntry,
            >(&self.string_entries, string.p());
        if (*entry).is_null() {
            *entry.m() = self.snapshot.add_entry(
                HeapEntryType::String,
                self.names.get_copy(string),
                self.heap_object_map.get_next_id(),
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
    pub isolate: Ptr<Isolate>,
    pub prev: Tagged<Context>,
}

impl NullContextForSnapshotScope {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let this = Self { isolate, prev: isolate.context() };
        this.isolate.set_context(Tagged::new());
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.isolate.set_context(self.prev); }
}

impl rt::Destroy for NullContextForSnapshotScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NullContextForSnapshotScope) { NullContextForSnapshotScope::destroy(&*this) }
}

impl HeapSnapshotGenerator {
    pub unsafe fn generate_snapshot(&self) -> bool {
        let timer = ElapsedTimer::new();
        timer.start();
        let isolate = self.heap.isolate();
        rt::object!(
            scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                isolate,
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        rt::object!(
            VectorContextPair,
            temporary_native_context_tags = self.v8_heap_explorer.collect_temporary_native_context_tags()
        );
        rt::object!(
            stack_scope = EmbedderStackStateScope::construct(
                self.heap,
                EmbedderStackStateOrigin::ImplicitThroughTask,
                self.stack_state
            )
        );
        self.heap.collect_all_available_garbage(GarbageCollectionReason::HeapProfiler);
        self.heap.complete_sweeping_full(CompleteSweepingReason::HeapSnapshot);
        // No allocation that could trigger GC from here onwards. We cannot use a
        // DisallowGarbageCollection scope as the HeapObjectIterator used during
        // snapshot creation enters a safepoint as well. However, in practice we
        // already enter a safepoint above so that should never trigger a GC.
        let _null_context_scope = rt::scoped(NullContextForSnapshotScope::new(isolate));
        self.v8_heap_explorer.make_native_context_tag_map(temporary_native_context_tags);
        self.init_progress_counter();
        self.snapshot.add_synthetic_root_entries();
        self.v8_heap_explorer.populate_line_ends();
        self.v8_heap_explorer.record_script_sources();
        if !self.fill_references() {
            return false;
        }
        self.snapshot.fill_children();
        self.snapshot.remember_last_js_object_id();
        self.m().progress_counter = self.progress_total;
        if V8_FLAGS.profile_heap_snapshot.to_value() {
            OS::print_error(c"[Heap snapshot took %0.3f ms]\n".p(), rt::va!(timer.elapsed().in_milliseconds_f()));
        }
        timer.stop();
        if !self.progress_report(true) {
            return false;
        }
        true
    }

    pub unsafe fn generate_snapshot_after_gc(&self) -> bool {
        // Same as above, but no allocations, no GC run, and no progress report.
        rt::object!(
            scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                self.heap.isolate(),
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        // There is short gap between leaving the GC's safepoint and entering the
        // snapshot's safepoint above. It is necessary to not only complete sweeping,
        // but also ensure that linear allocation areas are iterable.
        self.heap.make_heap_iterable(CompleteSweepingReason::HeapSnapshot);
        rt::object!(
            VectorContextPair,
            temporary_native_context_tags = self.v8_heap_explorer.collect_temporary_native_context_tags()
        );
        let _null_context_scope = rt::scoped(NullContextForSnapshotScope::new(self.heap.isolate()));
        self.v8_heap_explorer.make_native_context_tag_map(temporary_native_context_tags);
        self.snapshot.add_synthetic_root_entries();
        self.v8_heap_explorer.populate_line_ends();
        self.v8_heap_explorer.record_script_sources();
        if !self.fill_references() {
            return false;
        }
        self.snapshot.fill_children();
        self.snapshot.remember_last_js_object_id();
        true
    }

    pub unsafe fn progress_step(&self) {
        // Only increment the progress_counter until
        // equal to progress_total -1 == progress_counter.
        // This ensures that intermediate progress_report calls will never signal
        // that the work is finished (i.e. progress_counter == progress_total).
        // Only the forced progress_report() at the end of generate_snapshot() should,
        // after setting progress_counter = progress_total, signal that the
        // work is finished because signalling finished twice
        // breaks the DevTools frontend.
        if !self.control.is_null() && self.progress_total > self.progress_counter.wrapping_add(1) {
            self.m().progress_counter = self.progress_counter.wrapping_add(1);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn progress_report(&self, force: bool) -> bool {
        let progress_report_granularity: i32 = 10000;
        if !self.control.is_null() && (force || self.progress_counter % progress_report_granularity as u32 == 0) {
            return matches!(
                self.control.report_progress_value(self.progress_counter, self.progress_total),
                ControlOption::Continue
            );
        }
        true
    }

    pub unsafe fn init_progress_counter(&self) {
        if self.control.is_null() {
            return;
        }
        self.m().progress_total = self.v8_heap_explorer.estimate_objects_count();
        self.m().progress_counter = 0;
    }

    pub unsafe fn fill_references(&self) -> bool {
        self.v8_heap_explorer.iterate_and_extract_references(self.p())
            && self.dom_explorer.iterate_and_extract_references(self.p())
    }
}

impl HeapSnapshotJSONSerializer {
    pub unsafe fn string_hash(string: Ptr<rt::c_void>) -> u32 {
        let s = string.cast::<i8>();
        let len = rt::strlen(s) as i32;
        StringHasher::hash_sequential_string_i8(s, len as u32, HashSeed::default(), Ptr::null())
    }

    pub unsafe fn to_node_index(&self, e: Ptr<HeapEntry>) -> i32 { self.to_node_index_i32(e.index()) }

    pub unsafe fn to_node_index_i32(&self, entry_index: i32) -> i32 {
        entry_index.wrapping_mul(if self.trace_function_count != 0 {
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
    pub unsafe fn serialize(&self, stream: Ptr<OutputStream>) {
        let timer = ElapsedTimer::new();
        timer.start();
        rt::dcheck!(self.writer.is_null());
        self.m().writer = rt::new_at(
            rt::operator_new(size_of::<OutputStreamWriter>()).cast::<OutputStreamWriter>(),
            OutputStreamWriter::new(stream),
        );
        self.m().trace_function_count = 0;
        let tracker = self.snapshot.profiler().allocation_tracker();
        if !tracker.is_null() {
            self.m().trace_function_count = tracker.function_info_list().size() as u32;
        }
        self.serialize_impl();
        if !self.writer.is_null() {
            self.writer.destroy();
            rt::operator_delete(self.writer.cast::<rt::c_void>());
        }
        self.m().writer = Ptr::null();
        if V8_FLAGS.profile_heap_snapshot.to_value() {
            OS::print_error(
                c"[Serialization of heap snapshot took %0.3f ms]\n".p(),
                rt::va!(timer.elapsed().in_milliseconds_f()),
            );
        }
        timer.stop();
    }

    pub unsafe fn serialize_impl(&self) {
        rt::dcheck!(0 == self.snapshot.root().index());
        self.writer.add_character(b'{' as i8);
        self.writer.add_string(c"\"snapshot\":{".p());
        self.serialize_snapshot();
        if self.writer.aborted() {
            return;
        }
        self.writer.add_string(c"},\n".p());
        self.writer.add_string(c"\"nodes\":[".p());
        self.serialize_nodes();
        if self.writer.aborted() {
            return;
        }
        self.writer.add_string(c"],\n".p());
        self.writer.add_string(c"\"edges\":[".p());
        self.serialize_edges();
        if self.writer.aborted() {
            return;
        }
        self.writer.add_string(c"],\n".p());
        self.writer.add_string(c"\"trace_function_infos\":[".p());
        self.serialize_trace_node_infos();
        if self.writer.aborted() {
            return;
        }
        self.writer.add_string(c"],\n".p());
        self.writer.add_string(c"\"trace_tree\":[".p());
        self.serialize_trace_tree();
        if self.writer.aborted() {
            return;
        }
        self.writer.add_string(c"],\n".p());
        self.writer.add_string(c"\"samples\":[".p());
        self.serialize_samples();
        if self.writer.aborted() {
            return;
        }
        self.writer.add_string(c"],\n".p());
        self.writer.add_string(c"\"locations\":[".p());
        self.serialize_locations();
        if self.writer.aborted() {
            return;
        }
        self.writer.add_string(c"],\n".p());
        self.writer.add_string(c"\"scopes\":[".p());
        self.serialize_scopes();
        if self.writer.aborted() {
            return;
        }
        self.writer.add_string(c"],\n".p());
        self.writer.add_string(c"\"scope_context_vars\":[".p());
        self.serialize_scope_context_vars();
        if self.writer.aborted() {
            return;
        }
        self.writer.add_string(c"],\n".p());
        self.writer.add_string(c"\"scope_uses\":[".p());
        self.serialize_scope_uses();
        if self.writer.aborted() {
            return;
        }
        self.writer.add_string(c"],\n".p());
        self.writer.add_string(c"\"strings\":[".p());
        self.serialize_strings();
        if self.writer.aborted() {
            return;
        }
        self.writer.add_character(b']' as i8);
        self.writer.add_character(b'}' as i8);
        self.writer.finalize();
    }

    pub unsafe fn get_string_id(&self, s: Ptr<i8>) -> i32 {
        let cache_entry = TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::lookup_or_insert(
            &self.strings,
            Ptr::to(&mut s.cast()),
            Self::string_hash(s.cast()),
        );
        if cache_entry.value.is_null() {
            let v = self.next_string_id;
            self.m().next_string_id = v.wrapping_add(1);
            cache_entry.m().value = Ptr::new(v as usize as *mut rt::c_void);
        }
        cache_entry.value.raw() as usize as i32
    }

    pub unsafe fn serialize_edge(&self, edge: Ptr<HeapGraphEdge>, first_edge: bool) {
        let edge_name_or_index: i32 = if matches!(edge.type_(), HeapGraphEdgeType::Element)
            || matches!(edge.type_(), HeapGraphEdgeType::Hidden)
        {
            edge.index()
        } else {
            self.get_string_id(edge.name())
        };
        if !first_edge {
            self.writer.add_character(b',' as i8);
        }
        self.writer.add_number(edge.type_() as i32);
        self.writer.add_character(b',' as i8);
        self.writer.add_number(edge_name_or_index);
        self.writer.add_character(b',' as i8);
        self.writer.add_number(self.to_node_index(edge.to()));
    }

    pub unsafe fn serialize_edges(&self) {
        let edges = self.snapshot.children();
        let mut i: usize = 0;
        while i < edges.size() {
            // DCHECK(i == 0 || edges[i - 1]->from()->index() <= edges[i]->from()->index());
            self.serialize_edge(*edges.index(i), i == 0);
            if self.writer.aborted() {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn serialize_node(&self, entry: Ptr<HeapEntry>) {
        if self.to_node_index(entry) != 0 {
            self.writer.add_character(b',' as i8);
        }
        self.writer.add_number(entry.type_() as i32);
        self.writer.add_character(b',' as i8);
        self.writer.add_number(self.get_string_id(entry.name()));
        self.writer.add_character(b',' as i8);
        self.writer.add_number(entry.id());
        self.writer.add_character(b',' as i8);
        self.writer.add_number(entry.self_size());
        self.writer.add_character(b',' as i8);
        self.writer.add_number(entry.children_count());
        self.writer.add_character(b',' as i8);
        if self.trace_function_count != 0 {
            self.writer.add_number(entry.trace_node_id());
            self.writer.add_character(b',' as i8);
        } else {
            check_eq_4!(0, entry.trace_node_id(), c"0 == entry->trace_node_id()");
        }
        self.writer.add_number(entry.detachedness());
    }

    pub unsafe fn serialize_nodes(&self) {
        let entries = self.snapshot.entries_mut();
        let begin = entries.begin::<12>();
        let end = entries.end::<12>();
        while !eq(begin, end) {
            let entry = begin.deref();
            self.serialize_node(entry);
            if self.writer.aborted() {
                return;
            }
            begin.inc::<12>();
        }
    }

    pub unsafe fn serialize_snapshot(&self) {
        self.writer.add_string(c"\"meta\":".p());
        // The object describing node serialization layout.
        // We use a set of macros to improve readability.

        // clang-format off

        self.writer.add_string(c"{\"node_fields\":[\"type\",\"name\",\"id\",\"self_size\",\"edge_count\",".p());
        if self.trace_function_count != 0 {
            self.writer.add_string(c"\"trace_node_id\",".p());
        }
        self.writer.add_string(c"\"detachedness\"],\"node_types\":[[\"hidden\",\"array\",\"string\",\"object\",\"code\",\"closure\",\"regexp\",\"number\",\"native\",\"synthetic\",\"concatenated string\",\"sliced string\",\"symbol\",\"bigint\",\"object shape\"],\"string\",".p());
        if self.trace_function_count != 0 {
            self.writer.add_string(c"\"number\",".p());
        }
        self.writer.add_string(c"\"number\",\"number\",\"number\",\"number\"],\"edge_fields\":[\"type\",\"name_or_index\",\"to_node\"],\"edge_types\":[[\"context\",\"element\",\"property\",\"internal\",\"hidden\",\"shortcut\",\"weak\"],\"string_or_number\",\"node\"],\"trace_function_info_fields\":[\"function_id\",\"name\",\"script_name\",\"script_id\",\"line\",\"column\"],\"trace_node_fields\":[\"id\",\"function_info_index\",\"count\",\"size\",\"children\"],\"sample_fields\":[\"timestamp_us\",\"last_assigned_id\"],\"location_fields\":[\"object_index\",\"script_id\",\"script_object_index\",\"line\",\"column\"],\"scope_fields\":[\"script_node_index\",\"scope_id\",\"depth\",\"scope_context_vars_count\",\"scope_uses_count\"],\"scope_context_var_fields\":[\"name\"],\"scope_use_fields\":[\"declaring_scope_id\",\"slot_index\"]}".p());
        // clang-format on

        self.writer.add_string(c",\"node_count\":".p());
        self.writer.add_number(self.snapshot.entries_mut().size());
        self.writer.add_string(c",\"edge_count\":".p());
        self.writer.add_number(self.snapshot.edges_mut().size());
        self.writer.add_string(c",\"trace_function_count\":".p());
        self.writer.add_number(self.trace_function_count);
        self.writer.add_string(c",\"extra_native_bytes\":".p());
        self.writer.add_number(self.snapshot.extra_native_bytes());
    }

    pub unsafe fn serialize_trace_tree(&self) {
        let tracker = self.snapshot.profiler().allocation_tracker();
        if tracker.is_null() {
            return;
        }
        let traces = tracker.trace_tree();
        self.serialize_trace_node(traces.root());
    }

    pub unsafe fn serialize_trace_node(&self, node: Ptr<AllocationTraceNode>) {
        self.writer.add_number(node.id());
        self.writer.add_character(b',' as i8);
        self.writer.add_number(node.function_info_index());
        self.writer.add_character(b',' as i8);
        self.writer.add_number(node.allocation_count());
        self.writer.add_character(b',' as i8);
        self.writer.add_number(node.allocation_size());
        self.writer.add_character(b',' as i8);
        self.writer.add_character(b'[' as i8);
        let mut i: i32 = 0;
        let range = node.children();
        for child in rt::values(range.begin().__i, range.end().__i) {
            let is = i > 0;
            i = i.wrapping_add(1);
            if is {
                self.writer.add_character(b',' as i8);
            }
            self.serialize_trace_node(child);
        }
        self.writer.add_character(b']' as i8);
    }

    pub unsafe fn serialize_trace_node_infos(&self) {
        let tracker = self.snapshot.profiler().allocation_tracker();
        if tracker.is_null() {
            return;
        }
        let mut i: i32 = 0;
        let range = tracker.function_info_list();
        for info in rt::values(range.begin().__i, range.end().__i) {
            let is = i > 0;
            i = i.wrapping_add(1);
            if is {
                self.writer.add_character(b',' as i8);
            }
            self.writer.add_number(info.function_id);
            self.writer.add_character(b',' as i8);
            self.writer.add_number(self.get_string_id(info.name));
            self.writer.add_character(b',' as i8);
            self.writer.add_number(self.get_string_id(info.script_name));
            self.writer.add_character(b',' as i8);
            self.writer.add_number(info.script_id);
            // 0-based positions are converted to 1-based during serialization.
            self.writer.add_character(b',' as i8);
            self.writer.add_number(info.line.wrapping_add(1));
            self.writer.add_character(b',' as i8);
            self.writer.add_number(info.column.wrapping_add(1));
        }
    }

    pub unsafe fn serialize_samples(&self) {
        let samples = self.snapshot.profiler().heap_object_map().samples();
        if samples.empty() {
            return;
        }
        let start_time = samples.index(0).timestamp;
        let mut i: i32 = 0;
        for sample in rt::each(samples.begin().__i, samples.end().__i) {
            let is = i > 0;
            i = i.wrapping_add(1);
            if is {
                self.writer.add_character(b',' as i8);
            }
            let time_delta = sample.timestamp.sub(start_time);
            self.writer.add_number(time_delta.in_microseconds());
            self.writer.add_character(b',' as i8);
            self.writer.add_number(sample.last_assigned_id());
        }
    }

    pub unsafe fn serialize_strings(&self) {
        rt::object!(mut sorted_strings = UniqueArray::<Ptr<u8>>::new_for_overwrite(TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::occupancy(&self.strings).wrapping_add(1) as usize));
        let mut entry = TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::start(&self.strings);
        while !entry.is_null() {
            let index = entry.value.raw() as usize as i32;
            *sorted_strings.index(index as usize).m() = entry.key.cast();
            entry =
                TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::next(&self.strings, entry);
        }
        self.writer.add_string(c"\"<dummy>\"".p());
        let mut i: usize = 1;
        while i < sorted_strings.size() {
            self.writer.add_character(b',' as i8);
            self.writer.add_json_escaped_string(*sorted_strings.index(i));
            if self.writer.aborted() {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn serialize_location(&self, location: Ptr<EntrySourceLocation>) {
        self.writer.add_number(self.to_node_index_i32(location.entry_index));
        self.writer.add_character(b',' as i8);
        self.writer.add_number(location.script_id);
        self.writer.add_character(b',' as i8);
        self.writer.add_number(self.to_node_index_i32(location.script_entry_index));
        self.writer.add_character(b',' as i8);
        self.writer.add_number(location.line);
        self.writer.add_character(b',' as i8);
        self.writer.add_number(location.col);
    }

    pub unsafe fn serialize_locations(&self) {
        let locations = self.snapshot.locations();
        let mut i: usize = 0;
        while i < locations.size() {
            if i > 0 {
                self.writer.add_character(b',' as i8);
            }
            self.serialize_location(locations.index(i));
            if self.writer.aborted() {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn serialize_scopes(&self) {
        let mut i: usize = 0;
        while i < self.snapshot.source_scopes().size() {
            if i > 0 {
                self.writer.add_character(b',' as i8);
            }
            let scope = self.snapshot.source_scopes().index(i);
            self.writer.add_number(self.to_node_index(scope.script_entry));
            self.writer.add_character(b',' as i8);
            self.writer.add_number(scope.scope_id);
            self.writer.add_character(b',' as i8);
            self.writer.add_number(scope.depth);
            self.writer.add_character(b',' as i8);
            self.writer.add_number(scope.scope_context_vars_count);
            self.writer.add_character(b',' as i8);
            self.writer.add_number(scope.scope_uses_count);
            if self.writer.aborted() {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn serialize_scope_context_vars(&self) {
        let mut i: usize = 0;
        while i < self.snapshot.source_scope_context_vars().size() {
            if i > 0 {
                self.writer.add_character(b',' as i8);
            }
            self.writer.add_number(self.get_string_id(*self.snapshot.source_scope_context_vars().index(i)));
            if self.writer.aborted() {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn serialize_scope_uses(&self) {
        let mut i: usize = 0;
        while i < self.snapshot.source_scope_uses().size() {
            if i > 0 {
                self.writer.add_character(b',' as i8);
            }
            let use_ = self.snapshot.source_scope_uses().index(i);
            self.writer.add_number(use_.declaring_scope_id);
            self.writer.add_character(b',' as i8);
            self.writer.add_number(use_.slot_index);
            if self.writer.aborted() {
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
