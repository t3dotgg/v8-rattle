// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/objects-inl.h, src/objects/objects.cc, src/objects/objects.h

use crate::instance_types;
use crate::copies::src::base::overflowing_math::negate_with_wraparound;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::imports::stdout;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_local_handle::New;
use crate::include::v8_maybe::{
    Maybe, NULL_MAYBE, just, just_move, nothing_6, nothing_bool, nothing_comparison_result, nothing_should_throw,
};
use crate::include::v8_object::SideEffectType;
use crate::include::v8_promise::{PromiseHookType, PromiseRejectEvent, PromiseState};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{UnwrapIterImplFalse, sort_with_comp};
use crate::lib::array::{ArrayObjectDirectHandle2, array};
use crate::lib::atomic::{MEMORY_ORDER_RELEASE, atomic_thread_fence};
use crate::lib::functional::__hash_impl;
use crate::lib::math::isnan_f64;
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::sstream::{basic_ostringstream, basic_stringstream};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorSharedFunctionInfoTaggedAllocator;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::opaque::{
    AllowAllocationTag, HeapObjectSizeTag, InSharedSpaceTag, JSDispatchHandleAliasTag, PerformHeapLimitCheckTag,
    SharedFlagTag,
};
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::atomic_utils::{AsAtomicImpl, AsAtomicImplCastHelperJSDispatchHandle};
use crate::src::base::bit_field::{BIT_FIELD_SIZE_20, BitFieldBool0U32, BitFieldI32_10_20};
use crate::src::base::bounds::is_in_range_3;
use crate::src::base::flags::{Flags, FlagsFooEnum};
use crate::src::base::logging::{
    check, check_5, check_eq, check_eq_4, check_gt_4, check_le_3, check_lt_2, cmp_eq_impl_13, dcheck, unreachable,
    v8_fatal,
};
use crate::src::base::macros::bit_cast;
use crate::src::base::numbers::double::double_to_uint64;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, Vector, vector_of_array_ref, vector_of_with_size};
use crate::src::builtins::accessors::Accessors;
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::builtins_promise::PromiseBuiltins;
use crate::src::common::assert_scope::{DisallowJavascriptExecution, PerThreadAssertScopeEmpty};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationAlignment, AllocationHint, AllocationSpace, AllocationType,
    CONTIGUOUS_READ_ONLY_RESERVATION_SIZE, EXTERNAL_BIGINT64_ARRAY, EXTERNAL_BIG_UINT64_ARRAY, GarbageCollectionReason,
    HeapObjectReferenceType, InterceptorResult, LanguageMode, MAX_INT, MAX_SAFE_INTEGER, MAX_UINT32, MIN_INT,
    MinimumCapacity, NewJSObjectType, RELAXED_LOAD, RELAXED_STORE, RELEASE_STORE, RelaxedLoadTag, ShouldThrow,
    StoreOrigin, ToPrimitiveHint, is_any_writable_shared_space, is_shared_allocation_type, is_sloppy,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::operation::Operation;
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::copies::base::bits::count_leading_zeros_u32;
use crate::src::copies::base::logging::{
    cmp_eq_impl_promise_state, cmp_eq_impl_property_cell_type, cmp_ne_impl_property_cell_type,
};
use crate::src::debug::debug::Debug;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{
    JavaScriptFrame, JavaScriptFrameVtable, StackFrame, StackFrameIterator, StackFrameIteratorBase,
};
use crate::src::execution::isolate::{
    AsIsolate, Factory, Isolate, RootsTable, SaveAndSwitchContext, StackLimitCheck, assign_return_on_exception,
    assign_return_on_exception_2, assign_return_on_exception_3, assign_return_on_exception_4, maybe_return,
    maybe_return_null, return_exception_if_exception, return_failure, return_failure_2, stack_check,
};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::{ErrorUtils, MessageLocation};
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleHeapNumber, DirectHandleNullJSPrototype, DirectHandleVector, Handle, HandleHeapNumber,
    Handle_2, Handle_3, direct_handle_tagged, handle, indirect_handle_with_isolate,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle, MaybeDirectHandleJSPrototype, MaybeDirectHandleNumber, MaybeHandle, MaybeHandleNumber,
    NULL_MAYBE_HANDLE,
};
use crate::src::heap::{factory, factory_base};
use crate::src::heap::factory::{AllocateRaw, ArrayStorageAllocationMode, JSFunctionBuilder};
use crate::src::heap::factory_base::{
    AllocateRawArray, AllocateRawWithImmortalMap, FactoryBase, NumberCacheMode, ReadOnlyRoots, UndefinedValue,
};
use crate::src::heap::heap::{GCFlag, Heap};
use crate::src::heap::heap_layout::{AllowFrom, HeapLayout};
use crate::src::heap::heap_write_barrier::{WriteBarrier, WriteBarrierModeScope};
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::numbers::conversions;
use crate::src::numbers::conversions::{double_to_int32, double_to_integer, double_to_uint32, fast_d2_i, fast_i2_d};
use crate::src::objects::{dictionary, heap_object, instance_type, swiss_name_dictionary};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessCheckInfo, AccessorInfo};
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::bigint::{BigInt, BigIntBase};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    CastTraitsImpl, cast, cast_ptr, try_cast, try_cast_object_direct_handle, unchecked_cast_ptr,
};
use crate::src::objects::code::Code;
use crate::src::objects::compilation_cache_table::{
    CompilationCacheShape, CompilationCacheTable, Hash, HashForObject, IsMatch,
};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::{Context, NativeContext, ScriptContextTable};
use crate::src::objects::debug_objects::CoverageInfo;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::{DescriptorArray, DescriptorArrayFlags, EnumCache, FastIterableState};
use crate::src::objects::dictionary::{
    AsHandle, AsHandle_2, BaseDictionaryShape, BaseNameDictionary, BaseNameDictionaryShape, DO_HASH_SPREADING,
    DetailsAt, DetailsAtPut, Dictionary, EnumIndexComparator, GetMap, GlobalDictionary, GlobalDictionaryShape,
    HAS_DETAILS, NameDictionary, NameDictionaryFlags, NameDictionaryShape, NumberDictionary, NumberDictionaryBaseShape,
    NumberDictionaryShape, SimpleNameDictionary, SimpleNameDictionaryShape, SimpleNumberDictionary,
    SimpleNumberDictionaryShape, Unwrap,
};
use crate::src::objects::elements::ElementsAccessorVtable;
use crate::src::objects::elements_kind::{
    ElementsKind, is_bigint_typed_array_elements_kind, is_fast_packed_elements_kind, is_holey_elements_kind,
    is_more_general_elements_kind_transition,
};
use crate::src::objects::embedder_data_array::EmbedderDataArray;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata, FeedbackVector};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{
    ArrayList, DEFAULT_MODE, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase,
    TaggedArrayBaseArrayList, TaggedArrayBaseProtectedFixedArray, TaggedArrayBaseProtectedWeakFixedArray,
    TaggedArrayBaseScriptContextTable, TaggedArrayBaseSloppyArgumentsElements, TaggedArrayBaseTrustedFixedArray,
    TaggedArrayBaseTrustedWeakFixedArray, TrustedFixedArray, TrustedWeakFixedArray, WeakArrayList, WeakFixedArray,
    WeakHomomorphicFixedArray,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{
    ByteArray, FixedDoubleArray, PrimitiveArrayBase, PrimitiveArrayBaseTrustedByteArray, TrustedByteArray,
};
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::hash_table::{
    BaseShape, ELEMENTS_START_INDEX, ENTRY_KEY_INDEX, ENTRY_SIZE, EntryToIndex, EphemeronHashTable,
    EphemeronHashTableShape, FirstProbe, HashTable, HashTableBase, MAX_CAPACITY, MAX_CAPACITY_2,
    MIN_CAPACITY_FOR_OLD_GROWTH, MIN_SHRINK_CAPACITY, NameToIndexHashTable, NameToIndexShape, ObjectHashSet,
    ObjectHashSetShape, ObjectHashTable, ObjectHashTableBase, ObjectHashTableShape, ObjectHashTableShapeBase,
    ObjectMultiHashTableBase, ObjectMultiHashTableShape, ObjectTwoHashTable, RegisteredSymbolTable,
    RegisteredSymbolTableShape,
};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::{
    CAGE, FIRST, HeapObject, LENGTH, TAG, eq, is_accessor_info, is_accessor_pair, is_accessor_pair_heap_object,
    is_allocation_site_heap_object, is_atom_regexp_data, is_bigint, is_bigint_heap_object, is_bytecode_array,
    is_bytecode_array_heap_object, is_code, is_code_heap_object, is_context_cell, is_cpp_gc_managed_base_heap_object,
    is_data_handler_heap_object, is_function_template_info, is_hash_table, is_heap_number, is_heap_number_heap_object,
    is_hole, is_instruction_stream, is_interpreter_data, is_interpreter_data_heap_object, is_ir_regexp_data,
    is_js_arguments_object_heap_object, is_js_array, is_js_array_buffer, is_js_array_buffer_heap_object,
    is_js_array_heap_object, is_js_array_iterator, is_js_async_function_object, is_js_bound_function,
    is_js_date_heap_object, is_js_function, is_js_function_heap_object,
    is_js_function_or_bound_function_or_wrapped_function,
    is_js_function_or_bound_function_or_wrapped_function_heap_object, is_js_generator_object,
    is_js_generator_object_heap_object, is_js_global_object, is_js_global_object_heap_object,
    is_js_global_proxy_heap_object, is_js_map_heap_object, is_js_map_iterator_heap_object, is_js_object,
    is_js_object_heap_object, is_js_primitive_wrapper_heap_object, is_js_promise, is_js_promise_heap_object,
    is_js_proxy, is_js_proxy_heap_object, is_js_receiver, is_js_receiver_heap_object, is_js_regexp_heap_object,
    is_js_set_heap_object, is_js_set_iterator_heap_object, is_js_typed_array, is_js_typed_array_heap_object,
    is_js_weak_map_heap_object, is_js_weak_set_heap_object, is_js_wrapped_function, is_map, is_module, is_name,
    is_name_heap_object, is_native_context_heap_object, is_object_boilerplate_description_heap_object,
    is_promise_reaction, is_property_cell, is_regexp_data, is_regexp_data_heap_object, is_shared_function_info,
    is_shared_function_info_heap_object, is_source_text_module_heap_object, is_string, is_string_heap_object,
    is_symbol, is_synthetic_module, is_template_info_heap_object, is_trusted_byte_array,
    is_trusted_byte_array_heap_object, is_trusted_fixed_array, is_trusted_object, is_uncompiled_data_heap_object,
    is_uncompiled_data_with_preparse_data, is_uncompiled_data_with_preparse_data_and_job,
    is_uncompiled_data_with_preparse_data_heap_object, is_uncompiled_data_without_preparse_data_heap_object,
    is_uncompiled_data_without_preparse_data_with_job, is_uninitialized_heap_number, is_wasm_array,
    is_wasm_capi_function_data, is_wasm_custom_map, is_wasm_dispatch_table, is_wasm_exported_function_data,
    is_wasm_exported_function_data_heap_object, is_wasm_func_ref, is_wasm_function_data, is_wasm_import_data,
    is_wasm_import_data_heap_object, is_wasm_instance_object, is_wasm_module_object, is_wasm_object_heap_object,
    is_wasm_struct, is_wasm_trusted_instance_data, object_at, type_of, word,
};
use crate::src::objects::hole::{Hole, TheHole, UninitializedHole};
use crate::src::objects::instance_type::{
    IS_NOT_STRING_MASK, InstanceType, SEQ_ONE_BYTE_STRING_TAG, STRING_REPRESENTATION_AND_ENCODING_MASK, STRING_TAG,
    is_js_api_object, is_js_receiver_map, is_oddball, is_scope_info, is_script, is_template_info,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_collection::{JSCollection, JSMap, JSSet, JSWeakCollection};
use crate::src::objects::js_disposable_stack::{DisposableStackState, JSDisposableStackBase};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSWrappedFunction};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{
    JSGlobalObject, JSGlobalProxy, JSObject, JSPrimitiveWrapper, JSReceiver, should_convert_to_slow_elements_js_object,
};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::{AccessKind, JSProxy};
use crate::src::objects::literal_objects::{ObjectBoilerplateDescription, PrototypeSharedClosureInfo};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState, PropertyKey};
use crate::src::objects::map::{Map, is_primitive};
use crate::src::objects::map_word::MapWord;
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::microtask::{CallableTask, Microtask};
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace};
use crate::src::objects::name::{Name, PrivateSymbolKind, Symbol};
use crate::src::objects::number_string_cache::DoubleStringCache;
use crate::src::objects::object_predicates::{is_heap_object, is_number, is_shared, is_smi_object};
use crate::src::objects::objects_body_descriptors::BodyDescriptorBase;
use crate::src::objects::oddball::{
    Boolean, CastTraitsNull, False, Null, Oddball, Undefined, is_boolean, is_boolean_heap_object,
};
use crate::src::objects::oddball_predicates::{
    is_any_hole, is_arguments_marker_object, is_basic_block_counters_marker_object, is_exception_hole_object,
    is_hash_table_hole_object, is_null_object, is_null_or_undefined, is_optimized_out_object, is_optimized_out_tagged,
    is_promise_hole_object, is_property_cell_hole_object, is_self_reference_marker_object, is_stale_register_object,
    is_tdz_hole_object, is_termination_exception_object, is_the_hole_object, is_the_hole_tagged, is_true_object,
    is_undefined, is_undefined_object, is_uninitialized_hole_object, is_uninitialized_hole_tagged,
    is_wasm_null_heap_object,
};
use crate::src::objects::ordered_hash_table::{
    OrderedHashMap, OrderedHashSet, OrderedHashTable, SmallOrderedHashMap, SmallOrderedHashSet,
    SmallOrderedHashTableImpl, SmallOrderedNameDictionary,
};
use crate::src::objects::promise::{
    PromiseFulfillReactionJobTask, PromiseReaction, PromiseReactionJobTask, PromiseReactionType,
    PromiseRejectReactionJobTask, PromiseResolveThenableJobTask,
};
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    ABSENT, DONT_DELETE, DONT_ENUM, ENUMERABLE_STRINGS, NONE, ONLY_ENUMERABLE, PRIVATE_NAMES_ONLY, PropertyAttributes,
    PropertyCellType, PropertyConstness, PropertyDetails, PropertyFilter, PropertyKind, PropertyLocation, READ_ONLY,
    Representation, SKIP_STRINGS, SKIP_SYMBOLS,
};
use crate::src::objects::prototype_info::PrototypeUsers;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{PreparseData, SharedFunctionInfo};
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::slots_atomic::AtomicSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    InternalizedString, SeqOneByteString, SeqTwoByteString, SlicedString, String, StringShape,
};
use crate::src::objects::string_set::{StringSet, StringSetShape};
use crate::src::objects::struct_::{AccessorPair, ClassPositions, Struct, Tuple2};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedGlobalDictionary, TaggedHeapObject, TaggedJSPrototype, TaggedMaybeObject, TaggedNumber,
    TaggedObject, TaggedObjectUnion, TaggedSmi, TaggedSmiUnionPromiseReaction, TaggedStringUnion, TaggedUnion,
    TaggedWeakArrayListReadOnly, make_weak,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::{FunctionTemplateInfo, TemplateInfo};
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::turboshaft_types::{TurboshaftFloat64SetType, TurboshaftWord32SetType, TurboshaftWord64SetType};
use crate::src::objects::union::{
    Union, UnionFixedArrayBaseSwissNameDictionary, UnionHeapNumberBigInt, UnionHeapNumberBigInt_4,
    UnionHeapNumberHoleUninitializedHeapNumber, UnionHeapObject, UnionJSFunctionJSBoundFunction,
    UnionJSFunctionJSGeneratorObject, UnionJSGeneratorObjectUndefined, UnionPromiseReaction,
};
use crate::src::objects::visitors::{ObjectVisitor, RootVisitor};
use crate::src::roots::roots;
use crate::src::roots::roots::get_read_only_roots;
use crate::src::sandbox::sandbox::outside_sandbox;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::strings::string_stream::StringStream;
use crate::src::utils::memcopy::{BLOCK, copy_block, copy_chars_u16_u16, copy_chars_u8_u16_2, is_on_one_page};
use crate::src::utils::ostreams::OFStream;
use crate::src::utils::utils::{double_to_boolean, smi_hash32, smi_hash64};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmDispatchTable, WasmDispatchTableForImports, WasmNull, WasmStruct, WasmTypeInfo,
};
use rt::offset_of;

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WriteBarrierMode {
    /// Skips write barrier. Used for static write barrier removal. Usually used
    /// for avoiding write barriers on newly allocated objects. This is verified
    /// using WriteBarrier::IsRequired.
    SKIP_WRITE_BARRIER,
    /// Skips the write barrier but is used for runtime write barrier removal. Only
    /// use this through get_write_barrier_mode() which checks at runtime whether the
    /// object resides in the young generation. This allows to remove barriers in
    /// scenarios where static write barrier removal wouldn't be allowed.
    SKIP_WRITE_BARRIER_SCOPE,
    /// Skips the write barrier during GC atomic pause. The GC uses explicit
    /// barriers where needed.
    SKIP_WRITE_BARRIER_FOR_GC,
    /// Skips the write barrier in CSA/Turbofan. Used to skip Turbofan's
    /// verification in the MemoryOptimizer.
    UNSAFE_SKIP_WRITE_BARRIER,
    /// Performs the special ephemeron key write barrier.
    UPDATE_EPHEMERON_KEY_WRITE_BARRIER,
    /// Performs regular write barrier.
    UPDATE_WRITE_BARRIER,
}

impl WriteBarrierMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn write_barrier_mode(number: u32) -> Self {
        if !matches!(number, 0..=5) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// PropertyNormalizationMode is used to specify whether to keep
/// inobject properties when normalizing properties of a JSObject.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PropertyNormalizationMode {
    CLEAR_INOBJECT_PROPERTIES,
    KEEP_INOBJECT_PROPERTIES,
}

/// Indicates whether transitions can be added to a source map or not.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TransitionFlag {
    INSERT_TRANSITION,
    OMIT_TRANSITION,
}

/// Indicates the kind of transition: the target map of the transition
/// either extends the current map with a new property, or it modifies the
/// property that was added last to the current map. Otherwise, it can
/// be a prototype transition, or anything else.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TransitionKindFlag {
    SIMPLE_PROPERTY_TRANSITION,
    PROPERTY_TRANSITION,
    PROTOTYPE_TRANSITION,
    SPECIAL_TRANSITION,
}

/// Instance size sentinel for objects of variable size.
pub const VARIABLE_SIZE_SENTINEL: i32 = 0;

/// Result of an abstract relational comparison of x and y, implemented according
/// to ES6 section 7.2.11 Abstract Relational Comparison.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ComparisonResult {
    /// x < y
    LessThan = -1,
    /// x = y
    Equal = 0,
    /// x > y
    GreaterThan = 1,
    /// at least one of x or y was undefined or NaN
    Undefined = 2,
}

impl OnNonExistent {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn on_non_existent(number: i32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OnNonExistent {
    ThrowReferenceError,
    ReturnUndefined,
}

/// The element types selection for create_list_from_array_like.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ElementTypes {
    All,
    StringAndSymbol,
}

/// Currently define_own_property_ignore_attributes invokes the setter
/// interceptor and user-defined setters during define operations,
/// even in places where it makes more sense to invoke the definer
/// interceptor and not invoke the setter: e.g. both the definer and
/// the setter interceptors are called in Object.defineProperty().
/// Define allows us to implement the define semantics correctly
/// in selected locations.
/// TODO(joyee): see if we can deprecate the old behavior.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EnforceDefineSemantics {
    Set,
    Define,
}

/// Object is the abstract superclass for all classes in the
/// object hierarchy.
/// Object does not use any virtual functions to avoid the
/// allocation of the C++ vtable.
/// There must only be a single data member in Object: the Address ptr,
/// containing the tagged heap pointer that this Object instance refers to.
/// For a design overview, see:
/// https://docs.google.com/document/d/1_w49sakC1XM1OptjTurBDqO86NE16FH8LwbeUAtrbCo
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Object {
    pub _empty: u8,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ObjectConversion {
    /// Number = Smi or HeapNumber
    ToNumber,
    /// Numeric = Smi or HeapNumber or BigInt
    ToNumeric,
}

/// For use with std::unordered_set.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectHasher {
    pub _empty: u8,
}

impl ObjectHasher {
    #[inline]
    pub unsafe fn call(self, o: TaggedObject) -> usize {
        __hash_impl::<usize> { _empty: 0, _of: std::marker::PhantomData }.call(o.base.ptr() as u32 as usize)
    }
}

/// For use with std::unordered_set/unordered_map when one of the objects may
/// be located outside the main pointer compression cage, for example in
/// trusted space. In this case, we must use full pointer comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyEqualSafe {
    pub _empty: u8,
}

impl KeyEqualSafe {
    #[inline]
    pub unsafe fn call(self, a: TaggedObject, b: TaggedObject) -> bool { a.base.safe_equals(b.base) }
}

impl ObjectConversion {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn conversion(number: i32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Brief {
    /// {value} is a tagged heap object reference (weak or strong), equivalent to
    /// a MaybeObject's payload. It has a plain Address type to keep #includes
    /// lightweight.
    pub value: usize,
}

impl Brief {
    #[inline]
    pub unsafe fn new<const REF_TYPE: i32>(v: TaggedImpl<REF_TYPE, usize>) -> Self { Self { value: v.ptr() } }
}

#[inline]
pub unsafe fn print(obj: TaggedObject) { short_print(obj, *stdout.p()); }

#[inline]
pub unsafe fn print_with_os(obj: TaggedObject, os: *mut basic_ostream) { short_print_ostream(obj, os); }

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EnsureElementsMode {
    DONT_ALLOW_DOUBLE_ELEMENTS,
    ALLOW_COPIED_DOUBLE_ELEMENTS,
    ALLOW_CONVERTED_DOUBLE_ELEMENTS,
}

impl AccessorComponent {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn accessor_component(number: u32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AccessorComponent {
    ACCESSOR_GETTER,
    ACCESSOR_SETTER,
}

/// Utility superclass for stack-allocated objects that must be updated
/// on gc.  It provides two ways for the gc to update instances, either
/// iterating or updating after gc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Relocatable {
    pub vptr: *const rt::Table,
    pub isolate: *mut Isolate,
    pub prev: *mut Relocatable,
}

impl Relocatable {
    #[inline]
    pub unsafe fn iterate_instance(this: *mut Self, v: *mut RootVisitor) {}

    #[inline]
    pub unsafe fn post_garbage_collection(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocatableVtable {
    pub destroy: unsafe fn(*mut Relocatable),
    pub delete: unsafe fn(*mut Relocatable),
    pub iterate_instance: unsafe fn(*mut Relocatable, *mut RootVisitor),
    pub post_garbage_collection: unsafe fn(*mut Relocatable),
}

pub static RELOCATABLE_VTABLE: rt::Const<(rt::VTable<RelocatableVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RelocatableVtable {
        destroy: Relocatable::destroy,
        delete: |p0| unsafe {
            Relocatable::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        iterate_instance: Relocatable::iterate_instance,
        post_garbage_collection: Relocatable::post_garbage_collection,
    },
},));

/// This is an RAII helper class to emit a store-store memory barrier when
/// publishing objects allocated in the shared heap.
///
/// This helper must be used in every Factory method that allocates a shared
/// JSObject visible user JS code. This is also used in Object::share_slow when
/// publishing newly shared JS primitives.
///
/// While there is no default ordering guarantee for shared JS objects
/// (e.g. without the use of Atomics methods or postMessage, data races on
/// fields are observable), the internal VM state of a JS object must be safe
/// for publishing so that other threads do not crash.
///
/// This barrier does not provide synchronization for publishing JS shared
/// objects. It only ensures the weaker "do not crash the VM" guarantee.
///
/// In particular, note that memory barriers are invisible to TSAN. When
/// concurrent marking is active, field accesses are performed with relaxed
/// atomics, and TSAN is unable to detect data races in shared JS objects. When
/// concurrent marking is inactive, unordered publishes of shared JS objects in
/// JS code are reported as data race warnings by TSAN.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedObjectSafePublishGuard {
    pub _empty: u8,
}

impl SharedObjectSafePublishGuard {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // A release fence is used to prevent store-store reorderings of stores to
        // VM-internal state of shared objects past any subsequent stores (i.e. the
        // publish).
        //
        // On the loading side, we rely on neither the compiler nor the CPU
        // reordering loads that are dependent on observing the address of the
        // published shared object, like fields of the shared object.
        atomic_thread_fence(MEMORY_ORDER_RELEASE);
    }
}

impl rt::Destroy for SharedObjectSafePublishGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut SharedObjectSafePublishGuard) { SharedObjectSafePublishGuard::destroy(this) }
}

/// Like `SharedObjectsSafePublishGuard`, but only applies the fence
/// if `apply_fence` is shared. Also, applies TSAN_RELEASE after the release
/// fence to disable TSAN false positives.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedObjectConditionalSafePublishGuard {
    /// Required due to the raw Tagged<HeapObject> below.
    pub no_gc: PerThreadAssertScopeEmpty<false>,
    pub object: TaggedHeapObject,
    pub apply_fence: StrongAlias<SharedFlagTag, bool>,
}

impl SharedObjectConditionalSafePublishGuard {
    #[inline]
    pub unsafe fn new(object: TaggedHeapObject, apply_fence: StrongAlias<SharedFlagTag, bool>) -> Self {
        Self { no_gc: PerThreadAssertScopeEmpty::<false>::new(), object, apply_fence }
    }

    #[inline]
    pub unsafe fn with_allocation(object: TaggedHeapObject, allocation: AllocationType) -> Self {
        Self {
            no_gc: PerThreadAssertScopeEmpty::<false>::new(),
            object,
            apply_fence: StrongAlias::<SharedFlagTag, bool>::from_move(is_shared_allocation_type(allocation)),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const (*this).apply_fence) {
            atomic_thread_fence(MEMORY_ORDER_RELEASE);
        }
    }
}

impl rt::Destroy for SharedObjectConditionalSafePublishGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut SharedObjectConditionalSafePublishGuard) {
        SharedObjectConditionalSafePublishGuard::destroy(this)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for SharedObjectConditionalSafePublishGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SharedObjectConditionalSafePublishGuard::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsAllocationSite {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsAllocationSite {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsAllocationSite::allow_from(value) }
}

impl CastTraitsAllocationSite {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_allocation_site_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsBigInt {
    pub _empty: u8,
}

impl AllowFrom<TaggedObject, ()> for CastTraitsBigInt {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsBigInt::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsBigInt {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsBigInt::allow_from_heap_object(value) }
}

impl CastTraitsBigInt {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_bigint(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_bigint_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsBoolean {
    pub _empty: u8,
}

impl AllowFrom<TaggedObject, ()> for CastTraitsBoolean {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsBoolean::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsBoolean {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsBoolean::allow_from_heap_object(value) }
}

impl CastTraitsBoolean {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_boolean(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_boolean_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsContextCell {
    pub _empty: u8,
}

impl AllowFrom<TaggedObject, ()> for CastTraitsContextCell {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsContextCell::allow_from(value) }
}

impl CastTraitsContextCell {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_context_cell(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsCppGCManagedBase {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsCppGCManagedBase {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsCppGCManagedBase::allow_from(value) }
}

impl CastTraitsCppGCManagedBase {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_cpp_gc_managed_base_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsDataHandler {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsDataHandler {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsDataHandler::allow_from(value) }
}

impl CastTraitsDataHandler {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_data_handler_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSArgumentsObject {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSArgumentsObject {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSArgumentsObject::allow_from(value) }
}

impl CastTraitsJSArgumentsObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_arguments_object_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSArray {
    pub _empty: u8,
}

impl AllowFrom<TaggedObject, ()> for CastTraitsJSArray {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsJSArray::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSArray {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSArray::allow_from_heap_object(value) }
}

impl CastTraitsJSArray {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_js_array(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_js_array_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSArrayBuffer {
    pub _empty: u8,
}

impl AllowFrom<TaggedObject, ()> for CastTraitsJSArrayBuffer {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsJSArrayBuffer::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSArrayBuffer {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSArrayBuffer::allow_from_heap_object(value) }
}

impl CastTraitsJSArrayBuffer {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_js_array_buffer(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_js_array_buffer_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSArrayIterator {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSArrayIterator {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSArrayIterator::allow_from(value) }
}

impl CastTraitsJSArrayIterator {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_array_iterator(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSAsyncFunctionObject {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSAsyncFunctionObject {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSAsyncFunctionObject::allow_from(value) }
}

impl CastTraitsJSAsyncFunctionObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_async_function_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSBoundFunction {
    pub _empty: u8,
}

impl AllowFrom<TaggedObject, ()> for CastTraitsJSBoundFunction {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsJSBoundFunction::allow_from(value) }
}

impl CastTraitsJSBoundFunction {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_js_bound_function(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSDate {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSDate {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSDate::allow_from(value) }
}

impl CastTraitsJSDate {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_date_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSFunction {
    pub _empty: u8,
}

impl AllowFrom<TaggedObject, ()> for CastTraitsJSFunction {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsJSFunction::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSFunction {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSFunction::allow_from_heap_object(value) }
}

impl CastTraitsJSFunction {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_js_function(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_js_function_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSFunctionOrBoundFunctionOrWrappedFunction {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSFunctionOrBoundFunctionOrWrappedFunction {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool {
        CastTraitsJSFunctionOrBoundFunctionOrWrappedFunction::allow_from(value)
    }
}

impl CastTraitsJSFunctionOrBoundFunctionOrWrappedFunction {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool {
        is_js_function_or_bound_function_or_wrapped_function_heap_object(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSGeneratorObject {
    pub _empty: u8,
}

impl AllowFrom<TaggedObject, ()> for CastTraitsJSGeneratorObject {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsJSGeneratorObject::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSGeneratorObject {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSGeneratorObject::allow_from_heap_object(value) }
}

impl CastTraitsJSGeneratorObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_js_generator_object(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_js_generator_object_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSGlobalObject {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSGlobalObject {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSGlobalObject::allow_from(value) }
}

impl CastTraitsJSGlobalObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_global_object_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSGlobalProxy {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSGlobalProxy {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSGlobalProxy::allow_from(value) }
}

impl CastTraitsJSGlobalProxy {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_global_proxy_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSMap {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSMap {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSMap::allow_from(value) }
}

impl CastTraitsJSMap {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_map_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSMapIterator {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSMapIterator {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSMapIterator::allow_from(value) }
}

impl CastTraitsJSMapIterator {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_map_iterator_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSObject {
    pub _empty: u8,
}

impl AllowFrom<TaggedObject, ()> for CastTraitsJSObject {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsJSObject::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSObject {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSObject::allow_from_heap_object(value) }
}

impl CastTraitsJSObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_js_object(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_js_object_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSPrimitiveWrapper {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSPrimitiveWrapper {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSPrimitiveWrapper::allow_from(value) }
}

impl CastTraitsJSPrimitiveWrapper {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_primitive_wrapper_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSPromise {
    pub _empty: u8,
}

impl AllowFrom<TaggedObject, ()> for CastTraitsJSPromise {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsJSPromise::allow_from(value) }
}

impl CastTraitsJSPromise {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_js_promise(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSReceiver {
    pub _empty: u8,
}

impl AllowFrom<TaggedObject, ()> for CastTraitsJSReceiver {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsJSReceiver::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSReceiver {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSReceiver::allow_from_heap_object(value) }
}

impl CastTraitsJSReceiver {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_js_receiver(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_js_receiver_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSRegExp {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSRegExp {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSRegExp::allow_from(value) }
}

impl CastTraitsJSRegExp {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_regexp_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSSet {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSSet {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSSet::allow_from(value) }
}

impl CastTraitsJSSet {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_set_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSSetIterator {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSSetIterator {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSSetIterator::allow_from(value) }
}

impl CastTraitsJSSetIterator {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_set_iterator_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSTypedArray {
    pub _empty: u8,
}

impl AllowFrom<TaggedObject, ()> for CastTraitsJSTypedArray {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsJSTypedArray::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSTypedArray {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSTypedArray::allow_from_heap_object(value) }
}

impl CastTraitsJSTypedArray {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_js_typed_array(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_js_typed_array_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSWeakMap {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSWeakMap {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSWeakMap::allow_from(value) }
}

impl CastTraitsJSWeakMap {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_weak_map_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSWeakSet {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsJSWeakSet {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsJSWeakSet::allow_from(value) }
}

impl CastTraitsJSWeakSet {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_js_weak_set_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsJSWrappedFunction {
    pub _empty: u8,
}

impl AllowFrom<TaggedObject, ()> for CastTraitsJSWrappedFunction {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsJSWrappedFunction::allow_from(value) }
}

impl CastTraitsJSWrappedFunction {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_js_wrapped_function(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsModule {
    pub _empty: u8,
}

impl AllowFrom<TaggedObject, ()> for CastTraitsModule {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsModule::allow_from(value) }
}

impl CastTraitsModule {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_module(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsNativeContext {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsNativeContext {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsNativeContext::allow_from(value) }
}

impl CastTraitsNativeContext {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_native_context_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsHole {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsHole {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsHole::allow_from(value) }
}

impl CastTraitsHole {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_hole(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsSharedFunctionInfo {
    pub _empty: u8,
}

impl AllowFrom<TaggedObject, ()> for CastTraitsSharedFunctionInfo {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsSharedFunctionInfo::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsSharedFunctionInfo {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool {
        CastTraitsSharedFunctionInfo::allow_from_heap_object(value)
    }
}

impl CastTraitsSharedFunctionInfo {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_shared_function_info(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_shared_function_info_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsSourceTextModule {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsSourceTextModule {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsSourceTextModule::allow_from(value) }
}

impl CastTraitsSourceTextModule {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_source_text_module_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsSyntheticModule {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsSyntheticModule {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsSyntheticModule::allow_from(value) }
}

impl CastTraitsSyntheticModule {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_synthetic_module(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsTemplateInfo {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsTemplateInfo {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsTemplateInfo::allow_from(value) }
}

impl CastTraitsTemplateInfo {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_template_info_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmFuncRef {
    pub _empty: u8,
}

impl AllowFrom<TaggedObject, ()> for CastTraitsWasmFuncRef {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsWasmFuncRef::allow_from(value) }
}

impl CastTraitsWasmFuncRef {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_wasm_func_ref(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmInstanceObject {
    pub _empty: u8,
}

impl AllowFrom<TaggedObject, ()> for CastTraitsWasmInstanceObject {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsWasmInstanceObject::allow_from(value) }
}

impl CastTraitsWasmInstanceObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_wasm_instance_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmModuleObject {
    pub _empty: u8,
}

impl AllowFrom<TaggedObject, ()> for CastTraitsWasmModuleObject {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsWasmModuleObject::allow_from(value) }
}

impl CastTraitsWasmModuleObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_wasm_module_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmNull {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsWasmNull {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsWasmNull::allow_from(value) }
}

impl CastTraitsWasmNull {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_wasm_null_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmObject {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsWasmObject {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsWasmObject::allow_from(value) }
}

impl CastTraitsWasmObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_wasm_object_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsObjectBoilerplateDescription {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsObjectBoilerplateDescription {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsObjectBoilerplateDescription::allow_from(value) }
}

impl CastTraitsObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_object_boilerplate_description_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsAtomRegExpData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsBytecodeArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsCode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsInstructionStream {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsInterpreterData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsIrRegExpData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsRegExpData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsTrustedByteArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsTrustedFixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsTrustedObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsUncompiledData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsUncompiledDataWithPreparseData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsUncompiledDataWithPreparseDataAndJob {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsUncompiledDataWithoutPreparseData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsUncompiledDataWithoutPreparseDataWithJob {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmCapiFunctionData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmDispatchTable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmExportedFunctionData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmFunctionData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmImportData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsWasmTrustedInstanceData {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsAtomRegExpData {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsAtomRegExpData::allow_from(value) }
}

impl AllowFrom<TaggedObject, ()> for CastTraitsBytecodeArray {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsBytecodeArray::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsBytecodeArray {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsBytecodeArray::allow_from_heap_object(value) }
}

impl AllowFrom<TaggedObject, ()> for CastTraitsCode {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsCode::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsCode {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsCode::allow_from_heap_object(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsInstructionStream {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsInstructionStream::allow_from(value) }
}

impl AllowFrom<TaggedObject, ()> for CastTraitsInterpreterData {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsInterpreterData::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsInterpreterData {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsInterpreterData::allow_from_heap_object(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsIrRegExpData {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsIrRegExpData::allow_from(value) }
}

impl AllowFrom<TaggedObject, ()> for CastTraitsRegExpData {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsRegExpData::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsRegExpData {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsRegExpData::allow_from_heap_object(value) }
}

impl AllowFrom<TaggedObject, ()> for CastTraitsTrustedByteArray {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsTrustedByteArray::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsTrustedByteArray {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsTrustedByteArray::allow_from_heap_object(value) }
}

impl AllowFrom<TaggedObject, ()> for CastTraitsTrustedFixedArray {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsTrustedFixedArray::allow_from(value) }
}

impl AllowFrom<TaggedObject, ()> for CastTraitsTrustedObject {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsTrustedObject::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsUncompiledData {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsUncompiledData::allow_from(value) }
}

impl AllowFrom<TaggedObject, ()> for CastTraitsUncompiledDataWithPreparseData {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsUncompiledDataWithPreparseData::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsUncompiledDataWithPreparseData {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool {
        CastTraitsUncompiledDataWithPreparseData::allow_from_heap_object(value)
    }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsUncompiledDataWithPreparseDataAndJob {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool {
        CastTraitsUncompiledDataWithPreparseDataAndJob::allow_from(value)
    }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsUncompiledDataWithoutPreparseData {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool {
        CastTraitsUncompiledDataWithoutPreparseData::allow_from(value)
    }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsUncompiledDataWithoutPreparseDataWithJob {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool {
        CastTraitsUncompiledDataWithoutPreparseDataWithJob::allow_from(value)
    }
}

impl AllowFrom<TaggedObject, ()> for CastTraitsWasmCapiFunctionData {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsWasmCapiFunctionData::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsWasmDispatchTable {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsWasmDispatchTable::allow_from(value) }
}

impl AllowFrom<TaggedObject, ()> for CastTraitsWasmExportedFunctionData {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsWasmExportedFunctionData::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsWasmExportedFunctionData {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool {
        CastTraitsWasmExportedFunctionData::allow_from_heap_object(value)
    }
}

impl AllowFrom<TaggedObject, ()> for CastTraitsWasmFunctionData {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsWasmFunctionData::allow_from(value) }
}

impl AllowFrom<TaggedObject, ()> for CastTraitsWasmImportData {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsWasmImportData::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsWasmImportData {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsWasmImportData::allow_from_heap_object(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsWasmTrustedInstanceData {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsWasmTrustedInstanceData::allow_from(value) }
}

impl CastTraitsAtomRegExpData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_atom_regexp_data(value) }
}

impl CastTraitsBytecodeArray {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_bytecode_array(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_bytecode_array_heap_object(value) }
}

impl CastTraitsCode {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_code(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_code_heap_object(value) }
}

impl CastTraitsInstructionStream {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_instruction_stream(value) }
}

impl CastTraitsInterpreterData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_interpreter_data(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_interpreter_data_heap_object(value) }
}

impl CastTraitsIrRegExpData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_ir_regexp_data(value) }
}

impl CastTraitsRegExpData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_regexp_data(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_regexp_data_heap_object(value) }
}

impl CastTraitsTrustedByteArray {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_trusted_byte_array(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_trusted_byte_array_heap_object(value) }
}

impl CastTraitsTrustedFixedArray {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_trusted_fixed_array(value) }
}

impl CastTraitsTrustedObject {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_trusted_object(value) }
}

impl CastTraitsUncompiledData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_uncompiled_data_heap_object(value) }
}

impl CastTraitsUncompiledDataWithPreparseData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_uncompiled_data_with_preparse_data(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool {
        is_uncompiled_data_with_preparse_data_heap_object(value)
    }
}

impl CastTraitsUncompiledDataWithPreparseDataAndJob {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_uncompiled_data_with_preparse_data_and_job(value) }
}

impl CastTraitsUncompiledDataWithoutPreparseData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool {
        is_uncompiled_data_without_preparse_data_heap_object(value)
    }
}

impl CastTraitsUncompiledDataWithoutPreparseDataWithJob {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool {
        is_uncompiled_data_without_preparse_data_with_job(value)
    }
}

impl CastTraitsWasmCapiFunctionData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_wasm_capi_function_data(value) }
}

impl CastTraitsWasmDispatchTable {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_wasm_dispatch_table(value) }
}

impl CastTraitsWasmExportedFunctionData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_wasm_exported_function_data(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool {
        is_wasm_exported_function_data_heap_object(value)
    }
}

impl CastTraitsWasmFunctionData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_wasm_function_data(value) }
}

impl CastTraitsWasmImportData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_wasm_import_data(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_wasm_import_data_heap_object(value) }
}

impl CastTraitsWasmTrustedInstanceData {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_wasm_trusted_instance_data(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsOptimizedOut {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsTheHole {
    pub _empty: u8,
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsOptimizedOut {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsOptimizedOut::allow_from(value) }
}

impl AllowFrom<TaggedHeapObject, ()> for CastTraitsTheHole {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedHeapObject) -> bool { CastTraitsTheHole::allow_from(value) }
}

impl CastTraitsOptimizedOut {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_optimized_out_tagged(value) }
}

impl CastTraitsTheHole {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_the_hole_tagged(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsFieldType {
    pub _empty: u8,
}

impl CastTraitsFieldType {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool {
        value.base.eq(FieldType::none().base.base) || value.base.eq(FieldType::any().base.base) || is_map(value)
    }
}

impl AllowFrom<TaggedObject, ()> for CastTraitsFieldType {
    #[inline(always)]
    unsafe fn allow_from(value: TaggedObject) -> bool { CastTraitsFieldType::allow_from(value) }
}

impl HeapObject {
    /// Atomically reads a field using relaxed memory ordering. Can only be used
    /// with integral types whose size is <= TAGGED_SIZE (to guarantee alignment).
    #[inline]
    pub unsafe fn relaxed_read_field(this: *const Self, offset: usize) -> u32 {
        // Pointer compression causes types larger than TAGGED_SIZE to be
        // unaligned. Atomic loads must be aligned.
        AsAtomicImpl::<i32>::relaxed_load_i32(Self::field_address(this, offset) as *mut i32) as u32
    }

    /// Atomically writes a field using relaxed memory ordering. Can only be used
    /// with integral types whose size is <= TAGGED_SIZE (to guarantee alignment).
    #[inline]
    pub unsafe fn relaxed_write_field_i16(this: *mut Self, offset: usize, value: i16) {
        // Pointer compression causes types larger than TAGGED_SIZE to be
        // unaligned. Atomic stores must be aligned.
        AsAtomicImpl::<i16>::relaxed_store_2(Self::field_address(this, offset) as *mut i16, value);
    }

    #[inline]
    pub unsafe fn relaxed_write_field_u32(this: *mut Self, offset: usize, value: u32) {
        // Pointer compression causes types larger than TAGGED_SIZE to be
        // unaligned. Atomic stores must be aligned.
        AsAtomicImpl::<i32>::relaxed_store_2(Self::field_address(this, offset) as *mut i32, value as i32);
    }
}

/// Returns true if obj is guaranteed to be a read-only object or a specific
/// (small) Smi. If the method returns false, we need more checks for RO space
/// objects or Smis. This can be used for a fast RO space/Smi check which are
/// objects for e.g. GC than can be exlucded for processing.
#[inline(always)]
pub unsafe fn fast_in_read_only_space_or_small_smi(obj: u32) -> bool {
    // The following assert ensures that the page size check covers all our static
    // roots. This is not strictly necessary and can be relaxed in future as the
    // most prominent static roots are anyways allocated at the beginning of the
    // first page.
    // This optimization requires contiguous compressed RO space to ensure RO
    // space is at the beginning of the cage; otherwise, objects from other spaces
    // could alias with low addresses.
    (obj as usize) < CONTIGUOUS_READ_ONLY_RESERVATION_SIZE
}

#[inline(always)]
pub unsafe fn fast_in_read_only_space_or_small_smi_maybe_object(obj: TaggedMaybeObject) -> bool {
    // This check is only valid for objects in the main cage.
    fast_in_read_only_space_or_small_smi(V8HeapCompressionSchemeImpl::<MainCage>::compress_any(obj.base.ptr()))
}

#[inline(always)]
pub unsafe fn outside_sandbox_or_in_readonly_space(obj: TaggedHeapObject) -> bool {
    outside_sandbox(obj.address())
        || MemoryChunk::sandbox_safe_in_read_only_space(MemoryChunk::from_heap_object_heap_object(obj))
}

#[inline(always)]
pub unsafe fn is_callable(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<TaggedObject, TaggedHeapObject, HeapObject, Object, (), (), (), (), (), (), false>(obj, &raw mut ho)
        && is_callable_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_callable_heap_object(obj: TaggedHeapObject) -> bool {
    Map::is_callable(HeapObject::map(obj.arrow()).arrow())
}

#[inline(always)]
pub unsafe fn is_constructor(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<TaggedObject, TaggedHeapObject, HeapObject, Object, (), (), (), (), (), (), false>(obj, &raw mut ho)
        && is_constructor_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_constructor_heap_object(obj: TaggedHeapObject) -> bool {
    Map::is_constructor(HeapObject::map(obj.arrow()).arrow())
}

#[inline(always)]
pub unsafe fn is_source_text_module_info(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<TaggedObject, TaggedHeapObject, HeapObject, Object, (), (), (), (), (), (), false>(obj, &raw mut ho)
        && is_source_text_module_info_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_source_text_module_info_heap_object(obj: TaggedHeapObject) -> bool {
    HeapObject::map(obj.arrow()).base.base.eq(get_read_only_roots().module_info_map().base.base.base)
}

#[inline(always)]
pub unsafe fn is_uint8_js_typed_array(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<TaggedObject, TaggedHeapObject, HeapObject, Object, (), (), (), (), (), (), false>(obj, &raw mut ho)
        && is_uint8_js_typed_array_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_uint8_js_typed_array_heap_object(obj: TaggedHeapObject) -> bool {
    if !is_js_typed_array_heap_object(obj) {
        return false;
    }
    let elements_kind = Map::elements_kind(HeapObject::map(obj.arrow()).arrow());
    matches!(elements_kind, ElementsKind::UINT8_ELEMENTS | ElementsKind::RAB_GSAB_UINT8_ELEMENTS)
}

#[inline(always)]
pub unsafe fn is_string_wrapper(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<TaggedObject, TaggedHeapObject, HeapObject, Object, (), (), (), (), (), (), false>(obj, &raw mut ho)
        && is_string_wrapper_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_string_wrapper_heap_object(obj: TaggedHeapObject) -> bool {
    is_js_primitive_wrapper_heap_object(obj)
        && is_string(
            JSPrimitiveWrapper::value(
                cast::<TaggedHeapObject, Tagged<JSPrimitiveWrapper>, JSPrimitiveWrapper, HeapObject>(obj).arrow(),
            )
            .base,
        )
}

#[inline(always)]
pub unsafe fn is_boolean_wrapper(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<TaggedObject, TaggedHeapObject, HeapObject, Object, (), (), (), (), (), (), false>(obj, &raw mut ho)
        && is_boolean_wrapper_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_boolean_wrapper_heap_object(obj: TaggedHeapObject) -> bool {
    is_js_primitive_wrapper_heap_object(obj)
        && is_boolean(
            JSPrimitiveWrapper::value(
                cast::<TaggedHeapObject, Tagged<JSPrimitiveWrapper>, JSPrimitiveWrapper, HeapObject>(obj).arrow(),
            )
            .base,
        )
}

#[inline(always)]
pub unsafe fn is_number_wrapper(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<TaggedObject, TaggedHeapObject, HeapObject, Object, (), (), (), (), (), (), false>(obj, &raw mut ho)
        && is_number_wrapper_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_number_wrapper_heap_object(obj: TaggedHeapObject) -> bool {
    is_js_primitive_wrapper_heap_object(obj)
        && is_number(
            JSPrimitiveWrapper::value(
                cast::<TaggedHeapObject, Tagged<JSPrimitiveWrapper>, JSPrimitiveWrapper, HeapObject>(obj).arrow(),
            )
            .base,
        )
}

#[inline(always)]
pub unsafe fn is_bigint_wrapper(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<TaggedObject, TaggedHeapObject, HeapObject, Object, (), (), (), (), (), (), false>(obj, &raw mut ho)
        && is_bigint_wrapper_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_bigint_wrapper_heap_object(obj: TaggedHeapObject) -> bool {
    is_js_primitive_wrapper_heap_object(obj)
        && is_bigint(
            JSPrimitiveWrapper::value(
                cast::<TaggedHeapObject, Tagged<JSPrimitiveWrapper>, JSPrimitiveWrapper, HeapObject>(obj).arrow(),
            )
            .base,
        )
}

#[inline(always)]
pub unsafe fn is_symbol_wrapper(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<TaggedObject, TaggedHeapObject, HeapObject, Object, (), (), (), (), (), (), false>(obj, &raw mut ho)
        && is_symbol_wrapper_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_symbol_wrapper_heap_object(obj: TaggedHeapObject) -> bool {
    is_js_primitive_wrapper_heap_object(obj)
        && is_symbol(
            JSPrimitiveWrapper::value(
                cast::<TaggedHeapObject, Tagged<JSPrimitiveWrapper>, JSPrimitiveWrapper, HeapObject>(obj).arrow(),
            )
            .base,
        )
}

#[inline(always)]
pub unsafe fn is_string_set(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<TaggedObject, TaggedHeapObject, HeapObject, Object, (), (), (), (), (), (), false>(obj, &raw mut ho)
        && is_string_set_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_string_set_heap_object(obj: TaggedHeapObject) -> bool { is_hash_table(obj) }

impl Object {
    /// https://tc39.es/ecma262/#sec-isarray.  NOT to be confused with %_IsArray.
    #[inline(always)]
    pub unsafe fn is_array(object: DirectHandle<Self>) -> Maybe<bool> {
        if is_smi_object(object.deref_object()) {
            return just_move::<bool>(false);
        }
        let heap_object = cast::<DirectHandle<Self>, DirectHandle<HeapObject>, HeapObject, Self>(object);
        if is_js_array_heap_object(heap_object.deref_heap_object()) {
            return just_move::<bool>(true);
        }
        if !is_js_proxy_heap_object(heap_object.deref_heap_object()) {
            return just_move::<bool>(false);
        }
        JSProxy::is_array(cast::<DirectHandle<Self>, DirectHandle<JSProxy>, JSProxy, Self>(object))
    }
}

#[inline(always)]
pub unsafe fn is_undetectable(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<TaggedObject, TaggedHeapObject, HeapObject, Object, (), (), (), (), (), (), false>(obj, &raw mut ho)
        && is_undetectable_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_undetectable_heap_object(obj: TaggedHeapObject) -> bool {
    Map::is_undetectable(HeapObject::map(obj.arrow()).arrow())
}

#[inline(always)]
pub unsafe fn is_access_check_needed(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<TaggedObject, TaggedHeapObject, HeapObject, Object, (), (), (), (), (), (), false>(obj, &raw mut ho)
        && is_access_check_needed_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_access_check_needed_heap_object(obj: TaggedHeapObject) -> bool {
    if is_js_global_proxy_heap_object(obj) {
        let proxy = cast::<TaggedHeapObject, Tagged<JSGlobalProxy>, JSGlobalProxy, HeapObject>(obj);
        let isolate = Isolate::Current();
        // TODO(ishell): compare security tokens here in order to allow ICs to
        // take fast paths for cross context accesses.
        let global = Context::global_object(Isolate::context(isolate).arrow());
        return JSGlobalProxy::is_detached_from(proxy.arrow(), global);
    }
    Map::is_access_check_needed(HeapObject::map(obj.arrow()).arrow())
}

impl Object {
    /// ES6 section 7.1.5 ToIntegerOrInfinity
    #[inline]
    pub unsafe fn integer_value_direct_handle(isolate: *mut Isolate, mut input: DirectHandle<Self>) -> Maybe<f64> {
        if !Self::convert_to_number_direct_handle(isolate, input).to_object(&raw mut input) {
            return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
        }
        if is_smi_object(input.deref_object()) {
            return just_move::<f64>(cast::<TaggedObject, TaggedSmi, Smi, Self>(input.deref_object()).value() as f64);
        }
        just_move::<f64>(double_to_integer(HeapNumber::value(
            cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Self>(input.deref_object()).arrow(),
        )))
    }

    #[inline]
    pub unsafe fn integer_value_handle(isolate: *mut Isolate, mut input: Handle<Self>) -> Maybe<f64> {
        if !Self::convert_to_number_handle(isolate, input).to_object(&raw mut input) {
            return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
        }
        if is_smi_object(input.deref_object()) {
            return just_move::<f64>(cast::<TaggedObject, TaggedSmi, Smi, Self>(input.deref_object()).value() as f64);
        }
        just_move::<f64>(double_to_integer(HeapNumber::value(
            cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Self>(input.deref_object()).arrow(),
        )))
    }

    /// A part of SameValue which handles Number vs. Number case.
    /// Treats NaN == NaN and +0 != -0.
    #[inline]
    pub unsafe fn same_number_value(value1: f64, value2: f64) -> bool {
        // Compare values bitwise, to cover -0 being different from 0 -- we'd need to
        // look at sign bits anyway if we'd done a double comparison, so we may as
        // well compare bitwise immediately.
        let value1_bits = bit_cast::<f64, usize>(&raw const value1);
        let value2_bits = bit_cast::<f64, usize>(&raw const value2);
        if value1_bits == value2_bits {
            return true;
        }
        // same_number_value(NaN, NaN) is true even for NaNs with different bit
        // representations.
        isnan_f64(value1) && isnan_f64(value2)
    }
}

#[inline(always)]
pub unsafe fn is_nan(obj: TaggedObject) -> bool {
    is_heap_number(obj)
        && isnan_f64(HeapNumber::value(cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(obj).arrow()))
}

#[inline(always)]
pub unsafe fn is_minus_zero(obj: TaggedObject) -> bool {
    is_heap_number(obj)
        && conversions::is_minus_zero(HeapNumber::value(
            cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(obj).arrow(),
        ))
}

impl Object {
    #[inline]
    pub unsafe fn filter_key(obj: TaggedObject, filter: PropertyFilter) -> bool {
        if filter == PRIVATE_NAMES_ONLY {
            if !is_symbol(obj) {
                return true;
            }
            return !Symbol::is_any_private_name(cast::<TaggedObject, Tagged<Symbol>, Symbol, Self>(obj).arrow());
        } else if is_symbol(obj) {
            if (filter & SKIP_SYMBOLS) as i32 != 0 {
                return true;
            }
            if Symbol::is_any_private(cast::<TaggedObject, Tagged<Symbol>, Symbol, Self>(obj).arrow()) {
                return true;
            }
        } else if (filter & SKIP_STRINGS) as i32 != 0 {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn optimal_representation(obj: TaggedObject) -> Representation {
        if is_smi_object(obj) {
            return Representation::smi();
        }
        let heap_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Self>(obj);
        if is_uninitialized_hole_tagged(heap_object) {
            return Representation::none();
        }
        if is_heap_number_heap_object(heap_object) {
            return Representation::double();
        }
        Representation::heap_object()
    }

    #[inline]
    pub unsafe fn optimal_elements_kind(obj: TaggedObject) -> ElementsKind {
        if is_smi_object(obj) {
            return ElementsKind::PACKED_SMI_ELEMENTS;
        }
        let heap_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Self>(obj);
        if is_heap_number_heap_object(heap_object) {
            return ElementsKind::PACKED_DOUBLE_ELEMENTS;
        }
        // if (is_uninitialized_hole(heap_object)) {
        //   return PACKED_SMI_ELEMENTS;
        // }

        if is_undefined(heap_object) {
            return ElementsKind::HOLEY_DOUBLE_ELEMENTS;
        }
        ElementsKind::PACKED_ELEMENTS
    }

    /// If {allow_coercion} is true, then a Smi will be considered to fit
    /// a Double representation, since it can be converted to a HeapNumber
    /// and stored.
    #[inline]
    pub unsafe fn fits_representation(obj: TaggedObject, representation: Representation, allow_coercion: bool) -> bool {
        if representation.is_smi() {
            return is_smi_object(obj);
        } else if representation.is_double() {
            return if allow_coercion { is_number(obj) } else { is_heap_number(obj) };
        } else if representation.is_heap_object() {
            return is_heap_object(obj);
        } else if representation.is_none() {
            return false;
        }
        true
    }

    // TODO(b/42203211): ToObject, ToString and other conversion methods are
    // templatized by the handle type and by the object type, so that passing a
    // Handle<T> is not ambiguous when T is a subtype of Object (it could be
    // implicitly converted both to Handle<Object> and to DirectHandle<Object>).
    // Here, T should be a subtype of Object, which is enforced by the last
    // template argument and the similar restriction on Handle's constructor. When
    // the migration to DirectHandle is complete, these functions can again accept
    // simply a DirectHandle<Object>.

    /// ES6 section 7.1.13 ToObject
    /// Convert to a JSObject if needed.
    /// native_context is used when creating wrapper object.
    ///
    /// Passing a non-null method_name allows us to give a more informative
    /// error message for those cases where ToObject is being called on
    /// the receiver of a built-in method.
    #[inline]
    pub unsafe fn to_object_object_direct_handle(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<JSReceiver> {
        if is_js_receiver(object.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(cast::<
                DirectHandle<Self>,
                DirectHandle<JSReceiver>,
                JSReceiver,
                Self,
            >(object));
        }
        MaybeDirectHandle::from_maybe_handle(Self::to_object_impl(isolate, object, method_name))
    }

    #[inline]
    pub unsafe fn to_object_object_handle(
        isolate: *mut Isolate,
        object: Handle<Self>,
        method_name: *const i8,
    ) -> MaybeHandle<JSReceiver> {
        if is_js_receiver(object.deref_object()) {
            return MaybeHandle::from_handle::<JSReceiver>(cast::<Handle<Self>, Handle<JSReceiver>, JSReceiver, Self>(
                object,
            ));
        }
        Self::to_object_impl(isolate, DirectHandle::<Self>::from_handle(object), method_name)
    }

    #[inline]
    pub unsafe fn to_object<T: Copy>(
        isolate: *mut Isolate,
        object: DirectHandle<T>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<JSReceiver>
    where
        DirectHandle<Self>: New<DirectHandle<T>, T>,
    {
        if is_js_receiver_heap_object(object.deref().base) {
            return MaybeDirectHandle::from_direct_handle(cast::<
                DirectHandle<T>,
                DirectHandle<JSReceiver>,
                JSReceiver,
                T,
            >(object));
        }
        MaybeDirectHandle::from_maybe_handle(Self::to_object_impl(
            isolate,
            <DirectHandle<Self> as New<DirectHandle<T>, T>>::new(object),
            method_name,
        ))
    }

    /// ES6 section 7.1.12 ToString
    #[inline]
    pub unsafe fn to_string<T: Copy>(isolate: *mut Isolate, input: Handle<T>) -> MaybeHandle<String> {
        if is_string_heap_object(input.deref().base) {
            return MaybeHandle::from_handle::<String>(cast::<Handle<T>, Handle<String>, String, T>(input));
        }
        Self::convert_to_string_handle(isolate, cast::<Handle<T>, Handle<Self>, Self, T>(input))
    }

    pub unsafe fn wrap_for_read<IsolateT: Copy, T: Copy, const ALLOCATION_TYPE: u8>(
        isolate: *mut IsolateT,
        object: Handle<UnionHeapNumberBigInt>,
        representation: Representation,
    ) -> Handle<UnionHeapNumberBigInt>
    where
        T: AllocateRaw,
        FactoryBase<T>: ReadOnlyRoots + factory_base::Isolate<IsolateT>,
        *const HeapNumber: Handle_3<IsolateT, HeapNumber>,
        IsolateT: Factory<T>,
    {
        if !representation.is_double() {
            return object;
        }
        Handle::from_handle::<HeapNumber>(FactoryBase::<T>::new_heap_number_from_bits::<ALLOCATION_TYPE, IsolateT>(
            <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            HeapNumber::value_as_bits(
                cast::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                    Tagged<HeapNumber>,
                    HeapNumber,
                    UnionHeapNumberBigInt,
                >(object.deref_3())
                .arrow(),
            ),
        ))
    }

    /// ECMA-262 9.2.
    pub unsafe fn boolean_value<IsolateT: Copy>(obj: TaggedObject, isolate: *mut IsolateT) -> bool {
        if is_smi_object(obj) {
            return Smi::to_int(obj) != 0;
        }
        if is_boolean(obj) {
            return is_true_object(obj);
        }
        if is_null_or_undefined(obj) {
            return false;
        }
        if is_undetectable(obj) {
            // Undetectable object is false.
            return false;
        }
        if is_string(obj) {
            return String::length(cast::<TaggedObject, Tagged<String>, String, Self>(obj).arrow()) != 0;
        }
        if is_heap_number(obj) {
            return double_to_boolean(HeapNumber::value(
                cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Self>(obj).arrow(),
            ));
        }
        if is_bigint(obj) {
            return BigInt::to_boolean(cast::<TaggedObject, Tagged<BigInt>, BigInt, Self>(obj).arrow());
        }
        true
    }

    #[inline]
    pub unsafe fn to_object_js_any_direct_handle(
        isolate: *mut Isolate,
        object: DirectHandle<UnionHeapNumberBigInt>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<JSReceiver> {
        if is_js_receiver(object.deref_3().base) {
            return MaybeDirectHandle::from_direct_handle(cast::<
                DirectHandle<UnionHeapNumberBigInt>,
                DirectHandle<JSReceiver>,
                JSReceiver,
                UnionHeapNumberBigInt,
            >(object));
        }
        MaybeDirectHandle::from_maybe_handle(Self::to_object_impl(
            isolate,
            DirectHandle::<Self>::from_direct_handle_js_any(object),
            method_name,
        ))
    }

    #[inline]
    pub unsafe fn to_object_js_any_handle(
        isolate: *mut Isolate,
        object: Handle<UnionHeapNumberBigInt>,
        method_name: *const i8,
    ) -> MaybeHandle<JSReceiver> {
        if is_js_receiver(object.deref_3().base) {
            return MaybeHandle::from_handle::<JSReceiver>(cast::<
                Handle<UnionHeapNumberBigInt>,
                Handle<JSReceiver>,
                JSReceiver,
                UnionHeapNumberBigInt,
            >(object));
        }
        Self::to_object_impl(isolate, DirectHandle::<Self>::from_handle_js_any(object), method_name)
    }

    /// ES6 section 7.1.14 ToPropertyKey
    #[inline]
    pub unsafe fn to_name_direct_handle(isolate: *mut Isolate, input: DirectHandle<Self>) -> MaybeDirectHandle<Name> {
        if is_name(input.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(cast::<DirectHandle<Self>, DirectHandle<Name>, Name, Self>(
                input,
            ));
        }
        Self::convert_to_name_direct_handle(isolate, input)
    }

    #[inline]
    pub unsafe fn to_name_handle(isolate: *mut Isolate, input: Handle<Self>) -> MaybeHandle<Name> {
        if is_name(input.deref_object()) {
            return MaybeHandle::from_handle::<Name>(cast::<Handle<Self>, Handle<Name>, Name, Self>(input));
        }
        Self::convert_to_name_handle(isolate, input)
    }

    /// ES6 section 7.1.14 ToPropertyKey
    #[inline]
    pub unsafe fn to_property_key(isolate: *mut Isolate, value: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        if is_smi_object(value.deref_object())
            || is_name_heap_object(cast::<TaggedObject, TaggedHeapObject, HeapObject, Self>(value.deref_object()))
        {
            return MaybeDirectHandle::from_direct_handle(value);
        }
        Self::convert_to_property_key_direct_handle(isolate, value)
    }

    /// ES6 section 7.1.1 ToPrimitive
    #[inline]
    pub unsafe fn to_primitive_js_receiver(
        isolate: *mut Isolate,
        input: DirectHandle<JSReceiver>,
        hint: ToPrimitiveHint,
    ) -> MaybeDirectHandle<Self> {
        if is_primitive(TaggedObject::from_tagged_impl(input.deref().base.base)) {
            return MaybeDirectHandle::<Self>::from_direct_handle_js_receiver(input);
        }
        JSReceiver::to_primitive_direct_handle(
            isolate,
            cast::<DirectHandle<JSReceiver>, DirectHandle<JSReceiver>, JSReceiver, JSReceiver>(input),
            hint,
        )
    }

    #[inline]
    pub unsafe fn to_primitive_object_direct_handle(
        isolate: *mut Isolate,
        input: DirectHandle<Self>,
        hint: ToPrimitiveHint,
    ) -> MaybeDirectHandle<Self> {
        if is_primitive(input.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(input);
        }
        JSReceiver::to_primitive_direct_handle(
            isolate,
            cast::<DirectHandle<Self>, DirectHandle<JSReceiver>, JSReceiver, Self>(input),
            hint,
        )
    }

    #[inline]
    pub unsafe fn to_primitive_object_handle(
        isolate: *mut Isolate,
        input: Handle<Self>,
        hint: ToPrimitiveHint,
    ) -> MaybeHandle<Self> {
        if is_primitive(input.deref_object()) {
            return MaybeHandle::from_handle::<Self>(input);
        }
        JSReceiver::to_primitive_handle(
            isolate,
            cast::<Handle<Self>, Handle<JSReceiver>, JSReceiver, Self>(input),
            hint,
        )
    }

    /// ES6 section 7.1.3 ToNumber
    #[inline]
    pub unsafe fn to_number_js_primitive_wrapper(
        isolate: *mut Isolate,
        input: Handle<JSPrimitiveWrapper>,
    ) -> MaybeHandleNumber {
        if is_number(TaggedObject::from_tagged_impl(input.deref().base.base)) {
            // Shortcut.
            return MaybeHandleNumber::from_handle::<Union<Smi, HeapNumber>>(cast::<
                Handle<JSPrimitiveWrapper>,
                HandleHeapNumber,
                Union<Smi, HeapNumber>,
                JSPrimitiveWrapper,
            >(input));
        }
        Self::convert_to_number_handle(
            isolate,
            cast::<Handle<JSPrimitiveWrapper>, Handle<Self>, Self, JSPrimitiveWrapper>(input),
        )
    }

    #[inline]
    pub unsafe fn to_number_object_direct_handle(
        isolate: *mut Isolate,
        input: DirectHandle<Self>,
    ) -> MaybeDirectHandleNumber {
        if is_number(input.deref_object()) {
            // Shortcut.
            return MaybeDirectHandleNumber::from_direct_handle(cast::<
                DirectHandle<Self>,
                DirectHandleHeapNumber,
                Union<Smi, HeapNumber>,
                Self,
            >(input));
        }
        Self::convert_to_number_direct_handle(
            isolate,
            cast::<DirectHandle<Self>, DirectHandle<Self>, Self, Self>(input),
        )
    }

    #[inline]
    pub unsafe fn to_number_object_handle(isolate: *mut Isolate, input: Handle<Self>) -> MaybeHandleNumber {
        if is_number(input.deref_object()) {
            // Shortcut.
            return MaybeHandleNumber::from_handle::<Union<Smi, HeapNumber>>(cast::<
                Handle<Self>,
                HandleHeapNumber,
                Union<Smi, HeapNumber>,
                Self,
            >(input));
        }
        Self::convert_to_number_handle(isolate, cast::<Handle<Self>, Handle<Self>, Self, Self>(input))
    }

    #[inline]
    pub unsafe fn to_numeric_direct_handle(
        isolate: *mut Isolate,
        input: DirectHandle<Self>,
    ) -> MaybeDirectHandle<Self> {
        if is_number(input.deref_object()) || is_bigint(input.deref_object()) {
            // Shortcut.
            return MaybeDirectHandle::from_direct_handle(input);
        }
        MaybeDirectHandle::from_maybe_direct_handle::<UnionHeapNumberBigInt_4>(Self::convert_to_numeric_direct_handle(
            isolate,
            cast::<DirectHandle<Self>, DirectHandle<Self>, Self, Self>(input),
        ))
    }

    #[inline]
    pub unsafe fn to_numeric_handle(isolate: *mut Isolate, input: Handle<Self>) -> MaybeHandle<Self> {
        if is_number(input.deref_object()) || is_bigint(input.deref_object()) {
            // Shortcut.
            return MaybeHandle::from_handle::<Self>(input);
        }
        MaybeHandle::from_maybe_handle::<UnionHeapNumberBigInt_4>(Self::convert_to_numeric_handle(
            isolate,
            cast::<Handle<Self>, Handle<Self>, Self, Self>(input),
        ))
    }

    /// ES6 section 7.1.4 ToInteger
    #[inline]
    pub unsafe fn to_integer_direct_handle(
        isolate: *mut Isolate,
        input: DirectHandle<Self>,
    ) -> MaybeDirectHandleNumber {
        if is_smi_object(input.deref_object()) {
            return MaybeDirectHandleNumber::from_direct_handle_smi(cast::<
                DirectHandle<Self>,
                DirectHandle<Smi>,
                Smi,
                Self,
            >(input));
        }
        Self::convert_to_integer_direct_handle(
            isolate,
            cast::<DirectHandle<Self>, DirectHandle<Self>, Self, Self>(input),
        )
    }

    /// ES6 section 7.1.5 ToInt32
    #[inline]
    pub unsafe fn to_int32_direct_handle(isolate: *mut Isolate, input: DirectHandle<Self>) -> MaybeDirectHandleNumber {
        if is_smi_object(input.deref_object()) {
            return MaybeDirectHandleNumber::from_direct_handle_smi(cast::<
                DirectHandle<Self>,
                DirectHandle<Smi>,
                Smi,
                Self,
            >(input));
        }
        Self::convert_to_int32_direct_handle(isolate, cast::<DirectHandle<Self>, DirectHandle<Self>, Self, Self>(input))
    }

    #[inline]
    pub unsafe fn to_int32_handle(isolate: *mut Isolate, input: Handle<Self>) -> MaybeHandleNumber {
        if is_smi_object(input.deref_object()) {
            return MaybeHandleNumber::from_handle::<Smi>(cast::<Handle<Self>, Handle<Smi>, Smi, Self>(input));
        }
        Self::convert_to_int32_handle(isolate, cast::<Handle<Self>, Handle<Self>, Self, Self>(input))
    }

    /// ES6 section 7.1.6 ToUint32
    #[inline]
    pub unsafe fn to_uint32_isolate(isolate: *mut Isolate, input: DirectHandle<Self>) -> MaybeDirectHandleNumber {
        if is_smi_object(input.deref_object()) && Smi::to_int(input.deref_object()) >= 0 {
            return MaybeDirectHandleNumber::from_direct_handle_smi(cast::<
                DirectHandle<Self>,
                DirectHandle<Smi>,
                Smi,
                Self,
            >(input));
        }
        Self::convert_to_uint32_direct_handle(
            isolate,
            cast::<DirectHandle<Self>, DirectHandle<Self>, Self, Self>(input),
        )
    }

    #[inline]
    pub unsafe fn to_string_object_direct_handle(
        isolate: *mut Isolate,
        input: DirectHandle<Self>,
    ) -> MaybeDirectHandle<String> {
        if is_string(input.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(
                cast::<DirectHandle<Self>, DirectHandle<String>, String, Self>(input),
            );
        }
        Self::convert_to_string_direct_handle(
            isolate,
            cast::<DirectHandle<Self>, DirectHandle<Self>, Self, Self>(input),
        )
    }

    pub unsafe fn to_string_plain(p0: *mut Isolate, p1: usize) -> MaybeDirectHandle<String> {
        Self::to_string_object_direct_handle(p0, rt::same_bytes(p1))
    }

    #[inline]
    pub unsafe fn to_string_object_handle(isolate: *mut Isolate, input: Handle<Self>) -> MaybeHandle<String> {
        if is_string(input.deref_object()) {
            return MaybeHandle::from_handle::<String>(cast::<Handle<Self>, Handle<String>, String, Self>(input));
        }
        Self::convert_to_string_handle(isolate, cast::<Handle<Self>, Handle<Self>, Self, Self>(input))
    }

    #[inline]
    pub unsafe fn to_string_js_any_handle(
        isolate: *mut Isolate,
        input: Handle<UnionHeapNumberBigInt>,
    ) -> MaybeHandle<String> {
        if is_string(input.deref_3().base) {
            return MaybeHandle::from_handle::<String>(cast::<
                Handle<UnionHeapNumberBigInt>,
                Handle<String>,
                String,
                UnionHeapNumberBigInt,
            >(input));
        }
        Self::convert_to_string_handle(
            isolate,
            cast::<Handle<UnionHeapNumberBigInt>, Handle<Self>, Self, UnionHeapNumberBigInt>(input),
        )
    }

    /// ES6 section 7.1.15 ToLength
    #[inline]
    pub unsafe fn to_length(isolate: *mut Isolate, input: DirectHandle<Self>) -> MaybeHandle<Self> {
        if is_smi_object(input.deref_object()) {
            let value = Smi::to_int(input.deref_object()).max(0);
            return MaybeHandle::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(value), isolate));
        }
        MaybeHandle::from_maybe_handle::<Union<Smi, HeapNumber>>(Self::convert_to_length(isolate, input))
    }

    /// ES6 section 7.1.17 ToIndex
    #[inline]
    pub unsafe fn to_index_direct_handle(
        isolate: *mut Isolate,
        input: DirectHandle<Self>,
        error_index: MessageTemplate,
    ) -> MaybeDirectHandle<Self> {
        if is_smi_object(input.deref_object()) && Smi::to_int(input.deref_object()) >= 0 {
            return MaybeDirectHandle::from_direct_handle(input);
        }
        MaybeDirectHandle::from_maybe_direct_handle::<Union<Smi, HeapNumber>>(Self::convert_to_index_direct_handle(
            isolate,
            cast::<DirectHandle<Self>, DirectHandle<Self>, Self, Self>(input),
            error_index,
        ))
    }

    #[inline]
    pub unsafe fn to_index_handle(
        isolate: *mut Isolate,
        input: Handle<Self>,
        error_index: MessageTemplate,
    ) -> MaybeHandle<Self> {
        if is_smi_object(input.deref_object()) && Smi::to_int(input.deref_object()) >= 0 {
            return MaybeHandle::from_handle::<Self>(input);
        }
        MaybeHandle::from_maybe_handle::<Union<Smi, HeapNumber>>(Self::convert_to_index_handle(
            isolate,
            cast::<Handle<Self>, Handle<Self>, Self, Self>(input),
            error_index,
        ))
    }
}

impl HeapObject {
    /// JSDispatchHandles.
    ///
    /// These are references to entries in the JSDispatchTable, which contain the
    /// current code for a function.
    ///
    /// TODO(leszeks): Remove after JSFunction is ported to the new layout.
    #[inline]
    pub unsafe fn allocate_and_install_js_dispatch_handle<ObjectType: Copy>(
        host: DirectHandle<ObjectType>,
        offset: usize,
        isolate: *mut Isolate,
        parameter_count: u16,
        code: DirectHandle<Code>,
        mode: WriteBarrierMode,
    ) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        let space = Isolate::get_js_dispatch_table_space_for(
            isolate,
            Self::field_address(host.arrow().arrow().arrow() as *const Self, offset),
        );
        let handle = factory::Factory::new_js_dispatch_handle(Isolate::factory(isolate), parameter_count, code, space);
        // Use a release_store to ensure that the store of the pointer into the table
        // is not reordered after the store of the handle. Otherwise, other threads
        // may access an uninitialized table entry and crash.
        let location = Self::field_address(host.arrow().arrow().arrow() as *const Self, offset)
            as *mut StrongAlias<JSDispatchHandleAliasTag, u32>;
        AsAtomicImpl::<i32>::release_store::<
            StrongAlias<JSDispatchHandleAliasTag, u32>,
            AsAtomicImplCastHelperJSDispatchHandle,
        >(location, handle);
        WriteBarrier::for_js_dispatch_handle(host.deref().base, handle, mode);
        handle
    }

    /// Rehash the object based on the layout inferred from its map.
    pub unsafe fn rehash_based_on_map<IsolateT: Copy>(this: *mut Self, isolate: *mut IsolateT)
    where
        SwissNameDictionary: swiss_name_dictionary::Rehash<IsolateT>,
        IsolateT: AsIsolate,
    {
        match Map::instance_type(Self::map(this).arrow()) {
            instance_types::HASH_TABLE_TYPE => {
                HashTable::<ObjectHashTable, ObjectHashTableShape>::rehash::<ObjectHashTableShapeBase>(
                    cast_ptr::<Self, ObjectHashTable, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow() as *mut HashTable<ObjectHashTable, ObjectHashTableShape>,
                );
            }
            instance_types::NAME_DICTIONARY_TYPE => {
                HashTable::<NameDictionary, NameDictionaryShape>::rehash::<BaseNameDictionaryShape>(
                    cast_ptr::<Self, NameDictionary, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow()
                        as *mut HashTable<NameDictionary, NameDictionaryShape>,
                );
            }
            instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE => {
                HashTable::<NameToIndexHashTable, NameToIndexShape>::rehash::<NameToIndexShape>(
                    cast_ptr::<Self, NameToIndexHashTable, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow() as *mut HashTable<NameToIndexHashTable, NameToIndexShape>,
                );
            }
            instance_types::REGISTERED_SYMBOL_TABLE_TYPE => {
                HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::rehash::<RegisteredSymbolTableShape>(
                    cast_ptr::<Self, RegisteredSymbolTable, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow()
                        as *mut HashTable<RegisteredSymbolTable, RegisteredSymbolTableShape>,
                );
            }
            instance_types::SWISS_NAME_DICTIONARY_TYPE => {
                <SwissNameDictionary as swiss_name_dictionary::Rehash<IsolateT>>::rehash(
                    cast_ptr::<Self, SwissNameDictionary, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow(),
                    isolate,
                );
            }
            instance_types::GLOBAL_DICTIONARY_TYPE => {
                HashTable::<GlobalDictionary, GlobalDictionaryShape>::rehash::<GlobalDictionaryShape>(
                    cast_ptr::<Self, GlobalDictionary, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
                );
            }
            instance_types::NUMBER_DICTIONARY_TYPE => {
                HashTable::<NumberDictionary, NumberDictionaryShape>::rehash::<NumberDictionaryBaseShape>(
                    cast_ptr::<Self, NumberDictionary, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow() as *mut HashTable<NumberDictionary, NumberDictionaryShape>,
                );
            }
            instance_types::SIMPLE_NAME_DICTIONARY_TYPE => {
                HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::rehash::<BaseNameDictionaryShape>(
                    cast_ptr::<Self, SimpleNameDictionary, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow() as *mut HashTable<SimpleNameDictionary, SimpleNameDictionaryShape>,
                );
            }
            instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE => {
                HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::rehash::<NumberDictionaryBaseShape>(
                    cast_ptr::<Self, SimpleNumberDictionary, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow()
                        as *mut HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
                );
            }
            instance_types::DESCRIPTOR_ARRAY_TYPE => {
                DescriptorArray::sort(
                    cast_ptr::<Self, DescriptorArray, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow(),
                );
            }
            instance_types::TRANSITION_ARRAY_TYPE => {
                TransitionArray::sort(
                    cast_ptr::<Self, TransitionArray, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow(),
                    true,
                );
            }
            instance_types::SMALL_ORDERED_HASH_MAP_TYPE => {}
            instance_types::SMALL_ORDERED_HASH_SET_TYPE => {}
            instance_types::ORDERED_HASH_MAP_TYPE | instance_types::ORDERED_HASH_SET_TYPE => {
                // We'll rehash from the JSMap or JSSet referencing them.
                unreachable!();
            }
            instance_types::JS_MAP_TYPE => {
                JSMap::rehash(
                    cast_ptr::<Self, JSMap, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow(),
                    <IsolateT as AsIsolate>::as_isolate(isolate),
                );
            }
            instance_types::JS_SET_TYPE => {
                JSSet::rehash(
                    cast_ptr::<Self, JSSet, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow(),
                    <IsolateT as AsIsolate>::as_isolate(isolate),
                );
            }
            instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE => {}
            instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE | instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE => {
                // Rare case, rehash read-only space strings before they are sealed.
                Name::ensure_hash(
                    cast_ptr::<Self, String, TaggedHeapObject>(this, SourceLocation::current_if_debug()).arrow()
                        as *mut Name,
                );
            }
            _ => {
                // TODO(ishell): remove once b/326043780 is no longer an issue.
                Isolate::push_params_and_die(
                    <IsolateT as AsIsolate>::as_isolate(isolate),
                    c"unexpected instance type in RehashBasedOnMap".as_ptr(),
                    Self::ptr(this) as *mut rt::c_void,
                    Self::map(this).base.base.ptr() as *mut rt::c_void,
                    Map::instance_type(Self::map(this).arrow()) as usize as *mut rt::c_void,
                    std::ptr::null_mut::<rt::c_void>(),
                    std::ptr::null_mut::<rt::c_void>(),
                    std::ptr::null_mut::<rt::c_void>(),
                );
            }
        }
    }
}

impl JSArray {
    #[inline]
    pub unsafe fn may_have_read_only_length(js_array_map: Tagged<Map>) -> bool {
        if DescriptorArray::number_of_descriptors(Map::instance_descriptors(js_array_map.arrow()).arrow()) == 0 {
            return true;
        }
        // Fast path: "length" is the first fast property of arrays with non
        // dictionary properties. Since it's not configurable, it's guaranteed to be
        // the first in the descriptor array.
        let first = InternalIndex::new(0);
        DescriptorArray::get_details(Map::instance_descriptors(js_array_map.arrow()).arrow(), first).is_read_only()
    }

    #[inline]
    pub unsafe fn has_read_only_length(array: DirectHandle<Self>) -> bool {
        let map = HeapObject::map(array.arrow().arrow().arrow() as *const HeapObject);
        // If map guarantees that there can't be a read-only length, we are done.
        if !Self::may_have_read_only_length(map) {
            return false;
        }
        Self::has_read_only_length_slow_path(array)
    }
}

#[inline]
pub unsafe fn is_special_receiver_instance_type(instance_type: InstanceType) -> bool {
    instance_type <= instance_types::LAST_SPECIAL_RECEIVER_TYPE
}

/// This should be in objects/map-inl.h, but can't, because of a cyclic
/// dependency.
#[inline]
pub unsafe fn is_special_receiver_map(map: Tagged<Map>) -> bool {
    let result = is_special_receiver_instance_type(Map::instance_type(map.arrow()));
    result
}

#[inline]
pub unsafe fn is_custom_elements_receiver_instance_type(instance_type: InstanceType) -> bool {
    instance_type <= instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER
}

/// This should be in objects/map-inl.h, but can't, because of a cyclic
/// dependency.
#[inline]
pub unsafe fn is_custom_elements_receiver_map(map: Tagged<Map>) -> bool {
    is_custom_elements_receiver_instance_type(Map::instance_type(map.arrow()))
}

impl HeapObject {
    /// Return the write barrier mode for this. Callers of this function
    /// must be able to present a reference to an DisallowGarbageCollection
    /// object as a sign that they are not going to use this function
    /// from code that allocates and thus invalidates the returned write
    /// barrier mode.
    #[inline]
    pub unsafe fn get_write_barrier_mode(
        ret: *mut WriteBarrierModeScope,
        this: *mut Self,
        promise: PerThreadAssertScopeEmpty<false>,
    ) {
        WriteBarrier::get_write_barrier_mode_for_object(ret, TaggedHeapObject::from_heap_object(this), promise);
    }

    #[inline]
    pub unsafe fn required_alignment(space: AllocationSpace, map: Tagged<Map>) -> AllocationAlignment {
        Self::required_alignment_in_shared_space(
            StrongAlias::<InSharedSpaceTag, bool>::from_move(is_any_writable_shared_space(space)),
            map,
        )
    }

    #[inline]
    pub unsafe fn required_alignment_in_shared_space(
        in_shared_space: StrongAlias<InSharedSpaceTag, bool>,
        map: Tagged<Map>,
    ) -> AllocationAlignment {
        // TODO(v8:4153): We should think about requiring double alignment
        // in general for ByteArray, since they are used as backing store for typed
        // arrays now.
        // TODO(ishell, v8:8875): Consider using aligned allocations for BigInt.
        if *StrongAlias::<InSharedSpaceTag, bool>::to_bool(&raw const in_shared_space) {
            let instance_type = Map::instance_type(map.arrow()) as i32;
            if instance_type == instance_types::WASM_STRUCT_TYPE as i32
                || instance_type == instance_types::WASM_ARRAY_TYPE as i32
                || instance_type == instance_types::WASM_CUSTOM_MAP_TYPE as i32
            {
                // The map of a shared wasm object needs to be in the shared space.
                return AllocationAlignment::DoubleAligned;
            }
        }
        AllocationAlignment::TaggedAligned
    }

    #[inline]
    pub unsafe fn get_field_address(this: *const Self, field_offset: i32) -> usize {
        Self::field_address(this, field_offset as usize)
    }
}

impl Object {
    /// ES6 section 12.9 Relational Operators
    #[inline]
    pub unsafe fn greater_than(isolate: *mut Isolate, x: DirectHandle<Self>, y: DirectHandle<Self>) -> Maybe<bool> {
        let result = Self::compare(isolate, x, y);
        if result.is_just() {
            match Maybe::<ComparisonResult>::from_just(&raw const result) {
                ComparisonResult::GreaterThan => return just_move::<bool>(true),
                ComparisonResult::LessThan | ComparisonResult::Equal | ComparisonResult::Undefined => {
                    return just_move::<bool>(false);
                }
            }
        }
        nothing_bool()
    }

    #[inline]
    pub unsafe fn greater_than_or_equal(
        isolate: *mut Isolate,
        x: DirectHandle<Self>,
        y: DirectHandle<Self>,
    ) -> Maybe<bool> {
        let result = Self::compare(isolate, x, y);
        if result.is_just() {
            match Maybe::<ComparisonResult>::from_just(&raw const result) {
                ComparisonResult::Equal | ComparisonResult::GreaterThan => return just_move::<bool>(true),
                ComparisonResult::LessThan | ComparisonResult::Undefined => return just_move::<bool>(false),
            }
        }
        nothing_bool()
    }

    #[inline]
    pub unsafe fn less_than(isolate: *mut Isolate, x: DirectHandle<Self>, y: DirectHandle<Self>) -> Maybe<bool> {
        let result = Self::compare(isolate, x, y);
        if result.is_just() {
            match Maybe::<ComparisonResult>::from_just(&raw const result) {
                ComparisonResult::LessThan => return just_move::<bool>(true),
                ComparisonResult::Equal | ComparisonResult::GreaterThan | ComparisonResult::Undefined => {
                    return just_move::<bool>(false);
                }
            }
        }
        nothing_bool()
    }

    #[inline]
    pub unsafe fn less_than_or_equal(
        isolate: *mut Isolate,
        x: DirectHandle<Self>,
        y: DirectHandle<Self>,
    ) -> Maybe<bool> {
        let result = Self::compare(isolate, x, y);
        if result.is_just() {
            match Maybe::<ComparisonResult>::from_just(&raw const result) {
                ComparisonResult::Equal | ComparisonResult::LessThan => return just_move::<bool>(true),
                ComparisonResult::GreaterThan | ComparisonResult::Undefined => return just_move::<bool>(false),
            }
        }
        nothing_bool()
    }

    /// Returns a non-SMI for JSReceivers, but returns the hash code forp
    /// simple objects.  This avoids a double lookup in the cases where
    /// we know we will add the hash to the JSReceiver if it does not
    /// already exist.
    ///
    /// Despite its size, this needs to be inlined for performance
    /// reasons.
    #[inline]
    pub unsafe fn get_simple_hash(object: TaggedObject) -> TaggedObject {
        if is_smi_object(object) {
            return TaggedObject::from_tagged_impl(Smi::from_int(smi_hash32(Smi::to_int(object) as u32) as i32).base);
        }
        let instance_type = Map::instance_type(
            HeapObject::map(cast::<TaggedObject, TaggedHeapObject, HeapObject, Self>(object).arrow()).arrow(),
        );
        if instance_type::is_heap_number(instance_type) {
            let num = HeapNumber::value(cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Self>(object).arrow());
            if isnan_f64(num) {
                return TaggedObject::from_tagged_impl(Smi::from_int(Smi::MAX_VALUE).base);
            }
            // For values in Signed32 range, including -0 (which is considered equal
            // to 0 because collections use same_value_zero), hash the integer form to
            // match the Smi branch above.
            // Check range before conversion to avoid undefined behavior.
            let hash: u32 = if num >= MIN_INT as f64 && num <= MAX_INT as f64 && fast_i2_d(fast_d2_i(num)) == num {
                smi_hash32(fast_d2_i(num) as u32)
            } else {
                smi_hash64(double_to_uint64(num))
            };
            return TaggedObject::from_tagged_impl(Smi::from_int(hash as i32).base);
        } else if instance_type::is_name(instance_type) {
            let hash = Name::ensure_hash(cast::<TaggedObject, Tagged<Name>, Name, Self>(object).arrow());
            return TaggedObject::from_tagged_impl(Smi::from_int(hash as i32).base);
        } else if is_oddball(instance_type) {
            let hash = Name::ensure_hash(
                Oddball::to_string(cast::<TaggedObject, Tagged<Oddball>, Oddball, Self>(object).arrow()).arrow()
                    as *mut Name,
            );
            return TaggedObject::from_tagged_impl(Smi::from_int(hash as i32).base);
        } else if instance_type::is_bigint(instance_type) {
            let hash = BigInt::hash(cast::<TaggedObject, Tagged<BigInt>, BigInt, Self>(object).arrow());
            return TaggedObject::from_tagged_impl(Smi::from_int(hash as i32 & Smi::MAX_VALUE).base);
        } else if instance_type::is_shared_function_info(instance_type) {
            let hash = SharedFunctionInfo::hash(
                cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Self>(object).arrow(),
            );
            return TaggedObject::from_tagged_impl(Smi::from_int(hash as i32 & Smi::MAX_VALUE).base);
        } else if is_scope_info(instance_type) {
            let hash = ScopeInfo::hash(cast::<TaggedObject, Tagged<ScopeInfo>, ScopeInfo, Self>(object).arrow());
            return TaggedObject::from_tagged_impl(Smi::from_int(hash as i32 & Smi::MAX_VALUE).base);
        } else if is_script(instance_type) {
            let id = Script::id(cast::<TaggedObject, Tagged<Script>, Script, Self>(object).arrow());
            return TaggedObject::from_tagged_impl(Smi::from_int(smi_hash32(id as u32) as i32).base);
        } else if is_template_info(instance_type) {
            let hash =
                TemplateInfo::get_hash(cast::<TaggedObject, Tagged<TemplateInfo>, TemplateInfo, Self>(object).arrow());
            return TaggedObject::from_tagged_impl(Smi::from_int(hash as i32).base);
        }
        object
    }

    /// Returns the permanent hash code associated with this object. May return
    /// undefined if not yet created.
    #[inline]
    pub unsafe fn get_hash(obj: TaggedObject) -> TaggedObject {
        let hash = Self::get_simple_hash(obj);
        if is_smi_object(hash) {
            return hash;
        }
        // Make sure that we never cast internal objects to JSReceivers.
        check!(is_js_receiver(obj), c"IsJSReceiver(obj)");
        let receiver = cast::<TaggedObject, Tagged<JSReceiver>, JSReceiver, Self>(obj);
        JSReceiver::get_identity_hash(receiver.arrow())
    }

    /// Returns an equivalent value that's safe to share across Isolates if
    /// possible. Acts as the identity function when value->is_shared().
    #[inline]
    pub unsafe fn share_heap_object(
        isolate: *mut Isolate,
        value: Handle<HeapObject>,
        throw_if_cannot_be_shared: ShouldThrow,
    ) -> MaybeHandle<Self> {
        // Sharing values requires the RO space be shared.
        if is_shared(TaggedObject::from_tagged_impl(value.deref_heap_object().base)) {
            return MaybeHandle::from_handle::<HeapObject>(value);
        }
        Self::share_slow_handle(
            isolate,
            cast::<Handle<HeapObject>, Handle<HeapObject>, HeapObject, HeapObject>(value),
            throw_if_cannot_be_shared,
        )
    }

    #[inline]
    pub unsafe fn share_object(
        isolate: *mut Isolate,
        value: DirectHandle<Self>,
        throw_if_cannot_be_shared: ShouldThrow,
    ) -> MaybeDirectHandle<Self> {
        // Sharing values requires the RO space be shared.
        if is_shared(value.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(value);
        }
        Self::share_slow_direct_handle(
            isolate,
            cast::<DirectHandle<Self>, DirectHandle<HeapObject>, HeapObject, Self>(value),
            throw_if_cannot_be_shared,
        )
    }

    /// Whether this Object can be held weakly, i.e. whether it can be used as a
    /// key in WeakMap, as a key in WeakSet, as the target of a WeakRef, or as a
    /// target or unregister token of a FinalizationRegistry.
    /// https://tc39.es/ecma262/#sec-canbeheldweakly
    /// static
    #[inline]
    pub unsafe fn can_be_held_weakly(obj: TaggedObject) -> bool {
        if is_js_receiver(obj) {
            if (*V8_FLAGS.p()).wasm_shared.to_bool()
                && (is_wasm_struct(obj) || is_wasm_custom_map(obj) || is_wasm_array(obj))
                && HeapLayout::in_any_shared_space(cast::<TaggedObject, TaggedHeapObject, HeapObject, Self>(obj))
            {
                return false;
            }
            return true;
        }
        is_symbol(obj)
            && !Symbol::is_in_public_symbol_table(cast::<TaggedObject, Tagged<Symbol>, Symbol, Self>(obj).arrow())
    }
}

impl Relocatable {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).vptr = &raw const RELOCATABLE_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).prev = Isolate::relocatable_top(isolate);
        Isolate::set_relocatable_top(isolate, this);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const RELOCATABLE_VTABLE.0.0.slots as *const rt::Table;
        Isolate::set_relocatable_top((*this).isolate, (*this).prev);
    }
}

/// Predictably converts HeapObject or Address to uint32 by calculating
/// offset of the address in respective MemoryChunk.
#[inline]
pub unsafe fn object_address_for_hashing(object: usize) -> u32 { MemoryChunk::address_to_offset(object) }

#[inline]
pub unsafe fn make_entry_pair(
    isolate: *mut Isolate,
    index: usize,
    value: DirectHandle<Object>,
) -> DirectHandle<Object> {
    let key = DirectHandle::<Object>::from_handle_string(factory::Factory::size_to_string(
        Isolate::factory(isolate),
        index,
        true,
    ));
    let entry_storage = DirectHandle::<FixedArray>::from_handle(FactoryBase::<factory::Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
        2,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        entry_storage.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        0,
        key.deref_object(),
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        entry_storage.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        value.deref_object(),
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    DirectHandle::from_handle_js_array(factory::Factory::new_js_array_with_elements_u32(
        Isolate::factory(isolate),
        DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(entry_storage),
        ElementsKind::PACKED_ELEMENTS,
        2,
        AllocationType::Young,
    ))
}

#[inline]
pub unsafe fn make_entry_pair_object(
    isolate: *mut Isolate,
    key: DirectHandle<Object>,
    value: DirectHandle<Object>,
) -> DirectHandle<Object> {
    let entry_storage = DirectHandle::<FixedArray>::from_handle(FactoryBase::<factory::Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
        2,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        entry_storage.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        0,
        key.deref_object(),
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        entry_storage.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        1,
        value.deref_object(),
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    DirectHandle::from_handle_js_array(factory::Factory::new_js_array_with_elements_u32(
        Isolate::factory(isolate),
        DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(entry_storage),
        ElementsKind::PACKED_ELEMENTS,
        2,
        AllocationType::Young,
    ))
}

/// TODO(mythria): Move this to a better place.
pub unsafe fn get_should_throw(isolate: *mut Isolate, should_throw: Maybe<ShouldThrow>) -> ShouldThrow {
    if should_throw.is_just() {
        return Maybe::<ShouldThrow>::from_just(&raw const should_throw);
    }
    let mut mode = ScopeInfo::language_mode(Context::scope_info(Isolate::context(isolate).arrow()).arrow());
    if matches!(mode, LanguageMode::Strict) {
        return ShouldThrow::ThrowOnError;
    }
    {
        rt::local!(it = StackFrameIterator::construct_with_t(isolate, Isolate::thread_local_top(isolate)));
        'outer: while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
            'next: {
                if !StackFrame::is_javascript(StackFrameIterator::frame(it)) {
                    break 'next;
                }
                // Get the language mode from closure.
                let js_frame = StackFrameIterator::frame(it) as *mut JavaScriptFrame;
                rt::scoped!(
                    VectorSharedFunctionInfoTaggedAllocator,
                    functions = VectorSharedFunctionInfoTaggedAllocator::new()
                );
                ((**(js_frame as *const *const JavaScriptFrameVtable)).get_functions)(js_frame, &raw mut functions);
                let closure_language_mode = SharedFunctionInfo::language_mode(
                    (*VectorSharedFunctionInfoTaggedAllocator::back(&raw mut functions)).arrow(),
                );
                if closure_language_mode as u8 > mode as u8 {
                    mode = closure_language_mode;
                }
                break 'outer;
            }
            StackFrameIterator::advance(it);
        }
    }
    if is_sloppy(mode) { ShouldThrow::DontThrow } else { ShouldThrow::ThrowOnError }
}

/// (Returns false whenever {result} is kUndefined.)
pub unsafe fn comparison_result_to_bool(op: Operation, result: ComparisonResult) -> bool {
    match op {
        Operation::LessThan => return matches!(result, ComparisonResult::LessThan),
        Operation::LessThanOrEqual => return matches!(result, ComparisonResult::LessThan | ComparisonResult::Equal),
        Operation::GreaterThan => return matches!(result, ComparisonResult::GreaterThan),
        Operation::GreaterThanOrEqual => {
            return matches!(result, ComparisonResult::GreaterThan | ComparisonResult::Equal);
        }
        _ => {}
    }
    unreachable!()
}

pub unsafe fn to_string(ret: *mut basic_string<i8>, instance_type: InstanceType) {
    if is_js_api_object(instance_type) {
        rt::object!(ss = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"[api object] ".as_ptr(),
            ),
            instance_type as i16 as i32 - crate::instance_types::api::kFirstJSApiObjectType,
        );
        basic_stringstream::str(ret, ss);
        return;
    }
    match instance_type {
        instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::SEQ_TWO_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"SEQ_TWO_BYTE_STRING_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CONS_TWO_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"CONS_TWO_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::SLICED_TWO_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"SLICED_TWO_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::THIN_TWO_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"THIN_TWO_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::SEQ_ONE_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"SEQ_ONE_BYTE_STRING_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CONS_ONE_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"CONS_ONE_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::SLICED_ONE_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"SLICED_ONE_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::THIN_ONE_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"THIN_ONE_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"SHARED_SEQ_TWO_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"SHARED_SEQ_ONE_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::SYMBOL_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"SYMBOL_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::BIG_INT_BASE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"BIG_INT_BASE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::HEAP_NUMBER_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"HEAP_NUMBER_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ODDBALL_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"ODDBALL_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"PROMISE_FULFILL_REACTION_JOB_TASK_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"PROMISE_REJECT_REACTION_JOB_TASK_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::ASYNC_RESUME_TASK_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"ASYNC_RESUME_TASK_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CALLABLE_TASK_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"CALLABLE_TASK_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CALLBACK_TASK_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"CALLBACK_TASK_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::LOAD_HANDLER_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"LOAD_HANDLER_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::STORE_HANDLER_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"STORE_HANDLER_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ACCESS_CHECK_INFO_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"ACCESS_CHECK_INFO_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ACCESSOR_PAIR_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"ACCESSOR_PAIR_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"ALIASED_ARGUMENTS_ENTRY_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"ARRAY_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::ASYNC_GENERATOR_REQUEST_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"ASYNC_GENERATOR_REQUEST_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::BREAK_POINT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"BREAK_POINT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::BREAK_POINT_INFO_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"BREAK_POINT_INFO_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::BYTECODE_WRAPPER_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"BYTECODE_WRAPPER_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CALL_SITE_INFO_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"CALL_SITE_INFO_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CLASS_BOILERPLATE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"CLASS_BOILERPLATE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CLASS_POSITIONS_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"CLASS_POSITIONS_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CODE_WRAPPER_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"CODE_WRAPPER_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"DEBUG_SCRIPT_SCOPE_INFO_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::ENUM_CACHE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"ENUM_CACHE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ERROR_STACK_DATA_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"ERROR_STACK_DATA_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FEEDBACK_CELL_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"FEEDBACK_CELL_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"FOR_IN_ENUMERATOR_HOLDER_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"FUNCTION_TEMPLATE_RARE_DATA_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::MODULE_REQUEST_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"MODULE_REQUEST_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PROMISE_CAPABILITY_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"PROMISE_CAPABILITY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PROMISE_REACTION_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"PROMISE_REACTION_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"PROPERTY_DESCRIPTOR_OBJECT_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::PROTOTYPE_INFO_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"PROTOTYPE_INFO_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"PROTOTYPE_SHARED_CLOSURE_INFO_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"REG_EXP_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::REG_EXP_DATA_WRAPPER_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"REG_EXP_DATA_WRAPPER_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::SCRIPT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"SCRIPT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SCRIPT_OR_MODULE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"SCRIPT_OR_MODULE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::STACK_FRAME_INFO_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"STACK_FRAME_INFO_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::STACK_TRACE_INFO_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"STACK_TRACE_INFO_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"TEMPLATE_OBJECT_DESCRIPTION_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::TUPLE2_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"TUPLE2_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_EXCEPTION_TAG_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WASM_EXCEPTION_TAG_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::REG_EXP_DATA_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"REG_EXP_DATA_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ATOM_REG_EXP_DATA_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"ATOM_REG_EXP_DATA_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::IR_REG_EXP_DATA_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"IR_REG_EXP_DATA_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_FUNCTION_DATA_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WASM_FUNCTION_DATA_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_CAPI_FUNCTION_DATA_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"WASM_CAPI_FUNCTION_DATA_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"WASM_EXPORTED_FUNCTION_DATA_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::BYTECODE_ARRAY_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"BYTECODE_ARRAY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CODE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"CODE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::DEBUG_INFO_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"DEBUG_INFO_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::INTERPRETER_DATA_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"INTERPRETER_DATA_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_DISPATCH_TABLE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WASM_DISPATCH_TABLE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_INTERNAL_FUNCTION_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"WASM_INTERNAL_FUNCTION_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::WASM_SUSPENDER_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"WASM_SUSPENDER_OBJECT_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"WASM_TRUSTED_INSTANCE_DATA_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::PROTECTED_FIXED_ARRAY_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"PROTECTED_FIXED_ARRAY_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"PROTECTED_WEAK_FIXED_ARRAY_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::TRUSTED_BYTE_ARRAY_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"TRUSTED_BYTE_ARRAY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TRUSTED_FIXED_ARRAY_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"TRUSTED_FIXED_ARRAY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"TRUSTED_WEAK_FIXED_ARRAY_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::INSTRUCTION_STREAM_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"INSTRUCTION_STREAM_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"SHARED_FUNCTION_INFO_WRAPPER_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::TRUSTED_FOREIGN_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"TRUSTED_FOREIGN_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::WASM_IMPORT_DATA_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WASM_IMPORT_DATA_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::MAP_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"MAP_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_CUSTOM_MAP_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WASM_CUSTOM_MAP_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FOREIGN_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"FOREIGN_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FIXED_ARRAY_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"FIXED_ARRAY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::HASH_TABLE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"HASH_TABLE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::EPHEMERON_HASH_TABLE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"EPHEMERON_HASH_TABLE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::GLOBAL_DICTIONARY_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"GLOBAL_DICTIONARY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::NAME_DICTIONARY_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"NAME_DICTIONARY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"NAME_TO_INDEX_HASH_TABLE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::NUMBER_DICTIONARY_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"NUMBER_DICTIONARY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::REGISTERED_SYMBOL_TABLE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"REGISTERED_SYMBOL_TABLE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::SIMPLE_NAME_DICTIONARY_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"SIMPLE_NAME_DICTIONARY_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"SIMPLE_NUMBER_DICTIONARY_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::ORDERED_HASH_MAP_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"ORDERED_HASH_MAP_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ORDERED_HASH_SET_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"ORDERED_HASH_SET_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ORDERED_NAME_DICTIONARY_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"ORDERED_NAME_DICTIONARY_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::WEAK_FIXED_ARRAY_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WEAK_FIXED_ARRAY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TRANSITION_ARRAY_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"TRANSITION_ARRAY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::BYTE_ARRAY_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"BYTE_ARRAY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"CLOSURE_FEEDBACK_CELL_ARRAY_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::FIXED_DOUBLE_ARRAY_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"FIXED_DOUBLE_ARRAY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"OBJECT_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::REG_EXP_MATCH_INFO_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"REG_EXP_MATCH_INFO_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"SLOPPY_ARGUMENTS_ELEMENTS_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::AWAIT_CONTEXT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"AWAIT_CONTEXT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::BLOCK_CONTEXT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"BLOCK_CONTEXT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CATCH_CONTEXT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"CATCH_CONTEXT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::DEBUG_EVALUATE_CONTEXT_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"DEBUG_EVALUATE_CONTEXT_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::EVAL_CONTEXT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"EVAL_CONTEXT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FUNCTION_CONTEXT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"FUNCTION_CONTEXT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::MODULE_CONTEXT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"MODULE_CONTEXT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::NATIVE_CONTEXT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"NATIVE_CONTEXT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SCRIPT_CONTEXT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"SCRIPT_CONTEXT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WITH_CONTEXT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WITH_CONTEXT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"TURBOSHAFT_FLOAT64_SET_TYPE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"TURBOSHAFT_WORD32_RANGE_TYPE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"TURBOSHAFT_WORD32_SET_TYPE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"TURBOSHAFT_WORD64_RANGE_TYPE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"TURBOSHAFT_WORD64_SET_TYPE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::TURBOFAN_BITSET_TYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"TURBOFAN_BITSET_TYPE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"TURBOFAN_HEAP_CONSTANT_TYPE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::TURBOFAN_RANGE_TYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"TURBOFAN_RANGE_TYPE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::TURBOFAN_UNION_TYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"TURBOFAN_UNION_TYPE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SMALL_ORDERED_HASH_MAP_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"SMALL_ORDERED_HASH_MAP_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::SMALL_ORDERED_HASH_SET_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"SMALL_ORDERED_HASH_SET_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"SMALL_ORDERED_NAME_DICTIONARY_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::FUNCTION_TEMPLATE_INFO_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"FUNCTION_TEMPLATE_INFO_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::OBJECT_TEMPLATE_INFO_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"OBJECT_TEMPLATE_INFO_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::DICTIONARY_TEMPLATE_INFO_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"DICTIONARY_TEMPLATE_INFO_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::SOURCE_TEXT_MODULE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"SOURCE_TEXT_MODULE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SYNTHETIC_MODULE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"SYNTHETIC_MODULE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ACCESSOR_INFO_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"ACCESSOR_INFO_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ALLOCATION_SITE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"ALLOCATION_SITE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ARRAY_LIST_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"ARRAY_LIST_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CELL_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"CELL_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CONTEXT_CELL_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"CONTEXT_CELL_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::COVERAGE_INFO_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"COVERAGE_INFO_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CPP_GCMANAGED_BASE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"CPP_GCMANAGED_BASE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"CPP_HEAP_EXTERNAL_OBJECT_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::DESCRIPTOR_ARRAY_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"DESCRIPTOR_ARRAY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::DOUBLE_STRING_CACHE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"DOUBLE_STRING_CACHE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::EMBEDDER_DATA_ARRAY_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"EMBEDDER_DATA_ARRAY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FEEDBACK_METADATA_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"FEEDBACK_METADATA_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FEEDBACK_VECTOR_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"FEEDBACK_VECTOR_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FILLER_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"FILLER_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::FREE_SPACE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"FREE_SPACE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::HASH_SEED_WRAPPER_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"HASH_SEED_WRAPPER_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::HOLE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"HOLE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::INTERCEPTOR_INFO_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"INTERCEPTOR_INFO_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::MEGA_DOM_HANDLER_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"MEGA_DOM_HANDLER_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::PREPARSE_DATA_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"PREPARSE_DATA_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PROPERTY_ARRAY_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"PROPERTY_ARRAY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::PROPERTY_CELL_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"PROPERTY_CELL_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SCOPE_INFO_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"SCOPE_INFO_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SCRIPT_CONTEXT_TABLE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"SCRIPT_CONTEXT_TABLE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::SHARED_FUNCTION_INFO_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"SHARED_FUNCTION_INFO_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::SORT_STATE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"SORT_STATE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::SWISS_NAME_DICTIONARY_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"SWISS_NAME_DICTIONARY_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"UNINITIALIZED_HEAP_NUMBER_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::WASM_CONTINUATION_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"WASM_CONTINUATION_OBJECT_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::WASM_FAST_API_CALL_DATA_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"WASM_FAST_API_CALL_DATA_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::WASM_FUNC_REF_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WASM_FUNC_REF_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_NULL_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WASM_NULL_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_RESUME_DATA_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WASM_RESUME_DATA_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_STACK_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WASM_STACK_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_STRING_VIEW_ITER_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"WASM_STRING_VIEW_ITER_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::WASM_TYPE_INFO_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WASM_TYPE_INFO_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WEAK_ARRAY_LIST_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WEAK_ARRAY_LIST_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WEAK_CELL_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WEAK_CELL_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_ARRAY_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WASM_ARRAY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_STRUCT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WASM_STRUCT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_PROXY_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_PROXY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_MODULE_NAMESPACE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_MODULE_NAMESPACE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_DEFERRED_MODULE_NAMESPACE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_GLOBAL_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_GLOBAL_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_GLOBAL_PROXY_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_GLOBAL_PROXY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_SPECIAL_API_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_SPECIAL_API_OBJECT_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_PRIMITIVE_WRAPPER_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_PRIMITIVE_WRAPPER_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_API_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_API_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_LAST_DUMMY_API_OBJECT_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_DATA_VIEW_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_DATA_VIEW_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_RAB_GSAB_DATA_VIEW_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_TYPED_ARRAY_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_TYPED_ARRAY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_DETACHED_TYPED_ARRAY_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_DETACHED_TYPED_ARRAY_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_ARRAY_BUFFER_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_ARRAY_BUFFER_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_FUNCTION_WITH_PROTOTYPE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_ARRAY_CONSTRUCTOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_PROMISE_CONSTRUCTOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_PROMISE_CONSTRUCTOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_REG_EXP_CONSTRUCTOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_CLASS_CONSTRUCTOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_CLASS_CONSTRUCTOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_BOUND_FUNCTION_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_BOUND_FUNCTION_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_WRAPPED_FUNCTION_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_WRAPPED_FUNCTION_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_ARRAY_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_ITERATOR_PROTOTYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_MAP_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_OBJECT_PROTOTYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_OBJECT_PROTOTYPE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_PROMISE_PROTOTYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_PROMISE_PROTOTYPE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_REG_EXP_PROTOTYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_REG_EXP_PROTOTYPE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_SET_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_SET_PROTOTYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_SET_PROTOTYPE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_STRING_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_TYPED_ARRAY_PROTOTYPE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_ITERATOR_CONCAT_HELPER_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_ITERATOR_DROP_HELPER_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_ITERATOR_DROP_HELPER_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_ITERATOR_FILTER_HELPER_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_ITERATOR_FILTER_HELPER_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_ITERATOR_FLAT_MAP_HELPER_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_ITERATOR_MAP_HELPER_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_ITERATOR_MAP_HELPER_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_ITERATOR_TAKE_HELPER_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_ITERATOR_TAKE_HELPER_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_ITERATOR_ZIP_HELPER_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_ITERATOR_ZIP_HELPER_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_ITERATOR_ZIP_KEYED_HELPER_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_MAP_KEY_ITERATOR_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_MAP_KEY_ITERATOR_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_MAP_KEY_VALUE_ITERATOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_MAP_VALUE_ITERATOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_MAP_VALUE_ITERATOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_SET_KEY_VALUE_ITERATOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_SET_VALUE_ITERATOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_SET_VALUE_ITERATOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_DISPOSABLE_STACK_BASE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_DISPOSABLE_STACK_BASE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_ASYNC_DISPOSABLE_STACK_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_SYNC_DISPOSABLE_STACK_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_GENERATOR_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_GENERATOR_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_ASYNC_FUNCTION_OBJECT_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_ASYNC_GENERATOR_OBJECT_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_MAP_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_MAP_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_SET_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_SET_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_PROMISE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_PROMISE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_WEAK_MAP_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_WEAK_MAP_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_WEAK_SET_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_WEAK_SET_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ARGUMENTS_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_ARGUMENTS_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ARRAY_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_ARRAY_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ARRAY_ITERATOR_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_ARRAY_ITERATOR_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_ASYNC_FROM_SYNC_ITERATOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_COLLATOR_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_COLLATOR_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_CONTEXT_EXTENSION_OBJECT_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_DATE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_DATE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_DATE_TIME_FORMAT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_DATE_TIME_FORMAT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_DISPLAY_NAMES_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_DISPLAY_NAMES_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_DURATION_FORMAT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_DURATION_FORMAT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_ERROR_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_ERROR_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_EXTERNAL_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_EXTERNAL_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_FINALIZATION_REGISTRY_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_FINALIZATION_REGISTRY_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_LIST_FORMAT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_LIST_FORMAT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_LOCALE_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_LOCALE_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_MESSAGE_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_MESSAGE_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_NUMBER_FORMAT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_NUMBER_FORMAT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_PLURAL_RULES_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_PLURAL_RULES_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_RAW_JSON_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_RAW_JSON_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_REG_EXP_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_REG_EXP_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_REG_EXP_STRING_ITERATOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_RELATIVE_TIME_FORMAT_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_RELATIVE_TIME_FORMAT_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_SEGMENT_ITERATOR_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_SEGMENT_ITERATOR_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_SEGMENTER_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_SEGMENTER_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_SEGMENTS_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_SEGMENTS_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_SHADOW_REALM_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_SHADOW_REALM_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_STRING_ITERATOR_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_STRING_ITERATOR_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_TEMPORAL_DURATION_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_TEMPORAL_DURATION_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_TEMPORAL_INSTANT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_TEMPORAL_INSTANT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_TEMPORAL_PLAIN_DATE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_TEMPORAL_PLAIN_DATE_TIME_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_TEMPORAL_PLAIN_TIME_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_TEMPORAL_ZONED_DATE_TIME_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_V8_BREAK_ITERATOR_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_V8_BREAK_ITERATOR_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"JS_VALID_ITERATOR_WRAPPER_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::JS_WEAK_REF_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"JS_WEAK_REF_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"WASM_CUSTOM_MAP_WRAPPER_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::WASM_EXCEPTION_PACKAGE_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"WASM_EXCEPTION_PACKAGE_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::WASM_GLOBAL_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WASM_GLOBAL_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_INSTANCE_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"WASM_INSTANCE_OBJECT_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::WASM_MEMORY_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WASM_MEMORY_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_MODULE_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WASM_MODULE_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_SUSPENDING_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(
                ret,
                c"WASM_SUSPENDING_OBJECT_TYPE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        instance_types::WASM_TABLE_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WASM_TABLE_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_TAG_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WASM_TAG_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        instance_types::WASM_VALUE_OBJECT_TYPE => {
            <basic_string<i8>>::construct_with_s(ret, c"WASM_VALUE_OBJECT_TYPE".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        _ => {}
    }
    rt::object!(ss = basic_stringstream::construct());
    print_str(
        basic_ostream::shl_i16(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"[unknown instance type ".as_ptr(),
            ),
            instance_type as i16,
        ),
        c"]".as_ptr(),
    );
    basic_stringstream::str(ret, ss);
}

pub unsafe fn print_instance_type(os: *mut basic_ostream, instance_type: InstanceType) -> *mut basic_ostream {
    rt::temp!(t, basic_string<i8>);
    to_string(t.p(), instance_type);
    print_string(os, t.live())
}

impl PrintOpcode<InstanceType> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, instance_type: InstanceType) -> Self { print_instance_type(os, instance_type) }
}

pub unsafe fn print_property_cell_type(os: *mut basic_ostream, type_: PropertyCellType) -> *mut basic_ostream {
    match type_ {
        PropertyCellType::Undefined => print_str(os, c"Undefined".as_ptr()),
        PropertyCellType::Constant => print_str(os, c"Constant".as_ptr()),
        PropertyCellType::ConstantType => print_str(os, c"ConstantType".as_ptr()),
        PropertyCellType::Mutable => print_str(os, c"Mutable".as_ptr()),
        PropertyCellType::InTransition => print_str(os, c"InTransition".as_ptr()),
    }
}

pub unsafe fn print_private_symbol_kind(os: *mut basic_ostream, kind: PrivateSymbolKind) -> *mut basic_ostream {
    match kind {
        PrivateSymbolKind::Public => print_str(os, c"Public".as_ptr()),
        PrivateSymbolKind::Internal => print_str(os, c"Internal".as_ptr()),
        PrivateSymbolKind::FieldName => print_str(os, c"FieldName".as_ptr()),
        PrivateSymbolKind::Brand => print_str(os, c"Brand".as_ptr()),
    }
}

impl Object {
    pub unsafe fn optimal_type(
        obj: TaggedObject,
        isolate: *mut Isolate,
        representation: Representation,
    ) -> DirectHandle<FieldType> {
        if representation.is_none() {
            return FieldType::none_with_isolate(isolate);
        }
        if (*V8_FLAGS.p()).track_field_types.to_bool() {
            if representation.is_heap_object() && is_heap_object(obj) {
                // We can track only JavaScript objects with stable maps.
                let map = DirectHandle::<Map>::with_object(
                    HeapObject::map(cast::<TaggedObject, TaggedHeapObject, HeapObject, Self>(obj).arrow()),
                    isolate,
                );
                if Map::is_stable(map.arrow().arrow().arrow()) && is_js_receiver_map(map.deref()) {
                    return FieldType::class_direct_handle(map, isolate);
                }
            }
        }
        FieldType::any_with_isolate(isolate)
    }

    pub unsafe fn new_storage_for(
        isolate: *mut Isolate,
        object: Handle<UnionHeapNumberHoleUninitializedHeapNumber>,
        representation: Representation,
    ) -> Handle<UnionHeapNumberHoleUninitializedHeapNumber> {
        if !representation.is_double() {
            return object;
        }
        if is_uninitialized_heap_number(object.deref_3().base) {
            return object;
        }
        if is_uninitialized_hole_object(object.deref_3().base) {
            return Handle::from_handle::<UninitializedHeapNumber>(
                FactoryBase::<factory::Factory>::new_uninitialized_heap_number(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                ),
            );
        }
        let result = FactoryBase::<factory::Factory>::new_heap_number_from_bits::<
            { AllocationType::Young as u8 },
            Isolate,
        >(Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>, 0);
        if is_heap_number(object.deref_3().base) {
            // Ensure that all bits of the double value are preserved.
            HeapNumber::set_value_as_bits(
                result.arrow().arrow(),
                HeapNumber::value_as_bits(
                    cast::<
                        TaggedUnion<UnionHeapNumberHoleUninitializedHeapNumber, TaggedObject>,
                        Tagged<HeapNumber>,
                        HeapNumber,
                        UnionHeapNumberHoleUninitializedHeapNumber,
                    >(object.deref_3())
                    .arrow(),
                ),
            );
        } else {
            HeapNumber::set_value(
                result.arrow().arrow(),
                cast::<
                    TaggedUnion<UnionHeapNumberHoleUninitializedHeapNumber, TaggedObject>,
                    TaggedSmi,
                    Smi,
                    UnionHeapNumberHoleUninitializedHeapNumber,
                >(object.deref_3())
                .value() as f64,
            );
        }
        Handle::from_handle::<HeapNumber>(result)
    }

    pub unsafe fn to_object_impl(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        method_name: *const i8,
    ) -> MaybeHandle<JSReceiver> {
        let native_context = DirectHandle::<Context>::from_handle_native_context(Isolate::native_context(isolate));
        let constructor: DirectHandle<JSFunction> = if is_smi_object(object.deref_object()) {
            direct_handle_tagged::<Tagged<JSFunction>, JSFunction>(
                Context::number_function(native_context.arrow().arrow().arrow()),
                isolate,
            )
        } else {
            let constructor_function_index = Map::get_constructor_function_index(
                HeapObject::map(
                    cast::<DirectHandle<Self>, DirectHandle<HeapObject>, HeapObject, Self>(object)
                        .arrow()
                        .arrow_heap_object()
                        .arrow(),
                )
                .arrow(),
            );
            if constructor_function_index == Map::NO_CONSTRUCTOR_FUNCTION_INDEX {
                if !method_name.is_null() {
                    Isolate::throw(
                        isolate,
                        TaggedObject::from_tagged_impl(
                            factory::Factory::new_type_error_with_args_string(
                                Isolate::factory(isolate),
                                MessageTemplate::CalledOnNullOrUndefined,
                                FactoryBase::<factory::Factory>::new_string_from_ascii_checked(
                                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                                    method_name,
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
                    return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                }
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error(
                            Isolate::factory(isolate),
                            MessageTemplate::UndefinedOrNullToObject,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            direct_handle_tagged::<Tagged<JSFunction>, JSFunction>(
                cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Self>(Context::get_no_cell(
                    native_context.arrow().arrow().arrow(),
                    constructor_function_index,
                )),
                isolate,
            )
        };
        let result = factory::Factory::new_js_object(
            Isolate::factory(isolate),
            constructor,
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        JSPrimitiveWrapper::set_value(
            cast::<Handle<JSObject>, Handle<JSPrimitiveWrapper>, JSPrimitiveWrapper, JSObject>(result).arrow().arrow(),
            cast::<TaggedObject, TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt, Self>(
                object.deref_object(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        MaybeHandle::from_handle::<JSObject>(result)
    }

    /// ES6 section 9.2.1.2, OrdinaryCallBindThis for sloppy callee.
    /// ES6 section 9.2.1.2, OrdinaryCallBindThis for sloppy callee.
    /// static
    pub unsafe fn convert_receiver(isolate: *mut Isolate, object: DirectHandle<Self>) -> MaybeDirectHandle<JSReceiver> {
        if is_js_receiver(object.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(cast::<
                DirectHandle<Self>,
                DirectHandle<JSReceiver>,
                JSReceiver,
                Self,
            >(object));
        }
        if is_null_or_undefined(object.deref_object()) {
            return MaybeDirectHandle::from_handle::<JSGlobalProxy>(Isolate::global_proxy(isolate));
        }
        Self::to_object_object_direct_handle(isolate, object, std::ptr::null::<i8>())
    }

    pub unsafe fn convert_to_number_direct_handle(
        isolate: *mut Isolate,
        mut input: DirectHandle<Self>,
    ) -> MaybeDirectHandleNumber {
        loop {
            if is_number(input.deref_object()) {
                return MaybeDirectHandleNumber::from_direct_handle(cast::<
                    DirectHandle<Self>,
                    DirectHandleHeapNumber,
                    Union<Smi, HeapNumber>,
                    Self,
                >(input));
            }
            if is_string(input.deref_object()) {
                return MaybeDirectHandleNumber::from_direct_handle(String::to_number_direct_handle(
                    isolate,
                    cast::<DirectHandle<Self>, DirectHandle<String>, String, Self>(input),
                ));
            }
            if heap_object::is_oddball(input.deref_object()) {
                return MaybeDirectHandleNumber::from_handle::<Union<Smi, HeapNumber>>(
                    Oddball::to_number_with_isolate(
                        isolate,
                        cast::<DirectHandle<Self>, DirectHandle<Oddball>, Oddball, Self>(input),
                    ),
                );
            }
            if is_symbol(input.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::SymbolToNumber)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandleNumber::from_null_maybe_type(NULL_MAYBE);
            }
            if is_bigint(input.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::BigIntToNumber)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandleNumber::from_null_maybe_type(NULL_MAYBE);
            }
            if !JSReceiver::to_primitive_direct_handle(
                isolate,
                cast::<DirectHandle<Self>, DirectHandle<JSReceiver>, JSReceiver, Self>(input),
                ToPrimitiveHint::Number,
            )
            .to(&raw mut input)
            {
                return MaybeDirectHandleNumber::from_null_maybe_type(NULL_MAYBE);
            }
        }
    }

    pub unsafe fn convert_to_number_handle(isolate: *mut Isolate, mut input: Handle<Self>) -> MaybeHandleNumber {
        loop {
            if is_number(input.deref_object()) {
                return MaybeHandleNumber::from_handle::<Union<Smi, HeapNumber>>(cast::<
                    Handle<Self>,
                    HandleHeapNumber,
                    Union<Smi, HeapNumber>,
                    Self,
                >(input));
            }
            if is_string(input.deref_object()) {
                return MaybeHandleNumber::from_handle::<Union<Smi, HeapNumber>>(String::to_number_handle(
                    isolate,
                    cast::<Handle<Self>, Handle<String>, String, Self>(input),
                ));
            }
            if heap_object::is_oddball(input.deref_object()) {
                return MaybeHandleNumber::from_handle::<Union<Smi, HeapNumber>>(Oddball::to_number_with_isolate(
                    isolate,
                    DirectHandle::<Oddball>::from_handle(cast::<Handle<Self>, Handle<Oddball>, Oddball, Self>(input)),
                ));
            }
            if is_symbol(input.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::SymbolToNumber)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeHandleNumber::from_null_maybe_type(NULL_MAYBE);
            }
            if is_bigint(input.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::BigIntToNumber)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeHandleNumber::from_null_maybe_type(NULL_MAYBE);
            }
            if !JSReceiver::to_primitive_handle(
                isolate,
                cast::<Handle<Self>, Handle<JSReceiver>, JSReceiver, Self>(input),
                ToPrimitiveHint::Number,
            )
            .to(&raw mut input)
            {
                return MaybeHandleNumber::from_null_maybe_type(NULL_MAYBE);
            }
        }
    }

    pub unsafe fn convert_to_numeric_direct_handle(
        isolate: *mut Isolate,
        mut input: DirectHandle<Self>,
    ) -> MaybeDirectHandle<UnionHeapNumberBigInt_4> {
        loop {
            if is_number(input.deref_object()) {
                return MaybeDirectHandle::from_direct_handle_number(cast::<
                    DirectHandle<Self>,
                    DirectHandleHeapNumber,
                    Union<Smi, HeapNumber>,
                    Self,
                >(input));
            }
            if is_string(input.deref_object()) {
                return MaybeDirectHandle::from_direct_handle_number(String::to_number_direct_handle(
                    isolate,
                    cast::<DirectHandle<Self>, DirectHandle<String>, String, Self>(input),
                ));
            }
            if heap_object::is_oddball(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<Union<Smi, HeapNumber>>(Oddball::to_number_with_isolate(
                    isolate,
                    cast::<DirectHandle<Self>, DirectHandle<Oddball>, Oddball, Self>(input),
                ));
            }
            if is_symbol(input.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::SymbolToNumber)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if is_bigint(input.deref_object()) {
                return MaybeDirectHandle::<UnionHeapNumberBigInt_4>::from_direct_handle_bigint(cast::<
                    DirectHandle<Self>,
                    DirectHandle<BigInt>,
                    BigInt,
                    Self,
                >(
                    input
                ));
            }
            if !JSReceiver::to_primitive_direct_handle(
                isolate,
                cast::<DirectHandle<Self>, DirectHandle<JSReceiver>, JSReceiver, Self>(input),
                ToPrimitiveHint::Number,
            )
            .to(&raw mut input)
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
    }

    pub unsafe fn convert_to_numeric_handle(
        isolate: *mut Isolate,
        mut input: Handle<Self>,
    ) -> MaybeHandle<UnionHeapNumberBigInt_4> {
        loop {
            if is_number(input.deref_object()) {
                return MaybeHandle::from_handle::<Union<Smi, HeapNumber>>(cast::<
                    Handle<Self>,
                    HandleHeapNumber,
                    Union<Smi, HeapNumber>,
                    Self,
                >(input));
            }
            if is_string(input.deref_object()) {
                return MaybeHandle::from_handle::<Union<Smi, HeapNumber>>(String::to_number_handle(
                    isolate,
                    cast::<Handle<Self>, Handle<String>, String, Self>(input),
                ));
            }
            if heap_object::is_oddball(input.deref_object()) {
                return MaybeHandle::from_handle::<Union<Smi, HeapNumber>>(Oddball::to_number_with_isolate(
                    isolate,
                    DirectHandle::<Oddball>::from_handle(cast::<Handle<Self>, Handle<Oddball>, Oddball, Self>(input)),
                ));
            }
            if is_symbol(input.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::SymbolToNumber)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if is_bigint(input.deref_object()) {
                return MaybeHandle::from_handle::<BigInt>(cast::<Handle<Self>, Handle<BigInt>, BigInt, Self>(input));
            }
            if !JSReceiver::to_primitive_handle(
                isolate,
                cast::<Handle<Self>, Handle<JSReceiver>, JSReceiver, Self>(input),
                ToPrimitiveHint::Number,
            )
            .to(&raw mut input)
            {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
    }

    pub unsafe fn convert_to_integer_direct_handle(
        isolate: *mut Isolate,
        mut input: DirectHandle<Self>,
    ) -> MaybeDirectHandleNumber {
        if !Self::convert_to_number_direct_handle(isolate, input).to_object(&raw mut input) {
            return MaybeDirectHandleNumber::from_null_maybe_type(NULL_MAYBE);
        }
        if is_smi_object(input.deref_object()) {
            return MaybeDirectHandleNumber::from_direct_handle_smi(cast::<
                DirectHandle<Self>,
                DirectHandle<Smi>,
                Smi,
                Self,
            >(input));
        }
        MaybeDirectHandleNumber::from_handle::<Union<Smi, HeapNumber>>(
            FactoryBase::<factory::Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                double_to_integer(HeapNumber::value(
                    cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Self>(input.deref_object()).arrow(),
                )),
            ),
        )
    }

    pub unsafe fn convert_to_integer_handle(isolate: *mut Isolate, mut input: Handle<Self>) -> MaybeHandleNumber {
        if !Self::convert_to_number_handle(isolate, input).to_object(&raw mut input) {
            return MaybeHandleNumber::from_null_maybe_type(NULL_MAYBE);
        }
        if is_smi_object(input.deref_object()) {
            return MaybeHandleNumber::from_handle::<Smi>(cast::<Handle<Self>, Handle<Smi>, Smi, Self>(input));
        }
        MaybeHandleNumber::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<factory::Factory>::new_number_young(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            double_to_integer(HeapNumber::value(
                cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Self>(input.deref_object()).arrow(),
            )),
        ))
    }

    pub unsafe fn convert_to_int32_direct_handle(
        isolate: *mut Isolate,
        mut input: DirectHandle<Self>,
    ) -> MaybeDirectHandleNumber {
        if !Self::convert_to_number_direct_handle(isolate, input).to_object(&raw mut input) {
            return MaybeDirectHandleNumber::from_null_maybe_type(NULL_MAYBE);
        }
        if is_smi_object(input.deref_object()) {
            return MaybeDirectHandleNumber::from_direct_handle_smi(cast::<
                DirectHandle<Self>,
                DirectHandle<Smi>,
                Smi,
                Self,
            >(input));
        }
        MaybeDirectHandleNumber::from_handle::<Union<Smi, HeapNumber>>(
            FactoryBase::<factory::Factory>::new_number_from_int(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                double_to_int32(HeapNumber::value(
                    cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Self>(input.deref_object()).arrow(),
                )),
            ),
        )
    }

    pub unsafe fn convert_to_int32_handle(isolate: *mut Isolate, mut input: Handle<Self>) -> MaybeHandleNumber {
        if !Self::convert_to_number_handle(isolate, input).to_object(&raw mut input) {
            return MaybeHandleNumber::from_null_maybe_type(NULL_MAYBE);
        }
        if is_smi_object(input.deref_object()) {
            return MaybeHandleNumber::from_handle::<Smi>(cast::<Handle<Self>, Handle<Smi>, Smi, Self>(input));
        }
        MaybeHandleNumber::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<factory::Factory>::new_number_from_int(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            double_to_int32(HeapNumber::value(
                cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Self>(input.deref_object()).arrow(),
            )),
        ))
    }

    pub unsafe fn convert_to_uint32_direct_handle(
        isolate: *mut Isolate,
        mut input: DirectHandle<Self>,
    ) -> MaybeDirectHandleNumber {
        if !Self::convert_to_number_direct_handle(isolate, input).to_object(&raw mut input) {
            return MaybeDirectHandleNumber::from_null_maybe_type(NULL_MAYBE);
        }
        if is_smi_object(input.deref_object()) && Smi::to_int(input.deref_object()) >= 0 {
            return MaybeDirectHandleNumber::from_direct_handle_smi(cast::<
                DirectHandle<Self>,
                DirectHandle<Smi>,
                Smi,
                Self,
            >(input));
        }
        MaybeDirectHandleNumber::from_handle::<Union<Smi, HeapNumber>>(
            FactoryBase::<factory::Factory>::new_number_from_uint::<Isolate, { AllocationType::Young as u8 }>(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                double_to_uint32(Self::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Self>(
                    input.deref_object(),
                ))),
            ),
        )
    }

    pub unsafe fn convert_to_uint32_handle(isolate: *mut Isolate, mut input: Handle<Self>) -> MaybeHandleNumber {
        if !Self::convert_to_number_handle(isolate, input).to_object(&raw mut input) {
            return MaybeHandleNumber::from_null_maybe_type(NULL_MAYBE);
        }
        if is_smi_object(input.deref_object()) && Smi::to_int(input.deref_object()) >= 0 {
            return MaybeHandleNumber::from_handle::<Smi>(cast::<Handle<Self>, Handle<Smi>, Smi, Self>(input));
        }
        MaybeHandleNumber::from_handle::<Union<Smi, HeapNumber>>(
            FactoryBase::<factory::Factory>::new_number_from_uint::<Isolate, { AllocationType::Young as u8 }>(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                double_to_uint32(Self::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Self>(
                    input.deref_object(),
                ))),
            ),
        )
    }

    pub unsafe fn convert_to_name_direct_handle(
        isolate: *mut Isolate,
        mut input: DirectHandle<Self>,
    ) -> MaybeDirectHandle<Name> {
        if !Self::to_primitive_object_direct_handle(isolate, input, ToPrimitiveHint::String).to(&raw mut input) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if is_name(input.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(cast::<DirectHandle<Self>, DirectHandle<Name>, Name, Self>(
                input,
            ));
        }
        MaybeDirectHandle::from_maybe_direct_handle::<String>(Self::to_string_object_direct_handle(isolate, input))
    }

    pub unsafe fn convert_to_name_handle(isolate: *mut Isolate, mut input: Handle<Self>) -> MaybeHandle<Name> {
        if !Self::to_primitive_object_handle(isolate, input, ToPrimitiveHint::String).to(&raw mut input) {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if is_name(input.deref_object()) {
            return MaybeHandle::from_handle::<Name>(cast::<Handle<Self>, Handle<Name>, Name, Self>(input));
        }
        MaybeHandle::from_maybe_handle::<String>(Self::to_string_object_handle(isolate, input))
    }

    /// ES6 7.1.14
    /// static
    pub unsafe fn convert_to_property_key_direct_handle(
        isolate: *mut Isolate,
        value: DirectHandle<Self>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let key be ToPrimitive(argument, hint String).
        let maybe_key = Self::to_primitive_object_direct_handle(isolate, value, ToPrimitiveHint::String);
        // 2. ReturnIfAbrupt(key).
        let mut key = DirectHandle::<Self>::new();
        if !maybe_key.to_handle(&raw mut key) {
            return MaybeDirectHandle::from_direct_handle(key);
        }
        // 3. If Type(key) is Symbol, then return key.
        if is_symbol(key.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(key);
        }
        // 4. Return ToString(key).
        // Extending spec'ed behavior, we'd be happy to return an element index.
        if is_smi_object(key.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(key);
        }
        if is_heap_number(key.deref_object()) {
            let mut uint_value: u32 = 0;
            if Self::to_array_length(value.deref_object(), &raw mut uint_value) && uint_value <= Smi::MAX_VALUE as u32 {
                return MaybeDirectHandle::from_direct_handle(DirectHandle::<Self>::with_object_object(
                    TaggedObject::from_tagged_impl(Smi::from_int(uint_value as i32).base),
                    isolate,
                ));
            }
        }
        MaybeDirectHandle::from_maybe_direct_handle::<String>(Self::to_string_object_direct_handle(isolate, key))
    }

    pub unsafe fn convert_to_property_key_handle(isolate: *mut Isolate, value: Handle<Self>) -> MaybeHandle<Self> {
        // 1. Let key be ToPrimitive(argument, hint String).
        let maybe_key = Self::to_primitive_object_handle(isolate, value, ToPrimitiveHint::String);
        // 2. ReturnIfAbrupt(key).
        let mut key = Handle::<Self>::new();
        if !maybe_key.to_handle(&raw mut key) {
            return MaybeHandle::from_handle::<Self>(key);
        }
        // 3. If Type(key) is Symbol, then return key.
        if is_symbol(key.deref_object()) {
            return MaybeHandle::from_handle::<Self>(key);
        }
        // 4. Return ToString(key).
        // Extending spec'ed behavior, we'd be happy to return an element index.
        if is_smi_object(key.deref_object()) {
            return MaybeHandle::from_handle::<Self>(key);
        }
        if is_heap_number(key.deref_object()) {
            let mut uint_value: u32 = 0;
            if Self::to_array_length(value.deref_object(), &raw mut uint_value) && uint_value <= Smi::MAX_VALUE as u32 {
                return MaybeHandle::from_handle::<Self>(Handle::<Self>::with_object_object(
                    TaggedObject::from_tagged_impl(Smi::from_int(uint_value as i32).base),
                    isolate,
                ));
            }
        }
        MaybeHandle::from_maybe_handle::<String>(Self::to_string_object_handle(isolate, key))
    }

    pub unsafe fn convert_to_string_direct_handle(
        isolate: *mut Isolate,
        mut input: DirectHandle<Self>,
    ) -> MaybeDirectHandle<String> {
        loop {
            if heap_object::is_oddball(input.deref_object()) {
                let result = DirectHandle::<String>::with_object(
                    Oddball::to_string(
                        cast::<DirectHandle<Self>, DirectHandle<Oddball>, Oddball, Self>(input).arrow().arrow().arrow(),
                    ),
                    isolate,
                );
                return MaybeDirectHandle::from_direct_handle(result);
            }
            if is_number(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String>(
                    FactoryBase::<factory::Factory>::number_to_string_with_number(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                        input,
                        NumberCacheMode::Both,
                    ),
                );
            }
            if is_symbol(input.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::SymbolToString)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if is_bigint(input.deref_object()) {
                return MaybeDirectHandle::from_maybe_handle(BigInt::to_string(
                    isolate,
                    cast::<DirectHandle<Self>, DirectHandle<BigInt>, BigInt, Self>(input),
                    10,
                    ShouldThrow::ThrowOnError,
                ));
            }
            assign_return_on_exception_4!(
                &raw mut input,
                JSReceiver::to_primitive_direct_handle(
                    isolate,
                    cast::<DirectHandle<Self>, DirectHandle<JSReceiver>, JSReceiver, Self>(input),
                    ToPrimitiveHint::String
                )
            );
            // The previous isString() check happened in Object::ToString and thus we
            // put it at the end of the loop in this helper.
            if is_string(input.deref_object()) {
                return MaybeDirectHandle::from_direct_handle(cast::<
                    DirectHandle<Self>,
                    DirectHandle<String>,
                    String,
                    Self,
                >(input));
            }
        }
    }

    pub unsafe fn convert_to_string_handle(isolate: *mut Isolate, mut input: Handle<Self>) -> MaybeHandle<String> {
        loop {
            if heap_object::is_oddball(input.deref_object()) {
                let result = Handle::<String>::with_object(
                    Oddball::to_string(cast::<Handle<Self>, Handle<Oddball>, Oddball, Self>(input).arrow().arrow()),
                    isolate,
                );
                return MaybeHandle::from_handle::<String>(result);
            }
            if is_number(input.deref_object()) {
                return MaybeHandle::from_handle::<String>(
                    FactoryBase::<factory::Factory>::number_to_string_with_number(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                        DirectHandle::<Self>::from_handle(input),
                        NumberCacheMode::Both,
                    ),
                );
            }
            if is_symbol(input.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::SymbolToString)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if is_bigint(input.deref_object()) {
                return BigInt::to_string(
                    isolate,
                    DirectHandle::<BigInt>::from_handle(cast::<Handle<Self>, Handle<BigInt>, BigInt, Self>(input)),
                    10,
                    ShouldThrow::ThrowOnError,
                );
            }
            if !JSReceiver::to_primitive_handle(
                isolate,
                cast::<Handle<Self>, Handle<JSReceiver>, JSReceiver, Self>(input),
                ToPrimitiveHint::String,
            )
            .to(&raw mut input)
            {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // The previous isString() check happened in Object::ToString and thus we
            // put it at the end of the loop in this helper.
            if is_string(input.deref_object()) {
                return MaybeHandle::from_handle::<String>(cast::<Handle<Self>, Handle<String>, String, Self>(input));
            }
        }
    }
}

pub unsafe fn is_error_object(isolate: *mut Isolate, object: DirectHandle<Object>) -> bool {
    if !is_js_object(object.deref_object()) {
        return false;
    }
    ErrorUtils::has_error_stack_symbol_own_property(
        isolate,
        cast::<DirectHandle<Object>, DirectHandle<JSObject>, JSObject, Object>(object),
    )
}

pub unsafe fn as_string_or_empty(isolate: *mut Isolate, object: DirectHandle<Object>) -> DirectHandle<String> {
    if is_string(object.deref_object()) {
        cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(object)
    } else {
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<factory::Factory>::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
        ))
    }
}

pub unsafe fn no_side_effects_error_to_string(
    isolate: *mut Isolate,
    error: DirectHandle<JSReceiver>,
) -> DirectHandle<String> {
    let name_key = DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<factory::Factory>::name_string(
        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
    ));
    let name = DirectHandle::<Object>::from_handle(JSReceiver::get_data_property_isolate(
        isolate,
        error,
        name_key,
        StrongAlias::<AllowAllocationTag, bool>::from_move(true),
    ));
    let name_str = as_string_or_empty(isolate, name);
    let msg_key = DirectHandle::<Name>::from_handle_internalized_string(
        FactoryBase::<factory::Factory>::message_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        ),
    );
    let msg = DirectHandle::<Object>::from_handle(JSReceiver::get_data_property_isolate(
        isolate,
        error,
        msg_key,
        StrongAlias::<AllowAllocationTag, bool>::from_move(true),
    ));
    let msg_str = as_string_or_empty(isolate, msg);
    if String::length(name_str.arrow().arrow().arrow()) == 0 {
        return msg_str;
    }
    if String::length(msg_str.arrow().arrow().arrow()) == 0 {
        return name_str;
    }
    let error_suffix_size = size_of::<[i8; 22]>() as u32;
    let suffix_size = error_suffix_size.min(String::length(msg_str.arrow().arrow().arrow()));
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    // ": "
    if String::length(name_str.arrow().arrow().arrow()).wrapping_add(suffix_size).wrapping_add(2) > String::MAX_LENGTH {
        let connector_size = size_of::<[i8; 7]>() as i32;
        let truncated_name = DirectHandle::<String>::from_handle(factory::Factory::new_proper_sub_string(
            Isolate::factory(isolate),
            name_str,
            0,
            String::length(name_str.arrow().arrow().arrow())
                .wrapping_sub(error_suffix_size)
                .wrapping_sub(connector_size as u32),
        ));
        IncrementalStringBuilder::append_string_string(builder, truncated_name);
        IncrementalStringBuilder::append_c_string_literal::<7, 7>(
            builder,
            NO_SIDE_EFFECTS_ERROR_TO_STRING_CONNECTOR.p(),
        );
        IncrementalStringBuilder::append_c_string_literal::<22, 22>(builder, ERROR_SUFFIX.p());
    } else {
        IncrementalStringBuilder::append_string_string(builder, name_str);
        IncrementalStringBuilder::append_c_string_literal::<3, 3>(builder, rt::literal(b": \0"));
        if (IncrementalStringBuilder::length(builder) as u32)
            .wrapping_add(String::length(msg_str.arrow().arrow().arrow()))
            <= String::MAX_LENGTH
        {
            IncrementalStringBuilder::append_string_string(builder, msg_str);
        } else {
            IncrementalStringBuilder::append_c_string_literal::<22, 22>(builder, ERROR_SUFFIX.p());
        }
    }
    IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError).to_handle_checked()
}

pub static ERROR_SUFFIX: rt::Const<[i8; 22]> = rt::Const::new(rt::chars(b"<a very large string>"));

pub static NO_SIDE_EFFECTS_ERROR_TO_STRING_CONNECTOR: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"... : "));

impl Object {
    pub unsafe fn no_side_effects_to_maybe_string(
        isolate: *mut Isolate,
        input: DirectHandle<Self>,
    ) -> MaybeDirectHandle<String> {
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        if is_any_hole(input.deref_object()) {
            if is_the_hole_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String>(
                    FactoryBase::<factory::Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                        c"TheHole".as_ptr(),
                        AllocationType::Young,
                    ),
                );
            }
            if is_property_cell_hole_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String>(
                    FactoryBase::<factory::Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                        c"PropertyCellHole".as_ptr(),
                        AllocationType::Young,
                    ),
                );
            }
            if is_hash_table_hole_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String>(
                    FactoryBase::<factory::Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                        c"HashTableHole".as_ptr(),
                        AllocationType::Young,
                    ),
                );
            }
            if is_promise_hole_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String>(
                    FactoryBase::<factory::Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                        c"PromiseHole".as_ptr(),
                        AllocationType::Young,
                    ),
                );
            }
            if is_tdz_hole_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String>(
                    FactoryBase::<factory::Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                        c"TdzHole".as_ptr(),
                        AllocationType::Young,
                    ),
                );
            }
            if is_exception_hole_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String>(
                    FactoryBase::<factory::Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                        c"ExceptionHole".as_ptr(),
                        AllocationType::Young,
                    ),
                );
            }
            if is_termination_exception_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String>(
                    FactoryBase::<factory::Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                        c"TerminationException".as_ptr(),
                        AllocationType::Young,
                    ),
                );
            }
            if is_uninitialized_hole_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String>(
                    FactoryBase::<factory::Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                        c"UninitializedHole".as_ptr(),
                        AllocationType::Young,
                    ),
                );
            }
            if is_arguments_marker_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String>(
                    FactoryBase::<factory::Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                        c"ArgumentsMarker".as_ptr(),
                        AllocationType::Young,
                    ),
                );
            }
            if is_optimized_out_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String>(
                    FactoryBase::<factory::Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                        c"OptimizedOut".as_ptr(),
                        AllocationType::Young,
                    ),
                );
            }
            if is_stale_register_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String>(
                    FactoryBase::<factory::Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                        c"StaleRegister".as_ptr(),
                        AllocationType::Young,
                    ),
                );
            }
            if is_self_reference_marker_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String>(
                    FactoryBase::<factory::Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                        c"SelfReferenceMarker".as_ptr(),
                        AllocationType::Young,
                    ),
                );
            }
            if is_basic_block_counters_marker_object(input.deref_object()) {
                return MaybeDirectHandle::from_handle::<String>(
                    FactoryBase::<factory::Factory>::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                        c"BasicBlockCountersMarker".as_ptr(),
                        AllocationType::Young,
                    ),
                );
            }
            unreachable!();
        } else if is_string(input.deref_object())
            || is_number(input.deref_object())
            || heap_object::is_oddball(input.deref_object())
        {
            return MaybeDirectHandle::from_direct_handle(
                Self::to_string_object_direct_handle(isolate, input).to_handle_checked(),
            );
        } else if is_js_proxy(input.deref_object()) {
            let mut curr_input = input;
            loop {
                let target = JSProxy::target(
                    cast::<DirectHandle<Self>, DirectHandle<JSProxy>, JSProxy, Self>(curr_input)
                        .arrow()
                        .arrow()
                        .arrow(),
                )
                .base;
                curr_input = DirectHandle::<Self>::from_direct_handle_heap_object(direct_handle_tagged::<
                    TaggedHeapObject,
                    HeapObject,
                >(target, isolate));
                if !is_js_proxy(curr_input.deref_object()) {
                    break;
                }
            }
            return Self::no_side_effects_to_maybe_string(isolate, curr_input);
        } else if is_bigint(input.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(BigInt::no_side_effects_to_string(
                isolate,
                cast::<DirectHandle<Self>, DirectHandle<BigInt>, BigInt, Self>(input),
            ));
        } else if is_js_function_or_bound_function_or_wrapped_function(input.deref_object()) {
            // -- F u n c t i o n
            let mut fun_str = DirectHandle::<String>::new();
            if is_js_bound_function(input.deref_object()) {
                fun_str = JSBoundFunction::to_string(
                    isolate,
                    cast::<DirectHandle<Self>, DirectHandle<JSBoundFunction>, JSBoundFunction, Self>(input),
                );
            } else if is_js_wrapped_function(input.deref_object()) {
                fun_str = JSWrappedFunction::to_string(
                    isolate,
                    cast::<DirectHandle<Self>, DirectHandle<JSWrappedFunction>, JSWrappedFunction, Self>(input),
                );
            } else if !JSFunction::to_string(
                isolate,
                cast::<DirectHandle<Self>, DirectHandle<JSFunction>, JSFunction, Self>(input),
                ShouldThrow::DontThrow,
            )
            .to_handle(&raw mut fun_str)
            {
                return MaybeDirectHandle::new();
            }
            if String::length(fun_str.arrow().arrow().arrow()) > 128 {
                rt::local!(builder = IncrementalStringBuilder::construct(isolate));
                IncrementalStringBuilder::append_string_string(
                    builder,
                    factory::Factory::new_sub_string_direct_handle(Isolate::factory(isolate), fun_str, 0, 111),
                );
                IncrementalStringBuilder::append_c_string_literal::<16, 16>(builder, rt::literal(b"...<omitted>...\0"));
                IncrementalStringBuilder::append_string_string(
                    builder,
                    factory::Factory::new_sub_string_direct_handle(
                        Isolate::factory(isolate),
                        fun_str,
                        String::length(fun_str.arrow().arrow().arrow()).wrapping_sub(2),
                        String::length(fun_str.arrow().arrow().arrow()),
                    ),
                );
                return MaybeDirectHandle::from_direct_handle(
                    IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError).to_handle_checked(),
                );
            }
            return MaybeDirectHandle::from_direct_handle(fun_str);
        } else if is_symbol(input.deref_object()) {
            // -- S y m b o l
            let symbol = cast::<DirectHandle<Self>, DirectHandle<Symbol>, Symbol, Self>(input);
            if Symbol::is_any_private_name(symbol.arrow().arrow().arrow()) {
                return MaybeDirectHandle::from_direct_handle(DirectHandle::<String>::with_object(
                    cast::<TaggedStringUnion, Tagged<String>, String, Union<String, Undefined>>(Symbol::description(
                        symbol.arrow().arrow().arrow(),
                    )),
                    isolate,
                ));
            }
            rt::local!(builder = IncrementalStringBuilder::construct(isolate));
            IncrementalStringBuilder::append_c_string_literal::<8, 8>(builder, rt::literal(b"Symbol(\0"));
            if is_string_heap_object(Symbol::description(symbol.arrow().arrow().arrow()).base) {
                let description = DirectHandle::<String>::with_object(
                    cast::<TaggedStringUnion, Tagged<String>, String, Union<String, Undefined>>(Symbol::description(
                        symbol.arrow().arrow().arrow(),
                    )),
                    isolate,
                );
                if String::length(description.arrow().arrow().arrow()) > 128 {
                    IncrementalStringBuilder::append_string_string(
                        builder,
                        factory::Factory::new_sub_string_direct_handle(Isolate::factory(isolate), description, 0, 56),
                    );
                    IncrementalStringBuilder::append_c_string_literal::<16, 16>(
                        builder,
                        rt::literal(b"...<omitted>...\0"),
                    );
                    IncrementalStringBuilder::append_string_string(
                        builder,
                        factory::Factory::new_sub_string_direct_handle(
                            Isolate::factory(isolate),
                            description,
                            String::length(description.arrow().arrow().arrow()).wrapping_sub(56),
                            String::length(description.arrow().arrow().arrow()),
                        ),
                    );
                } else {
                    IncrementalStringBuilder::append_string_string(builder, description);
                }
            }
            IncrementalStringBuilder::append_character(builder, b')');
            return MaybeDirectHandle::from_direct_handle(
                IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError).to_handle_checked(),
            );
        } else if is_js_receiver(input.deref_object()) {
            // -- J S R e c e i v e r
            let receiver = cast::<DirectHandle<Self>, DirectHandle<JSReceiver>, JSReceiver, Self>(input);
            let to_string = DirectHandle::<Self>::from_handle(JSReceiver::get_data_property_isolate(
                isolate,
                receiver,
                DirectHandle::<Name>::from_handle_internalized_string(
                    FactoryBase::<factory::Factory>::to_string_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                    ),
                ),
                StrongAlias::<AllowAllocationTag, bool>::from_move(true),
            ));
            if is_error_object(isolate, input)
                || to_string.deref_object().base.eq(Isolate::error_to_string(isolate).deref().base.base)
            {
                // When internally formatting error objects, use a side-effects-free
                // version of Error.prototype.toString independent of the actually
                // installed toString method.
                return MaybeDirectHandle::from_direct_handle(no_side_effects_error_to_string(isolate, receiver));
            } else if to_string.deref_object().base.eq(Isolate::object_to_string(isolate).deref().base.base) {
                let ctor = DirectHandle::<Self>::from_handle(JSReceiver::get_data_property_isolate(
                    isolate,
                    receiver,
                    DirectHandle::<Name>::from_handle_internalized_string(
                        FactoryBase::<factory::Factory>::constructor_string(
                            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                        ),
                    ),
                    StrongAlias::<AllowAllocationTag, bool>::from_move(true),
                ));
                if is_js_function_or_bound_function_or_wrapped_function(ctor.deref_object()) {
                    let clear_exception_if_needed = NoSideEffectsToMaybeStringClosure { isolate };
                    let mut ctor_name = DirectHandle::<String>::new();
                    let mut bound_fun = DirectHandle::<JSBoundFunction>::new();
                    if try_cast_object_direct_handle::<JSBoundFunction, (), (), (), ()>(ctor, &raw mut bound_fun) {
                        if !JSBoundFunction::get_name(isolate, bound_fun).to_handle_direct_handle(&raw mut ctor_name) {
                            NoSideEffectsToMaybeStringClosure::call(&raw const clear_exception_if_needed);
                            return MaybeDirectHandle::new();
                        }
                    } else {
                        let mut js_fun = DirectHandle::<JSFunction>::new();
                        if try_cast_object_direct_handle::<JSFunction, (), (), (), ()>(ctor, &raw mut js_fun) {
                            ctor_name = DirectHandle::<String>::from_handle(JSFunction::get_name(isolate, js_fun));
                        } else {
                            let mut wrapped_fun = DirectHandle::<JSWrappedFunction>::new();
                            if try_cast_object_direct_handle::<JSWrappedFunction, (), (), (), ()>(
                                ctor,
                                &raw mut wrapped_fun,
                            ) {
                                if !JSWrappedFunction::get_name(isolate, wrapped_fun)
                                    .to_handle_direct_handle(&raw mut ctor_name)
                                {
                                    NoSideEffectsToMaybeStringClosure::call(&raw const clear_exception_if_needed);
                                    return MaybeDirectHandle::new();
                                }
                            } else {
                                unreachable!();
                            }
                        }
                    }
                    if String::length(ctor_name.arrow().arrow().arrow()) != 0 {
                        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
                        IncrementalStringBuilder::append_c_string_literal::<3, 3>(builder, rt::literal(b"#<\0"));
                        IncrementalStringBuilder::append_string_string(builder, ctor_name);
                        IncrementalStringBuilder::append_character(builder, b'>');
                        let mut result = DirectHandle::<String>::new();
                        if IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError)
                            .to_handle(&raw mut result)
                        {
                            return MaybeDirectHandle::from_direct_handle(result);
                        }
                        NoSideEffectsToMaybeStringClosure::call(&raw const clear_exception_if_needed);
                        return MaybeDirectHandle::new();
                    }
                }
            }
        }
        MaybeDirectHandle::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoSideEffectsToMaybeStringClosure {
    pub isolate: *mut Isolate,
}

impl NoSideEffectsToMaybeStringClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if Isolate::has_exception((*this).isolate)
            && Isolate::is_catchable_by_javascript((*this).isolate, Isolate::exception((*this).isolate))
        {
            Isolate::clear_exception((*this).isolate);
        }
    }
}

impl Object {
    pub unsafe fn no_side_effects_to_string(isolate: *mut Isolate, input: DirectHandle<Self>) -> DirectHandle<String> {
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        // Try to convert input to a meaningful string.
        let maybe_string = Self::no_side_effects_to_maybe_string(isolate, input);
        let mut string_handle = DirectHandle::<String>::new();
        if maybe_string.to_handle(&raw mut string_handle) {
            return string_handle;
        }
        // At this point, input is either none of the above or a JSReceiver.

        let receiver: DirectHandle<JSReceiver> = if is_js_receiver(input.deref_object()) {
            cast::<DirectHandle<Self>, DirectHandle<JSReceiver>, JSReceiver, Self>(input)
        } else {
            // This is the only case where Object::ToObject throws.
            let constructor_function_index = Map::get_constructor_function_index(
                HeapObject::map(
                    cast::<DirectHandle<Self>, DirectHandle<HeapObject>, HeapObject, Self>(input)
                        .arrow()
                        .arrow_heap_object()
                        .arrow(),
                )
                .arrow(),
            );
            if constructor_function_index == Map::NO_CONSTRUCTOR_FUNCTION_INDEX {
                return DirectHandle::from_handle(FactoryBase::<factory::Factory>::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                    c"[object Unknown]".as_ptr(),
                    AllocationType::Young,
                ));
            }
            DirectHandle::<JSReceiver>::from_handle(
                Self::to_object_impl(isolate, input, std::ptr::null::<i8>()).to_handle_checked(),
            )
        };
        let builtin_tag = direct_handle_tagged::<Tagged<String>, String>(
            JSReceiver::class_name(receiver.arrow().arrow().arrow()),
            isolate,
        );
        let tag_obj = DirectHandle::<Self>::from_handle(JSReceiver::get_data_property_isolate(
            isolate,
            receiver,
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<factory::Factory>::to_string_tag_symbol(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            )),
            StrongAlias::<AllowAllocationTag, bool>::from_move(true),
        ));
        let tag: DirectHandle<String> = if is_string(tag_obj.deref_object()) {
            cast::<DirectHandle<Self>, DirectHandle<String>, String, Self>(tag_obj)
        } else {
            builtin_tag
        };
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        IncrementalStringBuilder::append_c_string_literal::<9, 9>(builder, rt::literal(b"[object \0"));
        // This threshold must be sufficiently far below String::MAX_LENGTH that
        // the {builder}'s result can never exceed that limit.
        let max_printed_string_length: i32 = 1000;
        IncrementalStringBuilder::append_string_capped(builder, tag, max_printed_string_length as u32);
        IncrementalStringBuilder::append_character(builder, b']');
        IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError).to_handle_checked()
    }

    pub unsafe fn convert_to_length(isolate: *mut Isolate, mut input: DirectHandle<Self>) -> MaybeHandleNumber {
        if !Self::to_number_object_direct_handle(isolate, input).to_object(&raw mut input) {
            return MaybeHandleNumber::from_null_maybe_type(NULL_MAYBE);
        }
        if is_smi_object(input.deref_object()) {
            let value = Smi::to_int(input.deref_object()).max(0);
            return MaybeHandleNumber::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(value), isolate));
        }
        let mut len = double_to_integer(HeapNumber::value(
            cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Self>(input.deref_object()).arrow(),
        ));
        if len <= 0.0 {
            return MaybeHandleNumber::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::zero(), isolate));
        } else if len >= MAX_SAFE_INTEGER {
            len = MAX_SAFE_INTEGER;
        }
        MaybeHandleNumber::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<factory::Factory>::new_number_young(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            len,
        ))
    }

    pub unsafe fn convert_to_index_direct_handle(
        isolate: *mut Isolate,
        mut input: DirectHandle<Self>,
        error_index: MessageTemplate,
    ) -> MaybeDirectHandleNumber {
        if is_undefined_object(input.deref_object()) {
            return MaybeDirectHandleNumber::from_direct_handle(DirectHandleHeapNumber::with_object_tagged_2(
                TaggedNumber::from_tagged_smi(Smi::zero()),
                isolate,
            ));
        }
        if !Self::to_number_object_direct_handle(isolate, input).to_object(&raw mut input) {
            return MaybeDirectHandleNumber::from_null_maybe_type(NULL_MAYBE);
        }
        if is_smi_object(input.deref_object()) && Smi::to_int(input.deref_object()) >= 0 {
            return MaybeDirectHandleNumber::from_direct_handle_smi(cast::<
                DirectHandle<Self>,
                DirectHandle<Smi>,
                Smi,
                Self,
            >(input));
        }
        let len = double_to_integer(Self::number_value(
            cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Self>(input.deref_object()),
        ));
        let js_len = DirectHandleHeapNumber::from_handle(FactoryBase::<factory::Factory>::new_number_young(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            len,
        ));
        if len < 0.0 || len > MAX_SAFE_INTEGER {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_range_error_with_args::<Union<Smi, HeapNumber>>(
                        Isolate::factory(isolate),
                        error_index,
                        js_len,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandleNumber::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandleNumber::from_direct_handle(js_len)
    }

    pub unsafe fn convert_to_index_handle(
        isolate: *mut Isolate,
        mut input: Handle<Self>,
        error_index: MessageTemplate,
    ) -> MaybeHandleNumber {
        if is_undefined_object(input.deref_object()) {
            return MaybeHandleNumber::from_handle::<Union<Smi, HeapNumber>>(HandleHeapNumber::with_object_tagged_2(
                TaggedNumber::from_tagged_smi(Smi::zero()),
                isolate,
            ));
        }
        if !Self::to_number_object_handle(isolate, input).to_object(&raw mut input) {
            return MaybeHandleNumber::from_null_maybe_type(NULL_MAYBE);
        }
        if is_smi_object(input.deref_object()) && Smi::to_int(input.deref_object()) >= 0 {
            return MaybeHandleNumber::from_handle::<Smi>(cast::<Handle<Self>, Handle<Smi>, Smi, Self>(input));
        }
        let len = double_to_integer(Self::number_value(
            cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Self>(input.deref_object()),
        ));
        let js_len = FactoryBase::<factory::Factory>::new_number_young(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            len,
        );
        if len < 0.0 || len > MAX_SAFE_INTEGER {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_range_error_with_args_number(Isolate::factory(isolate), error_index, js_len)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandleNumber::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeHandleNumber::from_handle::<Union<Smi, HeapNumber>>(js_len)
    }

    pub unsafe fn to_boolean(obj: TaggedObject, isolate: *mut Isolate) -> TaggedObject {
        if is_boolean(obj) {
            return obj;
        }
        TaggedObject::from_tagged_impl(
            Heap::to_boolean(Isolate::heap(isolate), Self::boolean_value::<Isolate>(obj, isolate)).base.base,
        )
    }
}

/// TODO(bmeurer): Maybe we should introduce a marker interface Number,
/// where we put all these methods at some point?
pub unsafe fn strict_number_compare(x: f64, y: f64) -> ComparisonResult {
    if isnan_f64(x) || isnan_f64(y) {
        ComparisonResult::Undefined
    } else if x < y {
        ComparisonResult::LessThan
    } else if x > y {
        ComparisonResult::GreaterThan
    } else {
        ComparisonResult::Equal
    }
}

/// See Number case of ES6#sec-strict-equality-comparison
/// Returns false if x or y is NaN, treats -0.0 as equal to 0.0.
pub unsafe fn strict_number_equals(x: f64, y: f64) -> bool {
    // Must check explicitly for NaN's on Windows, but -0 works fine.
    if isnan_f64(x) || isnan_f64(y) {
        return false;
    }
    x == y
}

pub unsafe fn strict_number_equals_number(x: TaggedNumber, y: TaggedNumber) -> bool {
    strict_number_equals(Object::number_value(x), Object::number_value(y))
}

pub unsafe fn strict_number_equals_number_direct_handle(x: DirectHandleHeapNumber, y: DirectHandleHeapNumber) -> bool {
    strict_number_equals_number(x.deref_3(), y.deref_3())
}

pub unsafe fn reverse(result: ComparisonResult) -> ComparisonResult {
    if matches!(result, ComparisonResult::LessThan) {
        return ComparisonResult::GreaterThan;
    }
    if matches!(result, ComparisonResult::GreaterThan) {
        return ComparisonResult::LessThan;
    }
    result
}

impl Object {
    pub unsafe fn compare(
        isolate: *mut Isolate,
        mut x: DirectHandle<Self>,
        mut y: DirectHandle<Self>,
    ) -> Maybe<ComparisonResult> {
        // ES6 section 7.2.11 Abstract Relational Comparison step 3 and 4.
        if !Self::to_primitive_object_direct_handle(isolate, x, ToPrimitiveHint::Number).to_handle(&raw mut x)
            || !Self::to_primitive_object_direct_handle(isolate, y, ToPrimitiveHint::Number).to_handle(&raw mut y)
        {
            return nothing_comparison_result();
        }
        if is_string(x.deref_object()) && is_string(y.deref_object()) {
            // ES6 section 7.2.11 Abstract Relational Comparison step 5.
            return just_move::<ComparisonResult>(String::compare(
                isolate,
                cast::<DirectHandle<Self>, DirectHandle<String>, String, Self>(x),
                cast::<DirectHandle<Self>, DirectHandle<String>, String, Self>(y),
            ));
        }
        if is_bigint(x.deref_object()) && is_string(y.deref_object()) {
            return BigInt::compare_to_string(
                isolate,
                cast::<DirectHandle<Self>, DirectHandle<BigInt>, BigInt, Self>(x),
                cast::<DirectHandle<Self>, DirectHandle<String>, String, Self>(y),
            );
        }
        if is_string(x.deref_object()) && is_bigint(y.deref_object()) {
            let maybe_result = BigInt::compare_to_string(
                isolate,
                cast::<DirectHandle<Self>, DirectHandle<BigInt>, BigInt, Self>(y),
                cast::<DirectHandle<Self>, DirectHandle<String>, String, Self>(x),
            );
            let mut result = ComparisonResult::Equal;
            if Maybe::<ComparisonResult>::to(&raw const maybe_result, &raw mut result) {
                return just_move::<ComparisonResult>(reverse(result));
            } else {
                return nothing_comparison_result();
            }
        }
        // ES6 section 7.2.11 Abstract Relational Comparison step 6.
        if !Self::to_numeric_direct_handle(isolate, x).to_handle(&raw mut x)
            || !Self::to_numeric_direct_handle(isolate, y).to_handle(&raw mut y)
        {
            return nothing_comparison_result();
        }
        let x_is_number = is_number(x.deref_object());
        let y_is_number = is_number(y.deref_object());
        if x_is_number && y_is_number {
            just_move::<ComparisonResult>(strict_number_compare(
                Self::number_value_object(x.deref_object()),
                Self::number_value_object(y.deref_object()),
            ))
        } else if !x_is_number && !y_is_number {
            just_move::<ComparisonResult>(BigInt::compare_to_bigint(
                cast::<DirectHandle<Self>, DirectHandle<BigInt>, BigInt, Self>(x),
                cast::<DirectHandle<Self>, DirectHandle<BigInt>, BigInt, Self>(y),
            ))
        } else if x_is_number {
            just_move::<ComparisonResult>(reverse(BigInt::compare_to_number(
                cast::<DirectHandle<Self>, DirectHandle<BigInt>, BigInt, Self>(y),
                x,
            )))
        } else {
            just_move::<ComparisonResult>(BigInt::compare_to_number(
                cast::<DirectHandle<Self>, DirectHandle<BigInt>, BigInt, Self>(x),
                y,
            ))
        }
    }

    pub unsafe fn equals(isolate: *mut Isolate, mut x: DirectHandle<Self>, mut y: DirectHandle<Self>) -> Maybe<bool> {
        // This is the generic version of Abstract Equality Comparison. Must be in
        // sync with CodeStubAssembler::Equal.
        loop {
            if is_number(x.deref_object()) {
                if is_number(y.deref_object()) {
                    return just_move::<bool>(strict_number_equals_number(
                        cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Self>(x.deref_object()),
                        cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Self>(y.deref_object()),
                    ));
                } else if is_boolean(y.deref_object()) {
                    return just_move::<bool>(strict_number_equals_number(
                        cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Self>(x.deref_object()),
                        Oddball::to_number(
                            cast::<DirectHandle<Self>, DirectHandle<Oddball>, Oddball, Self>(y).arrow().arrow().arrow(),
                        ),
                    ));
                } else if is_string(y.deref_object()) {
                    return just_move::<bool>(strict_number_equals_number_direct_handle(
                        cast::<DirectHandle<Self>, DirectHandleHeapNumber, Union<Smi, HeapNumber>, Self>(x),
                        String::to_number_direct_handle(
                            isolate,
                            cast::<DirectHandle<Self>, DirectHandle<String>, String, Self>(y),
                        ),
                    ));
                } else if is_bigint(y.deref_object()) {
                    return just_move::<bool>(BigInt::equal_to_number(
                        cast::<DirectHandle<Self>, DirectHandle<BigInt>, BigInt, Self>(y),
                        DirectHandle::<Self>::from_direct_handle_number(cast::<
                            DirectHandle<Self>,
                            DirectHandleHeapNumber,
                            Union<Smi, HeapNumber>,
                            Self,
                        >(x)),
                    ));
                } else if is_js_receiver(y.deref_object()) {
                    if !JSReceiver::to_primitive_direct_handle(
                        isolate,
                        cast::<DirectHandle<Self>, DirectHandle<JSReceiver>, JSReceiver, Self>(y),
                        ToPrimitiveHint::Default,
                    )
                    .to_handle(&raw mut y)
                    {
                        return nothing_bool();
                    }
                } else {
                    return just_move::<bool>(false);
                }
            } else if is_string(x.deref_object()) {
                if is_string(y.deref_object()) {
                    return just_move::<bool>(String::equals_isolate(
                        isolate,
                        cast::<DirectHandle<Self>, DirectHandle<String>, String, Self>(x),
                        cast::<DirectHandle<Self>, DirectHandle<String>, String, Self>(y),
                    ));
                } else if is_number(y.deref_object()) {
                    x = DirectHandle::<Self>::from_direct_handle_number(String::to_number_direct_handle(
                        isolate,
                        cast::<DirectHandle<Self>, DirectHandle<String>, String, Self>(x),
                    ));
                    return just_move::<bool>(strict_number_equals_number(
                        cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Self>(x.deref_object()),
                        cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Self>(y.deref_object()),
                    ));
                } else if is_boolean(y.deref_object()) {
                    x = DirectHandle::<Self>::from_direct_handle_number(String::to_number_direct_handle(
                        isolate,
                        cast::<DirectHandle<Self>, DirectHandle<String>, String, Self>(x),
                    ));
                    return just_move::<bool>(strict_number_equals_number(
                        cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Self>(x.deref_object()),
                        Oddball::to_number(
                            cast::<DirectHandle<Self>, DirectHandle<Oddball>, Oddball, Self>(y).arrow().arrow().arrow(),
                        ),
                    ));
                } else if is_bigint(y.deref_object()) {
                    return BigInt::equal_to_string(
                        isolate,
                        cast::<DirectHandle<Self>, DirectHandle<BigInt>, BigInt, Self>(y),
                        cast::<DirectHandle<Self>, DirectHandle<String>, String, Self>(x),
                    );
                } else if is_js_receiver(y.deref_object()) {
                    if !JSReceiver::to_primitive_direct_handle(
                        isolate,
                        cast::<DirectHandle<Self>, DirectHandle<JSReceiver>, JSReceiver, Self>(y),
                        ToPrimitiveHint::Default,
                    )
                    .to_handle(&raw mut y)
                    {
                        return nothing_bool();
                    }
                } else {
                    return just_move::<bool>(false);
                }
            } else if is_boolean(x.deref_object()) {
                if heap_object::is_oddball(y.deref_object()) {
                    return just_move::<bool>(x.is_identical_to_direct_handle::<Self>(y));
                } else if is_number(y.deref_object()) {
                    return just_move::<bool>(strict_number_equals_number(
                        Oddball::to_number(
                            cast::<DirectHandle<Self>, DirectHandle<Oddball>, Oddball, Self>(x).arrow().arrow().arrow(),
                        ),
                        cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Self>(y.deref_object()),
                    ));
                } else if is_string(y.deref_object()) {
                    y = DirectHandle::<Self>::from_direct_handle_number(String::to_number_direct_handle(
                        isolate,
                        cast::<DirectHandle<Self>, DirectHandle<String>, String, Self>(y),
                    ));
                    return just_move::<bool>(strict_number_equals_number(
                        Oddball::to_number(
                            cast::<DirectHandle<Self>, DirectHandle<Oddball>, Oddball, Self>(x).arrow().arrow().arrow(),
                        ),
                        cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Self>(y.deref_object()),
                    ));
                } else if is_bigint(y.deref_object()) {
                    x = DirectHandle::<Self>::from_handle_number(Oddball::to_number_with_isolate(
                        isolate,
                        cast::<DirectHandle<Self>, DirectHandle<Oddball>, Oddball, Self>(x),
                    ));
                    return just_move::<bool>(BigInt::equal_to_number(
                        cast::<DirectHandle<Self>, DirectHandle<BigInt>, BigInt, Self>(y),
                        x,
                    ));
                } else if is_js_receiver(y.deref_object()) {
                    if !JSReceiver::to_primitive_direct_handle(
                        isolate,
                        cast::<DirectHandle<Self>, DirectHandle<JSReceiver>, JSReceiver, Self>(y),
                        ToPrimitiveHint::Default,
                    )
                    .to_handle(&raw mut y)
                    {
                        return nothing_bool();
                    }
                    x = DirectHandle::<Self>::from_handle_number(Oddball::to_number_with_isolate(
                        isolate,
                        cast::<DirectHandle<Self>, DirectHandle<Oddball>, Oddball, Self>(x),
                    ));
                } else {
                    return just_move::<bool>(false);
                }
            } else if is_symbol(x.deref_object()) {
                if is_symbol(y.deref_object()) {
                    return just_move::<bool>(x.is_identical_to_direct_handle::<Self>(y));
                } else if is_js_receiver(y.deref_object()) {
                    if !JSReceiver::to_primitive_direct_handle(
                        isolate,
                        cast::<DirectHandle<Self>, DirectHandle<JSReceiver>, JSReceiver, Self>(y),
                        ToPrimitiveHint::Default,
                    )
                    .to_handle(&raw mut y)
                    {
                        return nothing_bool();
                    }
                } else {
                    return just_move::<bool>(false);
                }
            } else if is_bigint(x.deref_object()) {
                if is_bigint(y.deref_object()) {
                    return just_move::<bool>(BigInt::equal_to_bigint(
                        cast::<TaggedObject, Tagged<BigInt>, BigInt, Self>(x.deref_object()),
                        cast::<TaggedObject, Tagged<BigInt>, BigInt, Self>(y.deref_object()),
                    ));
                }
                return Self::equals(isolate, y, x);
            } else if is_js_receiver(x.deref_object()) {
                if is_js_receiver(y.deref_object()) {
                    return just_move::<bool>(x.is_identical_to_direct_handle::<Self>(y));
                } else if is_undetectable(y.deref_object()) {
                    return just_move::<bool>(is_undetectable(x.deref_object()));
                } else if is_boolean(y.deref_object()) {
                    y = DirectHandle::<Self>::from_handle_number(Oddball::to_number_with_isolate(
                        isolate,
                        cast::<DirectHandle<Self>, DirectHandle<Oddball>, Oddball, Self>(y),
                    ));
                } else if !JSReceiver::to_primitive_direct_handle(
                    isolate,
                    cast::<DirectHandle<Self>, DirectHandle<JSReceiver>, JSReceiver, Self>(x),
                    ToPrimitiveHint::Default,
                )
                .to_handle(&raw mut x)
                {
                    return nothing_bool();
                }
            } else {
                return just_move::<bool>(is_undetectable(x.deref_object()) && is_undetectable(y.deref_object()));
            }
        }
    }

    pub unsafe fn strict_equals(obj: TaggedObject, that: TaggedObject) -> bool {
        if is_number(obj) {
            if !is_number(that) {
                return false;
            }
            return strict_number_equals_number(
                cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Self>(obj),
                cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Self>(that),
            );
        } else if is_string(obj) {
            if !is_string(that) {
                return false;
            }
            return String::equals(
                cast::<TaggedObject, Tagged<String>, String, Self>(obj).arrow(),
                cast::<TaggedObject, Tagged<String>, String, Self>(that),
            );
        } else if is_bigint(obj) {
            if !is_bigint(that) {
                return false;
            }
            return BigInt::equal_to_bigint(
                cast::<TaggedObject, Tagged<BigInt>, BigInt, Self>(obj),
                cast::<TaggedObject, Tagged<BigInt>, BigInt, Self>(that),
            );
        }
        obj.base.eq(that.base)
    }

    /// ES6 section 12.5.6 The typeof Operator
    pub unsafe fn type_of(isolate: *mut Isolate, object: DirectHandle<Self>) -> Handle<String> {
        if is_number(object.deref_object()) {
            return Handle::from_handle::<InternalizedString>(FactoryBase::<factory::Factory>::number_string_2::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
            ));
        }
        if heap_object::is_oddball(object.deref_object()) {
            return handle::<Tagged<String>, String>(
                Oddball::type_of(cast::<TaggedObject, Tagged<Oddball>, Oddball, Self>(object.deref_object()).arrow()),
                isolate,
            );
        }
        if is_undetectable(object.deref_object()) {
            return Handle::from_handle::<InternalizedString>(FactoryBase::<factory::Factory>::undefined_string(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            ));
        }
        if is_string(object.deref_object()) {
            return Handle::from_handle::<InternalizedString>(FactoryBase::<factory::Factory>::string_string_2::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
            ));
        }
        if is_symbol(object.deref_object()) {
            return Handle::from_handle::<InternalizedString>(FactoryBase::<factory::Factory>::symbol_string_2::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
            ));
        }
        if is_bigint(object.deref_object()) {
            return Handle::from_handle::<InternalizedString>(FactoryBase::<factory::Factory>::bigint_string_2::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
            ));
        }
        if is_callable(object.deref_object()) {
            return Handle::from_handle::<InternalizedString>(FactoryBase::<factory::Factory>::function_string_2::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
            ));
        }
        Handle::from_handle::<InternalizedString>(FactoryBase::<factory::Factory>::object_string_2::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
        ))
    }

    /// ES6 section 12.7 Additive Operators
    pub unsafe fn add(isolate: *mut Isolate, mut lhs: Handle<Self>, mut rhs: Handle<Self>) -> MaybeDirectHandle<Self> {
        if is_number(lhs.deref_object()) && is_number(rhs.deref_object()) {
            return MaybeDirectHandle::from_handle::<Union<Smi, HeapNumber>>(
                FactoryBase::<factory::Factory>::new_number_young(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                    Self::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Self>(
                        lhs.deref_object(),
                    )) + Self::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Self>(
                        rhs.deref_object(),
                    )),
                ),
            );
        } else if is_string(lhs.deref_object()) && is_string(rhs.deref_object()) {
            return MaybeDirectHandle::from_maybe_handle_2::<String>(
                FactoryBase::<factory::Factory>::new_cons_string_left_handle(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                    cast::<Handle<Self>, Handle<String>, String, Self>(lhs),
                    cast::<Handle<Self>, Handle<String>, String, Self>(rhs),
                    AllocationType::Young,
                ),
            );
        }
        if !Self::to_primitive_object_handle(isolate, lhs, ToPrimitiveHint::Default).to(&raw mut lhs) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if !Self::to_primitive_object_handle(isolate, rhs, ToPrimitiveHint::Default).to(&raw mut rhs) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if is_string(lhs.deref_object()) || is_string(rhs.deref_object()) {
            if !Self::to_string_object_handle(isolate, rhs).to_object(&raw mut rhs) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if !Self::to_string_object_handle(isolate, lhs).to_object(&raw mut lhs) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeDirectHandle::from_maybe_handle_2::<String>(
                FactoryBase::<factory::Factory>::new_cons_string_left_handle(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                    cast::<Handle<Self>, Handle<String>, String, Self>(lhs),
                    cast::<Handle<Self>, Handle<String>, String, Self>(rhs),
                    AllocationType::Young,
                ),
            );
        }
        let mut lhs_number = DirectHandleHeapNumber::new();
        let mut rhs_number = DirectHandleHeapNumber::new();
        assign_return_on_exception!(&raw mut rhs_number, Self::to_number_object_handle(isolate, rhs));
        assign_return_on_exception!(&raw mut lhs_number, Self::to_number_object_handle(isolate, lhs));
        MaybeDirectHandle::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<factory::Factory>::new_number_young(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            Self::number_value(lhs_number.deref_3()) + Self::number_value(rhs_number.deref_3()),
        ))
    }

    /// ES6 section 7.3.19 OrdinaryHasInstance (C, O).
    pub unsafe fn ordinary_has_instance(
        isolate: *mut Isolate,
        callable: DirectHandle<UnionHeapNumberBigInt>,
        object: DirectHandle<UnionHeapNumberBigInt>,
    ) -> MaybeHandle<Self> {
        // The {callable} must have a [[Call]] internal method.
        if !is_callable(callable.deref_3().base) {
            return MaybeHandle::from_handle::<False>(FactoryBase::<factory::Factory>::false_value(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase<factory::Factory>));
        }
        // Check if {callable} is a bound function, and if so retrieve its
        // [[BoundTargetFunction]] and use that instead of {callable}.
        if is_js_bound_function(callable.deref_3().base) {
            // Since there is a mutual recursion here, we might run out of stack
            // space for long chains of bound functions.
            stack_check!(isolate, MaybeHandle::<Self>::new());
            let bound_callable = DirectHandle::<UnionJSFunctionJSBoundFunction>::with_object_tagged(
                JSBoundFunction::bound_target_function(
                    cast::<
                        DirectHandle<UnionHeapNumberBigInt>,
                        DirectHandle<JSBoundFunction>,
                        JSBoundFunction,
                        UnionHeapNumberBigInt,
                    >(callable)
                    .arrow()
                    .arrow()
                    .arrow(),
                ),
                isolate,
            );
            return Self::instance_of(
                isolate,
                object,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_callable(bound_callable),
            );
        }
        // If {object} is not a receiver, return false.
        if !is_js_receiver(object.deref_3().base) {
            return MaybeHandle::from_handle::<False>(FactoryBase::<factory::Factory>::false_value(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase<factory::Factory>));
        }
        // Get the "prototype" of {callable}; raise an error if it's not a receiver.
        let mut prototype = DirectHandle::<Self>::new();
        if !Self::get_property_isolate(
            isolate,
            callable,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<factory::Factory>::prototype_string(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            )),
        )
        .to_direct_handle(&raw mut prototype)
        {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if !is_js_receiver(prototype.deref_object()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args_object(
                        Isolate::factory(isolate),
                        MessageTemplate::InstanceofNonobjectProto,
                        prototype,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Return whether or not {prototype} is in the prototype chain of {object}.
        let result = JSReceiver::has_in_prototype_chain(
            isolate,
            cast::<DirectHandle<UnionHeapNumberBigInt>, DirectHandle<JSReceiver>, JSReceiver, UnionHeapNumberBigInt>(
                object,
            ),
            prototype,
        );
        if result.is_nothing() {
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle::<Boolean>(FactoryBase::<factory::Factory>::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            Maybe::<bool>::from_just(&raw const result),
        ))
    }

    /// ES6 section 12.10.4 Runtime Semantics: InstanceofOperator(O, C)
    pub unsafe fn instance_of(
        isolate: *mut Isolate,
        object: DirectHandle<UnionHeapNumberBigInt>,
        callable: DirectHandle<UnionHeapNumberBigInt>,
    ) -> MaybeHandle<Self> {
        // The {callable} must be a receiver.
        if !is_js_receiver(callable.deref_3().base) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error(
                        Isolate::factory(isolate),
                        MessageTemplate::NonObjectInInstanceOfCheck,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Lookup the @@hasInstance method on {callable}.
        let mut inst_of_handler = DirectHandle::<Self>::new();
        if !Self::get_method(
            isolate,
            cast::<DirectHandle<UnionHeapNumberBigInt>, DirectHandle<JSReceiver>, JSReceiver, UnionHeapNumberBigInt>(
                callable,
            ),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<factory::Factory>::has_instance_symbol::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            )),
        )
        .to(&raw mut inst_of_handler)
        {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if !is_undefined_object(inst_of_handler.deref_object()) {
            // Call the {inst_of_handler} on the {callable}.
            let mut result = DirectHandle::<Self>::new();
            let mut args: [DirectHandle<Self>; 1] = [DirectHandle::<Self>::from_direct_handle_js_any(object)];
            if !Execution::call(
                isolate,
                inst_of_handler,
                DirectHandle::<Self>::from_direct_handle_js_any(callable),
                vector_of_array_ref::<DirectHandle<Self>, 1>(&raw mut args).to_object_direct_handle_vector(),
            )
            .to_direct_handle(&raw mut result)
            {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeHandle::from_handle::<Boolean>(FactoryBase::<factory::Factory>::to_boolean(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                Self::boolean_value::<Isolate>(result.deref_object(), isolate),
            ));
        }
        // The {callable} must have a [[Call]] internal method.
        if !is_callable(callable.deref_3().base) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error(
                        Isolate::factory(isolate),
                        MessageTemplate::NonCallableInInstanceOfCheck,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Fall back to ordinary_has_instance with {callable} and {object}.
        let mut result = Handle::<Self>::new();
        if !Self::ordinary_has_instance(isolate, callable, object).to(&raw mut result) {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeHandle::from_handle::<Self>(result)
    }

    /// ES6 section 7.3.9 GetMethod
    pub unsafe fn get_method(
        isolate: *mut Isolate,
        receiver: DirectHandle<JSReceiver>,
        name: DirectHandle<Name>,
    ) -> MaybeDirectHandle<Self> {
        let mut func = Handle::<Self>::new();
        if !JSReceiver::get_property(isolate, receiver, name).to(&raw mut func) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if is_null_or_undefined(func.deref_object()) {
            return MaybeDirectHandle::from_handle::<Undefined>(FactoryBase::<factory::Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            ));
        }
        if !is_callable(func.deref_object()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args_and_args_and_args_object_handle(
                        Isolate::factory(isolate),
                        MessageTemplate::PropertyNotFunction,
                        func,
                        name,
                        receiver,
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
        MaybeDirectHandle::from_handle::<Self>(func)
    }
}

pub unsafe fn create_list_from_array_like_fast_path(
    isolate: *mut Isolate,
    object: DirectHandle<Object>,
    element_types: ElementTypes,
) -> MaybeDirectHandle<FixedArray> {
    if matches!(element_types, ElementTypes::All) {
        if is_js_array(object.deref_object()) {
            let array = cast::<DirectHandle<Object>, DirectHandle<JSArray>, JSArray, Object>(object);
            let mut length: u32 = 0;
            if !JSArray::has_array_prototype(array.arrow().arrow().arrow(), isolate)
                || !Object::to_uint32(JSArray::length(array.arrow().arrow().arrow()).base, &raw mut length)
                || !JSObject::has_fast_elements(array.arrow().arrow().arrow() as *const JSObject)
                || !JSObject::prototype_has_no_elements(
                    isolate,
                    <Tagged<JSObject>>::from_tagged::<JSArray>(array.deref()),
                )
            {
                return MaybeDirectHandle::new();
            }
            let object_2 = JSObject::get_elements_accessor(array.arrow().arrow().arrow() as *const JSObject);
            return MaybeDirectHandle::from_handle::<FixedArray>(((**(object_2
                as *const *const ElementsAccessorVtable))
                .create_list_from_array_like)(
                object_2,
                isolate,
                rt::same_bytes(DirectHandle::<JSObject>::from_direct_handle_js_array(array)),
                length,
            ));
        } else if is_js_typed_array(object.deref_object()) {
            let array = cast::<DirectHandle<Object>, DirectHandle<JSTypedArray>, JSTypedArray, Object>(object);
            let mut length = JSTypedArray::get_length(array.arrow().arrow().arrow());
            if JSArrayBufferView::is_detached_or_out_of_bounds(array.arrow().arrow().arrow() as *const JSArrayBufferView)
                || length > FixedArray::MAX_LENGTH as usize
            {
                return MaybeDirectHandle::new();
            }
            const { assert!(FixedArray::MAX_LENGTH <= u32::MAX) };
            let object_2 = JSObject::get_elements_accessor(array.arrow().arrow().arrow() as *const JSObject);
            return MaybeDirectHandle::from_handle::<FixedArray>(((**(object_2
                as *const *const ElementsAccessorVtable))
                .create_list_from_array_like)(
                object_2,
                isolate,
                rt::same_bytes(DirectHandle::<JSObject>::from_direct_handle_js_typed_array(array)),
                length as u32,
            ));
        }
    }
    MaybeDirectHandle::new()
}

impl Object {
    /// ES6 section 7.3.17 CreateListFromArrayLike
    pub unsafe fn create_list_from_array_like(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        element_types: ElementTypes,
    ) -> MaybeDirectHandle<FixedArray> {
        // Fast-path for JSArray and JSTypedArray.
        let fast_result = create_list_from_array_like_fast_path(isolate, object, element_types);
        if !fast_result.is_null() {
            return fast_result;
        }
        // 1. ReturnIfAbrupt(object).
        // 2. (default elementTypes -- not applicable.)
        // 3. If Type(obj) is not Object, throw a TypeError exception.
        if !is_js_receiver(object.deref_object()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::CalledOnNonObject,
                        FactoryBase::<factory::Factory>::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                            c"CreateListFromArrayLike".as_ptr(),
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
        // 4. Let len be ? ToLength(? Get(obj, "length")).
        let receiver = cast::<DirectHandle<Self>, DirectHandle<JSReceiver>, JSReceiver, Self>(object);
        let mut raw_length_number = DirectHandle::<Self>::new();
        if !Self::get_length_from_array_like(isolate, receiver).to(&raw mut raw_length_number) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut len: u32 = 0;
        if !Self::to_uint32(raw_length_number.deref_object(), &raw mut len) || len > FixedArray::MAX_LENGTH {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::InvalidArrayLength)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 5. Let list be an empty List.
        let list = DirectHandle::<FixedArray>::from_handle(FactoryBase::<factory::Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            len,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        // 6. Let index be 0.
        // 7. Repeat while index < len:
        let mut index: u32 = 0;
        while index < len {
            // 7a. Let indexName be ToString(index).
            // 7b. Let next be ? Get(obj, indexName).
            let mut next = DirectHandle::<Self>::new();
            if !JSReceiver::get_element(isolate, receiver, index).to_direct_handle(&raw mut next) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            match element_types {
                ElementTypes::All => {
                    // Nothing to do.
                }
                ElementTypes::StringAndSymbol => {
                    // 7c. If Type(next) is not an element of elementTypes, throw a
                    //     type_error exception.
                    if !is_name(next.deref_object()) {
                        Isolate::throw(
                            isolate,
                            TaggedObject::from_tagged_impl(
                                factory::Factory::new_type_error_with_args_object(
                                    Isolate::factory(isolate),
                                    MessageTemplate::NotPropertyName,
                                    next,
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
                    // 7d. Append next as the last element of list.
                    // Internalize on the fly so we can use pointer identity later.
                    next = DirectHandle::<Self>::from_direct_handle_name(factory::Factory::internalize_name_name_2(
                        Isolate::factory(isolate),
                        cast::<DirectHandle<Self>, DirectHandle<Name>, Name, Self>(next),
                    ));
                }
            }
            <TaggedArrayBase<FixedArray, Self>>::set_value(
                list.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Self>,
                index,
                next.deref_object(),
                DEFAULT_MODE,
            );
            // 7e. Set index to index + 1. (See loop header.)
            index += 1;
        }
        // 8. Return list.
        MaybeDirectHandle::from_direct_handle(list)
    }

    /// Get length property and apply to_length.
    pub unsafe fn get_length_from_array_like(
        isolate: *mut Isolate,
        object: DirectHandle<JSReceiver>,
    ) -> MaybeDirectHandle<Self> {
        let mut val = DirectHandle::<Self>::new();
        let key =
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<factory::Factory>::length_string(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            ));
        assign_return_on_exception!(&raw mut val, JSReceiver::get_property(isolate, object, key));
        MaybeDirectHandle::from_maybe_handle(Self::to_length(isolate, val))
    }

    pub unsafe fn instantiate_if_lazy_closure(it: *mut LookupIterator, value: DirectHandle<Self>) -> MaybeHandle<Self> {
        let mut shared = DirectHandle::<SharedFunctionInfo>::new();
        if try_cast_object_direct_handle::<SharedFunctionInfo, (), (), (), ()>(value, &raw mut shared) {
            let holder = LookupIterator::get_holder::<JSObject>(it);
            let mut closure_info = <Tagged<PrototypeSharedClosureInfo>>::new();
            if Map::try_get_prototype_shared_closure_info(
                HeapObject::map(holder.arrow().arrow().arrow() as *const HeapObject).arrow(),
                &raw mut closure_info,
            ) {
                let current_slot = SharedFunctionInfo::feedback_slot(shared.arrow().arrow().arrow()) as i32;
                let feedback_cell = DirectHandle::<FeedbackCell>::with_object(
                    <TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>>::get_u32(
                        PrototypeSharedClosureInfo::closure_feedback_cell_array(closure_info.arrow()).arrow()
                            as *const TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>,
                        current_slot as u32,
                    ),
                    LookupIterator::isolate(it),
                );
                let val: Handle<JSFunction> = {
                    rt::local!(
                        t = JSFunctionBuilder::construct(
                            LookupIterator::isolate(it),
                            shared,
                            DirectHandle::<Context>::make(
                                PrototypeSharedClosureInfo::context(closure_info.arrow()),
                                LookupIterator::isolate(it)
                            )
                        )
                    );
                    JSFunctionBuilder::build(JSFunctionBuilder::set_allocation_type(
                        JSFunctionBuilder::set_feedback_cell(t, feedback_cell),
                        AllocationType::Young,
                    ))
                };
                rt::local!(
                    it2 = LookupIterator::construct(
                        LookupIterator::isolate(it),
                        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(holder),
                        LookupIterator::get_name(it),
                        LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                    )
                );
                let result = Maybe::<bool>::to_checked(&Self::set_property(
                    it2,
                    DirectHandle::<Self>::from_handle_js_function(val),
                    StoreOrigin::Named,
                    nothing_should_throw(),
                ));
                // This store must not throw and must not fail.
                rt::check!(result, v8_fatal, c"result");
                return MaybeHandle::from_handle::<JSFunction>(val);
            } else {
                // If there is still and SFI stored as property at this stage,
                // there should be a closure info for it.
                unreachable!();
            }
        }
        MaybeHandle::new()
    }

    pub unsafe fn get_property(it: *mut LookupIterator, is_global_reference: bool) -> MaybeHandle<Self> {
        loop {
            'next: {
                match LookupIterator::state(it) {
                    LookupIteratorState::TRANSITION => {
                        unreachable!();
                    }
                    LookupIteratorState::JSPROXY => {
                        let mut was_found = false;
                        let mut receiver = LookupIterator::get_receiver(it);
                        // In case of global IC, the receiver is the global object. Replace by
                        // the global proxy.
                        if is_js_global_object(receiver.deref_3().base) {
                            receiver = DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_global_proxy(
                                direct_handle_tagged::<Tagged<JSGlobalProxy>, JSGlobalProxy>(
                                    JSGlobalObject::global_proxy(
                                        cast::<
                                            TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                                            Tagged<JSGlobalObject>,
                                            JSGlobalObject,
                                            UnionHeapNumberBigInt,
                                        >(receiver.deref_3())
                                        .arrow(),
                                    ),
                                    LookupIterator::isolate(it),
                                ),
                            );
                        }
                        if is_global_reference {
                            let maybe = JSProxy::has_property(
                                LookupIterator::isolate(it),
                                LookupIterator::get_holder::<JSProxy>(it),
                                LookupIterator::get_name(it),
                            );
                            if maybe.is_nothing() {
                                return MaybeHandle::new();
                            }
                            if !Maybe::<bool>::from_just(&raw const maybe) {
                                LookupIterator::not_found(it);
                                return MaybeHandle::from_handle::<Undefined>(
                                    FactoryBase::<factory::Factory>::undefined_value(Isolate::factory(
                                        LookupIterator::isolate(it),
                                    )
                                        as *mut FactoryBase<factory::Factory>),
                                );
                            }
                        }
                        let mut result = JSProxy::get_property(
                            LookupIterator::isolate(it),
                            LookupIterator::get_holder::<JSProxy>(it),
                            LookupIterator::get_name(it),
                            receiver,
                            &raw mut was_found,
                        );
                        if !was_found && !is_global_reference {
                            LookupIterator::not_found(it);
                        }
                        return MaybeHandle::from_maybe_handle::<UnionHeapNumberBigInt>(result);
                    }
                    LookupIteratorState::WASM_OBJECT => {
                        // Continue to the prototype, if present.
                    }
                    LookupIteratorState::INTERCEPTOR => {
                        let mut done = false;
                        let mut result = Handle::<UnionHeapNumberBigInt>::new();
                        if !JSObject::get_property_with_interceptor(it, &raw mut done).to(&raw mut result) {
                            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                        }
                        if done {
                            return MaybeHandle::from_handle::<UnionHeapNumberBigInt>(result);
                        }
                    }
                    LookupIteratorState::ACCESS_CHECK => {
                        if LookupIterator::has_access(it) {
                            break 'next;
                        }
                        return MaybeHandle::from_maybe_handle::<UnionHeapNumberBigInt>(
                            JSObject::get_property_with_failed_access_check(it),
                        );
                    }
                    LookupIteratorState::MODULE_NAMESPACE => {
                        if JSDeferredModuleNamespace::triggers_evaluation(it) {
                            let isolate = LookupIterator::isolate(it);
                            JSDeferredModuleNamespace::evaluate_module_sync(
                                isolate,
                                LookupIterator::get_holder::<JSDeferredModuleNamespace>(it),
                            );
                            return_exception_if_exception!(isolate);
                        }
                        JSModuleNamespace::maybe_count_missing_default_with_star_export(it);
                    }
                    LookupIteratorState::ACCESSOR => {
                        return MaybeHandle::<Self>::from_maybe_handle::<UnionHeapNumberBigInt>(
                            Self::get_property_with_accessor(it),
                        );
                    }
                    LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => {
                        return MaybeHandle::<Self>::from_handle::<Undefined>(
                            FactoryBase::<factory::Factory>::undefined_value(Isolate::factory(LookupIterator::isolate(
                                it,
                            ))
                                as *mut FactoryBase<factory::Factory>),
                        );
                    }
                    LookupIteratorState::DATA => {
                        if !(*V8_FLAGS.p()).proto_assign_seq_lazy_func_opt.to_bool() {
                            return MaybeHandle::from_handle::<Self>(LookupIterator::get_data_value(
                                it,
                                StrongAlias::<AllowAllocationTag, bool>::from_move(true),
                            ));
                        } else {
                            let value = DirectHandle::<Self>::from_handle(LookupIterator::get_data_value(
                                it,
                                StrongAlias::<AllowAllocationTag, bool>::from_move(true),
                            ));
                            let ret_ = Self::instantiate_if_lazy_closure(it, value);
                            if !ret_.is_empty() {
                                return ret_;
                            }
                            return MaybeHandle::from_handle::<Self>(indirect_handle_with_isolate::<Self>(
                                value,
                                LookupIterator::isolate(it),
                            ));
                        }
                    }
                    LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                        return MaybeHandle::<Self>::from_handle::<Self>(LookupIterator::get_string_property_value(
                            it,
                            StrongAlias::<AllowAllocationTag, bool>::from_move(true),
                        ));
                    }
                    LookupIteratorState::NOT_FOUND => {
                        if LookupIterator::is_any_private_name(it) {
                            let private_symbol = cast::<DirectHandle<Name>, DirectHandle<Symbol>, Symbol, Name>(
                                LookupIterator::name(it),
                            );
                            let name_string = DirectHandle::<String>::with_object(
                                cast::<TaggedStringUnion, Tagged<String>, String, Union<String, Undefined>>(
                                    Symbol::description(private_symbol.arrow().arrow().arrow()),
                                ),
                                LookupIterator::isolate(it),
                            );
                            if Symbol::is_private_brand(private_symbol.arrow().arrow().arrow()) {
                                let class_name: DirectHandle<String> =
                                    if String::length(name_string.arrow().arrow().arrow()) == 0 {
                                        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<
                                            factory::Factory,
                                        >::anonymous_string::<
                                            Isolate,
                                        >(
                                            Isolate::factory(
                                            LookupIterator::isolate(it),
                                        )
                                            as *mut FactoryBase<factory::Factory>
                                        ))
                                    } else {
                                        name_string
                                    };
                                let isolate = LookupIterator::isolate(it);
                                Isolate::throw(
                                    isolate,
                                    TaggedObject::from_tagged_impl(
                                        factory::Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                                            Isolate::factory(isolate),
                                            MessageTemplate::InvalidPrivateBrandInstance,
                                            class_name,
                                        )
                                        .deref()
                                        .base
                                        .base,
                                    ),
                                    std::ptr::null_mut::<MessageLocation>(),
                                    false,
                                );
                                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                            }
                            let isolate = LookupIterator::isolate(it);
                            Isolate::throw(
                                isolate,
                                TaggedObject::from_tagged_impl(
                                    factory::Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                                        Isolate::factory(isolate),
                                        MessageTemplate::InvalidPrivateMemberRead,
                                        name_string,
                                    )
                                    .deref()
                                    .base
                                    .base,
                                ),
                                std::ptr::null_mut::<MessageLocation>(),
                                false,
                            );
                            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                        }
                        return MaybeHandle::from_handle::<Undefined>(
                            FactoryBase::<factory::Factory>::undefined_value(Isolate::factory(LookupIterator::isolate(
                                it,
                            ))
                                as *mut FactoryBase<factory::Factory>),
                        );
                    }
                }
            }
            LookupIterator::next(it);
        }
    }
}

impl JSProxy {
    /// ES6 9.5.8
    pub unsafe fn get_property(
        isolate: *mut Isolate,
        proxy: DirectHandle<Self>,
        name: DirectHandle<Name>,
        receiver: DirectHandle<UnionHeapNumberBigInt>,
        was_found: *mut bool,
    ) -> MaybeHandle<UnionHeapNumberBigInt> {
        *was_found = true;
        stack_check!(isolate, MaybeHandle::<UnionHeapNumberBigInt>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE));
        let trap_name = DirectHandle::<Name>::from_handle_internalized_string(
            FactoryBase::<factory::Factory>::get_string(Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>),
        );
        // 1. Assert: IsPropertyKey(P) is true.
        // 2. Let handler be the value of the [[ProxyHandler]] internal slot of O.
        let handler =
            DirectHandleNullJSPrototype::with_object_tagged(Self::handler(proxy.arrow().arrow().arrow()), isolate);
        // 3. If handler is null, throw a TypeError exception.
        // 4. Assert: Type(handler) is Object.
        if Self::is_revoked(proxy.arrow().arrow().arrow()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                        Isolate::factory(isolate),
                        MessageTemplate::ProxyRevoked,
                        trap_name,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 5. Let target be the value of the [[ProxyTarget]] internal slot of O.
        let target = DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(Self::target(
                proxy.arrow().arrow().arrow(),
            )),
            isolate,
        );
        // 6. Let trap be ? GetMethod(handler, "get").
        let mut trap = DirectHandle::<Object>::new();
        if !Object::get_method(
            isolate,
            cast::<DirectHandleNullJSPrototype, DirectHandle<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(handler),
            trap_name,
        )
        .to(&raw mut trap)
        {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 7. If trap is undefined, then
        if is_undefined_object(trap.deref_object()) {
            // 7.a Return target.[[Get]](P, Receiver).
            rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
            rt::local!(
                it = LookupIterator::construct_with_key_and_lookup_start_object(
                    isolate,
                    receiver,
                    *key,
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(target),
                    LookupIteratorConfiguration::DEFAULT
                )
            );
            let result = cast::<MaybeHandle<Object>, MaybeHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(
                Object::get_property(it, false),
            );
            *was_found = LookupIterator::is_found(it);
            return result;
        }
        // 8. Let trapResult be ? Call(trap, handler, «target, P, Receiver»).
        let mut trap_result = Handle::<Object>::new();
        let mut args: [DirectHandle<Object>; 3] = [
            DirectHandle::<Object>::from_direct_handle_js_receiver(target),
            DirectHandle::<Object>::from_direct_handle_name(name),
            DirectHandle::<Object>::from_direct_handle_js_any(receiver),
        ];
        if !Execution::call(
            isolate,
            trap,
            DirectHandle::<Object>::from_direct_handle_js_prototype(handler),
            vector_of_array_ref::<DirectHandle<Object>, 3>(&raw mut args).to_object_direct_handle_vector(),
        )
        .to(&raw mut trap_result)
        {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let result = Self::check_get_set_trap_result(
            isolate,
            name,
            target,
            DirectHandle::<Object>::from_handle(trap_result),
            AccessKind::Get,
        );
        if result.is_null() {
            return MaybeHandle::new();
        }
        // 11. Return trap_result
        MaybeHandle::from_handle::<UnionHeapNumberBigInt>(cast::<
            Handle<Object>,
            Handle<UnionHeapNumberBigInt>,
            UnionHeapNumberBigInt,
            Object,
        >(trap_result))
    }

    pub unsafe fn check_get_set_trap_result(
        isolate: *mut Isolate,
        name: DirectHandle<Name>,
        target: DirectHandle<JSReceiver>,
        trap_result: DirectHandle<Object>,
        access_kind: AccessKind,
    ) -> MaybeDirectHandle<UnionHeapNumberBigInt> {
        // 9. Let targetDesc be ? target.[[GetOwnProperty]](P).
        let mut target_desc = PropertyDescriptor::new();
        let target_found = JSReceiver::get_own_property_descriptor_isolate(
            isolate,
            target,
            DirectHandle::<Object>::from_direct_handle_name(name),
            &raw mut target_desc,
        );
        if target_found.is_empty() {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 10. If targetDesc is not undefined, then
        if Maybe::<bool>::from_just(&raw const target_found) {
            // 10.a. If is_data_descriptor(targetDesc) and targetDesc.[[Configurable]] is
            //       false and targetDesc.[[Writable]] is false, then
            // 10.a.i. If SameValue(trapResult, targetDesc.[[Value]]) is false,
            //        throw a type_error exception.
            let mut inconsistent = PropertyDescriptor::is_data_descriptor(&raw mut target_desc)
                && !PropertyDescriptor::configurable(&raw const target_desc)
                && !PropertyDescriptor::writable(&raw const target_desc)
                && !Object::same_value(
                    trap_result.deref_object(),
                    PropertyDescriptor::value(&raw const target_desc).deref_3().base,
                );
            if inconsistent {
                if matches!(access_kind, AccessKind::Get) {
                    Isolate::throw(
                        isolate,
                        TaggedObject::from_tagged_impl(
                            factory::Factory::new_type_error_with_args_and_args_and_args_name(
                                Isolate::factory(isolate),
                                MessageTemplate::ProxyGetNonConfigurableData,
                                name,
                                PropertyDescriptor::value(&raw const target_desc),
                                trap_result,
                            )
                            .deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                } else {
                    Isolate::throw(
                        isolate,
                        TaggedObject::from_tagged_impl(
                            factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                                Isolate::factory(isolate),
                                MessageTemplate::ProxySetFrozenData,
                                name,
                            )
                            .deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeDirectHandle::new();
                }
            }
            // 10.b. If is_accessor_descriptor(targetDesc) and targetDesc.[[Configurable]]
            //       is false and targetDesc.[[Get]] is undefined, then
            // 10.b.i. If trapResult is not undefined, throw a type_error exception.
            if matches!(access_kind, AccessKind::Get) {
                inconsistent = PropertyDescriptor::is_accessor_descriptor(&raw mut target_desc)
                    && !PropertyDescriptor::configurable(&raw const target_desc)
                    && is_undefined_object(PropertyDescriptor::get(&raw const target_desc).deref_3().base)
                    && !is_undefined_object(trap_result.deref_object());
            } else {
                inconsistent = PropertyDescriptor::is_accessor_descriptor(&raw mut target_desc)
                    && !PropertyDescriptor::configurable(&raw const target_desc)
                    && is_undefined_object(PropertyDescriptor::set(&raw const target_desc).deref_3().base);
            }
            if inconsistent {
                if matches!(access_kind, AccessKind::Get) {
                    Isolate::throw(
                        isolate,
                        TaggedObject::from_tagged_impl(
                            factory::Factory::new_type_error_with_args_and_args_object_direct_handle::<Name>(
                                Isolate::factory(isolate),
                                MessageTemplate::ProxyGetNonConfigurableAccessor,
                                name,
                                trap_result,
                            )
                            .deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                } else {
                    Isolate::throw(
                        isolate,
                        TaggedObject::from_tagged_impl(
                            factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                                Isolate::factory(isolate),
                                MessageTemplate::ProxySetFrozenAccessor,
                                name,
                            )
                            .deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeDirectHandle::new();
                }
            }
        }
        MaybeDirectHandle::from_direct_handle(cast::<
            DirectHandle<Object>,
            DirectHandle<UnionHeapNumberBigInt>,
            UnionHeapNumberBigInt,
            Object,
        >(trap_result))
    }
}

impl Object {
    pub unsafe fn to_int32_object(obj: TaggedObject, value: *mut i32) -> bool {
        if is_smi_object(obj) {
            *value = Smi::to_int(obj);
            return true;
        }
        if is_heap_number(obj) {
            let num = HeapNumber::value(cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Self>(obj).arrow());
            // Check range before conversion to avoid undefined behavior.
            if num >= MIN_INT as f64 && num <= MAX_INT as f64 && fast_i2_d(fast_d2_i(num)) == num {
                *value = fast_d2_i(num);
                return true;
            }
        }
        false
    }
}

impl JSProxy {
    /// ES6 9.5.1
    /// ES6 9.5.1
    /// static
    pub unsafe fn get_prototype(proxy: DirectHandle<Self>) -> MaybeDirectHandleJSPrototype {
        let isolate = Isolate::Current();
        let trap_name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<factory::Factory>::get_prototype_of_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
            ),
        );
        stack_check!(isolate, MaybeDirectHandleJSPrototype::new());
        // 1. Let handler be the value of the [[ProxyHandler]] internal slot.
        // 2. If handler is null, throw a TypeError exception.
        // 3. Assert: Type(handler) is Object.
        // 4. Let target be the value of the [[ProxyTarget]] internal slot.
        if Self::is_revoked(proxy.arrow().arrow().arrow()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                        Isolate::factory(isolate),
                        MessageTemplate::ProxyRevoked,
                        trap_name,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandleJSPrototype::from_null_maybe_type(NULL_MAYBE);
        }
        let target = DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(Self::target(
                proxy.arrow().arrow().arrow(),
            )),
            isolate,
        );
        let handler = DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(Self::handler(
                proxy.arrow().arrow().arrow(),
            )),
            isolate,
        );
        // 5. Let trap be ? GetMethod(handler, "getPrototypeOf").
        let mut trap = DirectHandle::<Object>::new();
        if !Object::get_method(isolate, handler, DirectHandle::<Name>::from_direct_handle(trap_name)).to(&raw mut trap)
        {
            return MaybeDirectHandleJSPrototype::from_null_maybe_type(NULL_MAYBE);
        }
        // 6. If trap is undefined, then return target.[[GetPrototypeOf]]().
        if is_undefined_object(trap.deref_object()) {
            return JSReceiver::get_prototype(isolate, target);
        }
        // 7. Let handlerProto be ? Call(trap, handler, «target»).
        let mut args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_direct_handle_js_receiver(target)];
        let mut handler_proto_result = DirectHandle::<Object>::new();
        if !Execution::call(
            isolate,
            trap,
            DirectHandle::<Object>::from_direct_handle_js_receiver(handler),
            vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut args).to_object_direct_handle_vector(),
        )
        .to_direct_handle(&raw mut handler_proto_result)
        {
            return MaybeDirectHandleJSPrototype::from_null_maybe_type(NULL_MAYBE);
        }
        // 8. If Type(handlerProto) is neither Object nor Null, throw a TypeError.
        let mut handler_proto = DirectHandleNullJSPrototype::new();
        if !try_cast_object_direct_handle::<
            Union<JSReceiver, Null>,
            CastTraitsImpl<JSReceiver>,
            CastTraitsJSReceiver,
            CastTraitsImpl<Null>,
            CastTraitsNull,
        >(handler_proto_result, &raw mut handler_proto)
        {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error(
                        Isolate::factory(isolate),
                        MessageTemplate::ProxyGetPrototypeOfInvalid,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandleJSPrototype::from_null_maybe_type(NULL_MAYBE);
        }
        // 9. Let extensibleTarget be ? IsExtensible(target).
        let is_extensible = JSReceiver::is_extensible(isolate, target);
        maybe_return!(is_extensible, MaybeDirectHandleJSPrototype::new());
        // 10. If extensibleTarget is true, return handlerProto.
        if Maybe::<bool>::from_just(&raw const is_extensible) {
            return MaybeDirectHandleJSPrototype::from_direct_handle(handler_proto);
        }
        // 11. Let targetProto be ? target.[[GetPrototypeOf]]().
        let mut target_proto = DirectHandleNullJSPrototype::new();
        if !JSReceiver::get_prototype(isolate, target).to(&raw mut target_proto) {
            return MaybeDirectHandleJSPrototype::from_null_maybe_type(NULL_MAYBE);
        }
        // 12. If SameValue(handlerProto, targetProto) is false, throw a TypeError.
        if !Object::same_value(
            TaggedObject::from_tagged_impl(handler_proto.deref_2().base.base),
            TaggedObject::from_tagged_impl(target_proto.deref_2().base.base),
        ) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error(
                        Isolate::factory(isolate),
                        MessageTemplate::ProxyGetPrototypeOfNonExtensible,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandleJSPrototype::from_null_maybe_type(NULL_MAYBE);
        }
        // 13. Return handlerProto.
        MaybeDirectHandleJSPrototype::from_direct_handle(handler_proto)
    }
}

impl Object {
    pub unsafe fn get_property_with_accessor_with_info(
        it: *mut LookupIterator,
        info: DirectHandle<AccessorInfo>,
    ) -> MaybeHandle<UnionHeapNumberBigInt> {
        let isolate = LookupIterator::isolate(it);
        let name = LookupIterator::get_name(it);
        if !AccessorInfo::has_getter(info.arrow().arrow().arrow(), isolate) {
            return MaybeHandle::from_handle::<Undefined>(FactoryBase::<factory::Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            ));
        }
        rt::object!(args = PropertyCallbackArguments::construct(isolate, LookupIterator::get_holder_for_api(it)));
        let result = PropertyCallbackArguments::call_accessor_getter(args, isolate, info, name);
        if Isolate::has_exception(isolate) {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let reboxed_result = Handle::<UnionHeapNumberBigInt>::with_object_tagged_2(result.deref_3(), isolate);
        if AccessorInfo::replace_on_access(info.arrow().arrow().arrow()) {
            if Accessors::replace_accessor_with_data_property(
                isolate,
                PropertyCallbackArguments::holder(args),
                name,
                DirectHandle::<Self>::from_direct_handle_js_any(result),
            )
            .is_empty()
            {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        MaybeHandle::from_handle::<UnionHeapNumberBigInt>(reboxed_result)
    }

    pub unsafe fn get_property_with_accessor(it: *mut LookupIterator) -> MaybeHandle<UnionHeapNumberBigInt> {
        let isolate = LookupIterator::isolate(it);
        let structure = LookupIterator::get_accessors(it);
        // We should never get here to initialize a const with the hole value since a
        // const declaration would conflict with the getter.
        // API style callbacks.
        if is_accessor_info(structure.deref_object()) {
            return Self::get_property_with_accessor_with_info(
                it,
                cast::<DirectHandle<Self>, DirectHandle<AccessorInfo>, AccessorInfo, Self>(structure),
            );
        }
        let accessor_pair = cast::<DirectHandle<Self>, DirectHandle<AccessorPair>, AccessorPair, Self>(structure);
        // AccessorPair with 'cached' private property.
        if LookupIterator::try_lookup_cached_property_with_accessor(it, accessor_pair) {
            return cast::<MaybeHandle<Self>, MaybeHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Self>(
                Self::get_property(it, false),
            );
        }
        // Regular accessor.
        let getter = DirectHandle::<Self>::with_object_object(
            AccessorPair::getter(accessor_pair.arrow().arrow().arrow()),
            isolate,
        );
        let mut receiver = LookupIterator::get_receiver(it);
        // In case of global IC, the receiver is the global object. Replace by the
        // global proxy.
        if is_js_global_object(receiver.deref_3().base) {
            receiver =
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_global_proxy(direct_handle_tagged::<
                    Tagged<JSGlobalProxy>,
                    JSGlobalProxy,
                >(
                    JSGlobalObject::global_proxy(
                        cast::<
                            TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                            Tagged<JSGlobalObject>,
                            JSGlobalObject,
                            UnionHeapNumberBigInt,
                        >(receiver.deref_3())
                        .arrow(),
                    ),
                    isolate,
                ));
        }
        if is_function_template_info(getter.deref_object()) {
            let holder = LookupIterator::get_holder::<JSObject>(it);
            rt::object!(
                save = SaveAndSwitchContext::construct(
                    isolate,
                    <Tagged<Context>>::from_tagged::<NativeContext>(*optional::<Tagged<NativeContext>>::value_mut_3(
                        &mut JSReceiver::get_creation_context(holder.arrow().arrow().arrow() as *const JSReceiver)
                    ))
                )
            );
            return cast::<MaybeHandle<Self>, MaybeHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Self>(
                Builtins::invoke_api_function(
                    isolate,
                    false,
                    cast::<DirectHandle<Self>, DirectHandle<FunctionTemplateInfo>, FunctionTemplateInfo, Self>(getter),
                    DirectHandle::<Self>::from_direct_handle_js_any(receiver),
                    ConstVector::<DirectHandle<Self>>::new(),
                    DirectHandle::<HeapObject>::from_handle_undefined(
                        FactoryBase::<factory::Factory>::undefined_value(
                            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                        ),
                    ),
                    SideEffectType::HasSideEffect,
                ),
            );
        } else if is_callable(getter.deref_object()) {
            // TODO(rossberg): nicer would be to cast to some JSCallable here...
            return Self::get_property_with_defined_getter(
                receiver,
                cast::<DirectHandle<Self>, DirectHandle<JSReceiver>, JSReceiver, Self>(getter),
            );
        }
        // Getter is not a function.
        MaybeHandle::from_handle::<Undefined>(FactoryBase::<factory::Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
        ))
    }

    pub unsafe fn set_property_with_accessor(
        it: *mut LookupIterator,
        info: DirectHandle<AccessorInfo>,
        value: DirectHandle<Self>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        let isolate = LookupIterator::isolate(it);
        let name = LookupIterator::get_name(it);
        if !AccessorInfo::has_setter(info.arrow().arrow().arrow(), isolate) {
            // TODO(verwaest): We should not get here anymore once all AccessorInfos
            // are marked as special_data_property. They cannot both be writable and
            // not have a setter.
            return just_move::<bool>(true);
        }
        rt::object!(
            args = PropertyCallbackArguments::construct_with_should_throw(
                isolate,
                LookupIterator::get_holder_for_api(it),
                should_throw
            )
        );
        let result = PropertyCallbackArguments::call_accessor_setter(args, isolate, info, name, value);
        if Isolate::has_exception(isolate) {
            return nothing_bool();
        }
        if !result {
            // Make sure type_error is thrown if necessary in case the callback
            // failed to set the property.
            if matches!(get_should_throw(isolate, should_throw), ShouldThrow::DontThrow) {
                return just_move::<bool>(false);
            } else {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args_and_args::<
                            DirectHandle<Name>,
                            DirectHandle<JSObject>,
                            Name,
                            JSObject,
                        >(
                            Isolate::factory(isolate),
                            MessageTemplate::StrictCannotSetProperty,
                            LookupIterator::get_name(it),
                            PropertyCallbackArguments::holder(args),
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
        just::<bool>(result)
    }

    pub unsafe fn set_property_with_accessor_object(
        it: *mut LookupIterator,
        structure: DirectHandle<Self>,
        value: DirectHandle<Self>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        let isolate = LookupIterator::isolate(it);
        // We should never get here to initialize a const with the hole value since a
        // const declaration would conflict with the setter.
        // API style callbacks.
        if is_accessor_info(structure.deref_object()) {
            return Self::set_property_with_accessor(
                it,
                cast::<DirectHandle<Self>, DirectHandle<AccessorInfo>, AccessorInfo, Self>(structure),
                value,
                should_throw,
            );
        }
        // Regular accessor.
        let setter = DirectHandle::<Self>::with_object_object(
            AccessorPair::setter(
                cast::<TaggedObject, Tagged<AccessorPair>, AccessorPair, Self>(structure.deref_object()).arrow(),
            ),
            isolate,
        );
        let mut receiver = LookupIterator::get_receiver(it);
        // In case of global IC, the receiver is the global object. Replace by the
        // global proxy.
        if is_js_global_object(receiver.deref_3().base) {
            receiver =
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_global_proxy(direct_handle_tagged::<
                    Tagged<JSGlobalProxy>,
                    JSGlobalProxy,
                >(
                    JSGlobalObject::global_proxy(
                        cast::<
                            TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                            Tagged<JSGlobalObject>,
                            JSGlobalObject,
                            UnionHeapNumberBigInt,
                        >(receiver.deref_3())
                        .arrow(),
                    ),
                    isolate,
                ));
        }
        if is_function_template_info(setter.deref_object()) {
            let holder = LookupIterator::get_holder::<JSObject>(it);
            rt::object!(
                save = SaveAndSwitchContext::construct(
                    isolate,
                    <Tagged<Context>>::from_tagged::<NativeContext>(*optional::<Tagged<NativeContext>>::value_mut_3(
                        &mut JSReceiver::get_creation_context(holder.arrow().arrow().arrow() as *const JSReceiver)
                    ))
                )
            );
            let mut args: [DirectHandle<Self>; 1] = [value];
            if Builtins::invoke_api_function(
                isolate,
                false,
                cast::<DirectHandle<Self>, DirectHandle<FunctionTemplateInfo>, FunctionTemplateInfo, Self>(setter),
                DirectHandle::<Self>::from_direct_handle_js_any(receiver),
                vector_of_array_ref::<DirectHandle<Self>, 1>(&raw mut args).to_object_direct_handle_vector(),
                DirectHandle::<HeapObject>::from_handle_undefined(FactoryBase::<factory::Factory>::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                )),
                SideEffectType::HasSideEffect,
            )
            .is_empty()
            {
                return nothing_bool();
            }
            return just_move::<bool>(true);
        } else if is_callable(setter.deref_object()) {
            // TODO(rossberg): nicer would be to cast to some JSCallable here...
            return Self::set_property_with_defined_setter(
                receiver,
                cast::<DirectHandle<Self>, DirectHandle<JSReceiver>, JSReceiver, Self>(setter),
                value,
                should_throw,
            );
        }
        if matches!(get_should_throw(isolate, should_throw), ShouldThrow::DontThrow) {
            return just_move::<bool>(false);
        } else {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args_and_args::<
                        DirectHandle<Name>,
                        DirectHandle<JSObject>,
                        Name,
                        JSObject,
                    >(
                        Isolate::factory(isolate),
                        MessageTemplate::NoSetterInCallback,
                        LookupIterator::get_name(it),
                        LookupIterator::get_holder::<JSObject>(it),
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

    pub unsafe fn get_property_with_defined_getter(
        receiver: DirectHandle<UnionHeapNumberBigInt>,
        getter: DirectHandle<JSReceiver>,
    ) -> MaybeHandle<UnionHeapNumberBigInt> {
        let isolate = Isolate::Current();
        // Platforms with simulators like arm/arm64 expose a funny issue. If the
        // simulator has a separate JS stack pointer from the C++ stack pointer, it
        // can miss C++ stack overflows in the stack guard at the start of JavaScript
        // functions. It would be very expensive to check the C++ stack pointer at
        // that location. The best solution seems to be to break the impasse by
        // adding checks at possible recursion points. What's more, we don't put
        // this stack check behind the USE_SIMULATOR define in order to keep
        // behavior the same between hardware and simulators.
        let check = StackLimitCheck::new(isolate);
        if StackLimitCheck::js_has_overflowed(&raw const check, 0) {
            Isolate::stack_overflow(isolate);
            return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
        }
        cast::<MaybeHandle<Self>, MaybeHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Self>(Execution::call(
            isolate,
            DirectHandle::<Self>::from_direct_handle_js_receiver(getter),
            DirectHandle::<Self>::from_direct_handle_js_any(receiver),
            ConstVector::<DirectHandle<Self>>::new(),
        ))
    }

    pub unsafe fn set_property_with_defined_setter(
        receiver: DirectHandle<UnionHeapNumberBigInt>,
        setter: DirectHandle<JSReceiver>,
        value: DirectHandle<Self>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        let isolate = Isolate::Current();
        let mut args: [DirectHandle<Self>; 1] = [value];
        if Execution::call(
            isolate,
            DirectHandle::<Self>::from_direct_handle_js_receiver(setter),
            DirectHandle::<Self>::from_direct_handle_js_any(receiver),
            vector_of_array_ref::<DirectHandle<Self>, 1>(&raw mut args).to_object_direct_handle_vector(),
        )
        .is_empty()
        {
            return nothing_bool();
        }
        just_move::<bool>(true)
    }

    /// Return the map of the root of object's prototype chain.
    pub unsafe fn get_prototype_chain_root_map(obj: TaggedObject, isolate: *mut Isolate) -> Tagged<Map> {
        if is_smi_object(obj) {
            let native_context = <Tagged<Context>>::from_tagged::<NativeContext>(Context::native_context(
                Isolate::context(isolate).arrow(),
            ));
            return JSFunction::initial_map(Context::number_function(native_context.arrow()).arrow());
        }
        let heap_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Self>(obj);
        Map::get_prototype_chain_root_map(HeapObject::map(heap_object.arrow()).arrow(), isolate)
    }

    pub unsafe fn get_or_create_hash(obj: TaggedObject, isolate: *mut Isolate) -> TaggedSmi {
        let hash = Self::get_simple_hash(obj);
        if is_smi_object(hash) {
            return cast::<TaggedObject, TaggedSmi, Smi, Self>(hash);
        }
        JSReceiver::get_or_create_identity_hash(
            cast::<TaggedObject, Tagged<JSReceiver>, JSReceiver, Self>(obj).arrow(),
            isolate,
        )
    }

    pub unsafe fn same_value(obj: TaggedObject, other: TaggedObject) -> bool {
        if other.base.eq(obj.base) {
            return true;
        }
        if is_number(obj) && is_number(other) {
            return Self::same_number_value(
                Self::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Self>(obj)),
                Self::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Self>(other)),
            );
        }
        if is_string(obj) && is_string(other) {
            return String::equals(
                cast::<TaggedObject, Tagged<String>, String, Self>(obj).arrow(),
                cast::<TaggedObject, Tagged<String>, String, Self>(other),
            );
        }
        if is_bigint(obj) && is_bigint(other) {
            return BigInt::equal_to_bigint(
                cast::<TaggedObject, Tagged<BigInt>, BigInt, Self>(obj),
                cast::<TaggedObject, Tagged<BigInt>, BigInt, Self>(other),
            );
        }
        false
    }

    /// Checks whether this object has the same value as the given one.
    /// +0 and -0 are treated equal. Everything else is the same as SameValue.
    /// This function is implemented according to ES6, section 7.2.4 and is used
    /// by ES6 Map and Set.
    pub unsafe fn same_value_zero(obj: TaggedObject, other: TaggedObject) -> bool {
        if other.base.eq(obj.base) {
            return true;
        }
        if is_number(obj) && is_number(other) {
            let this_value = Self::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Self>(obj));
            let other_value =
                Self::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Self>(other));
            // +0 == -0 is true
            return this_value == other_value || (isnan_f64(this_value) && isnan_f64(other_value));
        }
        if is_string(obj) && is_string(other) {
            return String::equals(
                cast::<TaggedObject, Tagged<String>, String, Self>(obj).arrow(),
                cast::<TaggedObject, Tagged<String>, String, Self>(other),
            );
        }
        if is_bigint(obj) && is_bigint(other) {
            return BigInt::equal_to_bigint(
                cast::<TaggedObject, Tagged<BigInt>, BigInt, Self>(obj),
                cast::<TaggedObject, Tagged<BigInt>, BigInt, Self>(other),
            );
        }
        false
    }

    /// ES6 section 9.4.2.3 ArraySpeciesCreate (part of it)
    pub unsafe fn array_species_constructor(
        isolate: *mut Isolate,
        original_array: DirectHandle<UnionHeapNumberBigInt>,
    ) -> MaybeDirectHandle<Self> {
        let default_species = DirectHandle::<Self>::from_handle_js_function(Isolate::array_function(isolate));
        if !(*V8_FLAGS.p()).builtin_subclassing.to_bool() {
            return MaybeDirectHandle::from_direct_handle(default_species);
        }
        if is_js_array(original_array.deref_3().base)
            && JSArray::has_array_prototype(
                cast::<DirectHandle<UnionHeapNumberBigInt>, DirectHandle<JSArray>, JSArray, UnionHeapNumberBigInt>(
                    original_array,
                )
                .arrow()
                .arrow()
                .arrow(),
                isolate,
            )
            && Protectors::is_array_species_lookup_chain_intact(isolate)
        {
            return MaybeDirectHandle::from_direct_handle(default_species);
        }
        let mut constructor =
            DirectHandle::<Self>::from_handle_undefined(FactoryBase::<factory::Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            ));
        let is_array = Self::is_array(DirectHandle::<Self>::from_direct_handle_js_any(original_array));
        maybe_return_null!(is_array);
        if Maybe::<bool>::from_just(&raw const is_array) {
            assign_return_on_exception!(
                &raw mut constructor,
                Self::get_property_isolate(
                    isolate,
                    original_array,
                    DirectHandle::<Name>::from_handle_internalized_string(
                        FactoryBase::<factory::Factory>::constructor_string(
                            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                        )
                    )
                )
            );
            if is_constructor(constructor.deref_object()) {
                let mut constructor_context = DirectHandle::<NativeContext>::new();
                if !JSReceiver::get_function_realm(
                    cast::<DirectHandle<Self>, DirectHandle<JSReceiver>, JSReceiver, Self>(constructor),
                )
                .to(&raw mut constructor_context)
                {
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                if constructor_context.deref().base.base.ne(Isolate::native_context(isolate).deref().base.base)
                    && constructor.deref_object().base.eq(Context::array_function(
                        constructor_context.arrow().arrow().arrow() as *const Context,
                    )
                    .base
                    .base)
                {
                    constructor =
                        DirectHandle::<Self>::from_handle_undefined(FactoryBase::<factory::Factory>::undefined_value(
                            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                        ));
                }
            }
            if is_js_receiver(constructor.deref_object()) {
                assign_return_on_exception!(
                    &raw mut constructor,
                    JSReceiver::get_property(
                        isolate,
                        cast::<DirectHandle<Self>, DirectHandle<JSReceiver>, JSReceiver, Self>(constructor),
                        DirectHandle::<Name>::from_handle_symbol(FactoryBase::<factory::Factory>::species_symbol::<
                            Isolate,
                        >(
                            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                        ))
                    )
                );
                if is_null_object(constructor.deref_object()) {
                    constructor =
                        DirectHandle::<Self>::from_handle_undefined(FactoryBase::<factory::Factory>::undefined_value(
                            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                        ));
                }
            }
        }
        if is_undefined_object(constructor.deref_object()) {
            MaybeDirectHandle::<Self>::from_direct_handle(default_species)
        } else {
            if !is_constructor(constructor.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error(
                            Isolate::factory(isolate),
                            MessageTemplate::SpeciesNotConstructor,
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
            MaybeDirectHandle::<Self>::from_direct_handle(constructor)
        }
    }

    /// ES6 section 7.3.20 SpeciesConstructor ( O, defaultConstructor )
    pub unsafe fn species_constructor(
        isolate: *mut Isolate,
        recv: DirectHandle<JSReceiver>,
        default_ctor: DirectHandle<JSFunction>,
    ) -> MaybeDirectHandle<Self> {
        let mut ctor_obj = DirectHandle::<Self>::new();
        assign_return_on_exception!(
            &raw mut ctor_obj,
            JSReceiver::get_property(
                isolate,
                recv,
                DirectHandle::<Name>::from_handle_internalized_string(
                    FactoryBase::<factory::Factory>::constructor_string(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                    )
                )
            )
        );
        if is_undefined_object(ctor_obj.deref_object()) {
            return MaybeDirectHandle::<Self>::from_direct_handle_js_function(default_ctor);
        }
        if !is_js_receiver(ctor_obj.deref_object()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error(
                        Isolate::factory(isolate),
                        MessageTemplate::ConstructorNotReceiver,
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
        let ctor = cast::<DirectHandle<Self>, DirectHandle<JSReceiver>, JSReceiver, Self>(ctor_obj);
        let mut species = DirectHandle::<Self>::new();
        assign_return_on_exception!(
            &raw mut species,
            JSReceiver::get_property(
                isolate,
                ctor,
                DirectHandle::<Name>::from_handle_symbol(FactoryBase::<factory::Factory>::species_symbol::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                ))
            )
        );
        if is_null_or_undefined(species.deref_object()) {
            return MaybeDirectHandle::<Self>::from_direct_handle_js_function(default_ctor);
        }
        if is_constructor(species.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(species);
        }
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                factory::Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::SpeciesNotConstructor)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }

    pub unsafe fn iteration_has_observable_effects(obj: TaggedObject) -> bool {
        // Check that this object is an array.
        if !is_js_array(obj) {
            return true;
        }
        let array = cast::<TaggedObject, Tagged<JSArray>, JSArray, Self>(obj);
        // Check that we have the original ArrayPrototype.
        let array_proto = TaggedObject::from_tagged_impl(
            Map::prototype(HeapObject::map(array.arrow() as *const HeapObject).arrow()).base.base,
        );
        if !is_js_object(array_proto) {
            return true;
        }
        let native_context = *optional::<Tagged<NativeContext>>::value_mut_3(&mut JSReceiver::get_creation_context(
            array.arrow() as *const JSReceiver,
        ));
        let initial_array_prototype = Context::initial_array_prototype(native_context.arrow() as *const Context);
        if initial_array_prototype.base.base.ne(array_proto.base) {
            return true;
        }
        let isolate = Isolate::Current();
        // Check that the ArrayPrototype hasn't been modified in a way that would
        // affect iteration.
        if !Protectors::is_array_iterator_lookup_chain_intact(isolate) {
            return true;
        }
        // For FastPacked kinds, iteration will have the same effect as simply
        // accessing each property in order.
        let array_kind = JSObject::get_elements_kind(array.arrow() as *const JSObject);
        if is_fast_packed_elements_kind(array_kind) {
            return false;
        }
        // For FastHoley kinds, an element access on a hole would cause a lookup on
        // the prototype. This could have different results if the prototype has been
        // changed.
        if is_holey_elements_kind(array_kind) && Protectors::is_no_elements_intact(isolate) {
            return false;
        }
        true
    }

    /// TC39 "Dynamic Code Brand Checks"
    pub unsafe fn is_code_like(obj: TaggedObject, isolate: *mut Isolate) -> bool {
        is_js_receiver(obj)
            && JSReceiver::is_code_like(
                cast::<TaggedObject, Tagged<JSReceiver>, JSReceiver, Self>(obj).arrow(),
                isolate,
            )
    }
}

pub unsafe fn short_print(obj: TaggedObject, out: *mut IOFILE) {
    rt::object!(os = OFStream::construct(out));
    print_brief(os as *mut basic_ostream, &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(obj.base));
}

pub unsafe fn short_print_string_stream(obj: TaggedObject, accumulator: *mut StringStream) {
    rt::object!(os = basic_ostringstream::construct());
    print_brief(os as *mut basic_ostream, &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(obj.base));
    {
        rt::temp!(t, basic_string<i8>);
        basic_ostringstream::str(t.p(), os);
        StringStream::add(
            accumulator,
            basic_string_view::<i8, CharTraitsI8>::from_s(<basic_string<i8>>::c_str(t.live())),
        );
    }
}

pub unsafe fn short_print_ostream(obj: TaggedObject, os: *mut basic_ostream) {
    print_brief(os, &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(obj.base));
}

pub unsafe fn print_object(os: *mut basic_ostream, obj: TaggedObject) -> *mut basic_ostream {
    short_print_ostream(obj, os);
    os
}

pub unsafe fn print_object_conversion(os: *mut basic_ostream, kind: ObjectConversion) -> *mut basic_ostream {
    match kind {
        ObjectConversion::ToNumber => print_str(os, c"ToNumber".as_ptr()),
        ObjectConversion::ToNumeric => print_str(os, c"ToNumeric".as_ptr()),
    }
}

impl PrintOpcode<ObjectConversion> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, kind: ObjectConversion) -> Self { print_object_conversion(os, kind) }
}

pub unsafe fn print_brief(os: *mut basic_ostream, v: *const Brief) -> *mut basic_ostream {
    let maybe_object = TaggedMaybeObject::with_ptr((*v).value);
    let mut smi = TaggedSmi::new();
    let mut heap_object = TaggedHeapObject::new();
    if maybe_object.base.to_smi_with_value(&raw mut smi) {
        Smi::smi_print(smi, os);
    } else if maybe_object.base.is_cleared() {
        print_str(os, c"[cleared]".as_ptr());
    } else if maybe_object.base.get_heap_object_if_weak(&raw mut heap_object) {
        print_str(os, c"[weak] ".as_ptr());
        HeapObject::heap_object_short_print(heap_object.arrow(), os);
    } else if maybe_object
        .base
        .get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK }>(
            &raw mut heap_object,
        )
    {
        HeapObject::heap_object_short_print(heap_object.arrow(), os);
    } else {
        unreachable!();
    }
    os
}

impl PrintOpcode<*const Brief> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, v: *const Brief) -> Self { print_brief(os, v) }
}

impl Smi {
    pub unsafe fn smi_print(smi: TaggedSmi, os: *mut basic_ostream) { basic_ostream::shl_i32(os, smi.value()); }
}

impl Struct {
    pub unsafe fn brief_print_details(this: *mut Self, os: *mut basic_ostream) {}
}

impl Tuple2 {
    pub unsafe fn brief_print_details(this: *mut Self, os: *mut basic_ostream) {
        print_brief(
            print_str(
                print_brief(
                    print_str(os, c" ".as_ptr()),
                    &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(Self::value1(this).base),
                ),
                c", ".as_ptr(),
            ),
            &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(Self::value2(this).base),
        );
    }
}

impl MegaDomHandler {
    pub unsafe fn brief_print_details(this: *mut Self, os: *mut basic_ostream) {
        print_brief(
            print_str(
                print_brief(
                    print_str(os, c" ".as_ptr()),
                    &Brief::new::<{ HeapObjectReferenceType::WEAK as i32 }>(Self::accessor(this, ACQUIRE_LOAD).base),
                ),
                c", ".as_ptr(),
            ),
            &Brief::new::<{ HeapObjectReferenceType::WEAK as i32 }>(Self::context(this).base),
        );
    }
}

impl ClassPositions {
    /// Dispatched behavior.
    pub unsafe fn brief_print_details(this: *mut Self, os: *mut basic_ostream) {
        basic_ostream::shl_i32(
            print_str(basic_ostream::shl_i32(print_str(os, c" ".as_ptr()), Self::start(this)), c", ".as_ptr()),
            Self::end(this),
        );
    }
}

impl CallableTask {
    pub unsafe fn brief_print_details(this: *mut Self, os: *mut basic_ostream) {
        print_brief(
            print_str(os, c" callable=".as_ptr()),
            &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(Self::callable(this).base.base),
        );
    }
}

impl HeapObject {
    pub unsafe fn size_from_map(this: *const Self, map: Tagged<Map>) -> i32 {
        let instance_size = Map::instance_size(map.arrow());
        if instance_size != VARIABLE_SIZE_SENTINEL {
            return instance_size;
        }
        // Only inline the most frequent cases.
        let instance_type = Map::instance_type(map.arrow());
        if instance_type == instance_types::MAP_TYPE {
            return Map::allocated_size(unchecked_cast_ptr::<Self, Map, TaggedHeapObject>(this).arrow());
        }
        if is_in_range_3(instance_type, instance_types::FIRST_FIXED_ARRAY_TYPE, instance_types::LAST_FIXED_ARRAY_TYPE) {
            return <TaggedArrayBase<FixedArray, Object>>::allocated_size(
                unchecked_cast_ptr::<Self, FixedArray, TaggedHeapObject>(this).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
            );
        }
        if instance_type == instance_types::ARRAY_LIST_TYPE {
            return TaggedArrayBaseArrayList::allocated_size(
                unchecked_cast_ptr::<Self, ArrayList, TaggedHeapObject>(this).arrow()
                    as *const TaggedArrayBaseArrayList,
            );
        }
        if instance_type == instance_types::BYTE_ARRAY_TYPE {
            return <PrimitiveArrayBase<ByteArray, u8>>::allocated_size(
                unchecked_cast_ptr::<Self, ByteArray, TaggedHeapObject>(this).arrow()
                    as *const PrimitiveArrayBase<ByteArray, u8>,
            );
        }
        if instance_type == instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE {
            return <TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>>::allocated_size(
                unchecked_cast_ptr::<Self, ClosureFeedbackCellArray, TaggedHeapObject>(this).arrow()
                    as *const TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>,
            );
        }
        if instance_type == instance_types::FIXED_ARRAY_TYPE {
            return <TaggedArrayBase<FixedArray, Object>>::allocated_size(
                unchecked_cast_ptr::<Self, FixedArray, TaggedHeapObject>(this).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
            );
        }
        if instance_type == instance_types::FIXED_DOUBLE_ARRAY_TYPE {
            return <PrimitiveArrayBase<FixedDoubleArray, f64>>::allocated_size(
                unchecked_cast_ptr::<Self, FixedDoubleArray, TaggedHeapObject>(this).arrow()
                    as *const PrimitiveArrayBase<FixedDoubleArray, f64>,
            );
        }
        if instance_type == instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE {
            return <TaggedArrayBase<ObjectBoilerplateDescription, Object>>::allocated_size(
                unchecked_cast_ptr::<Self, ObjectBoilerplateDescription, TaggedHeapObject>(this).arrow()
                    as *const TaggedArrayBase<ObjectBoilerplateDescription, Object>,
            );
        }
        if instance_type == instance_types::REG_EXP_MATCH_INFO_TYPE {
            return <TaggedArrayBase<RegExpMatchInfo, Smi>>::allocated_size(
                unchecked_cast_ptr::<Self, RegExpMatchInfo, TaggedHeapObject>(this).arrow()
                    as *const TaggedArrayBase<RegExpMatchInfo, Smi>,
            );
        }
        if instance_type == instance_types::SCRIPT_CONTEXT_TABLE_TYPE {
            return TaggedArrayBaseScriptContextTable::allocated_size(
                unchecked_cast_ptr::<Self, ScriptContextTable, TaggedHeapObject>(this).arrow()
                    as *const TaggedArrayBaseScriptContextTable,
            );
        }
        if instance_type == instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE {
            return TaggedArrayBaseSloppyArgumentsElements::allocated_size(
                unchecked_cast_ptr::<Self, SloppyArgumentsElements, TaggedHeapObject>(this).arrow()
                    as *const TaggedArrayBaseSloppyArgumentsElements,
            );
        }
        if instance_type == instance_types::WEAK_ARRAY_LIST_TYPE {
            return WeakArrayList::allocated_size(
                unchecked_cast_ptr::<Self, WeakArrayList, TaggedHeapObject>(this).arrow(),
            );
        }
        if instance_type == instance_types::WEAK_FIXED_ARRAY_TYPE {
            return <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::allocated_size(
                unchecked_cast_ptr::<Self, WeakFixedArray, TaggedHeapObject>(this).arrow()
                    as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
            );
        }
        if instance_type == instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE {
            return <TaggedArrayBase<WeakHomomorphicFixedArray, UnionHeapObject>>::allocated_size(
                unchecked_cast_ptr::<Self, WeakHomomorphicFixedArray, TaggedHeapObject>(this).arrow()
                    as *const TaggedArrayBase<WeakHomomorphicFixedArray, UnionHeapObject>,
            );
        }
        if instance_type == instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE {
            return TaggedArrayBaseSloppyArgumentsElements::allocated_size(
                unchecked_cast_ptr::<Self, SloppyArgumentsElements, TaggedHeapObject>(this).arrow()
                    as *const TaggedArrayBaseSloppyArgumentsElements,
            );
        }
        if is_in_range_3(instance_type, instance_types::FIRST_CONTEXT_TYPE, instance_types::LAST_CONTEXT_TYPE) {
            if instance_type == instance_types::NATIVE_CONTEXT_TYPE {
                return NativeContext::SIZE as i32;
            }
            return Context::size_for(Context::length(
                unchecked_cast_ptr::<Self, Context, TaggedHeapObject>(this).arrow(),
            ));
        }
        if instance_type == instance_types::SEQ_ONE_BYTE_STRING_TYPE
            || instance_type == instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE
            || instance_type == instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE
        {
            // Strings may get concurrently truncated, hence we have to access its
            // length synchronized.
            return SeqOneByteString::size_for(String::length_with_acquire_load_tag(
                unchecked_cast_ptr::<Self, SeqOneByteString, TaggedHeapObject>(this).arrow() as *const String,
                ACQUIRE_LOAD,
            ) as i32);
        }
        if instance_type == instance_types::BYTECODE_ARRAY_TYPE {
            return BytecodeArray::size_for(BytecodeArray::length_with_tag(
                unchecked_cast_ptr::<Self, BytecodeArray, TaggedHeapObject>(this).arrow(),
                ACQUIRE_LOAD,
            ));
        }
        if instance_type == instance_types::FREE_SPACE_TYPE {
            return FreeSpace::size_with_relaxed_load_tag(
                unchecked_cast_ptr::<Self, FreeSpace, TaggedHeapObject>(this).arrow(),
                RELAXED_LOAD,
            );
        }
        if instance_type == instance_types::SEQ_TWO_BYTE_STRING_TYPE
            || instance_type == instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE
            || instance_type == instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE
        {
            // Strings may get concurrently truncated, hence we have to access its
            // length synchronized.
            return SeqTwoByteString::size_for(String::length_with_acquire_load_tag(
                unchecked_cast_ptr::<Self, SeqTwoByteString, TaggedHeapObject>(this).arrow() as *const String,
                ACQUIRE_LOAD,
            ) as i32);
        }
        if instance_type == instance_types::FIXED_DOUBLE_ARRAY_TYPE {
            return <PrimitiveArrayBase<FixedDoubleArray, f64>>::allocated_size(
                unchecked_cast_ptr::<Self, FixedDoubleArray, TaggedHeapObject>(this).arrow()
                    as *const PrimitiveArrayBase<FixedDoubleArray, f64>,
            );
        }
        if instance_type == instance_types::TRUSTED_FIXED_ARRAY_TYPE {
            return TaggedArrayBaseTrustedFixedArray::allocated_size(
                unchecked_cast_ptr::<Self, TrustedFixedArray, TaggedHeapObject>(this).arrow()
                    as *const TaggedArrayBaseTrustedFixedArray,
            );
        }
        if instance_type == instance_types::PROTECTED_FIXED_ARRAY_TYPE {
            return TaggedArrayBaseProtectedFixedArray::allocated_size(
                unchecked_cast_ptr::<Self, ProtectedFixedArray, TaggedHeapObject>(this).arrow()
                    as *const TaggedArrayBaseProtectedFixedArray,
            );
        }
        if instance_type == instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE {
            return TaggedArrayBaseProtectedWeakFixedArray::allocated_size(
                unchecked_cast_ptr::<Self, ProtectedWeakFixedArray, TaggedHeapObject>(this).arrow()
                    as *const TaggedArrayBaseProtectedWeakFixedArray,
            );
        }
        if instance_type == instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE {
            return TaggedArrayBaseTrustedWeakFixedArray::allocated_size(
                unchecked_cast_ptr::<Self, TrustedWeakFixedArray, TaggedHeapObject>(this).arrow()
                    as *const TaggedArrayBaseTrustedWeakFixedArray,
            );
        }
        if instance_type == instance_types::TRUSTED_BYTE_ARRAY_TYPE {
            return PrimitiveArrayBaseTrustedByteArray::allocated_size(
                unchecked_cast_ptr::<Self, TrustedByteArray, TaggedHeapObject>(this).arrow()
                    as *const PrimitiveArrayBaseTrustedByteArray,
            );
        }
        if instance_type == instance_types::FEEDBACK_METADATA_TYPE {
            return FeedbackMetadata::allocated_size(
                unchecked_cast_ptr::<Self, FeedbackMetadata, TaggedHeapObject>(this).arrow(),
            );
        }
        if instance_type == instance_types::DESCRIPTOR_ARRAY_TYPE {
            return DescriptorArray::size_for(DescriptorArray::number_of_all_descriptors(
                unchecked_cast_ptr::<Self, DescriptorArray, TaggedHeapObject>(this).arrow(),
            ) as i32);
        }
        if is_in_range_3(
            instance_type,
            instance_types::FIRST_WEAK_FIXED_ARRAY_TYPE,
            instance_types::LAST_WEAK_FIXED_ARRAY_TYPE,
        ) {
            return <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::allocated_size(
                unchecked_cast_ptr::<Self, WeakFixedArray, TaggedHeapObject>(this).arrow()
                    as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
            );
        }
        if instance_type == instance_types::WEAK_ARRAY_LIST_TYPE {
            return WeakArrayList::allocated_size(
                unchecked_cast_ptr::<Self, WeakArrayList, TaggedHeapObject>(this).arrow(),
            );
        }
        if instance_type == instance_types::SMALL_ORDERED_HASH_SET_TYPE {
            return SmallOrderedHashTableImpl::<SmallOrderedHashSet>::size_for(SmallOrderedHashTableImpl::<
                SmallOrderedHashSet,
            >::capacity(
                unchecked_cast_ptr::<Self, SmallOrderedHashSet, TaggedHeapObject>(this).arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ));
        }
        if instance_type == instance_types::SMALL_ORDERED_HASH_MAP_TYPE {
            return SmallOrderedHashTableImpl::<SmallOrderedHashMap>::size_for(SmallOrderedHashTableImpl::<
                SmallOrderedHashMap,
            >::capacity(
                unchecked_cast_ptr::<Self, SmallOrderedHashMap, TaggedHeapObject>(this).arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ));
        }
        if instance_type == instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE {
            return SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::size_for(SmallOrderedHashTableImpl::<
                SmallOrderedNameDictionary,
            >::capacity(
                unchecked_cast_ptr::<Self, SmallOrderedNameDictionary, TaggedHeapObject>(this).arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ));
        }
        if instance_type == instance_types::SWISS_NAME_DICTIONARY_TYPE {
            return SwissNameDictionary::size_for(SwissNameDictionary::capacity(
                unchecked_cast_ptr::<Self, SwissNameDictionary, TaggedHeapObject>(this).arrow(),
            )) as i32;
        }
        if instance_type == instance_types::PROPERTY_ARRAY_TYPE {
            return PropertyArray::size_for(*StrongAlias::<HeapObjectSizeTag, u32>::value_2(
                &mut PropertyArray::length_with_acquire_load_tag(
                    unchecked_cast_ptr::<Self, PropertyArray, TaggedHeapObject>(this).arrow(),
                    ACQUIRE_LOAD,
                ),
            ) as i32);
        }
        if instance_type == instance_types::SCOPE_INFO_TYPE {
            return ScopeInfo::allocated_size(unchecked_cast_ptr::<Self, ScopeInfo, TaggedHeapObject>(this).arrow());
        }
        if instance_type == instance_types::FEEDBACK_VECTOR_TYPE {
            return FeedbackVector::size_for(*StrongAlias::<HeapObjectSizeTag, u32>::value_2(
                &mut FeedbackVector::length(unchecked_cast_ptr::<Self, FeedbackVector, TaggedHeapObject>(this).arrow()),
            ) as i32);
        }
        if instance_type == instance_types::BIGINT_TYPE {
            return BigInt::size_for(BigIntBase::length(
                unchecked_cast_ptr::<Self, BigInt, TaggedHeapObject>(this).arrow() as *const BigIntBase,
            )) as i32;
        }
        if instance_type == instance_types::PREPARSE_DATA_TYPE {
            let data = unchecked_cast_ptr::<Self, PreparseData, TaggedHeapObject>(this);
            return PreparseData::size_for(
                PreparseData::data_length(data.arrow()),
                PreparseData::children_length(data.arrow()),
            );
        }
        if instance_type == instance_types::INSTRUCTION_STREAM_TYPE {
            return InstructionStream::size(
                unchecked_cast_ptr::<Self, InstructionStream, TaggedHeapObject>(this).arrow(),
            );
        }
        if instance_type == instance_types::COVERAGE_INFO_TYPE {
            return CoverageInfo::size_for(CoverageInfo::slot_count(
                unchecked_cast_ptr::<Self, CoverageInfo, TaggedHeapObject>(this).arrow(),
            ));
        }
        if instance_type == instance_types::WASM_TYPE_INFO_TYPE {
            return WasmTypeInfo::size_for(WasmTypeInfo::supertypes_length(
                unchecked_cast_ptr::<Self, WasmTypeInfo, TaggedHeapObject>(this).arrow(),
            ));
        }
        if instance_type == instance_types::WASM_STRUCT_TYPE {
            return WasmStruct::gc_safe_size(map);
        }
        if instance_type == instance_types::WASM_CUSTOM_MAP_TYPE {
            // Not a typo: WasmCustomMap reuses some WasmStruct infrastructure.
            return WasmStruct::gc_safe_size(map);
        }
        if instance_type == instance_types::WASM_ARRAY_TYPE {
            return WasmArray::size_for(
                map,
                WasmArray::length(unchecked_cast_ptr::<Self, WasmArray, TaggedHeapObject>(this).arrow()) as i32,
            );
        }
        if instance_type == instance_types::WASM_NULL_TYPE {
            return WasmNull::SIZE;
        }
        if instance_type == instance_types::WASM_DISPATCH_TABLE_TYPE {
            return WasmDispatchTable::size_for(WasmDispatchTable::capacity(
                unchecked_cast_ptr::<Self, WasmDispatchTable, TaggedHeapObject>(this).arrow(),
            ));
        }
        if instance_type == instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE {
            return WasmDispatchTableForImports::size_for(WasmDispatchTableForImports::length(
                unchecked_cast_ptr::<Self, WasmDispatchTableForImports, TaggedHeapObject>(this).arrow(),
            ));
        }
        if instance_type == instance_types::DOUBLE_STRING_CACHE_TYPE {
            return DoubleStringCache::size_for(DoubleStringCache::capacity(
                unchecked_cast_ptr::<Self, DoubleStringCache, TaggedHeapObject>(this).arrow(),
            ) as i32);
        }
        if instance_type == instance_types::EMBEDDER_DATA_ARRAY_TYPE {
            return EmbedderDataArray::size_for(EmbedderDataArray::length(
                unchecked_cast_ptr::<Self, EmbedderDataArray, TaggedHeapObject>(this).arrow(),
            ));
        }
        if instance_type == instance_types::HOLE_TYPE {
            return size_of::<Hole>() as i32;
        }
        if instance_type == instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE {
            return TurboshaftWord32SetType::size_for(TurboshaftWord32SetType::set_size(
                unchecked_cast_ptr::<Self, TurboshaftWord32SetType, TaggedHeapObject>(this).arrow(),
            ) as i32);
        }
        if instance_type == instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE {
            return TurboshaftWord64SetType::size_for(TurboshaftWord64SetType::set_size(
                unchecked_cast_ptr::<Self, TurboshaftWord64SetType, TaggedHeapObject>(this).arrow(),
            ) as i32);
        }
        if instance_type == instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE {
            return TurboshaftFloat64SetType::size_for(TurboshaftFloat64SetType::set_size(
                unchecked_cast_ptr::<Self, TurboshaftFloat64SetType, TaggedHeapObject>(this).arrow(),
            ) as i32);
        }
        unreachable!()
    }

    pub unsafe fn safe_size_from_map(this: *const Self, map: Tagged<Map>) -> StrongAlias<HeapObjectSizeTag, u32> {
        let unsafe_size = Self::size_from_map(this, map);
        // The uint32_t cast may convert a negative number into any index within 4G.
        // Subsequently converting this size to other unsigned sizes is safe as
        // there's just extensions with zeros.
        StrongAlias::from_move(unsafe_size as u32)
    }

    pub unsafe fn needs_rehashing(this: *const Self) -> bool {
        Self::needs_rehashing_with_instance_type(this, Map::instance_type(Self::map(this).arrow()))
    }

    /// Whether the object needs rehashing. That is the case if the object's
    /// content depends on v8_flags.hash_seed. When the object is deserialized into
    /// a heap with a different hash seed, these objects need to adapt.
    pub unsafe fn needs_rehashing_with_instance_type(this: *const Self, instance_type: InstanceType) -> bool {
        match instance_type {
            instance_types::DESCRIPTOR_ARRAY_TYPE => {
                DescriptorArray::number_of_descriptors(
                    cast_ptr::<Self, DescriptorArray, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow(),
                ) > 1
            }
            instance_types::TRANSITION_ARRAY_TYPE => {
                TransitionArray::number_of_transitions(
                    cast_ptr::<Self, TransitionArray, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow(),
                ) > 1
            }
            instance_types::ORDERED_HASH_MAP_TYPE | instance_types::ORDERED_HASH_SET_TYPE => {
                // We'll rehash from the JSMap or JSSet referencing them.
                false
            }
            instance_types::NAME_DICTIONARY_TYPE
            | instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE
            | instance_types::REGISTERED_SYMBOL_TABLE_TYPE
            | instance_types::GLOBAL_DICTIONARY_TYPE
            | instance_types::NUMBER_DICTIONARY_TYPE
            | instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE
            | instance_types::HASH_TABLE_TYPE
            | instance_types::SMALL_ORDERED_HASH_MAP_TYPE
            | instance_types::SMALL_ORDERED_HASH_SET_TYPE
            | instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE
            | instance_types::SWISS_NAME_DICTIONARY_TYPE
            | instance_types::JS_MAP_TYPE
            | instance_types::JS_SET_TYPE => true,
            _ => false,
        }
    }

    /// Rehashing support is not implemented for all objects that need rehashing.
    /// With objects that need rehashing but cannot be rehashed, rehashing has to
    /// be disabled.
    pub unsafe fn can_be_rehashed(this: *const Self) -> bool {
        match Map::instance_type(Self::map(this).arrow()) {
            instance_types::JS_MAP_TYPE | instance_types::JS_SET_TYPE => true,
            instance_types::ORDERED_HASH_MAP_TYPE | instance_types::ORDERED_HASH_SET_TYPE => {
                // We'll rehash from the JSMap or JSSet referencing them.
                unreachable!()
            }
            instance_types::ORDERED_NAME_DICTIONARY_TYPE => false,
            instance_types::NAME_DICTIONARY_TYPE
            | instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE
            | instance_types::REGISTERED_SYMBOL_TABLE_TYPE
            | instance_types::GLOBAL_DICTIONARY_TYPE
            | instance_types::NUMBER_DICTIONARY_TYPE
            | instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE
            | instance_types::SWISS_NAME_DICTIONARY_TYPE => true,
            instance_types::DESCRIPTOR_ARRAY_TYPE => true,
            instance_types::TRANSITION_ARRAY_TYPE => true,
            instance_types::SMALL_ORDERED_HASH_MAP_TYPE => {
                SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                    cast_ptr::<Self, SmallOrderedHashMap, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
                ) == 0
            }
            instance_types::SMALL_ORDERED_HASH_SET_TYPE => {
                SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                    cast_ptr::<Self, SmallOrderedHashMap, TaggedHeapObject>(this, SourceLocation::current_if_debug())
                        .arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
                ) == 0
            }
            instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE => {
                SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                    cast_ptr::<Self, SmallOrderedNameDictionary, TaggedHeapObject>(
                        this,
                        SourceLocation::current_if_debug(),
                    )
                    .arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                ) == 0
            }
            _ => false,
        }
    }

    pub unsafe fn check_required_alignment(this: *const Self) -> bool {
        let in_shared_space = StrongAlias::<InSharedSpaceTag, bool>::from_move(HeapLayout::in_writable_shared_space(
            TaggedHeapObject::from_heap_object(this),
        ));
        let alignment = Self::required_alignment_in_shared_space(in_shared_space, Self::map(this));
        check_eq!(
            0,
            MainAllocator::get_fill_to_align(Self::address(this), alignment),
            c"0 == MainAllocator::GetFillToAlign(address(), alignment)"
        );
        true
    }
}

impl DescriptorArray {
    /// Generalizes constness, representation and field type of all field
    /// descriptors.
    pub unsafe fn generalize_all_fields(this: *mut Self) {
        let length = Self::number_of_descriptors(this) as i32;
        let mut range = InternalIndexRange::new(length as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            let mut details = Self::get_details(this, i);
            details = details.copy_with_representation(Representation::tagged());
            if matches!(details.location(), PropertyLocation::Field) {
                Self::set_value(this, i, TaggedMaybeObject::from_tagged_field_type(FieldType::any()));
            }
            Self::set_details(this, i, details);
            InternalIndex::inc(&raw mut begin);
        }
    }
}

impl Object {
    pub unsafe fn set_property_isolate(
        isolate: *mut Isolate,
        object: DirectHandle<UnionHeapNumberBigInt>,
        name: DirectHandle<Name>,
        value: DirectHandle<Self>,
        store_origin: StoreOrigin,
        should_throw: Maybe<ShouldThrow>,
    ) -> MaybeHandle<Self> {
        rt::local!(it = LookupIterator::construct(isolate, object, name, LookupIteratorConfiguration::DEFAULT));
        if Self::set_property(it, value, store_origin, should_throw).is_empty() {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeHandle::from_handle::<Self>(indirect_handle_with_isolate::<Self>(value, isolate))
    }

    /// Helper for set_property and set_super_property.
    /// Return value is only meaningful if [found] is set to true on return.
    pub unsafe fn set_property_internal(
        it: *mut LookupIterator,
        mut value: DirectHandle<Self>,
        mut should_throw: Maybe<ShouldThrow>,
        store_origin: StoreOrigin,
        found: *mut bool,
    ) -> Maybe<bool> {
        LookupIterator::update_protector(it, MaybeDirectHandle::<Self>::new(), MaybeDirectHandle::<Self>::new());
        // Make sure that the top context does not change when doing callbacks or
        // interceptor calls.
        loop {
            'next: {
                let on = LookupIterator::state(it);
                match on {
                    LookupIteratorState::ACCESS_CHECK => {
                        if LookupIterator::has_access(it) {
                            break 'next;
                        }
                        // Check whether it makes sense to reuse the lookup iterator. Here it
                        // might still call into setters up the prototype chain.
                        return JSObject::set_property_with_failed_access_check(it, value, should_throw);
                    }
                    LookupIteratorState::JSPROXY => {
                        let mut receiver = LookupIterator::get_receiver(it);
                        // In case of global IC, the receiver is the global object. Replace by
                        // the global proxy.
                        if is_js_global_object(receiver.deref_3().base) {
                            receiver = DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_global_proxy(
                                direct_handle_tagged::<Tagged<JSGlobalProxy>, JSGlobalProxy>(
                                    JSGlobalObject::global_proxy(
                                        cast::<
                                            TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                                            Tagged<JSGlobalObject>,
                                            JSGlobalObject,
                                            UnionHeapNumberBigInt,
                                        >(receiver.deref_3())
                                        .arrow(),
                                    ),
                                    LookupIterator::isolate(it),
                                ),
                            );
                        }
                        return JSProxy::set_property(
                            LookupIterator::get_holder::<JSProxy>(it),
                            LookupIterator::get_name(it),
                            value,
                            receiver,
                            should_throw,
                        );
                    }
                    LookupIteratorState::WASM_OBJECT => {
                        // Continue to the prototype, if present.
                    }
                    LookupIteratorState::INTERCEPTOR => {
                        if LookupIterator::holder_is_receiver_or_hidden_prototype(it) {
                            // In case we are executing contextual store to a global object with
                            // an interceptor in strict mode, we need to check that the property
                            // actually exists before calling the setter. See
                            // https://tc39.es/ecma262/#sec-object-environment-records-setmutablebinding-n-v-s
                            if is_js_global_object(LookupIterator::get_receiver(it).deref_3().base) {
                                let isolate = LookupIterator::isolate(it);
                                let should_throw_value = get_should_throw(isolate, should_throw);
                                should_throw = just::<ShouldThrow>(should_throw_value);
                                if matches!(should_throw_value, ShouldThrow::ThrowOnError) {
                                    let maybe_attributes = JSObject::get_property_attributes_with_interceptor(it);
                                    if maybe_attributes.is_nothing() {
                                        return nothing_bool();
                                    }
                                    if (Maybe::<u32>::from_just(&raw const maybe_attributes) & READ_ONLY) != 0 {
                                        return Self::write_to_read_only_property(it, value, should_throw);
                                    }
                                    if Maybe::<u32>::from_just(&raw const maybe_attributes) == ABSENT {
                                        // Interceptor doesn't have the property, continue lookup.
                                        break 'next;
                                    }
                                }
                            }
                            let mut result = InterceptorResult::False;
                            if !Maybe::<InterceptorResult>::to(
                                &JSObject::set_property_with_interceptor(it, should_throw, value),
                                &raw mut result,
                            ) {
                                // An exception was thrown in the interceptor. Propagate.
                                return nothing_bool();
                            }
                            match result {
                                InterceptorResult::False => {
                                    // Throw type_error if necessary in case the callback failed
                                    // to set the property.
                                    let isolate = LookupIterator::isolate(it);
                                    return_failure_2!(isolate, get_should_throw(isolate, should_throw), it);
                                }
                                InterceptorResult::True => return just_move::<bool>(true),
                                InterceptorResult::NotIntercepted => {
                                    // Proceed lookup.
                                }
                            }
                            // Assuming that the callback has side effects, we use
                            // Object::set_super_property() which works properly regardless on
                            // whether the property was present on the receiver or not when
                            // storing to the receiver.
                            // Proceed lookup from the next state.
                            LookupIterator::next(it);
                        } else {
                            let maybe_attributes = JSObject::get_property_attributes_with_interceptor(it);
                            if maybe_attributes.is_nothing() {
                                return nothing_bool();
                            }
                            if (Maybe::<u32>::from_just(&raw const maybe_attributes) & READ_ONLY) != 0 {
                                return Self::write_to_read_only_property(it, value, should_throw);
                            }
                            // At this point we might have called interceptor's query or getter
                            // callback. Assuming that the callbacks have side effects, we use
                            // Object::set_super_property() which works properly regardless on
                            // whether the property was present on the receiver or not when
                            // storing to the receiver.
                            if Maybe::<u32>::from_just(&raw const maybe_attributes) == ABSENT {
                                // Proceed lookup from the next state.
                                LookupIterator::next(it);
                            } else {
                                // Finish lookup in order to make Object::set_super_property() store
                                // property to the receiver.
                                LookupIterator::not_found(it);
                            }
                        }
                        return Self::set_super_property(it, value, store_origin, should_throw);
                    }
                    LookupIteratorState::MODULE_NAMESPACE => {
                        let isolate = LookupIterator::isolate(it);
                        return_failure_2!(isolate, get_should_throw(isolate, should_throw), it);
                    }
                    LookupIteratorState::ACCESSOR => {
                        if LookupIterator::is_read_only(it) {
                            return Self::write_to_read_only_property(it, value, should_throw);
                        }
                        let accessors = LookupIterator::get_accessors(it);
                        if is_accessor_info(accessors.deref_object())
                            && !LookupIterator::holder_is_receiver_or_hidden_prototype(it)
                        {
                            *found = false;
                            return nothing_bool();
                        }
                        return Self::set_property_with_accessor_object(it, accessors, value, should_throw);
                    }
                    LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND
                    | LookupIteratorState::DATA
                    | LookupIteratorState::NOT_FOUND
                    | LookupIteratorState::TRANSITION => {
                        if on == LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND {
                            // IntegerIndexedElementSet converts value to a Number/BigInt prior to
                            // the bounds check. The bounds check has already happened here, but
                            // perform the possibly effectful to_number (or ToBigInt) operation
                            // anyways.
                            let holder = LookupIterator::get_holder::<JSTypedArray>(it);
                            // The index found case uses holder_is_receiver_or_hidden_prototype()
                            // in below "case LookupIterator::DATA" to check
                            // "i. If SameValue(O, Receiver) is true..." of the spec.
                            // https://tc39.es/ecma262/#sec-typedarray-set
                            if LookupIterator::holder_is_receiver(it) {
                                let mut converted_value = DirectHandle::<Self>::new();
                                if JSTypedArray::type_(holder.arrow().arrow().arrow()) == EXTERNAL_BIGINT64_ARRAY
                                    || JSTypedArray::type_(holder.arrow().arrow().arrow()) == EXTERNAL_BIG_UINT64_ARRAY
                                {
                                    if !BigInt::from_object_direct_handle(LookupIterator::isolate(it), value)
                                        .to_object(&raw mut converted_value)
                                    {
                                        return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                                    }
                                } else if !Self::to_number_object_direct_handle(LookupIterator::isolate(it), value)
                                    .to_object(&raw mut converted_value)
                                {
                                    return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                                }
                                // For RAB/GSABs, the above conversion might grow the buffer so that
                                // the index is no longer out of bounds. Redo the bounds check and try
                                // again.
                                LookupIterator::recheck_typed_array_bounds(it);
                                value = converted_value;
                            }
                            if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
                                // Still out of bounds.
                                // FIXME: Throw a type_error if the holder is detached here
                                // (IntegerIndexedElementSet step 5).

                                // TODO(verwaest): Per spec, we should return false here (steps 6-9
                                // in IntegerIndexedElementSet), resulting in an exception being
                                // thrown on OOB accesses in strict code. Historically, v8 has not
                                // done made this change due to uncertainty about web compat.
                                // (v8:4901)
                                return just_move::<bool>(true);
                            }
                        }
                        if matches!(on, LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND | LookupIteratorState::DATA) {
                            if LookupIterator::is_read_only(it) {
                                return Self::write_to_read_only_property(it, value, should_throw);
                            }
                            if LookupIterator::holder_is_receiver_or_hidden_prototype(it) {
                                return Self::set_data_property(it, value);
                            }
                        }
                        *found = false;
                        return nothing_bool();
                    }
                    LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                        return Self::write_to_read_only_property(it, value, should_throw);
                    }
                }
            }
            LookupIterator::next(it);
        }
    }

    /// If the receiver is the JSGlobalObject, the store was contextual. In case
    /// the property did not exist yet on the global object itself, we have to
    /// throw a reference error in strict mode.  In sloppy mode, we continue.
    /// Returns false if the exception was thrown, otherwise true.
    pub unsafe fn check_contextual_store_to_js_global_object(
        it: *mut LookupIterator,
        should_throw: Maybe<ShouldThrow>,
    ) -> bool {
        let isolate = LookupIterator::isolate(it);
        if is_js_global_object(LookupIterator::get_receiver(it).deref_3().base)
            && matches!(get_should_throw(isolate, should_throw), ShouldThrow::ThrowOnError)
        {
            if matches!(LookupIterator::state(it), LookupIteratorState::TRANSITION) {
                // The property cell that we have created is garbage because we are going
                // to throw now instead of putting it into the global dictionary. However,
                // the cell might already have been stored into the feedback vector, so
                // we must invalidate it nevertheless.
                PropertyCell::clear_and_invalidate(
                    LookupIterator::transition_cell(it).arrow().arrow().arrow(),
                    isolate,
                );
            }
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_reference_error_with_args::<DirectHandle<Name>, Name>(
                        Isolate::factory(isolate),
                        MessageTemplate::NotDefined,
                        LookupIterator::get_name(it),
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return false;
        }
        true
    }

    pub unsafe fn set_property(
        it: *mut LookupIterator,
        value: DirectHandle<Self>,
        store_origin: StoreOrigin,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        if LookupIterator::is_found(it) {
            let mut found = true;
            let result = Self::set_property_internal(it, value, should_throw, store_origin, &raw mut found);
            if found {
                return result;
            }
        }
        if !Self::check_contextual_store_to_js_global_object(it, should_throw) {
            return nothing_bool();
        }
        Self::add_data_property(it, value, NONE, should_throw, store_origin, EnforceDefineSemantics::Set)
    }

    pub unsafe fn set_super_property(
        it: *mut LookupIterator,
        value: DirectHandle<Self>,
        store_origin: StoreOrigin,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        let isolate = LookupIterator::isolate(it);
        if LookupIterator::is_found(it) {
            let mut found = true;
            let result = Self::set_property_internal(it, value, should_throw, store_origin, &raw mut found);
            if found {
                return result;
            }
        }
        LookupIterator::update_protector(it, MaybeDirectHandle::<Self>::new(), MaybeDirectHandle::<Self>::new());
        // The property either doesn't exist on the holder or exists there as a data
        // property.

        if !is_js_receiver(LookupIterator::get_receiver(it).deref_3().base) {
            return Self::write_to_read_only_property(it, value, should_throw);
        }
        let receiver =
            cast::<DirectHandle<UnionHeapNumberBigInt>, DirectHandle<JSReceiver>, JSReceiver, UnionHeapNumberBigInt>(
                LookupIterator::get_receiver(it),
            );
        // Note, the callers rely on the fact that this code is redoing the full own
        // lookup from scratch.
        rt::local!(
            own_lookup = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
                LookupIterator::get_key(it),
                LookupIteratorConfiguration::OWN
            )
        );
        loop {
            let on = LookupIterator::state(own_lookup);
            match on {
                LookupIteratorState::ACCESS_CHECK => {
                    if !LookupIterator::has_access(own_lookup) {
                        return JSObject::set_property_with_failed_access_check(own_lookup, value, should_throw);
                    }
                }
                LookupIteratorState::ACCESSOR | LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => {
                    if on == LookupIteratorState::ACCESSOR {
                        let accessors = LookupIterator::get_accessors(own_lookup);
                        if is_accessor_info(accessors.deref_object()) {
                            if LookupIterator::is_read_only(own_lookup) {
                                return Self::write_to_read_only_property(own_lookup, value, should_throw);
                            }
                            return Self::set_property_with_accessor(
                                own_lookup,
                                cast::<DirectHandle<Self>, DirectHandle<AccessorInfo>, AccessorInfo, Self>(accessors),
                                value,
                                should_throw,
                            );
                        }
                    }
                    return Self::redefine_incompatible_property(
                        isolate,
                        DirectHandle::<Self>::from_direct_handle_name(LookupIterator::get_name(it)),
                        value,
                        should_throw,
                    );
                }
                LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                    unreachable!();
                }
                LookupIteratorState::DATA => {
                    if LookupIterator::is_read_only(own_lookup) {
                        return Self::write_to_read_only_property(own_lookup, value, should_throw);
                    }
                    return Self::set_data_property(own_lookup, value);
                }
                LookupIteratorState::INTERCEPTOR | LookupIteratorState::JSPROXY => {
                    let mut desc = PropertyDescriptor::new();
                    let owned = JSReceiver::get_own_property_descriptor(own_lookup, &raw mut desc);
                    maybe_return!(owned, nothing_bool());
                    if !Maybe::<bool>::from_just(&raw const owned) {
                        // |own_lookup| might become outdated at this point anyway.
                        // TODO(leszeks): Remove this restart since we don't really use the
                        // lookup iterator after this.
                        LookupIterator::restart(own_lookup);
                        if !Self::check_contextual_store_to_js_global_object(own_lookup, should_throw) {
                            return nothing_bool();
                        }
                        return JSReceiver::create_data_property_property_key(
                            isolate,
                            receiver,
                            LookupIterator::get_key(it),
                            value,
                            should_throw,
                        );
                    }
                    if PropertyDescriptor::is_accessor_descriptor(&raw mut desc)
                        || !PropertyDescriptor::writable(&raw const desc)
                    {
                        return Self::redefine_incompatible_property(
                            isolate,
                            DirectHandle::<Self>::from_direct_handle_name(LookupIterator::get_name(it)),
                            value,
                            should_throw,
                        );
                    }
                    let mut value_desc = PropertyDescriptor::new();
                    PropertyDescriptor::set_value(
                        &raw mut value_desc,
                        cast::<DirectHandle<Self>, DirectHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Self>(
                            value,
                        ),
                    );
                    return JSReceiver::define_own_property(
                        isolate,
                        receiver,
                        DirectHandle::<Self>::from_direct_handle_name(LookupIterator::get_name(it)),
                        &raw mut value_desc,
                        should_throw,
                    );
                }
                LookupIteratorState::NOT_FOUND => {
                    if !Self::check_contextual_store_to_js_global_object(own_lookup, should_throw) {
                        return nothing_bool();
                    }
                    return Self::add_data_property(
                        own_lookup,
                        value,
                        NONE,
                        should_throw,
                        store_origin,
                        EnforceDefineSemantics::Set,
                    );
                }
                LookupIteratorState::WASM_OBJECT => {
                    return_failure!(LookupIterator::isolate(it), ShouldThrow::ThrowOnError);
                }
                LookupIteratorState::MODULE_NAMESPACE => {
                    let mut desc = PropertyDescriptor::new();
                    let owned = JSReceiver::get_own_property_descriptor(own_lookup, &raw mut desc);
                    maybe_return!(owned, nothing_bool());
                    if !Maybe::<bool>::from_just(&raw const owned) {
                        // Property not found on namespace (non-exported key).
                        // Spec: OrdinarySetWithOwnDescriptor step 2.d.ii calls
                        // create_data_property(Receiver, P, V), which invokes
                        // Receiver.[[define_own_property]] ->
                        // JSModuleNamespace::define_own_property
                        // -> throws RedefineDisallowed type_error.
                        // We shortcut to redefine_incompatible_property for the same result.
                        return Self::redefine_incompatible_property(
                            isolate,
                            DirectHandle::<Self>::from_direct_handle_name(LookupIterator::get_name(it)),
                            value,
                            should_throw,
                        );
                    }
                    if PropertyDescriptor::is_accessor_descriptor(&raw mut desc)
                        || !PropertyDescriptor::writable(&raw const desc)
                    {
                        return Self::redefine_incompatible_property(
                            isolate,
                            DirectHandle::<Self>::from_direct_handle_name(LookupIterator::get_name(it)),
                            value,
                            should_throw,
                        );
                    }
                    // Module namespace [[GetOwnProperty]] returns writable: true for
                    // initialized exports. So this define_own_property path is reached for
                    // normal exports. define_own_property dispatches to
                    // JSModuleNamespace::define_own_property which validates that the
                    // new value equals the current value (non-configurable property
                    // constraint) and throws type_error (RedefineDisallowed) when it
                    // doesn't match.
                    let mut value_desc = PropertyDescriptor::new();
                    PropertyDescriptor::set_value(
                        &raw mut value_desc,
                        cast::<DirectHandle<Self>, DirectHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Self>(
                            value,
                        ),
                    );
                    return JSReceiver::define_own_property(
                        isolate,
                        receiver,
                        DirectHandle::<Self>::from_direct_handle_name(LookupIterator::get_name(it)),
                        &raw mut value_desc,
                        should_throw,
                    );
                }
                LookupIteratorState::TRANSITION => {
                    unreachable!();
                }
            }
            LookupIterator::next(own_lookup);
        }
    }

    pub unsafe fn cannot_create_property(
        isolate: *mut Isolate,
        receiver: DirectHandle<UnionHeapNumberBigInt>,
        name: DirectHandle<Self>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        if matches!(get_should_throw(isolate, should_throw), ShouldThrow::DontThrow) {
            return just_move::<bool>(false);
        } else {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args_and_args_and_args_object_direct_handle(
                        Isolate::factory(isolate),
                        MessageTemplate::StrictCannotCreateProperty,
                        name,
                        Self::type_of(isolate, DirectHandle::<Self>::from_direct_handle_js_any(receiver)),
                        receiver,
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

    pub unsafe fn write_to_read_only_property(
        it: *mut LookupIterator,
        value: DirectHandle<Self>,
        maybe_should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        let should_throw = get_should_throw(LookupIterator::isolate(it), maybe_should_throw);
        if LookupIterator::is_found(it)
            && !matches!(LookupIterator::state(it), LookupIteratorState::STRING_LOOKUP_START_OBJECT)
            && !LookupIterator::holder_is_receiver(it)
        {
            // "Override mistake" attempted, record a use count to track this per
            // v8:8175
            let feature: UseCounterFeature = if matches!(should_throw, ShouldThrow::ThrowOnError) {
                UseCounterFeature::AttemptOverrideReadOnlyOnPrototypeStrict
            } else {
                UseCounterFeature::AttemptOverrideReadOnlyOnPrototypeSloppy
            };
            Isolate::count_usage(LookupIterator::isolate(it), feature);
        }
        Self::write_to_read_only_property_isolate(
            LookupIterator::isolate(it),
            LookupIterator::get_receiver(it),
            DirectHandle::<Self>::from_direct_handle_name(LookupIterator::get_name(it)),
            value,
            should_throw,
        )
    }

    pub unsafe fn write_to_read_only_property_isolate(
        isolate: *mut Isolate,
        receiver: DirectHandle<UnionHeapNumberBigInt>,
        name: DirectHandle<Self>,
        value: DirectHandle<Self>,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        if matches!(should_throw, ShouldThrow::DontThrow) {
            return just_move::<bool>(false);
        } else {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args_and_args_and_args_object_direct_handle(
                        Isolate::factory(isolate),
                        MessageTemplate::StrictReadOnlyProperty,
                        name,
                        Self::type_of(isolate, DirectHandle::<Self>::from_direct_handle_js_any(receiver)),
                        receiver,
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

    pub unsafe fn redefine_incompatible_property(
        isolate: *mut Isolate,
        name: DirectHandle<Self>,
        value: DirectHandle<Self>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        if matches!(get_should_throw(isolate, should_throw), ShouldThrow::DontThrow) {
            return just_move::<bool>(false);
        } else {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args_object(
                        Isolate::factory(isolate),
                        MessageTemplate::RedefineDisallowed,
                        name,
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

    pub unsafe fn set_data_property(it: *mut LookupIterator, value: DirectHandle<Self>) -> Maybe<bool> {
        let isolate = LookupIterator::isolate(it);
        let receiver =
            cast::<DirectHandle<UnionHeapNumberBigInt>, DirectHandle<JSReceiver>, JSReceiver, UnionHeapNumberBigInt>(
                LookupIterator::get_receiver(it),
            );
        // Store on the holder which may be hidden behind the receiver.
        let mut to_assign = value;
        // Convert the incoming value to a number for storing into typed arrays.
        if LookupIterator::is_element(it)
            && is_js_object_heap_object(receiver.deref().base)
            && JSObject::has_typed_array_or_rab_gsab_typed_array_elements(
                cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(receiver.deref()).arrow(),
            )
        {
            let receiver_ta =
                cast::<DirectHandle<JSReceiver>, DirectHandle<JSTypedArray>, JSTypedArray, JSReceiver>(receiver);
            let elements_kind = JSObject::get_elements_kind(
                cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(receiver.deref()).arrow(),
            );
            if is_bigint_typed_array_elements_kind(elements_kind) {
                if !BigInt::from_object_direct_handle(isolate, value).to_object(&raw mut to_assign) {
                    return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                }
                if JSArrayBufferView::is_detached_or_out_of_bounds(
                    receiver_ta.arrow().arrow().arrow() as *const JSArrayBufferView
                ) || LookupIterator::index(it) >= JSTypedArray::get_length(receiver_ta.arrow().arrow().arrow())
                {
                    return just_move::<bool>(true);
                }
            } else if !is_number(value.deref_object()) && !is_undefined_object(value.deref_object()) {
                if !Self::to_number_object_direct_handle(isolate, value).to_object(&raw mut to_assign) {
                    return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                }
                if JSArrayBufferView::is_detached_or_out_of_bounds(
                    receiver_ta.arrow().arrow().arrow() as *const JSArrayBufferView
                ) || LookupIterator::index(it) >= JSTypedArray::get_length(receiver_ta.arrow().arrow().arrow())
                {
                    return just_move::<bool>(true);
                }
            }
        }
        // Possibly migrate to the most up-to-date map that will be able to store
        // |value| under it->name().
        LookupIterator::prepare_for_data_property(it, to_assign);
        // Write the property value.
        LookupIterator::write_data_value(it, to_assign, false);
        just_move::<bool>(true)
    }

    pub unsafe fn add_data_property(
        it: *mut LookupIterator,
        value: DirectHandle<Self>,
        attributes: PropertyAttributes,
        should_throw: Maybe<ShouldThrow>,
        store_origin: StoreOrigin,
        semantics: EnforceDefineSemantics,
    ) -> Maybe<bool> {
        if !is_js_receiver(LookupIterator::get_receiver(it).deref_3().base) {
            return Self::cannot_create_property(
                LookupIterator::isolate(it),
                LookupIterator::get_receiver(it),
                DirectHandle::<Self>::from_direct_handle_name(LookupIterator::get_name(it)),
                should_throw,
            );
        }
        // Private symbols should be installed on JSProxy using
        // JSProxy::set_private_symbol.
        if is_js_proxy(LookupIterator::get_receiver(it).deref_3().base)
            && Name::is_private_internal(LookupIterator::get_name(it).arrow().arrow().arrow())
        {
            if matches!(get_should_throw(LookupIterator::isolate(it), should_throw), ShouldThrow::DontThrow) {
                return just_move::<bool>(false);
            } else {
                Isolate::throw(
                    LookupIterator::isolate(it),
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error(
                            Isolate::factory(LookupIterator::isolate(it)),
                            MessageTemplate::ProxyPrivate,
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
        let receiver = LookupIterator::get_store_target::<JSReceiver>(it);
        // If the receiver is a JSGlobalProxy, store on the prototype (JSGlobalObject)
        // instead. If the prototype is Null, the proxy is detached.
        if is_js_global_proxy_heap_object(receiver.deref().base) {
            return just_move::<bool>(true);
        }
        let isolate = LookupIterator::isolate(it);
        if LookupIterator::extending_non_extensible(it, receiver) {
            if is_wasm_object_heap_object(receiver.deref().base) {
                return_failure!(LookupIterator::isolate(it), ShouldThrow::ThrowOnError);
            }
            if matches!(get_should_throw(LookupIterator::isolate(it), should_throw), ShouldThrow::DontThrow) {
                return just_move::<bool>(false);
            } else {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                            Isolate::factory(isolate),
                            if matches!(semantics, EnforceDefineSemantics::Define) {
                                MessageTemplate::DefineDisallowed
                            } else {
                                MessageTemplate::ObjectNotExtensible
                            },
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
        if LookupIterator::is_element_with_object(it, receiver.deref()) {
            if is_js_array_heap_object(receiver.deref().base) {
                let array = cast::<DirectHandle<JSReceiver>, DirectHandle<JSArray>, JSArray, JSReceiver>(receiver);
                if JSArray::would_change_read_only_length(array, LookupIterator::array_index(it)) {
                    if matches!(get_should_throw(isolate, should_throw), ShouldThrow::DontThrow) {
                        return just_move::<bool>(false);
                    } else {
                        Isolate::throw(
                            isolate,
                            TaggedObject::from_tagged_impl(
                                factory::Factory::new_type_error_with_args_and_args_and_args_internalized_string(
                                    Isolate::factory(isolate),
                                    MessageTemplate::StrictReadOnlyProperty,
                                    FactoryBase::<factory::Factory>::length_string(
                                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                                    ),
                                    Self::type_of(isolate, DirectHandle::<Self>::from_direct_handle_js_array(array)),
                                    array,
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
            let receiver_obj = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(receiver);
            maybe_return!(
                JSObject::add_data_element(isolate, receiver_obj, LookupIterator::array_index(it), value, attributes),
                nothing_bool()
            );
            JSObject::validate_elements(isolate, receiver_obj.deref());
            return just_move::<bool>(true);
        }
        Self::transition_and_write_data_property(it, value, attributes, should_throw, store_origin)
    }

    pub unsafe fn transition_and_write_data_property(
        it: *mut LookupIterator,
        value: DirectHandle<Self>,
        attributes: PropertyAttributes,
        should_throw: Maybe<ShouldThrow>,
        store_origin: StoreOrigin,
    ) -> Maybe<bool> {
        let receiver = LookupIterator::get_store_target::<Union<JSObject, JSProxy>>(it);
        LookupIterator::update_protector(it, MaybeDirectHandle::<Self>::new(), MaybeDirectHandle::<Self>::new());
        // Migrate to the most up-to-date map that will be able to store |value|
        // under it->name() with |attributes|.
        LookupIterator::prepare_transition_to_data_property(it, receiver, value, attributes, store_origin);
        // Apply the transitions -- this can fail if there are too many properties.
        let transitioned = LookupIterator::apply_transition_to_data_property(it, receiver, should_throw);
        if !transitioned.from_maybe(&false) {
            return transitioned;
        }
        // Write the property value.
        LookupIterator::write_data_value(it, value, true);
        just_move::<bool>(true)
    }

    pub unsafe fn share_slow_direct_handle(
        isolate: *mut Isolate,
        value: DirectHandle<HeapObject>,
        throw_if_cannot_be_shared: ShouldThrow,
    ) -> MaybeDirectHandle<Self> {
        // Use Object::share() if value might already be shared.
        rt::scoped!(publish_guard = rt::room!(SharedObjectSafePublishGuard));
        if is_string_heap_object(value.deref_heap_object()) {
            return MaybeDirectHandle::from_direct_handle_string(String::share_direct_handle(
                isolate,
                cast::<DirectHandle<HeapObject>, DirectHandle<String>, String, HeapObject>(value),
            ));
        }
        if is_heap_number_heap_object(value.deref_heap_object()) {
            let bits = HeapNumber::value_as_bits(
                cast::<TaggedHeapObject, Tagged<HeapNumber>, HeapNumber, HeapObject>(value.deref_heap_object()).arrow(),
            );
            return MaybeDirectHandle::from_handle::<HeapNumber>(
                FactoryBase::<factory::Factory>::new_heap_number_from_bits::<
                    { AllocationType::SharedOld as u8 },
                    Isolate,
                >(Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>, bits),
            );
        }
        if matches!(throw_if_cannot_be_shared, ShouldThrow::ThrowOnError) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args::<DirectHandle<HeapObject>, HeapObject>(
                        Isolate::factory(isolate),
                        MessageTemplate::CannotBeShared,
                        value,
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
        MaybeDirectHandle::new()
    }

    pub unsafe fn share_slow_handle(
        isolate: *mut Isolate,
        value: Handle<HeapObject>,
        throw_if_cannot_be_shared: ShouldThrow,
    ) -> MaybeHandle<Self> {
        // Use Object::share() if value might already be shared.
        rt::scoped!(publish_guard = rt::room!(SharedObjectSafePublishGuard));
        if is_string_heap_object(value.deref_heap_object()) {
            return MaybeHandle::from_handle::<String>(String::share_handle(
                isolate,
                cast::<Handle<HeapObject>, Handle<String>, String, HeapObject>(value),
            ));
        }
        if is_heap_number_heap_object(value.deref_heap_object()) {
            let bits = HeapNumber::value_as_bits(
                cast::<TaggedHeapObject, Tagged<HeapNumber>, HeapNumber, HeapObject>(value.deref_heap_object()).arrow(),
            );
            return MaybeHandle::from_handle::<HeapNumber>(
                FactoryBase::<factory::Factory>::new_heap_number_from_bits::<
                    { AllocationType::SharedOld as u8 },
                    Isolate,
                >(Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>, bits),
            );
        }
        if matches!(throw_if_cannot_be_shared, ShouldThrow::ThrowOnError) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args_heap_object(
                        Isolate::factory(isolate),
                        MessageTemplate::CannotBeShared,
                        value,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeHandle::new()
    }
}

pub unsafe fn append_unique_callbacks(
    isolate: *mut Isolate,
    callbacks: DirectHandle<ArrayList>,
    array: DirectHandle<FixedArray>,
    mut valid_descriptors: i32,
) -> i32 {
    let nof_callbacks =
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut ArrayList::ulength(callbacks.arrow().arrow().arrow()));
    // Fill in new callback descriptors.  Process the callbacks from
    // back to front so that the last callback with a given name takes
    // precedence over previously added callbacks with that name.
    let mut i = (nof_callbacks as i32).wrapping_sub(1);
    while i >= 0 {
        let entry = DirectHandle::<AccessorInfo>::with_object(
            cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(TaggedArrayBaseArrayList::get(
                callbacks.arrow().arrow().arrow() as *const TaggedArrayBaseArrayList,
                i as u32,
            )),
            isolate,
        );
        let key = DirectHandle::<Name>::with_object(
            cast::<Tagged<Name>, Tagged<Name>, Name, Name>(AccessorInfo::name(entry.arrow().arrow().arrow())),
            isolate,
        );
        // Check if a descriptor with this name already exists before writing.
        if !FixedArrayAppender::contains(key, entry, valid_descriptors, array) {
            FixedArrayAppender::insert(key, entry, valid_descriptors, array);
            valid_descriptors = valid_descriptors.wrapping_add(1);
        }
        i -= 1;
    }
    valid_descriptors
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayAppender {
    pub _empty: u8,
}

impl FixedArrayAppender {
    #[inline]
    pub unsafe fn contains(
        key: DirectHandle<Name>,
        entry: DirectHandle<AccessorInfo>,
        valid_descriptors: i32,
        array: DirectHandle<FixedArray>,
    ) -> bool {
        for i in 0..valid_descriptors {
            if key.deref().base.base.eq(AccessorInfo::name(
                cast::<TaggedObject, Tagged<AccessorInfo>, AccessorInfo, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        array.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i as u32,
                    ),
                )
                .arrow(),
            )
            .base
            .base)
            {
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn insert(
        key: DirectHandle<Name>,
        entry: DirectHandle<AccessorInfo>,
        valid_descriptors: i32,
        array: DirectHandle<FixedArray>,
    ) {
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            valid_descriptors as u32,
            TaggedObject::from_tagged_impl(entry.deref().base.base),
            DEFAULT_MODE,
        );
    }
}

impl AccessorInfo {
    /// Append all descriptors to the array that are not already there.
    /// Return number added.
    pub unsafe fn append_unique(
        isolate: *mut Isolate,
        descriptors: DirectHandle<Object>,
        array: DirectHandle<FixedArray>,
        valid_descriptors: i32,
    ) -> i32 {
        let callbacks = cast::<DirectHandle<Object>, DirectHandle<ArrayList>, ArrayList, Object>(descriptors);
        append_unique_callbacks(isolate, callbacks, array, valid_descriptors)
    }
}

impl JSProxy {
    pub unsafe fn revoke(proxy: DirectHandle<Self>) {
        let isolate = Isolate::Current();
        // If this fails then some Proxy allocation code path that created
        // revocable Proxies didn't set the bit correctly.
        check!(
            BitFieldBool0U32::decode::<{ BitFieldBool0U32::MASK_BOOL }>(
                Self::flags(proxy.arrow().arrow().arrow()) as u32
            ),
            c"JSProxy::IsRevocableBit::decode(proxy->flags())"
        );
        // https://tc39.es/ecma262/#sec-proxy-revocation-functions
        if !Self::is_revoked(proxy.arrow().arrow().arrow()) {
            // 5. Set p.[[ProxyTarget]] to null.
            Self::set_target(
                proxy.arrow().arrow().arrow(),
                TaggedJSPrototype::from_tagged_read_only::<Null>(
                    roots::ReadOnlyRoots::from_isolate(isolate).null_value(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            // 6. Set p.[[ProxyHandler]] to null.
            Self::set_handler(
                proxy.arrow().arrow().arrow(),
                TaggedJSPrototype::from_tagged_read_only::<Null>(
                    roots::ReadOnlyRoots::from_isolate(isolate).null_value(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }

    /// https://tc39.es/ecma262/#sec-isarray.  NOT to be confused with %_IsArray.
    pub unsafe fn is_array(mut proxy: DirectHandle<Self>) -> Maybe<bool> {
        let isolate = Isolate::Current();
        let mut object = cast::<DirectHandle<Self>, DirectHandle<JSReceiver>, JSReceiver, Self>(proxy);
        for _ in 0..Self::MAX_ITERATION_LIMIT {
            proxy = cast::<DirectHandle<JSReceiver>, DirectHandle<Self>, Self, JSReceiver>(object);
            if Self::is_revoked(proxy.arrow().arrow().arrow()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::ProxyRevoked,
                            FactoryBase::<factory::Factory>::new_string_from_ascii_checked(
                                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                                c"IsArray".as_ptr(),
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
                return nothing_bool();
            }
            object = direct_handle_tagged::<Tagged<JSReceiver>, JSReceiver>(
                cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(Self::target(
                    proxy.arrow().arrow().arrow(),
                )),
                isolate,
            );
            if is_js_array_heap_object(object.deref().base) {
                return just_move::<bool>(true);
            }
            if !is_js_proxy_heap_object(object.deref().base) {
                return just_move::<bool>(false);
            }
        }
        // Too deep recursion, throw a range_error.
        Isolate::stack_overflow(isolate);
        nothing_bool()
    }

    /// ES6 9.5.7
    pub unsafe fn has_property(
        isolate: *mut Isolate,
        proxy: DirectHandle<Self>,
        name: DirectHandle<Name>,
    ) -> Maybe<bool> {
        stack_check!(isolate, nothing_bool());
        // 1. (Assert)
        // 2. Let handler be the value of the [[ProxyHandler]] internal slot of O.
        let handler = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Self::handler(proxy.arrow().arrow().arrow()).base.base),
            isolate,
        );
        // 3. If handler is null, throw a TypeError exception.
        // 4. Assert: Type(handler) is Object.
        if Self::is_revoked(proxy.arrow().arrow().arrow()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args_internalized_string(
                        Isolate::factory(isolate),
                        MessageTemplate::ProxyRevoked,
                        FactoryBase::<factory::Factory>::has_string::<Isolate>(
                            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                        ),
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
        // 5. Let target be the value of the [[ProxyTarget]] internal slot of O.
        let target = DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(Self::target(
                proxy.arrow().arrow().arrow(),
            )),
            isolate,
        );
        // 6. Let trap be ? GetMethod(handler, "has").
        let mut trap = DirectHandle::<Object>::new();
        assign_return_on_exception_3!(
            &raw mut trap,
            Object::get_method(
                isolate,
                cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(handler),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<factory::Factory>::has_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                ))
            )
        );
        // 7. If trap is undefined, then
        if is_undefined_object(trap.deref_object()) {
            // 7a. Return target.[[HasProperty]](P).
            return JSReceiver::has_property_isolate(isolate, target, name);
        }
        // 8. Let booleanTrapResult be ToBoolean(? Call(trap, handler, «target, P»)).
        let mut trap_result_obj = DirectHandle::<Object>::new();
        let mut args: [DirectHandle<Object>; 2] = [
            DirectHandle::<Object>::from_direct_handle_js_receiver(target),
            DirectHandle::<Object>::from_direct_handle_name(name),
        ];
        assign_return_on_exception_2!(
            &raw mut trap_result_obj,
            Execution::call(
                isolate,
                trap,
                handler,
                vector_of_array_ref::<DirectHandle<Object>, 2>(&raw mut args).to_object_direct_handle_vector()
            )
        );
        let boolean_trap_result = Object::boolean_value::<Isolate>(trap_result_obj.deref_object(), isolate);
        // 9. If booleanTrapResult is false, then:
        if !boolean_trap_result {
            maybe_return!(Self::check_has_trap(isolate, name, target), nothing_bool());
        }
        // 10. Return booleanTrapResult.
        just::<bool>(boolean_trap_result)
    }

    /// This function never returns false.
    /// It returns either true or throws.
    pub unsafe fn check_has_trap(
        isolate: *mut Isolate,
        name: DirectHandle<Name>,
        target: DirectHandle<JSReceiver>,
    ) -> Maybe<bool> {
        // 9a. Let targetDesc be ? target.[[GetOwnProperty]](P).
        let mut target_desc = PropertyDescriptor::new();
        let target_found = JSReceiver::get_own_property_descriptor_isolate(
            isolate,
            target,
            DirectHandle::<Object>::from_direct_handle_name(name),
            &raw mut target_desc,
        );
        maybe_return!(target_found, nothing_bool());
        // 9b. If targetDesc is not undefined, then:
        if Maybe::<bool>::from_just(&raw const target_found) {
            // 9b i. If targetDesc.[[Configurable]] is false, throw a type_error
            //       exception.
            if !PropertyDescriptor::configurable(&raw const target_desc) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                            Isolate::factory(isolate),
                            MessageTemplate::ProxyHasNonConfigurable,
                            name,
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
            // 9b ii. Let extensibleTarget be ? IsExtensible(target).
            let extensible_target = JSReceiver::is_extensible(isolate, target);
            maybe_return!(extensible_target, nothing_bool());
            // 9b iii. If extensibleTarget is false, throw a type_error exception.
            if !Maybe::<bool>::from_just(&raw const extensible_target) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                            Isolate::factory(isolate),
                            MessageTemplate::ProxyHasNonExtensible,
                            name,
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

    /// ES6 9.5.9
    pub unsafe fn set_property(
        proxy: DirectHandle<Self>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object>,
        receiver: DirectHandle<UnionHeapNumberBigInt>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        let isolate = Isolate::Current();
        stack_check!(isolate, nothing_bool());
        let factory = Isolate::factory(isolate);
        let trap_name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<factory::Factory>::set_string_2(factory as *mut FactoryBase<factory::Factory>),
        );
        if Self::is_revoked(proxy.arrow().arrow().arrow()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                        factory,
                        MessageTemplate::ProxyRevoked,
                        trap_name,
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
        let target = DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(Self::target(
                proxy.arrow().arrow().arrow(),
            )),
            isolate,
        );
        let handler = DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(Self::handler(
                proxy.arrow().arrow().arrow(),
            )),
            isolate,
        );
        let mut trap = DirectHandle::<Object>::new();
        assign_return_on_exception_3!(
            &raw mut trap,
            Object::get_method(isolate, handler, DirectHandle::<Name>::from_direct_handle(trap_name))
        );
        if is_undefined_object(trap.deref_object()) {
            rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
            rt::local!(
                it = LookupIterator::construct_with_key_and_lookup_start_object(
                    isolate,
                    receiver,
                    *key,
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(target),
                    LookupIteratorConfiguration::DEFAULT
                )
            );
            return Object::set_super_property(it, value, StoreOrigin::MaybeKeyed, should_throw);
        }
        let mut trap_result = DirectHandle::<Object>::new();
        let mut args: [DirectHandle<Object>; 4] = [
            DirectHandle::<Object>::from_direct_handle_js_receiver(target),
            DirectHandle::<Object>::from_direct_handle_name(name),
            value,
            DirectHandle::<Object>::from_direct_handle_js_any(receiver),
        ];
        assign_return_on_exception_2!(
            &raw mut trap_result,
            Execution::call(
                isolate,
                trap,
                DirectHandle::<Object>::from_direct_handle_js_receiver(handler),
                vector_of_array_ref::<DirectHandle<Object>, 4>(&raw mut args).to_object_direct_handle_vector()
            )
        );
        if !Object::boolean_value::<Isolate>(trap_result.deref_object(), isolate) {
            if matches!(get_should_throw(isolate, should_throw), ShouldThrow::DontThrow) {
                return just_move::<bool>(false);
            } else {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args_and_args::<
                            DirectHandle<String>,
                            DirectHandle<Name>,
                            String,
                            Name,
                        >(
                            Isolate::factory(isolate), MessageTemplate::ProxyTrapReturnedFalsishFor, trap_name, name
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
        let result = Self::check_get_set_trap_result(isolate, name, target, value, AccessKind::Set);
        if result.is_null() {
            return nothing_bool();
        }
        just_move::<bool>(true)
    }

    /// ES6 9.5.10 (when passed LanguageMode::kSloppy)
    pub unsafe fn delete_property_or_element(
        proxy: DirectHandle<Self>,
        name: DirectHandle<Name>,
        language_mode: LanguageMode,
    ) -> Maybe<bool> {
        let should_throw: ShouldThrow =
            if is_sloppy(language_mode) { ShouldThrow::DontThrow } else { ShouldThrow::ThrowOnError };
        let isolate = Isolate::Current();
        stack_check!(isolate, nothing_bool());
        let factory = Isolate::factory(isolate);
        let trap_name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<factory::Factory>::delete_property_string::<Isolate>(
                factory as *mut FactoryBase<factory::Factory>,
            ),
        );
        if Self::is_revoked(proxy.arrow().arrow().arrow()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                        factory,
                        MessageTemplate::ProxyRevoked,
                        trap_name,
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
        let target = DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(Self::target(
                proxy.arrow().arrow().arrow(),
            )),
            isolate,
        );
        let handler = DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(Self::handler(
                proxy.arrow().arrow().arrow(),
            )),
            isolate,
        );
        let mut trap = DirectHandle::<Object>::new();
        assign_return_on_exception_3!(
            &raw mut trap,
            Object::get_method(isolate, handler, DirectHandle::<Name>::from_direct_handle(trap_name))
        );
        if is_undefined_object(trap.deref_object()) {
            return JSReceiver::delete_property_or_element(isolate, target, name, language_mode);
        }
        let mut trap_result = DirectHandle::<Object>::new();
        let mut args: [DirectHandle<Object>; 2] = [
            DirectHandle::<Object>::from_direct_handle_js_receiver(target),
            DirectHandle::<Object>::from_direct_handle_name(name),
        ];
        assign_return_on_exception_2!(
            &raw mut trap_result,
            Execution::call(
                isolate,
                trap,
                DirectHandle::<Object>::from_direct_handle_js_receiver(handler),
                vector_of_array_ref::<DirectHandle<Object>, 2>(&raw mut args).to_object_direct_handle_vector()
            )
        );
        if !Object::boolean_value::<Isolate>(trap_result.deref_object(), isolate) {
            if matches!(should_throw, ShouldThrow::DontThrow) {
                return just_move::<bool>(false);
            } else {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args_and_args::<
                            DirectHandle<String>,
                            DirectHandle<Name>,
                            String,
                            Name,
                        >(
                            Isolate::factory(isolate), MessageTemplate::ProxyTrapReturnedFalsishFor, trap_name, name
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
        // Enforce the invariant.
        Self::check_delete_trap(isolate, name, target)
    }

    /// ES6 9.5.10
    pub unsafe fn check_delete_trap(
        isolate: *mut Isolate,
        name: DirectHandle<Name>,
        target: DirectHandle<JSReceiver>,
    ) -> Maybe<bool> {
        // 10. Let targetDesc be ? target.[[GetOwnProperty]](P).
        let mut target_desc = PropertyDescriptor::new();
        let target_found = JSReceiver::get_own_property_descriptor_isolate(
            isolate,
            target,
            DirectHandle::<Object>::from_direct_handle_name(name),
            &raw mut target_desc,
        );
        maybe_return!(target_found, nothing_bool());
        // 11. If targetDesc is undefined, return true.
        if Maybe::<bool>::from_just(&raw const target_found) {
            // 12. If targetDesc.[[Configurable]] is false, throw a TypeError exception.
            if !PropertyDescriptor::configurable(&raw const target_desc) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                            Isolate::factory(isolate),
                            MessageTemplate::ProxyDeletePropertyNonConfigurable,
                            name,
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
            // 13. Let extensibleTarget be ? IsExtensible(target).
            let extensible_target = JSReceiver::is_extensible(isolate, target);
            maybe_return!(extensible_target, nothing_bool());
            // 14. If extensibleTarget is false, throw a TypeError exception.
            if !Maybe::<bool>::from_just(&raw const extensible_target) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                            Isolate::factory(isolate),
                            MessageTemplate::ProxyDeletePropertyNonExtensible,
                            name,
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

    pub unsafe fn make(
        isolate: *mut Isolate,
        target: DirectHandle<Object>,
        handler: DirectHandle<Object>,
        revocable: bool,
    ) -> MaybeDirectHandle<Self> {
        if !is_js_receiver(target.deref_object()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::ProxyNonObject)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if !is_js_receiver(handler.deref_object()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::ProxyNonObject)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_handle::<Self>(factory::Factory::new_js_proxy(
            Isolate::factory(isolate),
            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(target),
            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(handler),
            revocable,
        ))
    }

    pub unsafe fn get_property_attributes(it: *mut LookupIterator) -> Maybe<u32> {
        let mut desc = PropertyDescriptor::new();
        let found = Self::get_own_property_descriptor(
            LookupIterator::isolate(it),
            LookupIterator::get_holder::<Self>(it),
            LookupIterator::get_name(it),
            &raw mut desc,
        );
        maybe_return!(found, nothing_6());
        if !Maybe::<bool>::from_just(&raw const found) {
            return just_move::<PropertyAttributes>(ABSENT);
        }
        just_move::<PropertyAttributes>(PropertyDescriptor::to_attributes(&raw mut desc))
    }
}

/// TODO(jkummerow): Consider unification with FastAsArrayLength() in
/// accessors.cc.
pub unsafe fn property_key_to_array_length(value: DirectHandle<Object>, length: *mut u32) -> bool {
    if Object::to_array_length(value.deref_object(), length) {
        return true;
    }
    if is_string(value.deref_object()) {
        return String::as_array_index(
            cast::<TaggedObject, Tagged<String>, String, Object>(value.deref_object()).arrow(),
            length,
        );
    }
    false
}

pub unsafe fn property_key_to_array_index(index_obj: DirectHandle<Object>, output: *mut u32) -> bool {
    property_key_to_array_length(index_obj, output) && *output != MAX_UINT32
}

impl JSArray {
    /// ES6 9.4.2.1
    /// ES6 9.4.2.1
    /// static
    pub unsafe fn define_own_property(
        isolate: *mut Isolate,
        o: DirectHandle<Self>,
        mut name: DirectHandle<Object>,
        desc: *mut PropertyDescriptor,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        if is_name(name.deref_object()) {
            name = DirectHandle::<Object>::from_direct_handle_name(factory::Factory::internalize_name_name_2(
                Isolate::factory(isolate),
                cast::<DirectHandle<Object>, DirectHandle<Name>, Name, Object>(name),
            ));
        }
        // 1. Assert: IsPropertyKey(P) is true. ("P" is |name|.)
        // 2. If P is "length", then:
        if name.deref_object().base.eq(roots::ReadOnlyRoots::from_isolate(isolate).length_string().base.base.base) {
            // 2a. Return ArraySetLength(A, Desc).
            return Self::array_set_length(isolate, o, desc, should_throw);
        }
        // 3. Else if P is an array index, then:
        let mut index: u32 = 0;
        if property_key_to_array_index(name, &raw mut index) {
            // 3a. Let oldLenDesc be OrdinaryGetOwnProperty(A, "length").
            let mut old_len_desc = PropertyDescriptor::new();
            JSReceiver::get_own_property_descriptor_isolate(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_array(o),
                DirectHandle::<Object>::from_handle_internalized_string(
                    FactoryBase::<factory::Factory>::length_string(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                    ),
                ),
                &raw mut old_len_desc,
            );
            // 3b. (Assert)
            // 3c. Let oldLen be oldLenDesc.[[Value]].
            let mut old_len: u32 = 0;
            check!(
                Object::to_array_length(
                    PropertyDescriptor::value(&raw const old_len_desc).deref_3().base,
                    &raw mut old_len
                ),
                c"Object::ToArrayLength(*old_len_desc.value(), &old_len)"
            );
            // 3d. Let index be ToUint32(P).
            // (Already done above.)
            // 3e. (Assert)
            // 3f. If index >= oldLen and oldLenDesc.[[Writable]] is false,
            //     return false.
            if index >= old_len
                && PropertyDescriptor::has_writable(&raw const old_len_desc)
                && !PropertyDescriptor::writable(&raw const old_len_desc)
            {
                if matches!(get_should_throw(isolate, should_throw), ShouldThrow::DontThrow) {
                    return just_move::<bool>(false);
                } else {
                    Isolate::throw(
                        isolate,
                        TaggedObject::from_tagged_impl(
                            factory::Factory::new_type_error_with_args_object(
                                Isolate::factory(isolate),
                                MessageTemplate::DefineDisallowed,
                                name,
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
            // 3g. Let succeeded be OrdinaryDefineOwnProperty(A, P, Desc).
            let mut succeeded = JSReceiver::ordinary_define_own_property(
                isolate,
                DirectHandle::<JSObject>::from_direct_handle_js_array(o),
                name,
                desc,
                should_throw,
            );
            // 3h. Assert: succeeded is not an abrupt completion.
            //     In our case, if should_throw == kThrowOnError, it can be!
            // 3i. If succeeded is false, return false.
            if succeeded.is_nothing() || !Maybe::<bool>::from_just(&raw const succeeded) {
                return succeeded;
            }
            // 3j. If index >= oldLen, then:
            if index >= old_len {
                // 3j i. Set oldLenDesc.[[Value]] to index + 1.
                PropertyDescriptor::set_value(
                    &raw mut old_len_desc,
                    DirectHandle::<UnionHeapNumberBigInt>::from_handle_number(
                        FactoryBase::<factory::Factory>::new_number_from_uint::<Isolate, { AllocationType::Young as u8 }>(
                            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                            index.wrapping_add(1),
                        ),
                    ),
                );
                // 3j ii. Let succeeded be
                //        ordinary_define_own_property(A, "length", oldLenDesc).
                succeeded = JSReceiver::ordinary_define_own_property(
                    isolate,
                    DirectHandle::<JSObject>::from_direct_handle_js_array(o),
                    DirectHandle::<Object>::from_handle_internalized_string(
                        FactoryBase::<factory::Factory>::length_string(
                            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                        ),
                    ),
                    &raw mut old_len_desc,
                    should_throw,
                );
                // 3j iii. Assert: succeeded is true.
            }
            // 3k. Return true.
            return just_move::<bool>(true);
        }
        // 4. Return OrdinaryDefineOwnProperty(A, P, Desc).
        JSReceiver::ordinary_define_own_property(
            isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(o),
            name,
            desc,
            should_throw,
        )
    }

    /// Part of ES6 9.4.2.4 ArraySetLength.
    /// static
    pub unsafe fn anything_to_array_length(
        isolate: *mut Isolate,
        length_object: DirectHandle<Object>,
        output: *mut u32,
    ) -> bool {
        // Fast path: check numbers and strings that can be converted directly
        // and unobservably.
        if Object::to_array_length(length_object.deref_object(), output) {
            return true;
        }
        if is_string(length_object.deref_object())
            && String::as_array_index(
                cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(length_object)
                    .arrow()
                    .arrow()
                    .arrow(),
                output,
            )
        {
            return true;
        }
        // Slow path: follow steps in ES6 9.4.2.4 "ArraySetLength".
        // 3. Let newLen be ToUint32(Desc.[[Value]]).
        let mut uint32_v = DirectHandleHeapNumber::new();
        if !Object::to_uint32_isolate(isolate, length_object).to_handle(&raw mut uint32_v) {
            // 4. ReturnIfAbrupt(newLen).
            return false;
        }
        // 5. Let numberLen be ToNumber(Desc.[[Value]]).
        let mut number_v = DirectHandleHeapNumber::new();
        if !Object::to_number_object_direct_handle(isolate, length_object).to_handle(&raw mut number_v) {
            // 6. ReturnIfAbrupt(newLen).
            return false;
        }
        // 7. If newLen != numberLen, throw a RangeError exception.
        if Object::number_value(uint32_v.deref_3()) != Object::number_value(number_v.deref_3()) {
            let exception = DirectHandle::<Object>::from_handle_js_object(factory::Factory::new_range_error(
                Isolate::factory(isolate),
                MessageTemplate::InvalidArrayLength,
            ));
            Isolate::throw(isolate, exception.deref_object(), std::ptr::null_mut::<MessageLocation>(), false);
            return false;
        }
        check!(Object::to_array_length(uint32_v.deref_3().base, output), c"Object::ToArrayLength(*uint32_v, output)");
        true
    }

    /// ES6 9.4.2.4
    /// static
    pub unsafe fn array_set_length(
        isolate: *mut Isolate,
        a: DirectHandle<Self>,
        desc: *mut PropertyDescriptor,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        // 1. If the [[Value]] field of Desc is absent, then
        if !PropertyDescriptor::has_value(desc) {
            // 1a. Return OrdinaryDefineOwnProperty(A, "length", Desc).
            return JSReceiver::ordinary_define_own_property(
                isolate,
                DirectHandle::<JSObject>::from_direct_handle_js_array(a),
                DirectHandle::<Object>::from_handle_internalized_string(
                    FactoryBase::<factory::Factory>::length_string(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                    ),
                ),
                desc,
                should_throw,
            );
        }
        // 2. Let newLenDesc be a copy of Desc.
        // (Actual copying is not necessary.)
        let new_len_desc = desc;
        // 3. - 7. Convert Desc.[[Value]] to newLen.
        let mut new_len: u32 = 0;
        if !Self::anything_to_array_length(
            isolate,
            DirectHandle::<Object>::from_handle_js_any(PropertyDescriptor::value(desc)),
            &raw mut new_len,
        ) {
            return nothing_bool();
        }
        // 8. Set newLenDesc.[[Value]] to newLen.
        // (Done below, if needed.)
        // 9. Let oldLenDesc be OrdinaryGetOwnProperty(A, "length").
        let mut old_len_desc = PropertyDescriptor::new();
        let mut success = JSReceiver::get_own_property_descriptor_isolate(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_array(a),
            DirectHandle::<Object>::from_handle_internalized_string(FactoryBase::<factory::Factory>::length_string(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            )),
            &raw mut old_len_desc,
        );
        // 10. (Assert)
        // 11. Let oldLen be oldLenDesc.[[Value]].
        let mut old_len: u32 = 0;
        check!(
            Object::to_array_length(
                PropertyDescriptor::value(&raw const old_len_desc).deref_3().base,
                &raw mut old_len
            ),
            c"Object::ToArrayLength(*old_len_desc.value(), &old_len)"
        );
        // 12. If newLen >= oldLen, then
        if new_len >= old_len {
            // 8. Set newLenDesc.[[Value]] to newLen.
            // 12a. Return OrdinaryDefineOwnProperty(A, "length", newLenDesc).
            PropertyDescriptor::set_value(
                new_len_desc,
                DirectHandle::<UnionHeapNumberBigInt>::from_handle_number(
                    FactoryBase::<factory::Factory>::new_number_from_uint::<Isolate, { AllocationType::Young as u8 }>(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                        new_len,
                    ),
                ),
            );
            return JSReceiver::ordinary_define_own_property(
                isolate,
                DirectHandle::<JSObject>::from_direct_handle_js_array(a),
                DirectHandle::<Object>::from_handle_internalized_string(
                    FactoryBase::<factory::Factory>::length_string(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                    ),
                ),
                new_len_desc,
                should_throw,
            );
        }
        // 13. If oldLenDesc.[[Writable]] is false, return false.
        // Also handle the {configurable: true} and enumerable changes
        // since we later use JSArray::SetLength instead of
        // ordinary_define_own_property to change the length,
        // and it doesn't have access to the descriptor anymore.
        if !PropertyDescriptor::writable(&raw const old_len_desc)
            || PropertyDescriptor::configurable(new_len_desc)
            || (PropertyDescriptor::has_enumerable(new_len_desc)
                && PropertyDescriptor::enumerable(&raw const old_len_desc)
                    != PropertyDescriptor::enumerable(new_len_desc))
        {
            if matches!(get_should_throw(isolate, should_throw), ShouldThrow::DontThrow) {
                return just_move::<bool>(false);
            } else {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args_internalized_string(
                            Isolate::factory(isolate),
                            MessageTemplate::RedefineDisallowed,
                            FactoryBase::<factory::Factory>::length_string(
                                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                            ),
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
        // 14. If newLenDesc.[[Writable]] is absent or has the value true,
        // let newWritable be true.
        let mut new_writable = false;
        if !PropertyDescriptor::has_writable(new_len_desc) || PropertyDescriptor::writable(new_len_desc) {
            new_writable = true;
        } else {
            // 15. Else,
            // 15a. Need to defer setting the [[Writable]] attribute to false in case
            //      any elements cannot be deleted.
            // 15b. Let newWritable be false. (It's initialized as "false" anyway.)
            // 15c. Set newLenDesc.[[Writable]] to true.
            // (Not needed.)
        }
        // Most of steps 16 through 19 is implemented by JSArray::SetLength.
        maybe_return!(Self::set_length_isolate(isolate, a, new_len), nothing_bool());
        // Steps 19d-ii, 20.
        if !new_writable {
            let mut readonly = PropertyDescriptor::new();
            PropertyDescriptor::set_writable(&raw mut readonly, false);
            success = JSReceiver::ordinary_define_own_property(
                isolate,
                DirectHandle::<JSObject>::from_direct_handle_js_array(a),
                DirectHandle::<Object>::from_handle_internalized_string(
                    FactoryBase::<factory::Factory>::length_string(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                    ),
                ),
                &raw mut readonly,
                should_throw,
            );
        }
        let mut actual_new_len: u32 = 0;
        check!(
            Object::to_array_length(Self::length(a.arrow().arrow().arrow()).base, &raw mut actual_new_len),
            c"Object::ToArrayLength(a->length(), &actual_new_len)"
        );
        // Steps 19d-v, 21. Return false if there were non-deletable elements.
        let result = actual_new_len == new_len;
        if !result {
            if matches!(get_should_throw(isolate, should_throw), ShouldThrow::DontThrow) {
                return just_move::<bool>(false);
            } else {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args_and_args_js_array(
                            Isolate::factory(isolate),
                            MessageTemplate::StrictCannotDeleteProperty,
                            FactoryBase::<factory::Factory>::new_number_from_uint::<
                                Isolate,
                                { AllocationType::Young as u8 },
                            >(
                                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                                actual_new_len.wrapping_sub(1),
                            ),
                            a,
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
        just::<bool>(result)
    }
}

impl JSProxy {
    /// ES6 9.5.6
    /// ES6 9.5.6
    /// static
    pub unsafe fn define_own_property(
        isolate: *mut Isolate,
        proxy: DirectHandle<Self>,
        key: DirectHandle<Object>,
        desc: *mut PropertyDescriptor,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        stack_check!(isolate, nothing_bool());
        if is_symbol(key.deref_object())
            && Name::is_private_internal(
                cast::<DirectHandle<Object>, DirectHandle<Symbol>, Symbol, Object>(key).arrow().arrow().arrow()
                    as *mut Name,
            )
        {
            return Self::set_private_symbol(
                isolate,
                proxy,
                cast::<DirectHandle<Object>, DirectHandle<Symbol>, Symbol, Object>(key),
                desc,
                should_throw,
            );
        }
        let trap_name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<factory::Factory>::define_property_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
            ),
        );
        // 1. Assert: IsPropertyKey(P) is true.
        // 2. Let handler be the value of the [[ProxyHandler]] internal slot of O.
        let handler = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Self::handler(proxy.arrow().arrow().arrow()).base.base),
            isolate,
        );
        // 3. If handler is null, throw a TypeError exception.
        // 4. Assert: Type(handler) is Object.
        if Self::is_revoked(proxy.arrow().arrow().arrow()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                        Isolate::factory(isolate),
                        MessageTemplate::ProxyRevoked,
                        trap_name,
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
        // 5. Let target be the value of the [[ProxyTarget]] internal slot of O.
        let target = DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(Self::target(
                proxy.arrow().arrow().arrow(),
            )),
            isolate,
        );
        // 6. Let trap be ? GetMethod(handler, "defineProperty").
        let mut trap = DirectHandle::<Object>::new();
        assign_return_on_exception_3!(
            &raw mut trap,
            Object::get_method(
                isolate,
                cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(handler),
                DirectHandle::<Name>::from_direct_handle(trap_name)
            )
        );
        // 7. If trap is undefined, then:
        if is_undefined_object(trap.deref_object()) {
            // 7a. Return target.[[DefineOwnProperty]](P, Desc).
            return JSReceiver::define_own_property(isolate, target, key, desc, should_throw);
        }
        // 8. Let descObj be FromPropertyDescriptor(Desc).
        let desc_obj =
            DirectHandle::<Object>::from_direct_handle_js_object(PropertyDescriptor::to_object(desc, isolate));
        // 9. Let booleanTrapResult be
        //    ToBoolean(? Call(trap, handler, «target, P, descObj»)).
        let property_name: DirectHandle<Name> = if is_name(key.deref_object()) {
            cast::<DirectHandle<Object>, DirectHandle<Name>, Name, Object>(key)
        } else {
            DirectHandle::<Name>::from_handle(cast::<Handle<String>, Handle<Name>, Name, String>(
                FactoryBase::<factory::Factory>::number_to_string_with_number(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                    key,
                    NumberCacheMode::Both,
                ),
            ))
        };
        // Do not leak private property names.
        let mut trap_result_obj = DirectHandle::<Object>::new();
        let mut args: [DirectHandle<Object>; 3] = [
            DirectHandle::<Object>::from_direct_handle_js_receiver(target),
            DirectHandle::<Object>::from_direct_handle_name(property_name),
            desc_obj,
        ];
        assign_return_on_exception_2!(
            &raw mut trap_result_obj,
            Execution::call(
                isolate,
                trap,
                handler,
                vector_of_array_ref::<DirectHandle<Object>, 3>(&raw mut args).to_object_direct_handle_vector()
            )
        );
        // 10. If booleanTrapResult is false, return false.
        if !Object::boolean_value::<Isolate>(trap_result_obj.deref_object(), isolate) {
            if matches!(get_should_throw(isolate, should_throw), ShouldThrow::DontThrow) {
                return just_move::<bool>(false);
            } else {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args_and_args::<
                            DirectHandle<String>,
                            DirectHandle<Name>,
                            String,
                            Name,
                        >(
                            Isolate::factory(isolate),
                            MessageTemplate::ProxyTrapReturnedFalsishFor,
                            trap_name,
                            property_name,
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
        // 11. Let targetDesc be ? target.[[GetOwnProperty]](P).
        let mut target_desc = PropertyDescriptor::new();
        let target_found = JSReceiver::get_own_property_descriptor_isolate(isolate, target, key, &raw mut target_desc);
        maybe_return!(target_found, nothing_bool());
        // 12. Let extensibleTarget be ? IsExtensible(target).
        let maybe_extensible = JSReceiver::is_extensible(isolate, target);
        maybe_return!(maybe_extensible, nothing_bool());
        let extensible_target = Maybe::<bool>::from_just(&raw const maybe_extensible);
        // 13. If Desc has a [[Configurable]] field and if Desc.[[Configurable]]
        //     is false, then:
        // 13a. Let settingConfigFalse be true.
        // 14. Else let settingConfigFalse be false.
        let setting_config_false =
            PropertyDescriptor::has_configurable(desc) && !PropertyDescriptor::configurable(desc);
        // 15. If targetDesc is undefined, then
        if !Maybe::<bool>::from_just(&raw const target_found) {
            // 15a. If extensibleTarget is false, throw a TypeError exception.
            if !extensible_target {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                            Isolate::factory(isolate),
                            MessageTemplate::ProxyDefinePropertyNonExtensible,
                            property_name,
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
            // 15b. If settingConfigFalse is true, throw a TypeError exception.
            if setting_config_false {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                            Isolate::factory(isolate),
                            MessageTemplate::ProxyDefinePropertyNonConfigurable,
                            property_name,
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
        } else {
            // 16. Else targetDesc is not undefined,
            // 16a. If IsCompatiblePropertyDescriptor(extensibleTarget, Desc,
            //      targetDesc) is false, throw a type_error exception.
            let valid = JSReceiver::is_compatible_property_descriptor(
                isolate,
                extensible_target,
                desc,
                &raw mut target_desc,
                property_name,
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            );
            maybe_return!(valid, nothing_bool());
            if !Maybe::<bool>::from_just(&raw const valid) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                            Isolate::factory(isolate),
                            MessageTemplate::ProxyDefinePropertyIncompatible,
                            property_name,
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
            // 16b. If settingConfigFalse is true and targetDesc.[[Configurable]] is
            //      true, throw a type_error exception.
            if setting_config_false && PropertyDescriptor::configurable(&raw const target_desc) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                            Isolate::factory(isolate),
                            MessageTemplate::ProxyDefinePropertyNonConfigurable,
                            property_name,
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
            // 16c. If IsDataDescriptor(targetDesc) is true,
            // targetDesc.[[Configurable]] is
            //       false, and targetDesc.[[Writable]] is true, then
            if PropertyDescriptor::is_data_descriptor(&raw mut target_desc)
                && !PropertyDescriptor::configurable(&raw const target_desc)
                && PropertyDescriptor::writable(&raw const target_desc)
            {
                // 16c i. If Desc has a [[Writable]] field and Desc.[[Writable]] is false,
                // throw a type_error exception.
                if PropertyDescriptor::has_writable(desc) && !PropertyDescriptor::writable(desc) {
                    Isolate::throw(
                        isolate,
                        TaggedObject::from_tagged_impl(
                            factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                                Isolate::factory(isolate),
                                MessageTemplate::ProxyDefinePropertyNonConfigurableWritable,
                                property_name,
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
        // 17. Return true.
        just_move::<bool>(true)
    }

    pub unsafe fn set_private_symbol(
        isolate: *mut Isolate,
        proxy: DirectHandle<Self>,
        private_name: DirectHandle<Symbol>,
        desc: *mut PropertyDescriptor,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        // Despite the generic name, this can only add private data properties.
        if !PropertyDescriptor::is_data_descriptor(desc) || PropertyDescriptor::to_attributes(desc) != DONT_ENUM {
            if matches!(get_should_throw(isolate, should_throw), ShouldThrow::DontThrow) {
                return just_move::<bool>(false);
            } else {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::ProxyPrivate)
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
        let value = DirectHandle::<Object>::from_handle(if PropertyDescriptor::has_value(desc) {
            Handle::<Object>::from_handle::<UnionHeapNumberBigInt>(PropertyDescriptor::value(desc))
        } else {
            cast::<Handle<Undefined>, Handle<Object>, Object, Undefined>(
                FactoryBase::<factory::Factory>::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                ),
            )
        });
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_proxy(proxy),
                DirectHandle::<Name>::from_direct_handle_symbol(private_name),
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_proxy(proxy),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        if LookupIterator::is_found(it) {
            // We are not tracking constness for private symbols added to JSProxy
            // objects.
            LookupIterator::write_data_value(it, value, false);
            return just_move::<bool>(true);
        }
        let details =
            PropertyDetails::with_kind_and_constness(PropertyKind::Data, DONT_ENUM, PropertyConstness::Mutable, 0);
        let dict = DirectHandle::<NameDictionary>::with_object(
            JSReceiver::property_dictionary(proxy.arrow().arrow().arrow() as *const JSReceiver),
            isolate,
        );
        let mut result = DirectHandle::<NameDictionary>::new();
        assign_return_on_exception_3!(
            &raw mut result,
            BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add::<
                BaseShape<DirectHandle<Name>>,
                BaseDictionaryShape<DirectHandle<Name>>,
                NameDictionaryShape,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionary::ENTRY_DETAILS_INDEX },
            >(
                isolate,
                dict,
                DirectHandle::<Name>::from_direct_handle_symbol(private_name),
                value,
                details,
                std::ptr::null_mut::<InternalIndex>()
            )
        );
        if !dict.is_identical_to_direct_handle::<NameDictionary>(result) {
            JSReceiver::set_properties(
                proxy.arrow().arrow().arrow() as *mut JSReceiver,
                <TaggedUnion<UnionFixedArrayBaseSwissNameDictionary>>::from_tagged::<NameDictionary>(result.deref()),
            );
        }
        just_move::<bool>(true)
    }

    /// ES6 9.5.5
    /// ES6 9.5.5
    /// static
    pub unsafe fn get_own_property_descriptor(
        isolate: *mut Isolate,
        proxy: DirectHandle<Self>,
        name: DirectHandle<Name>,
        desc: *mut PropertyDescriptor,
    ) -> Maybe<bool> {
        stack_check!(isolate, nothing_bool());
        let trap_name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<factory::Factory>::get_own_property_descriptor_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
            ),
        );
        // 1. (Assert)
        // 2. Let handler be the value of the [[ProxyHandler]] internal slot of O.
        let handler = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Self::handler(proxy.arrow().arrow().arrow()).base.base),
            isolate,
        );
        // 3. If handler is null, throw a TypeError exception.
        // 4. Assert: Type(handler) is Object.
        if Self::is_revoked(proxy.arrow().arrow().arrow()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                        Isolate::factory(isolate),
                        MessageTemplate::ProxyRevoked,
                        trap_name,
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
        // 5. Let target be the value of the [[ProxyTarget]] internal slot of O.
        let target = DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(Self::target(
                proxy.arrow().arrow().arrow(),
            )),
            isolate,
        );
        // 6. Let trap be ? GetMethod(handler, "getOwnPropertyDescriptor").
        let mut trap = DirectHandle::<Object>::new();
        assign_return_on_exception_3!(
            &raw mut trap,
            Object::get_method(
                isolate,
                cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(handler),
                DirectHandle::<Name>::from_direct_handle(trap_name)
            )
        );
        // 7. If trap is undefined, then
        if is_undefined_object(trap.deref_object()) {
            // 7a. Return target.[[GetOwnProperty]](P).
            return JSReceiver::get_own_property_descriptor_isolate(
                isolate,
                target,
                DirectHandle::<Object>::from_direct_handle_name(name),
                desc,
            );
        }
        // 8. Let trapResultObj be ? Call(trap, handler, «target, P»).
        let mut trap_result_obj = Handle::<UnionHeapNumberBigInt>::new();
        let mut args: [DirectHandle<Object>; 2] = [
            DirectHandle::<Object>::from_direct_handle_js_receiver(target),
            DirectHandle::<Object>::from_direct_handle_name(name),
        ];
        if !cast::<MaybeHandle<Object>, MaybeHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(
            Execution::call(
                isolate,
                trap,
                handler,
                vector_of_array_ref::<DirectHandle<Object>, 2>(&raw mut args).to_object_direct_handle_vector(),
            ),
        )
        .to(&raw mut trap_result_obj)
        {
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        // 9. If Type(trapResultObj) is neither Object nor Undefined, throw a
        //    type_error exception.
        if !is_js_receiver(trap_result_obj.deref_3().base) && !is_undefined_object(trap_result_obj.deref_3().base) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                        Isolate::factory(isolate),
                        MessageTemplate::ProxyGetOwnPropertyDescriptorInvalid,
                        name,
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
        // 10. Let targetDesc be ? target.[[GetOwnProperty]](P).
        let mut target_desc = PropertyDescriptor::new();
        let found = JSReceiver::get_own_property_descriptor_isolate(
            isolate,
            target,
            DirectHandle::<Object>::from_direct_handle_name(name),
            &raw mut target_desc,
        );
        maybe_return!(found, nothing_bool());
        // 11. If trapResultObj is undefined, then
        if is_undefined_object(trap_result_obj.deref_3().base) {
            // 11a. If targetDesc is undefined, return undefined.
            if !Maybe::<bool>::from_just(&raw const found) {
                return just_move::<bool>(false);
            }
            // 11b. If targetDesc.[[Configurable]] is false, throw a TypeError
            //      exception.
            if !PropertyDescriptor::configurable(&raw const target_desc) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                            Isolate::factory(isolate),
                            MessageTemplate::ProxyGetOwnPropertyDescriptorUndefined,
                            name,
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
            // 11c. Let extensibleTarget be ? IsExtensible(target).
            let extensible_target = JSReceiver::is_extensible(isolate, target);
            maybe_return!(extensible_target, nothing_bool());
            // 11d. (Assert)
            // 11e. If extensibleTarget is false, throw a TypeError exception.
            if !Maybe::<bool>::from_just(&raw const extensible_target) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                            Isolate::factory(isolate),
                            MessageTemplate::ProxyGetOwnPropertyDescriptorNonExtensible,
                            name,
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
            // 11f. Return undefined.
            return just_move::<bool>(false);
        }
        // 12. Let extensibleTarget be ? IsExtensible(target).
        let extensible_target = JSReceiver::is_extensible(isolate, target);
        maybe_return!(extensible_target, nothing_bool());
        // 13. Let resultDesc be ? ToPropertyDescriptor(trapResultObj).
        if !PropertyDescriptor::to_property_descriptor(isolate, trap_result_obj, desc) {
            return nothing_bool();
        }
        // 14. Call CompletePropertyDescriptor(resultDesc).
        PropertyDescriptor::complete_property_descriptor(isolate, desc);
        // 15. Let valid be IsCompatiblePropertyDescriptor (extensibleTarget,
        //     resultDesc, targetDesc).
        let valid = JSReceiver::is_compatible_property_descriptor(
            isolate,
            Maybe::<bool>::from_just(&raw const extensible_target),
            desc,
            &raw mut target_desc,
            name,
            just_move::<ShouldThrow>(ShouldThrow::DontThrow),
        );
        maybe_return!(valid, nothing_bool());
        // 16. If valid is false, throw a TypeError exception.
        if !Maybe::<bool>::from_just(&raw const valid) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                        Isolate::factory(isolate),
                        MessageTemplate::ProxyGetOwnPropertyDescriptorIncompatible,
                        name,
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
        // 17. If resultDesc.[[Configurable]] is false, then
        if !PropertyDescriptor::configurable(desc) {
            // 17a. If targetDesc is undefined or targetDesc.[[Configurable]] is true:
            if PropertyDescriptor::is_empty(&raw const target_desc)
                || PropertyDescriptor::configurable(&raw const target_desc)
            {
                // 17a i. Throw a type_error exception.
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                            Isolate::factory(isolate),
                            MessageTemplate::ProxyGetOwnPropertyDescriptorNonConfigurable,
                            name,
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
            // 17b. If resultDesc has a [[Writable]] field and resultDesc.[[Writable]]
            // is false, then
            if PropertyDescriptor::has_writable(desc) && !PropertyDescriptor::writable(desc) {
                // 17b i. If targetDesc.[[Writable]] is true, throw a type_error exception.
                if PropertyDescriptor::writable(&raw const target_desc) {
                    Isolate::throw(
                        isolate,
                        TaggedObject::from_tagged_impl(
                            factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                                Isolate::factory(isolate),
                                MessageTemplate::ProxyGetOwnPropertyDescriptorNonConfigurableWritable,
                                name,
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
        // 18. Return resultDesc.
        just_move::<bool>(true)
    }

    /// ES6 9.5.4 (when passed kDontThrow)
    pub unsafe fn prevent_extensions(proxy: DirectHandle<Self>, should_throw: ShouldThrow) -> Maybe<bool> {
        let isolate = Isolate::Current();
        stack_check!(isolate, nothing_bool());
        let factory = Isolate::factory(isolate);
        let trap_name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<factory::Factory>::prevent_extensions_string::<Isolate>(
                factory as *mut FactoryBase<factory::Factory>,
            ),
        );
        if Self::is_revoked(proxy.arrow().arrow().arrow()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                        factory,
                        MessageTemplate::ProxyRevoked,
                        trap_name,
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
        let target = DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(Self::target(
                proxy.arrow().arrow().arrow(),
            )),
            isolate,
        );
        let handler = DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(Self::handler(
                proxy.arrow().arrow().arrow(),
            )),
            isolate,
        );
        let mut trap = DirectHandle::<Object>::new();
        assign_return_on_exception_3!(
            &raw mut trap,
            Object::get_method(isolate, handler, DirectHandle::<Name>::from_direct_handle(trap_name))
        );
        if is_undefined_object(trap.deref_object()) {
            return JSReceiver::prevent_extensions(isolate, target, should_throw);
        }
        let mut trap_result = DirectHandle::<Object>::new();
        let mut args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_direct_handle_js_receiver(target)];
        assign_return_on_exception_2!(
            &raw mut trap_result,
            Execution::call(
                isolate,
                trap,
                DirectHandle::<Object>::from_direct_handle_js_receiver(handler),
                vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut args).to_object_direct_handle_vector()
            )
        );
        if !Object::boolean_value::<Isolate>(trap_result.deref_object(), isolate) {
            if matches!(should_throw, ShouldThrow::DontThrow) {
                return just_move::<bool>(false);
            } else {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                            Isolate::factory(isolate),
                            MessageTemplate::ProxyTrapReturnedFalsish,
                            trap_name,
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
        // Enforce the invariant.
        let target_result = JSReceiver::is_extensible(isolate, target);
        maybe_return!(target_result, nothing_bool());
        if Maybe::<bool>::from_just(&raw const target_result) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error(factory, MessageTemplate::ProxyPreventExtensionsExtensible)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return nothing_bool();
        }
        just_move::<bool>(true)
    }

    /// ES6 9.5.3
    pub unsafe fn is_extensible(proxy: DirectHandle<Self>) -> Maybe<bool> {
        let isolate = Isolate::Current();
        stack_check!(isolate, nothing_bool());
        let factory = Isolate::factory(isolate);
        let trap_name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<factory::Factory>::is_extensible_string::<Isolate>(
                factory as *mut FactoryBase<factory::Factory>,
            ),
        );
        if Self::is_revoked(proxy.arrow().arrow().arrow()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                        factory,
                        MessageTemplate::ProxyRevoked,
                        trap_name,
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
        let target = DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(Self::target(
                proxy.arrow().arrow().arrow(),
            )),
            isolate,
        );
        let handler = DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(Self::handler(
                proxy.arrow().arrow().arrow(),
            )),
            isolate,
        );
        let mut trap = DirectHandle::<Object>::new();
        assign_return_on_exception_3!(
            &raw mut trap,
            Object::get_method(isolate, handler, DirectHandle::<Name>::from_direct_handle(trap_name))
        );
        if is_undefined_object(trap.deref_object()) {
            return JSReceiver::is_extensible(isolate, target);
        }
        let mut trap_result = DirectHandle::<Object>::new();
        let mut args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_direct_handle_js_receiver(target)];
        assign_return_on_exception_2!(
            &raw mut trap_result,
            Execution::call(
                isolate,
                trap,
                DirectHandle::<Object>::from_direct_handle_js_receiver(handler),
                vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut args).to_object_direct_handle_vector()
            )
        );
        // Enforce the invariant.
        let target_result = JSReceiver::is_extensible(isolate, target);
        maybe_return!(target_result, nothing_bool());
        if Maybe::<bool>::from_just(&raw const target_result)
            != Object::boolean_value::<Isolate>(trap_result.deref_object(), isolate)
        {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args_boolean(
                        factory,
                        MessageTemplate::ProxyIsExtensibleInconsistent,
                        FactoryBase::<factory::Factory>::to_boolean(
                            factory as *mut FactoryBase<factory::Factory>,
                            Maybe::<bool>::from_just(&raw const target_result),
                        ),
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
        target_result
    }
}

impl DescriptorArray {
    /// If `replace_source` is true, the caller guarantees that `desc` will be
    /// replaced by the returned DescriptorArray, allowing `desc`'s lookup table
    /// to be reused and removed from `desc`.
    pub unsafe fn copy_up_to(
        isolate: *mut Isolate,
        desc: DirectHandle<Self>,
        enumeration_index: i32,
        slack: i32,
        replace_source: bool,
    ) -> DirectHandle<Self> {
        Self::copy_up_to_add_attributes(isolate, desc, enumeration_index, NONE, slack, replace_source)
    }

    pub unsafe fn copy_up_to_add_attributes(
        isolate: *mut Isolate,
        source_handle: DirectHandle<Self>,
        enumeration_index: i32,
        attributes: PropertyAttributes,
        slack: i32,
        replace_source: bool,
    ) -> DirectHandle<Self> {
        if enumeration_index.wrapping_add(slack) == 0 {
            return DirectHandle::from_handle(FactoryBase::<factory::Factory>::empty_descriptor_array::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            ));
        }
        let size = enumeration_index;
        let copy_handle = DirectHandle::<Self>::from_handle(Self::allocate::<Isolate, factory::Factory>(
            isolate,
            size,
            slack,
            AllocationType::Young,
        ));
        let source = source_handle.deref();
        let copy = copy_handle.deref();
        if attributes != NONE {
            let mut range = InternalIndexRange::new(size as usize);
            let mut begin = InternalIndexRange::begin(&raw mut range);
            let end = InternalIndexRange::end(&raw mut range);
            while begin.ne(end) {
                let i = InternalIndex::deref(&raw mut begin);
                let value_or_field_type = Self::get_value(source.arrow(), i);
                let key = Self::get_key(source.arrow(), i);
                let mut details = Self::get_details(source.arrow(), i);
                // Bulk attribute changes never affect private properties.
                if !Name::is_any_private(key.arrow()) {
                    let mut mask = DONT_DELETE as i32 | DONT_ENUM as i32;
                    // READ_ONLY is an invalid attribute for JS setters/getters.
                    let mut heap_object = TaggedHeapObject::new();
                    if !matches!(details.kind(), PropertyKind::Accessor)
                        || !(value_or_field_type.base.get_heap_object_if_strong::<{
                            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK
                        }>(&raw mut heap_object)
                            && is_accessor_pair_heap_object(heap_object))
                    {
                        mask |= READ_ONLY as i32;
                    }
                    details = details.copy_add_attributes(attributes & mask as PropertyAttributes);
                }
                Self::set_name(copy.arrow(), i, key, value_or_field_type, details);
                InternalIndex::inc(&raw mut begin);
            }
        } else {
            let mut range = InternalIndexRange::new(size as usize);
            let mut begin = InternalIndexRange::begin(&raw mut range);
            let end = InternalIndexRange::end(&raw mut range);
            while begin.ne(end) {
                let i = InternalIndex::deref(&raw mut begin);
                Self::copy_from(copy.arrow(), i, source);
                InternalIndex::inc(&raw mut begin);
            }
        }
        if Self::number_of_descriptors(source.arrow()) as i32 != enumeration_index {
            Self::sort(copy.arrow());
        }
        copy_handle
    }

    pub unsafe fn is_equal_up_to(this: *mut Self, desc: Tagged<Self>, nof_descriptors: i32) -> bool {
        let mut range = InternalIndexRange::new(nof_descriptors as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            if Self::get_key(this, i).base.base.ne(Self::get_key(desc.arrow(), i).base.base)
                || Self::get_value(this, i).base.ne(Self::get_value(desc.arrow(), i).base)
            {
                return false;
            }
            let details = Self::get_details(this, i);
            let other_details = Self::get_details(desc.arrow(), i);
            if details.kind() != other_details.kind()
                || details.location() != other_details.location()
                || !details.representation().equals(other_details.representation())
            {
                return false;
            }
            InternalIndex::inc(&raw mut begin);
        }
        true
    }
}

impl PrototypeUsers {
    pub unsafe fn add(
        isolate: *mut Isolate,
        mut array: Handle<WeakArrayList>,
        value: DirectHandle<Map>,
        assigned_index: *mut i32,
    ) -> Handle<WeakArrayList> {
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow()));
        if length == 0 {
            // Uninitialized WeakArrayList; need to initialize empty_slot_index.
            array = WeakArrayList::ensure_space(isolate, array, (Self::FIRST_INDEX + 1) as u32, AllocationType::Young);
            Self::set_empty_slot_index(array.deref(), Self::NO_EMPTY_SLOTS_MARKER);
            WeakArrayList::set_maybe_object(
                array.arrow().arrow(),
                Self::FIRST_INDEX as u32,
                TaggedMaybeObject::from_tagged_weak::<Map>(make_weak::<Map>(value.deref())),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            WeakArrayList::set_length(array.arrow().arrow(), (Self::FIRST_INDEX + 1) as u32);
            if !assigned_index.is_null() {
                *assigned_index = Self::FIRST_INDEX;
            }
            return array;
        }
        // If the array has unfilled space at the end, use it.
        if !WeakArrayList::is_full(array.arrow().arrow()) {
            WeakArrayList::set_maybe_object(
                array.arrow().arrow(),
                length,
                TaggedMaybeObject::from_tagged_weak::<Map>(make_weak::<Map>(value.deref())),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            WeakArrayList::set_length(array.arrow().arrow(), length.wrapping_add(1));
            if !assigned_index.is_null() {
                *assigned_index = length as i32;
            }
            return array;
        }
        // If there are empty slots, use one of them.
        let mut empty_slot = Smi::to_int(TaggedObject::from_tagged_impl(Self::empty_slot_index(array.deref()).base));
        if empty_slot == Self::NO_EMPTY_SLOTS_MARKER {
            // GCs might have cleared some references, rescan the array for empty slots.
            Self::scan_for_empty_slots(array.deref());
            empty_slot = Smi::to_int(TaggedObject::from_tagged_impl(Self::empty_slot_index(array.deref()).base));
        }
        if empty_slot != Self::NO_EMPTY_SLOTS_MARKER {
            check_lt_2!(
                empty_slot as u32,
                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow())),
                c"static_cast<uint32_t>(empty_slot) < array->length().value()"
            );
            let next_empty_slot = WeakArrayList::get(array.arrow().arrow(), empty_slot as u32).base.to_smi().value();
            WeakArrayList::set_maybe_object(
                array.arrow().arrow(),
                empty_slot as u32,
                TaggedMaybeObject::from_tagged_weak::<Map>(make_weak::<Map>(value.deref())),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            if !assigned_index.is_null() {
                *assigned_index = empty_slot;
            }
            Self::set_empty_slot_index(array.deref(), next_empty_slot);
            return array;
        }
        // Array full and no empty slots. Grow the array.
        array = WeakArrayList::ensure_space(isolate, array, length.wrapping_add(1), AllocationType::Young);
        WeakArrayList::set_maybe_object(
            array.arrow().arrow(),
            length,
            TaggedMaybeObject::from_tagged_weak::<Map>(make_weak::<Map>(value.deref())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WeakArrayList::set_length(array.arrow().arrow(), length.wrapping_add(1));
        if !assigned_index.is_null() {
            *assigned_index = length as i32;
        }
        array
    }

    pub unsafe fn scan_for_empty_slots(array: Tagged<WeakArrayList>) {
        let array_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow()));
        for i in Self::FIRST_INDEX as u32..array_len {
            if WeakArrayList::get(array.arrow(), i).base.is_cleared() {
                Self::mark_slot_empty(array, i as i32);
            }
        }
    }

    pub unsafe fn compact(
        array: DirectHandle<WeakArrayList>,
        heap: *mut Heap,
        callback: Option<unsafe fn(usize, i32, i32)>,
        allocation: AllocationType,
    ) -> Tagged<WeakArrayList> {
        let array_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow().arrow()));
        if array_len == 0 {
            return array.deref();
        }
        let new_length = (Self::FIRST_INDEX as u32)
            .wrapping_add(WeakArrayList::count_live_weak_references(array.arrow().arrow().arrow()));
        if new_length == array_len {
            return array.deref();
        }
        let new_array = DirectHandle::<WeakArrayList>::from_handle(WeakArrayList::ensure_space(
            Heap::isolate(heap),
            Handle::<WeakArrayList>::from_handle::<ReadOnly<WeakArrayList>>(handle::<
                TaggedWeakArrayListReadOnly,
                ReadOnly<WeakArrayList>,
            >(
                roots::ReadOnlyRoots::from_heap(heap).empty_weak_array_list(),
                Heap::isolate(heap),
            )),
            new_length,
            allocation,
        ));
        // Allocation might have caused GC and turned some of the elements into
        // cleared weak heap objects. Count the number of live objects again.
        let mut copy_to = Self::FIRST_INDEX as u32;
        for i in Self::FIRST_INDEX as u32..array_len {
            let element = WeakArrayList::get(array.arrow().arrow().arrow(), i);
            let mut value = TaggedHeapObject::new();
            if element.base.get_heap_object_if_weak(&raw mut value) {
                rt::known(callback)(rt::same_bytes(value), i as i32, copy_to as i32);
                WeakArrayList::set_maybe_object(
                    new_array.arrow().arrow().arrow(),
                    copy_to,
                    element,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                copy_to = copy_to.wrapping_add(1);
            }
        }
        WeakArrayList::set_length(new_array.arrow().arrow().arrow(), copy_to);
        Self::set_empty_slot_index(new_array.deref(), Self::NO_EMPTY_SLOTS_MARKER);
        new_array.deref()
    }
}

impl DescriptorArray {
    /// Allocates a DescriptorArray, but returns the singleton
    /// empty descriptor array object if number_of_descriptors is 0.
    pub unsafe fn allocate<IsolateT: Copy, T: Copy>(
        isolate: *mut IsolateT,
        nof_descriptors: i32,
        slack: i32,
        allocation: AllocationType,
    ) -> Handle<Self>
    where
        IsolateT: RootsTable + Factory<T>,
        FactoryBase<T>: factory_base::Isolate<IsolateT> + AllocateRawWithImmortalMap + ReadOnlyRoots,
        Tagged<Self>: Handle_2<IsolateT, Self>,
    {
        // V8_ENABLE_DESCRIPTOR_ARRAY_LOOKUP_TABLE
        if nof_descriptors.wrapping_add(slack) == 0 {
            FactoryBase::<T>::empty_descriptor_array::<IsolateT>(
                <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>
            )
        } else {
            FactoryBase::<T>::new_descriptor_array::<IsolateT>(
                <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                nof_descriptors,
                slack,
                allocation,
            )
        }
    }

    pub unsafe fn initialize(
        this: *mut Self,
        empty_enum_cache: Tagged<EnumCache>,
        undefined_value: TaggedHeapObject,
        nof_descriptors: i32,
        slack: i32,
    ) {
        Self::set_number_of_all_descriptors(this, nof_descriptors.wrapping_add(slack) as i16, RELEASE_STORE);
        Self::set_number_of_descriptors(this, nof_descriptors as i16);
        Self::set_enum_cache(this, empty_enum_cache, WriteBarrierMode::SKIP_WRITE_BARRIER);
        Self::set_flags(
            this,
            DescriptorArrayFlags::new().with_fast_iterable(FastIterableState::Unknown),
            RELAXED_STORE,
        );
        memset_tagged_slot_base::<CompressedObjectSlot>(
            Self::get_descriptor_slot(this, 0).base,
            TaggedMaybeObject::from_tagged_heap_object(undefined_value),
            (Self::number_of_all_descriptors(this) as i32 * Self::ENTRY_SIZE) as usize,
        );
    }

    pub unsafe fn clear_enum_cache(this: *mut Self) {
        Self::set_enum_cache(
            this,
            <Tagged<EnumCache>>::from_tagged_read_only(get_read_only_roots().empty_enum_cache()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    pub unsafe fn replace(this: *mut Self, index: InternalIndex, descriptor: *mut Descriptor) {
        Descriptor::set_sorted_key_index(descriptor, Self::get_sorted_key_index(this, index.as_int()));
        Self::set(this, index, descriptor);
        // Resetting the fast iterable state is bottlenecked in set_key().
    }

    pub unsafe fn initialize_or_change_enum_cache(
        descriptors: DirectHandle<Self>,
        isolate: *mut Isolate,
        keys: DirectHandle<FixedArray>,
        indices: DirectHandle<FixedArray>,
        allocation_if_initialize: AllocationType,
    ) {
        let mut enum_cache = Self::enum_cache(descriptors.arrow().arrow().arrow());
        if enum_cache.base.base.eq(roots::ReadOnlyRoots::from_isolate(isolate).empty_enum_cache().base.base.base) {
            enum_cache =
                factory::Factory::new_enum_cache(Isolate::factory(isolate), keys, indices, allocation_if_initialize)
                    .deref();
            Self::set_enum_cache(
                descriptors.arrow().arrow().arrow(),
                enum_cache,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            EnumCache::set_keys(enum_cache.arrow(), keys.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            EnumCache::set_indices(enum_cache.arrow(), indices.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
    }

    pub unsafe fn sort_impl(this: *mut Self, len: i32) {
        // In-place heap sort.
        // Reset sorting since the descriptor array might contain invalid pointers.
        for i in 0..len {
            Self::set_sorted_key(this, i, i);
        }
        // Bottom-up max-heap construction.
        // Index of the last node with children.
        let mut max_parent_index = len / 2 - 1;
        let mut i = max_parent_index;
        while i >= 0 {
            let mut parent_index = i;
            let parent_hash = Name::hash(Self::get_sorted_key(this, i).arrow());
            while parent_index <= max_parent_index {
                let mut child_index: i32 = 2i32.wrapping_mul(parent_index).wrapping_add(1);
                let mut child_hash = Name::hash(Self::get_sorted_key(this, child_index).arrow());
                if child_index.wrapping_add(1) < len {
                    let right_child_hash = Name::hash(Self::get_sorted_key(this, child_index.wrapping_add(1)).arrow());
                    if right_child_hash > child_hash {
                        child_index = child_index.wrapping_add(1);
                        child_hash = right_child_hash;
                    }
                }
                if child_hash <= parent_hash {
                    break;
                }
                Self::swap_sorted_keys(this, parent_index, child_index);
                // Now element at child_index could be < its children.
                parent_index = child_index; // parent_hash remains correct.
            }
            i -= 1;
        }
        // Extract elements and create sorted array.
        let mut i = len.wrapping_sub(1);
        while i > 0 {
            // Put max element at the back of the array.
            Self::swap_sorted_keys(this, 0, i);
            // Shift down the new top element.
            let mut parent_index: i32 = 0;
            let parent_hash = Name::hash(Self::get_sorted_key(this, parent_index).arrow());
            max_parent_index = i / 2 - 1;
            while parent_index <= max_parent_index {
                let mut child_index = parent_index.wrapping_mul(2).wrapping_add(1);
                let mut child_hash = Name::hash(Self::get_sorted_key(this, child_index).arrow());
                if child_index.wrapping_add(1) < i {
                    let right_child_hash = Name::hash(Self::get_sorted_key(this, child_index.wrapping_add(1)).arrow());
                    if right_child_hash > child_hash {
                        child_index = child_index.wrapping_add(1);
                        child_hash = right_child_hash;
                    }
                }
                if child_hash <= parent_hash {
                    break;
                }
                Self::swap_sorted_keys(this, parent_index, child_index);
                parent_index = child_index;
            }
            i -= 1;
        }
    }

    pub unsafe fn check_name_collision_during_insertion(
        this: *mut Self,
        desc: *mut Descriptor,
        desc_hash: u32,
        insertion_index: i32,
    ) {
        if insertion_index <= 0 {
            return;
        }
        let mut i = insertion_index;
        while i > 0 {
            let current_key = Self::get_sorted_key(this, i - 1);
            if Name::hash(current_key.arrow()) != desc_hash {
                return;
            }
            check!(
                current_key.base.base.ne(Descriptor::get_key(desc).deref().base.base),
                c"current_key != *desc->GetKey()"
            );
            i -= 1;
        }
    }
}

impl AccessorPair {
    pub unsafe fn copy(isolate: *mut Isolate, pair: DirectHandle<Self>) -> DirectHandle<Self> {
        let copy = DirectHandle::<Self>::from_handle(FactoryBase::<factory::Factory>::new_accessor_pair(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
        ));
        let raw_src = pair.deref();
        let raw_copy = copy.deref();
        Self::set_getter(raw_copy.arrow(), Self::getter(raw_src.arrow()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Self::set_setter(raw_copy.arrow(), Self::setter(raw_src.arrow()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        copy
    }

    /// Note: Returns undefined if the component is not set.
    pub unsafe fn get_component(
        isolate: *mut Isolate,
        native_context: DirectHandle<NativeContext>,
        accessor_pair: DirectHandle<Self>,
        component: AccessorComponent,
    ) -> Handle<UnionHeapNumberBigInt> {
        let accessor =
            Handle::<Object>::with_object_object(Self::get(accessor_pair.arrow().arrow().arrow(), component), isolate);
        if is_function_template_info(accessor.deref_object()) {
            // TODO(v8:5962): pass the right name here: "get "/"set " + prop.
            let function = ApiNatives::instantiate_function_native_context(
                isolate,
                native_context,
                DirectHandle::<FunctionTemplateInfo>::from_handle(cast::<
                    Handle<Object>,
                    Handle<FunctionTemplateInfo>,
                    FunctionTemplateInfo,
                    Object,
                >(accessor)),
                MaybeDirectHandle::<Name>::new(),
            )
            .to_handle_checked();
            Self::set(
                accessor_pair.arrow().arrow().arrow(),
                component,
                TaggedObject::from_tagged_impl(function.deref().base.base),
                RELEASE_STORE,
            );
            return Handle::from_handle::<JSFunction>(function);
        }
        if is_null_object(accessor.deref_object()) {
            return Handle::from_handle::<Undefined>(FactoryBase::<factory::Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            ));
        }
        cast::<Handle<Object>, Handle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(accessor)
    }
}

impl Name {
    /// Return a string version of this name that is converted according to the
    /// rules described in ES6 section 9.2.11.
    pub unsafe fn to_function_name(isolate: *mut Isolate, name: DirectHandle<Self>) -> MaybeDirectHandle<String> {
        if is_string_heap_object(name.deref().base) {
            return MaybeDirectHandle::from_direct_handle(
                cast::<DirectHandle<Self>, DirectHandle<String>, String, Self>(name),
            );
        }
        // ES6 section 9.2.11 SetFunctionName, step 4.
        let description = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(
                Symbol::description(
                    cast::<DirectHandle<Self>, DirectHandle<Symbol>, Symbol, Self>(name).arrow().arrow().arrow(),
                )
                .base
                .base,
            ),
            isolate,
        );
        if is_undefined_object(description.deref_object()) {
            return MaybeDirectHandle::from_handle::<InternalizedString>(
                FactoryBase::<factory::Factory>::empty_string(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                ),
            );
        }
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        IncrementalStringBuilder::append_character(builder, b'[');
        IncrementalStringBuilder::append_string_string(
            builder,
            cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(description),
        );
        IncrementalStringBuilder::append_character(builder, b']');
        IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError)
    }

    pub unsafe fn to_function_name_with_prefix(
        isolate: *mut Isolate,
        name: DirectHandle<Self>,
        prefix: DirectHandle<String>,
    ) -> MaybeDirectHandle<String> {
        let mut name_string = DirectHandle::<String>::new();
        assign_return_on_exception_4!(&raw mut name_string, Self::to_function_name(isolate, name));
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        IncrementalStringBuilder::append_string_string(builder, prefix);
        IncrementalStringBuilder::append_character(builder, b' ');
        IncrementalStringBuilder::append_string_string(builder, name_string);
        IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError)
    }
}

impl Relocatable {
    pub unsafe fn post_garbage_collection_processing(isolate: *mut Isolate) {
        let mut current = Isolate::relocatable_top(isolate);
        while !current.is_null() {
            ((**(current as *const *const RelocatableVtable)).post_garbage_collection)(current);
            current = (*current).prev;
        }
    }

    /// Reserve space for statics needing saving and restoring.
    pub unsafe fn archive_space_per_thread() -> i32 { size_of::<*mut Self>() as i32 }

    /// Archive statics that are thread-local.
    pub unsafe fn archive_state(isolate: *mut Isolate, to: *mut i8) -> *mut i8 {
        *(to as *mut *mut Self) = Isolate::relocatable_top(isolate);
        Isolate::set_relocatable_top(isolate, std::ptr::null_mut::<Self>());
        to.offset(Self::archive_space_per_thread() as isize)
    }

    /// Restore statics that are thread-local.
    pub unsafe fn restore_state(isolate: *mut Isolate, from: *mut i8) -> *mut i8 {
        Isolate::set_relocatable_top(isolate, *(from as *mut *mut Self));
        from.offset(Self::archive_space_per_thread() as isize)
    }

    pub unsafe fn iterate(v: *mut RootVisitor, thread_storage: *mut i8) -> *mut i8 {
        let top = *(thread_storage as *mut *mut Self);
        Self::iterate_relocatable(v, top);
        thread_storage.offset(Self::archive_space_per_thread() as isize)
    }

    pub unsafe fn iterate_isolate(isolate: *mut Isolate, v: *mut RootVisitor) {
        Self::iterate_relocatable(v, Isolate::relocatable_top(isolate));
    }

    pub unsafe fn iterate_relocatable(v: *mut RootVisitor, top: *mut Self) {
        let mut current = top;
        while !current.is_null() {
            ((**(current as *const *const RelocatableVtable)).iterate_instance)(current, v);
            current = (*current).prev;
        }
    }
}

pub unsafe fn write_chunk_list_to_flat(
    chunk_list_head: Tagged<FixedArray>,
    last_chunk_length: u32,
    separator: Tagged<String>,
    sink: *mut u8,
    sink_length: u32,
) {
    let as_string = |string: usize| rt::bit_cast::<usize, Tagged<String>>(string);
    let mut chunk = rt::bit_cast::<_, usize>(chunk_list_head);
    let cage = chunk & CAGE;
    let sink_end = sink.wrapping_add(sink_length as usize);
    let glue = rt::bit_cast::<_, usize>(separator);
    let glue_length = word(glue, STRING_LENGTH) as usize;
    let is_simple = is_sequential_one_byte(glue) && glue_length <= SHORT;
    let mut glue_word = 0;
    if is_simple {
        for i in 0..glue_length {
            glue_word |= (*(glue.wrapping_add(CHARS - TAG + i) as *const u8) as u64) << (8 * i);
        }
    }

    let mut place = Place { element: 0, sink, needs_separator: false };
    // The element before the first one of this chunk.
    let mut last_of_chunk = 0;
    loop {
        let next = word(chunk, FIRST);
        let is_last = next == crate::static_roots::UndefinedValue;
        let capacity = word(chunk, LENGTH);
        let length = if is_last { last_chunk_length } else { capacity };
        check_5!(length > 0, c"length > 0");
        check_5!(length <= capacity, c"length <= chunk_len");
        let first = chunk.wrapping_add(FIRST + 4 - TAG);
        let end = first.wrapping_add((length as usize).wrapping_sub(1).wrapping_mul(4));
        place.element = first;
        loop {
            if is_simple {
                write_short_strings(&raw mut place, end, sink_end as usize, glue_word, glue_length);
            }
            if place.element == end {
                break;
            }
            // If the element is a positive Smi, it represents the number of separators to write. If it is a negative one, it represents the number of times the last string is repeated.
            let value = *(place.element as *const u32);
            let is_string = value & TAG as u32 != 0;
            let count = if is_string { 0 } else { value as i32 >> 1 };
            let separators = if count > 0 { count as usize } else { place.needs_separator as usize };
            if separators > 0 && glue_length > 0 {
                if glue_length == 1 && is_simple {
                    rt::mem::memset(place.sink.cast(), glue_word as i32, separators);
                    place.sink = place.sink.wrapping_add(separators);
                } else {
                    for _ in 0..separators {
                        String::write_to_flat::<u8>(separator, place.sink, 0, glue_length as u32);
                        place.sink = place.sink.wrapping_add(glue_length);
                    }
                }
            }
            place.needs_separator = is_string || count < 0;
            if is_string {
                let string = cage.wrapping_add(value as usize);
                let length = word(string, STRING_LENGTH);
                String::write_to_flat::<u8>(as_string(string), place.sink, 0, length);
                place.sink = place.sink.wrapping_add(length as usize);
            } else if count < 0 {
                // The last string again and again, with separators between them, and always all that is there. The numbers have 32 bits as in C++, so that wrong ones in the sandbox lead to no place outside of it.
                let last = cage.wrapping_add(if place.element == first {
                    last_of_chunk
                } else {
                    *(place.element.wrapping_sub(4) as *const u32)
                } as usize);
                let with_separator = word(last, STRING_LENGTH).wrapping_add(glue_length as u32);
                let copy_end = place
                    .sink
                    .wrapping_add(with_separator.wrapping_mul(count.wrapping_neg() as u32) as usize)
                    .wrapping_sub(glue_length);
                let mut there = with_separator;
                while (place.sink as usize) < (copy_end as usize).wrapping_sub(there as usize) {
                    rt::mem::memcpy(place.sink.cast(), place.sink.wrapping_sub(there as usize).cast(), there as usize);
                    place.sink = place.sink.wrapping_add(there as usize);
                    there = there.wrapping_mul(2);
                }
                let rest = (copy_end as usize).wrapping_sub(place.sink as usize) as u32 as usize;
                if rest > 0 {
                    rt::mem::memcpy(
                        place.sink.cast(),
                        place.sink.wrapping_sub(rest).wrapping_sub(glue_length).cast(),
                        rest,
                    );
                    place.sink = place.sink.wrapping_add(rest);
                }
            }
            dcheck!(place.sink as usize <= sink_end as usize, c"sink <= sink_end");
            place.element = place.element.wrapping_add(4);
        }
        if is_last {
            break;
        }
        last_of_chunk = *(end.wrapping_sub(4) as *const u32);
        chunk = cage.wrapping_add(next as usize);
    }
    // Verify we have written to the end of the sink.
    dcheck!(place.sink == sink_end, c"sink == sink_end");
}

pub unsafe fn write_chunk_list_to_flat_u16(
    chunk_list_head: Tagged<FixedArray>,
    last_chunk_length: u32,
    separator: Tagged<String>,
    mut sink: *mut u16,
    sink_length: u32,
) {
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    let separator_length = String::length(separator.arrow());
    let use_one_byte_separator_fast_path =
        separator_length == 1 && size_of::<u16>() == 1 && StringShape::new(separator).is_sequential_one_byte();
    let mut separator_one_char: u8 = 0;
    if use_one_byte_separator_fast_path {
        check!(StringShape::new(separator).is_sequential_one_byte(), c"StringShape(separator).IsSequentialOneByte()");
        let _cmp = cmp_eq_impl_13::<u32, i32>(String::length(separator.arrow()), 1);
        rt::check!(_cmp, v8_fatal, c"separator->length() == 1");
        separator_one_char = *SeqOneByteString::get_chars(
            cast::<Tagged<String>, Tagged<SeqOneByteString>, SeqOneByteString, String>(separator).arrow(),
            no_gc,
        )
        .add(0);
    }
    let mut num_separators: u32 = 0;
    let mut repeat_last: u32 = 0;
    let mut chunk = chunk_list_head;
    let mut last_element = TaggedObject::from_tagged_impl(Smi::zero().base);
    loop {
        let maybe_next_chunk =
            <TaggedArrayBase<FixedArray, Object>>::get(chunk.arrow() as *const TaggedArrayBase<FixedArray, Object>, 0);
        let is_last_chunk = is_undefined_object(maybe_next_chunk);
        let chunk_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            chunk.arrow() as *const FixedArrayBase
        ));
        let length: u32 = if is_last_chunk { last_chunk_length } else { chunk_len };
        check_gt_4!(length, 0, c"length > 0");
        check_le_3!(length, chunk_len, c"length <= chunk_len");
        for i in 1..length {
            let element = <TaggedArrayBase<FixedArray, Object>>::get(
                chunk.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            );
            let element_is_special = is_smi_object(element);
            // If element is a positive Smi, it represents the number of separators to
            // write. If it is a negative Smi, it represents the number of times the
            // last string is repeated.
            if element_is_special {
                let mut count: i32 = 0;
                check!(Object::to_int32_object(element, &raw mut count), c"Object::ToInt32(element, &count)");
                if count > 0 {
                    num_separators = count as u32;
                    //  Verify that Smis (number of separators) only occur when necessary:
                    //    1) at the beginning
                    //    2) at the end
                    //    3) when the number of separators > 1
                    //      - It is assumed that consecutive Strings will have one
                    //      separator,
                    //        so there is no need for a Smi.
                } else {
                    repeat_last = count.wrapping_neg() as u32;
                    // Repeat is only possible when the previous element is not special.
                }
            }
            // Write separator(s) if necessary.
            if num_separators > 0 && separator_length > 0 {
                // TODO(pwong): Consider doubling strategy employed by
                // runtime-strings.cc
                //              WriteRepeatToFlat().
                // Fast path for single character, single byte separators.
                if use_one_byte_separator_fast_path {
                    rt::memset(sink as *mut rt::c_void, separator_one_char as i32, num_separators as usize);
                    sink = sink.offset(num_separators as isize);
                } else {
                    for _ in 0..num_separators {
                        String::write_to_flat::<u16>(separator, sink, 0, separator_length);
                        sink = sink.offset(separator_length as isize);
                    }
                }
                num_separators = 0;
            }
            // Repeat the last written string |repeat_last| times (including
            // separators).
            if repeat_last > 0 {
                let string_length =
                    String::length(cast::<TaggedObject, Tagged<String>, String, Object>(last_element).arrow());
                // The implemented logic requires that string length is > 0. Empty
                // strings are handled by repeating the separator (positive smi in the
                // fixed array) already.
                let length_with_sep = string_length.wrapping_add(separator_length);
                // Only copy separators between elements, not at the start or beginning.
                let copy_end = sink
                    .offset(length_with_sep.wrapping_mul(repeat_last) as isize)
                    .offset((separator_length as isize).wrapping_neg());
                let mut copy_length = length_with_sep;
                while sink < copy_end.offset((copy_length as isize).wrapping_neg()) {
                    rt::memcpy(
                        sink as *mut rt::c_void,
                        sink.offset((copy_length as isize).wrapping_neg()) as *const rt::c_void,
                        copy_length as usize * size_of::<u16>(),
                    );
                    sink = sink.offset(copy_length as isize);
                    copy_length = copy_length.wrapping_mul(2);
                }
                let remaining = rt::ptr_diff(copy_end, sink) as u32;
                if remaining > 0 {
                    rt::memcpy(
                        sink as *mut rt::c_void,
                        sink.offset((remaining as isize).wrapping_neg())
                            .offset((separator_length as isize).wrapping_neg())
                            as *const rt::c_void,
                        remaining as usize * size_of::<u16>(),
                    );
                    sink = sink.offset(remaining as isize);
                }
                repeat_last = 0;
                num_separators = 1;
            }
            if !element_is_special {
                let string = cast::<TaggedObject, Tagged<String>, String, Object>(element);
                let string_length = String::length(string.arrow());
                // write_to_flat is not inlined even with PGO and ThinLTO, so we handle
                // the common sequential cases here to avoid the call overhead.
                let shape = StringShape::new(string);
                if shape.is_sequential_one_byte() {
                    copy_chars_u8_u16_2(
                        sink,
                        SeqOneByteString::get_chars(
                            cast::<Tagged<String>, Tagged<SeqOneByteString>, SeqOneByteString, String>(string).arrow(),
                            no_gc,
                        ),
                        string_length as usize,
                    );
                } else if shape.is_sequential_two_byte() {
                    copy_chars_u16_u16(
                        sink,
                        SeqTwoByteString::get_chars(
                            cast::<Tagged<String>, Tagged<SeqTwoByteString>, SeqTwoByteString, String>(string).arrow(),
                            no_gc,
                        ),
                        string_length as usize,
                    );
                } else {
                    String::write_to_flat::<u16>(string, sink, 0, string_length);
                }
                sink = sink.offset(string_length as isize);
                // Next string element, needs at least one separator preceding it.
                num_separators = 1;
            }
            last_element = element;
        }
        // Move on to the next chunk.
        if is_last_chunk {
            break;
        }
        chunk = cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(maybe_next_chunk);
    }
    // Verify we have written to the end of the sink.
}

impl JSArray {
    /// Support for Array.prototype.join().
    /// Writes a linked list of chunks of strings and separators to a single
    /// destination string. This helpers assumes the chynk encodes separators in
    /// two ways:
    ///   1) Explicitly with a smi, whos value represents the number of repeated
    ///      separators.
    ///   2) Implicitly between two consecutive strings a single separator.
    /// The 0-th element stores a link to the next chunk (FixedArray or undefined).
    ///
    /// In addition repeated strings are represented by a negative smi, indicating
    /// how many times the previously written string has to be repeated.
    ///
    /// Here are some input/output examples given the separator string is ',':
    ///
    ///   [undefined, 1, 'hello', 2, 'world', 1] => ',hello,,world,'
    ///   [undefined, 'hello', 'world']          => 'hello,world'
    ///   [undefined, 'hello', -2, 'world']      => 'hello,hello,hello,world'
    ///   [[undefined, 'a', 'b'], 'c', 'd']      => 'a,b,c,d'
    ///
    /// To avoid any allocations, this helper assumes the destination string is the
    /// exact length necessary to write the strings and separators from the fixed
    /// array.
    /// Since this is called via ExternalReferences, it uses raw Address values:
    /// - {raw_fixed_array} is a tagged FixedArray pointer.
    /// - {raw_separator} and {raw_dest} are tagged String pointers.
    /// - Returns a tagged String pointer.
    pub unsafe fn array_join_concat_to_sequential_string(
        isolate: *mut Isolate,
        raw_chunk_list_head: usize,
        raw_last_chunk_length: usize,
        raw_separator: usize,
        raw_dest: usize,
    ) -> usize {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        let chunk_list_head =
            cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(TaggedObject::with_o(raw_chunk_list_head));
        let separator = cast::<TaggedObject, Tagged<String>, String, Object>(TaggedObject::with_o(raw_separator));
        let dest = cast::<TaggedObject, Tagged<String>, String, Object>(TaggedObject::with_o(raw_dest));
        let last_chunk_length = raw_last_chunk_length as u32;
        if StringShape::new(dest).is_sequential_one_byte() {
            write_chunk_list_to_flat(
                chunk_list_head,
                last_chunk_length,
                separator,
                SeqOneByteString::get_chars(
                    cast::<Tagged<String>, Tagged<SeqOneByteString>, SeqOneByteString, String>(dest).arrow(),
                    no_gc,
                ),
                String::length(dest.arrow()),
            );
        } else {
            write_chunk_list_to_flat_u16(
                chunk_list_head,
                last_chunk_length,
                separator,
                SeqTwoByteString::get_chars(
                    cast::<Tagged<String>, Tagged<SeqTwoByteString>, SeqTwoByteString, String>(dest).arrow(),
                    no_gc,
                ),
                String::length(dest.arrow()),
            );
        }
        dest.base.base.ptr()
    }

    pub unsafe fn initialize(isolate: *mut Isolate, array: DirectHandle<Self>, capacity: u32, length: u32) {
        factory::Factory::new_js_array_storage_js_array(
            Isolate::factory(isolate),
            array,
            length,
            capacity,
            ArrayStorageAllocationMode::INITIALIZE_ARRAY_ELEMENTS_WITH_HOLE,
        );
    }

    pub unsafe fn set_length_isolate(isolate: *mut Isolate, array: DirectHandle<Self>, new_length: u32) -> Maybe<bool> {
        if Self::set_length_would_normalize(array.arrow().arrow().arrow(), new_length) {
            JSObject::normalize_elements(isolate, DirectHandle::<JSObject>::from_direct_handle_js_array(array));
        }
        let object = JSObject::get_elements_accessor(array.arrow().arrow().arrow() as *const JSObject);
        ((**(object as *const *const ElementsAccessorVtable)).set_length)(
            object,
            isolate,
            rt::same_bytes(array),
            new_length,
        )
    }
}

impl JSProxy {
    /// ES6 9.5.2
    /// ES6: 9.5.2 [[SetPrototypeOf]] (V)
    /// static
    pub unsafe fn set_prototype(
        isolate: *mut Isolate,
        proxy: DirectHandle<Self>,
        value: DirectHandleNullJSPrototype,
        from_javascript: bool,
        should_throw: ShouldThrow,
    ) -> Maybe<bool> {
        stack_check!(isolate, nothing_bool());
        let trap_name = DirectHandle::<Name>::from_handle_internalized_string(
            FactoryBase::<factory::Factory>::set_prototype_of_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
            ),
        );
        // 1. Assert: Either Type(V) is Object or Type(V) is Null.
        // 2. Let handler be the value of the [[ProxyHandler]] internal slot of O.
        let handler = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Self::handler(proxy.arrow().arrow().arrow()).base.base),
            isolate,
        );
        // 3. If handler is null, throw a TypeError exception.
        // 4. Assert: Type(handler) is Object.
        if Self::is_revoked(proxy.arrow().arrow().arrow()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                        Isolate::factory(isolate),
                        MessageTemplate::ProxyRevoked,
                        trap_name,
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
        // 5. Let target be the value of the [[ProxyTarget]] internal slot.
        let target = DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(Self::target(
                proxy.arrow().arrow().arrow(),
            )),
            isolate,
        );
        // 6. Let trap be ? GetMethod(handler, "getPrototypeOf").
        let mut trap = DirectHandle::<Object>::new();
        assign_return_on_exception_3!(
            &raw mut trap,
            Object::get_method(
                isolate,
                cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(handler),
                trap_name
            )
        );
        // 7. If trap is undefined, then return target.[[SetPrototypeOf]]().
        if is_undefined_object(trap.deref_object()) {
            return JSReceiver::set_prototype(
                isolate,
                target,
                DirectHandle::<Object>::from_direct_handle_js_prototype(value),
                from_javascript,
                should_throw,
            );
        }
        // 8. Let booleanTrapResult be ToBoolean(? Call(trap, handler, «target, V»)).
        let mut args: [DirectHandle<Object>; 2] = [
            DirectHandle::<Object>::from_direct_handle_js_receiver(target),
            DirectHandle::<Object>::from_direct_handle_js_prototype(value),
        ];
        let mut trap_result = DirectHandle::<Object>::new();
        assign_return_on_exception_2!(
            &raw mut trap_result,
            Execution::call(
                isolate,
                trap,
                handler,
                vector_of_array_ref::<DirectHandle<Object>, 2>(&raw mut args).to_object_direct_handle_vector()
            )
        );
        let bool_trap_result = Object::boolean_value::<Isolate>(trap_result.deref_object(), isolate);
        // 9. If booleanTrapResult is false, return false.
        if !bool_trap_result {
            if matches!(should_throw, ShouldThrow::DontThrow) {
                return just_move::<bool>(false);
            } else {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                            Isolate::factory(isolate),
                            MessageTemplate::ProxyTrapReturnedFalsish,
                            trap_name,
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
        // 10. Let extensibleTarget be ? IsExtensible(target).
        let is_extensible = JSReceiver::is_extensible(isolate, target);
        if is_extensible.is_nothing() {
            return nothing_bool();
        }
        // 11. If extensibleTarget is true, return true.
        if Maybe::<bool>::from_just(&raw const is_extensible) {
            if bool_trap_result {
                return just_move::<bool>(true);
            }
            if matches!(should_throw, ShouldThrow::DontThrow) {
                return just_move::<bool>(false);
            } else {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_type_error_with_args::<DirectHandle<Name>, Name>(
                            Isolate::factory(isolate),
                            MessageTemplate::ProxyTrapReturnedFalsish,
                            trap_name,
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
        // 12. Let targetProto be ? target.[[GetPrototypeOf]]().
        let mut target_proto = DirectHandle::<Object>::new();
        if !JSReceiver::get_prototype(isolate, target).to_object(&raw mut target_proto) {
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        // 13. If SameValue(V, targetProto) is false, throw a TypeError exception.
        if bool_trap_result
            && !Object::same_value(
                TaggedObject::from_tagged_impl(value.deref_2().base.base),
                target_proto.deref_object(),
            )
        {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_type_error(
                        Isolate::factory(isolate),
                        MessageTemplate::ProxySetPrototypeOfNonExtensible,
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
        // 14. Return true.
        just_move::<bool>(true)
    }
}

impl JSArray {
    /// If the JSArray has fast elements, and new_length would result in
    /// normalization, returns true.
    pub unsafe fn set_length_would_normalize(this: *mut Self, new_length: u32) -> bool {
        if !JSObject::has_fast_elements(this as *const JSObject) {
            return false;
        }
        let capacity = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            JSObject::elements(this as *const JSObject).arrow(),
        ));
        let mut new_capacity: u32 = 0;
        Self::set_length_would_normalize_heap(Isolate::heap(Isolate::Current()), new_length)
            && should_convert_to_slow_elements_js_object(
                <Tagged<JSObject>>::from_ptr(this as *const JSObject),
                capacity,
                new_length.wrapping_sub(1),
                &raw mut new_capacity,
            )
    }
}

impl AllocationSite {
    pub unsafe fn should_track_with_to(from: ElementsKind, to: ElementsKind) -> bool {
        if !true {
            return false;
        }
        is_more_general_elements_kind_transition(from, to)
    }
}

impl JSArray {
    pub unsafe fn would_change_read_only_length(array: DirectHandle<Self>, index: u32) -> bool {
        let mut length: u32 = 0;
        check!(
            Object::to_array_length(Self::length(array.arrow().arrow().arrow()).base, &raw mut length),
            c"Object::ToArrayLength(array->length(), &length)"
        );
        if length <= index {
            return Self::has_read_only_length(array);
        }
        false
    }
}

impl Symbol {
    pub unsafe fn private_symbol_to_name(this: *const Self) -> *const i8 {
        let roots = get_read_only_roots();
        if eq(&raw const (*this).base.base.base, roots.not_mapped_symbol().base.base.base) {
            // not used
            return c"not_mapped_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.uninitialized_symbol().base.base.base) {
            return c"uninitialized_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.megamorphic_symbol().base.base.base) {
            return c"megamorphic_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.elements_transition_symbol().base.base.base) {
            return c"elements_transition_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.mega_dom_symbol().base.base.base) {
            return c"mega_dom_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.array_buffer_wasm_memory_symbol().base.base.base) {
            return c"array_buffer_wasm_memory_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.call_site_info_symbol().base.base.base) {
            return c"call_site_info_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.class_fields_symbol().base.base.base) {
            return c"class_fields_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.class_positions_symbol().base.base.base) {
            return c"class_positions_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.detached_symbol().base.base.base) {
            return c"detached_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.error_end_pos_symbol().base.base.base) {
            return c"error_end_pos_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.error_message_symbol().base.base.base) {
            return c"error_message_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.error_script_symbol().base.base.base) {
            return c"error_script_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.error_stack_symbol().base.base.base) {
            return c"error_stack_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.error_start_pos_symbol().base.base.base) {
            return c"error_start_pos_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.frozen_symbol().base.base.base) {
            return c"frozen_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.interpreter_trampoline_symbol().base.base.base) {
            return c"interpreter_trampoline_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.native_context_index_symbol().base.base.base) {
            return c"native_context_index_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.nonextensible_symbol().base.base.base) {
            return c"nonextensible_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.promise_debug_message_symbol().base.base.base) {
            return c"promise_debug_message_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.promise_forwarding_handler_symbol().base.base.base) {
            return c"promise_forwarding_handler_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.promise_handled_by_symbol().base.base.base) {
            return c"promise_handled_by_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.promise_awaited_by_symbol().base.base.base) {
            return c"promise_awaited_by_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.regexp_result_regexp_input_symbol().base.base.base) {
            return c"regexp_result_regexp_input_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.regexp_result_regexp_last_index_symbol().base.base.base) {
            return c"regexp_result_regexp_last_index_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.sealed_symbol().base.base.base) {
            return c"sealed_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.template_literal_function_literal_id_symbol().base.base.base) {
            return c"template_literal_function_literal_id_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.template_literal_slot_id_symbol().base.base.base) {
            return c"template_literal_slot_id_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.wasm_cross_instance_call_symbol().base.base.base) {
            return c"wasm_cross_instance_call_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.wasm_exception_tag_symbol().base.base.base) {
            return c"wasm_exception_tag_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.wasm_exception_values_symbol().base.base.base) {
            return c"wasm_exception_values_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.wasm_uncatchable_symbol().base.base.base) {
            return c"wasm_uncatchable_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.wasm_debug_proxy_cache_symbol().base.base.base) {
            return c"wasm_debug_proxy_cache_symbol".as_ptr();
        }
        if eq(&raw const (*this).base.base.base, roots.wasm_debug_proxy_names_symbol().base.base.base) {
            return c"wasm_debug_proxy_names_symbol".as_ptr();
        }
        c"UNKNOWN".as_ptr()
    }
}

impl JSPromise {
    pub unsafe fn status(this: *const Self) -> PromiseState {
        let value = Self::flags(this).status();
        value
    }

    pub unsafe fn set_status(this: *mut Self, status: PromiseState) {
        Self::set_flags(this, Self::flags(this).with_status(status));
    }

    pub unsafe fn status_with_status(status: PromiseState) -> *const i8 {
        match status {
            PromiseState::Fulfilled => c"fulfilled".as_ptr(),
            PromiseState::Pending => c"pending".as_ptr(),
            PromiseState::Rejected => c"rejected".as_ptr(),
        }
    }

    pub unsafe fn fulfill(promise: DirectHandle<Self>, value: DirectHandle<Object>) -> Handle<Object> {
        let isolate = Isolate::Current();
        // 1. Assert: The value of promise.[[PromiseState]] is "pending".
        let _cmp = cmp_eq_impl_promise_state(PromiseState::Pending, Self::status(promise.arrow().arrow().arrow()));
        rt::check!(_cmp, v8_fatal, c"Promise::kPending == promise->status()");
        // 2. Let reactions be promise.[[PromiseFulfillReactions]].
        let reactions =
            DirectHandle::<Object>::with_object_object(Self::reactions(promise.arrow().arrow().arrow()), isolate);
        // 3. Set promise.[[PromiseResult]] to value.
        // 4. Set promise.[[PromiseFulfillReactions]] to undefined.
        // 5. Set promise.[[PromiseRejectReactions]] to undefined.
        Self::set_reactions_or_result(
            promise.arrow().arrow().arrow(),
            TaggedUnion::<UnionPromiseReaction, TaggedObject>::from_tagged_union_2::<UnionHeapNumberBigInt>(cast::<
                TaggedObject,
                TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                UnionHeapNumberBigInt,
                Object,
            >(
                value.deref_object(),
            )),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 6. Set promise.[[PromiseState]] to "fulfilled".
        Self::set_status(promise.arrow().arrow().arrow(), PromiseState::Fulfilled);
        // 7. Return TriggerPromiseReactions(reactions, value).
        Self::trigger_promise_reactions(isolate, reactions, value, PromiseReactionType::Fulfill)
    }
}

pub unsafe fn move_message_to_promise(isolate: *mut Isolate, promise: DirectHandle<JSPromise>) {
    if !Isolate::has_pending_message(isolate) {
        return;
    }
    if Debug::is_active(Isolate::debug(isolate)) {
        let message = DirectHandle::<Object>::with_object_object(Isolate::pending_message(isolate), isolate);
        let key = DirectHandle::<Symbol>::from_handle(FactoryBase::<factory::Factory>::promise_debug_message_symbol::<
            Isolate,
        >(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        ));
        Object::set_property_isolate(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_promise(promise),
            DirectHandle::<Name>::from_direct_handle_symbol(key),
            message,
            StoreOrigin::MaybeKeyed,
            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
        )
        .assert();
    }
    // The message object for a rejected promise was only stored for this purpose.
    // Clear it, otherwise we might leak memory.
    Isolate::clear_pending_message(isolate);
}

impl JSPromise {
    /// https://tc39.es/ecma262/#sec-rejectpromise
    pub unsafe fn reject(
        promise: DirectHandle<Self>,
        reason: DirectHandle<Object>,
        debug_event: bool,
    ) -> MaybeHandle<Object> {
        let isolate = Isolate::Current();
        move_message_to_promise(isolate, promise);
        if debug_event {
            Debug::on_promise_reject(
                Isolate::debug(isolate),
                DirectHandle::<Object>::from_direct_handle_js_promise(promise),
                reason,
            );
            if Isolate::check_termination_after_callback(isolate) {
                return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
            }
        }
        Isolate::run_all_promise_hooks(
            isolate,
            PromiseHookType::Resolve,
            promise,
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<factory::Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            )),
        );
        if Isolate::check_termination_after_callback(isolate) {
            return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
        }
        // 1. Assert: The value of promise.[[PromiseState]] is "pending".
        let _cmp = cmp_eq_impl_promise_state(PromiseState::Pending, Self::status(promise.arrow().arrow().arrow()));
        rt::check!(_cmp, v8_fatal, c"Promise::kPending == promise->status()");
        // 2. Let reactions be promise.[[PromiseRejectReactions]].
        let reactions =
            DirectHandle::<Object>::with_object_object(Self::reactions(promise.arrow().arrow().arrow()), isolate);
        // 3. Set promise.[[PromiseResult]] to reason.
        // 4. Set promise.[[PromiseFulfillReactions]] to undefined.
        // 5. Set promise.[[PromiseRejectReactions]] to undefined.
        Self::set_reactions_or_result(
            promise.arrow().arrow().arrow(),
            TaggedUnion::<UnionPromiseReaction, TaggedObject>::from_tagged_union_2::<UnionHeapNumberBigInt>(cast::<
                TaggedObject,
                TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                UnionHeapNumberBigInt,
                Object,
            >(
                reason.deref_object(),
            )),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 6. Set promise.[[PromiseState]] to "rejected".
        Self::set_status(promise.arrow().arrow().arrow(), PromiseState::Rejected);
        // 7. If promise.[[PromiseIsHandled]] is false, perform
        //    HostPromiseRejectionTracker(promise, "reject").
        if !Self::has_handler(promise.arrow().arrow().arrow()) {
            Isolate::report_promise_reject(isolate, promise, reason, PromiseRejectEvent::PromiseRejectWithNoHandler);
            if Isolate::check_termination_after_callback(isolate) {
                return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
            }
        }
        // 8. Return TriggerPromiseReactions(reactions, reason).
        MaybeHandle::from_handle::<Object>(Self::trigger_promise_reactions(
            isolate,
            reactions,
            reason,
            PromiseReactionType::Reject,
        ))
    }

    /// https://tc39.es/ecma262/#sec-promise-resolve-functions
    /// https://tc39.es/ecma262/#sec-promise-resolve-functions
    /// static
    pub unsafe fn resolve(promise: DirectHandle<Self>, resolution_obj: DirectHandle<Object>) -> MaybeHandle<Object> {
        let isolate = Isolate::Current();
        Isolate::run_promise_hook(
            isolate,
            PromiseHookType::Resolve,
            promise,
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<factory::Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            )),
        );
        if Isolate::check_termination_after_callback(isolate) {
            return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
        }
        // 7. If SameValue(resolution, promise) is true, then
        if promise.is_identical_to_direct_handle::<Object>(resolution_obj) {
            // a. Let selfResolutionError be a newly created TypeError object.
            let self_resolution_error =
                DirectHandle::<Object>::from_handle_js_object(factory::Factory::new_type_error_with_args_object(
                    Isolate::factory(isolate),
                    MessageTemplate::PromiseCyclic,
                    resolution_obj,
                ));
            // b. Return RejectPromise(promise, selfResolutionError).
            return Self::reject(promise, self_resolution_error, true);
        }
        // 8. If Type(resolution) is not Object, then
        let mut resolution_recv = DirectHandle::<JSReceiver>::new();
        if !try_cast_object_direct_handle::<JSReceiver, (), (), (), ()>(resolution_obj, &raw mut resolution_recv) {
            // a. Return FulfillPromise(promise, resolution).
            return MaybeHandle::from_handle::<Object>(Self::fulfill(promise, resolution_obj));
        }
        // 9. Let then be Get(resolution, "then").
        // Make sure a lookup of "then" on any JSPromise whose [[Prototype]] is the
        // initial %PromisePrototype% yields the initial method. In addition this
        // protector also guards the negative lookup of "then" on the intrinsic
        // %ObjectPrototype%, meaning that such lookups are guaranteed to yield
        // undefined without triggering any side-effects.
        let then: MaybeDirectHandle<Object> = if is_js_promise_heap_object(resolution_recv.deref().base)
            && Map::instance_type(
                HeapObject::map(
                    Map::prototype(
                        HeapObject::map(resolution_recv.arrow().arrow().arrow() as *const HeapObject).arrow(),
                    )
                    .base
                    .arrow(),
                )
                .arrow(),
            ) == instance_types::JS_PROMISE_PROTOTYPE_TYPE
            && Protectors::is_promise_then_lookup_chain_intact(isolate)
        {
            // We can skip the "then" lookup on {resolution} if its [[Prototype]]
            // is the (initial) Promise.prototype and the Promise#then protector
            // is intact, as that guards the lookup path for the "then" property
            // on JSPromise instances which have the (initial) %PromisePrototype%.
            let resolution_proto_context = JSReceiver::get_creation_context_with_isolate(
                cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(Map::prototype(
                    HeapObject::map(resolution_recv.arrow().arrow().arrow() as *const HeapObject).arrow(),
                ))
                .arrow(),
                isolate,
            )
            .to_handle_checked();
            MaybeDirectHandle::<Object>::from_direct_handle(DirectHandle::<Object>::with_object_object(
                TaggedObject::from_tagged_impl(
                    Context::promise_then(resolution_proto_context.arrow().arrow().arrow() as *const Context).base.base,
                ),
                isolate,
            ))
        } else {
            MaybeDirectHandle::<Object>::from_maybe_handle(JSReceiver::get_property(
                isolate,
                resolution_recv,
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<factory::Factory>::then_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                )),
            ))
        };
        // 10. If then is an abrupt completion, then
        let mut then_action = DirectHandle::<Object>::new();
        if !then.to_handle(&raw mut then_action) {
            // The "then" lookup can cause termination.
            if !Isolate::is_catchable_by_javascript(isolate, Isolate::exception(isolate)) {
                return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
            }
            // a. Return RejectPromise(promise, then.[[Value]]).
            let reason = DirectHandle::<Object>::with_object_object(Isolate::exception(isolate), isolate);
            Isolate::clear_exception(isolate);
            return Self::reject(promise, reason, false);
        }
        // 11. Let thenAction be then.[[Value]].
        // 12. If IsCallable(thenAction) is false, then
        if !is_callable(then_action.deref_object()) {
            // a. Return FulfillPromise(promise, resolution).
            return MaybeHandle::from_handle::<Object>(Self::fulfill(
                promise,
                DirectHandle::<Object>::from_direct_handle_js_receiver(resolution_recv),
            ));
        }
        // 13. Let job be NewPromiseResolveThenableJob(promise, resolution,
        //                                             thenAction).
        let mut then_context = DirectHandle::<NativeContext>::new();
        if !JSReceiver::get_context_for_microtask(cast::<
            DirectHandle<Object>,
            DirectHandle<JSReceiver>,
            JSReceiver,
            Object,
        >(then_action))
        .to_handle_direct_handle(&raw mut then_context)
        {
            then_context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
        }
        let task = factory::Factory::new_promise_resolve_thenable_job_task(
            Isolate::factory(isolate),
            promise,
            resolution_recv,
            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(then_action),
            DirectHandle::<Context>::from_direct_handle_native_context(then_context),
        );
        if Debug::is_active(Isolate::debug(isolate)) && is_js_promise_heap_object(resolution_recv.deref().base) {
            // Mark the dependency of the new {promise} on the {resolution}.
            Object::set_property_isolate(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(resolution_recv),
                DirectHandle::<Name>::from_handle_symbol(FactoryBase::<factory::Factory>::promise_handled_by_symbol::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                )),
                DirectHandle::<Object>::from_direct_handle_js_promise(promise),
                StoreOrigin::MaybeKeyed,
                nothing_should_throw(),
            )
            .check();
        }
        let microtask_queue = NativeContext::microtask_queue(then_context.arrow().arrow().arrow());
        if !microtask_queue.is_null() {
            MicrotaskQueue::enqueue_microtask(
                microtask_queue,
                <Tagged<Microtask>>::from_tagged::<PromiseResolveThenableJobTask>(task.deref()),
            );
        }
        // 15. Return undefined.
        MaybeHandle::from_handle::<Undefined>(FactoryBase::<factory::Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
        ))
    }

    /// https://tc39.es/ecma262/#sec-triggerpromisereactions
    pub unsafe fn trigger_promise_reactions(
        isolate: *mut Isolate,
        mut reactions: DirectHandle<Object>,
        argument: DirectHandle<Object>,
        type_: PromiseReactionType,
    ) -> Handle<Object> {
        check!(
            HeapObject::is_smi_object(reactions.deref_object()) || is_promise_reaction(reactions.deref_object()),
            c"IsSmi(*reactions) || IsPromiseReaction(*reactions)"
        );
        // We need to reverse the {reactions} here, since we record them
        // on the JSPromise in the reverse order.
        let mut current = cast::<TaggedObject, TaggedSmiUnionPromiseReaction, Union<Smi, PromiseReaction>, Object>(
            reactions.deref_object(),
        );
        let mut reversed = TaggedSmiUnionPromiseReaction::from_tagged_smi(Smi::zero());
        while !HeapObject::is_smi::<Union<Smi, PromiseReaction>>(current) {
            let next = PromiseReaction::next(
                cast::<
                    TaggedSmiUnionPromiseReaction,
                    Tagged<PromiseReaction>,
                    PromiseReaction,
                    Union<Smi, PromiseReaction>,
                >(current)
                .arrow(),
            );
            PromiseReaction::set_next(
                cast::<
                    TaggedSmiUnionPromiseReaction,
                    Tagged<PromiseReaction>,
                    PromiseReaction,
                    Union<Smi, PromiseReaction>,
                >(current)
                .arrow(),
                reversed,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            reversed = current;
            current = next;
        }
        reactions = DirectHandle::<Object>::from_direct_handle_smi_union_4(direct_handle_tagged::<
            TaggedSmiUnionPromiseReaction,
            Union<Smi, PromiseReaction>,
        >(reversed, isolate));
        // Morph the {reactions} into PromiseReactionJobTasks
        // and push them onto the microtask queue.
        while !HeapObject::is_smi_object(reactions.deref_object()) {
            let task = cast::<DirectHandle<Object>, DirectHandle<HeapObject>, HeapObject, Object>(reactions);
            let reaction =
                cast::<DirectHandle<HeapObject>, DirectHandle<PromiseReaction>, PromiseReaction, HeapObject>(task);
            reactions = DirectHandle::<Object>::from_direct_handle_smi_union_4(direct_handle_tagged::<
                TaggedSmiUnionPromiseReaction,
                Union<Smi, PromiseReaction>,
            >(
                PromiseReaction::next(reaction.arrow().arrow().arrow()),
                isolate,
            ));
            // According to HTML, we use the context of the appropriate handler as the
            // context of the microtask. See step 3 of HTML's enqueue_job:
            // https://html.spec.whatwg.org/C/#enqueuejob(queuename,-job,-arguments)
            let mut handler_context = DirectHandle::<NativeContext>::new();
            let primary_handler: DirectHandle<UnionJSGeneratorObjectUndefined>;
            let secondary_handler: DirectHandle<UnionJSGeneratorObjectUndefined>;
            if matches!(type_, PromiseReactionType::Fulfill) {
                primary_handler =
                    DirectHandle::<UnionJSGeneratorObjectUndefined>::from_direct_handle_js_bound_function_union(
                        direct_handle_tagged::<
                            TaggedUnion<UnionJSFunctionJSGeneratorObject>,
                            UnionJSFunctionJSGeneratorObject,
                        >(
                            PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow()), isolate
                        ),
                    );
                secondary_handler =
                    DirectHandle::<UnionJSGeneratorObjectUndefined>::from_direct_handle_js_bound_function_union(
                        direct_handle_tagged::<
                            TaggedUnion<UnionJSFunctionJSGeneratorObject>,
                            UnionJSFunctionJSGeneratorObject,
                        >(
                            PromiseReaction::reject_handler(reaction.arrow().arrow().arrow()), isolate
                        ),
                    );
            } else {
                primary_handler =
                    DirectHandle::<UnionJSGeneratorObjectUndefined>::from_direct_handle_js_bound_function_union(
                        direct_handle_tagged::<
                            TaggedUnion<UnionJSFunctionJSGeneratorObject>,
                            UnionJSFunctionJSGeneratorObject,
                        >(
                            PromiseReaction::reject_handler(reaction.arrow().arrow().arrow()), isolate
                        ),
                    );
                secondary_handler =
                    DirectHandle::<UnionJSGeneratorObjectUndefined>::from_direct_handle_js_bound_function_union(
                        direct_handle_tagged::<
                            TaggedUnion<UnionJSFunctionJSGeneratorObject>,
                            UnionJSFunctionJSGeneratorObject,
                        >(
                            PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow()), isolate
                        ),
                    );
            }
            let mut has_handler_context = false;
            if is_js_receiver_heap_object(primary_handler.deref_2().base) {
                if is_js_generator_object_heap_object(primary_handler.deref_2().base) {
                    let context = JSGeneratorObject::context(
                        cast::<
                            TaggedUnion<UnionJSGeneratorObjectUndefined>,
                            Tagged<JSGeneratorObject>,
                            JSGeneratorObject,
                            UnionJSGeneratorObjectUndefined,
                        >(primary_handler.deref_2())
                        .arrow(),
                    );
                    handler_context = direct_handle_tagged::<Tagged<NativeContext>, NativeContext>(
                        Context::native_context(context.arrow()),
                        isolate,
                    );
                    has_handler_context = true;
                } else {
                    has_handler_context = JSReceiver::get_context_for_microtask(cast::<
                        DirectHandle<UnionJSGeneratorObjectUndefined>,
                        DirectHandle<JSReceiver>,
                        JSReceiver,
                        UnionJSGeneratorObjectUndefined,
                    >(primary_handler))
                    .to_handle_direct_handle(&raw mut handler_context);
                }
            }
            if !has_handler_context && is_js_receiver_heap_object(secondary_handler.deref_2().base) {
                if is_js_generator_object_heap_object(secondary_handler.deref_2().base) {
                    let context = JSGeneratorObject::context(
                        cast::<
                            TaggedUnion<UnionJSGeneratorObjectUndefined>,
                            Tagged<JSGeneratorObject>,
                            JSGeneratorObject,
                            UnionJSGeneratorObjectUndefined,
                        >(secondary_handler.deref_2())
                        .arrow(),
                    );
                    handler_context = direct_handle_tagged::<Tagged<NativeContext>, NativeContext>(
                        Context::native_context(context.arrow()),
                        isolate,
                    );
                    has_handler_context = true;
                } else {
                    has_handler_context =
                        JSReceiver::get_context_for_microtask(cast::<
                            DirectHandle<UnionJSGeneratorObjectUndefined>,
                            DirectHandle<JSReceiver>,
                            JSReceiver,
                            UnionJSGeneratorObjectUndefined,
                        >(secondary_handler))
                        .to_handle_direct_handle(&raw mut handler_context);
                }
            }
            if !has_handler_context {
                handler_context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
            }
            const { assert!(size_of::<PromiseReaction>() as i32 == size_of::<PromiseReactionJobTask>() as i32) };
            if matches!(type_, PromiseReactionType::Fulfill) {
                HeapObject::set_map_isolate::<Isolate>(
                    task.arrow().arrow_heap_object().arrow(),
                    isolate,
                    <Tagged<Map>>::from_tagged_read_only(
                        roots::ReadOnlyRoots::from_isolate(isolate).promise_fulfill_reaction_job_task_map(),
                    ),
                    RELEASE_STORE,
                );
                PromiseReactionJobTask::set_argument(
                    cast::<
                        DirectHandle<HeapObject>,
                        DirectHandle<PromiseFulfillReactionJobTask>,
                        PromiseFulfillReactionJobTask,
                        HeapObject,
                    >(task)
                    .arrow()
                    .arrow()
                    .arrow() as *mut PromiseReactionJobTask,
                    argument.deref_object(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                PromiseReactionJobTask::set_context(
                    cast::<
                        DirectHandle<HeapObject>,
                        DirectHandle<PromiseFulfillReactionJobTask>,
                        PromiseFulfillReactionJobTask,
                        HeapObject,
                    >(task)
                    .arrow()
                    .arrow()
                    .arrow() as *mut PromiseReactionJobTask,
                    <Tagged<Context>>::from_tagged::<NativeContext>(handler_context.deref()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                const {
                    assert!(
                        offset_of!(PromiseReaction, fulfill_handler) as i32
                            == offset_of!(PromiseFulfillReactionJobTask, base.handler) as i32
                    )
                };
                const {
                    assert!(
                        offset_of!(PromiseReaction, promise_or_capability) as i32
                            == offset_of!(PromiseFulfillReactionJobTask, base.promise_or_capability) as i32
                    )
                };
                const {
                    assert!(
                        offset_of!(PromiseReaction, continuation_preserved_embedder_data) as i32
                            == offset_of!(PromiseFulfillReactionJobTask, base.base.continuation_preserved_embedder_data)
                                as i32
                    )
                };
            } else {
                HeapObject::set_map_isolate::<Isolate>(
                    task.arrow().arrow_heap_object().arrow(),
                    isolate,
                    <Tagged<Map>>::from_tagged_read_only(
                        roots::ReadOnlyRoots::from_isolate(isolate).promise_reject_reaction_job_task_map(),
                    ),
                    RELEASE_STORE,
                );
                PromiseReactionJobTask::set_argument(
                    cast::<
                        DirectHandle<HeapObject>,
                        DirectHandle<PromiseRejectReactionJobTask>,
                        PromiseRejectReactionJobTask,
                        HeapObject,
                    >(task)
                    .arrow()
                    .arrow()
                    .arrow() as *mut PromiseReactionJobTask,
                    argument.deref_object(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                PromiseReactionJobTask::set_context(
                    cast::<
                        DirectHandle<HeapObject>,
                        DirectHandle<PromiseRejectReactionJobTask>,
                        PromiseRejectReactionJobTask,
                        HeapObject,
                    >(task)
                    .arrow()
                    .arrow()
                    .arrow() as *mut PromiseReactionJobTask,
                    <Tagged<Context>>::from_tagged::<NativeContext>(handler_context.deref()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                PromiseReactionJobTask::set_handler(
                    cast::<
                        DirectHandle<HeapObject>,
                        DirectHandle<PromiseRejectReactionJobTask>,
                        PromiseRejectReactionJobTask,
                        HeapObject,
                    >(task)
                    .arrow()
                    .arrow()
                    .arrow() as *mut PromiseReactionJobTask,
                    primary_handler.deref_2(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                const {
                    assert!(
                        offset_of!(PromiseReaction, promise_or_capability) as i32
                            == offset_of!(PromiseRejectReactionJobTask, base.promise_or_capability) as i32
                    )
                };
                const {
                    assert!(
                        offset_of!(PromiseReaction, continuation_preserved_embedder_data) as i32
                            == offset_of!(PromiseRejectReactionJobTask, base.base.continuation_preserved_embedder_data)
                                as i32
                    )
                };
            }
            let microtask_queue = NativeContext::microtask_queue(handler_context.arrow().arrow().arrow());
            if !microtask_queue.is_null() {
                MicrotaskQueue::enqueue_microtask(
                    microtask_queue,
                    <Tagged<Microtask>>::from_tagged::<PromiseReactionJobTask>(
                        cast::<
                            DirectHandle<HeapObject>,
                            DirectHandle<PromiseReactionJobTask>,
                            PromiseReactionJobTask,
                            HeapObject,
                        >(task)
                        .deref(),
                    ),
                );
            }
        }
        Handle::from_handle::<Undefined>(FactoryBase::<factory::Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
        ))
    }

    pub unsafe fn perform_promise_all(
        isolate: *mut Isolate,
        promises: *const DirectHandleVector<Self>,
    ) -> MaybeHandle<Self> {
        let factory = Isolate::factory(isolate);
        let capability_promise = factory::Factory::new_js_promise(factory, DirectHandle::<Object>::new());
        let promise_resolving_functions_context = factory::Factory::create_promise_resolving_functions_context(
            factory,
            DirectHandle::<Self>::from_handle(capability_promise),
        );
        let capability_resolve: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    DirectHandle::<SharedFunctionInfo>::from_handle(
                        factory::Factory::promise_capability_default_resolve_shared_fun(factory)
                    ),
                    promise_resolving_functions_context
                )
            );
            DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(t))
        };
        let capability_reject: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    DirectHandle::<SharedFunctionInfo>::from_handle(
                        factory::Factory::promise_capability_default_reject_shared_fun(factory)
                    ),
                    promise_resolving_functions_context
                )
            );
            DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(t))
        };
        let capability = factory::Factory::create_promise_capability_object(
            factory,
            DirectHandle::<Self>::from_handle(capability_promise),
            capability_resolve,
            capability_reject,
        );
        let resolve_element_context = factory::Factory::create_promise_all_resolve_element_context(factory, capability);
        // For catch prediction, don't treat the .then calls as handling it;
        // instead, recurse outwards.
        if Debug::is_active(Isolate::debug(isolate)) {
            Object::set_property_isolate(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_function(capability_reject),
                DirectHandle::<Name>::from_handle_symbol(
                    FactoryBase::<factory::Factory>::promise_forwarding_handler_symbol::<Isolate>(
                        factory as *mut FactoryBase<factory::Factory>,
                    ),
                ),
                DirectHandle::<Object>::from_handle_true(FactoryBase::<factory::Factory>::true_value(
                    factory as *mut FactoryBase<factory::Factory>,
                )),
                StoreOrigin::MaybeKeyed,
                just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
            )
            .check();
        }
        let length = DirectHandleVector::<Self>::size(promises) as i32;
        if length == 0 {
            let empty_array = DirectHandle::<JSArray>::from_handle(factory::Factory::new_js_array_with_elements(
                factory,
                DirectHandle::<FixedArrayBase>::from_handle_fixed_array(
                    FactoryBase::<factory::Factory>::empty_fixed_array(factory as *mut FactoryBase<factory::Factory>),
                ),
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
            let mut resolve_args: [DirectHandle<Object>; 1] =
                [DirectHandle::<Object>::from_direct_handle_js_array(empty_array)];
            if Execution::call(
                isolate,
                DirectHandle::<Object>::from_direct_handle_js_function(capability_resolve),
                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<factory::Factory>::undefined_value(
                    factory as *mut FactoryBase<factory::Factory>,
                )),
                vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut resolve_args).to_object_direct_handle_vector(),
            )
            .is_empty()
            {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeHandle::from_handle::<Self>(capability_promise);
        }
        if length >= BitFieldI32_10_20::MAX as i32 {
            let mut error =
                DirectHandle::<Object>::from_handle_js_object(factory::Factory::new_range_error_with_args_string(
                    factory,
                    MessageTemplate::TooManyElementsInPromiseCombinator,
                    FactoryBase::<factory::Factory>::new_string_from_ascii_checked(
                        factory as *mut FactoryBase<factory::Factory>,
                        c"all".as_ptr(),
                        AllocationType::Young,
                    ),
                ));
            if Execution::call(
                isolate,
                DirectHandle::<Object>::from_direct_handle_js_function(capability_reject),
                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<factory::Factory>::undefined_value(
                    factory as *mut FactoryBase<factory::Factory>,
                )),
                vector_of_with_size::<*mut DirectHandle<Object>, Vector<DirectHandle<Object>>>(&raw mut error, 1)
                    .to_object_direct_handle_vector(),
            )
            .is_empty()
            {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeHandle::from_handle::<Self>(capability_promise);
        }
        let values = DirectHandle::<FixedArray>::from_handle(FactoryBase::<factory::Factory>::new_fixed_array(
            factory as *mut FactoryBase<factory::Factory>,
            length as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        for i in 0..length {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                values.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                TaggedObject::from_tagged_impl(
                    FactoryBase::<factory::Factory>::promise_hole_value::<Isolate>(
                        factory as *mut FactoryBase<factory::Factory>,
                    )
                    .deref()
                    .base
                    .base,
                ),
                DEFAULT_MODE,
            );
        }
        Context::set_no_cell(
            resolve_element_context.arrow().arrow().arrow(),
            PromiseBuiltins::PROMISE_ALL_RESOLVE_ELEMENT_VALUES_SLOT as i32,
            TaggedObject::from_tagged_impl(values.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_no_cell(
            resolve_element_context.arrow().arrow().arrow(),
            PromiseBuiltins::PROMISE_ALL_RESOLVE_ELEMENT_REMAINING_SLOT as i32,
            TaggedObject::from_tagged_impl(Smi::from_int(length).base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        for i in 0..length {
            let promise = DirectHandleVector::<Self>::index_const(promises, i as usize);
            let resolve_element =
                factory::Factory::create_promise_all_resolve_element_function(factory, resolve_element_context, i + 1);
            let mut args: [DirectHandle<Object>; 3] = [
                DirectHandle::<Object>::from_direct_handle_js_function(resolve_element),
                DirectHandle::<Object>::from_direct_handle_js_function(capability_reject),
                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<factory::Factory>::undefined_value(
                    factory as *mut FactoryBase<factory::Factory>,
                )),
            ];
            if Execution::call_builtin(
                isolate,
                DirectHandle::<JSFunction>::from_handle(Isolate::perform_promise_then(isolate)),
                DirectHandle::<Object>::from_direct_handle_js_promise(*promise),
                vector_of_array_ref::<DirectHandle<Object>, 3>(&raw mut args).to_object_direct_handle_vector(),
            )
            .is_empty()
            {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // For catch prediction, mark that rejections here are
            // semantically handled by the combined Promise.
            if Debug::is_active(Isolate::debug(isolate)) {
                Object::set_property_isolate(
                    isolate,
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_promise(*promise),
                    DirectHandle::<Name>::from_handle_symbol(
                        FactoryBase::<factory::Factory>::promise_handled_by_symbol::<Isolate>(
                            factory as *mut FactoryBase<factory::Factory>,
                        ),
                    ),
                    DirectHandle::<Object>::from_handle_js_promise(capability_promise),
                    StoreOrigin::MaybeKeyed,
                    nothing_should_throw(),
                )
                .check();
            }
        }
        MaybeHandle::from_handle::<Self>(capability_promise)
    }
}

pub static HASH_BITS: rt::Const<u32> = rt::Const::new(BIT_FIELD_SIZE_20 as u32);

impl<Derived: Copy, ShapeT: Copy> HashTable<Derived, ShapeT> {
    /// Garbage collection support.
    pub unsafe fn iterate_prefix<const N: i32>(this: *mut Self, v: *mut ObjectVisitor) {
        BodyDescriptorBase::iterate_pointers_object_visitor(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base.base.base),
            0,
            N,
            v,
        );
    }

    pub unsafe fn iterate_elements<const N: i32>(this: *mut Self, v: *mut ObjectVisitor) {
        BodyDescriptorBase::iterate_pointers_object_visitor(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base.base.base),
            N,
            <TaggedArrayBase<FixedArray, Object>>::size_for(*StrongAlias::<HeapObjectSizeTag, u32>::value_2(
                &mut FixedArrayBase::ulength(&raw const (*this).base.base.base.base),
            ) as i32),
            v,
        );
    }

    /// Returns a new HashTable object or reports a fatal OOM error if maximum
    /// table capacity is exceeded.
    pub unsafe fn make(
        isolate: *mut Isolate,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle<Derived>
    where
        Self: TryNew<Isolate, Derived, factory::Factory>,
    {
        let mut result = Handle::<Derived>::new();
        if <Self as TryNew<Isolate, Derived, factory::Factory>>::try_new(
            isolate,
            at_least_space_for,
            allocation,
            capacity_option,
        )
        .to(&raw mut result)
        {
            return result;
        }
        Isolate::fatal_process_out_of_heap_memory(isolate, c"invalid table size".as_ptr());
        unreachable!()
    }

    pub unsafe fn make_local_isolate(
        isolate: *mut LocalIsolate,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle<Derived>
    where
        Self: TryNew<LocalIsolate, Derived, LocalFactory>,
    {
        let mut result = Handle::<Derived>::new();
        if <Self as TryNew<LocalIsolate, Derived, LocalFactory>>::try_new(
            isolate,
            at_least_space_for,
            allocation,
            capacity_option,
        )
        .to(&raw mut result)
        {
            return result;
        }
        LocalIsolate::fatal_process_out_of_heap_memory(isolate, c"invalid table size".as_ptr())
    }

    /// Returns a new HashTable object or an empty handle if maximum table
    /// capacity is exceeded (no exception is thrown in this case).
    pub unsafe fn try_new<IsolateT: Copy, const N: u32, T: Copy, U: Copy>(
        isolate: *mut IsolateT,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> MaybeHandle<Derived>
    where
        IsolateT: Factory<T> + RootsTable,
        Self: EntryToIndex,
        FactoryBase<T>: AllocateRawArray + factory_base::Isolate<IsolateT> + UndefinedValue,
        Tagged<FixedArray>: Handle_2<IsolateT, FixedArray>,
        U: GetMap,
    {
        let capacity: u32;
        if matches!(capacity_option, MinimumCapacity::USE_CUSTOM_MINIMUM_CAPACITY) {
            capacity = at_least_space_for;
            if capacity > N {
                return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
            }
        } else {
            // Max |at_least_space_for| value that's about to make the table capacity
            // exceed the HashTable::MAX_CAPACITY_2.
            let max_at_least_space_for = N * 2 / 3;
            if at_least_space_for > max_at_least_space_for {
                return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
            }
            capacity = HashTableBase::compute_capacity(at_least_space_for);
        }
        MaybeHandle::from_handle::<Derived>(Self::new_internal::<IsolateT, T, U>(isolate, capacity, allocation))
    }

    pub unsafe fn new_internal<IsolateT: Copy, T: Copy, U: Copy>(
        isolate: *mut IsolateT,
        capacity: u32,
        allocation: AllocationType,
    ) -> Handle<Derived>
    where
        IsolateT: Factory<T> + RootsTable,
        Self: EntryToIndex,
        FactoryBase<T>: AllocateRawArray + factory_base::Isolate<IsolateT> + UndefinedValue,
        Tagged<FixedArray>: Handle_2<IsolateT, FixedArray>,
        U: GetMap,
    {
        let factory = <IsolateT as Factory<T>>::factory(isolate);
        let length = <Self as EntryToIndex>::entry_to_index(InternalIndex::new(capacity as usize));
        let array = FactoryBase::<T>::new_fixed_array_with_map::<IsolateT>(
            factory as *mut FactoryBase<T>,
            <U as GetMap>::get_map(<IsolateT as RootsTable>::roots_table(isolate)),
            length as u32,
            allocation,
        );
        let table = cast::<Handle<FixedArray>, Handle<Derived>, Derived, FixedArray>(array);
        let raw_table = table.deref();
        HashTableBase::set_number_of_elements(raw_table.arrow() as *mut HashTableBase, 0);
        HashTableBase::set_number_of_deleted_elements(raw_table.arrow() as *mut HashTableBase, 0);
        Self::set_capacity(raw_table.arrow() as *mut Self, capacity);
        table
    }

    /// Rehashes this hash-table into the new table.
    pub unsafe fn rehash_with_new_table<const N: i32, T: Copy, const M: i32>(
        this: *mut Self,
        new_table: Tagged<Derived>,
    ) where
        Self: EntryToIndex + FirstProbe,
        T: HashForObject,
    {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::get_write_barrier_mode(&raw mut mode, new_table.arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        // Copy prefix to new array.
        for i in HashTableBase::PREFIX_START_INDEX..N {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                new_table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                <TaggedArrayBase<FixedArray, Object>>::get(&raw const (*this).base.base.base, i as u32),
                WriteBarrierModeScope::deref(&raw mut mode),
            );
        }
        // Rehash the elements.
        let roots = get_read_only_roots();
        let mut range = HashTableBase::iterate_entries(this as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                let from_index = <Self as EntryToIndex>::entry_to_index(i) as u32;
                let k = <TaggedArrayBase<FixedArray, Object>>::get(&raw const (*this).base.base.base, from_index);
                if !Self::is_key(roots, k) {
                    break 'next;
                }
                let hash = <T as HashForObject>::hash_for_object(roots, k);
                let insertion_index = <Self as EntryToIndex>::entry_to_index(
                    Self::find_insertion_entry_read_only_roots(new_table.arrow() as *mut Self, roots, hash),
                ) as u32;
                Self::set_key_with_mode(
                    new_table.arrow() as *mut Self,
                    insertion_index as i32,
                    <TaggedArrayBase<FixedArray, Object>>::get(&raw const (*this).base.base.base, from_index),
                    WriteBarrierModeScope::deref(&raw mut mode),
                );
                for j in 1..M {
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        new_table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        insertion_index.wrapping_add(j as u32),
                        <TaggedArrayBase<FixedArray, Object>>::get(
                            &raw const (*this).base.base.base,
                            from_index.wrapping_add(j as u32),
                        ),
                        WriteBarrierModeScope::deref(&raw mut mode),
                    );
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        HashTableBase::set_number_of_elements(
            new_table.arrow() as *mut HashTableBase,
            HashTableBase::number_of_elements(this as *const HashTableBase) as i32,
        );
        HashTableBase::set_number_of_deleted_elements(new_table.arrow() as *mut HashTableBase, 0);
    }

    /// Returns _expected_ if one of entries given by the first _probe_ probes is
    /// equal to  _expected_. Otherwise, returns the entry given by the probe
    /// number _probe_.
    pub unsafe fn entry_for_probe<T: Copy>(
        this: *mut Self,
        roots: roots::ReadOnlyRoots,
        k: TaggedObject,
        probe: i32,
        expected: InternalIndex,
    ) -> InternalIndex
    where
        T: HashForObject,
        Self: FirstProbe,
    {
        let hash = <T as HashForObject>::hash_for_object(roots, k);
        let capacity = HashTableBase::capacity(this as *const HashTableBase);
        let mut entry = <Self as FirstProbe>::first_probe(hash, capacity);
        for i in 1..probe {
            if entry.eq(expected) {
                return expected;
            }
            entry = HashTableBase::next_probe(entry, i as u32, capacity);
        }
        entry
    }

    pub unsafe fn swap<const N: i32, const M: i32, const K: usize, const L: i32>(
        this: *mut Self,
        entry1: InternalIndex,
        entry2: InternalIndex,
        mode: WriteBarrierMode,
    ) {
        let index1 = Self::entry_to_index::<N, M>(entry1);
        let index2 = Self::entry_to_index::<N, M>(entry2);
        let mut temp = rt::room::<[TaggedObject; K]>();
        rt::construct_array(&raw mut temp as *mut TaggedObject, rt::len(&raw const temp), |e_1| {
            *e_1 = TaggedObject::new()
        });
        let self_ = this as *mut Derived;
        for j in 0..L {
            *(&raw mut temp as *mut TaggedObject).offset(j as isize) = <TaggedArrayBase<FixedArray, Object>>::get(
                &raw const (*this).base.base.base,
                index1.wrapping_add(j) as u32,
            );
        }
        Self::set_key_with_mode(
            self_ as *mut Self,
            index1,
            <TaggedArrayBase<FixedArray, Object>>::get(&raw const (*this).base.base.base, index2 as u32),
            mode,
        );
        for j in 1..L {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                &raw mut (*this).base.base.base,
                index1.wrapping_add(j) as u32,
                <TaggedArrayBase<FixedArray, Object>>::get(
                    &raw const (*this).base.base.base,
                    index2.wrapping_add(j) as u32,
                ),
                mode,
            );
        }
        Self::set_key_with_mode(self_ as *mut Self, index2, temp[0], mode);
        for j in 1..L {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                &raw mut (*this).base.base.base,
                index2.wrapping_add(j) as u32,
                *(&raw mut temp as *mut TaggedObject).offset(j as isize),
                mode,
            );
        }
    }

    pub unsafe fn swap_internal_index<const N: i32, const M: i32, const K: i32>(
        this: *mut Self,
        entry1: InternalIndex,
        entry2: InternalIndex,
        mode: WriteBarrierMode,
    ) {
        let index1 = Self::entry_to_index_2::<N, M>(entry1);
        let index2 = Self::entry_to_index_2::<N, M>(entry2);
        let mut temp = rt::room!([TaggedObject; 1]);
        rt::construct_array(&raw mut temp as *mut TaggedObject, rt::len(&raw const temp), |e_1| {
            *e_1 = TaggedObject::new()
        });
        let self_ = this as *mut Derived;
        for j in 0..K {
            *(&raw mut temp as *mut TaggedObject).offset(j as isize) =
                <TaggedArrayBase<FixedArray, Object>>::get(&raw const (*this).base.base.base, (index1 + j) as u32);
        }
        Self::set_key_with_mode(
            self_ as *mut Self,
            index1,
            <TaggedArrayBase<FixedArray, Object>>::get(&raw const (*this).base.base.base, index2 as u32),
            mode,
        );
        for j in 1..K {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                &raw mut (*this).base.base.base,
                index1.wrapping_add(j) as u32,
                <TaggedArrayBase<FixedArray, Object>>::get(
                    &raw const (*this).base.base.base,
                    index2.wrapping_add(j) as u32,
                ),
                mode,
            );
        }
        Self::set_key_with_mode(self_ as *mut Self, index2, temp[0], mode);
        for j in 1..K {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                &raw mut (*this).base.base.base,
                index2.wrapping_add(j) as u32,
                *(&raw mut temp as *mut TaggedObject).offset(j as isize),
                mode,
            );
        }
    }

    /// Rehashes the table in-place.
    pub unsafe fn rehash<T: Copy>(this: *mut Self)
    where
        Self: EntryToIndex + FirstProbe + Swap,
        T: HashForObject,
    {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::get_write_barrier_mode(&raw mut mode, &raw mut (*this).base.base.base.base.base, no_gc);
        let _mode = rt::guard(&raw mut mode);
        let roots = ReadOnlyHeap::early_get_read_only_roots(TaggedHeapObject::from_heap_object(
            &raw const (*this).base.base.base.base.base,
        ));
        let capacity = HashTableBase::capacity(this as *const HashTableBase);
        let mut done = false;
        let mut probe: i32 = 1;
        while !done {
            // All elements at entries given by one of the first _probe_ probes
            // are placed correctly. Other elements might need to be moved.
            done = true;
            // {current} is advanced manually below, when appropriate.
            let mut current = InternalIndex::new(0);
            while current.raw_value() < capacity as usize {
                let current_key = Self::key_at(this, current);
                if !Self::is_key_early_read_only_roots(roots, current_key) {
                    InternalIndex::inc(&raw mut current); // Advance to next entry.
                    continue;
                }
                let target = Self::entry_for_probe::<T>(this, roots.base, current_key, probe, current);
                if current.eq(target) {
                    InternalIndex::inc(&raw mut current); // Advance to next entry.
                    continue;
                }
                let target_key = Self::key_at(this, target);
                if !Self::is_key_early_read_only_roots(roots, target_key)
                    || Self::entry_for_probe::<T>(this, roots.base, target_key, probe, target).ne(target)
                {
                    // Put the current element into the correct position.
                    <Self as Swap>::swap(this, current, target, WriteBarrierModeScope::deref(&raw mut mode));
                    // The other element will be processed on the next iteration,
                    // so don't advance {current} here!
                } else {
                    // The place for the current element is occupied. Leave the element
                    // for the next probe.
                    done = false;
                    InternalIndex::inc(&raw mut current); // Advance to next entry.
                }
            }
            probe = probe.wrapping_add(1);
        }
        // Wipe deleted entries.
        let the_hole = <Tagged<TheHole>>::from_tagged_read_only(roots.base.the_hole_value());
        let undefined = roots.base.undefined_value().base.base;
        let self_ = this as *mut Derived;
        let mut range = InternalIndexRange::new(capacity as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let mut current = InternalIndex::deref(&raw mut begin);
            if Self::key_at(this, current).base.eq(the_hole.base.base) {
                Self::set_key_with_mode(
                    self_ as *mut Self,
                    <Self as EntryToIndex>::entry_to_index(current) + ENTRY_KEY_INDEX,
                    TaggedObject::from_tagged_impl(undefined.base),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
            }
            InternalIndex::inc(&raw mut begin);
        }
        HashTableBase::set_number_of_deleted_elements(this as *mut HashTableBase, 0);
    }

    /// Ensure enough space for n additional elements.
    pub unsafe fn ensure_capacity_direct_handle<IsolateT: Copy>(
        isolate: *mut IsolateT,
        table: DirectHandle<Derived>,
        n: i32,
        allocation: AllocationType,
    ) -> DirectHandle<Derived>
    where
        Self: Make<IsolateT, Derived> + Rehash<Derived>,
    {
        if Self::has_sufficient_capacity_to_add(table.arrow().arrow().arrow() as *mut Self, n) {
            return table;
        }
        let capacity = HashTableBase::capacity(table.arrow().arrow().arrow() as *const HashTableBase) as i32;
        let new_nof = (HashTableBase::number_of_elements(table.arrow().arrow().arrow() as *const HashTableBase) as i32)
            .wrapping_add(n);
        let use_old_space = matches!(allocation, AllocationType::Old)
            || (capacity > MIN_CAPACITY_FOR_OLD_GROWTH
                && !HeapLayout::in_young_generation_heap_object(table.deref().base));
        let new_table = DirectHandle::<Derived>::from_handle(<Self as Make<IsolateT, Derived>>::make(
            isolate,
            new_nof as u32,
            if use_old_space { AllocationType::Old } else { AllocationType::Young },
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        ));
        <Self as Rehash<Derived>>::rehash(table.arrow().arrow().arrow() as *mut Self, new_table.deref());
        new_table
    }

    pub unsafe fn ensure_capacity<IsolateT: Copy>(
        isolate: *mut IsolateT,
        table: Handle<Derived>,
        n: i32,
        allocation: AllocationType,
    ) -> Handle<Derived>
    where
        Self: Make<IsolateT, Derived> + Rehash<Derived>,
    {
        if Self::has_sufficient_capacity_to_add(table.arrow().arrow() as *mut Self, n) {
            return table;
        }
        let capacity = HashTableBase::capacity(table.arrow().arrow() as *const HashTableBase) as i32;
        let new_nof =
            (HashTableBase::number_of_elements(table.arrow().arrow() as *const HashTableBase) as i32).wrapping_add(n);
        let use_old_space = matches!(allocation, AllocationType::Old)
            || (capacity > MIN_CAPACITY_FOR_OLD_GROWTH
                && !HeapLayout::in_young_generation_heap_object(table.deref().base));
        let new_table = <Self as Make<IsolateT, Derived>>::make(
            isolate,
            new_nof as u32,
            if use_old_space { AllocationType::Old } else { AllocationType::Young },
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        );
        <Self as Rehash<Derived>>::rehash(table.arrow().arrow() as *mut Self, new_table.deref());
        new_table
    }

    /// Like ensure_capacity, but returns an empty handle instead of reporting a
    /// fatal OOM error when the maximum table capacity is exceeded.
    pub unsafe fn try_ensure_capacity(
        isolate: *mut Isolate,
        table: DirectHandle<Derived>,
        n: i32,
        allocation: AllocationType,
    ) -> MaybeDirectHandle<Derived>
    where
        Self: TryNew<Isolate, Derived, factory::Factory> + Rehash<Derived>,
    {
        if Self::has_sufficient_capacity_to_add(table.arrow().arrow().arrow() as *mut Self, n) {
            return MaybeDirectHandle::from_direct_handle(table);
        }
        let capacity = HashTableBase::capacity(table.arrow().arrow().arrow() as *const HashTableBase) as i32;
        let new_nof = (HashTableBase::number_of_elements(table.arrow().arrow().arrow() as *const HashTableBase) as i32)
            .wrapping_add(n);
        let use_old_space = matches!(allocation, AllocationType::Old)
            || (capacity > MIN_CAPACITY_FOR_OLD_GROWTH
                && !HeapLayout::in_young_generation_heap_object(table.deref().base));
        let mut new_table = DirectHandle::<Derived>::new();
        if !<Self as TryNew<Isolate, Derived, factory::Factory>>::try_new(
            isolate,
            new_nof as u32,
            if use_old_space { AllocationType::Old } else { AllocationType::Young },
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        )
        .to_direct_handle(&raw mut new_table)
        {
            return MaybeDirectHandle::new();
        }
        <Self as Rehash<Derived>>::rehash(table.arrow().arrow().arrow() as *mut Self, new_table.deref());
        MaybeDirectHandle::from_direct_handle(new_table)
    }

    pub unsafe fn try_ensure_capacity_handle(
        isolate: *mut Isolate,
        table: Handle<Derived>,
        n: i32,
        allocation: AllocationType,
    ) -> MaybeHandle<Derived>
    where
        Self: TryNew<Isolate, Derived, factory::Factory> + Rehash<Derived>,
    {
        if Self::has_sufficient_capacity_to_add(table.arrow().arrow() as *mut Self, n) {
            return MaybeHandle::from_handle::<Derived>(table);
        }
        let capacity = HashTableBase::capacity(table.arrow().arrow() as *const HashTableBase) as i32;
        let new_nof =
            (HashTableBase::number_of_elements(table.arrow().arrow() as *const HashTableBase) as i32).wrapping_add(n);
        let use_old_space = matches!(allocation, AllocationType::Old)
            || (capacity > MIN_CAPACITY_FOR_OLD_GROWTH
                && !HeapLayout::in_young_generation_heap_object(table.deref().base));
        let mut new_table = Handle::<Derived>::new();
        if !<Self as TryNew<Isolate, Derived, factory::Factory>>::try_new(
            isolate,
            new_nof as u32,
            if use_old_space { AllocationType::Old } else { AllocationType::Young },
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        )
        .to(&raw mut new_table)
        {
            return MaybeHandle::new();
        }
        <Self as Rehash<Derived>>::rehash(table.arrow().arrow() as *mut Self, new_table.deref());
        MaybeHandle::from_handle::<Derived>(new_table)
    }

    /// Returns true if this table has sufficient capacity for adding n elements.
    pub unsafe fn has_sufficient_capacity_to_add(this: *mut Self, number_of_additional_elements: i32) -> bool {
        Self::has_sufficient_capacity_to_add_with_number_of_elements(
            HashTableBase::capacity(this as *const HashTableBase) as i32,
            HashTableBase::number_of_elements(this as *const HashTableBase) as i32,
            HashTableBase::number_of_deleted_elements(this as *const HashTableBase) as i32,
            number_of_additional_elements,
        )
    }

    /// Returns true if a table with the given parameters has sufficient capacity
    /// for adding n elements. Can be used to check hypothetical capacities without
    /// actually allocating a table with that capacity.
    pub unsafe fn has_sufficient_capacity_to_add_with_number_of_elements(
        capacity: i32,
        number_of_elements: i32,
        number_of_deleted_elements: i32,
        number_of_additional_elements: i32,
    ) -> bool {
        let nof = number_of_elements.wrapping_add(number_of_additional_elements);
        // Return true if:
        //   50% is still free after adding number_of_additional_elements elements and
        //   at most 50% of the free elements are deleted elements.
        if nof < capacity && number_of_deleted_elements <= capacity.wrapping_sub(nof) / 2 {
            let needed_free = nof / 2;
            if nof.wrapping_add(needed_free) <= capacity {
                return true;
            }
        }
        false
    }

    /// Computes the capacity a table with the given capacity would need to have
    /// room for the given number of elements, also allowing it to shrink.
    pub unsafe fn compute_capacity_with_shrink(current_capacity: u32, at_least_room_for: u32) -> u32 {
        // Shrink to fit the number of elements if only a quarter of the
        // capacity is filled with elements.
        if at_least_room_for > current_capacity / 4 {
            return current_capacity;
        }
        // Recalculate the smaller capacity actually needed.
        let new_capacity = HashTableBase::compute_capacity(at_least_room_for);
        // Don't go lower than room for {MIN_SHRINK_CAPACITY} elements.
        if new_capacity < MIN_SHRINK_CAPACITY as u32 {
            return current_capacity;
        }
        new_capacity
    }

    /// Shrink the hash table.
    pub unsafe fn shrink_direct_handle(
        isolate: *mut Isolate,
        table: DirectHandle<Derived>,
        additional_capacity: i32,
    ) -> DirectHandle<Derived>
    where
        Self: TryNew<Isolate, Derived, factory::Factory> + Rehash<Derived>,
    {
        let new_capacity = Self::compute_capacity_with_shrink(
            HashTableBase::capacity(table.arrow().arrow().arrow() as *const HashTableBase),
            HashTableBase::number_of_elements(table.arrow().arrow().arrow() as *const HashTableBase)
                .wrapping_add(additional_capacity as u32),
        );
        if new_capacity == HashTableBase::capacity(table.arrow().arrow().arrow() as *const HashTableBase) {
            return table;
        }
        let use_old_space = new_capacity > MIN_CAPACITY_FOR_OLD_GROWTH as u32
            && !HeapLayout::in_young_generation_heap_object(table.deref().base);
        let new_table = DirectHandle::<Derived>::from_handle(Self::make(
            isolate,
            new_capacity,
            if use_old_space { AllocationType::Old } else { AllocationType::Young },
            MinimumCapacity::USE_CUSTOM_MINIMUM_CAPACITY,
        ));
        <Self as Rehash<Derived>>::rehash(table.arrow().arrow().arrow() as *mut Self, new_table.deref());
        new_table
    }

    pub unsafe fn shrink(isolate: *mut Isolate, table: Handle<Derived>, additional_capacity: i32) -> Handle<Derived>
    where
        Self: TryNew<Isolate, Derived, factory::Factory> + Rehash<Derived>,
    {
        let new_capacity = Self::compute_capacity_with_shrink(
            HashTableBase::capacity(table.arrow().arrow() as *const HashTableBase),
            HashTableBase::number_of_elements(table.arrow().arrow() as *const HashTableBase)
                .wrapping_add(additional_capacity as u32),
        );
        if new_capacity == HashTableBase::capacity(table.arrow().arrow() as *const HashTableBase) {
            return table;
        }
        let use_old_space = new_capacity > MIN_CAPACITY_FOR_OLD_GROWTH as u32
            && !HeapLayout::in_young_generation_heap_object(table.deref().base);
        let new_table = Self::make(
            isolate,
            new_capacity,
            if use_old_space { AllocationType::Old } else { AllocationType::Young },
            MinimumCapacity::USE_CUSTOM_MINIMUM_CAPACITY,
        );
        <Self as Rehash<Derived>>::rehash(table.arrow().arrow() as *mut Self, new_table.deref());
        new_table
    }

    /// Find the entry at which to insert element with the given key that
    /// has the given hash value.
    pub unsafe fn find_insertion_entry_read_only_roots(
        this: *mut Self,
        roots: roots::ReadOnlyRoots,
        hash: u32,
    ) -> InternalIndex
    where
        Self: FirstProbe + EntryToIndex,
    {
        let capacity = HashTableBase::capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // ensure_capacity will guarantee the hash table is never full.
        let mut entry = <Self as FirstProbe>::first_probe(hash, capacity);
        loop {
            if !Self::is_key(roots, Self::key_at(this, entry)) {
                return entry;
            }
            entry = HashTableBase::next_probe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }
}

pub trait Make<IsolateT, Derived>: Sized {
    unsafe fn make(
        isolate: *mut IsolateT,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle<Derived>;
}

impl<Derived: Copy, ShapeT: Copy> Make<Isolate, Derived> for HashTable<Derived, ShapeT>
where
    Self: TryNew<Isolate, Derived, factory::Factory>,
{
    #[inline(always)]
    unsafe fn make(
        isolate: *mut Isolate,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle<Derived> {
        HashTable::<Derived, ShapeT>::make(isolate, at_least_space_for, allocation, capacity_option)
    }
}

impl<Derived: Copy, ShapeT: Copy> Make<LocalIsolate, Derived> for HashTable<Derived, ShapeT>
where
    Self: TryNew<LocalIsolate, Derived, LocalFactory>,
{
    #[inline(always)]
    unsafe fn make(
        isolate: *mut LocalIsolate,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle<Derived> {
        HashTable::<Derived, ShapeT>::make_local_isolate(isolate, at_least_space_for, allocation, capacity_option)
    }
}

pub trait TryNew<IsolateT, Derived, T>: Sized {
    unsafe fn try_new(
        isolate: *mut IsolateT,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> MaybeHandle<Derived>;
}

impl HashTable<EphemeronHashTable, EphemeronHashTableShape> {
    pub unsafe fn try_new_2<IsolateT: Copy, T: Copy>(
        isolate: *mut IsolateT,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> MaybeHandle<EphemeronHashTable>
    where
        IsolateT: Factory<T> + RootsTable,
        FactoryBase<T>: AllocateRawArray + factory_base::Isolate<IsolateT> + UndefinedValue,
        Tagged<FixedArray>: Handle_2<IsolateT, FixedArray>,
    {
        let capacity: u32;
        if matches!(capacity_option, MinimumCapacity::USE_CUSTOM_MINIMUM_CAPACITY) {
            capacity = at_least_space_for;
            if capacity > MAX_CAPACITY {
                return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
            }
        } else {
            // Max |at_least_space_for| value that's about to make the table capacity
            // exceed the HashTable::MAX_CAPACITY_2.
            let max_at_least_space_for = MAX_CAPACITY * 2 / 3;
            if at_least_space_for > max_at_least_space_for {
                return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
            }
            capacity = HashTableBase::compute_capacity(at_least_space_for);
        }
        MaybeHandle::from_handle::<EphemeronHashTable>(Self::new_internal_2::<IsolateT, T>(
            isolate, capacity, allocation,
        ))
    }

    pub unsafe fn new_internal_2<IsolateT: Copy, T: Copy>(
        isolate: *mut IsolateT,
        capacity: u32,
        allocation: AllocationType,
    ) -> Handle<EphemeronHashTable>
    where
        IsolateT: Factory<T> + RootsTable,
        FactoryBase<T>: AllocateRawArray + factory_base::Isolate<IsolateT> + UndefinedValue,
        Tagged<FixedArray>: Handle_2<IsolateT, FixedArray>,
    {
        let factory = <IsolateT as Factory<T>>::factory(isolate);
        let length =
            Self::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(InternalIndex::new(capacity as usize));
        let array = FactoryBase::<T>::new_fixed_array_with_map::<IsolateT>(
            factory as *mut FactoryBase<T>,
            DirectHandle::<Map>::from_handle(EphemeronHashTable::get_map(<IsolateT as RootsTable>::roots_table(
                isolate,
            ))),
            length as u32,
            allocation,
        );
        let table = cast::<Handle<FixedArray>, Handle<EphemeronHashTable>, EphemeronHashTable, FixedArray>(array);
        let raw_table = table.deref();
        HashTableBase::set_number_of_elements(raw_table.arrow() as *mut HashTableBase, 0);
        HashTableBase::set_number_of_deleted_elements(raw_table.arrow() as *mut HashTableBase, 0);
        Self::set_capacity(raw_table.arrow() as *mut Self, capacity);
        table
    }
}

impl<T: Copy, U: Copy> TryNew<T, CompilationCacheTable, U> for HashTable<CompilationCacheTable, CompilationCacheShape>
where
    T: Factory<U> + RootsTable,
    FactoryBase<U>: AllocateRawArray + factory_base::Isolate<T> + UndefinedValue,
    Tagged<FixedArray>: Handle_2<T, FixedArray>,
{
    #[inline(always)]
    unsafe fn try_new(
        isolate: *mut T,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> MaybeHandle<CompilationCacheTable> {
        HashTable::<CompilationCacheTable, CompilationCacheShape>::try_new::<
            T,
            { MAX_CAPACITY },
            U,
            HashTable<CompilationCacheTable, CompilationCacheShape>,
        >(isolate, at_least_space_for, allocation, capacity_option)
    }
}

impl<T: Copy, U: Copy> TryNew<T, GlobalDictionary, U> for HashTable<GlobalDictionary, GlobalDictionaryShape>
where
    T: Factory<U> + RootsTable,
    FactoryBase<U>: AllocateRawArray + factory_base::Isolate<T> + UndefinedValue,
    Tagged<FixedArray>: Handle_2<T, FixedArray>,
{
    #[inline(always)]
    unsafe fn try_new(
        isolate: *mut T,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> MaybeHandle<GlobalDictionary> {
        HashTable::<GlobalDictionary, GlobalDictionaryShape>::try_new::<T, { MAX_CAPACITY_2 }, U, GlobalDictionary>(
            isolate,
            at_least_space_for,
            allocation,
            capacity_option,
        )
    }
}

impl<T: Copy, U: Copy> TryNew<T, NameDictionary, U> for HashTable<NameDictionary, NameDictionaryShape>
where
    T: Factory<U> + RootsTable,
    FactoryBase<U>: AllocateRawArray + factory_base::Isolate<T> + UndefinedValue,
    Tagged<FixedArray>: Handle_2<T, FixedArray>,
{
    #[inline(always)]
    unsafe fn try_new(
        isolate: *mut T,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> MaybeHandle<NameDictionary> {
        HashTable::<NameDictionary, NameDictionaryShape>::try_new::<T, { MAX_CAPACITY }, U, NameDictionary>(
            isolate,
            at_least_space_for,
            allocation,
            capacity_option,
        )
    }
}

impl<T: Copy, U: Copy> TryNew<T, NameToIndexHashTable, U> for HashTable<NameToIndexHashTable, NameToIndexShape>
where
    T: Factory<U> + RootsTable,
    FactoryBase<U>: AllocateRawArray + factory_base::Isolate<T> + UndefinedValue,
    Tagged<FixedArray>: Handle_2<T, FixedArray>,
{
    #[inline(always)]
    unsafe fn try_new(
        isolate: *mut T,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> MaybeHandle<NameToIndexHashTable> {
        HashTable::<NameToIndexHashTable, NameToIndexShape>::try_new::<T, { MAX_CAPACITY }, U, NameToIndexHashTable>(
            isolate,
            at_least_space_for,
            allocation,
            capacity_option,
        )
    }
}

impl<T: Copy, U: Copy> TryNew<T, NumberDictionary, U> for HashTable<NumberDictionary, NumberDictionaryShape>
where
    T: Factory<U> + RootsTable,
    FactoryBase<U>: AllocateRawArray + factory_base::Isolate<T> + UndefinedValue,
    Tagged<FixedArray>: Handle_2<T, FixedArray>,
{
    #[inline(always)]
    unsafe fn try_new(
        isolate: *mut T,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> MaybeHandle<NumberDictionary> {
        HashTable::<NumberDictionary, NumberDictionaryShape>::try_new::<T, { MAX_CAPACITY }, U, NumberDictionary>(
            isolate,
            at_least_space_for,
            allocation,
            capacity_option,
        )
    }
}

impl<T: Copy, U: Copy> TryNew<T, ObjectHashSet, U> for HashTable<ObjectHashSet, ObjectHashSetShape>
where
    T: Factory<U> + RootsTable,
    FactoryBase<U>: AllocateRawArray + factory_base::Isolate<T> + UndefinedValue,
    Tagged<FixedArray>: Handle_2<T, FixedArray>,
{
    #[inline(always)]
    unsafe fn try_new(
        isolate: *mut T,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> MaybeHandle<ObjectHashSet> {
        HashTable::<ObjectHashSet, ObjectHashSetShape>::try_new::<
            T,
            { MAX_CAPACITY_2 },
            U,
            HashTable<ObjectHashSet, ObjectHashSetShape>,
        >(isolate, at_least_space_for, allocation, capacity_option)
    }
}

impl<T: Copy, U: Copy> TryNew<T, ObjectHashTable, U> for HashTable<ObjectHashTable, ObjectHashTableShape>
where
    T: Factory<U> + RootsTable,
    FactoryBase<U>: AllocateRawArray + factory_base::Isolate<T> + UndefinedValue,
    Tagged<FixedArray>: Handle_2<T, FixedArray>,
{
    #[inline(always)]
    unsafe fn try_new(
        isolate: *mut T,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> MaybeHandle<ObjectHashTable> {
        HashTable::<ObjectHashTable, ObjectHashTableShape>::try_new::<
            T,
            { MAX_CAPACITY },
            U,
            HashTable<ObjectHashTable, ObjectHashTableShape>,
        >(isolate, at_least_space_for, allocation, capacity_option)
    }
}

impl<T: Copy, U: Copy> TryNew<T, ObjectTwoHashTable, U> for HashTable<ObjectTwoHashTable, ObjectMultiHashTableShape>
where
    T: Factory<U> + RootsTable,
    FactoryBase<U>: AllocateRawArray + factory_base::Isolate<T> + UndefinedValue,
    Tagged<FixedArray>: Handle_2<T, FixedArray>,
{
    #[inline(always)]
    unsafe fn try_new(
        isolate: *mut T,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> MaybeHandle<ObjectTwoHashTable> {
        HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::try_new::<
            T,
            { MAX_CAPACITY },
            U,
            HashTable<ObjectTwoHashTable, ObjectMultiHashTableShape>,
        >(isolate, at_least_space_for, allocation, capacity_option)
    }
}

impl<T: Copy, U: Copy> TryNew<T, RegisteredSymbolTable, U>
    for HashTable<RegisteredSymbolTable, RegisteredSymbolTableShape>
where
    T: Factory<U> + RootsTable,
    FactoryBase<U>: AllocateRawArray + factory_base::Isolate<T> + UndefinedValue,
    Tagged<FixedArray>: Handle_2<T, FixedArray>,
{
    #[inline(always)]
    unsafe fn try_new(
        isolate: *mut T,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> MaybeHandle<RegisteredSymbolTable> {
        HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::try_new::<
            T,
            { MAX_CAPACITY },
            U,
            RegisteredSymbolTable,
        >(isolate, at_least_space_for, allocation, capacity_option)
    }
}

impl<T: Copy, U: Copy> TryNew<T, SimpleNameDictionary, U> for HashTable<SimpleNameDictionary, SimpleNameDictionaryShape>
where
    T: Factory<U> + RootsTable,
    FactoryBase<U>: AllocateRawArray + factory_base::Isolate<T> + UndefinedValue,
    Tagged<FixedArray>: Handle_2<T, FixedArray>,
{
    #[inline(always)]
    unsafe fn try_new(
        isolate: *mut T,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> MaybeHandle<SimpleNameDictionary> {
        HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::try_new::<
            T,
            { MAX_CAPACITY },
            U,
            SimpleNameDictionary,
        >(isolate, at_least_space_for, allocation, capacity_option)
    }
}

impl<T: Copy, U: Copy> TryNew<T, SimpleNumberDictionary, U>
    for HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape>
where
    T: Factory<U> + RootsTable,
    FactoryBase<U>: AllocateRawArray + factory_base::Isolate<T> + UndefinedValue,
    Tagged<FixedArray>: Handle_2<T, FixedArray>,
{
    #[inline(always)]
    unsafe fn try_new(
        isolate: *mut T,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> MaybeHandle<SimpleNumberDictionary> {
        HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::try_new::<
            T,
            { MAX_CAPACITY },
            U,
            SimpleNumberDictionary,
        >(isolate, at_least_space_for, allocation, capacity_option)
    }
}

impl<T: Copy, U: Copy> TryNew<T, StringSet, U> for HashTable<StringSet, StringSetShape>
where
    T: Factory<U> + RootsTable,
    FactoryBase<U>: AllocateRawArray + factory_base::Isolate<T> + UndefinedValue,
    Tagged<FixedArray>: Handle_2<T, FixedArray>,
{
    #[inline(always)]
    unsafe fn try_new(
        isolate: *mut T,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> MaybeHandle<StringSet> {
        HashTable::<StringSet, StringSetShape>::try_new::<T, { MAX_CAPACITY_2 }, U, HashTable<StringSet, StringSetShape>>(
            isolate,
            at_least_space_for,
            allocation,
            capacity_option,
        )
    }
}

impl<IsolateT: Copy, T: Copy> TryNew<IsolateT, EphemeronHashTable, T>
    for HashTable<EphemeronHashTable, EphemeronHashTableShape>
where
    IsolateT: Factory<T> + RootsTable,
    FactoryBase<T>: AllocateRawArray + factory_base::Isolate<IsolateT> + UndefinedValue,
    Tagged<FixedArray>: Handle_2<IsolateT, FixedArray>,
{
    #[inline(always)]
    unsafe fn try_new(
        isolate: *mut IsolateT,
        at_least_space_for: u32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> MaybeHandle<EphemeronHashTable> {
        HashTable::<EphemeronHashTable, EphemeronHashTableShape>::try_new_2::<IsolateT, T>(
            isolate,
            at_least_space_for,
            allocation,
            capacity_option,
        )
    }
}

pub trait Rehash<Derived>: Sized {
    unsafe fn rehash(this: *mut Self, new_table: Tagged<Derived>);
}

impl HashTable<EphemeronHashTable, EphemeronHashTableShape> {
    pub unsafe fn rehash_with_new_table_ephemeron_hash_table(this: *mut Self, new_table: Tagged<EphemeronHashTable>) {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::get_write_barrier_mode(&raw mut mode, new_table.arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        // Copy prefix to new array.
        for i in HashTableBase::PREFIX_START_INDEX..ELEMENTS_START_INDEX {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                new_table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                <TaggedArrayBase<FixedArray, Object>>::get(&raw const (*this).base.base.base, i as u32),
                WriteBarrierModeScope::deref(&raw mut mode),
            );
        }
        // Rehash the elements.
        let roots = get_read_only_roots();
        let mut range = HashTableBase::iterate_entries(this as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                let from_index = Self::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(i) as u32;
                let k = <TaggedArrayBase<FixedArray, Object>>::get(&raw const (*this).base.base.base, from_index);
                if !Self::is_key(roots, k) {
                    break 'next;
                }
                let hash = ObjectHashTableShapeBase::hash_for_object(roots, k);
                let insertion_index = Self::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(
                    Self::find_insertion_entry_read_only_roots(new_table.arrow() as *mut Self, roots, hash),
                ) as u32;
                EphemeronHashTable::set_key_with_mode(
                    new_table.arrow(),
                    insertion_index as i32,
                    <TaggedArrayBase<FixedArray, Object>>::get(&raw const (*this).base.base.base, from_index),
                    WriteBarrierModeScope::deref(&raw mut mode),
                );
                for j in 1..ObjectHashTableShapeBase::ENTRY_SIZE {
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        new_table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        insertion_index.wrapping_add(j as u32),
                        <TaggedArrayBase<FixedArray, Object>>::get(
                            &raw const (*this).base.base.base,
                            from_index.wrapping_add(j as u32),
                        ),
                        WriteBarrierModeScope::deref(&raw mut mode),
                    );
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        HashTableBase::set_number_of_elements(
            new_table.arrow() as *mut HashTableBase,
            HashTableBase::number_of_elements(this as *const HashTableBase) as i32,
        );
        HashTableBase::set_number_of_deleted_elements(new_table.arrow() as *mut HashTableBase, 0);
    }

    pub unsafe fn swap_ephemeron_hash_table(
        this: *mut Self,
        entry1: InternalIndex,
        entry2: InternalIndex,
        mode: WriteBarrierMode,
    ) {
        let index1 = Self::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(entry1);
        let index2 = Self::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(entry2);
        let mut temp = rt::room!([TaggedObject; 2]);
        rt::construct_array(&raw mut temp as *mut TaggedObject, rt::len(&raw const temp), |e_1| {
            *e_1 = TaggedObject::new()
        });
        let self_ = this as *mut EphemeronHashTable;
        for j in 0..ObjectHashTableShapeBase::ENTRY_SIZE {
            *(&raw mut temp as *mut TaggedObject).offset(j as isize) = <TaggedArrayBase<FixedArray, Object>>::get(
                &raw const (*this).base.base.base,
                index1.wrapping_add(j) as u32,
            );
        }
        EphemeronHashTable::set_key_with_mode(
            self_,
            index1,
            <TaggedArrayBase<FixedArray, Object>>::get(&raw const (*this).base.base.base, index2 as u32),
            mode,
        );
        for j in 1..ObjectHashTableShapeBase::ENTRY_SIZE {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                &raw mut (*this).base.base.base,
                index1.wrapping_add(j) as u32,
                <TaggedArrayBase<FixedArray, Object>>::get(
                    &raw const (*this).base.base.base,
                    index2.wrapping_add(j) as u32,
                ),
                mode,
            );
        }
        EphemeronHashTable::set_key_with_mode(self_, index2, temp[0], mode);
        for j in 1..ObjectHashTableShapeBase::ENTRY_SIZE {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                &raw mut (*this).base.base.base,
                index2.wrapping_add(j) as u32,
                *(&raw mut temp as *mut TaggedObject).offset(j as isize),
                mode,
            );
        }
    }

    pub unsafe fn rehash_ephemeron_hash_table(this: *mut Self) {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::get_write_barrier_mode(&raw mut mode, &raw mut (*this).base.base.base.base.base, no_gc);
        let _mode = rt::guard(&raw mut mode);
        let roots = ReadOnlyHeap::early_get_read_only_roots(TaggedHeapObject::from_heap_object(
            &raw const (*this).base.base.base.base.base,
        ));
        let capacity = HashTableBase::capacity(this as *const HashTableBase);
        let mut done = false;
        let mut probe: i32 = 1;
        while !done {
            // All elements at entries given by one of the first _probe_ probes
            // are placed correctly. Other elements might need to be moved.
            done = true;
            // {current} is advanced manually below, when appropriate.
            let mut current = InternalIndex::new(0);
            while current.raw_value() < capacity as usize {
                let current_key = Self::key_at(this, current);
                if !Self::is_key_early_read_only_roots(roots, current_key) {
                    InternalIndex::inc(&raw mut current); // Advance to next entry.
                    continue;
                }
                let target =
                    Self::entry_for_probe::<ObjectHashTableShapeBase>(this, roots.base, current_key, probe, current);
                if current.eq(target) {
                    InternalIndex::inc(&raw mut current); // Advance to next entry.
                    continue;
                }
                let target_key = Self::key_at(this, target);
                if !Self::is_key_early_read_only_roots(roots, target_key)
                    || Self::entry_for_probe::<ObjectHashTableShapeBase>(this, roots.base, target_key, probe, target)
                        .ne(target)
                {
                    // Put the current element into the correct position.
                    Self::swap_ephemeron_hash_table(this, current, target, WriteBarrierModeScope::deref(&raw mut mode));
                    // The other element will be processed on the next iteration,
                    // so don't advance {current} here!
                } else {
                    // The place for the current element is occupied. Leave the element
                    // for the next probe.
                    done = false;
                    InternalIndex::inc(&raw mut current); // Advance to next entry.
                }
            }
            probe = probe.wrapping_add(1);
        }
        // Wipe deleted entries.
        let the_hole = <Tagged<TheHole>>::from_tagged_read_only(roots.base.the_hole_value());
        let undefined = roots.base.undefined_value().base.base;
        let self_ = this as *mut EphemeronHashTable;
        let mut range = InternalIndexRange::new(capacity as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let mut current = InternalIndex::deref(&raw mut begin);
            if Self::key_at(this, current).base.eq(the_hole.base.base) {
                EphemeronHashTable::set_key_with_mode(
                    self_,
                    Self::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(current) + ENTRY_KEY_INDEX,
                    TaggedObject::from_tagged_impl(undefined.base),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
            }
            InternalIndex::inc(&raw mut begin);
        }
        HashTableBase::set_number_of_deleted_elements(this as *mut HashTableBase, 0);
    }
}

impl Rehash<CompilationCacheTable> for HashTable<CompilationCacheTable, CompilationCacheShape> {
    #[inline(always)]
    unsafe fn rehash(this: *mut Self, new_table: Tagged<CompilationCacheTable>) {
        HashTable::<CompilationCacheTable, CompilationCacheShape>::rehash_with_new_table::<
            { HashTable::<CompilationCacheTable, CompilationCacheShape>::ELEMENTS_START_INDEX },
            CompilationCacheShape,
            { CompilationCacheShape::ENTRY_SIZE },
        >(this, new_table)
    }
}

impl Rehash<GlobalDictionary> for HashTable<GlobalDictionary, GlobalDictionaryShape> {
    #[inline(always)]
    unsafe fn rehash(this: *mut Self, new_table: Tagged<GlobalDictionary>) {
        HashTable::<GlobalDictionary, GlobalDictionaryShape>::rehash_with_new_table::<
            { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
            GlobalDictionaryShape,
            { GlobalDictionaryShape::ENTRY_SIZE },
        >(this, new_table)
    }
}

impl Rehash<NameDictionary> for HashTable<NameDictionary, NameDictionaryShape> {
    #[inline(always)]
    unsafe fn rehash(this: *mut Self, new_table: Tagged<NameDictionary>) {
        HashTable::<NameDictionary, NameDictionaryShape>::rehash_with_new_table::<
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            BaseNameDictionaryShape,
            { NameDictionaryShape::ENTRY_SIZE },
        >(this, new_table)
    }
}

impl Rehash<NameToIndexHashTable> for HashTable<NameToIndexHashTable, NameToIndexShape> {
    #[inline(always)]
    unsafe fn rehash(this: *mut Self, new_table: Tagged<NameToIndexHashTable>) {
        HashTable::<NameToIndexHashTable, NameToIndexShape>::rehash_with_new_table::<
            { HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX },
            NameToIndexShape,
            { NameToIndexShape::ENTRY_SIZE },
        >(this, new_table)
    }
}

impl Rehash<NumberDictionary> for HashTable<NumberDictionary, NumberDictionaryShape> {
    #[inline(always)]
    unsafe fn rehash(this: *mut Self, new_table: Tagged<NumberDictionary>) {
        HashTable::<NumberDictionary, NumberDictionaryShape>::rehash_with_new_table::<
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            NumberDictionaryBaseShape,
            { NumberDictionaryShape::ENTRY_SIZE },
        >(this, new_table)
    }
}

impl Rehash<ObjectHashSet> for HashTable<ObjectHashSet, ObjectHashSetShape> {
    #[inline(always)]
    unsafe fn rehash(this: *mut Self, new_table: Tagged<ObjectHashSet>) {
        HashTable::<ObjectHashSet, ObjectHashSetShape>::rehash_with_new_table::<
            { HashTable::<ObjectHashSet, ObjectHashSetShape>::ELEMENTS_START_INDEX },
            ObjectHashTableShapeBase,
            { ObjectHashSetShape::ENTRY_SIZE },
        >(this, new_table)
    }
}

impl Rehash<ObjectHashTable> for HashTable<ObjectHashTable, ObjectHashTableShape> {
    #[inline(always)]
    unsafe fn rehash(this: *mut Self, new_table: Tagged<ObjectHashTable>) {
        HashTable::<ObjectHashTable, ObjectHashTableShape>::rehash_with_new_table::<
            { ELEMENTS_START_INDEX },
            ObjectHashTableShapeBase,
            { ObjectHashTableShapeBase::ENTRY_SIZE },
        >(this, new_table)
    }
}

impl Rehash<ObjectTwoHashTable> for HashTable<ObjectTwoHashTable, ObjectMultiHashTableShape> {
    #[inline(always)]
    unsafe fn rehash(this: *mut Self, new_table: Tagged<ObjectTwoHashTable>) {
        HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::rehash_with_new_table::<
            { ELEMENTS_START_INDEX },
            ObjectHashTableShapeBase,
            { ObjectMultiHashTableShape::ENTRY_SIZE },
        >(this, new_table)
    }
}

impl Rehash<RegisteredSymbolTable> for HashTable<RegisteredSymbolTable, RegisteredSymbolTableShape> {
    #[inline(always)]
    unsafe fn rehash(this: *mut Self, new_table: Tagged<RegisteredSymbolTable>) {
        HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::rehash_with_new_table::<
            { HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::ELEMENTS_START_INDEX },
            RegisteredSymbolTableShape,
            { RegisteredSymbolTableShape::ENTRY_SIZE },
        >(this, new_table)
    }
}

impl Rehash<SimpleNameDictionary> for HashTable<SimpleNameDictionary, SimpleNameDictionaryShape> {
    #[inline(always)]
    unsafe fn rehash(this: *mut Self, new_table: Tagged<SimpleNameDictionary>) {
        HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::rehash_with_new_table::<
            { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ELEMENTS_START_INDEX },
            BaseNameDictionaryShape,
            { SimpleNameDictionaryShape::ENTRY_SIZE },
        >(this, new_table)
    }
}

impl Rehash<SimpleNumberDictionary> for HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape> {
    #[inline(always)]
    unsafe fn rehash(this: *mut Self, new_table: Tagged<SimpleNumberDictionary>) {
        HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::rehash_with_new_table::<
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX },
            NumberDictionaryBaseShape,
            { SimpleNumberDictionaryShape::ENTRY_SIZE },
        >(this, new_table)
    }
}

impl Rehash<StringSet> for HashTable<StringSet, StringSetShape> {
    #[inline(always)]
    unsafe fn rehash(this: *mut Self, new_table: Tagged<StringSet>) {
        HashTable::<StringSet, StringSetShape>::rehash_with_new_table::<
            { HashTable::<StringSet, StringSetShape>::ELEMENTS_START_INDEX },
            StringSetShape,
            { StringSetShape::ENTRY_SIZE },
        >(this, new_table)
    }
}

impl Rehash<EphemeronHashTable> for HashTable<EphemeronHashTable, EphemeronHashTableShape> {
    #[inline(always)]
    unsafe fn rehash(this: *mut Self, new_table: Tagged<EphemeronHashTable>) {
        HashTable::<EphemeronHashTable, EphemeronHashTableShape>::rehash_with_new_table_ephemeron_hash_table(
            this, new_table,
        )
    }
}

pub trait Swap: Sized {
    unsafe fn swap(this: *mut Self, entry1: InternalIndex, entry2: InternalIndex, mode: WriteBarrierMode);
}

impl Swap for HashTable<CompilationCacheTable, CompilationCacheShape> {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, entry1: InternalIndex, entry2: InternalIndex, mode: WriteBarrierMode) {
        HashTable::<CompilationCacheTable, CompilationCacheShape>::swap::<
            { HashTable::<CompilationCacheTable, CompilationCacheShape>::ENTRY_SIZE },
            { HashTable::<CompilationCacheTable, CompilationCacheShape>::ELEMENTS_START_INDEX },
            3,
            { CompilationCacheShape::ENTRY_SIZE },
        >(this, entry1, entry2, mode)
    }
}

impl Swap for HashTable<NameDictionary, NameDictionaryShape> {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, entry1: InternalIndex, entry2: InternalIndex, mode: WriteBarrierMode) {
        HashTable::<NameDictionary, NameDictionaryShape>::swap::<
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            3,
            { NameDictionaryShape::ENTRY_SIZE },
        >(this, entry1, entry2, mode)
    }
}

impl Swap for HashTable<NameToIndexHashTable, NameToIndexShape> {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, entry1: InternalIndex, entry2: InternalIndex, mode: WriteBarrierMode) {
        HashTable::<NameToIndexHashTable, NameToIndexShape>::swap::<
            { HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE },
            { HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX },
            2,
            { NameToIndexShape::ENTRY_SIZE },
        >(this, entry1, entry2, mode)
    }
}

impl Swap for HashTable<NumberDictionary, NumberDictionaryShape> {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, entry1: InternalIndex, entry2: InternalIndex, mode: WriteBarrierMode) {
        HashTable::<NumberDictionary, NumberDictionaryShape>::swap::<
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            3,
            { NumberDictionaryShape::ENTRY_SIZE },
        >(this, entry1, entry2, mode)
    }
}

impl Swap for HashTable<ObjectHashTable, ObjectHashTableShape> {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, entry1: InternalIndex, entry2: InternalIndex, mode: WriteBarrierMode) {
        HashTable::<ObjectHashTable, ObjectHashTableShape>::swap::<
            { ENTRY_SIZE },
            { ELEMENTS_START_INDEX },
            2,
            { ObjectHashTableShapeBase::ENTRY_SIZE },
        >(this, entry1, entry2, mode)
    }
}

impl Swap for HashTable<ObjectTwoHashTable, ObjectMultiHashTableShape> {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, entry1: InternalIndex, entry2: InternalIndex, mode: WriteBarrierMode) {
        HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::swap::<
            { HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::ENTRY_SIZE },
            { ELEMENTS_START_INDEX },
            3,
            { ObjectMultiHashTableShape::ENTRY_SIZE },
        >(this, entry1, entry2, mode)
    }
}

impl Swap for HashTable<RegisteredSymbolTable, RegisteredSymbolTableShape> {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, entry1: InternalIndex, entry2: InternalIndex, mode: WriteBarrierMode) {
        HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::swap::<
            { HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::ENTRY_SIZE },
            { HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::ELEMENTS_START_INDEX },
            2,
            { RegisteredSymbolTableShape::ENTRY_SIZE },
        >(this, entry1, entry2, mode)
    }
}

impl Swap for HashTable<SimpleNameDictionary, SimpleNameDictionaryShape> {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, entry1: InternalIndex, entry2: InternalIndex, mode: WriteBarrierMode) {
        HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::swap::<
            { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ELEMENTS_START_INDEX },
            2,
            { SimpleNameDictionaryShape::ENTRY_SIZE },
        >(this, entry1, entry2, mode)
    }
}

impl Swap for HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape> {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, entry1: InternalIndex, entry2: InternalIndex, mode: WriteBarrierMode) {
        HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::swap::<
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX },
            2,
            { SimpleNumberDictionaryShape::ENTRY_SIZE },
        >(this, entry1, entry2, mode)
    }
}

impl Swap for HashTable<GlobalDictionary, GlobalDictionaryShape> {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, entry1: InternalIndex, entry2: InternalIndex, mode: WriteBarrierMode) {
        HashTable::<GlobalDictionary, GlobalDictionaryShape>::swap_internal_index::<
            { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE },
            { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
            { GlobalDictionaryShape::ENTRY_SIZE },
        >(this, entry1, entry2, mode)
    }
}

impl Swap for HashTable<ObjectHashSet, ObjectHashSetShape> {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, entry1: InternalIndex, entry2: InternalIndex, mode: WriteBarrierMode) {
        HashTable::<ObjectHashSet, ObjectHashSetShape>::swap_internal_index::<
            { HashTable::<ObjectHashSet, ObjectHashSetShape>::ENTRY_SIZE },
            { HashTable::<ObjectHashSet, ObjectHashSetShape>::ELEMENTS_START_INDEX },
            { ObjectHashSetShape::ENTRY_SIZE },
        >(this, entry1, entry2, mode)
    }
}

impl Swap for HashTable<StringSet, StringSetShape> {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, entry1: InternalIndex, entry2: InternalIndex, mode: WriteBarrierMode) {
        HashTable::<StringSet, StringSetShape>::swap_internal_index::<
            { HashTable::<StringSet, StringSetShape>::ENTRY_SIZE },
            { HashTable::<StringSet, StringSetShape>::ELEMENTS_START_INDEX },
            { StringSetShape::ENTRY_SIZE },
        >(this, entry1, entry2, mode)
    }
}

pub trait Shrink<T>: Sized {
    unsafe fn shrink(isolate: *mut Isolate, table: T, additional_capacity: i32) -> T;
}

impl<Derived: Copy, ShapeT: Copy> Shrink<DirectHandle<Derived>> for HashTable<Derived, ShapeT>
where
    Self: TryNew<Isolate, Derived, factory::Factory> + Rehash<Derived>,
{
    #[inline(always)]
    unsafe fn shrink(
        isolate: *mut Isolate,
        table: DirectHandle<Derived>,
        additional_capacity: i32,
    ) -> DirectHandle<Derived> {
        HashTable::<Derived, ShapeT>::shrink_direct_handle(isolate, table, additional_capacity)
    }
}

impl<Derived: Copy, ShapeT: Copy> Shrink<Handle<Derived>> for HashTable<Derived, ShapeT>
where
    Self: TryNew<Isolate, Derived, factory::Factory> + Rehash<Derived>,
{
    #[inline(always)]
    unsafe fn shrink(isolate: *mut Isolate, table: Handle<Derived>, additional_capacity: i32) -> Handle<Derived> {
        HashTable::<Derived, ShapeT>::shrink(isolate, table, additional_capacity)
    }
}

impl GlobalDictionary {
    pub unsafe fn try_find_property_cell_for_concurrent_lookup_iterator(
        this: *mut Self,
        isolate: *mut Isolate,
        name: DirectHandle<Name>,
        tag: RelaxedLoadTag,
    ) -> optional<Tagged<PropertyCell>> {
        // This reimplements HashTable::FindEntry for use in a concurrent setting.
        // 1) Atomic loads.
        // 2) is_pending_allocation checks.
        // 3) Return the PropertyCell value instead of the InternalIndex to avoid a
        //   repeated load (unsafe with concurrent modifications).

        let roots = roots::ReadOnlyRoots::from_isolate(isolate);
        let hash = BaseNameDictionaryShape::hash(roots, name) as i32;
        let capacity = HashTableBase::capacity(&raw const (*this).base.base.base.base);
        let mut count: u32 = 1;
        let undefined = TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base);
        let the_hole = TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base);
        // ensure_capacity will guarantee the hash table is never full.
        let mut entry = HashTable::<Self, GlobalDictionaryShape>::first_probe::<
            { DO_HASH_SPREADING },
            { dictionary::HASH_BITS },
        >(hash as u32, capacity);
        loop {
            'next: {
                let element = HashTable::<Self, GlobalDictionaryShape>::key_at_with_tag(
                    &raw mut (*this).base.base.base,
                    entry,
                    RELAXED_LOAD,
                );
                if Heap::is_pending_allocation_object(Isolate::heap(isolate), element) {
                    return optional::new();
                }
                if element.base.eq(undefined.base) {
                    return optional::new();
                }
                if GlobalDictionaryShape::MATCH_NEEDS_HOLE_CHECK && element.base.eq(the_hole.base) {
                    break 'next;
                }
                if !GlobalDictionaryShape::is_match(name, element) {
                    break 'next;
                }
                check!(is_property_cell(element), c"IsPropertyCell(element)");
                return optional::from_v(cast::<TaggedObject, Tagged<PropertyCell>, PropertyCell, Object>(element));
            }
            entry = HashTableBase::next_probe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }
}

impl StringSet {
    pub unsafe fn make(isolate: *mut Isolate) -> Handle<Self> {
        HashTable::<Self, StringSetShape>::make(
            isolate,
            0,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        )
    }

    pub unsafe fn add(isolate: *mut Isolate, mut stringset: Handle<Self>, name: DirectHandle<String>) -> Handle<Self> {
        if !Self::has(stringset.arrow().arrow(), isolate, name) {
            stringset = HashTable::<Self, StringSetShape>::ensure_capacity::<Isolate>(
                isolate,
                stringset,
                1,
                AllocationType::Young,
            );
            let hash = StringSetShape::hash(roots::ReadOnlyRoots::from_isolate(isolate), name.deref());
            let entry = HashTable::<Self, StringSetShape>::find_insertion_entry(
                stringset.arrow().arrow() as *mut HashTable<Self, StringSetShape>,
                isolate,
                hash,
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                stringset.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                HashTable::<Self, StringSetShape>::entry_to_index_2::<
                    { HashTable::<Self, StringSetShape>::ENTRY_SIZE },
                    { HashTable::<Self, StringSetShape>::ELEMENTS_START_INDEX },
                >(entry) as u32,
                TaggedObject::from_tagged_impl(name.deref().base.base),
                DEFAULT_MODE,
            );
            HashTableBase::element_added(stringset.arrow().arrow() as *mut HashTableBase);
        }
        stringset
    }

    pub unsafe fn has(this: *mut Self, isolate: *mut Isolate, name: DirectHandle<String>) -> bool {
        HashTable::<Self, StringSetShape>::find_entry::<
            Tagged<String>,
            { StringSetShape::MATCH_NEEDS_HOLE_CHECK },
            StringSetShape,
            StringSetShape,
        >(this as *mut HashTable<Self, StringSetShape>, isolate, name.deref())
        .is_found()
    }
}

impl RegisteredSymbolTable {
    pub unsafe fn add(
        isolate: *mut Isolate,
        mut table: Handle<Self>,
        key: DirectHandle<String>,
        symbol: DirectHandle<Symbol>,
    ) -> Handle<Self> {
        // Validate that the key is absent.
        table = HashTable::<Self, RegisteredSymbolTableShape>::ensure_capacity::<Isolate>(
            isolate,
            table,
            1,
            AllocationType::Young,
        );
        let hash = RegisteredSymbolTableShape::hash(roots::ReadOnlyRoots::from_isolate(isolate), key);
        let entry = HashTable::<Self, RegisteredSymbolTableShape>::find_insertion_entry(
            table.arrow().arrow() as *mut HashTable<Self, RegisteredSymbolTableShape>,
            isolate,
            hash,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            table.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            HashTable::<Self, RegisteredSymbolTableShape>::entry_to_index::<
                { HashTable::<Self, RegisteredSymbolTableShape>::ENTRY_SIZE },
                { HashTable::<Self, RegisteredSymbolTableShape>::ELEMENTS_START_INDEX },
            >(entry) as u32,
            TaggedObject::from_tagged_impl(key.deref().base.base),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            table.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            Self::entry_to_value_index(entry) as u32,
            TaggedObject::from_tagged_impl(symbol.deref().base.base),
            DEFAULT_MODE,
        );
        HashTableBase::element_added(table.arrow().arrow() as *mut HashTableBase);
        table
    }
}

impl<Derived: Copy, Shape: Copy> BaseNameDictionary<Derived, Shape> {
    /// Creates a new dictionary.
    pub unsafe fn make<IsolateT: Copy, const N: i32>(
        isolate: *mut IsolateT,
        at_least_space_for: i32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle<Derived>
    where
        HashTable<Derived, Shape>: Make<IsolateT, Derived>,
    {
        let dict = <HashTable<Derived, Shape> as Make<IsolateT, Derived>>::make(
            isolate,
            at_least_space_for as u32,
            allocation,
            capacity_option,
        );
        Self::set_hash::<N>(dict.arrow().arrow() as *mut Self, PropertyArray::NO_HASH_SENTINEL);
        Self::set_next_enumeration_index(dict.arrow().arrow() as *mut Self, PropertyDetails::INITIAL_INDEX);
        dict
    }

    /// Allocate the next enumeration index. Possibly updates all enumeration
    /// indices in the table.
    pub unsafe fn next_enumeration_index_with_isolate<
        T: Copy,
        U: Copy,
        V: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
    >(
        isolate: *mut Isolate,
        dictionary: DirectHandle<Derived>,
    ) -> i32
    where
        HashTable<Derived, Shape>: EntryToIndex,
        T: Unwrap,
        Dictionary<Derived, Shape>: DetailsAt,
        U: DetailsAtPut<Derived, V, N, M, K>,
    {
        let mut index = Self::next_enumeration_index(dictionary.arrow().arrow().arrow() as *mut Self);
        // Check whether the next enumeration index is valid.
        if !PropertyDetails::is_valid_index(index) {
            // If not, we generate new indices for the properties.
            let iteration_order = Self::iteration_indices::<T>(isolate, dictionary);
            let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                iteration_order.arrow().arrow().arrow() as *const FixedArrayBase,
            ));
            // Iterate over the dictionary using the enumeration order and update
            // the dictionary with new enumeration indices.
            for i in 0..length {
                let internal_index = InternalIndex::new(Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                    iteration_order.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )) as usize);
                let enum_index = PropertyDetails::INITIAL_INDEX.wrapping_add(i as i32);
                let details = <Dictionary<Derived, Shape> as DetailsAt>::details_at(
                    dictionary.arrow().arrow().arrow() as *mut Dictionary<Derived, Shape>,
                    internal_index,
                );
                let new_details = details.set_index(enum_index);
                Dictionary::<Derived, Shape>::details_at_put::<U, V, N, M, K>(
                    dictionary.arrow().arrow().arrow() as *mut Dictionary<Derived, Shape>,
                    internal_index,
                    new_details,
                );
            }
            index = PropertyDetails::INITIAL_INDEX.wrapping_add(length as i32);
        }
        // Don't update the next enumeration index here, since we might be looking at
        // an immutable empty dictionary.
        index
    }

    pub unsafe fn add<T: Copy, U: Copy, V: Copy, const N: i32, const M: i32, const K: i32>(
        isolate: *mut Isolate,
        mut dictionary: DirectHandle<Derived>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        mut details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> MaybeDirectHandle<Derived>
    where
        HashTable<Derived, Shape>: EntryToIndex + TryNew<Isolate, Derived, factory::Factory> + Rehash<Derived>,
        T: Unwrap,
        Dictionary<Derived, Shape>: DetailsAt,
        U: DetailsAtPut<Derived, V, N, M, K>,
        Self: AddNoUpdateNextEnumerationIndex<Isolate, DirectHandle<Derived>>,
    {
        // Insert element at empty or deleted entry
        // Assign an enumeration index to the property and update
        // set_next_enumeration_index.
        let index = Self::next_enumeration_index_with_isolate::<T, U, V, N, M, K>(isolate, dictionary);
        if !PropertyDetails::can_set_index(index) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::TooManyProperties)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // If the dictionary needs to grow, use try_ensure_capacity to avoid a
        // fatal OOM crash in HashTable::New if the maximum table capacity would
        // be exceeded.  After this, the ensure_capacity inside Dictionary::Add
        // is a no-op.
        if !HashTable::<Derived, Shape>::has_sufficient_capacity_to_add(
            dictionary.arrow().arrow().arrow() as *mut HashTable<Derived, Shape>,
            1,
        ) {
            if !HashTable::<Derived, Shape>::try_ensure_capacity(isolate, dictionary, 1, AllocationType::Young)
                .to(&raw mut dictionary)
            {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_range_error(
                            Isolate::factory(isolate),
                            MessageTemplate::TooManyProperties,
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
        }
        details = details.set_index(index);
        dictionary = <Self as AddNoUpdateNextEnumerationIndex<Isolate, DirectHandle<Derived>>>::add_no_update_next_enumeration_index(isolate, dictionary, key, value, details, entry_out);
        // AddNoUpdateNextEnumerationIndex should not have reallocated the dictionary
        // since we ensured capacity above.
        // Update enumeration index here in order to avoid potential modification of
        // the canonical empty dictionary which lives in read only space.
        Self::set_next_enumeration_index(dictionary.arrow().arrow().arrow() as *mut Self, index.wrapping_add(1));
        MaybeDirectHandle::from_direct_handle(dictionary)
    }

    pub unsafe fn add_handle<T: Copy, U: Copy, V: Copy, const N: i32, const M: i32, const K: i32>(
        isolate: *mut Isolate,
        mut dictionary: Handle<Derived>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        mut details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> MaybeHandle<Derived>
    where
        HashTable<Derived, Shape>: EntryToIndex + TryNew<Isolate, Derived, factory::Factory> + Rehash<Derived>,
        T: Unwrap,
        Dictionary<Derived, Shape>: DetailsAt,
        U: DetailsAtPut<Derived, V, N, M, K>,
        Self: AddNoUpdateNextEnumerationIndex<Isolate, Handle<Derived>>,
    {
        // Insert element at empty or deleted entry
        // Assign an enumeration index to the property and update
        // set_next_enumeration_index.
        let index = Self::next_enumeration_index_with_isolate::<T, U, V, N, M, K>(
            isolate,
            DirectHandle::<Derived>::from_handle(dictionary),
        );
        if !PropertyDetails::can_set_index(index) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::TooManyProperties)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // If the dictionary needs to grow, use try_ensure_capacity to avoid a
        // fatal OOM crash in HashTable::New if the maximum table capacity would
        // be exceeded.  After this, the ensure_capacity inside Dictionary::Add
        // is a no-op.
        if !HashTable::<Derived, Shape>::has_sufficient_capacity_to_add(
            dictionary.arrow().arrow() as *mut HashTable<Derived, Shape>,
            1,
        ) {
            if !HashTable::<Derived, Shape>::try_ensure_capacity_handle(isolate, dictionary, 1, AllocationType::Young)
                .to(&raw mut dictionary)
            {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        factory::Factory::new_range_error(
                            Isolate::factory(isolate),
                            MessageTemplate::TooManyProperties,
                        )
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
        details = details.set_index(index);
        dictionary =
            <Self as AddNoUpdateNextEnumerationIndex<Isolate, Handle<Derived>>>::add_no_update_next_enumeration_index(
                isolate, dictionary, key, value, details, entry_out,
            );
        // AddNoUpdateNextEnumerationIndex should not have reallocated the dictionary
        // since we ensured capacity above.
        // Update enumeration index here in order to avoid potential modification of
        // the canonical empty dictionary which lives in read only space.
        Self::set_next_enumeration_index(dictionary.arrow().arrow() as *mut Self, index.wrapping_add(1));
        MaybeHandle::from_handle::<Derived>(dictionary)
    }

    /// Return the key indices sorted by its enumeration index.
    pub unsafe fn iteration_indices<T: Copy>(
        isolate: *mut Isolate,
        dictionary: DirectHandle<Derived>,
    ) -> DirectHandle<FixedArray>
    where
        HashTable<Derived, Shape>: EntryToIndex,
        T: Unwrap,
        Dictionary<Derived, Shape>: DetailsAt,
    {
        let array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<factory::Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            HashTableBase::number_of_elements(dictionary.arrow().arrow().arrow() as *const HashTableBase),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let roots = roots::ReadOnlyRoots::from_isolate(isolate);
        let mut array_size: i32 = 0;
        let raw_dictionary = dictionary.deref();
        let mut range = HashTableBase::iterate_entries(dictionary.arrow().arrow().arrow() as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                let mut k = TaggedObject::new();
                if !HashTable::<Derived, Shape>::to_key_read_only_roots::<T>(
                    raw_dictionary.arrow() as *mut HashTable<Derived, Shape>,
                    roots,
                    i,
                    &raw mut k,
                ) {
                    break 'next;
                }
                <TaggedArrayBase<FixedArray, Object>>::set(
                    array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    array_size as u32,
                    Smi::from_int(i.as_int()),
                );
                array_size = array_size.wrapping_add(1);
            }
            InternalIndex::inc(&raw mut begin);
        }
        // The global dictionary doesn't track its deletion count, so we may iterate
        // fewer entries than the count of elements claimed by the dictionary.
        let cmp = EnumIndexComparator::<Derived>::new(raw_dictionary);
        // Use AtomicSlot wrapper to ensure that std::sort uses atomic load and
        // store operations that are safe for concurrent marking.
        let start = AtomicSlot::from_compressed_object_slot(
            <TaggedArrayBase<FixedArray, Object>>::raw_field_of_first_element::<CompressedObjectSlot, MainCage>(
                array.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
            ),
        );
        sort_with_comp::<AtomicSlot, EnumIndexComparator<Derived>, AtomicSlot, Shape, UnwrapIterImplFalse<AtomicSlot>>(
            start,
            start.base.add(array_size as u32),
            cmp,
        );
        FixedArray::right_trim_or_empty_direct_handle(isolate, array, array_size as u32)
    }
}

pub trait Make_2<T, U, const N: i32>: Sized {
    unsafe fn make(
        isolate: *mut T,
        at_least_space_for: i32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle<U>;
}

impl<IsolateT: Copy, Derived: Copy, Shape: Copy, const N: i32> Make_2<IsolateT, Derived, N>
    for BaseNameDictionary<Derived, Shape>
where
    HashTable<Derived, Shape>: Make<IsolateT, Derived>,
{
    #[inline(always)]
    unsafe fn make(
        isolate: *mut IsolateT,
        at_least_space_for: i32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle<Derived> {
        BaseNameDictionary::<Derived, Shape>::make::<IsolateT, N>(
            isolate,
            at_least_space_for,
            allocation,
            capacity_option,
        )
    }
}

impl NameDictionary {
    /// Creates a new NameDictionary.
    pub unsafe fn make<IsolateT: Copy>(
        isolate: *mut IsolateT,
        at_least_space_for: i32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle<Self>
    where
        HashTable<Self, NameDictionaryShape>: Make<IsolateT, Self>,
    {
        let dict = BaseNameDictionary::<Self, NameDictionaryShape>::make::<
            IsolateT,
            { BaseNameDictionary::<Self, NameDictionaryShape>::OBJECT_HASH_INDEX },
        >(isolate, at_least_space_for, allocation, capacity_option);
        Self::set_flags(dict.arrow().arrow(), NameDictionaryFlags::new(Self::FLAGS_DEFAULT as u32));
        dict
    }
}

impl<IsolateT: Copy> Make_2<IsolateT, NameDictionary, 0> for NameDictionary
where
    HashTable<Self, NameDictionaryShape>: Make<IsolateT, Self>,
{
    #[inline(always)]
    unsafe fn make(
        isolate: *mut IsolateT,
        at_least_space_for: i32,
        allocation: AllocationType,
        capacity_option: MinimumCapacity,
    ) -> Handle<NameDictionary> {
        NameDictionary::make::<IsolateT>(isolate, at_least_space_for, allocation, capacity_option)
    }
}

impl Dictionary<GlobalDictionary, GlobalDictionaryShape> {
    /// Delete a property from the dictionary.
    pub unsafe fn delete_entry_global_dictionary_shape_direct_handle(
        isolate: *mut Isolate,
        dictionary: DirectHandle<GlobalDictionary>,
        entry: InternalIndex,
    ) -> DirectHandle<GlobalDictionary> {
        GlobalDictionary::clear_entry(dictionary.arrow().arrow().arrow(), entry);
        HashTableBase::element_removed(dictionary.arrow().arrow().arrow() as *mut HashTableBase);
        Self::shrink::<DirectHandle<GlobalDictionary>>(isolate, dictionary)
    }

    pub unsafe fn delete_entry_global_dictionary_shape_handle(
        isolate: *mut Isolate,
        dictionary: Handle<GlobalDictionary>,
        entry: InternalIndex,
    ) -> Handle<GlobalDictionary> {
        GlobalDictionary::clear_entry(dictionary.arrow().arrow(), entry);
        HashTableBase::element_removed(dictionary.arrow().arrow() as *mut HashTableBase);
        Self::shrink::<Handle<GlobalDictionary>>(isolate, dictionary)
    }

    pub unsafe fn unchecked_at_put_global_dictionary(
        isolate: *mut Isolate,
        dictionary: DirectHandle<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) {
        let entry = HashTable::<GlobalDictionary, GlobalDictionaryShape>::find_entry::<
            DirectHandle<Name>,
            { GlobalDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
            GlobalDictionaryShape,
            BaseNameDictionaryShape,
        >(
            dictionary.arrow().arrow().arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
            isolate,
            key,
        );
        // If the entry is present set the value;
        if entry.is_not_found() {
            Self::unchecked_add_global_dictionary_isolate_direct_handle(isolate, dictionary, key, value, details);
        } else {
            // We don't need to copy over the enumeration index.
            GlobalDictionary::value_at_put(dictionary.arrow().arrow().arrow(), entry, value.deref_object());
            if GlobalDictionaryShape::ENTRY_SIZE == 3 {
                Self::details_at_put::<GlobalDictionaryShape, (), 0, 0, 0>(
                    dictionary.arrow().arrow().arrow() as *mut Self,
                    entry,
                    details,
                );
            }
        }
    }

    pub unsafe fn add_global_dictionary_isolate_direct_handle(
        isolate: *mut Isolate,
        mut dictionary: DirectHandle<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> DirectHandle<GlobalDictionary> {
        let roots = roots::ReadOnlyRoots::from_isolate(isolate);
        let hash = BaseNameDictionaryShape::hash(roots, key);
        // Validate that the key is absent.
        // Check whether the dictionary should be extended.
        dictionary = HashTable::<GlobalDictionary, GlobalDictionaryShape>::ensure_capacity_direct_handle::<Isolate>(
            isolate,
            dictionary,
            1,
            AllocationType::Young,
        );
        // Compute the key object.
        let k = BaseNameDictionaryShape::as_handle(isolate, key);
        let entry = HashTable::<GlobalDictionary, GlobalDictionaryShape>::find_insertion_entry_read_only_roots(
            dictionary.arrow().arrow().arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
            roots,
            hash,
        );
        GlobalDictionary::set_entry(
            dictionary.arrow().arrow().arrow(),
            entry,
            k.deref_object(),
            value.deref_object(),
            details,
        );
        HashTableBase::element_added(dictionary.arrow().arrow().arrow() as *mut HashTableBase);
        if !entry_out.is_null() {
            *entry_out = entry;
        }
        dictionary
    }

    pub unsafe fn add_global_dictionary_isolate_handle(
        isolate: *mut Isolate,
        mut dictionary: Handle<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> Handle<GlobalDictionary> {
        let roots = roots::ReadOnlyRoots::from_isolate(isolate);
        let hash = BaseNameDictionaryShape::hash(roots, key);
        // Validate that the key is absent.
        // Check whether the dictionary should be extended.
        dictionary = HashTable::<GlobalDictionary, GlobalDictionaryShape>::ensure_capacity::<Isolate>(
            isolate,
            dictionary,
            1,
            AllocationType::Young,
        );
        // Compute the key object.
        let k = BaseNameDictionaryShape::as_handle(isolate, key);
        let entry = HashTable::<GlobalDictionary, GlobalDictionaryShape>::find_insertion_entry_read_only_roots(
            dictionary.arrow().arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
            roots,
            hash,
        );
        GlobalDictionary::set_entry(dictionary.arrow().arrow(), entry, k.deref_object(), value.deref_object(), details);
        HashTableBase::element_added(dictionary.arrow().arrow() as *mut HashTableBase);
        if !entry_out.is_null() {
            *entry_out = entry;
        }
        dictionary
    }

    pub unsafe fn add_global_dictionary_local_isolate_direct_handle(
        isolate: *mut LocalIsolate,
        mut dictionary: DirectHandle<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> DirectHandle<GlobalDictionary> {
        let roots = roots::ReadOnlyRoots::from_local_isolate(isolate);
        let hash = BaseNameDictionaryShape::hash(roots, key);
        // Validate that the key is absent.
        // Check whether the dictionary should be extended.
        dictionary = HashTable::<GlobalDictionary, GlobalDictionaryShape>::ensure_capacity_direct_handle::<LocalIsolate>(
            isolate,
            dictionary,
            1,
            AllocationType::Young,
        );
        // Compute the key object.
        let k = BaseNameDictionaryShape::as_handle_local_isolate(isolate, key);
        let entry = HashTable::<GlobalDictionary, GlobalDictionaryShape>::find_insertion_entry_read_only_roots(
            dictionary.arrow().arrow().arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
            roots,
            hash,
        );
        GlobalDictionary::set_entry(
            dictionary.arrow().arrow().arrow(),
            entry,
            k.deref_object(),
            value.deref_object(),
            details,
        );
        HashTableBase::element_added(dictionary.arrow().arrow().arrow() as *mut HashTableBase);
        if !entry_out.is_null() {
            *entry_out = entry;
        }
        dictionary
    }

    pub unsafe fn add_global_dictionary_local_isolate_handle(
        isolate: *mut LocalIsolate,
        mut dictionary: Handle<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> Handle<GlobalDictionary> {
        let roots = roots::ReadOnlyRoots::from_local_isolate(isolate);
        let hash = BaseNameDictionaryShape::hash(roots, key);
        // Validate that the key is absent.
        // Check whether the dictionary should be extended.
        dictionary = HashTable::<GlobalDictionary, GlobalDictionaryShape>::ensure_capacity::<LocalIsolate>(
            isolate,
            dictionary,
            1,
            AllocationType::Young,
        );
        // Compute the key object.
        let k = BaseNameDictionaryShape::as_handle_local_isolate(isolate, key);
        let entry = HashTable::<GlobalDictionary, GlobalDictionaryShape>::find_insertion_entry_read_only_roots(
            dictionary.arrow().arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
            roots,
            hash,
        );
        GlobalDictionary::set_entry(dictionary.arrow().arrow(), entry, k.deref_object(), value.deref_object(), details);
        HashTableBase::element_added(dictionary.arrow().arrow() as *mut HashTableBase);
        if !entry_out.is_null() {
            *entry_out = entry;
        }
        dictionary
    }

    /// This method is only safe to use when it is guaranteed that the dictionary
    /// doesn't need to grow.
    /// The number of elements stored is not updated. Use
    /// |set_initial_number_of_elements| to update the number in one go.
    pub unsafe fn unchecked_add_global_dictionary_isolate_direct_handle(
        isolate: *mut Isolate,
        dictionary: DirectHandle<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) {
        let roots = roots::ReadOnlyRoots::from_isolate(isolate);
        let hash = BaseNameDictionaryShape::hash(roots, key);
        // Validate that the key is absent and we capacity is sufficient.
        // Compute the key object.
        let k = BaseNameDictionaryShape::as_handle(isolate, key);
        let entry = HashTable::<GlobalDictionary, GlobalDictionaryShape>::find_insertion_entry_read_only_roots(
            dictionary.arrow().arrow().arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
            roots,
            hash,
        );
        GlobalDictionary::set_entry(
            dictionary.arrow().arrow().arrow(),
            entry,
            k.deref_object(),
            value.deref_object(),
            details,
        );
    }

    pub unsafe fn unchecked_add_global_dictionary_isolate_handle(
        isolate: *mut Isolate,
        dictionary: Handle<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) {
        let roots = roots::ReadOnlyRoots::from_isolate(isolate);
        let hash = BaseNameDictionaryShape::hash(roots, key);
        // Validate that the key is absent and we capacity is sufficient.
        // Compute the key object.
        let k = BaseNameDictionaryShape::as_handle(isolate, key);
        let entry = HashTable::<GlobalDictionary, GlobalDictionaryShape>::find_insertion_entry_read_only_roots(
            dictionary.arrow().arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
            roots,
            hash,
        );
        GlobalDictionary::set_entry(dictionary.arrow().arrow(), entry, k.deref_object(), value.deref_object(), details);
    }

    pub unsafe fn unchecked_add_global_dictionary_local_isolate(
        isolate: *mut LocalIsolate,
        dictionary: DirectHandle<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) {
        let roots = roots::ReadOnlyRoots::from_local_isolate(isolate);
        let hash = BaseNameDictionaryShape::hash(roots, key);
        // Validate that the key is absent and we capacity is sufficient.
        // Compute the key object.
        let k = BaseNameDictionaryShape::as_handle_local_isolate(isolate, key);
        let entry = HashTable::<GlobalDictionary, GlobalDictionaryShape>::find_insertion_entry_read_only_roots(
            dictionary.arrow().arrow().arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
            roots,
            hash,
        );
        GlobalDictionary::set_entry(
            dictionary.arrow().arrow().arrow(),
            entry,
            k.deref_object(),
            value.deref_object(),
            details,
        );
    }

    /// Returns the key (slow).
    /// Backwards lookup (slow).
    pub unsafe fn slow_reverse_lookup_global_dictionary(this: *mut Self, value: TaggedObject) -> TaggedObject {
        let dictionary = cast_ptr::<
            Dictionary<GlobalDictionary, GlobalDictionaryShape>,
            GlobalDictionary,
            TaggedGlobalDictionary,
        >(this, SourceLocation::current_if_debug());
        let roots = get_read_only_roots();
        let mut range = HashTableBase::iterate_entries(dictionary.arrow() as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                let mut k = TaggedObject::new();
                if !HashTable::<GlobalDictionary, GlobalDictionaryShape>::to_key_read_only_roots::<GlobalDictionaryShape>(
                    dictionary.arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
                    roots,
                    i,
                    &raw mut k,
                ) {
                    break 'next;
                }
                let e = GlobalDictionary::value_at(dictionary.arrow(), i);
                if e.base.eq(value.base) {
                    return k;
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base)
    }
}

impl<Derived: Copy, Shape: Copy> Dictionary<Derived, Shape> {
    pub unsafe fn delete_entry<
        const N: i32,
        const M: bool,
        T: Copy,
        U: Copy,
        const K: i32,
        const L: i32,
        const N2: i32,
    >(
        isolate: *mut Isolate,
        dictionary: DirectHandle<Derived>,
        entry: InternalIndex,
    ) -> DirectHandle<Derived>
    where
        HashTable<Derived, Shape>: EntryToIndex + TryNew<Isolate, Derived, factory::Factory> + Rehash<Derived>,
        T: DetailsAtPut<Derived, U, K, L, N2>,
    {
        Self::clear_entry::<N, M, T, U, K, L, N2>(dictionary.arrow().arrow().arrow() as *mut Self, entry);
        HashTableBase::element_removed(dictionary.arrow().arrow().arrow() as *mut HashTableBase);
        Self::shrink::<DirectHandle<Derived>>(isolate, dictionary)
    }

    pub unsafe fn delete_entry_handle<
        const N: i32,
        const M: bool,
        T: Copy,
        U: Copy,
        const K: i32,
        const L: i32,
        const N2: i32,
    >(
        isolate: *mut Isolate,
        dictionary: Handle<Derived>,
        entry: InternalIndex,
    ) -> Handle<Derived>
    where
        HashTable<Derived, Shape>: EntryToIndex + TryNew<Isolate, Derived, factory::Factory> + Rehash<Derived>,
        T: DetailsAtPut<Derived, U, K, L, N2>,
    {
        Self::clear_entry::<N, M, T, U, K, L, N2>(dictionary.arrow().arrow() as *mut Self, entry);
        HashTableBase::element_removed(dictionary.arrow().arrow() as *mut HashTableBase);
        Self::shrink::<Handle<Derived>>(isolate, dictionary)
    }

    /// Generic at put operation.
    pub unsafe fn at_put<
        T: Copy,
        const N: bool,
        U: Copy,
        const M: i32,
        const K: bool,
        V: Copy,
        W: Copy,
        const L: i32,
        const N2: i32,
        const N2_2: i32,
        const N2_3: i32,
    >(
        isolate: *mut Isolate,
        dictionary: Handle<Derived>,
        key: T,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) -> Handle<Derived>
    where
        HashTable<Derived, Shape>:
            FirstProbe + EntryToIndex + TryNew<Isolate, Derived, factory::Factory> + Rehash<Derived>,
        U: IsMatch<T> + Hash<T> + AsHandle<T>,
        V: DetailsAtPut<Derived, W, L, N2, N2_2>,
    {
        let entry = HashTable::<Derived, Shape>::find_entry::<T, N, U, U>(
            dictionary.arrow().arrow() as *mut HashTable<Derived, Shape>,
            isolate,
            key,
        );
        // If the entry is present set the value;
        if entry.is_not_found() {
            return Self::add::<T, U, M, K, V, W, L, N2, N2_2>(
                isolate,
                dictionary,
                key,
                value,
                details,
                std::ptr::null_mut::<InternalIndex>(),
            );
        }
        // We don't need to copy over the enumeration index.
        Self::value_at_put::<M>(
            dictionary.arrow().arrow() as *mut Self,
            entry,
            value.deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if N2_3 == 3 {
            Self::details_at_put::<V, W, L, N2, N2_2>(dictionary.arrow().arrow() as *mut Self, entry, details);
        }
        dictionary
    }

    pub unsafe fn unchecked_at_put<
        T: Copy,
        const N: bool,
        U: Copy,
        const M: i32,
        const K: bool,
        V: Copy,
        W: Copy,
        const L: i32,
        const N2: i32,
        const N2_2: i32,
        const N2_3: i32,
    >(
        isolate: *mut Isolate,
        dictionary: DirectHandle<Derived>,
        key: T,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) where
        HashTable<Derived, Shape>: FirstProbe + EntryToIndex,
        U: IsMatch<T> + Hash<T> + AsHandle<T>,
        V: DetailsAtPut<Derived, W, L, N2, N2_2>,
    {
        let entry = HashTable::<Derived, Shape>::find_entry::<T, N, U, U>(
            dictionary.arrow().arrow().arrow() as *mut HashTable<Derived, Shape>,
            isolate,
            key,
        );
        // If the entry is present set the value;
        if entry.is_not_found() {
            Self::unchecked_add::<T, U, M, K, V, W, L, N2, N2_2>(isolate, dictionary, key, value, details);
        } else {
            // We don't need to copy over the enumeration index.
            Self::value_at_put::<M>(
                dictionary.arrow().arrow().arrow() as *mut Self,
                entry,
                value.deref_object(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            if N2_3 == 3 {
                Self::details_at_put::<V, W, L, N2, N2_2>(
                    dictionary.arrow().arrow().arrow() as *mut Self,
                    entry,
                    details,
                );
            }
        }
    }

    pub unsafe fn add_isolate<
        T: Copy,
        U: Copy,
        const N: i32,
        const M: bool,
        V: Copy,
        W: Copy,
        const K: i32,
        const L: i32,
        const N2: i32,
    >(
        isolate: *mut Isolate,
        mut dictionary: DirectHandle<Derived>,
        key: T,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> DirectHandle<Derived>
    where
        U: Hash<T> + AsHandle<T>,
        HashTable<Derived, Shape>:
            TryNew<Isolate, Derived, factory::Factory> + Rehash<Derived> + FirstProbe + EntryToIndex,
        V: DetailsAtPut<Derived, W, K, L, N2>,
    {
        let roots = roots::ReadOnlyRoots::from_isolate(isolate);
        let hash = <U as Hash<T>>::hash(roots, key);
        // Validate that the key is absent.
        // Check whether the dictionary should be extended.
        dictionary = HashTable::<Derived, Shape>::ensure_capacity_direct_handle::<Isolate>(
            isolate,
            dictionary,
            1,
            AllocationType::Young,
        );
        // Compute the key object.
        let k = <U as AsHandle<T>>::as_handle(isolate, key);
        let entry = HashTable::<Derived, Shape>::find_insertion_entry_read_only_roots(
            dictionary.arrow().arrow().arrow() as *mut HashTable<Derived, Shape>,
            roots,
            hash,
        );
        Self::set_entry::<N, M, V, W, K, L, N2>(
            dictionary.arrow().arrow().arrow() as *mut Self,
            entry,
            k.deref_object(),
            value.deref_object(),
            details,
        );
        HashTableBase::element_added(dictionary.arrow().arrow().arrow() as *mut HashTableBase);
        if !entry_out.is_null() {
            *entry_out = entry;
        }
        dictionary
    }

    pub unsafe fn add<
        T: Copy,
        U: Copy,
        const N: i32,
        const M: bool,
        V: Copy,
        W: Copy,
        const K: i32,
        const L: i32,
        const N2: i32,
    >(
        isolate: *mut Isolate,
        mut dictionary: Handle<Derived>,
        key: T,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> Handle<Derived>
    where
        U: Hash<T> + AsHandle<T>,
        HashTable<Derived, Shape>:
            TryNew<Isolate, Derived, factory::Factory> + Rehash<Derived> + FirstProbe + EntryToIndex,
        V: DetailsAtPut<Derived, W, K, L, N2>,
    {
        let roots = roots::ReadOnlyRoots::from_isolate(isolate);
        let hash = <U as Hash<T>>::hash(roots, key);
        // Validate that the key is absent.
        // Check whether the dictionary should be extended.
        dictionary =
            HashTable::<Derived, Shape>::ensure_capacity::<Isolate>(isolate, dictionary, 1, AllocationType::Young);
        // Compute the key object.
        let k = <U as AsHandle<T>>::as_handle(isolate, key);
        let entry = HashTable::<Derived, Shape>::find_insertion_entry_read_only_roots(
            dictionary.arrow().arrow() as *mut HashTable<Derived, Shape>,
            roots,
            hash,
        );
        Self::set_entry::<N, M, V, W, K, L, N2>(
            dictionary.arrow().arrow() as *mut Self,
            entry,
            k.deref_object(),
            value.deref_object(),
            details,
        );
        HashTableBase::element_added(dictionary.arrow().arrow() as *mut HashTableBase);
        if !entry_out.is_null() {
            *entry_out = entry;
        }
        dictionary
    }

    pub unsafe fn add_local_isolate_direct_handle<
        T: Copy,
        U: Copy,
        const N: i32,
        const M: bool,
        V: Copy,
        W: Copy,
        const K: i32,
        const L: i32,
        const N2: i32,
    >(
        isolate: *mut LocalIsolate,
        mut dictionary: DirectHandle<Derived>,
        key: T,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> DirectHandle<Derived>
    where
        U: Hash<T> + AsHandle_2<T>,
        HashTable<Derived, Shape>:
            TryNew<LocalIsolate, Derived, LocalFactory> + Rehash<Derived> + FirstProbe + EntryToIndex,
        V: DetailsAtPut<Derived, W, K, L, N2>,
    {
        let roots = roots::ReadOnlyRoots::from_local_isolate(isolate);
        let hash = <U as Hash<T>>::hash(roots, key);
        // Validate that the key is absent.
        // Check whether the dictionary should be extended.
        dictionary = HashTable::<Derived, Shape>::ensure_capacity_direct_handle::<LocalIsolate>(
            isolate,
            dictionary,
            1,
            AllocationType::Young,
        );
        // Compute the key object.
        let k = <U as AsHandle_2<T>>::as_handle(isolate, key);
        let entry = HashTable::<Derived, Shape>::find_insertion_entry_read_only_roots(
            dictionary.arrow().arrow().arrow() as *mut HashTable<Derived, Shape>,
            roots,
            hash,
        );
        Self::set_entry::<N, M, V, W, K, L, N2>(
            dictionary.arrow().arrow().arrow() as *mut Self,
            entry,
            k.deref_object(),
            value.deref_object(),
            details,
        );
        HashTableBase::element_added(dictionary.arrow().arrow().arrow() as *mut HashTableBase);
        if !entry_out.is_null() {
            *entry_out = entry;
        }
        dictionary
    }

    pub unsafe fn add_local_isolate_handle<
        T: Copy,
        U: Copy,
        const N: i32,
        const M: bool,
        V: Copy,
        W: Copy,
        const K: i32,
        const L: i32,
        const N2: i32,
    >(
        isolate: *mut LocalIsolate,
        mut dictionary: Handle<Derived>,
        key: T,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> Handle<Derived>
    where
        U: Hash<T> + AsHandle_2<T>,
        HashTable<Derived, Shape>:
            TryNew<LocalIsolate, Derived, LocalFactory> + Rehash<Derived> + FirstProbe + EntryToIndex,
        V: DetailsAtPut<Derived, W, K, L, N2>,
    {
        let roots = roots::ReadOnlyRoots::from_local_isolate(isolate);
        let hash = <U as Hash<T>>::hash(roots, key);
        // Validate that the key is absent.
        // Check whether the dictionary should be extended.
        dictionary =
            HashTable::<Derived, Shape>::ensure_capacity::<LocalIsolate>(isolate, dictionary, 1, AllocationType::Young);
        // Compute the key object.
        let k = <U as AsHandle_2<T>>::as_handle(isolate, key);
        let entry = HashTable::<Derived, Shape>::find_insertion_entry_read_only_roots(
            dictionary.arrow().arrow() as *mut HashTable<Derived, Shape>,
            roots,
            hash,
        );
        Self::set_entry::<N, M, V, W, K, L, N2>(
            dictionary.arrow().arrow() as *mut Self,
            entry,
            k.deref_object(),
            value.deref_object(),
            details,
        );
        HashTableBase::element_added(dictionary.arrow().arrow() as *mut HashTableBase);
        if !entry_out.is_null() {
            *entry_out = entry;
        }
        dictionary
    }

    pub unsafe fn unchecked_add<
        T: Copy,
        U: Copy,
        const N: i32,
        const M: bool,
        V: Copy,
        W: Copy,
        const K: i32,
        const L: i32,
        const N2: i32,
    >(
        isolate: *mut Isolate,
        dictionary: DirectHandle<Derived>,
        key: T,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) where
        U: Hash<T> + AsHandle<T>,
        HashTable<Derived, Shape>: FirstProbe + EntryToIndex,
        V: DetailsAtPut<Derived, W, K, L, N2>,
    {
        let roots = roots::ReadOnlyRoots::from_isolate(isolate);
        let hash = <U as Hash<T>>::hash(roots, key);
        // Validate that the key is absent and we capacity is sufficient.
        // Compute the key object.
        let k = <U as AsHandle<T>>::as_handle(isolate, key);
        let entry = HashTable::<Derived, Shape>::find_insertion_entry_read_only_roots(
            dictionary.arrow().arrow().arrow() as *mut HashTable<Derived, Shape>,
            roots,
            hash,
        );
        Self::set_entry::<N, M, V, W, K, L, N2>(
            dictionary.arrow().arrow().arrow() as *mut Self,
            entry,
            k.deref_object(),
            value.deref_object(),
            details,
        );
    }

    pub unsafe fn unchecked_add_isolate<
        T: Copy,
        U: Copy,
        const N: i32,
        const M: bool,
        V: Copy,
        W: Copy,
        const K: i32,
        const L: i32,
        const N2: i32,
    >(
        isolate: *mut Isolate,
        dictionary: Handle<Derived>,
        key: T,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) where
        U: Hash<T> + AsHandle<T>,
        HashTable<Derived, Shape>: FirstProbe + EntryToIndex,
        V: DetailsAtPut<Derived, W, K, L, N2>,
    {
        let roots = roots::ReadOnlyRoots::from_isolate(isolate);
        let hash = <U as Hash<T>>::hash(roots, key);
        // Validate that the key is absent and we capacity is sufficient.
        // Compute the key object.
        let k = <U as AsHandle<T>>::as_handle(isolate, key);
        let entry = HashTable::<Derived, Shape>::find_insertion_entry_read_only_roots(
            dictionary.arrow().arrow() as *mut HashTable<Derived, Shape>,
            roots,
            hash,
        );
        Self::set_entry::<N, M, V, W, K, L, N2>(
            dictionary.arrow().arrow() as *mut Self,
            entry,
            k.deref_object(),
            value.deref_object(),
            details,
        );
    }

    pub unsafe fn unchecked_add_local_isolate<
        T: Copy,
        U: Copy,
        const N: i32,
        const M: bool,
        V: Copy,
        W: Copy,
        const K: i32,
        const L: i32,
        const N2: i32,
    >(
        isolate: *mut LocalIsolate,
        dictionary: DirectHandle<Derived>,
        key: T,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) where
        U: Hash<T> + AsHandle_2<T>,
        HashTable<Derived, Shape>: FirstProbe + EntryToIndex,
        V: DetailsAtPut<Derived, W, K, L, N2>,
    {
        let roots = roots::ReadOnlyRoots::from_local_isolate(isolate);
        let hash = <U as Hash<T>>::hash(roots, key);
        // Validate that the key is absent and we capacity is sufficient.
        // Compute the key object.
        let k = <U as AsHandle_2<T>>::as_handle(isolate, key);
        let entry = HashTable::<Derived, Shape>::find_insertion_entry_read_only_roots(
            dictionary.arrow().arrow().arrow() as *mut HashTable<Derived, Shape>,
            roots,
            hash,
        );
        Self::set_entry::<N, M, V, W, K, L, N2>(
            dictionary.arrow().arrow().arrow() as *mut Self,
            entry,
            k.deref_object(),
            value.deref_object(),
            details,
        );
    }

    pub unsafe fn shallow_copy(
        isolate: *mut Isolate,
        dictionary: DirectHandle<Derived>,
        allocation: AllocationType,
    ) -> Handle<Derived>
    where
        DirectHandle<FixedArray>: New<DirectHandle<Derived>, Derived>,
        Derived: GetMap,
    {
        cast::<Handle<FixedArray>, Handle<Derived>, Derived, FixedArray>(factory::Factory::copy_fixed_array_with_map(
            Isolate::factory(isolate),
            <DirectHandle<FixedArray> as New<DirectHandle<Derived>, Derived>>::new(dictionary),
            <Derived as GetMap>::get_map(Isolate::roots_table(isolate)),
            allocation,
        ))
    }

    pub unsafe fn number_of_enumerable_properties<T: Copy>(this: *mut Self) -> i32
    where
        HashTable<Derived, Shape>: EntryToIndex,
        T: Unwrap,
        Self: DetailsAt,
    {
        let roots = get_read_only_roots();
        let mut result: i32 = 0;
        let mut range = HashTableBase::iterate_entries(&raw const (*this).base.base);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                let mut k = TaggedObject::new();
                if !HashTable::<Derived, Shape>::to_key_read_only_roots::<T>(
                    this as *mut HashTable<Derived, Shape>,
                    roots,
                    i,
                    &raw mut k,
                ) {
                    break 'next;
                }
                if Object::filter_key(k, ENUMERABLE_STRINGS) {
                    break 'next;
                }
                let details = <Self as DetailsAt>::details_at(this, i);
                let attr = details.attributes();
                if (attr & ONLY_ENUMERABLE) == 0 {
                    result = result.wrapping_add(1);
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        result
    }

    pub unsafe fn slow_reverse_lookup<T: Copy, const N: i32>(this: *mut Self, value: TaggedObject) -> TaggedObject
    where
        HashTable<Derived, Shape>: EntryToIndex,
    {
        let dictionary = cast_ptr::<Dictionary<Derived, Shape>, Derived, Tagged<Dictionary<Derived, Shape>>>(
            this,
            SourceLocation::current_if_debug(),
        );
        let roots = get_read_only_roots();
        let mut range = HashTableBase::iterate_entries(dictionary.arrow() as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                let mut k = TaggedObject::new();
                if !HashTable::<Derived, Shape>::to_key_read_only_roots::<BaseShape<T>>(
                    dictionary.arrow() as *mut HashTable<Derived, Shape>,
                    roots,
                    i,
                    &raw mut k,
                ) {
                    break 'next;
                }
                let e = Self::value_at::<N>(dictionary.arrow() as *mut Self, i);
                if e.base.eq(value.base) {
                    return k;
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base)
    }
}

impl Dictionary<NumberDictionary, NumberDictionaryShape> {
    pub unsafe fn at_put_direct_handle(
        isolate: *mut Isolate,
        dictionary: DirectHandle<NumberDictionary>,
        key: u32,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) -> DirectHandle<NumberDictionary> {
        let entry = HashTable::<NumberDictionary, NumberDictionaryShape>::find_entry::<
            u32,
            { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK },
            NumberDictionaryBaseShape,
            NumberDictionaryBaseShape,
        >(
            dictionary.arrow().arrow().arrow() as *mut HashTable<NumberDictionary, NumberDictionaryShape>,
            isolate,
            key,
        );
        // If the entry is present set the value;
        if entry.is_not_found() {
            return Self::add_isolate::<
                u32,
                NumberDictionaryBaseShape,
                { NumberDictionary::ENTRY_VALUE_INDEX },
                { HAS_DETAILS },
                BaseDictionaryShape<u32>,
                NumberDictionaryShape,
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                { NumberDictionary::ENTRY_DETAILS_INDEX },
            >(isolate, dictionary, key, value, details, std::ptr::null_mut::<InternalIndex>());
        }
        // We don't need to copy over the enumeration index.
        Self::value_at_put::<{ NumberDictionary::ENTRY_VALUE_INDEX }>(
            dictionary.arrow().arrow().arrow() as *mut Self,
            entry,
            value.deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if NumberDictionaryShape::ENTRY_SIZE == 3 {
            Self::details_at_put::<
                BaseDictionaryShape<u32>,
                NumberDictionaryShape,
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                { NumberDictionary::ENTRY_DETAILS_INDEX },
            >(dictionary.arrow().arrow().arrow() as *mut Self, entry, details);
        }
        dictionary
    }
}

pub trait AddNoUpdateNextEnumerationIndex<IsolateT, T>: Sized {
    unsafe fn add_no_update_next_enumeration_index(
        isolate: *mut IsolateT,
        dictionary: T,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> T;
}

impl BaseNameDictionary<GlobalDictionary, GlobalDictionaryShape> {
    pub unsafe fn add_no_update_next_enumeration_index_isolate_direct_handle(
        isolate: *mut Isolate,
        dictionary: DirectHandle<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> DirectHandle<GlobalDictionary> {
        // Insert element at empty or deleted entry.
        Dictionary::<GlobalDictionary, GlobalDictionaryShape>::add_global_dictionary_isolate_direct_handle(
            isolate, dictionary, key, value, details, entry_out,
        )
    }

    pub unsafe fn add_no_update_next_enumeration_index_isolate_handle(
        isolate: *mut Isolate,
        dictionary: Handle<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> Handle<GlobalDictionary> {
        // Insert element at empty or deleted entry.
        Dictionary::<GlobalDictionary, GlobalDictionaryShape>::add_global_dictionary_isolate_handle(
            isolate, dictionary, key, value, details, entry_out,
        )
    }

    pub unsafe fn add_no_update_next_enumeration_index_local_isolate_direct_handle(
        isolate: *mut LocalIsolate,
        dictionary: DirectHandle<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> DirectHandle<GlobalDictionary> {
        // Insert element at empty or deleted entry.
        Dictionary::<GlobalDictionary, GlobalDictionaryShape>::add_global_dictionary_local_isolate_direct_handle(
            isolate, dictionary, key, value, details, entry_out,
        )
    }

    pub unsafe fn add_no_update_next_enumeration_index_local_isolate_handle(
        isolate: *mut LocalIsolate,
        dictionary: Handle<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> Handle<GlobalDictionary> {
        // Insert element at empty or deleted entry.
        Dictionary::<GlobalDictionary, GlobalDictionaryShape>::add_global_dictionary_local_isolate_handle(
            isolate, dictionary, key, value, details, entry_out,
        )
    }
}

impl BaseNameDictionary<NameDictionary, NameDictionaryShape> {
    pub unsafe fn add_no_update_next_enumeration_index<IsolateT: Copy, T: Copy>(
        isolate: *mut IsolateT,
        dictionary: T,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> T
    where
        Dictionary<NameDictionary, NameDictionaryShape>: Add<
                IsolateT,
                T,
                DirectHandle<Name>,
                BaseNameDictionaryShape,
                { NameDictionary::ENTRY_VALUE_INDEX },
                { HAS_DETAILS },
                BaseDictionaryShape<DirectHandle<Name>>,
                NameDictionaryShape,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionary::ENTRY_DETAILS_INDEX },
            >,
    {
        // Insert element at empty or deleted entry.
        <Dictionary<NameDictionary, NameDictionaryShape> as Add<
            IsolateT,
            T,
            DirectHandle<Name>,
            BaseNameDictionaryShape,
            { NameDictionary::ENTRY_VALUE_INDEX },
            { HAS_DETAILS },
            BaseDictionaryShape<DirectHandle<Name>>,
            NameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_DETAILS_INDEX },
        >>::add(isolate, dictionary, key, value, details, entry_out)
    }
}

impl AddNoUpdateNextEnumerationIndex<Isolate, DirectHandle<GlobalDictionary>>
    for BaseNameDictionary<GlobalDictionary, GlobalDictionaryShape>
{
    #[inline(always)]
    unsafe fn add_no_update_next_enumeration_index(
        isolate: *mut Isolate,
        dictionary: DirectHandle<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> DirectHandle<GlobalDictionary> {
        BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::add_no_update_next_enumeration_index_isolate_direct_handle(isolate, dictionary, key, value, details, entry_out)
    }
}

impl AddNoUpdateNextEnumerationIndex<Isolate, Handle<GlobalDictionary>>
    for BaseNameDictionary<GlobalDictionary, GlobalDictionaryShape>
{
    #[inline(always)]
    unsafe fn add_no_update_next_enumeration_index(
        isolate: *mut Isolate,
        dictionary: Handle<GlobalDictionary>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> Handle<GlobalDictionary> {
        BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::add_no_update_next_enumeration_index_isolate_handle(isolate, dictionary, key, value, details, entry_out)
    }
}

impl<IsolateT: Copy, T: Copy> AddNoUpdateNextEnumerationIndex<IsolateT, T>
    for BaseNameDictionary<NameDictionary, NameDictionaryShape>
where
    Dictionary<NameDictionary, NameDictionaryShape>: Add<
            IsolateT,
            T,
            DirectHandle<Name>,
            BaseNameDictionaryShape,
            { NameDictionary::ENTRY_VALUE_INDEX },
            { HAS_DETAILS },
            BaseDictionaryShape<DirectHandle<Name>>,
            NameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_DETAILS_INDEX },
        >,
{
    #[inline(always)]
    unsafe fn add_no_update_next_enumeration_index(
        isolate: *mut IsolateT,
        dictionary: T,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> T {
        BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add_no_update_next_enumeration_index::<IsolateT, T>(
            isolate, dictionary, key, value, details, entry_out,
        )
    }
}

pub trait Add<IsolateT, T, U, V, const N: i32, const M: bool, W, X, const K: i32, const L: i32, const N2: i32>:
    Sized
{
    unsafe fn add(
        isolate: *mut IsolateT,
        dictionary: T,
        key: U,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> T;
}

impl<
    Derived: Copy,
    T: Copy,
    Shape: Copy,
    U: Copy,
    const N: i32,
    const M: bool,
    V: Copy,
    W: Copy,
    const K: i32,
    const L: i32,
    const N2: i32,
> Add<Isolate, DirectHandle<Derived>, T, U, N, M, V, W, K, L, N2> for Dictionary<Derived, Shape>
where
    U: Hash<T> + AsHandle<T>,
    HashTable<Derived, Shape>: TryNew<Isolate, Derived, factory::Factory> + Rehash<Derived> + FirstProbe + EntryToIndex,
    V: DetailsAtPut<Derived, W, K, L, N2>,
{
    #[inline(always)]
    unsafe fn add(
        isolate: *mut Isolate,
        dictionary: DirectHandle<Derived>,
        key: T,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> DirectHandle<Derived> {
        Dictionary::<Derived, Shape>::add_isolate::<T, U, N, M, V, W, K, L, N2>(
            isolate, dictionary, key, value, details, entry_out,
        )
    }
}

impl<
    Derived: Copy,
    T: Copy,
    Shape: Copy,
    U: Copy,
    const N: i32,
    const M: bool,
    V: Copy,
    W: Copy,
    const K: i32,
    const L: i32,
    const N2: i32,
> Add<Isolate, Handle<Derived>, T, U, N, M, V, W, K, L, N2> for Dictionary<Derived, Shape>
where
    U: Hash<T> + AsHandle<T>,
    HashTable<Derived, Shape>: TryNew<Isolate, Derived, factory::Factory> + Rehash<Derived> + FirstProbe + EntryToIndex,
    V: DetailsAtPut<Derived, W, K, L, N2>,
{
    #[inline(always)]
    unsafe fn add(
        isolate: *mut Isolate,
        dictionary: Handle<Derived>,
        key: T,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> Handle<Derived> {
        Dictionary::<Derived, Shape>::add::<T, U, N, M, V, W, K, L, N2>(
            isolate, dictionary, key, value, details, entry_out,
        )
    }
}

impl<
    Derived: Copy,
    T: Copy,
    Shape: Copy,
    U: Copy,
    const N: i32,
    const M: bool,
    V: Copy,
    W: Copy,
    const K: i32,
    const L: i32,
    const N2: i32,
> Add<LocalIsolate, DirectHandle<Derived>, T, U, N, M, V, W, K, L, N2> for Dictionary<Derived, Shape>
where
    U: Hash<T> + AsHandle_2<T>,
    HashTable<Derived, Shape>:
        TryNew<LocalIsolate, Derived, LocalFactory> + Rehash<Derived> + FirstProbe + EntryToIndex,
    V: DetailsAtPut<Derived, W, K, L, N2>,
{
    #[inline(always)]
    unsafe fn add(
        isolate: *mut LocalIsolate,
        dictionary: DirectHandle<Derived>,
        key: T,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> DirectHandle<Derived> {
        Dictionary::<Derived, Shape>::add_local_isolate_direct_handle::<T, U, N, M, V, W, K, L, N2>(
            isolate, dictionary, key, value, details, entry_out,
        )
    }
}

impl<
    Derived: Copy,
    T: Copy,
    Shape: Copy,
    U: Copy,
    const N: i32,
    const M: bool,
    V: Copy,
    W: Copy,
    const K: i32,
    const L: i32,
    const N2: i32,
> Add<LocalIsolate, Handle<Derived>, T, U, N, M, V, W, K, L, N2> for Dictionary<Derived, Shape>
where
    U: Hash<T> + AsHandle_2<T>,
    HashTable<Derived, Shape>:
        TryNew<LocalIsolate, Derived, LocalFactory> + Rehash<Derived> + FirstProbe + EntryToIndex,
    V: DetailsAtPut<Derived, W, K, L, N2>,
{
    #[inline(always)]
    unsafe fn add(
        isolate: *mut LocalIsolate,
        dictionary: Handle<Derived>,
        key: T,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> Handle<Derived> {
        Dictionary::<Derived, Shape>::add_local_isolate_handle::<T, U, N, M, V, W, K, L, N2>(
            isolate, dictionary, key, value, details, entry_out,
        )
    }
}

impl SimpleNumberDictionary {
    pub unsafe fn set(
        isolate: *mut Isolate,
        dictionary: Handle<Self>,
        key: u32,
        value: DirectHandle<Object>,
    ) -> Handle<Self> {
        Dictionary::<Self, SimpleNumberDictionaryShape>::at_put::<
            u32,
            { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK },
            NumberDictionaryBaseShape,
            { Self::ENTRY_VALUE_INDEX },
            { SimpleNumberDictionaryShape::HAS_DETAILS },
            SimpleNumberDictionaryShape,
            (),
            0,
            0,
            0,
            { SimpleNumberDictionaryShape::ENTRY_SIZE },
        >(isolate, dictionary, key, value, PropertyDetails::empty(PropertyCellType::NoCell))
    }
}

impl SimpleNameDictionary {
    pub unsafe fn set(
        isolate: *mut Isolate,
        dictionary: Handle<Self>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
    ) -> Handle<Self> {
        Dictionary::<Self, SimpleNameDictionaryShape>::at_put::<
            DirectHandle<Name>,
            { SimpleNameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
            BaseNameDictionaryShape,
            { Self::ENTRY_VALUE_INDEX },
            { SimpleNameDictionaryShape::HAS_DETAILS },
            SimpleNameDictionaryShape,
            (),
            0,
            0,
            0,
            { SimpleNameDictionaryShape::ENTRY_SIZE },
        >(isolate, dictionary, key, value, PropertyDetails::empty(PropertyCellType::NoCell))
    }
}

impl NumberDictionary {
    pub unsafe fn update_max_number_key(this: *mut Self, key: u32, dictionary_holder: DirectHandle<JSObject>) {
        // If the dictionary requires slow elements an element has already
        // been added at a high index.
        if Self::requires_slow_elements(this) {
            return;
        }
        // Check if this index is high enough that we should require slow
        // elements.
        if key > Self::REQUIRES_SLOW_ELEMENTS_LIMIT {
            if !dictionary_holder.is_null() {
                JSObject::require_slow_elements(
                    dictionary_holder.arrow().arrow().arrow(),
                    <Tagged<Self>>::from_ptr(this),
                );
            }
            Self::set_requires_slow_elements(this);
            return;
        }
        // Update max key value.
        let max_index_object = <TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base.base.base.base,
            Self::MAX_NUMBER_KEY_INDEX as u32,
        );
        if !HeapObject::is_smi_object(max_index_object) || Self::max_number_key(this) < key {
            <TaggedArrayBase<FixedArray, Object>>::set(
                &raw mut (*this).base.base.base.base as *mut TaggedArrayBase<FixedArray, Object>,
                Self::MAX_NUMBER_KEY_INDEX as u32,
                Smi::from_int((key << Self::REQUIRES_SLOW_ELEMENTS_TAG_SIZE) as i32),
            );
        }
    }

    /// Type specific at put (default NONE attributes is used when adding).
    pub unsafe fn set_direct_handle(
        isolate: *mut Isolate,
        dictionary: DirectHandle<Self>,
        key: u32,
        value: DirectHandle<Object>,
        dictionary_holder: DirectHandle<JSObject>,
        details: PropertyDetails,
    ) -> DirectHandle<Self> {
        // We could call Set with empty dictionaries. update_max_number_key doesn't
        // expect empty dictionaries so make sure to call at_put that correctly handles
        // them by creating new dictionary when required.
        let new_dictionary =
            Dictionary::<Self, NumberDictionaryShape>::at_put_direct_handle(isolate, dictionary, key, value, details);
        Self::update_max_number_key(new_dictionary.arrow().arrow().arrow(), key, dictionary_holder);
        new_dictionary
    }

    pub unsafe fn set_handle(
        isolate: *mut Isolate,
        dictionary: Handle<Self>,
        key: u32,
        value: DirectHandle<Object>,
        dictionary_holder: DirectHandle<JSObject>,
        details: PropertyDetails,
    ) -> Handle<Self> {
        // We could call Set with empty dictionaries. update_max_number_key doesn't
        // expect empty dictionaries so make sure to call at_put that correctly handles
        // them by creating new dictionary when required.
        let new_dictionary = Dictionary::<Self, NumberDictionaryShape>::at_put::<
            u32,
            { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK },
            NumberDictionaryBaseShape,
            { Self::ENTRY_VALUE_INDEX },
            { HAS_DETAILS },
            BaseDictionaryShape<u32>,
            NumberDictionaryShape,
            { HashTable::<Self, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<Self, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { Self::ENTRY_DETAILS_INDEX },
            { NumberDictionaryShape::ENTRY_SIZE },
        >(isolate, dictionary, key, value, details);
        Self::update_max_number_key(new_dictionary.arrow().arrow(), key, dictionary_holder);
        new_dictionary
    }

    /// This method is only safe to use when it is guaranteed that the dictionary
    /// doesn't need to grow.
    /// The number of elements stored and the maximum index is not updated. Use
    /// |set_initial_number_of_elements| and |update_max_number_key| to update the number
    /// in one go.
    pub unsafe fn unchecked_set(
        isolate: *mut Isolate,
        dictionary: DirectHandle<Self>,
        key: u32,
        value: DirectHandle<Object>,
    ) {
        Dictionary::<Self, NumberDictionaryShape>::unchecked_at_put::<
            u32,
            { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK },
            NumberDictionaryBaseShape,
            { Self::ENTRY_VALUE_INDEX },
            { HAS_DETAILS },
            BaseDictionaryShape<u32>,
            NumberDictionaryShape,
            { HashTable::<Self, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<Self, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { Self::ENTRY_DETAILS_INDEX },
            { NumberDictionaryShape::ENTRY_SIZE },
        >(isolate, dictionary, key, value, PropertyDetails::empty(PropertyCellType::NoCell));
    }

    /// Sorting support
    pub unsafe fn copy_values_to(this: *mut Self, elements: Tagged<FixedArray>) {
        let roots = get_read_only_roots();
        let mut pos: u32 = 0;
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::get_write_barrier_mode(&raw mut mode, elements.arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        let mut range = HashTableBase::iterate_entries(&raw const (*this).base.base.base);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            let mut k = TaggedObject::new();
            if HashTable::<Self, NumberDictionaryShape>::to_key_read_only_roots::<BaseShape<u32>>(
                &raw mut (*this).base.base,
                roots,
                i,
                &raw mut k,
            ) {
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    elements.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    pos,
                    Dictionary::<Self, NumberDictionaryShape>::value_at::<{ Self::ENTRY_VALUE_INDEX }>(
                        this as *mut Dictionary<Self, NumberDictionaryShape>,
                        i,
                    ),
                    WriteBarrierModeScope::deref(&raw mut mode),
                );
                pos = pos.wrapping_add(1);
            }
            InternalIndex::inc(&raw mut begin);
        }
    }
}

impl<Derived: Copy, Shape: Copy> ObjectHashTableBase<Derived, Shape> {
    /// Overwrite all keys and values with the hole value.
    pub unsafe fn fill_entries_with_holes(table: DirectHandle<Derived>) {
        let roots = get_read_only_roots();
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            table.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let mut i = HashTable::<Derived, Shape>::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(
            InternalIndex::new(0),
        ) as u32;
        while i < length {
            FixedArray::set_the_hole_read_only_roots(table.arrow().arrow().arrow() as *mut FixedArray, roots, i);
            i += 1;
        }
    }

    pub unsafe fn lookup_with_hash(this: *mut Self, key: DirectHandle<Object>, hash: i32) -> TaggedObject
    where
        HashTable<Derived, Shape>: FirstProbe + EntryToIndex,
    {
        let roots = get_read_only_roots();
        let entry = HashTable::<Derived, Shape>::find_entry_read_only_roots::<
            DirectHandle<Object>,
            { ObjectHashTableShapeBase::MATCH_NEEDS_HOLE_CHECK },
            ObjectHashTableShapeBase,
        >(this as *mut HashTable<Derived, Shape>, roots, key, hash);
        if entry.is_not_found() {
            return TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base);
        }
        <TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base.base.base,
            HashTable::<Derived, Shape>::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(entry)
                .wrapping_add(1) as u32,
        )
    }

    /// Looks up the value associated with the given key. The hole value is
    /// returned in case the key is not present.
    pub unsafe fn lookup(this: *mut Self, key: DirectHandle<Object>) -> TaggedObject
    where
        HashTable<Derived, Shape>: FirstProbe + EntryToIndex,
    {
        let roots = get_read_only_roots();
        // If the object does not have an identity hash, it was never used as a key.
        let hash = Object::get_hash(key.deref_object());
        if is_undefined_object(hash) {
            return TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base);
        }
        Self::lookup_with_hash(this, key, Smi::to_int(hash))
    }

    /// Returns the value at entry.
    pub unsafe fn value_at(this: *mut Self, entry: InternalIndex) -> TaggedObject {
        <TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base.base.base,
            Self::entry_to_value_index(entry) as u32,
        )
    }

    /// Adds (or overwrites) the value associated with the given key.
    pub unsafe fn put(
        isolate: *mut Isolate,
        table: Handle<Derived>,
        key: DirectHandle<Object>,
        value: DirectHandle<Object>,
    ) -> Handle<Derived>
    where
        HashTable<Derived, Shape>:
            FirstProbe + EntryToIndex + TryNew<Isolate, Derived, factory::Factory> + Rehash<Derived>,
        *mut Isolate: RehashObjectHashTableAndGcIfNeeded<Derived>,
        Self: AddEntry,
    {
        // Make sure the key object has an identity hash code.
        let hash = Object::get_or_create_hash(key.deref_object(), isolate).value();
        Self::put_with_hash(isolate, table, key, value, hash)
    }

    pub unsafe fn put_with_hash(
        isolate: *mut Isolate,
        mut table: Handle<Derived>,
        key: DirectHandle<Object>,
        value: DirectHandle<Object>,
        hash: i32,
    ) -> Handle<Derived>
    where
        HashTable<Derived, Shape>:
            FirstProbe + EntryToIndex + TryNew<Isolate, Derived, factory::Factory> + Rehash<Derived>,
        *mut Isolate: RehashObjectHashTableAndGcIfNeeded<Derived>,
        Self: AddEntry,
    {
        let roots = roots::ReadOnlyRoots::from_isolate(isolate);
        let entry = HashTable::<Derived, Shape>::find_entry_read_only_roots::<
            DirectHandle<Object>,
            { ObjectHashTableShapeBase::MATCH_NEEDS_HOLE_CHECK },
            ObjectHashTableShapeBase,
        >(table.arrow().arrow() as *mut HashTable<Derived, Shape>, roots, key, hash);
        // Key is already in table, just overwrite value.
        if entry.is_found() {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                table.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                Self::entry_to_value_index(entry) as u32,
                value.deref_object(),
                DEFAULT_MODE,
            );
            return table;
        }
        <*mut Isolate as RehashObjectHashTableAndGcIfNeeded<Derived>>::rehash_object_hash_table_and_gc_if_needed(
            isolate, table,
        );
        // Check whether the hash table should be extended.
        table = HashTable::<Derived, Shape>::ensure_capacity::<Isolate>(isolate, table, 1, AllocationType::Young);
        <Self as AddEntry>::add_entry(
            table.arrow().arrow() as *mut Self,
            HashTable::<Derived, Shape>::find_insertion_entry(
                table.arrow().arrow() as *mut HashTable<Derived, Shape>,
                isolate,
                hash as u32,
            ),
            key.deref_object(),
            value.deref_object(),
        );
        table
    }

    /// Returns an ObjectHashTable (possibly |table|) where |key| has been removed.
    pub unsafe fn remove(
        isolate: *mut Isolate,
        table: Handle<Derived>,
        key: DirectHandle<Object>,
        was_present: *mut bool,
    ) -> Handle<Derived>
    where
        HashTable<Derived, Shape>:
            FirstProbe + EntryToIndex + TryNew<Isolate, Derived, factory::Factory> + Rehash<Derived>,
    {
        let hash = Object::get_hash(key.deref_object());
        if is_undefined_object(hash) {
            *was_present = false;
            return table;
        }
        Self::remove_with_hash(isolate, table, key, was_present, Smi::to_int(hash))
    }

    pub unsafe fn remove_with_hash(
        isolate: *mut Isolate,
        table: Handle<Derived>,
        key: DirectHandle<Object>,
        was_present: *mut bool,
        hash: i32,
    ) -> Handle<Derived>
    where
        HashTable<Derived, Shape>:
            FirstProbe + EntryToIndex + TryNew<Isolate, Derived, factory::Factory> + Rehash<Derived>,
    {
        let roots = get_read_only_roots();
        let entry = HashTable::<Derived, Shape>::find_entry_read_only_roots::<
            DirectHandle<Object>,
            { ObjectHashTableShapeBase::MATCH_NEEDS_HOLE_CHECK },
            ObjectHashTableShapeBase,
        >(table.arrow().arrow() as *mut HashTable<Derived, Shape>, roots, key, hash);
        if entry.is_not_found() {
            *was_present = false;
            return table;
        }
        *was_present = true;
        Self::remove_entry(table.arrow().arrow() as *mut Self, entry);
        HashTable::<Derived, Shape>::shrink(isolate, table, 0)
    }

    pub unsafe fn remove_entry(this: *mut Self, entry: InternalIndex) {
        let roots = get_read_only_roots();
        FixedArray::set_the_hole_read_only_roots(
            &raw mut (*this).base.base.base,
            roots,
            HashTable::<Derived, Shape>::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(entry) as u32,
        );
        FixedArray::set_the_hole_read_only_roots(
            &raw mut (*this).base.base.base,
            roots,
            Self::entry_to_value_index(entry) as u32,
        );
        HashTableBase::element_removed(&raw mut (*this).base.base);
    }
}

impl NameToIndexHashTable {
    /// The implementation should be in sync with
    /// CodeStubAssembler::name_to_index_hash_table_lookup.
    pub unsafe fn lookup(this: *mut Self, key: Tagged<Name>) -> i32 {
        let roots = get_read_only_roots();
        let entry =
            HashTable::<Self, NameToIndexShape>::find_entry_read_only_roots::<
                Tagged<Name>,
                { NameToIndexShape::MATCH_NEEDS_HOLE_CHECK },
                NameToIndexShape,
            >(this as *mut HashTable<Self, NameToIndexShape>, roots, key, Name::hash(key.arrow()) as i32);
        if entry.is_not_found() {
            return -1;
        }
        cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base.base.base,
            Self::entry_to_value_index(entry) as u32,
        ))
        .value()
    }
}

impl RegisteredSymbolTable {
    /// Returns the value at entry.
    pub unsafe fn value_at(this: *mut Self, entry: InternalIndex) -> TaggedObject {
        <TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base.base.base,
            Self::entry_to_value_index(entry) as u32,
        )
    }
}

impl NameToIndexHashTable {
    /// Returns the value at entry.
    pub unsafe fn value_at(this: *mut Self, entry: InternalIndex) -> TaggedObject {
        <TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base.base.base,
            Self::entry_to_value_index(entry) as u32,
        )
    }

    pub unsafe fn index_at(this: *mut Self, entry: InternalIndex) -> i32 {
        let value = Self::value_at(this, entry);
        if HeapObject::is_smi_object(value) {
            let index = Smi::to_int(value);
            return index;
        }
        -1
    }
}

pub trait RehashObjectHashTableAndGcIfNeeded<T>: Sized {
    unsafe fn rehash_object_hash_table_and_gc_if_needed(isolate: *mut Isolate, table: Handle<T>);
}

pub unsafe fn rehash_object_hash_table_and_gc_if_needed_ephemeron_hash_table(
    isolate: *mut Isolate,
    table: Handle<EphemeronHashTable>,
) {
    // Rehash if more than 33% of the entries are deleted entries.
    // TODO(verwaest): Consider to shrink the fixed array in place.
    if HashTableBase::number_of_deleted_elements(table.arrow().arrow() as *const HashTableBase) << 1
        > HashTableBase::number_of_elements(table.arrow().arrow() as *const HashTableBase)
    {
        HashTable::<EphemeronHashTable, EphemeronHashTableShape>::rehash_ephemeron_hash_table(
            table.arrow().arrow() as *mut HashTable<EphemeronHashTable, EphemeronHashTableShape>
        );
    }
    // If we're out of luck, we didn't get a GC recently, and so rehashing
    // isn't enough to avoid a crash.
    if !HashTable::<EphemeronHashTable, EphemeronHashTableShape>::has_sufficient_capacity_to_add(
        table.arrow().arrow() as *mut HashTable<EphemeronHashTable, EphemeronHashTableShape>,
        1,
    ) {
        let nof = HashTableBase::number_of_elements(table.arrow().arrow() as *const HashTableBase).wrapping_add(1);
        let capacity = HashTableBase::compute_capacity(nof);
        if capacity > MAX_CAPACITY {
            for _ in 0..2usize {
                Heap::collect_all_garbage(
                    Isolate::heap(isolate),
                    <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::NoFlags),
                    GarbageCollectionReason::FullHashtable,
                    NO_GC_CALLBACK_FLAGS,
                    StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
                );
            }
            HashTable::<EphemeronHashTable, EphemeronHashTableShape>::rehash_ephemeron_hash_table(
                table.arrow().arrow() as *mut HashTable<EphemeronHashTable, EphemeronHashTableShape>,
            );
        }
    }
}

pub unsafe fn rehash_object_hash_table_and_gc_if_needed<T: Copy, U: Copy>(isolate: *mut Isolate, table: Handle<T>)
where
    HashTable<T, U>: EntryToIndex + FirstProbe + Swap,
{
    // Rehash if more than 33% of the entries are deleted entries.
    // TODO(verwaest): Consider to shrink the fixed array in place.
    if HashTableBase::number_of_deleted_elements(table.arrow().arrow() as *const HashTableBase) << 1
        > HashTableBase::number_of_elements(table.arrow().arrow() as *const HashTableBase)
    {
        HashTable::<T, U>::rehash::<ObjectHashTableShapeBase>(table.arrow().arrow() as *mut HashTable<T, U>);
    }
    // If we're out of luck, we didn't get a GC recently, and so rehashing
    // isn't enough to avoid a crash.
    if !HashTable::<T, U>::has_sufficient_capacity_to_add(table.arrow().arrow() as *mut HashTable<T, U>, 1) {
        let nof = HashTableBase::number_of_elements(table.arrow().arrow() as *const HashTableBase).wrapping_add(1);
        let capacity = HashTableBase::compute_capacity(nof);
        if capacity > MAX_CAPACITY {
            for _ in 0..2usize {
                Heap::collect_all_garbage(
                    Isolate::heap(isolate),
                    <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::NoFlags),
                    GarbageCollectionReason::FullHashtable,
                    NO_GC_CALLBACK_FLAGS,
                    StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
                );
            }
            HashTable::<T, U>::rehash::<ObjectHashTableShapeBase>(table.arrow().arrow() as *mut HashTable<T, U>);
        }
    }
}

impl RehashObjectHashTableAndGcIfNeeded<EphemeronHashTable> for *mut Isolate {
    #[inline(always)]
    unsafe fn rehash_object_hash_table_and_gc_if_needed(isolate: Self, table: Handle<EphemeronHashTable>) {
        rehash_object_hash_table_and_gc_if_needed_ephemeron_hash_table(isolate, table)
    }
}

impl RehashObjectHashTableAndGcIfNeeded<ObjectHashTable> for *mut Isolate {
    #[inline(always)]
    unsafe fn rehash_object_hash_table_and_gc_if_needed(isolate: Self, table: Handle<ObjectHashTable>) {
        rehash_object_hash_table_and_gc_if_needed::<ObjectHashTable, ObjectHashTableShape>(isolate, table)
    }
}

impl RehashObjectHashTableAndGcIfNeeded<ObjectTwoHashTable> for *mut Isolate {
    #[inline(always)]
    unsafe fn rehash_object_hash_table_and_gc_if_needed(isolate: Self, table: Handle<ObjectTwoHashTable>) {
        rehash_object_hash_table_and_gc_if_needed::<ObjectTwoHashTable, ObjectMultiHashTableShape>(isolate, table)
    }
}

pub trait AddEntry: Sized {
    unsafe fn add_entry(this: *mut Self, entry: InternalIndex, key: TaggedObject, value: TaggedObject);
}

impl ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape> {
    pub unsafe fn add_entry(this: *mut Self, entry: InternalIndex, key: TaggedObject, value: TaggedObject) {
        let self_ = this as *mut EphemeronHashTable;
        EphemeronHashTable::set_key(
            self_,
            HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
                { ENTRY_SIZE },
                { ELEMENTS_START_INDEX },
            >(entry),
            key,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            self_ as *mut TaggedArrayBase<FixedArray, Object>,
            Self::entry_to_value_index(entry) as u32,
            value,
            DEFAULT_MODE,
        );
        HashTableBase::element_added(self_ as *mut HashTableBase);
    }
}

impl ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape> {
    pub unsafe fn add_entry(this: *mut Self, entry: InternalIndex, key: TaggedObject, value: TaggedObject) {
        let self_ = this as *mut ObjectHashTable;
        HashTable::<ObjectHashTable, ObjectHashTableShape>::set_key(
            self_ as *mut HashTable<ObjectHashTable, ObjectHashTableShape>,
            HashTable::<ObjectHashTable, ObjectHashTableShape>::entry_to_index::<
                { ENTRY_SIZE },
                { ELEMENTS_START_INDEX },
            >(entry),
            key,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            self_ as *mut TaggedArrayBase<FixedArray, Object>,
            Self::entry_to_value_index(entry) as u32,
            value,
            DEFAULT_MODE,
        );
        HashTableBase::element_added(self_ as *mut HashTableBase);
    }
}

impl AddEntry for ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape> {
    #[inline(always)]
    unsafe fn add_entry(this: *mut Self, entry: InternalIndex, key: TaggedObject, value: TaggedObject) {
        ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::add_entry(this, entry, key, value)
    }
}

impl AddEntry for ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape> {
    #[inline(always)]
    unsafe fn add_entry(this: *mut Self, entry: InternalIndex, key: TaggedObject, value: TaggedObject) {
        ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::add_entry(this, entry, key, value)
    }
}

impl ObjectMultiHashTableBase {
    /// Returns the values associated with the given key. Return an std::array of
    /// holes if not found.
    pub unsafe fn lookup(this: *mut Self, key: DirectHandle<Object>) -> array<TaggedObject, 2> {
        let roots = get_read_only_roots();
        let hash_obj = Object::get_hash(key.deref_object());
        if is_undefined_object(hash_obj) {
            return array::<TaggedObject, 2> {
                __elems: [
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                ],
            };
        }
        let hash = Smi::to_int(hash_obj);
        let entry = HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::find_entry_read_only_roots::<
            DirectHandle<Object>,
            { ObjectHashTableShapeBase::MATCH_NEEDS_HOLE_CHECK },
            ObjectHashTableShapeBase,
        >(this as *mut HashTable<ObjectTwoHashTable, ObjectMultiHashTableShape>, roots, key, hash);
        if entry.is_not_found() {
            return array::<TaggedObject, 2> {
                __elems: [
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                ],
            };
        }
        let start_index = HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::entry_to_index::<
            { HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::ENTRY_SIZE },
            { ELEMENTS_START_INDEX },
        >(entry)
        .wrapping_add(ObjectHashTableShapeBase::ENTRY_VALUE_INDEX);
        let mut values = array::<TaggedObject, 2>::new();
        for i in 0..2i32 {
            *array::<TaggedObject, 2>::index(&raw mut values, i as usize) = <TaggedArrayBase<FixedArray, Object>>::get(
                &raw const (*this).base.base.base.base,
                start_index.wrapping_add(i) as u32,
            );
        }
        values
    }

    /// Adds or overwrites the values associated with the given key.
    pub unsafe fn put(
        isolate: *mut Isolate,
        mut table: Handle<ObjectTwoHashTable>,
        key: DirectHandle<Object>,
        values: *const ArrayObjectDirectHandle2,
    ) -> Handle<ObjectTwoHashTable> {
        let roots = roots::ReadOnlyRoots::from_isolate(isolate);
        let hash = Object::get_or_create_hash(key.deref_object(), isolate).value();
        let mut entry =
            HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::find_entry_read_only_roots::<
                DirectHandle<Object>,
                { ObjectHashTableShapeBase::MATCH_NEEDS_HOLE_CHECK },
                ObjectHashTableShapeBase,
            >(
                table.arrow().arrow() as *mut HashTable<ObjectTwoHashTable, ObjectMultiHashTableShape>, roots, key, hash
            );
        // Overwrite values if entry is found.
        if entry.is_found() {
            Self::set_entry_values(table.arrow().arrow() as *mut Self, entry, values);
            return table;
        }
        rehash_object_hash_table_and_gc_if_needed::<ObjectTwoHashTable, ObjectMultiHashTableShape>(isolate, table);
        // Check whether the hash table should be extended.
        table = HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::ensure_capacity::<Isolate>(
            isolate,
            table,
            1,
            AllocationType::Young,
        );
        entry = HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::find_insertion_entry(
            table.arrow().arrow() as *mut HashTable<ObjectTwoHashTable, ObjectMultiHashTableShape>,
            isolate,
            hash as u32,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            table.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::entry_to_index::<
                { HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::ENTRY_SIZE },
                { ELEMENTS_START_INDEX },
            >(entry) as u32,
            key.deref_object(),
            DEFAULT_MODE,
        );
        Self::set_entry_values(table.arrow().arrow() as *mut Self, entry, values);
        table
    }

    pub unsafe fn set_entry_values(this: *mut Self, entry: InternalIndex, values: *const ArrayObjectDirectHandle2) {
        let start_index = Self::entry_to_value_index_start(entry);
        for i in 0..2i32 {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                &raw mut (*this).base.base.base.base,
                start_index.wrapping_add(i) as u32,
                (*ArrayObjectDirectHandle2::index_const(values, i as usize)).deref_object(),
                DEFAULT_MODE,
            );
        }
    }
}

impl ObjectHashSet {
    pub unsafe fn add(isolate: *mut Isolate, mut set: Handle<Self>, key: DirectHandle<Object>) -> Handle<Self> {
        let hash = Object::get_or_create_hash(key.deref_object(), isolate).value();
        if !Self::has_with_hash(set.arrow().arrow(), isolate, key, hash) {
            set = HashTable::<Self, ObjectHashSetShape>::ensure_capacity::<Isolate>(
                isolate,
                set,
                1,
                AllocationType::Young,
            );
            let entry = HashTable::<Self, ObjectHashSetShape>::find_insertion_entry(
                set.arrow().arrow() as *mut HashTable<Self, ObjectHashSetShape>,
                isolate,
                hash as u32,
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                set.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                HashTable::<Self, ObjectHashSetShape>::entry_to_index_2::<
                    { HashTable::<Self, ObjectHashSetShape>::ENTRY_SIZE },
                    { HashTable::<Self, ObjectHashSetShape>::ELEMENTS_START_INDEX },
                >(entry) as u32,
                key.deref_object(),
                DEFAULT_MODE,
            );
            HashTableBase::element_added(set.arrow().arrow() as *mut HashTableBase);
        }
        set
    }
}

impl JSSet {
    pub unsafe fn initialize(set: DirectHandle<Self>, isolate: *mut Isolate) {
        let table = DirectHandle::<OrderedHashSet>::from_handle(factory::Factory::new_ordered_hash_set(
            Isolate::factory(isolate),
        ));
        JSCollection::set_table(
            set.arrow().arrow().arrow() as *mut JSCollection,
            TaggedObject::from_tagged_impl(table.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn clear(isolate: *mut Isolate, set: DirectHandle<Self>) {
        let mut table = Handle::<OrderedHashSet>::with_object(
            cast::<TaggedObject, Tagged<OrderedHashSet>, OrderedHashSet, Object>(JSCollection::table(
                set.arrow().arrow().arrow() as *const JSCollection,
            )),
            isolate,
        );
        table = OrderedHashTable::<OrderedHashSet, 1>::clear::<
            { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
            { OrderedHashSet::PREFIX_SIZE },
        >(isolate, table);
        JSCollection::set_table(
            set.arrow().arrow().arrow() as *mut JSCollection,
            TaggedObject::from_tagged_impl(table.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn rehash(this: *mut Self, isolate: *mut Isolate) {
        let table_handle = Handle::<OrderedHashSet>::with_object(
            cast::<TaggedObject, Tagged<OrderedHashSet>, OrderedHashSet, Object>(JSCollection::table(
                this as *const JSCollection,
            )),
            isolate,
        );
        let new_table = DirectHandle::<OrderedHashSet>::from_handle(
            OrderedHashSet::rehash::<Handle<OrderedHashSet>, MaybeHandle<OrderedHashSet>>(isolate, table_handle)
                .to_handle_checked(),
        );
        JSCollection::set_table(
            this as *mut JSCollection,
            TaggedObject::from_tagged_impl(new_table.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

impl JSMap {
    pub unsafe fn initialize(map: DirectHandle<Self>, isolate: *mut Isolate) {
        let table = DirectHandle::<OrderedHashMap>::from_handle(factory::Factory::new_ordered_hash_map(
            Isolate::factory(isolate),
        ));
        JSCollection::set_table(
            map.arrow().arrow().arrow() as *mut JSCollection,
            TaggedObject::from_tagged_impl(table.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn clear(isolate: *mut Isolate, map: DirectHandle<Self>) {
        let mut table = Handle::<OrderedHashMap>::with_object(
            cast::<TaggedObject, Tagged<OrderedHashMap>, OrderedHashMap, Object>(JSCollection::table(
                map.arrow().arrow().arrow() as *const JSCollection,
            )),
            isolate,
        );
        table = OrderedHashTable::<OrderedHashMap, 2>::clear::<
            { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
            { OrderedHashMap::PREFIX_SIZE },
        >(isolate, table);
        JSCollection::set_table(
            map.arrow().arrow().arrow() as *mut JSCollection,
            TaggedObject::from_tagged_impl(table.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn rehash(this: *mut Self, isolate: *mut Isolate) {
        let table_handle = Handle::<OrderedHashMap>::with_object(
            cast::<TaggedObject, Tagged<OrderedHashMap>, OrderedHashMap, Object>(JSCollection::table(
                this as *const JSCollection,
            )),
            isolate,
        );
        let new_table = DirectHandle::<OrderedHashMap>::from_handle(
            OrderedHashMap::rehash::<Handle<OrderedHashMap>, MaybeHandle<OrderedHashMap>>(isolate, table_handle)
                .to_handle_checked(),
        );
        JSCollection::set_table(
            this as *mut JSCollection,
            TaggedObject::from_tagged_impl(new_table.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

impl JSWeakCollection {
    pub unsafe fn initialize(weak_collection: DirectHandle<Self>, isolate: *mut Isolate) {
        let table = DirectHandle::<EphemeronHashTable>::from_handle(HashTable::<
            EphemeronHashTable,
            EphemeronHashTableShape,
        >::make(
            isolate,
            0,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        ));
        Self::set_table(
            weak_collection.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(table.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn set(
        weak_collection: DirectHandle<Self>,
        key: DirectHandle<Object>,
        value: DirectHandle<Object>,
        hash: i32,
    ) {
        let table = Handle::<EphemeronHashTable>::with_object(
            cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(Self::table(
                weak_collection.arrow().arrow().arrow(),
            )),
            Isolate::Current(),
        );
        let new_table = DirectHandle::<EphemeronHashTable>::from_handle(ObjectHashTableBase::<
            EphemeronHashTable,
            EphemeronHashTableShape,
        >::put_with_hash(
            Isolate::Current(), table, key, value, hash
        ));
        Self::set_table(
            weak_collection.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(new_table.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if table.deref().base.base.ne(new_table.deref().base.base) {
            // Zap the old table since we didn't record slots for its elements.
            ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::fill_entries_with_holes(
                DirectHandle::<EphemeronHashTable>::from_handle(table),
            );
        }
    }

    pub unsafe fn delete(weak_collection: DirectHandle<Self>, key: DirectHandle<Object>, hash: i32) -> bool {
        let table = Handle::<EphemeronHashTable>::with_object(
            cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(Self::table(
                weak_collection.arrow().arrow().arrow(),
            )),
            Isolate::Current(),
        );
        let mut was_present = false;
        let new_table = DirectHandle::<EphemeronHashTable>::from_handle(ObjectHashTableBase::<
            EphemeronHashTable,
            EphemeronHashTableShape,
        >::remove_with_hash(
            Isolate::Current(),
            table,
            key,
            &raw mut was_present,
            hash,
        ));
        Self::set_table(
            weak_collection.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(new_table.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if table.deref().base.base.ne(new_table.deref().base.base) {
            // Zap the old table since we didn't record slots for its elements.
            ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::fill_entries_with_holes(
                DirectHandle::<EphemeronHashTable>::from_handle(table),
            );
        }
        was_present
    }

    pub unsafe fn get_entries(holder: DirectHandle<Self>, mut max_entries: u32) -> DirectHandle<JSArray> {
        let isolate = Isolate::Current();
        let table = DirectHandle::<EphemeronHashTable>::with_object(
            cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(Self::table(
                holder.arrow().arrow().arrow(),
            )),
            isolate,
        );
        if max_entries == 0
            || max_entries > HashTableBase::number_of_elements(table.arrow().arrow().arrow() as *const HashTableBase)
        {
            max_entries = HashTableBase::number_of_elements(table.arrow().arrow().arrow() as *const HashTableBase);
        }
        let values_per_entry: i32 = if is_js_weak_map_heap_object(holder.deref().base) { 2 } else { 1 };
        let entries = DirectHandle::<FixedArray>::from_handle(FactoryBase::<factory::Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            max_entries.wrapping_mul(values_per_entry as u32),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        // Recompute max_values because GC could have removed elements from the table.
        if max_entries > HashTableBase::number_of_elements(table.arrow().arrow().arrow() as *const HashTableBase) {
            max_entries = HashTableBase::number_of_elements(table.arrow().arrow().arrow() as *const HashTableBase);
        }
        let roots = roots::ReadOnlyRoots::from_isolate(isolate);
        let mut count: u32 = 0;
        let mut i: u32 = 0;
        while (count / values_per_entry as u32) < max_entries
            && i < HashTableBase::capacity(table.arrow().arrow().arrow() as *const HashTableBase)
        {
            let mut key = TaggedObject::new();
            if HashTable::<EphemeronHashTable, EphemeronHashTableShape>::to_key_read_only_roots::<
                BaseShape<DirectHandle<Object>>,
            >(
                table.arrow().arrow().arrow() as *mut HashTable<EphemeronHashTable, EphemeronHashTableShape>,
                roots,
                InternalIndex::new(i as usize),
                &raw mut key,
            ) {
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    entries.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    count,
                    key,
                    DEFAULT_MODE,
                );
                count = count.wrapping_add(1);
                if values_per_entry > 1 {
                    let value = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::lookup(
                        table.arrow().arrow().arrow()
                            as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                        direct_handle_tagged::<TaggedObject, Object>(key, isolate),
                    );
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        entries.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        count,
                        value,
                        DEFAULT_MODE,
                    );
                    count = count.wrapping_add(1);
                }
            }
            i += 1;
        }
        DirectHandle::from_handle(factory::Factory::new_js_array_with_elements(
            Isolate::factory(isolate),
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(entries),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ))
    }
}

impl JSDisposableStackBase {
    pub unsafe fn initialize_js_disposable_stack_base(isolate: *mut Isolate, disposable_stack: DirectHandle<Self>) {
        let array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<factory::Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            0,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        Self::set_stack(
            disposable_stack.arrow().arrow().arrow(),
            array.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_needs_await(disposable_stack.arrow().arrow().arrow(), false);
        Self::set_has_awaited(disposable_stack.arrow().arrow().arrow(), false);
        Self::set_suppressed_error_created(disposable_stack.arrow().arrow().arrow(), false);
        Self::set_length(disposable_stack.arrow().arrow().arrow(), 0);
        Self::set_state(disposable_stack.arrow().arrow().arrow(), DisposableStackState::Pending);
        Self::set_error(
            disposable_stack.arrow().arrow().arrow(),
            TaggedObjectUnion::from_tagged::<UninitializedHole>(
                FactoryBase::<factory::Factory>::uninitialized_value(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                )
                .deref(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_error_message(
            disposable_stack.arrow().arrow().arrow(),
            TaggedObjectUnion::from_tagged::<UninitializedHole>(
                FactoryBase::<factory::Factory>::uninitialized_value(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                )
                .deref(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

impl PropertyCell {
    pub unsafe fn clear_and_invalidate(this: *mut Self, isolate: *mut Isolate) {
        let mut details = Self::property_details(this);
        details = details.set_cell_type(PropertyCellType::Constant);
        Self::transition(
            this,
            details,
            DirectHandle::<Object>::from_handle_property_cell_hole(
                FactoryBase::<factory::Factory>::property_cell_hole_value::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
                ),
            ),
        );
        DependentCode::deoptimize_dependency_groups_tagged::<Self>(
            isolate,
            <Tagged<Self>>::from_ptr(this),
            FlagsFooEnum::from_flag(DependentCode::PROPERTY_CELL_CHANGED_GROUP),
        );
    }

    /// If {original_details} and {original_value} describe an AccessorPair whose
    /// getter is an API function template with a cached property name, invalidates
    /// and replaces the cached property cell in {dictionary} if present and
    /// configured as a data property.
    pub unsafe fn invalidate_cached_property_if_needed(
        isolate: *mut Isolate,
        dictionary: DirectHandle<GlobalDictionary>,
        original_details: PropertyDetails,
        original_value: DirectHandle<Object>,
    ) {
        if !matches!(original_details.kind(), PropertyKind::Accessor) {
            return;
        }
        let mut accessor_pair = <Tagged<AccessorPair>>::new();
        if !try_cast::<TaggedObject, Tagged<AccessorPair>, AccessorPair, Object, (), (), (), (), (), (), false>(
            original_value.deref_object(),
            &raw mut accessor_pair,
        ) {
            return;
        }
        let mut maybe_cached_name =
            FunctionTemplateInfo::try_get_cached_property_name(isolate, AccessorPair::getter(accessor_pair.arrow()));
        if !maybe_cached_name.base.base.base.base.base.has_value() {
            return;
        }
        let cached_entry = HashTable::<GlobalDictionary, GlobalDictionaryShape>::find_entry::<
            DirectHandle<Name>,
            { GlobalDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
            GlobalDictionaryShape,
            BaseNameDictionaryShape,
        >(
            dictionary.arrow().arrow().arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
            isolate,
            direct_handle_tagged::<Tagged<Name>, Name>(
                *optional::<Tagged<Name>>::deref_mut(&raw mut maybe_cached_name),
                isolate,
            ),
        );
        if cached_entry.is_not_found() {
            return;
        }
        let cached_cell = DirectHandle::<Self>::with_object(
            GlobalDictionary::cell_at(dictionary.arrow().arrow().arrow(), cached_entry),
            isolate,
        );
        if is_property_cell_hole_object(Self::value(cached_cell.arrow().arrow().arrow())) {
            return;
        }
        if !matches!(Self::property_details(cached_cell.arrow().arrow().arrow()).kind(), PropertyKind::Data) {
            return;
        }
        let new_cached_cell = factory::Factory::new_property_cell(
            Isolate::factory(isolate),
            direct_handle_tagged::<Tagged<Name>, Name>(Self::name(cached_cell.arrow().arrow().arrow()), isolate),
            Self::property_details(cached_cell.arrow().arrow().arrow()),
            direct_handle_tagged::<TaggedObject, Object>(Self::value(cached_cell.arrow().arrow().arrow()), isolate),
            AllocationType::Old,
        );
        GlobalDictionary::value_at_put(
            dictionary.arrow().arrow().arrow(),
            cached_entry,
            TaggedObject::from_tagged_impl(new_cached_cell.deref().base.base),
        );
        Self::clear_and_invalidate(cached_cell.arrow().arrow().arrow(), isolate);
    }

    pub unsafe fn invalidate_and_replace_entry(
        isolate: *mut Isolate,
        dictionary: DirectHandle<GlobalDictionary>,
        entry: InternalIndex,
        new_details: PropertyDetails,
        new_value: DirectHandle<Object>,
    ) -> Handle<Self> {
        let cell = DirectHandle::<Self>::with_object(
            GlobalDictionary::cell_at(dictionary.arrow().arrow().arrow(), entry),
            isolate,
        );
        let name = DirectHandle::<Name>::with_object(Self::name(cell.arrow().arrow().arrow()), isolate);
        let original_details = Self::property_details(cell.arrow().arrow().arrow());
        let original_value =
            DirectHandle::<Object>::with_object_object(Self::value(cell.arrow().arrow().arrow()), isolate);
        // Swap with a new property cell.
        let new_cell = factory::Factory::new_property_cell(
            Isolate::factory(isolate),
            name,
            new_details,
            new_value,
            AllocationType::Old,
        );
        GlobalDictionary::value_at_put(
            dictionary.arrow().arrow().arrow(),
            entry,
            TaggedObject::from_tagged_impl(new_cell.deref().base.base),
        );
        Self::clear_and_invalidate(cell.arrow().arrow().arrow(), isolate);
        Self::invalidate_cached_property_if_needed(isolate, dictionary, original_details, original_value);
        new_cell
    }
}

pub unsafe fn remains_constant_type(cell: Tagged<PropertyCell>, value: TaggedObject) -> bool {
    // TODO(dcarney): double->smi and smi->double transition from kConstant
    if is_smi_object(PropertyCell::value(cell.arrow())) && is_smi_object(value) {
        return true;
    } else if is_heap_object(PropertyCell::value(cell.arrow())) && is_heap_object(value) {
        let map = HeapObject::map(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(value).arrow());
        return HeapObject::map(
            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(PropertyCell::value(cell.arrow())).arrow(),
        )
        .base
        .base
        .eq(map.base.base)
            && Map::is_stable(map.arrow());
    }
    false
}

impl PropertyCell {
    pub unsafe fn initial_type(isolate: *mut Isolate, value: TaggedObject) -> PropertyCellType {
        if is_undefined_object(value) { PropertyCellType::Undefined } else { PropertyCellType::Constant }
    }

    /// Computes the new type of the cell's contents for the given value, but
    /// without actually modifying the details.
    pub unsafe fn updated_type(
        isolate: *mut Isolate,
        cell: Tagged<Self>,
        value: TaggedObject,
        details: PropertyDetails,
    ) -> PropertyCellType {
        let on = details.cell_type();
        match on {
            PropertyCellType::Undefined => PropertyCellType::Constant,
            PropertyCellType::Constant | PropertyCellType::ConstantType | PropertyCellType::Mutable => {
                if on == PropertyCellType::Constant {
                    if value.base.eq(Self::value(cell.arrow()).base) {
                        return PropertyCellType::Constant;
                    }
                }
                if matches!(on, PropertyCellType::Constant | PropertyCellType::ConstantType) {
                    if remains_constant_type(cell, value) {
                        return PropertyCellType::ConstantType;
                    }
                }
                PropertyCellType::Mutable
            }
            PropertyCellType::InTransition => unreachable!(),
        }
    }

    /// Prepares property cell at given entry for receiving given value and sets
    /// that value.  As a result the old cell could be invalidated and/or dependent
    /// code could be deoptimized. Returns the (possibly new) property cell.
    pub unsafe fn prepare_for_and_set_value(
        isolate: *mut Isolate,
        dictionary: DirectHandle<GlobalDictionary>,
        entry: InternalIndex,
        value: DirectHandle<Object>,
        mut details: PropertyDetails,
    ) -> Handle<Self> {
        let raw_cell = GlobalDictionary::cell_at(dictionary.arrow().arrow().arrow(), entry);
        check!(!is_any_hole(Self::value(raw_cell.arrow())), c"!IsAnyHole(raw_cell->value())");
        let original_details = Self::property_details(raw_cell.arrow());
        // Data accesses could be cached in ics or optimized code.
        let invalidate =
            matches!(original_details.kind(), PropertyKind::Data) && matches!(details.kind(), PropertyKind::Accessor);
        let index = original_details.dictionary_index();
        details = details.set_index(index);
        let new_type = Self::updated_type(isolate, raw_cell, value.deref_object(), original_details);
        details = details.set_cell_type(new_type);
        let mut cell = Handle::<Self>::with_object(raw_cell, isolate);
        if invalidate {
            cell = Self::invalidate_and_replace_entry(isolate, dictionary, entry, details, value);
        } else {
            let original_value = DirectHandle::<Object>::with_object_object(Self::value(cell.arrow().arrow()), isolate);
            Self::transition(cell.arrow().arrow(), details, value);
            // Deopt when transitioning from a constant type or when making a writable
            // property read-only. Making a read-only property writable again is not
            // interesting because Turbofan does not currently rely on read-only unless
            // the property is also configurable, in which case it will stay read-only
            // forever.
            if original_details.cell_type() != new_type || (!original_details.is_read_only() && details.is_read_only())
            {
                DependentCode::deoptimize_dependency_groups_tagged::<Self>(
                    isolate,
                    cell.deref(),
                    FlagsFooEnum::from_flag(DependentCode::PROPERTY_CELL_CHANGED_GROUP),
                );
            }
            Self::invalidate_cached_property_if_needed(isolate, dictionary, original_details, original_value);
        }
        cell
    }

    /// For protectors:
    pub unsafe fn invalidate_protector(this: *mut Self, isolate: *mut Isolate) {
        if Self::value(this).base.ne(Smi::from_int(Protectors::PROTECTOR_INVALID).base) {
            Self::set_value_release_store_tag(
                this,
                TaggedObject::from_tagged_impl(Smi::from_int(Protectors::PROTECTOR_INVALID).base),
                RELEASE_STORE,
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
            DependentCode::deoptimize_dependency_groups_tagged::<Self>(
                isolate,
                <Tagged<Self>>::from_ptr(this),
                FlagsFooEnum::from_flag(DependentCode::PROPERTY_CELL_CHANGED_GROUP),
            );
        }
    }

    /// Whether or not the {details} and {value} fit together. This is an
    /// approximation with false positives.
    pub unsafe fn check_data_is_compatible(details: PropertyDetails, value: TaggedObject) -> bool {
        let cell_type = details.cell_type();
        let _cmp = cmp_ne_impl_property_cell_type(cell_type, PropertyCellType::InTransition);
        rt::check!(_cmp, v8_fatal, c"cell_type != PropertyCellType::kInTransition");
        if is_property_cell_hole_object(value) {
            let _cmp = cmp_eq_impl_property_cell_type(cell_type, PropertyCellType::Constant);
            rt::check!(_cmp, v8_fatal, c"cell_type == PropertyCellType::kConstant");
        } else {
            check_eq_4!(
                is_accessor_info(value) || is_accessor_pair(value),
                matches!(details.kind(), PropertyKind::Accessor),
                c"IsAccessorInfo(value) || IsAccessorPair(value) == details.kind() == PropertyKind::kAccessor"
            );
        }
        true
    }
}

impl JSGeneratorObject {
    pub unsafe fn code_offset(this: *const Self) -> i32 {
        let mut code_offset = Smi::to_int(Self::input_or_debug_pos(this));
        // The stored bytecode offset is relative to a different base than what
        // is used in the source position table, hence the subtraction.
        code_offset = code_offset.wrapping_sub(BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG);
        code_offset
    }

    /// For suspended generators: the source position at which the generator
    /// is suspended.
    pub unsafe fn source_position(this: *const Self) -> i32 {
        check!(Self::is_suspended(this), c"is_suspended()");
        let isolate = Isolate::Current();
        let bytecode = SharedFunctionInfo::get_bytecode_array_isolate(
            JSFunction::shared(Self::function(this).arrow()).arrow(),
            isolate,
        );
        BytecodeArray::source_position(bytecode.arrow(), Self::code_offset(this))
    }
}

impl AccessCheckInfo {
    pub unsafe fn get(isolate: *mut Isolate, receiver: DirectHandle<JSObject>) -> Tagged<Self> {
        let maybe_constructor =
            Map::get_constructor(HeapObject::map(receiver.arrow().arrow().arrow() as *const HeapObject).arrow());
        if is_function_template_info(maybe_constructor) {
            let data_obj = TaggedObject::from_tagged_impl(
                FunctionTemplateInfo::get_access_check_info(
                    cast::<TaggedObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, Object>(maybe_constructor)
                        .arrow(),
                )
                .base
                .base,
            );
            if is_undefined_object(data_obj) {
                return <Tagged<Self>>::new();
            }
            return cast::<TaggedObject, Tagged<Self>, Self, Object>(data_obj);
        }
        // Might happen for a detached context.
        if !is_js_function(maybe_constructor) {
            return <Tagged<Self>>::new();
        }
        let constructor = cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(maybe_constructor);
        // Might happen for the debug context.
        if !SharedFunctionInfo::is_api_function(JSFunction::shared(constructor.arrow()).arrow()) {
            return <Tagged<Self>>::new();
        }
        let data_obj = TaggedObject::from_tagged_impl(
            FunctionTemplateInfo::get_access_check_info(
                SharedFunctionInfo::api_func_data(JSFunction::shared(constructor.arrow()).arrow()).arrow(),
            )
            .base
            .base,
        );
        if is_undefined_object(data_obj) {
            return <Tagged<Self>>::new();
        }
        cast::<TaggedObject, Tagged<Self>, Self, Object>(data_obj)
    }
}

impl Smi {
    pub unsafe fn lexicographic_compare(isolate: *mut Isolate, x: TaggedSmi, y: TaggedSmi) -> usize {
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        let x_value = Self::to_int(TaggedObject::from_tagged_impl(x.base));
        let y_value = Self::to_int(TaggedObject::from_tagged_impl(y.base));
        // If the integers are equal so are the string representations.
        if x_value == y_value {
            return Self::from_int(0).base.ptr();
        }
        // If one of the integers is zero the normal integer order is the
        // same as the lexicographic order of the string representations.
        if x_value == 0 || y_value == 0 {
            return Self::from_int(if x_value < y_value { -1 } else { 1 }).base.ptr();
        }
        // If only one of the integers is negative the negative number is
        // smallest because the char code of '-' is less than the char code
        // of any digit.  Otherwise, we make both values positive.

        // Use unsigned values otherwise the logic is incorrect for -MIN_INT on
        // architectures using 32-bit Smis.
        let mut x_scaled = x_value as u32;
        let mut y_scaled = y_value as u32;
        if x_value < 0 {
            if y_value >= 0 {
                return Self::from_int(-1).base.ptr();
            } else {
                y_scaled = negate_with_wraparound(y_value) as u32;
            }
            x_scaled = negate_with_wraparound(x_value) as u32;
        } else if y_value < 0 {
            return Self::from_int(1).base.ptr();
        }
        // clang-format off
        // clang-format on

        // If the integers have the same number of decimal digits they can be
        // compared directly as the numeric order is the same as the
        // lexicographic order.  If one integer has fewer digits, it is scaled
        // by some power of 10 to have the same number of digits as the longer
        // integer.  If the scaled integers are equal it means the shorter
        // integer comes first in the lexicographic order.

        // From http://graphics.stanford.edu/~seander/bithacks.html#IntegerLog10
        let x_log2 = 31u32.wrapping_sub(count_leading_zeros_u32(x_scaled)) as i32;
        let mut x_log10 = x_log2.wrapping_add(1).wrapping_mul(1233) >> 12;
        x_log10 = x_log10.wrapping_sub((x_scaled < *(POWERS_OF10.p() as *const u32).offset(x_log10 as isize)) as i32);
        let y_log2 = 31u32.wrapping_sub(count_leading_zeros_u32(y_scaled)) as i32;
        let mut y_log10 = y_log2.wrapping_add(1).wrapping_mul(1233) >> 12;
        y_log10 = y_log10.wrapping_sub((y_scaled < *(POWERS_OF10.p() as *const u32).offset(y_log10 as isize)) as i32);
        let mut tie: i32 = 0;
        if x_log10 < y_log10 {
            // X has fewer digits.  We would like to simply scale up X but that
            // might overflow, e.g when comparing 9 with 1_000_000_000, 9 would
            // be scaled up to 9_000_000_000. So we scale up by the next
            // smallest power and scale down Y to drop one digit. It is OK to
            // drop one digit from the longer integer since the final digit is
            // past the length of the shorter integer.
            x_scaled = x_scaled.wrapping_mul(
                *(POWERS_OF10.p() as *const u32).offset(y_log10.wrapping_sub(x_log10).wrapping_sub(1) as isize),
            );
            y_scaled /= 10;
            tie = -1;
        } else if y_log10 < x_log10 {
            y_scaled = y_scaled.wrapping_mul(
                *(POWERS_OF10.p() as *const u32).offset(x_log10.wrapping_sub(y_log10).wrapping_sub(1) as isize),
            );
            x_scaled /= 10;
            tie = 1;
        }
        if x_scaled < y_scaled {
            return Self::from_int(-1).base.ptr();
        }
        if x_scaled > y_scaled {
            return Self::from_int(1).base.ptr();
        }
        Self::from_int(tie).base.ptr()
    }
}

/// clang-format off
pub static POWERS_OF10: rt::Const<[u32; 10]> = rt::Const::new([
    1,
    10,
    100,
    1000,
    10 * 1000,
    100 * 1000,
    1000 * 1000,
    10 * 1000 * 1000,
    100 * 1000 * 1000,
    1000 * 1000 * 1000,
]);

impl MapWord {
    pub unsafe fn is_map_or_forwarded(map: Tagged<Map>) -> bool {
        let map_word = HeapObject::map_word(map.arrow() as *const HeapObject, RELAXED_LOAD);
        if map_word.is_forwarding_address() {
            // During GC we can't access forwarded maps without synchronization.
            return true;
        }
        // The meta map might be moved away by GC too but we can read instance
        // type from both old and new location as it can't change.
        instance_type::is_map(Map::instance_type(map_word.to_map().arrow()))
    }
}

const STRING_LENGTH: usize = core::mem::offset_of!(String, length);

const CHARS: usize = core::mem::offset_of!(SeqOneByteString, flexible_array_member_data);

const PARENT: usize = core::mem::offset_of!(SlicedString, parent);

const OFFSET: usize = core::mem::offset_of!(SlicedString, offset);

/// A separator of up to so many characters is one word.
const SHORT: usize = 8;

/// Where a text is written on: at the next element, with a separator before it or not.
struct Place {
    element: usize,
    sink: *mut u8,
    needs_separator: bool,
}

/// Whether these are characters of one byte that stand in the string itself.
#[inline(always)]
pub unsafe fn is_sequential_one_byte(string: usize) -> bool {
    type_of(string) & (IS_NOT_STRING_MASK | STRING_REPRESENTATION_AND_ENCODING_MASK) as u32
        == (STRING_TAG | SEQ_ONE_BYTE_STRING_TAG) as u32
}

/// Where the characters of a string begin if they are one-byte and stand in it, or in the string that it is a slice of. Else 0.
#[inline(always)]
pub unsafe fn usual_characters(string: usize) -> usize {
    if is_sequential_one_byte(string) {
        return string.wrapping_add(CHARS - TAG);
    }
    let parent = object_at(string, PARENT);
    if type_of(string) == instance_types::SLICED_ONE_BYTE_STRING_TYPE as u32 && is_sequential_one_byte(parent) {
        return parent.wrapping_add(CHARS - TAG).wrapping_add((word(string, OFFSET) >> 1) as usize);
    }
    0
}

/// Goes on as long as the elements are short strings of the usual kind and there is space for whole blocks. The last ones need exact copies.
#[inline(never)]
unsafe fn write_short_strings(
    place: *mut Place,
    elements_end: usize,
    sink_end: usize,
    separator: u64,
    separator_length: usize,
) {
    let cage = elements_end & CAGE;
    let last_start = sink_end.wrapping_sub(SHORT + BLOCK);
    let mut element = (*place).element;
    let mut sink = (*place).sink;
    let mut before = if (*place).needs_separator { separator_length } else { 0 };
    while element != elements_end {
        let value = *(element as *const u32);
        if value & TAG as u32 == 0 || sink as usize > last_start {
            break;
        }
        let string = cage.wrapping_add(value as usize);
        let length = word(string, STRING_LENGTH) as usize;
        let chars = usual_characters(string);
        if chars == 0 || length > BLOCK || !is_on_one_page(chars) {
            break;
        }
        sink.cast::<u64>().write_unaligned(separator);
        sink = sink.wrapping_add(before);
        copy_block(sink, chars);
        sink = sink.wrapping_add(length);
        before = separator_length;
        element = element.wrapping_add(4);
    }
    (*place).needs_separator = (*place).needs_separator || element != (*place).element;
    (*place).element = element;
    (*place).sink = sink;
}

const CHECKED: () = assert!(CHARS == STRING_LENGTH + 4 && LENGTH == 4 && FIRST == size_of::<FixedArrayBase>());
