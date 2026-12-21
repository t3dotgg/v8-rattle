// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/factory-inl.h, src/heap/factory.cc, src/heap/factory.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_isolate;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_exception::ExceptionContext;
use crate::include::v8_internal::{ExternalPointerTag, NULL_ADDRESS, SYNTHETIC_MODULE_TAG};
use crate::include::v8_maybe::just;
use crate::include::v8_primitive::{ExternalOneByteStringResource, ExternalStringResource};
use crate::include::v8_promise::PromiseHookType;
use crate::lib::bit::bit_ceil;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, default_delete, make_shared, shared_ptr, unique_ptr};
use crate::lib::optional::{optional_2, optional_3};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::src::base::atomicops::{relaxed_load_i16, relaxed_memcpy, relaxed_store_i16};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_22, BIT_FIELD_SHIFT_27, BIT_FIELD_SHIFT_29, BitField};
use crate::src::base::flags::{Flags, GCFlags};
use crate::src::base::logging::{
    check, check_eq_2, check_implies, check_le, check_not_null, cmp_ne_impl_usize, fatal_no_security_impact,
    unreachable, v8_fatal,
};
use crate::src::base::macros::{Use, use_};
use crate::src::base::strong_alias::{
    AdaptArguments, ClearFreedMemoryMode, HasGuardRegions, InitializedFlag, JSDispatchHandle, PerformHeapLimitCheck,
    ResizableFlag, SafeHeapObjectSize, SharedFlag,
};
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{Vector, one_byte_vector_with_length, static_one_byte_vector, vector_of_initializer_list};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_promise::PromiseBuiltins;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::compiler::Compiler;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ACQUIRE_LOAD, ADAPT, AllocationAlignment, AllocationHint, AllocationType, CONTIGUOUS_READ_ONLY_SPACE_MASK,
    ConcurrencyMode, DONT_ADAPT, EXTERNAL_BIGINT64_ARRAY, EXTERNAL_BIG_UINT64_ARRAY, EXTERNAL_FLOAT16_ARRAY,
    EXTERNAL_FLOAT32_ARRAY, EXTERNAL_FLOAT64_ARRAY, EXTERNAL_INT16_ARRAY, EXTERNAL_INT32_ARRAY, EXTERNAL_INT8_ARRAY,
    EXTERNAL_UINT16_ARRAY, EXTERNAL_UINT32_ARRAY, EXTERNAL_UINT8_ARRAY, EXTERNAL_UINT8_CLAMPED_ARRAY, ExtendedMapKind,
    ExternalArrayType, GarbageCollectionReason, InterceptorKind, LanguageMode, MAX_INT, MAX_REGULAR_HEAP_OBJECT_SIZE,
    MAX_SAFE_INTEGER, MinimumCapacity, NewJSObjectType, RELAXED_STORE, RELEASE_STORE, RelaxedStoreTag, ScopeType,
    ScriptEventType, ShouldThrow, StoreOrigin, StringTransitionStrategy, TAGGED_SIZE, ToPrimitiveHint, WasmCodePointer,
    is_strict,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::copies::base::logging::cmp_ne_impl_i32;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfilerData;
use crate::src::execution::isolate::{
    Isolate, SaveAndSwitchContext, assign_return_on_exception_3, throw_new_error, throw_new_error_2, throw_new_error_5,
};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::{ErrorUtils, FrameSkipMode, StackTraceCollection};
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleCode, DirectHandleSharedFunctionInfo, DirectHandleSmiJSFunction,
    DirectHandleWasmTrustedInstanceData, Handle, HandleScope, Handle_2, direct_handle_tagged, handle,
    handle_local_isolate, handle_ptr, indirect_handle_with_isolate, unchecked_cast,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::allocation_result::AllocationOrigin;
use crate::src::heap::factory_base::{FactoryBase, NUMBER_TO_STRING_BUFFER_SIZE, NewCodeOptions, NumberCacheMode};
use crate::src::heap::heap::{GCFlag, Heap};
use crate::src::heap::heap_allocator::{AllocationRetryMode, HeapAllocator};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::heap::large_page::LargePage;
use crate::src::ic::handler_configuration::{LoadHandler, StoreHandler};
use crate::src::logging::log::log;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::{casting, ordered_hash_table};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{
    AccessCheckInfo, AccessorInfo, AccessorInfoFlags, InterceptorInfo, InterceptorInfoFlags,
};
use crate::src::objects::arguments::AliasedArgumentsEntry;
use crate::src::objects::backing_store::{BackingStore, WasmMemoryFlag};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::call_site_info::CallSiteInfo;
use crate::src::objects::casting::{
    cast, trusted_cast, unchecked_cast_2, unchecked_cast_heap_object, unchecked_cast_union_2,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::{
    Context, ContextCell, ContextCellState, ContextField, NativeContext, ScriptContextTable,
};
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::debug_objects::{
    BreakPoint, BreakPointInfo, DebugInfo, DebugInfoFlag, DebugInfoFlags, DebugScriptScopeInfo, DebuggerHints,
    ErrorStackData, StackFrameInfo, StackTraceInfo,
};
use crate::src::objects::deoptimization_data::DeoptimizationData;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{BaseNameDictionary, GlobalDictionary, GlobalDictionaryShape, NameDictionary};
use crate::src::objects::elements_kind::{
    ElementsKind, get_holey_elements_kind, is_double_elements_kind, is_rab_gsab_typed_array_elements_kind,
};
use crate::src::objects::embedder_data_array::EmbedderDataArray;
use crate::src::objects::embedder_data_slot::EmbedderDataSlot;
use crate::src::objects::feedback_cell::{ClosureCountTransition, FeedbackCell};
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackVector};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{
    ArrayList, DEFAULT_MODE, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase,
    TrustedFixedArray, TrustedWeakFixedArray, WeakArrayList, WeakFixedArray,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{
    ByteArray, FixedDoubleArray, FixedInt32Array, FixedUInt32Array, MAX_LENGTH, PrimitiveArrayBase, TrustedByteArray,
};
use crate::src::objects::foreign::{Foreign, TrustedForeign};
use crate::src::objects::function_kind::{
    FunctionKind, is_async_generator_function, is_module_with_top_level_await, is_resumable_function,
};
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::{
    HashTable, MAX_CAPACITY_2, ObjectHashTable, ObjectHashTableShape, RegisteredSymbolTable,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, is_internalized_string_heap_object, is_sliced_string_heap_object,
    is_string_heap_object, is_thin_string_heap_object,
};
use crate::src::objects::hole::Hole;
use crate::src::objects::instance_type::{
    InstanceType, is_internalized_string_map, is_js_api_object, is_js_object, is_js_receiver, is_one_byte_string_map,
    is_shared_string,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::{JSArray, TemplateLiteralObject};
use crate::src::objects::js_array_buffer::{
    JSArrayBuffer, JSArrayBufferView, JSArrayBufferViewBits, JSDataViewOrRabGsabDataView, JSTypedArray,
};
use crate::src::objects::js_collection::{JSMap, JSSet, JSWeakCollection, JSWeakMap};
use crate::src::objects::js_disposable_stack::{
    JSAsyncDisposableStack, JSDisposableStackBase, JSDisposableStackBaseStatus, JSSyncDisposableStack,
};
use crate::src::objects::js_function::{
    JSBoundFunction, JSFunction, JSFunctionOrBoundFunctionOrWrappedFunction, JSFunctionWithPrototype,
    JSFunctionWithoutPrototype, JSWrappedFunction,
};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{
    JSAPIObjectWithEmbedderSlots, JSAsyncFromSyncIterator, JSExternalObject, JSGlobalObject, JSGlobalProxy,
    JSIteratorResult, JSMessageObject, JSObject, JSReceiver, JSStringIterator, JSUint8ArraySetFromResult,
};
use crate::src::objects::js_promise::{JSPromise, JSPromiseFlags};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, IrRegExpDataBits, JSRegExp, JSRegExpFlag, RegExpData, RegExpDataType,
};
use crate::src::objects::js_temporal_objects::{
    JSTemporalPlainDate, JSTemporalPlainMonthDay, JSTemporalPlainTime, JSTemporalPlainYearMonth,
};
use crate::src::objects::literal_objects::{ObjectBoilerplateDescription, PrototypeSharedClosureInfo};
use crate::src::objects::managed::{CppGCManagedBase, TrustedManaged};
use crate::src::objects::map::{ExtendedMap, Map, MapBits1, MapBits2, MapBits3, extended_map_size_for_kind};
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::microtask::{CallableTask, CallbackTask};
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace, ModuleStatus};
use crate::src::objects::name::{HashFieldType, Name, PrivateSymbolKind, Symbol, SymbolFlags, is_unique_name_name};
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::objects::{
    Object, SharedObjectConditionalSafePublishGuard, TransitionKindFlag, VARIABLE_SIZE_SENTINEL, WriteBarrierMode,
    is_callable_heap_object, is_constructor_heap_object,
};
use crate::src::objects::oddball::{Boolean, Null, Undefined};
use crate::src::objects::ordered_hash_table::{
    OrderedHashMap, OrderedHashSet, SetNumberOfBuckets, SetNumberOfDeletedElements, SetNumberOfElements,
    SmallOrderedHashMap, SmallOrderedHashSet, SmallOrderedHashTable, SmallOrderedHashTableImpl,
    SmallOrderedNameDictionary,
};
use crate::src::objects::pod_array::PodArray;
use crate::src::objects::promise::{PromiseCapability, PromiseResolveThenableJobTask};
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_descriptor_object::PropertyDescriptorObject;
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, FROZEN, INVALID_ENUM_CACHE_SENTINEL, NONE, PropertyAttributes, PropertyCellType,
    PropertyDetails, PropertyKind, READ_ONLY, Representation,
};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{InterpreterData, OnHeapBasicBlockProfilerData, SharedFunctionInfo};
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{SourceTextModule, SourceTextModuleFlags, SourceTextModuleInfo};
use crate::src::objects::string::{
    ExternalOneByteString, ExternalString, ExternalStringResourceWrapper, ExternalTwoByteString, FlatContent,
    InternalizedString, SeqOneByteString, SeqSubStringKey, SeqTwoByteString, SharedStringAccessGuardIfNeeded,
    SlicedString, String, ThinString,
};
use crate::src::objects::string_table::{IsMatch, PrepareForInsertion_2};
use crate::src::objects::struct_::{ForInEnumeratorHolder, Tuple2};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedReadOnly, TaggedSmi, TaggedUnion, TaggedUnionMapJSReceiver,
    TaggedUnionMapWeak, TaggedUnionSwissNameDictionary, make_weak,
};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::objects::templates::{
    DictionaryTemplateInfo, FunctionTemplateInfo, FunctionTemplateInfoFlags, ObjectTemplateInfo,
    ObjectTemplateInfoFlags, TemplateInfo, TemplateInfoFlags, TemplateInfoWithProperties,
};
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::turbofan_types::{
    TurbofanBitsetType, TurbofanHeapConstantType, TurbofanOtherNumberConstantType, TurbofanRangeType, TurbofanType,
    TurbofanTypeHighBits, TurbofanTypeLowBits, TurbofanUnionType,
};
use crate::src::objects::turboshaft_types::{
    TurboshaftFloat64RangeType, TurboshaftFloat64SetType, TurboshaftFloatSpecialValues, TurboshaftWord32RangeType,
    TurboshaftWord32SetType, TurboshaftWord64RangeType, TurboshaftWord64SetType,
};
use crate::src::objects::union::{JSAny, JSCallable, JSPrototype, MaybeObject, Number, Union, UnionStringFixedArray};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::sandbox::external_entity_table::ExternalEntityTableSpace;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::strings::unicode::{UnicodeConfig, Utf8Variant};
use crate::src::strings::unicode_decoder::{
    DecoderTraitsStrictUtf8Decoder, DecoderTraitsUtf8Decoder, DecoderTraitsWtf8Decoder, StrictUtf8Decoder, Utf8Decoder,
    Wtf8Decoder,
};
use crate::src::utils::memcopy::{copy_chars_u16_u16, copy_chars_u16_u8, copy_chars_u8_u8, mem_copy};
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::module_instantiate::{PrecreateExternal, Promise, Suspend, initialize_element_segment};
use crate::src::wasm::stacks::StackMemory;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalTypeIndex, CanonicalValueType, RefTypeKind, ValueType, WASM_BOTTOM,
};
use crate::src::wasm::wasm_code_pointer_table::get_process_wide_wasm_code_pointer_table;
use crate::src::wasm::wasm_constants::MINIMUM_SUPERTYPE_ARRAY_SIZE;
use crate::src::wasm::wasm_objects::{
    NewOrExistingEntry, OnResume, PROTECTED_FIELD_OFFSETS, TAGGED_FIELD_OFFSETS, WasmArray, WasmCapiFunctionData,
    WasmContinuationObject, WasmCustomMap, WasmDispatchTable, WasmDispatchTableData, WasmDispatchTableForImports,
    WasmExportedFunctionData, WasmFastApiCallData, WasmFuncRef, WasmImportData, WasmInternalFunction, WasmResumeData,
    WasmStackObject, WasmStruct, WasmSuspenderObject, WasmTrustedInstanceData, WasmTypeInfo,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::zone::zone_containers::ZoneVector;
use crate::third_party::utf8_decoder::generalized_utf8_decoder::GeneralizedUtf8DfaDecoder;
use crate::third_party::utf8_decoder::utf8_decoder::Utf8DfaDecoder;
use rt::{Place as _, Ptr, Text as _, offset_of};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_promise;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::MaybeLocal;
#[cfg(feature = "dchecks")]
use crate::{
    include::v8_array_buffer::ArrayBufferView, src::common::globals::FUNCTION_ENTRY_BYTECODE_OFFSET,
    src::copies::base::macros::is_aligned_i32_i32, src::heap::read_only_heap::ReadOnlyHeap,
    src::objects::code_kind::code_kind_is_js_function, src::objects::code_kind::code_kind_is_optimized_js_function,
    src::objects::code_kind::code_kind_is_unoptimized_js_function,
    src::objects::heap_object::is_property_dictionary_heap_object,
    src::objects::instance_type::is_js_api_wrapper_object_map,
    src::objects::instance_type::is_maybe_read_only_js_object, src::objects::map::is_meta_map,
    src::objects::objects::is_callable, src::objects::oddball_predicates::is_undefined_object,
};

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FunctionMode {
    WithNameBit = 1 << 0,
    WithWritablePrototypeBit = 1 << 1,
    WithReadonlyPrototypeBit = 1 << 2,
    WithPrototypeBits = 6,
    /// Without prototype.
    FUNCTION_WITHOUT_PROTOTYPE = 0,
    FUNCTION_WITH_NAME_AND_WRITEABLE_PROTOTYPE = 3,
    FUNCTION_WITH_NAME_AND_READONLY_PROTOTYPE = 5,
}

impl FunctionMode {
    pub const METHOD_WITH_NAME: Self = Self::WithNameBit;

    /// With writable prototype.
    pub const FUNCTION_WITH_WRITEABLE_PROTOTYPE: Self = Self::WithWritablePrototypeBit;

    /// With readonly prototype.
    pub const FUNCTION_WITH_READONLY_PROTOTYPE: Self = Self::WithReadonlyPrototypeBit;
}

#[inline]
pub unsafe fn is_function_mode_with_prototype(function_mode: FunctionMode) -> bool {
    (function_mode as i32 & FunctionMode::WithPrototypeBits as i32) != 0
}

#[inline]
pub unsafe fn is_function_mode_with_writable_prototype(function_mode: FunctionMode) -> bool {
    (function_mode as i32 & FunctionMode::WithWritablePrototypeBit as i32) != 0
}

#[inline]
pub unsafe fn is_function_mode_with_name(function_mode: FunctionMode) -> bool {
    (function_mode as i32 & FunctionMode::WithNameBit as i32) != 0
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArrayStorageAllocationMode {
    DONT_INITIALIZE_ARRAY_ELEMENTS,
    INITIALIZE_ARRAY_ELEMENTS_WITH_HOLE,
}

/// Interface for handle based allocation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Factory {
    pub _empty: u8,
}

/// Helper class for creating JSFunction objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionBuilder {
    pub isolate: Ptr<Isolate>,
    pub sfi: DirectHandle<SharedFunctionInfo>,
    pub context: DirectHandle<Context>,
    pub maybe_map: MaybeDirectHandle<Map>,
    pub maybe_feedback_cell: MaybeDirectHandle<FeedbackCell>,
    pub maybe_code: MaybeDirectHandle<Code>,
    pub allocation_type: AllocationType,
}

impl JSFunctionBuilder {
    #[inline]
    pub unsafe fn set_map(&self, v: DirectHandle<Map>) -> Ptr<Self> {
        self.m().maybe_map = MaybeDirectHandle::from_direct_handle(v);
        self.p()
    }

    #[inline]
    pub unsafe fn set_allocation_type(&self, v: AllocationType) -> Ptr<Self> {
        self.m().allocation_type = v;
        self.p()
    }

    #[inline]
    pub unsafe fn set_feedback_cell(&self, v: DirectHandle<FeedbackCell>) -> Ptr<Self> {
        self.m().maybe_feedback_cell = MaybeDirectHandle::from_direct_handle(v);
        self.p()
    }

    /// Explicitly sets the initial Code object installed into the
    /// JSDispatchTable instead of querying SharedFunctionInfo::get_code.
    #[inline]
    pub unsafe fn set_code(&self, v: DirectHandle<Code>) -> Ptr<Self> {
        self.m().maybe_code = MaybeDirectHandle::from_direct_handle(v);
        self.p()
    }
}

/// Allows creation of InstructionStream objects. It provides two build
/// methods, one of which tries to gracefully handle allocation failure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeBuilder {
    pub isolate: Ptr<Isolate>,
    pub local_isolate: Ptr<LocalIsolate>,
    pub code_desc: Ptr<CodeDesc>,
    pub kind: CodeKind,
    pub self_reference: MaybeHandle<Object>,
    pub builtin: Builtin,
    pub inlined_bytecode_size: u32,
    pub osr_offset: BytecodeOffset,
    pub bytecode_offset_table: MaybeHandle<TrustedByteArray>,
    pub source_position_table: MaybeHandle<TrustedByteArray>,
    pub deoptimization_data: MaybeHandle<DeoptimizationData>,
    pub interpreter_data: MaybeHandle<Union<BytecodeArray, InterpreterData>>,
    pub profiler_data: Ptr<BasicBlockProfilerData>,
    pub is_context_specialized: bool,
    pub is_turbofanned: bool,
    pub stack_slots: u32,
    pub parameter_count: u16,
}

impl CodeBuilder {
    /// Sets the self-reference object in which a reference to the code object is
    /// stored. This allows generated code to reference its own InstructionStream
    /// object by using this handle.
    #[inline]
    pub unsafe fn set_self_reference(&self, self_reference: Handle<Object>) -> Ptr<Self> {
        rt::dcheck!(!self_reference.base.is_null());
        self.m().self_reference = MaybeHandle::from_handle_2(self_reference);
        self.p()
    }

    #[inline]
    pub unsafe fn set_builtin(&self, builtin: Builtin) -> Ptr<Self> {
        rt::dcheck!(!(builtin != builtin::NoBuiltinId) || !code_kind_is_js_function(self.kind));
        self.m().builtin = builtin;
        self.p()
    }

    #[inline]
    pub unsafe fn set_inlined_bytecode_size(&self, size: u32) -> Ptr<Self> {
        rt::dcheck!(!(size != 0) || code_kind_is_optimized_js_function(self.kind));
        self.m().inlined_bytecode_size = size;
        self.p()
    }

    #[inline]
    pub unsafe fn set_osr_offset(&self, offset: BytecodeOffset) -> Ptr<Self> {
        // DCHECK_IMPLIES(!offset.is_none(), CodeKindCanOSR(kind));
        self.m().osr_offset = offset;
        self.p()
    }

    #[inline]
    pub unsafe fn set_source_position_table(&self, table: Handle_2<TrustedByteArray>) -> Ptr<Self> {
        rt::dcheck!(!matches!(self.kind, CodeKind::BASELINE));
        rt::dcheck!(!table.base.is_null());
        self.m().source_position_table = MaybeHandle::<TrustedByteArray>::from_handle(table);
        self.p()
    }

    #[inline]
    pub unsafe fn set_bytecode_offset_table(&self, table: Handle_2<TrustedByteArray>) -> Ptr<Self> {
        rt::dcheck!(matches!(self.kind, CodeKind::BASELINE));
        rt::dcheck!(!table.base.is_null());
        self.m().bytecode_offset_table = MaybeHandle::<TrustedByteArray>::from_handle(table);
        self.p()
    }

    #[inline]
    pub unsafe fn set_deoptimization_data(&self, deopt_data: Handle_2<DeoptimizationData>) -> Ptr<Self> {
        rt::dcheck!(!matches!(self.kind, CodeKind::BASELINE));
        rt::dcheck!(!deopt_data.base.is_null());
        self.m().deoptimization_data = MaybeHandle::<DeoptimizationData>::from_handle(deopt_data);
        self.p()
    }

    #[inline]
    pub unsafe fn set_is_context_specialized(&self) -> Ptr<Self> {
        rt::dcheck!(!code_kind_is_unoptimized_js_function(self.kind));
        self.m().is_context_specialized = true;
        self.p()
    }

    #[inline]
    pub unsafe fn set_is_turbofanned(&self) -> Ptr<Self> {
        rt::dcheck!(!code_kind_is_unoptimized_js_function(self.kind));
        self.m().is_turbofanned = true;
        self.p()
    }

    #[inline]
    pub unsafe fn set_stack_slots(&self, stack_slots: i32) -> Ptr<Self> {
        self.m().stack_slots = stack_slots as u32;
        self.p()
    }

    #[inline]
    pub unsafe fn set_parameter_count(&self, parameter_count: u16) -> Ptr<Self> {
        self.m().parameter_count = parameter_count;
        self.p()
    }

    #[inline]
    pub unsafe fn set_profiler_data(&self, profiler_data: Ptr<BasicBlockProfilerData>) -> Ptr<Self> {
        self.m().profiler_data = profiler_data;
        self.p()
    }
}

impl Factory {
    #[inline]
    pub unsafe fn new_string_from_utf8_u8(
        &self,
        str_: Vector<u8>,
        utf8_variant: Utf8Variant,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        self.new_string_from_utf8_u8_unicode_config(str_, UnicodeConfig::new(utf8_variant), allocation)
    }

    #[inline]
    pub unsafe fn new_map_with_meta_map(
        &self,
        meta_map: DirectHandle<Map>,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle<Map> {
        self.new_map_with_meta_map_i32(
            meta_map,
            Map::SIZE,
            type_,
            instance_size,
            elements_kind,
            inobject_properties,
            allocation_type,
        )
    }

    #[inline]
    pub unsafe fn new_js_array(
        &self,
        capacity: i32,
        mut elements_kind: ElementsKind,
        allocation: AllocationType,
    ) -> Handle_2<JSArray> {
        if capacity != 0 {
            elements_kind = get_holey_elements_kind(elements_kind);
        }
        self.new_js_array_elements_kind(
            elements_kind,
            0,
            capacity as u32,
            ArrayStorageAllocationMode::INITIALIZE_ARRAY_ELEMENTS_WITH_HOLE,
            allocation,
        )
    }

    #[inline]
    pub unsafe fn new_error_js_function_js_function(
        &self,
        constructor: DirectHandle<JSFunction>,
        template_index: MessageTemplate,
    ) -> DirectHandle<JSObject> {
        DirectHandle::from_handle(self.new_error_js_function_with_args(
            constructor,
            template_index,
            vector_of_initializer_list(initializer_list::<DirectHandle<Object, Handle<Object>>>::new()),
        ))
    }

    #[inline]
    pub unsafe fn new_error_js_function_js_array_buffer(
        &self,
        constructor: DirectHandle<JSFunction>,
        template_index: MessageTemplate,
        args: DirectHandle<JSArrayBuffer>,
    ) -> DirectHandle<JSObject> {
        DirectHandle::from_handle(self.new_error_js_function_with_args(
            constructor,
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_array_buffer(args),
            ])),
        ))
    }

    #[inline]
    pub unsafe fn new_error_js_function_js_object(
        &self,
        constructor: DirectHandle<JSFunction>,
        template_index: MessageTemplate,
        args: DirectHandle<JSObject>,
    ) -> DirectHandle<JSObject> {
        DirectHandle::from_handle(self.new_error_js_function_with_args(
            constructor,
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(args),
            ])),
        ))
    }

    #[inline]
    pub unsafe fn new_error_js_function_js_receiver(
        &self,
        constructor: DirectHandle<JSFunction>,
        template_index: MessageTemplate,
        args: DirectHandle<JSReceiver>,
    ) -> DirectHandle<JSObject> {
        DirectHandle::from_handle(self.new_error_js_function_with_args(
            constructor,
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(args),
            ])),
        ))
    }

    #[inline]
    pub unsafe fn new_error_js_function_string_direct_handle(
        &self,
        constructor: DirectHandle<JSFunction>,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
    ) -> DirectHandle<JSObject> {
        DirectHandle::from_handle(self.new_error_js_function_with_args(
            constructor,
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args),
            ])),
        ))
    }

    #[inline]
    pub unsafe fn new_error_js_function_object(
        &self,
        constructor: DirectHandle<JSFunction>,
        template_index: MessageTemplate,
        args: Handle<Object>,
    ) -> DirectHandle<JSObject> {
        DirectHandle::from_handle(self.new_error_js_function_with_args(
            constructor,
            template_index,
            vector_of_initializer_list(initializer_list::of(&[DirectHandle::<Object, Handle<Object>>::from_handle(
                args,
            )])),
        ))
    }

    #[inline]
    pub unsafe fn new_error_js_function_string_handle(
        &self,
        constructor: DirectHandle<JSFunction>,
        template_index: MessageTemplate,
        args: Handle_2<String>,
    ) -> DirectHandle<JSObject> {
        DirectHandle::from_handle(self.new_error_js_function_with_args(
            constructor,
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
            ])),
        ))
    }

    #[inline]
    pub unsafe fn shadow_realm_new_type_error_copy(
        &self,
        original: DirectHandle<Object, Handle<Object>>,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
    ) -> DirectHandle<JSObject> {
        self.shadow_realm_new_type_error_copy_object(
            original,
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_error(&self, template_index: MessageTemplate) -> Handle_2<JSObject> {
        self.new_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::<DirectHandle<Object, Handle<Object>>>::new()),
        )
    }

    #[inline]
    pub unsafe fn new_error_with_args_string(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
    ) -> Handle_2<JSObject> {
        self.new_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_error_with_args_object(
        &self,
        template_index: MessageTemplate,
        args: Handle<Object>,
    ) -> Handle_2<JSObject> {
        self.new_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[DirectHandle::<Object, Handle<Object>>::from_handle(
                args,
            )])),
        )
    }

    #[inline]
    pub unsafe fn new_error_with_2_args(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
        args_2: Handle_2<String>,
    ) -> Handle_2<JSObject> {
        self.new_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_eval_error(&self, template_index: MessageTemplate) -> Handle_2<JSObject> {
        self.new_eval_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::<DirectHandle<Object, Handle<Object>>>::new()),
        )
    }

    #[inline]
    pub unsafe fn new_eval_error_with_args_object(
        &self,
        template_index: MessageTemplate,
        args: Handle<Object>,
    ) -> Handle_2<JSObject> {
        self.new_eval_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[DirectHandle::<Object, Handle<Object>>::from_handle(
                args,
            )])),
        )
    }

    #[inline]
    pub unsafe fn new_eval_error_with_args_string(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
    ) -> Handle_2<JSObject> {
        self.new_eval_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_range_error(&self, template_index: MessageTemplate) -> Handle_2<JSObject> {
        self.new_range_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::<DirectHandle<Object, Handle<Object>>>::new()),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_3_args_object(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<Object, Handle<Object>>,
        args_2: Handle_2<String>,
        args_3: DirectHandle<String>,
    ) -> Handle_2<JSObject> {
        self.new_range_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                args,
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args_2),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args_3),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_args_object(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<JSObject> {
        self.new_range_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[args])),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_3_args_string_direct_handle(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
        args_2: DirectHandle<String>,
        args_3: DirectHandle<String>,
    ) -> Handle_2<JSObject> {
        self.new_range_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args_2),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args_3),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_args_string_direct_handle(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
    ) -> Handle_2<JSObject> {
        self.new_range_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_args_number_direct_handle(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<Number, Handle<Number>>,
    ) -> Handle_2<JSObject> {
        self.new_range_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_number(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_2_args_js_receiver(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<InternalizedString>,
        args_2: DirectHandle<JSReceiver>,
    ) -> Handle_2<JSObject> {
        self.new_range_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_internalized_string(args),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_2_args_object_direct_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<InternalizedString>,
        args_2: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<JSObject> {
        self.new_range_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_internalized_string(args),
                args_2,
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_2_args_string_direct_handle_internalized_string(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<InternalizedString>,
        args_2: DirectHandle<String>,
    ) -> Handle_2<JSObject> {
        self.new_range_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_internalized_string(args),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_args_internalized_string(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<InternalizedString>,
    ) -> Handle_2<JSObject> {
        self.new_range_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_internalized_string(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_2_args_string_direct_handle_string(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
        args_2: DirectHandle<String>,
    ) -> Handle_2<JSObject> {
        self.new_range_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_2_args_object_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
        args_2: Handle<Object>,
    ) -> Handle_2<JSObject> {
        self.new_range_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
                DirectHandle::<Object, Handle<Object>>::from_handle(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_3_args_string_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
        args_2: Handle_2<String>,
        args_3: Handle<Object>,
    ) -> Handle_2<JSObject> {
        self.new_range_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args_2),
                DirectHandle::<Object, Handle<Object>>::from_handle(args_3),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_2_args_string_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
        args_2: Handle_2<String>,
    ) -> Handle_2<JSObject> {
        self.new_range_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_args_string_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
    ) -> Handle_2<JSObject> {
        self.new_range_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_args_number_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle<Number>,
    ) -> Handle_2<JSObject> {
        self.new_range_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_number(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_reference_error(&self, template_index: MessageTemplate) -> Handle_2<JSObject> {
        self.new_reference_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::<DirectHandle<Object, Handle<Object>>>::new()),
        )
    }

    #[inline]
    pub unsafe fn new_reference_error_with_args_name_direct_handle(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<Name>,
    ) -> Handle_2<JSObject> {
        self.new_reference_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_reference_error_with_args_string_direct_handle(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
    ) -> Handle_2<JSObject> {
        self.new_reference_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_reference_error_with_args_name_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<Name>,
    ) -> Handle_2<JSObject> {
        self.new_reference_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_name(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_reference_error_with_args_object(
        &self,
        template_index: MessageTemplate,
        args: Handle<Object>,
    ) -> Handle_2<JSObject> {
        self.new_reference_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[DirectHandle::<Object, Handle<Object>>::from_handle(
                args,
            )])),
        )
    }

    #[inline]
    pub unsafe fn new_reference_error_with_args_string_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
    ) -> Handle_2<JSObject> {
        self.new_reference_error_with_args_object_2(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_suppressed_error(&self, template_index: MessageTemplate) -> Handle_2<JSObject> {
        self.new_suppressed_error_with_args(
            template_index,
            vector_of_initializer_list(initializer_list::<DirectHandle<Object, Handle<Object>>>::new()),
        )
    }

    #[inline]
    pub unsafe fn new_syntax_error(&self, template_index: MessageTemplate) -> Handle_2<JSObject> {
        self.new_syntax_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::<DirectHandle<Object, Handle<Object>>>::new()),
        )
    }

    #[inline]
    pub unsafe fn new_syntax_error_with_3_args(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
        args_2: DirectHandle<String>,
        args_3: DirectHandle<String>,
    ) -> Handle_2<JSObject> {
        self.new_syntax_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args_2),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args_3),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_syntax_error_with_2_args_direct_handle_direct_handle(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
        args_2: DirectHandle<String>,
    ) -> Handle_2<JSObject> {
        self.new_syntax_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_syntax_error_with_2_args_direct_handle_handle(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
        args_2: Handle_2<String>,
    ) -> Handle_2<JSObject> {
        self.new_syntax_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args),
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_syntax_error_with_args_direct_handle(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
    ) -> Handle_2<JSObject> {
        self.new_syntax_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_syntax_error_with_2_args_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
        args_2: DirectHandle<String>,
    ) -> Handle_2<JSObject> {
        self.new_syntax_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_syntax_error_with_args_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
    ) -> Handle_2<JSObject> {
        self.new_syntax_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error(&self, template_index: MessageTemplate) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::<DirectHandle<Object, Handle<Object>>>::new()),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_heap_object_direct_handle(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<HeapObject>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_js_object(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<JSObject>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_js_receiver(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<JSReceiver>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_js_temporal_plain_date(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<JSTemporalPlainDate>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_temporal_plain_date(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_js_temporal_plain_month_day(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<JSTemporalPlainMonthDay>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_temporal_plain_month_day(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_js_temporal_plain_time(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<JSTemporalPlainTime>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_temporal_plain_time(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_js_temporal_plain_year_month(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<JSTemporalPlainYearMonth>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_temporal_plain_year_month(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_js_object_direct_handle(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<Name>,
        args_2: DirectHandle<JSObject>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(args),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_object_direct_handle_name(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<Name>,
        args_2: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(args),
                args_2,
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_js_any_direct_handle_name(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<Name>,
        args_2: DirectHandle<JSAny, Handle<JSAny>>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(args),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_3_args_name_js_module_namespace(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<Name>,
        args_2: Handle_2<String>,
        args_3: DirectHandle<JSModuleNamespace>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(args),
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args_2),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_module_namespace(args_3),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_3_args_name_js_receiver(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<Name>,
        args_2: Handle_2<String>,
        args_3: DirectHandle<JSReceiver>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(args),
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args_2),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(args_3),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_3_args_name_object(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<Name>,
        args_2: Handle<JSAny>,
        args_3: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(args),
                DirectHandle::<Object, Handle<Object>>::from_handle_js_any(args_2),
                args_3,
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_name_direct_handle(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<Name>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_name_object(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<Object, Handle<Object>>,
        args_2: DirectHandle<Name>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                args,
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_object_direct_handle_object(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<Object, Handle<Object>>,
        args_2: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[args, args_2])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_string_direct_handle_object(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<Object, Handle<Object>>,
        args_2: DirectHandle<String>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                args,
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_3_args_object_direct_handle(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<Object, Handle<Object>>,
        args_2: Handle_2<String>,
        args_3: DirectHandle<JSAny, Handle<JSAny>>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                args,
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args_2),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(args_3),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_object_direct_handle(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(template_index, vector_of_initializer_list(initializer_list::of(&[args])))
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_name_string(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
        args_2: DirectHandle<Name>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_object_direct_handle_string_direct_handle(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
        args_2: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args),
                args_2,
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_3_args_string_direct_handle(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
        args_2: DirectHandle<String>,
        args_3: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args_2),
                args_3,
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_symbol(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
        args_2: DirectHandle<Symbol>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_symbol(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_string_handle_direct_handle(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
        args_2: Handle_2<String>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args),
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_string_direct_handle(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_string_direct_handle_js_any(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<JSAny, Handle<JSAny>>,
        args_2: DirectHandle<String>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(args),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_js_any_direct_handle(
        &self,
        template_index: MessageTemplate,
        args: DirectHandle<JSAny, Handle<JSAny>>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_boolean(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<Boolean>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_boolean(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_heap_object_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<HeapObject>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_heap_object(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_object_direct_handle_internalized_string(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<InternalizedString>,
        args_2: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_internalized_string(args),
                args_2,
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_3_args_internalized_string(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<InternalizedString>,
        args_2: Handle_2<String>,
        args_3: DirectHandle<JSArray>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_internalized_string(args),
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args_2),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_array(args_3),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_internalized_string(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<InternalizedString>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_internalized_string(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_name_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<Name>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_name(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_internalized_string_null(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<Null>,
        args_2: Handle_2<InternalizedString>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_null(args),
                DirectHandle::<Object, Handle<Object>>::from_handle_internalized_string(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_3_args_object_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle<Object>,
        args_2: DirectHandle<Name>,
        args_3: DirectHandle<JSReceiver>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle(args),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(args_2),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(args_3),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_object_handle_object(
        &self,
        template_index: MessageTemplate,
        args: Handle<Object>,
        args_2: Handle<Object>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle(args),
                DirectHandle::<Object, Handle<Object>>::from_handle(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_object_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle<Object>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[DirectHandle::<Object, Handle<Object>>::from_handle(
                args,
            )])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_js_array_buffer_direct_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
        args_2: DirectHandle<JSArrayBuffer>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_array_buffer(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_js_receiver_direct_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
        args_2: DirectHandle<JSReceiver>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_js_typed_array(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
        args_2: DirectHandle<JSTypedArray>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_typed_array(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_object_direct_handle_string_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
        args_2: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
                args_2,
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_js_any_direct_handle_string(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
        args_2: DirectHandle<JSAny, Handle<JSAny>>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_internalized_string_string(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
        args_2: Handle_2<InternalizedString>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
                DirectHandle::<Object, Handle<Object>>::from_handle_internalized_string(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_js_array_buffer_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
        args_2: Handle_2<JSArrayBuffer>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
                DirectHandle::<Object, Handle<Object>>::from_handle_js_array_buffer(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_js_object_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
        args_2: Handle_2<JSObject>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
                DirectHandle::<Object, Handle<Object>>::from_handle_js_object(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_js_receiver_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
        args_2: Handle_2<JSReceiver>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
                DirectHandle::<Object, Handle<Object>>::from_handle_js_receiver(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_3_args_string_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
        args_2: Handle<Object>,
        args_3: Handle_2<String>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
                DirectHandle::<Object, Handle<Object>>::from_handle(args_2),
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args_3),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_object_handle_string(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
        args_2: Handle<Object>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
                DirectHandle::<Object, Handle<Object>>::from_handle(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_string_handle_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
        args_2: Handle_2<String>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_js_any_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
        args_2: Handle<JSAny>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
                DirectHandle::<Object, Handle<Object>>::from_handle_js_any(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_string_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<String>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_symbol(
        &self,
        template_index: MessageTemplate,
        args: Handle_2<Symbol>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_symbol(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_js_any_handle(
        &self,
        template_index: MessageTemplate,
        args: Handle<JSAny>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_js_any(args),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_js_array(
        &self,
        template_index: MessageTemplate,
        args: Handle<Number>,
        args_2: DirectHandle<JSArray>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_number(args),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_array(args_2),
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_2_args_object_direct_handle_number(
        &self,
        template_index: MessageTemplate,
        args: Handle<Number>,
        args_2: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<JSObject> {
        self.new_type_error_with_args_object(
            template_index,
            vector_of_initializer_list(initializer_list::of(&[
                DirectHandle::<Object, Handle<Object>>::from_handle_number(args),
                args_2,
            ])),
        )
    }

    #[inline]
    pub unsafe fn new_wasm_suspend_error(&self, template_index: MessageTemplate) -> Handle_2<JSObject> {
        self.new_wasm_suspend_error_with_args(
            template_index,
            vector_of_initializer_list(initializer_list::<DirectHandle<Object, Handle<Object>>>::new()),
        )
    }

    #[inline]
    pub unsafe fn new_wasm_runtime_error(&self, template_index: MessageTemplate) -> Handle_2<JSObject> {
        self.new_wasm_runtime_error_with_args(
            template_index,
            vector_of_initializer_list(initializer_list::<DirectHandle<Object, Handle<Object>>>::new()),
        )
    }

    pub unsafe fn size_to_string_raw(p0: *mut Self, p1: usize, p2: bool) -> Handle_2<String> {
        (*p0).size_to_string(p1, p2)
    }

    #[inline]
    pub unsafe fn uint32_to_string(&self, value: u32, check_cache: bool) -> DirectHandle<String> {
        DirectHandle::from_handle(self.size_to_string(value as usize, check_cache))
    }

    #[inline]
    pub unsafe fn new_for_test(&self, map: DirectHandle<Map>, allocation: AllocationType) -> TaggedHeapObject {
        self.make(map, allocation)
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> {
        // Downcast to the privately inherited sub-class using c-style casts to
        // avoid undefined behavior (as static_cast cannot cast across private
        // bases).
        // NOLINTNEXTLINE (google-readability-casting)
        // NOLINT(readability/casting)
        self.p().cast()
    }
}

rt::derives!(Factory as FactoryBase<Factory>);

impl Factory {
    #[inline]
    pub unsafe fn api_private_symbol_table(&self) -> Handle_2<RegisteredSymbolTable> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::ApiPrivateSymbolTable))
    }

    #[inline]
    pub unsafe fn api_symbol_table(&self) -> Handle_2<RegisteredSymbolTable> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::ApiSymbolTable))
    }

    #[inline]
    pub unsafe fn arguments_iterator_accessor(&self) -> Handle_2<AccessorInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::ArgumentsIteratorAccessor))
    }

    #[inline]
    pub unsafe fn array_buffer_detaching_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::ArrayBufferDetachingProtector))
    }

    #[inline]
    pub unsafe fn array_buffer_mutable_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::ArrayBufferMutableProtector))
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_fulfilled_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::ArrayFromAsyncArrayLikeOnFulfilledSharedFun),
        )
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_rejected_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::ArrayFromAsyncArrayLikeOnRejectedSharedFun),
        )
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_fulfilled_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::ArrayFromAsyncIterableOnFulfilledSharedFun),
        )
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_rejected_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::ArrayFromAsyncIterableOnRejectedSharedFun),
        )
    }

    #[inline]
    pub unsafe fn array_iterator_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::ArrayIteratorProtector))
    }

    #[inline]
    pub unsafe fn array_length_accessor(&self) -> Handle_2<AccessorInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::ArrayLengthAccessor))
    }

    #[inline]
    pub unsafe fn array_species_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::ArraySpeciesProtector))
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_fulfilled_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::AsyncDisposableStackOnFulfilledSharedFun),
        )
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_rejected_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::AsyncDisposableStackOnRejectedSharedFun),
        )
    }

    #[inline]
    pub unsafe fn async_dispose_from_sync_dispose_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::AsyncDisposeFromSyncDisposeSharedFun))
    }

    #[inline]
    pub unsafe fn async_from_sync_iterator_close_sync_and_rethrow_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun),
        )
    }

    #[inline]
    pub unsafe fn async_function_await_reject_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::AsyncFunctionAwaitRejectClosureSharedFun),
        )
    }

    #[inline]
    pub unsafe fn async_function_await_resolve_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::AsyncFunctionAwaitResolveClosureSharedFun),
        )
    }

    #[inline]
    pub unsafe fn async_generator_await_reject_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::AsyncGeneratorAwaitRejectClosureSharedFun),
        )
    }

    #[inline]
    pub unsafe fn async_generator_await_resolve_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::AsyncGeneratorAwaitResolveClosureSharedFun),
        )
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_reject_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::AsyncGeneratorReturnClosedRejectClosureSharedFun),
        )
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_resolve_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::AsyncGeneratorReturnClosedResolveClosureSharedFun),
        )
    }

    #[inline]
    pub unsafe fn async_generator_return_resolve_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::AsyncGeneratorReturnResolveClosureSharedFun),
        )
    }

    #[inline]
    pub unsafe fn async_generator_yield_with_await_resolve_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::AsyncGeneratorYieldWithAwaitResolveClosureSharedFun),
        )
    }

    #[inline]
    pub unsafe fn async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        &self,
    ) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate()
                .roots_table()
                .index_mut(RootIndex::AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun),
        )
    }

    #[inline]
    pub unsafe fn async_iterator_value_unwrap_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::AsyncIteratorValueUnwrapSharedFun))
    }

    #[inline]
    pub unsafe fn basic_block_profiling_data(&self) -> Handle_2<ArrayList> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::BasicBlockProfilingData))
    }

    #[inline]
    pub unsafe fn bound_function_length_accessor(&self) -> Handle_2<AccessorInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::BoundFunctionLengthAccessor))
    }

    #[inline]
    pub unsafe fn bound_function_name_accessor(&self) -> Handle_2<AccessorInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::BoundFunctionNameAccessor))
    }

    #[inline]
    pub unsafe fn builtins_constants_table(&self) -> Handle_2<FixedArray> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::BuiltinsConstantsTable))
    }

    #[inline]
    pub unsafe fn cached_bigint_divisor(&self) -> Handle<Object> {
        Handle::with_location(self.isolate().roots_table().index_mut(RootIndex::CachedBigIntDivisor))
    }

    #[inline]
    pub unsafe fn construct_stub_create_deopt_pc_offset(&self) -> Handle<Smi> {
        Handle::with_location(self.isolate().roots_table().index_mut(RootIndex::ConstructStubCreateDeoptPCOffset))
    }

    #[inline]
    pub unsafe fn construct_stub_invoke_deopt_pc_offset(&self) -> Handle<Smi> {
        Handle::with_location(self.isolate().roots_table().index_mut(RootIndex::ConstructStubInvokeDeoptPCOffset))
    }

    #[inline]
    pub unsafe fn current_microtask(&self) -> Handle_2<HeapObject> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::CurrentMicrotask))
    }

    #[inline]
    pub unsafe fn deopt_pc_offset_after_adapt_shadow_stack(&self) -> Handle<Smi> {
        Handle::with_location(self.isolate().roots_table().index_mut(RootIndex::DeoptPCOffsetAfterAdaptShadowStack))
    }

    #[inline]
    pub unsafe fn detached_contexts(&self) -> Handle_2<WeakArrayList> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::DetachedContexts))
    }

    #[inline]
    pub unsafe fn double_string_cache(&self) -> Handle_2<DoubleStringCache> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::DoubleStringCache))
    }

    #[inline]
    pub unsafe fn empty_protected_fixed_array(&self) -> Handle_2<ProtectedFixedArray> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::EmptyProtectedFixedArray))
    }

    #[inline]
    pub unsafe fn empty_protected_weak_fixed_array(&self) -> Handle_2<ProtectedWeakFixedArray> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::EmptyProtectedWeakFixedArray))
    }

    #[inline]
    pub unsafe fn empty_script(&self) -> Handle_2<Script> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::EmptyScript))
    }

    #[inline]
    pub unsafe fn empty_trusted_byte_array(&self) -> Handle_2<TrustedByteArray> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::EmptyTrustedByteArray))
    }

    #[inline]
    pub unsafe fn empty_trusted_fixed_array(&self) -> Handle_2<TrustedFixedArray> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::EmptyTrustedFixedArray))
    }

    #[inline]
    pub unsafe fn empty_trusted_weak_fixed_array(&self) -> Handle_2<TrustedWeakFixedArray> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::EmptyTrustedWeakFixedArray))
    }

    #[inline]
    pub unsafe fn empty_wasm_dispatch_table(&self) -> Handle_2<WasmDispatchTable> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::EmptyWasmDispatchTable))
    }

    #[inline]
    pub unsafe fn error_stack_getter_fun_template(&self) -> Handle_2<FunctionTemplateInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::ErrorStackGetterSharedFun))
    }

    #[inline]
    pub unsafe fn error_stack_setter_fun_template(&self) -> Handle_2<FunctionTemplateInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::ErrorStackSetterSharedFun))
    }

    #[inline]
    pub unsafe fn feedback_vectors_for_profiling_tools(&self) -> Handle<Object> {
        Handle::with_location(self.isolate().roots_table().index_mut(RootIndex::FeedbackVectorsForProfilingTools))
    }

    #[inline]
    pub unsafe fn function_length_accessor(&self) -> Handle_2<AccessorInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::FunctionLengthAccessor))
    }

    #[inline]
    pub unsafe fn function_name_accessor(&self) -> Handle_2<AccessorInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::FunctionNameAccessor))
    }

    #[inline]
    pub unsafe fn function_prototype_accessor(&self) -> Handle_2<AccessorInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::FunctionPrototypeAccessor))
    }

    #[inline]
    pub unsafe fn functions_marked_for_disabled_eager_inlining(&self) -> Handle<Object> {
        Handle::with_location(
            self.isolate().roots_table().index_mut(RootIndex::FunctionsMarkedForDisabledEagerInlining),
        )
    }

    #[inline]
    pub unsafe fn functions_marked_for_manual_optimization(&self) -> Handle<Object> {
        Handle::with_location(self.isolate().roots_table().index_mut(RootIndex::FunctionsMarkedForManualOptimization))
    }

    #[inline]
    pub unsafe fn interpreter_entry_return_pc_offset(&self) -> Handle<Smi> {
        Handle::with_location(self.isolate().roots_table().index_mut(RootIndex::InterpreterEntryReturnPCOffset))
    }

    #[inline]
    pub unsafe fn is_concat_spreadable_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::IsConcatSpreadableProtector))
    }

    #[inline]
    pub unsafe fn js_to_wasm_wrappers(&self) -> Handle_2<ProtectedWeakFixedArray> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::JSToWasmWrappers))
    }

    #[inline]
    pub unsafe fn last_debugging_id(&self) -> Handle<Smi> {
        Handle::with_location(self.isolate().roots_table().index_mut(RootIndex::LastDebuggingId))
    }

    #[inline]
    pub unsafe fn last_script_id(&self) -> Handle<Smi> {
        Handle::with_location(self.isolate().roots_table().index_mut(RootIndex::LastScriptId))
    }

    #[inline]
    pub unsafe fn last_stack_trace_id(&self) -> Handle<Smi> {
        Handle::with_location(self.isolate().roots_table().index_mut(RootIndex::LastStackTraceId))
    }

    #[inline]
    pub unsafe fn lazy_closure_accessor(&self) -> Handle_2<AccessorInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::InstantiateLazyClosureAccessor))
    }

    #[inline]
    pub unsafe fn locals_block_list_cache(&self) -> Handle_2<HeapObject> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::DebugLocalsBlockListCache))
    }

    #[inline]
    pub unsafe fn map_iterator_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::MapIteratorProtector))
    }

    #[inline]
    pub unsafe fn materialized_objects(&self) -> Handle_2<FixedArray> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::MaterializedObjects))
    }

    #[inline]
    pub unsafe fn mega_dom_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::MegaDOMProtector))
    }

    #[inline]
    pub unsafe fn message_listeners(&self) -> Handle_2<ArrayList> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::MessageListeners))
    }

    #[inline]
    pub unsafe fn module_namespace_property_accessor(&self) -> Handle_2<AccessorInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::ModuleNamespaceEntryAccessor))
    }

    #[inline]
    pub unsafe fn next_cached_bigint_divisor(&self) -> Handle<Object> {
        Handle::with_location(self.isolate().roots_table().index_mut(RootIndex::NextCachedBigIntDivisor))
    }

    #[inline]
    pub unsafe fn next_template_serial_number(&self) -> Handle<Smi> {
        Handle::with_location(self.isolate().roots_table().index_mut(RootIndex::NextTemplateSerialNumber))
    }

    #[inline]
    pub unsafe fn no_date_time_configuration_change_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::NoDateTimeConfigurationChangeProtector),
        )
    }

    #[inline]
    pub unsafe fn no_elements_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::NoElementsProtector))
    }

    #[inline]
    pub unsafe fn no_profiling_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::NoProfilingProtector))
    }

    #[inline]
    pub unsafe fn no_undetectable_objects_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::NoUndetectableObjectsProtector))
    }

    #[inline]
    pub unsafe fn number_string_not_regexp_like_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::NumberStringNotRegexpLikeProtector))
    }

    #[inline]
    pub unsafe fn promise_all_resolve_element_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::PromiseAllResolveElementClosureSharedFun),
        )
    }

    #[inline]
    pub unsafe fn promise_all_settled_reject_element_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::PromiseAllSettledRejectElementClosureSharedFun),
        )
    }

    #[inline]
    pub unsafe fn promise_all_settled_resolve_element_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::PromiseAllSettledResolveElementClosureSharedFun),
        )
    }

    #[inline]
    pub unsafe fn promise_any_reject_element_closure_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::PromiseAnyRejectElementClosureSharedFun),
        )
    }

    #[inline]
    pub unsafe fn promise_capability_default_reject_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::PromiseCapabilityDefaultRejectSharedFun),
        )
    }

    #[inline]
    pub unsafe fn promise_capability_default_resolve_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::PromiseCapabilityDefaultResolveSharedFun),
        )
    }

    #[inline]
    pub unsafe fn promise_catch_finally_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::PromiseCatchFinallySharedFun))
    }

    #[inline]
    pub unsafe fn promise_get_capabilities_executor_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::PromiseGetCapabilitiesExecutorSharedFun),
        )
    }

    #[inline]
    pub unsafe fn promise_hook_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::PromiseHookProtector))
    }

    #[inline]
    pub unsafe fn promise_resolve_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::PromiseResolveProtector))
    }

    #[inline]
    pub unsafe fn promise_species_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::PromiseSpeciesProtector))
    }

    #[inline]
    pub unsafe fn promise_then_finally_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::PromiseThenFinallySharedFun))
    }

    #[inline]
    pub unsafe fn promise_then_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::PromiseThenProtector))
    }

    #[inline]
    pub unsafe fn promise_thrower_finally_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::PromiseThrowerFinallySharedFun))
    }

    #[inline]
    pub unsafe fn promise_value_thunk_finally_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::PromiseValueThunkFinallySharedFun))
    }

    #[inline]
    pub unsafe fn proxy_revoke_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::ProxyRevokeSharedFun))
    }

    #[inline]
    pub unsafe fn public_symbol_table(&self) -> Handle_2<RegisteredSymbolTable> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::PublicSymbolTable))
    }

    #[inline]
    pub unsafe fn regexp_match_global_atom_cache(&self) -> Handle_2<FixedArray> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::RegExpMatchGlobalAtomCache))
    }

    #[inline]
    pub unsafe fn regexp_multiple_cache(&self) -> Handle_2<FixedArray> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::RegExpMultipleCache))
    }

    #[inline]
    pub unsafe fn regexp_species_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::RegExpSpeciesProtector))
    }

    #[inline]
    pub unsafe fn regexp_split_cache(&self) -> Handle_2<FixedArray> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::RegExpSplitCache))
    }

    #[inline]
    pub unsafe fn script_list(&self) -> Handle_2<WeakArrayList> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::ScriptList))
    }

    #[inline]
    pub unsafe fn serialized_global_proxy_sizes(&self) -> Handle_2<FixedArray> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::SerializedGlobalProxySizes))
    }

    #[inline]
    pub unsafe fn serialized_objects(&self) -> Handle_2<HeapObject> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::SerializedObjects))
    }

    #[inline]
    pub unsafe fn set_iterator_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::SetIteratorProtector))
    }

    #[inline]
    pub unsafe fn shadow_realm_import_value_fulfilled_shared_fun(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::ShadowRealmImportValueFulfilledSharedFun),
        )
    }

    #[inline]
    pub unsafe fn shared_wasm_memories(&self) -> Handle_2<WeakArrayList> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::SharedWasmMemories))
    }

    #[inline]
    pub unsafe fn short_string_cache(&self) -> Handle_2<FixedArray> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::ShortStringCache))
    }

    #[inline]
    pub unsafe fn smi_string_cache(&self) -> Handle_2<SmiStringCache> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::SmiStringCache))
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_fulfilled_sfi(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::SourceTextModuleExecuteAsyncModuleFulfilledSFI),
        )
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_rejected_sfi(&self) -> Handle_2<SharedFunctionInfo> {
        Handle_2::with_location(
            self.isolate().roots_table().index_mut(RootIndex::SourceTextModuleExecuteAsyncModuleRejectedSFI),
        )
    }

    #[inline]
    pub unsafe fn string_iterator_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::StringIteratorProtector))
    }

    #[inline]
    pub unsafe fn string_length_accessor(&self) -> Handle_2<AccessorInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::StringLengthAccessor))
    }

    #[inline]
    pub unsafe fn string_length_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::StringLengthProtector))
    }

    #[inline]
    pub unsafe fn string_split_cache(&self) -> Handle_2<FixedArray> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::StringSplitCache))
    }

    #[inline]
    pub unsafe fn string_wrapper_to_primitive_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::StringWrapperToPrimitiveProtector))
    }

    #[inline]
    pub unsafe fn typed_array_species_protector(&self) -> Handle_2<PropertyCell> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::TypedArraySpeciesProtector))
    }

    #[inline]
    pub unsafe fn value_unavailable_accessor(&self) -> Handle_2<AccessorInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::ValueUnavailableAccessor))
    }

    #[inline]
    pub unsafe fn wasm_canonical_rtts(&self) -> Handle_2<WeakFixedArray> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::WasmCanonicalRtts))
    }

    #[inline]
    pub unsafe fn wasm_shared_canonical_rtts(&self) -> Handle_2<WeakFixedArray> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::WasmSharedCanonicalRtts))
    }

    #[inline]
    pub unsafe fn weak_refs_keep_during_job(&self) -> Handle_2<HeapObject> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::WeakRefsKeepDuringJob))
    }

    #[inline]
    pub unsafe fn wrapped_function_length_accessor(&self) -> Handle_2<AccessorInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::WrappedFunctionLengthAccessor))
    }

    #[inline]
    pub unsafe fn wrapped_function_name_accessor(&self) -> Handle_2<AccessorInfo> {
        Handle_2::with_location(self.isolate().roots_table().index_mut(RootIndex::WrappedFunctionNameAccessor))
    }

    /// Internalized strings are created in the old generation (data space).
    /// TODO(b/42203211): InternalizeString and internalize_name are templatized so
    /// that passing a Handle<T> is not ambiguous when T is a subtype of String or
    /// Name (it could be implicitly converted both to Handle<String> and to
    /// DirectHandle<String>). Here, T should be a subtype of String, which is
    /// enforced by the second template argument and the similar restriction on
    /// Handle's constructor. When the migration to DirectHandle is complete,
    /// these functions can accept simply a DirectHandle<String> or
    /// DirectHandle<Name>.
    #[inline]
    pub unsafe fn internalize_string_seq_one_byte_string(
        &self,
        string: Handle_2<SeqOneByteString>,
    ) -> Handle_2<String> {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if is_internalized_string_heap_object(string.deref().base) {
            return Handle_2::from_handle(string);
        }
        Handle_2::from_handle(indirect_handle_with_isolate(
            self.isolate()
                .string_table()
                .lookup_string(self.isolate(), <DirectHandle<String>>::from_handle_seq_one_byte_string(string)),
            self.isolate(),
        ))
    }

    #[inline]
    pub unsafe fn internalize_string_seq_two_byte_string(
        &self,
        string: Handle_2<SeqTwoByteString>,
    ) -> Handle_2<String> {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if is_internalized_string_heap_object(string.deref().base) {
            return Handle_2::from_handle(string);
        }
        Handle_2::from_handle(indirect_handle_with_isolate(
            self.isolate()
                .string_table()
                .lookup_string(self.isolate(), <DirectHandle<String>>::from_handle_seq_two_byte_string(string)),
            self.isolate(),
        ))
    }

    #[inline]
    pub unsafe fn internalize_string_string(&self, string: Handle_2<String>) -> Handle_2<String> {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if is_internalized_string_heap_object(string.deref().base) {
            return string;
        }
        Handle_2::from_handle(indirect_handle_with_isolate(
            self.isolate().string_table().lookup_string(self.isolate(), DirectHandle::from_handle(string)),
            self.isolate(),
        ))
    }

    #[inline]
    pub unsafe fn internalize_name_name(&self, name: Handle_2<Name>) -> Handle_2<Name> {
        // T should be a subtype of Name, which is enforced by the second template
        // argument.
        if is_unique_name_name(name.deref()) {
            return name;
        }
        Handle_2::from_handle(indirect_handle_with_isolate(
            self.isolate().string_table().lookup_string(
                self.isolate(),
                DirectHandle::from_handle(cast::<String, Name, _, Handle_2<String>>(name)),
            ),
            self.isolate(),
        ))
    }

    #[inline]
    pub unsafe fn internalize_string_direct_handle_string(&self, string: DirectHandle<String>) -> DirectHandle<String> {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if is_internalized_string_heap_object(string.deref().base) {
            return string;
        }
        DirectHandle::from_direct_handle_internalized_string(
            self.isolate().string_table().lookup_string(self.isolate(), string),
        )
    }

    #[inline]
    pub unsafe fn internalize_name_name_2(&self, name: DirectHandle<Name>) -> DirectHandle<Name> {
        // T should be a subtype of Name, which is enforced by the second template
        // argument.
        if is_unique_name_name(name.deref()) {
            return name;
        }
        DirectHandle::from_direct_handle_internalized_string(
            self.isolate().string_table().lookup_string(self.isolate(), cast::<String, Name, _, _>(name)),
        )
    }

    /// String creation functions.  Most of the string creation functions take
    /// an AllocationType argument to optionally request that they be
    /// allocated in the old generation. Otherwise the default is
    /// AllocationType::Young.
    ///
    /// Creates a new String object.  There are two String encodings: one-byte and
    /// two-byte.  One should choose between the three string factory functions
    /// based on the encoding of the string buffer that the string is
    /// initialized from.
    ///   - ...FromOneByte (defined in FactoryBase) initializes the string from a
    ///     buffer that is Latin1 encoded (it does not check that the buffer is
    ///     Latin1 encoded) and the result will be Latin1 encoded.
    ///   - ...FromUtf8 initializes the string from a buffer that is UTF-8
    ///     encoded.  If the characters are all ASCII characters, the result
    ///     will be Latin1 encoded, otherwise it will converted to two-byte.
    ///   - ...FromTwoByte initializes the string from a buffer that is two-byte
    ///     encoded.  If the characters are all Latin1 characters, the result
    ///     will be converted to Latin1, otherwise it will be left as two-byte.
    ///
    /// One-byte strings are allocated in old space when used as keys in the
    /// SourceCodeCache.
    #[inline]
    // DCHECK_EQ(N, strlen(str) + 1);
    pub unsafe fn new_string_from_static_chars<const N: usize>(
        &self,
        str_: Ptr<[i8; N]>,
        allocation: AllocationType,
    ) -> Handle_2<String> {
        self.new_string_from_one_byte(static_one_byte_vector(str_), allocation).to_handle_checked()
    }

    /// Foreign objects are allocated in old space when allocated by the
    /// bootstrapper.
    pub unsafe fn new_foreign<const TAG: u16>(
        &self,
        addr: usize,
        allocation_type: AllocationType,
    ) -> Handle_2<Foreign> {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map = self.foreign_map().deref();
        let foreign = cast::<Foreign, HeapObject, _, Tagged<Foreign>>(self.allocate_raw_with_immortal_map(
            map.instance_size(),
            allocation_type,
            map,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        ));
        foreign.init_foreign_address::<TAG>(IsolateForSandbox::from_isolate(self.isolate()), addr);
        handle(foreign, self.isolate())
    }

    pub unsafe fn allocate_small_ordered_hash_table<T: Copy, const N: i32, const M: i32>(
        &self,
        map: DirectHandle<Map>,
        mut capacity: i32,
        allocation: AllocationType,
    ) -> Handle_2<T>
    where
        SmallOrderedHashTableImpl<T>: SetNumberOfBuckets + SetNumberOfElements + SetNumberOfDeletedElements,
    {
        // Capacity must be a power of two, since we depend on being able
        // to divide and multiple by 2 (LOAD_FACTOR) to derive capacity
        // from number of buckets. If we decide to change LOAD_FACTOR
        // to something other than 2, capacity should be stored as another
        // field of this object.
        // DCHECK_EQ(T::LOAD_FACTOR, 2);
        capacity = bit_ceil(SmallOrderedHashTable::MIN_CAPACITY.max(capacity) as u32) as i32;
        capacity = capacity.min(SmallOrderedHashTable::MAX_CAPACITY);
        // DCHECK_LT(0, capacity);
        // DCHECK_EQ(0, capacity % T::LOAD_FACTOR);
        let size = SmallOrderedHashTableImpl::<T>::size_for::<N, M>(capacity);
        let result = self.allocate_raw_with_immortal_map(
            size,
            allocation,
            map.deref(),
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let table = Handle_2::with_object(cast::<T, HeapObject, _, Tagged<T>>(result), self.isolate());
        table.arrow().arrow().cast::<SmallOrderedHashTableImpl<T>>().initialize::<M, N>(self.isolate(), capacity);
        table
    }

    pub unsafe fn internalize_sub_string_direct_handle<SeqString: Copy>(
        &self,
        string: DirectHandle<SeqString>,
        from: u32,
        length: u32,
    ) -> Handle_2<String>
    where
        SeqSubStringKey<SeqString>: Construct<SeqString> + IsMatch + PrepareForInsertion_2,
    {
        // Callers should handle the empty and one-char case themselves.
        // DCHECK_GT(length, 1);
        // DCHECK_IMPLIES(from == 0, length != string->length());
        rt::local!(
            SeqSubStringKey<SeqString>,
            key = <SeqSubStringKey<SeqString> as Construct<SeqString>>::construct(
                self.isolate(),
                string,
                from as i32,
                length as i32
            )
        );
        Handle_2::from_handle(self.internalize_string_with_key::<SeqSubStringKey<SeqString>>(key))
    }

    pub unsafe fn internalize_sub_string<SeqString: Copy>(
        &self,
        string: Handle_2<SeqString>,
        from: u32,
        length: u32,
    ) -> Handle_2<String>
    where
        SeqSubStringKey<SeqString>: Construct<SeqString> + IsMatch + PrepareForInsertion_2,
    {
        // Callers should handle the empty and one-char case themselves.
        // DCHECK_GT(length, 1);
        // DCHECK_IMPLIES(from == 0, length != string->length());
        rt::local!(
            SeqSubStringKey<SeqString>,
            key = <SeqSubStringKey<SeqString> as Construct<SeqString>>::construct(
                self.isolate(),
                <DirectHandle<SeqString>>::from_handle(string),
                from as i32,
                length as i32
            )
        );
        Handle_2::from_handle(self.internalize_string_with_key::<SeqSubStringKey<SeqString>>(key))
    }

    /// Creates an internalized copy of an external string. |string| must be
    /// of type StringClass.
    pub unsafe fn internalize_external_string<StringClass: Copy>(
        &self,
        string: DirectHandle<String>,
    ) -> DirectHandle<InternalizedString> {
        let map = self.get_in_place_internalized_string_map(string.map()).to_handle_checked();
        let external_string =
            cast::<StringClass, HeapObject, _, Tagged<StringClass>>(self.make(map, AllocationType::Old));
        external_string.arrow().cast::<ExternalString>().init_pointer_table_fields(self.isolate());
        let cast_string = cast::<StringClass, String, _, Tagged<StringClass>>(string.deref());
        external_string.arrow().cast::<String>().set_length(cast_string.arrow().cast::<String>().length());
        external_string.arrow().cast::<Name>().set_raw_hash_field(cast_string.arrow().cast::<Name>().raw_hash_field());
        self.isolate().heap_mut().register_external_string(Tagged::from_tagged(external_string));
        direct_handle_tagged(
            cast::<InternalizedString, StringClass, _, Tagged<InternalizedString>>(external_string),
            self.isolate(),
        )
    }

    // ------

    /// MetaMapProviderFunc is supposed to be a function returning Tagged<Map>.
    /// For example,  std::function<Tagged<Map>()>.
    #[inline(always)]
    pub unsafe fn new_map_impl(
        &self,
        meta_map_provider: impl Fn() -> Tagged<Map> + Copy,
        map_size: i32,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle_2<Map> {
        // DCHECK(!InstanceTypeChecker::MayHaveMapCheckFastCase(type));
        // DCHECK_IMPLIES(InstanceTypeChecker::is_js_object(type) && !Map::can_have_fast_transitionable_elements_kind(type),
        //     is_dictionary_elements_kind(elements_kind) || is_terminal_elements_kind(elements_kind));
        // DCHECK(allocation_type == AllocationType::Map || allocation_type == AllocationType::SharedMap);
        let result = self.allocator().allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
            map_size,
            allocation_type,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let roots = ReadOnlyRoots::from_isolate(self.isolate());
        result.set_map_after_allocation(self.isolate(), meta_map_provider(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        check_implies!(is_js_receiver(type_), V8HeapCompressionScheme::compress_object(result.base.ptr()) > crate::static_roots::NonJsReceiverMapLimit, c"InstanceTypeChecker::IsJSReceiver(type) implies V8HeapCompressionScheme::CompressObject(result.ptr()) > InstanceTypeChecker::kNonJsReceiverMapLimit");
        self.isolate().counters().maps_created().increment(1);
        handle(
            self.initialize_map(
                cast::<Map, HeapObject, _, _>(result),
                type_,
                instance_size,
                elements_kind,
                inobject_properties,
                roots,
                false,
            ),
            self.isolate(),
        )
    }

    pub unsafe fn copy_array_with_map<T: Copy, U: Copy>(
        &self,
        src: DirectHandle<T>,
        map: DirectHandle<Map>,
        allocation: AllocationType,
    ) -> Handle_2<T>
    where
        TaggedArrayBase<T, U>: CopyElements<T>,
    {
        let len = *Ptr::to(&mut src.arrow().arrow().arrow().cast::<FixedArrayBase>().length()).value_move();
        let new_object = self.allocate_raw_fixed_array(len, allocation);
        let no_gc = DisallowGarbageCollection::new();
        new_object.set_map_after_allocation(self.isolate(), map.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        let result = cast::<T, HeapObject, _, Tagged<T>>(new_object);
        initialize_length(result, len);
        // Copy the content.
        rt::object!(WriteBarrierModeScope, mut mode = result.arrow().cast::<HeapObject>().get_write_barrier_mode(no_gc));
        <TaggedArrayBase<T, U> as CopyElements<T>>::copy_elements(
            self.isolate(),
            result,
            0,
            src.deref(),
            0,
            len,
            mode.deref(),
        );
        handle(result, self.isolate())
    }

    /// Create a new string object which holds a substring of a string.
    #[inline]
    pub unsafe fn new_sub_string_direct_handle(
        &self,
        str_: DirectHandle<String>,
        begin: u32,
        end: u32,
    ) -> DirectHandle<String> {
        if begin == 0 && end == str_.length() {
            return str_;
        }
        DirectHandle::from_handle(self.new_proper_sub_string(str_, begin, end))
    }

    #[inline]
    pub unsafe fn new_sub_string_handle(&self, str_: Handle_2<String>, begin: u32, end: u32) -> Handle_2<String> {
        if begin == 0 && end == str_.length() {
            return str_;
        }
        self.new_proper_sub_string(DirectHandle::from_handle(str_), begin, end)
    }

    #[inline]
    pub unsafe fn new_js_array_with_elements(
        &self,
        elements: DirectHandle<FixedArrayBase>,
        elements_kind: ElementsKind,
        allocation: AllocationType,
    ) -> Handle_2<JSArray> {
        self.new_js_array_with_elements_u32(
            elements,
            elements_kind,
            *Ptr::to(&mut elements.ulength()).value_move(),
            allocation,
        )
    }

    /// Calls new_js_object_from_map or new_slow_js_object_from_map depending on whether the
    /// map is a dictionary map.
    #[inline]
    pub unsafe fn new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
        &self,
        map: DirectHandle<Map>,
        number_of_slow_properties: i32,
        allocation: AllocationType,
        allocation_site: MaybeDirectHandle<AllocationSite>,
        new_js_object_type: NewJSObjectType,
    ) -> Handle_2<JSObject> {
        let js_object: Handle_2<JSObject> = if map.is_dictionary_map() {
            self.new_slow_js_object_from_map_with_capacity(
                map,
                number_of_slow_properties,
                allocation,
                allocation_site,
                new_js_object_type,
            )
        } else {
            self.new_js_object_from_map(map, allocation, allocation_site, new_js_object_type)
        };
        js_object
    }

    #[inline]
    pub unsafe fn new_fast_or_slow_js_object_from_map(&self, map: DirectHandle<Map>) -> Handle_2<JSObject> {
        self.new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
            map,
            NameDictionary::INITIAL_CAPACITY,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )
    }

    #[inline]
    pub unsafe fn read_only_roots(&self) -> ReadOnlyRoots { ReadOnlyRoots::from_isolate(self.isolate()) }

    #[inline(always)]
    pub unsafe fn allocator(&self) -> Ptr<HeapAllocator> { self.isolate().heap_mut().allocator() }
}

impl CodeBuilder {
    #[inline]
    pub unsafe fn set_empty_source_position_table(&self) -> Ptr<Self> {
        self.set_source_position_table(self.isolate.factory().empty_trusted_byte_array())
    }

    #[inline]
    pub unsafe fn set_interpreter_data(
        &self,
        interpreter_data: Handle<Union<BytecodeArray, InterpreterData>>,
    ) -> Ptr<Self> {
        // This DCHECK requires this function to be in -inl.h.
        // DCHECK(is_interpreter_data(*interpreter_data) || is_bytecode_array(*interpreter_data));
        self.m().interpreter_data = MaybeHandle::from_handle_2(interpreter_data);
        self.p()
    }

    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, desc: Ptr<CodeDesc>, kind: CodeKind) {
        self.m().isolate = isolate;
        self.m().local_isolate = self.isolate.main_thread_local_isolate();
        self.m().code_desc = desc;
        self.m().kind = kind;
        self.m().self_reference = MaybeHandle::<Object>::new();
        self.m().builtin = builtin::NoBuiltinId;
        self.m().inlined_bytecode_size = 0;
        self.m().osr_offset = BytecodeOffset::none();
        self.m().bytecode_offset_table = MaybeHandle::<TrustedByteArray>::new();
        self.m().source_position_table = MaybeHandle::<TrustedByteArray>::new();
        self.m().deoptimization_data = MaybeHandle::<DeoptimizationData>::new();
        self.m().interpreter_data = MaybeHandle::<Union<BytecodeArray, InterpreterData>>::new();
        self.m().profiler_data = Ptr::null();
        self.m().is_context_specialized = false;
        self.m().is_turbofanned = false;
        self.m().stack_slots = 0;
        self.m().parameter_count = 0;
    }

    /// TODO(victorgomes): Remove Isolate dependency from CodeBuilder.
    pub unsafe fn construct_with_local_isolate(
        &self,
        local_isolate: Ptr<LocalIsolate>,
        desc: Ptr<CodeDesc>,
        kind: CodeKind,
    ) {
        self.m().isolate = local_isolate.get_main_thread_isolate_unsafe();
        self.m().local_isolate = local_isolate;
        self.m().code_desc = desc;
        self.m().kind = kind;
        self.m().self_reference = MaybeHandle::<Object>::new();
        self.m().builtin = builtin::NoBuiltinId;
        self.m().inlined_bytecode_size = 0;
        self.m().osr_offset = BytecodeOffset::none();
        self.m().bytecode_offset_table = MaybeHandle::<TrustedByteArray>::new();
        self.m().source_position_table = MaybeHandle::<TrustedByteArray>::new();
        self.m().deoptimization_data = MaybeHandle::<DeoptimizationData>::new();
        self.m().interpreter_data = MaybeHandle::<Union<BytecodeArray, InterpreterData>>::new();
        self.m().profiler_data = Ptr::null();
        self.m().is_context_specialized = false;
        self.m().is_turbofanned = false;
        self.m().stack_slots = 0;
        self.m().parameter_count = 0;
    }

    pub unsafe fn new_trusted_byte_array(&self, length: u32) -> DirectHandle<TrustedByteArray> {
        DirectHandle::from_handle(self.local_isolate.factory().new_trusted_byte_array(length, AllocationType::Trusted))
    }

    pub unsafe fn new_code(&self, options: Ptr<NewCodeOptions>) -> Handle_2<Code> {
        self.local_isolate.factory().new_code(options)
    }

    pub unsafe fn build_internal(&self, retry_allocation_or_fail: bool) -> MaybeHandle<Code> {
        rt::dcheck!(self.code_desc.reloc_size >= 0);
        let reloc_info = self.new_trusted_byte_array(self.code_desc.reloc_size as u32);
        // Basic block profiling data for builtins is stored in the JS heap rather
        // than in separately-allocated C++ objects. Allocate that data now if
        // appropriate.
        let mut on_heap_profiler_data = <DirectHandle<OnHeapBasicBlockProfilerData>>::new();
        if !self.profiler_data.is_null() && self.isolate.is_generating_embedded_builtins() {
            on_heap_profiler_data = self.profiler_data.copy_to_js_heap(self.isolate);
            // Add the on-heap data to a global list, which keeps it alive and allows
            // iteration.
            let list = <DirectHandle<ArrayList>>::with_object(
                self.isolate.heap_mut().basic_block_profiling_data(),
                self.isolate,
            );
            let new_list = ArrayList::add_object(
                self.isolate,
                list,
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_on_heap_basic_block_profiler_data(
                    on_heap_profiler_data,
                ),
                AllocationType::Old,
            );
            self.isolate.heap_mut().set_basic_block_profiling_data_direct_handle(new_list);
        }
        let istream_allocation = self.allocate_uninitialized_instruction_stream(retry_allocation_or_fail);
        if istream_allocation.is_null() {
            return MaybeHandle::new();
        }
        // The InstructionStream object has not been fully initialized yet. We
        // rely on the fact that no allocation will happen from this point on.
        let raw_istream = InstructionStream::initialize(
            istream_allocation,
            Tagged::from_tagged_read_only(
                ReadOnlyRoots::from_local_isolate(self.local_isolate).instruction_stream_map(),
            ),
            self.code_desc.body_size() as u32,
            self.code_desc.constant_pool_offset,
            reloc_info.deref(),
        );
        let istream = handle_local_isolate::<_, Handle_2<InstructionStream>>(raw_istream, self.local_isolate);
        // DCHECK(is_aligned(istream->instruction_start(), CODE_ALIGNMENT));
        rt::dcheck!(
            !!self.local_isolate.heap_mut().heap().code_region().is_empty()
                || self.local_isolate.heap_mut().heap().code_region().contains(HeapObject::address(&istream))
        );
        // instruction_start=
        let new_code_options = NewCodeOptions {
            kind: self.kind,
            builtin: self.builtin,
            is_context_specialized: self.is_context_specialized,
            is_turbofanned: self.is_turbofanned,
            parameter_count: self.parameter_count,
            instruction_size: self.code_desc.instruction_size(),
            metadata_size: self.code_desc.metadata_size(),
            inlined_bytecode_size: self.inlined_bytecode_size,
            osr_offset: self.osr_offset,
            handler_table_offset: self.code_desc.handler_table_offset_relative(),
            constant_pool_offset: self.code_desc.constant_pool_offset_relative(),
            code_comments_offset: self.code_desc.code_comments_offset_relative(),
            jump_table_info_offset: self.code_desc.jump_table_info_offset_relative(),
            unwinding_info_offset: self.code_desc.unwinding_info_offset_relative(),
            bytecode_or_interpreter_data: self.interpreter_data,
            deoptimization_data: self.deoptimization_data,
            bytecode_offset_table: self.bytecode_offset_table,
            source_position_table: self.source_position_table,
            instruction_stream: MaybeHandle::from_handle(istream),
            instruction_start: NULL_ADDRESS,
        };
        let code = self.new_code(new_code_options.p());
        // DCHECK_EQ(istream->body_size(), code->body_size());
        let raw_istream = istream.deref();
        // Allow self references to created code object by patching the handle to
        // point to the newly allocated InstructionStream object.
        let mut self_reference = Handle::<Object>::new();
        if self.self_reference.to_handle_2(self_reference.p()) {
            // DCHECK_EQ(*self_reference, ReadOnlyRoots(isolate).self_reference_marker());
            rt::dcheck!(!matches!(self.kind, CodeKind::BASELINE));
            if self.isolate.is_generating_embedded_builtins() {
                self.isolate
                    .builtins_constants_table_builder()
                    .patch_self_reference(DirectHandle::from_handle(self_reference), istream);
            }
            self_reference.patch_value(TaggedObject::from_tagged_impl(raw_istream.base.base));
        }
        // Likewise, any references to the basic block counters marker need to be
        // updated to point to the newly-allocated counters array.
        if !on_heap_profiler_data.is_null() {
            self.isolate
                .builtins_constants_table_builder()
                .patch_basic_block_counters_reference(handle(on_heap_profiler_data.counts(), self.isolate));
        }
        istream.finalize(code.deref(), reloc_info.deref(), *self.code_desc, self.isolate.heap_mut());
        // TODO(leszeks): Remove stack_slots, it's already in the instruction stream.
        // DCHECK_EQ(stack_slots, code->stack_slots());
        MaybeHandle::from_handle(code)
    }

    /// Return an allocation suitable for InstructionStreams but without writing
    /// the map.
    pub unsafe fn allocate_uninitialized_instruction_stream(&self, retry_allocation_or_fail: bool) -> TaggedHeapObject {
        let heap = self.local_isolate.heap_mut();
        let mut result = TaggedHeapObject::new();
        let object_size = InstructionStream::size_for(self.code_desc.body_size());
        if retry_allocation_or_fail {
            // Only allowed to do `retry_allocation_or_fail` from the main thread.
            // TODO(leszeks): Remove the retrying allocation, always use try_build in
            // the code builder.
            rt::dcheck!(self.local_isolate.is_main_thread());
            result = heap.heap().allocator().allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
                object_size,
                AllocationType::Code,
                AllocationOrigin::Runtime,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            );
            check!(!result.is_null(), c"!result.is_null()");
            let _cmp = cmp_ne_impl_usize(result.base.ptr() & CONTIGUOUS_READ_ONLY_SPACE_MASK, 0);
            rt::check!(_cmp, v8_fatal, c"result.ptr() & kContiguousReadOnlySpaceMask != 0");
            return result;
        }
        // Return null if we cannot allocate the code object.
        result = heap.allocate_raw_with::<{ AllocationRetryMode::LightRetry as u32 }>(
            object_size,
            AllocationType::Code,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        check_implies!(
            !result.is_null(),
            (result.base.ptr() & CONTIGUOUS_READ_ONLY_SPACE_MASK) != 0,
            c"!result.is_null() implies (result.ptr() & kContiguousReadOnlySpaceMask) != 0"
        );
        result
    }

    /// Like Build, builds a new code object. May return an empty handle if the
    /// allocation fails.
    pub unsafe fn try_build(&self) -> MaybeHandle<Code> { self.build_internal(false) }

    /// Builds a new code object (fully initialized). All header fields of the
    /// associated InstructionStream are immutable and the InstructionStream
    /// object is write protected.
    pub unsafe fn build(&self) -> Handle_2<Code> { self.build_internal(true).to_handle_checked() }
}

impl Factory {
    /// ------
    /// Customization points for FactoryBase
    pub unsafe fn allocate_raw(
        &self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        self.allocator().allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
            size,
            allocation,
            AllocationOrigin::Runtime,
            alignment,
            hint,
        )
    }

    /// Creates a heap object based on the map. The fields of the heap object are
    /// not initialized, it's the responsibility of the caller to do that.
    pub unsafe fn make(&self, map: DirectHandle<Map>, allocation: AllocationType) -> TaggedHeapObject {
        // DCHECK(!InstanceTypeChecker::is_map(map->instance_type()));
        let size = map.instance_size();
        rt::dcheck!(size != VARIABLE_SIZE_SENTINEL);
        let result = self.allocator().allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
            size,
            allocation,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        // New space objects are allocated white.
        let write_barrier_mode: WriteBarrierMode = if matches!(allocation, AllocationType::Young) {
            WriteBarrierMode::SKIP_WRITE_BARRIER
        } else {
            WriteBarrierMode::UPDATE_WRITE_BARRIER
        };
        result.set_map_after_allocation(self.isolate(), map.deref(), write_barrier_mode);
        result
    }

    /// Allocate a block of memory of the given AllocationType (filled with a
    /// filler). Used as a fall-back for generated code when the space is full.
    pub unsafe fn new_filler_object(
        &self,
        size: i32,
        alignment: AllocationAlignment,
        allocation: AllocationType,
        origin: AllocationOrigin,
    ) -> DirectHandle<HeapObject> {
        let heap = self.isolate().heap_mut();
        let result = self.allocator().allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
            size,
            allocation,
            origin,
            alignment,
            AllocationHint::new(),
        );
        heap.create_filler_object_at(
            result.address(),
            size,
            ClearFreedMemoryMode::new(false),
            optional_2::from_value_2(allocation),
        );
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result, allocation));
        <DirectHandle<HeapObject>>::with_object_heap_object(result, self.isolate())
    }

    /// Create a new PrototypeInfo struct.
    pub unsafe fn new_prototype_info(&self) -> DirectHandle<PrototypeInfo> {
        FactoryBase::<Self>::make_2::<PrototypeInfo, { AllocationType::Old as u8 }, ()>(self)
    }

    pub unsafe fn new_prototype_shared_closure_info(
        &self,
        mut object_boilerplate_description: DirectHandle<ObjectBoilerplateDescription>,
        mut context: DirectHandle<Context>,
        mut feedback_array: DirectHandle<ClosureFeedbackCellArray>,
    ) -> DirectHandle<PrototypeSharedClosureInfo> {
        FactoryBase::<Self>::make_direct_handle::<
            PrototypeSharedClosureInfo,
            { AllocationType::Old as u8 },
            Ptr<DirectHandle<Context>>,
            ObjectBoilerplateDescription,
            ClosureFeedbackCellArray,
            Handle_2<ClosureFeedbackCellArray>,
            DirectHandle<Context>,
        >(self, object_boilerplate_description.p(), feedback_array.p(), context.p())
    }

    /// Create a new EnumCache struct.
    // DCHECK(allocation == AllocationType::Old || allocation == AllocationType::SharedOld);
    // DCHECK_EQ(allocation == AllocationType::SharedOld, HeapLayout::in_any_shared_space(*keys) &&
    //     HeapLayout::in_any_shared_space(*indices));
    pub unsafe fn new_enum_cache(
        &self,
        mut keys: DirectHandle<FixedArray>,
        mut indices: DirectHandle<FixedArray>,
        allocation: AllocationType,
    ) -> DirectHandle<EnumCache> {
        FactoryBase::<Self>::make_with_allocation_enum_cache(self, allocation, keys.p(), indices.p())
    }

    /// Create a new Tuple2 struct.
    pub unsafe fn new_tuple2(
        &self,
        mut value1: DirectHandle<Object, Handle<Object>>,
        mut value2: DirectHandle<Object, Handle<Object>>,
        allocation: AllocationType,
    ) -> DirectHandle<Tuple2> {
        FactoryBase::<Self>::make_with_allocation_tuple2_factory(self, allocation, value1.p(), value2.p())
    }

    pub unsafe fn new_tuple2_relaxed_store_tag(
        &self,
        mut value1: DirectHandle<Object, Handle<Object>>,
        mut value2: DirectHandle<Object, Handle<Object>>,
        mut tag: RelaxedStoreTag,
        allocation: AllocationType,
    ) -> DirectHandle<Tuple2> {
        FactoryBase::<Self>::make_with_allocation_tuple2_relaxed_store_tag(
            self,
            allocation,
            value1.p(),
            value2.p(),
            tag.p(),
        )
    }

    pub unsafe fn new_for_in_enumerator_holder(
        &self,
        mut enum_cache_map: DirectHandle<Map>,
        mut named_keys: DirectHandle<FixedArray>,
        mut elements_length: TaggedSmi,
        mut cache_length: TaggedSmi,
        allocation: AllocationType,
    ) -> DirectHandle<ForInEnumeratorHolder> {
        FactoryBase::<Self>::make_with_allocation_for_in_enumerator_holder(
            self,
            allocation,
            enum_cache_map.p(),
            named_keys.p(),
            elements_length.p(),
            cache_length.p(),
        )
    }

    pub unsafe fn new_hole(&self) -> DirectHandle<Hole> { unreachable!() }

    /// Allocates a property array initialized with undefined values.
    pub unsafe fn new_property_array(&self, length: u32, allocation: AllocationType) -> DirectHandle<PropertyArray> {
        if length == 0 {
            return DirectHandle::from_handle(self.empty_property_array());
        }
        let result = self.allocate_raw_fixed_array(length, allocation);
        result.set_map_after_allocation(
            self.isolate(),
            self.property_array_map().deref(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let array = cast::<PropertyArray, HeapObject, _, Tagged<PropertyArray>>(result);
        array.initialize_length(length);
        memset_tagged_slot_base(
            array.data_start().base,
            TaggedUnion::from_tagged_read_only(self.read_only_roots().undefined_value()),
            length as usize,
        );
        direct_handle_tagged(array, self.isolate())
    }

    /// Tries allocating a fixed array initialized with undefined values.
    /// In case of an allocation failure (OOM) an empty handle is returned.
    /// The caller has to manually signal an
    /// v8::internal::Heap::fatal_process_out_of_memory typically by calling
    /// new_fixed_array as a fallback.
    pub unsafe fn try_new_fixed_array(&self, length: u32, allocation_type: AllocationType) -> MaybeHandle<FixedArray> {
        if length == 0 {
            return MaybeHandle::from_handle(self.empty_fixed_array());
        }
        let size = <TaggedArrayBase<FixedArray, Object>>::size_for(length as i32);
        let heap = self.isolate().heap_mut();
        let allocation =
            heap.allocate_raw(size, allocation_type, AllocationOrigin::Runtime, AllocationAlignment::TaggedAligned);
        let mut result = TaggedHeapObject::new();
        if !allocation.to::<HeapObject, _>(result.p()) {
            return MaybeHandle::new();
        }
        if size > heap.max_regular_heap_object_size(allocation_type) && V8_FLAGS.use_marking_progress_bar.to_value() {
            LargePage::from_heap_object(self.isolate(), result).marking_progress_tracker().enable(size as usize);
        }
        result.set_map_after_allocation(
            self.isolate(),
            self.fixed_array_map().deref(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let array = cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(result);
        array.set_length(length);
        memset_tagged_slot_base(
            array.raw_field_of_first_element().base,
            TaggedUnion::from_tagged(self.undefined_value().deref()),
            length as usize,
        );
        MaybeHandle::from_handle(handle::<_, Handle_2<FixedArray>>(array, self.isolate()))
    }

    /// Allocates a feedback vector whose slots are initialized with undefined
    /// values.
    pub unsafe fn new_feedback_vector(
        &self,
        shared: DirectHandle<SharedFunctionInfo>,
        closure_feedback_cell_array: DirectHandle<ClosureFeedbackCellArray>,
        parent_feedback_cell: DirectHandle<FeedbackCell>,
    ) -> Handle_2<FeedbackVector> {
        let length = shared.feedback_metadata().slot_count();
        rt::dcheck!(0 <= length);
        let size = FeedbackVector::size_for(length);
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size, AllocationType::Old, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        let p = HeapObject::operator_new(size_of::<FeedbackVector>(), witness.p()).cast::<FeedbackVector>();
        p.construct(
            witness.p(),
            length,
            shared.deref(),
            closure_feedback_cell_array.deref(),
            parent_feedback_cell.deref(),
        );
        handle_ptr(p, self.isolate())
    }

    /// Allocates a clean embedder data array with given capacity.
    pub unsafe fn new_embedder_data_array(&self, length: i32) -> DirectHandle<EmbedderDataArray> {
        rt::dcheck!(0 <= length);
        let size = EmbedderDataArray::size_for(length);
        let array =
            cast::<EmbedderDataArray, HeapObject, _, Tagged<EmbedderDataArray>>(self.allocate_raw_with_immortal_map(
                size,
                AllocationType::Young,
                self.embedder_data_array_map().deref(),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ));
        array.set_length(length);
        if length > 0 {
            for i in 0..length {
                // TODO(v8): consider initializing embedded data array with Smi::zero().
                Ptr::to(&mut EmbedderDataSlot::new(array, i))
                    .initialize(TaggedObject::from_tagged_impl(self.undefined_value().deref().base.base));
            }
        }
        direct_handle_tagged(array, self.isolate())
    }

    pub unsafe fn new_turboshaft_word32_range_type(
        &self,
        from: u32,
        to: u32,
        allocation: AllocationType,
    ) -> Handle_2<TurboshaftWord32RangeType> {
        let result = Handle_2::with_object(
            cast::<TurboshaftWord32RangeType, HeapObject, _, Tagged<TurboshaftWord32RangeType>>(
                self.allocate_raw_with_immortal_map(
                    size_of::<TurboshaftWord32RangeType>() as i32,
                    allocation,
                    self.turboshaft_word32range_type_map().deref(),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            ),
            self.isolate(),
        );
        result.set_from(from);
        result.set_to(to);
        result
    }

    pub unsafe fn new_turboshaft_word32_set_type(
        &self,
        set_size: u32,
        allocation: AllocationType,
    ) -> Handle_2<TurboshaftWord32SetType> {
        let result = Handle_2::with_object(
            cast::<TurboshaftWord32SetType, HeapObject, _, Tagged<TurboshaftWord32SetType>>(
                self.allocate_raw_with_immortal_map(
                    TurboshaftWord32SetType::size_for(set_size as i32),
                    allocation,
                    self.turboshaft_word32set_type_map().deref(),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            ),
            self.isolate(),
        );
        result.set_set_size(set_size);
        result
    }

    pub unsafe fn new_turboshaft_word64_range_type(
        &self,
        from_high: u32,
        from_low: u32,
        to_high: u32,
        to_low: u32,
        allocation: AllocationType,
    ) -> Handle_2<TurboshaftWord64RangeType> {
        let result = Handle_2::with_object(
            cast::<TurboshaftWord64RangeType, HeapObject, _, Tagged<TurboshaftWord64RangeType>>(
                self.allocate_raw_with_immortal_map(
                    size_of::<TurboshaftWord64RangeType>() as i32,
                    allocation,
                    self.turboshaft_word64range_type_map().deref(),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            ),
            self.isolate(),
        );
        result.set_from_high(from_high);
        result.set_from_low(from_low);
        result.set_to_high(to_high);
        result.set_to_low(to_low);
        result
    }

    pub unsafe fn new_turboshaft_word64_set_type(
        &self,
        set_size: u32,
        allocation: AllocationType,
    ) -> Handle_2<TurboshaftWord64SetType> {
        let result = Handle_2::with_object(
            cast::<TurboshaftWord64SetType, HeapObject, _, Tagged<TurboshaftWord64SetType>>(
                self.allocate_raw_with_immortal_map(
                    TurboshaftWord64SetType::size_for(set_size as i32),
                    allocation,
                    self.turboshaft_word64set_type_map().deref(),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            ),
            self.isolate(),
        );
        result.set_set_size(set_size);
        result
    }

    pub unsafe fn new_turboshaft_float64_range_type(
        &self,
        special_values: u32,
        padding: u32,
        min: f64,
        max: f64,
        allocation: AllocationType,
    ) -> Handle_2<TurboshaftFloat64RangeType> {
        let result = Handle_2::with_object(
            cast::<TurboshaftFloat64RangeType, HeapObject, _, Tagged<TurboshaftFloat64RangeType>>(
                self.allocate_raw_with_immortal_map(
                    size_of::<TurboshaftFloat64RangeType>() as i32,
                    allocation,
                    self.turboshaft_float64range_type_map().deref(),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            ),
            self.isolate(),
        );
        result.set_special_values(TurboshaftFloatSpecialValues::new(special_values));
        result.set_min(min);
        result.set_max(max);
        result
    }

    pub unsafe fn new_turboshaft_float64_set_type(
        &self,
        special_values: u32,
        set_size: u32,
        allocation: AllocationType,
    ) -> Handle_2<TurboshaftFloat64SetType> {
        let result = Handle_2::with_object(
            cast::<TurboshaftFloat64SetType, HeapObject, _, Tagged<TurboshaftFloat64SetType>>(
                self.allocate_raw_with_immortal_map(
                    TurboshaftFloat64SetType::size_for(set_size as i32),
                    allocation,
                    self.turboshaft_float64set_type_map().deref(),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            ),
            self.isolate(),
        );
        result.set_special_values(TurboshaftFloatSpecialValues::new(special_values));
        result.set_set_size(set_size);
        result
    }

    pub unsafe fn new_turbofan_bitset_type(
        &self,
        bitset_low: u32,
        bitset_high: u32,
        allocation: AllocationType,
    ) -> Handle_2<TurbofanBitsetType> {
        let result = Handle_2::with_object(
            cast::<TurbofanBitsetType, HeapObject, _, Tagged<TurbofanBitsetType>>(self.allocate_raw_with_immortal_map(
                size_of::<TurbofanBitsetType>() as i32,
                allocation,
                self.turbofan_bitset_type_map().deref(),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            )),
            self.isolate(),
        );
        result.set_bitset_low(TurbofanTypeLowBits::new(bitset_low));
        result.set_bitset_high(TurbofanTypeHighBits::new(bitset_high));
        result
    }

    pub unsafe fn new_turbofan_union_type(
        &self,
        type1: DirectHandle<TurbofanType>,
        type2: DirectHandle<TurbofanType>,
        allocation: AllocationType,
    ) -> Handle_2<TurbofanUnionType> {
        let result = Handle_2::with_object(
            cast::<TurbofanUnionType, HeapObject, _, Tagged<TurbofanUnionType>>(self.allocate_raw_with_immortal_map(
                size_of::<TurbofanUnionType>() as i32,
                allocation,
                self.turbofan_union_type_map().deref(),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            )),
            self.isolate(),
        );
        result.set_type1(type1.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result.set_type2(type2.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result
    }

    pub unsafe fn new_turbofan_range_type(
        &self,
        min: f64,
        max: f64,
        allocation: AllocationType,
    ) -> Handle_2<TurbofanRangeType> {
        let result = Handle_2::with_object(
            cast::<TurbofanRangeType, HeapObject, _, Tagged<TurbofanRangeType>>(self.allocate_raw_with_immortal_map(
                size_of::<TurbofanRangeType>() as i32,
                allocation,
                self.turbofan_range_type_map().deref(),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            )),
            self.isolate(),
        );
        result.set_min(min);
        result.set_max(max);
        result
    }

    pub unsafe fn new_turbofan_heap_constant_type(
        &self,
        constant: DirectHandle<HeapObject>,
        allocation: AllocationType,
    ) -> Handle_2<TurbofanHeapConstantType> {
        let result = Handle_2::with_object(
            cast::<TurbofanHeapConstantType, HeapObject, _, Tagged<TurbofanHeapConstantType>>(
                self.allocate_raw_with_immortal_map(
                    size_of::<TurbofanHeapConstantType>() as i32,
                    allocation,
                    self.turbofan_heap_constant_type_map().deref(),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            ),
            self.isolate(),
        );
        result.set_constant(constant.deref_heap_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result
    }

    pub unsafe fn new_turbofan_other_number_constant_type(
        &self,
        constant: f64,
        allocation: AllocationType,
    ) -> Handle_2<TurbofanOtherNumberConstantType> {
        let result = Handle_2::with_object(
            cast::<TurbofanOtherNumberConstantType, HeapObject, _, Tagged<TurbofanOtherNumberConstantType>>(
                self.allocate_raw_with_immortal_map(
                    size_of::<TurbofanOtherNumberConstantType>() as i32,
                    allocation,
                    self.turbofan_other_number_constant_type_map().deref(),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            ),
            self.isolate(),
        );
        result.set_constant(constant);
        result
    }

    pub unsafe fn new_on_heap_basic_block_profiler_data(
        &self,
        block_ids: DirectHandle<FixedInt32Array>,
        counts: DirectHandle<FixedUInt32Array>,
        branches: DirectHandle<PodArray<pair<i32, i32>>>,
        name: DirectHandle<String>,
        schedule: DirectHandle<String>,
        code: DirectHandle<String>,
        hash: i32,
        allocation: AllocationType,
    ) -> Handle_2<OnHeapBasicBlockProfilerData> {
        let result = Handle_2::with_object(
            cast::<OnHeapBasicBlockProfilerData, HeapObject, _, Tagged<OnHeapBasicBlockProfilerData>>(
                self.allocate_raw_with_immortal_map(
                    size_of::<OnHeapBasicBlockProfilerData>() as i32,
                    allocation,
                    self.on_heap_basic_block_profiler_data_map().deref(),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            ),
            self.isolate(),
        );
        let mode: WriteBarrierMode = if matches!(allocation, AllocationType::Young) {
            WriteBarrierMode::SKIP_WRITE_BARRIER
        } else {
            WriteBarrierMode::UPDATE_WRITE_BARRIER
        };
        result.set_block_ids(Tagged::from_tagged(block_ids.deref()), mode);
        result.set_counts(Tagged::from_tagged(counts.deref()), mode);
        result.set_branches(Tagged::from_tagged(branches.deref()), mode);
        result.set_name(name.deref(), mode);
        result.set_schedule(schedule.deref(), mode);
        result.set_code(code.deref(), mode);
        result.set_hash(Smi::from_int(hash));
        result
    }

    /// Allocate a new fixed double array with hole values.
    pub unsafe fn new_fixed_double_array_with_holes(&self, length: u32) -> DirectHandle<FixedArrayBase> {
        let array =
            <DirectHandle<FixedArrayBase>>::from_handle(self.new_fixed_double_array(length, AllocationType::Young));
        if length > 0 {
            cast::<FixedDoubleArray, FixedArrayBase, _, DirectHandle<FixedDoubleArray>>(array)
                .fill_with_holes(0, length);
        }
        array
    }

    pub unsafe fn new_small_ordered_hash_set(
        &self,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle_2<SmallOrderedHashSet> {
        self.allocate_small_ordered_hash_table::<SmallOrderedHashSet, { SmallOrderedHashSet::ENTRY_SIZE }, { SmallOrderedHashSet::PREFIX_SIZE }>(DirectHandle::from_handle(self.small_ordered_hash_set_map()), capacity, allocation)
    }

    pub unsafe fn new_small_ordered_hash_map(
        &self,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle_2<SmallOrderedHashMap> {
        self.allocate_small_ordered_hash_table::<SmallOrderedHashMap, { SmallOrderedHashMap::ENTRY_SIZE }, { SmallOrderedHashMap::PREFIX_SIZE }>(DirectHandle::from_handle(self.small_ordered_hash_map_map()), capacity, allocation)
    }

    pub unsafe fn new_small_ordered_name_dictionary(
        &self,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle_2<SmallOrderedNameDictionary> {
        let dict = self.allocate_small_ordered_hash_table::<SmallOrderedNameDictionary, { SmallOrderedNameDictionary::ENTRY_SIZE }, { SmallOrderedNameDictionary::PREFIX_SIZE }>(DirectHandle::from_handle(self.small_ordered_name_dictionary_map()), capacity, allocation);
        dict.set_hash(PropertyArray::NO_HASH_SENTINEL);
        dict
    }

    pub unsafe fn new_ordered_hash_set(&self) -> Handle_2<OrderedHashSet> {
        OrderedHashSet::allocate(self.isolate(), ordered_hash_table::INITIAL_CAPACITY, AllocationType::Young)
            .to_handle_checked()
    }

    pub unsafe fn new_ordered_hash_map(&self) -> Handle_2<OrderedHashMap> {
        OrderedHashMap::allocate(self.isolate(), ordered_hash_table::INITIAL_CAPACITY, AllocationType::Young)
            .to_handle_checked()
    }

    /// Allocates a NameDictionary with an internal capacity calculated such that
    /// |at_least_space_for| entries can be added without reallocating.
    pub unsafe fn new_name_dictionary(&self, at_least_space_for: i32) -> DirectHandle<NameDictionary> {
        DirectHandle::from_handle(NameDictionary::make::<_, 0>(
            self.isolate(),
            at_least_space_for,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        ))
    }

    /// Create a new PropertyDescriptorObject struct.
    pub unsafe fn new_property_descriptor_object(&self) -> DirectHandle<PropertyDescriptorObject> {
        FactoryBase::<Self>::make_2::<PropertyDescriptorObject, { AllocationType::Young as u8 }, ()>(self)
    }

    pub unsafe fn create_canonical_empty_swiss_name_dictionary(&self) -> DirectHandle<SwissNameDictionary> {
        // This function is only supposed to be used to create the canonical empty
        // version and should not be used afterwards.
        // DCHECK(!ReadOnlyRoots(isolate()).is_initialized(RootIndex::EmptySwissPropertyDictionary));
        let roots = ReadOnlyRoots::from_isolate(self.isolate());
        let empty_meta_table = <DirectHandle<ByteArray>>::from_handle(self.new_byte_array(
            SwissNameDictionary::META_TABLE_ENUMERATION_DATA_START_INDEX,
            AllocationType::ReadOnly,
            AllocationAlignment::TaggedAligned,
        ));
        let map = Tagged::from_tagged_read_only(roots.swiss_name_dictionary_map());
        let size = SwissNameDictionary::size_for(0) as i32;
        let obj = self.allocate_raw_with_immortal_map(
            size,
            AllocationType::ReadOnly,
            map,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result = cast::<SwissNameDictionary, HeapObject, _, Tagged<SwissNameDictionary>>(obj);
        result.initialize(self.isolate(), empty_meta_table.deref(), 0);
        direct_handle_tagged(result, self.isolate())
    }

    /// Finds the internalized copy for string in the string table.
    /// If not found, a new string is added to the table and returned.
    /// Internalized strings are created in the old generation (data space).
    pub unsafe fn internalize_utf8_string(&self, str_: string_view) -> Handle_2<String> {
        let utf8_data = one_byte_vector_with_length(str_.data(), str_.size());
        rt::local!(decoder = Utf8Decoder::construct(utf8_data));
        if decoder.is_ascii() {
            return Handle_2::from_handle(FactoryBase::<Self>::internalize_string_u8(self, utf8_data));
        }
        if decoder.is_one_byte() {
            rt::scoped!(
                UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>,
                buffer = UniquePtrArray::<DefaultDeleteArray<[u8; 0]>, u8>::with_ptr(
                    rt::operator_new_array(rt::array_size::<u8>(decoder.utf16_length() as usize, 0)).cast()
                )
            );
            decoder.decode::<{ Utf8DfaDecoder::ACCEPT }, Utf8DfaDecoder, { DecoderTraitsUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES }>(buffer.get(), utf8_data);
            return Handle_2::from_handle(FactoryBase::<Self>::internalize_string_u8(
                self,
                Vector::with_data(buffer.get(), decoder.utf16_length() as usize),
            ));
        }
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[u16; 0]>, u16>,
            buffer = UniquePtrArray::<DefaultDeleteArray<[u16; 0]>, u16>::with_ptr(
                rt::operator_new_array(rt::array_size::<u16>(decoder.utf16_length() as usize, 0)).cast()
            )
        );
        decoder.decode_u16::<{ Utf8DfaDecoder::ACCEPT }, Utf8DfaDecoder, { DecoderTraitsUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES }>(buffer.get(), utf8_data);
        Handle_2::from_handle(FactoryBase::<Self>::internalize_string_u16(
            self,
            Vector::with_data(buffer.get(), decoder.utf16_length() as usize),
        ))
    }
}

pub trait Construct<SeqString>: Sized {
    unsafe fn construct(&self, isolate: Ptr<Isolate>, string: DirectHandle<SeqString>, from: i32, len: i32);
}

pub unsafe fn throw_invalid_encoded_string_bytes(isolate: Ptr<Isolate>, message: MessageTemplate) {
    rt::dcheck!(matches!(
        message,
        MessageTemplate::WasmTrapStringInvalidWtf8 | MessageTemplate::WasmTrapStringInvalidUtf8
    ));
    let error_obj = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_wasm_runtime_error(message));
    JSObject::add_property(
        isolate,
        error_obj,
        DirectHandle::from_handle_symbol(isolate.factory().wasm_uncatchable_symbol()),
        DirectHandle::from_handle_true(isolate.factory().true_value()),
        NONE,
    );
    isolate.throw(TaggedObject::from_tagged_impl(error_obj.deref().base.base), Ptr::null(), false);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonSharedStringPolicy {
    pub _empty: u8,
}

impl NonSharedStringPolicy {
    #[inline]
    pub unsafe fn allocate_one_byte_string(
        isolate: Ptr<Isolate>,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<SeqOneByteString> {
        isolate.factory().new_raw_one_byte_string(length, allocation, AllocationHint::new())
    }

    #[inline]
    pub unsafe fn allocate_two_byte_string(
        isolate: Ptr<Isolate>,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<SeqTwoByteString> {
        isolate.factory().new_raw_two_byte_string(length, allocation, AllocationHint::new())
    }
}

rt::forward!(NonSharedStringPolicy as AllocateOneByteString: allocate_one_byte_string(isolate: Ptr<Isolate>, length: u32, allocation: AllocationType) -> MaybeHandle<SeqOneByteString> = Self::allocate_one_byte_string);
rt::forward!(NonSharedStringPolicy as AllocateTwoByteString: allocate_two_byte_string(isolate: Ptr<Isolate>, length: u32, allocation: AllocationType) -> MaybeHandle<SeqTwoByteString> = Self::allocate_two_byte_string);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringPolicy {
    pub _empty: u8,
}

impl SharedStringPolicy {
    #[inline]
    pub unsafe fn allocate_one_byte_string(
        isolate: Ptr<Isolate>,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<SeqOneByteString> {
        isolate.factory().new_raw_shared_one_byte_string(length)
    }

    #[inline]
    pub unsafe fn allocate_two_byte_string(
        isolate: Ptr<Isolate>,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<SeqTwoByteString> {
        isolate.factory().new_raw_shared_two_byte_string(length)
    }
}

rt::forward!(SharedStringPolicy as AllocateOneByteString: allocate_one_byte_string(isolate: Ptr<Isolate>, length: u32, allocation: AllocationType) -> MaybeHandle<SeqOneByteString> = Self::allocate_one_byte_string);
rt::forward!(SharedStringPolicy as AllocateTwoByteString: allocate_two_byte_string(isolate: Ptr<Isolate>, length: u32, allocation: AllocationType) -> MaybeHandle<SeqTwoByteString> = Self::allocate_two_byte_string);

pub trait AllocateOneByteString: Sized {
    unsafe fn allocate_one_byte_string(
        isolate: Ptr<Isolate>,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<SeqOneByteString>;
}

pub trait AllocateTwoByteString: Sized {
    unsafe fn allocate_two_byte_string(
        isolate: Ptr<Isolate>,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<SeqTwoByteString>;
}

pub unsafe fn new_string_from_bytes<StringPolicy: Copy>(
    isolate: Ptr<Isolate>,
    peek_bytes: impl Fn() -> Vector<u16> + Copy,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String>
where
    StringPolicy: AllocateOneByteString + AllocateTwoByteString,
{
    let decoder = Wtf16Decoder::new(peek_bytes());
    if decoder.is_invalid() {
        if !matches!(message, MessageTemplate::None) {
            throw_invalid_encoded_string_bytes(isolate, message);
        }
        return MaybeHandle::new();
    }
    if decoder.utf16_length() == 0 {
        return MaybeHandle::from_handle(isolate.factory().empty_string());
    }
    synchronization_point!(string_view::of(c"NewStringFromBytes"));
    if decoder.is_one_byte() {
        if decoder.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            decoder.decode::<u8>(codepoint.p().cast(), peek_bytes());
            return MaybeHandle::from_handle(
                isolate.factory().lookup_single_character_string_from_code(codepoint[0] as u16),
            );
        }
        // Allocate string.
        let mut result = Handle_2::<SeqOneByteString>::new();
        assign_return_on_exception_3!(
            result.p(),
            <StringPolicy as AllocateOneByteString>::allocate_one_byte_string(
                isolate,
                decoder.utf16_length(),
                allocation
            )
        );
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.deref().base, allocation));
        decoder.decode(result.get_chars(no_gc), peek_bytes());
        return MaybeHandle::from_handle(result);
    }
    // Allocate string.
    let mut result = Handle_2::<SeqTwoByteString>::new();
    assign_return_on_exception_3!(
        result.p(),
        <StringPolicy as AllocateTwoByteString>::allocate_two_byte_string(isolate, decoder.utf16_length(), allocation)
    );
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard =
        rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.deref().base, allocation));
    decoder.decode(result.get_chars(no_gc), peek_bytes());
    MaybeHandle::from_handle(result)
}

pub unsafe fn new_string_from_bytes_strict_utf8_decoder<StringPolicy: Copy>(
    isolate: Ptr<Isolate>,
    peek_bytes: impl Fn() -> Vector<u8> + Copy,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String>
where
    StringPolicy: AllocateOneByteString + AllocateTwoByteString,
{
    rt::local!(decoder = StrictUtf8Decoder::construct(peek_bytes()));
    if decoder.is_invalid() {
        if !matches!(message, MessageTemplate::None) {
            throw_invalid_encoded_string_bytes(isolate, message);
        }
        return MaybeHandle::new();
    }
    if decoder.utf16_length() == 0 {
        return MaybeHandle::from_handle(isolate.factory().empty_string());
    }
    synchronization_point!(string_view::of(c"NewStringFromBytes"));
    if decoder.is_one_byte() {
        if decoder.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            decoder.decode::<{ Utf8DfaDecoder::ACCEPT }, Utf8DfaDecoder, { DecoderTraitsStrictUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES }>(codepoint.p().cast(), peek_bytes());
            return MaybeHandle::from_handle(
                isolate.factory().lookup_single_character_string_from_code(codepoint[0] as u16),
            );
        }
        // Allocate string.
        let mut result = Handle_2::<SeqOneByteString>::new();
        assign_return_on_exception_3!(
            result.p(),
            <StringPolicy as AllocateOneByteString>::allocate_one_byte_string(
                isolate,
                decoder.utf16_length() as u32,
                allocation
            )
        );
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.deref().base, allocation));
        decoder.decode::<{ Utf8DfaDecoder::ACCEPT }, Utf8DfaDecoder, { DecoderTraitsStrictUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES }>(result.get_chars(no_gc), peek_bytes());
        return MaybeHandle::from_handle(result);
    }
    // Allocate string.
    let mut result = Handle_2::<SeqTwoByteString>::new();
    assign_return_on_exception_3!(
        result.p(),
        <StringPolicy as AllocateTwoByteString>::allocate_two_byte_string(
            isolate,
            decoder.utf16_length() as u32,
            allocation
        )
    );
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard =
        rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.deref().base, allocation));
    decoder.decode_u16::<{ Utf8DfaDecoder::ACCEPT }, Utf8DfaDecoder, { DecoderTraitsStrictUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES }>(result.get_chars(no_gc), peek_bytes());
    MaybeHandle::from_handle(result)
}

pub unsafe fn new_string_from_bytes_utf8_decoder<StringPolicy: Copy>(
    isolate: Ptr<Isolate>,
    peek_bytes: impl Fn() -> Vector<u8> + Copy,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String>
where
    StringPolicy: AllocateOneByteString + AllocateTwoByteString,
{
    rt::local!(decoder = Utf8Decoder::construct(peek_bytes()));
    if decoder.is_invalid() {
        if !matches!(message, MessageTemplate::None) {
            throw_invalid_encoded_string_bytes(isolate, message);
        }
        return MaybeHandle::new();
    }
    if decoder.utf16_length() == 0 {
        return MaybeHandle::from_handle(isolate.factory().empty_string());
    }
    synchronization_point!(string_view::of(c"NewStringFromBytes"));
    if decoder.is_one_byte() {
        if decoder.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            decoder.decode::<{ Utf8DfaDecoder::ACCEPT }, Utf8DfaDecoder, { DecoderTraitsUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES }>(codepoint.p().cast(), peek_bytes());
            return MaybeHandle::from_handle(
                isolate.factory().lookup_single_character_string_from_code(codepoint[0] as u16),
            );
        }
        // Allocate string.
        let mut result = Handle_2::<SeqOneByteString>::new();
        assign_return_on_exception_3!(
            result.p(),
            <StringPolicy as AllocateOneByteString>::allocate_one_byte_string(
                isolate,
                decoder.utf16_length() as u32,
                allocation
            )
        );
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.deref().base, allocation));
        decoder.decode::<{ Utf8DfaDecoder::ACCEPT }, Utf8DfaDecoder, { DecoderTraitsUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES }>(result.get_chars(no_gc), peek_bytes());
        return MaybeHandle::from_handle(result);
    }
    // Allocate string.
    let mut result = Handle_2::<SeqTwoByteString>::new();
    assign_return_on_exception_3!(
        result.p(),
        <StringPolicy as AllocateTwoByteString>::allocate_two_byte_string(
            isolate,
            decoder.utf16_length() as u32,
            allocation
        )
    );
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard =
        rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.deref().base, allocation));
    decoder.decode_u16::<{ Utf8DfaDecoder::ACCEPT }, Utf8DfaDecoder, { DecoderTraitsUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES }>(result.get_chars(no_gc), peek_bytes());
    MaybeHandle::from_handle(result)
}

pub unsafe fn new_string_from_bytes_wtf8_decoder<StringPolicy: Copy>(
    isolate: Ptr<Isolate>,
    peek_bytes: impl Fn() -> Vector<u8> + Copy,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String>
where
    StringPolicy: AllocateOneByteString + AllocateTwoByteString,
{
    rt::local!(decoder = Wtf8Decoder::construct(peek_bytes()));
    if decoder.is_invalid() {
        if !matches!(message, MessageTemplate::None) {
            throw_invalid_encoded_string_bytes(isolate, message);
        }
        return MaybeHandle::new();
    }
    if decoder.utf16_length() == 0 {
        return MaybeHandle::from_handle(isolate.factory().empty_string());
    }
    synchronization_point!(string_view::of(c"NewStringFromBytes"));
    if decoder.is_one_byte() {
        if decoder.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            decoder.decode::<{ GeneralizedUtf8DfaDecoder::ACCEPT }, GeneralizedUtf8DfaDecoder, { DecoderTraitsWtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES }>(codepoint.p().cast(), peek_bytes());
            return MaybeHandle::from_handle(
                isolate.factory().lookup_single_character_string_from_code(codepoint[0] as u16),
            );
        }
        // Allocate string.
        let mut result = Handle_2::<SeqOneByteString>::new();
        assign_return_on_exception_3!(
            result.p(),
            <StringPolicy as AllocateOneByteString>::allocate_one_byte_string(
                isolate,
                decoder.utf16_length() as u32,
                allocation
            )
        );
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.deref().base, allocation));
        decoder.decode::<{ GeneralizedUtf8DfaDecoder::ACCEPT }, GeneralizedUtf8DfaDecoder, { DecoderTraitsWtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES }>(result.get_chars(no_gc), peek_bytes());
        return MaybeHandle::from_handle(result);
    }
    // Allocate string.
    let mut result = Handle_2::<SeqTwoByteString>::new();
    assign_return_on_exception_3!(
        result.p(),
        <StringPolicy as AllocateTwoByteString>::allocate_two_byte_string(
            isolate,
            decoder.utf16_length() as u32,
            allocation
        )
    );
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard =
        rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.deref().base, allocation));
    decoder.decode_u16::<{ GeneralizedUtf8DfaDecoder::ACCEPT }, GeneralizedUtf8DfaDecoder, { DecoderTraitsWtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES }>(result.get_chars(no_gc), peek_bytes());
    MaybeHandle::from_handle(result)
}

impl<StringPolicy: Copy> NewStringFromBytes<StrictUtf8Decoder, StringPolicy> for Ptr<Isolate>
where
    StringPolicy: AllocateOneByteString + AllocateTwoByteString,
{
    #[inline(always)]
    unsafe fn new_string_from_bytes(
        isolate: Self,
        peek_bytes: impl Fn() -> Vector<u8> + Copy,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String> {
        new_string_from_bytes_strict_utf8_decoder::<StringPolicy>(isolate, peek_bytes, allocation, message)
    }
}

impl<StringPolicy: Copy> NewStringFromBytes<Utf8Decoder, StringPolicy> for Ptr<Isolate>
where
    StringPolicy: AllocateOneByteString + AllocateTwoByteString,
{
    #[inline(always)]
    unsafe fn new_string_from_bytes(
        isolate: Self,
        peek_bytes: impl Fn() -> Vector<u8> + Copy,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String> {
        new_string_from_bytes_utf8_decoder::<StringPolicy>(isolate, peek_bytes, allocation, message)
    }
}

impl<StringPolicy: Copy> NewStringFromBytes<Wtf8Decoder, StringPolicy> for Ptr<Isolate>
where
    StringPolicy: AllocateOneByteString + AllocateTwoByteString,
{
    #[inline(always)]
    unsafe fn new_string_from_bytes(
        isolate: Self,
        peek_bytes: impl Fn() -> Vector<u8> + Copy,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String> {
        new_string_from_bytes_wtf8_decoder::<StringPolicy>(isolate, peek_bytes, allocation, message)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilder {
    pub _empty: u8,
}

impl StringBuilder {
    #[inline]
    pub unsafe fn build<Decoder: Copy>(
        &self,
        isolate: Ptr<Isolate>,
        peek_bytes: impl Fn() -> Vector<u8> + Copy,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String>
    where
        Ptr<Isolate>: NewStringFromBytes<Decoder, NonSharedStringPolicy>,
    {
        <Ptr<Isolate> as NewStringFromBytes<Decoder, NonSharedStringPolicy>>::new_string_from_bytes(
            isolate, peek_bytes, allocation, message,
        )
    }
}

pub trait NewStringFromBytes<Decoder, StringPolicy>: Sized {
    unsafe fn new_string_from_bytes(
        isolate: Ptr<Isolate>,
        peek_bytes: impl Fn() -> Vector<u8> + Copy,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringBuilder {
    pub _empty: u8,
}

impl SharedStringBuilder {
    #[inline]
    pub unsafe fn build<Decoder: Copy>(
        &self,
        isolate: Ptr<Isolate>,
        peek_bytes: impl Fn() -> Vector<u8> + Copy,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String>
    where
        Ptr<Isolate>: NewStringFromBytes<Decoder, SharedStringPolicy>,
    {
        <Ptr<Isolate> as NewStringFromBytes<Decoder, SharedStringPolicy>>::new_string_from_bytes(
            isolate, peek_bytes, allocation, message,
        )
    }
}

pub unsafe fn new_string_from_utf8_variant_shared_string_builder(
    isolate: Ptr<Isolate>,
    peek_bytes: impl Fn() -> Vector<u8> + Copy,
    utf8_variant: Utf8Variant,
    string_builder: SharedStringBuilder,
    allocation: AllocationType,
) -> MaybeHandle<String> {
    match utf8_variant {
        Utf8Variant::LossyUtf8 => {
            string_builder.build::<Utf8Decoder>(isolate, peek_bytes, allocation, MessageTemplate::None)
        }
        Utf8Variant::Utf8 => string_builder.build::<StrictUtf8Decoder>(
            isolate,
            peek_bytes,
            allocation,
            MessageTemplate::WasmTrapStringInvalidUtf8,
        ),
        Utf8Variant::Utf8NoTrap => {
            string_builder.build::<StrictUtf8Decoder>(isolate, peek_bytes, allocation, MessageTemplate::None)
        }
        Utf8Variant::Wtf8 => string_builder.build::<Wtf8Decoder>(
            isolate,
            peek_bytes,
            allocation,
            MessageTemplate::WasmTrapStringInvalidWtf8,
        ),
    }
}

pub unsafe fn new_string_from_utf8_variant(
    isolate: Ptr<Isolate>,
    peek_bytes: impl Fn() -> Vector<u8> + Copy,
    utf8_variant: Utf8Variant,
    string_builder: StringBuilder,
    allocation: AllocationType,
) -> MaybeHandle<String> {
    match utf8_variant {
        Utf8Variant::LossyUtf8 => {
            string_builder.build::<Utf8Decoder>(isolate, peek_bytes, allocation, MessageTemplate::None)
        }
        Utf8Variant::Utf8 => string_builder.build::<StrictUtf8Decoder>(
            isolate,
            peek_bytes,
            allocation,
            MessageTemplate::WasmTrapStringInvalidUtf8,
        ),
        Utf8Variant::Utf8NoTrap => {
            string_builder.build::<StrictUtf8Decoder>(isolate, peek_bytes, allocation, MessageTemplate::None)
        }
        Utf8Variant::Wtf8 => string_builder.build::<Wtf8Decoder>(
            isolate,
            peek_bytes,
            allocation,
            MessageTemplate::WasmTrapStringInvalidWtf8,
        ),
    }
}

#[inline]
pub unsafe fn copy_bytes(ret: Ptr<UniqueArray<u8>>, src: Ptr<i8>, length: usize) {
    UniqueArray::new_for_overwrite(ret, length);
    let _copy = rt::guard(ret);
    relaxed_memcpy(ret.data().cast(), src, length);
    core::mem::forget(_copy);
}

#[inline]
pub unsafe fn copy_code_units(ret: Ptr<UniqueArray<u16>>, src: Ptr<i16>, length: usize) {
    UniqueArray::new_for_overwrite(ret, length);
    let _copy = rt::guard(ret);
    for i in 0..length {
        let dest = ret.data().add(i).cast::<i16>();
        relaxed_store_i16(dest.raw(), relaxed_load_i16(src.add(i).raw()));
    }
    core::mem::forget(_copy);
}

impl Factory {
    pub unsafe fn new_string_from_utf8_u8_unicode_config(
        &self,
        string: Vector<u8>,
        config: UnicodeConfig,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        if string.size() > MAX_INT as usize {
            // The Utf8Decode can't handle longer inputs, and we couldn't create
            // strings from them anyway.
            throw_new_error!(self.isolate(), new_invalid_string_length_error());
        }
        rt::scoped!(UniqueArray<u8>, private_copy = UniqueArray::<u8>::new());
        if config.source_shared() {
            rt::object!(UniqueArray<u8>, t = copy_bytes(string.data().cast(), string.size()));
            private_copy.assign(t);
        }
        let private_copy = private_copy.p();
        let peek_bytes = move || -> Vector<u8> {
            if config.source_shared() {
                return Vector::from_span_2(private_copy.as_span());
            }
            string
        };
        if config.dest_shared() {
            return new_string_from_utf8_variant_shared_string_builder(
                self.isolate(),
                peek_bytes,
                config.variant(),
                SharedStringBuilder { _empty: 0 },
                AllocationType::SharedOld,
            );
        }
        new_string_from_utf8_variant(
            self.isolate(),
            peek_bytes,
            config.variant(),
            StringBuilder { _empty: 0 },
            allocation,
        )
    }

    /// UTF8 strings are allocated in old space when used for regexp literal
    /// patterns and flags in the parser.
    pub unsafe fn new_string_from_utf8(&self, str_: string_view, allocation: AllocationType) -> MaybeHandle<String> {
        self.new_string_from_utf8_u8(
            one_byte_vector_with_length(str_.data(), str_.size()),
            Utf8Variant::LossyUtf8,
            allocation,
        )
    }

    pub unsafe fn new_string_from_utf8_wasm_array(
        &self,
        array: DirectHandle<WasmArray>,
        start: u32,
        end: u32,
        config: UnicodeConfig,
    ) -> MaybeDirectHandle<String> {
        rt::dcheck!(
            size_of::<u8>() as i128 == WasmArray::decode_element_size_from_map(HeapObject::map(&array)) as i128
        );
        rt::dcheck!(start <= end);
        // DCHECK_LE(end, array->length());
        // {end - start} can never be more than what the Utf8Decoder can handle.
        let length = end.wrapping_sub(start);
        rt::scoped!(UniqueArray<u8>, private_copy = UniqueArray::<u8>::new());
        if config.source_shared() {
            rt::object!(
                UniqueArray<u8>,
                t = copy_bytes(Ptr::new(array.element_address(start) as *mut i8), length as usize)
            );
            private_copy.assign(t);
        }
        let private_copy = private_copy.p();
        let peek_bytes = move || -> Vector<u8> {
            if config.source_shared() {
                return Vector::from_span_2(private_copy.as_span());
            }
            let contents = Ptr::new(array.element_address(0) as *mut u8);
            Vector::with_data(contents.offset(start as isize), length as usize)
        };
        if config.dest_shared() {
            return MaybeDirectHandle::from_maybe_handle(new_string_from_utf8_variant_shared_string_builder(
                self.isolate(),
                peek_bytes,
                config.variant(),
                SharedStringBuilder { _empty: 0 },
                AllocationType::SharedOld,
            ));
        }
        MaybeDirectHandle::from_maybe_handle(new_string_from_utf8_variant(
            self.isolate(),
            peek_bytes,
            config.variant(),
            StringBuilder { _empty: 0 },
            AllocationType::Young,
        ))
    }

    pub unsafe fn new_string_from_utf8_byte_array(
        &self,
        array: DirectHandle<ByteArray>,
        start: u32,
        end: u32,
        utf8_variant: Utf8Variant,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        rt::dcheck!(start <= end);
        // DCHECK_LE(end, array->ulength().value());
        // {end - start} can never be more than what the Utf8Decoder can handle.
        const { assert!(MAX_LENGTH <= MAX_INT as u32) };
        let peek_bytes = move || -> Vector<u8> {
            let contents = array.begin();
            Vector::with_data(contents.offset(start as isize), end.wrapping_sub(start) as usize)
        };
        new_string_from_utf8_variant(self.isolate(), peek_bytes, utf8_variant, StringBuilder { _empty: 0 }, allocation)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Wtf16Decoder {
    pub length: u32,
    pub is_one_byte: bool,
}

impl Wtf16Decoder {
    #[inline]
    pub unsafe fn new(data: Vector<u16>) -> Self {
        let mut this = Self { length: data.size() as u32, is_one_byte: false };
        this.is_one_byte = String::is_one_byte(data.begin(), this.length);
        // DCHECK_LE(data.size(), String::MAX_LENGTH);
        this
    }

    #[inline]
    pub unsafe fn is_invalid(self) -> bool { false }

    #[inline]
    pub unsafe fn is_one_byte(self) -> bool { self.is_one_byte }

    #[inline]
    pub unsafe fn utf16_length(self) -> u32 { self.length }

    #[inline]
    pub unsafe fn decode<Char: Copy>(&self, out: Ptr<Char>, data: Vector<u16>)
    where
        *mut Char: CopyChars<u16>,
    {
        <*mut Char as CopyChars<u16>>::copy_chars(out.raw(), data.begin().raw(), self.length as usize);
    }
}

pub trait CopyChars<SrcType>: Sized {
    unsafe fn copy_chars(dst: Self, src: *const SrcType, count: usize);
}

impl Factory {
    pub unsafe fn new_string_from_utf16(
        &self,
        array: DirectHandle<WasmArray>,
        start: u32,
        end: u32,
        config: UnicodeConfig,
    ) -> MaybeDirectHandle<String> {
        rt::dcheck!(
            size_of::<u16>() as i128 == WasmArray::decode_element_size_from_map(HeapObject::map(&array)) as i128
        );
        rt::dcheck!(start <= end);
        // DCHECK_LE(end, array->length());
        // {end - start} can never be more than what the Utf8Decoder can handle.
        let length = end.wrapping_sub(start);
        if length > String::MAX_LENGTH {
            throw_new_error_2!(self.isolate(), new_invalid_string_length_error());
        }
        rt::scoped!(UniqueArray<u16>, private_copy = UniqueArray::<u16>::new());
        if config.source_shared() {
            rt::object!(
                UniqueArray<u16>,
                t = copy_code_units(Ptr::new(array.element_address(start) as *mut i16), length as usize)
            );
            private_copy.assign(t);
        }
        let private_copy = private_copy.p();
        let peek_bytes = move || -> Vector<u16> {
            if config.source_shared() {
                return Vector::from_span_2(private_copy.as_span());
            }
            let contents = Ptr::new(array.element_address(0) as *mut u16);
            Vector::with_data(contents.offset(start as isize), length as usize)
        };
        if config.dest_shared() {
            return MaybeDirectHandle::from_maybe_handle(new_string_from_bytes::<SharedStringPolicy>(
                self.isolate(),
                peek_bytes,
                AllocationType::SharedOld,
                MessageTemplate::None,
            ));
        }
        MaybeDirectHandle::from_maybe_handle(new_string_from_bytes::<NonSharedStringPolicy>(
            self.isolate(),
            peek_bytes,
            AllocationType::Young,
            MessageTemplate::None,
        ))
    }

    pub unsafe fn wasm_string_add_shared(
        &self,
        left: DirectHandle<String>,
        right: DirectHandle<String>,
    ) -> MaybeDirectHandle<String> {
        // DCHECK(left->is_flat());
        // DCHECK(HeapLayout::in_any_shared_space(*left));
        // DCHECK(right->is_flat());
        // DCHECK(HeapLayout::in_any_shared_space(*right));
        let left_length = left.length();
        let right_length = right.length();
        if left_length == 0 {
            return MaybeDirectHandle::from_direct_handle(right);
        }
        if right_length == 0 {
            return MaybeDirectHandle::from_direct_handle(left);
        }
        let length = left_length.wrapping_add(right_length);
        if length > String::MAX_LENGTH {
            throw_new_error_2!(self.isolate(), new_invalid_string_length_error());
        }
        let one_byte_repr = left.is_one_byte_representation() && right.is_one_byte_representation();
        if one_byte_repr {
            let result = <DirectHandle<SeqOneByteString>>::from_handle(
                self.new_raw_shared_one_byte_string(length).to_handle_checked(),
            );
            let no_gc = DisallowGarbageCollection::new();
            let _publish_guard =
                rt::scoped(SharedObjectConditionalSafePublishGuard::new(result.deref().base, SharedFlag::new(true)));
            rt::scoped!(
                SharedStringAccessGuardIfNeeded,
                access_guard = SharedStringAccessGuardIfNeeded::with_isolate(self.isolate())
            );
            let dest = result.get_chars_with_access_guard(no_gc, access_guard.p());
            let src = left.get_direct_string_chars::<u8>(no_gc.p(), access_guard.p());
            copy_chars_u8_u8(dest.raw(), src.raw(), left_length as usize);
            let src = right.get_direct_string_chars::<u8>(no_gc.p(), access_guard.p());
            copy_chars_u8_u8(dest.offset(left_length as isize).raw(), src.raw(), right_length as usize);
            MaybeDirectHandle::<String>::from_direct_handle_seq_one_byte_string(result)
        } else {
            let result = <DirectHandle<SeqTwoByteString>>::from_handle(
                self.new_raw_shared_two_byte_string(length).to_handle_checked(),
            );
            let no_gc = DisallowGarbageCollection::new();
            rt::scoped!(
                SharedStringAccessGuardIfNeeded,
                access_guard = SharedStringAccessGuardIfNeeded::with_isolate(self.isolate())
            );
            let dest = result.get_chars_with_access_guard(no_gc, access_guard.p());
            String::write_to_flat_with_access_guard(left.deref(), dest, 0, left_length, access_guard.p());
            String::write_to_flat_with_access_guard(
                right.deref(),
                dest.offset(left_length as isize),
                0,
                right_length,
                access_guard.p(),
            );
            MaybeDirectHandle::<String>::from_direct_handle_seq_two_byte_string(result)
        }
    }

    pub unsafe fn new_string_from_two_byte_ptr(
        &self,
        string: Ptr<u16>,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        rt::dcheck!(!matches!(allocation, AllocationType::ReadOnly));
        if length == 0 {
            return MaybeHandle::from_handle(self.empty_string());
        }
        if String::is_one_byte(string, length) {
            if length == 1 {
                return MaybeHandle::from_handle(self.lookup_single_character_string_from_code(*string.add(0)));
            }
            let mut result = Handle_2::<SeqOneByteString>::new();
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_3!(
                result.p(),
                self.new_raw_one_byte_string(length, allocation, AllocationHint::new())
            );
            let no_gc = DisallowGarbageCollection::new();
            copy_chars_u16_u8(result.get_chars(no_gc).raw(), string.raw(), length as usize);
            MaybeHandle::<String>::from_handle(result)
        } else {
            let mut result = Handle_2::<SeqTwoByteString>::new();
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_3!(
                result.p(),
                self.new_raw_two_byte_string(length, allocation, AllocationHint::new())
            );
            let no_gc = DisallowGarbageCollection::new();
            copy_chars_u16_u16(result.get_chars(no_gc).raw(), string.raw(), length as usize);
            MaybeHandle::<String>::from_handle(result)
        }
    }

    pub unsafe fn new_string_from_two_byte(
        &self,
        string: Vector<u16>,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        if string.size() > String::MAX_LENGTH as usize {
            throw_new_error!(self.isolate(), new_invalid_string_length_error());
        }
        self.new_string_from_two_byte_ptr(string.begin(), string.size() as u32, allocation)
    }

    pub unsafe fn new_string_from_two_byte_zone_vector(
        &self,
        string: Ptr<ZoneVector<u16>>,
        allocation: AllocationType,
    ) -> MaybeDirectHandle<String> {
        if string.size() > String::MAX_LENGTH as usize {
            throw_new_error_2!(self.isolate(), new_invalid_string_length_error());
        }
        MaybeDirectHandle::from_maybe_handle(self.new_string_from_two_byte_ptr(
            string.data(),
            string.size() as u32,
            allocation,
        ))
    }

    /// Usually the two-byte encodings are in the native endianness, but for
    /// WebAssembly linear memory, they are explicitly little-endian.
    pub unsafe fn new_string_from_two_byte_little_endian(
        &self,
        str_: Vector<u16>,
        config: UnicodeConfig,
    ) -> MaybeDirectHandle<String> {
        if str_.size() > String::MAX_LENGTH as usize {
            throw_new_error_2!(self.isolate(), new_invalid_string_length_error());
        }
        rt::scoped!(UniqueArray<u16>, private_copy = UniqueArray::<u16>::new());
        if config.source_shared() {
            rt::object!(UniqueArray<u16>, t = copy_code_units(str_.data().cast(), str_.size()));
            private_copy.assign(t);
        }
        let private_copy = private_copy.p();
        let peek_bytes = move || -> Vector<u16> {
            if config.source_shared() {
                return Vector::from_span_2(private_copy.as_span());
            }
            str_
        };
        if config.dest_shared() {
            return MaybeDirectHandle::from_maybe_handle(new_string_from_bytes::<SharedStringPolicy>(
                self.isolate(),
                peek_bytes,
                AllocationType::SharedOld,
                MessageTemplate::None,
            ));
        }
        MaybeDirectHandle::from_maybe_handle(new_string_from_bytes::<NonSharedStringPolicy>(
            self.isolate(),
            peek_bytes,
            AllocationType::Young,
            MessageTemplate::None,
        ))
    }

    /// `known_one_byte_content` indicates that `string`'s content fits in one
    /// byte; the impl then allocates a SeqOneByteString even when `string`'s
    /// representation is two-byte.
    pub unsafe fn new_internalized_string_impl(
        &self,
        string: DirectHandle<String>,
        len: i32,
        hash_field: u32,
        known_one_byte_content: bool,
    ) -> DirectHandle<InternalizedString> {
        // DCHECK_IMPLIES(string->is_one_byte_representation(), known_one_byte_content);
        if known_one_byte_content {
            let result = <DirectHandle<SeqOneByteString>>::from_handle(
                self.allocate_raw_one_byte_internalized_string(len, hash_field),
            );
            let no_gc = DisallowGarbageCollection::new();
            String::write_to_flat(string.deref(), result.get_chars(no_gc), 0, len as u32);
            return cast::<InternalizedString, SeqOneByteString, _, _>(result);
        }
        let result = <DirectHandle<SeqTwoByteString>>::from_handle(
            self.allocate_raw_two_byte_internalized_string(len, hash_field),
        );
        let no_gc = DisallowGarbageCollection::new();
        String::write_to_flat(string.deref(), result.get_chars(no_gc), 0, len as u32);
        // DCHECK(!String::is_one_byte(result->get_chars(no_gc), len));
        cast::<InternalizedString, SeqTwoByteString, _, _>(result)
    }

    /// Compute the internalization strategy for the input string.
    ///
    /// Old-generation sequential strings can be internalized by mutating their map
    /// and return InPlace, along with the matching internalized string map for
    /// string stored in internalized_map.
    ///
    /// Internalized strings return AlreadyTransitioned.
    ///
    /// All other strings are internalized by flattening and copying and return
    /// Copy. `known_one_byte_content` forces Copy for two-byte rep strings
    /// whose content fits in one byte, so new_internalized_string_impl can
    /// allocate a one-byte internalized copy instead of locking in the wider
    /// representation via an in-place map swap.
    pub unsafe fn compute_internalization_strategy_for_string(
        &self,
        string: DirectHandle<String>,
        internalized_map: Ptr<MaybeDirectHandle<Map>>,
        known_one_byte_content: bool,
    ) -> StringTransitionStrategy {
        // The serializer requires internalized strings to be in ReadOnlySpace s.t.
        // other objects referencing the string can be allocated in RO space
        // themselves.
        if self.isolate().enable_ro_allocation_for_snapshot() && self.isolate().serializer_enabled() {
            return StringTransitionStrategy::Copy;
        }
        // Do not internalize young strings in-place: This allows us to ignore both
        // string table and stub cache on scavenges.
        if HeapLayout::in_young_generation_heap_object(string.deref().base) {
            return StringTransitionStrategy::Copy;
        }
        // If the string table is shared, we need to copy if the string is not already
        // in the shared heap.
        if FlagValues::SHARED_STRING_TABLE.to_value() && !HeapLayout::in_any_shared_space(string.deref().base) {
            return StringTransitionStrategy::Copy;
        }
        // If the string table is not shared and the string is in shared space, we
        // need to copy the string to the local heap.
        if !FlagValues::SHARED_STRING_TABLE.to_value() && HeapLayout::in_any_shared_space(string.deref().base) {
            // DCHECK(v8_flags.shared_strings);
            return StringTransitionStrategy::Copy;
        }
        rt::dcheck!(!internalized_map.is_null());
        // This method may be called concurrently, so snapshot the map from the input
        // string instead of the calling IsType methods on HeapObject, which would
        // reload the map each time.
        let map = string.map();
        *internalized_map.m() = self.get_in_place_internalized_string_map(map);
        if !(*internalized_map).is_null() {
            // The map says 2-byte but the caller verified the content fits in one
            // byte; fall back to Copy so new_internalized_string_impl can allocate a
            // one-byte internalized string. Otherwise the in-place map swap would
            // lock the wider representation in for the lifetime of the intern entry.
            if known_one_byte_content && !is_one_byte_string_map(map) {
                *internalized_map.m() = MaybeDirectHandle::new();
                return StringTransitionStrategy::Copy;
            }
            return StringTransitionStrategy::InPlace;
        }
        if is_internalized_string_map(map) {
            return StringTransitionStrategy::AlreadyTransitioned;
        }
        StringTransitionStrategy::Copy
    }

    /// Compute the sharing strategy for the input string.
    ///
    /// Old-generation sequential and thin strings can be shared by mutating their
    /// map and return InPlace, along with the matching shared string map for the
    /// string stored in shared_map.
    ///
    /// Already-shared strings return AlreadyTransitioned.
    ///
    /// All other strings are shared by flattening and copying into a sequential
    /// string then sharing that sequential string, and return Copy.
    pub unsafe fn compute_sharing_strategy_for_string(
        &self,
        string: DirectHandle<String>,
        shared_map: Ptr<MaybeDirectHandle<Map>>,
    ) -> StringTransitionStrategy {
        // DCHECK(v8_flags.shared_strings);
        // TODO(pthier): Avoid copying LO-space strings. Update page flags instead.
        if !HeapLayout::in_any_shared_space(string.deref().base) {
            return StringTransitionStrategy::Copy;
        }
        rt::dcheck!(!shared_map.is_null());
        let instance_type = string.map().instance_type();
        if is_shared_string(instance_type) {
            return StringTransitionStrategy::AlreadyTransitioned;
        }
        match instance_type {
            instance_types::SEQ_TWO_BYTE_STRING_TYPE => {
                *shared_map.m() = MaybeDirectHandle::from_handle::<Map, _>(self.shared_seq_two_byte_string_map());
                StringTransitionStrategy::InPlace
            }
            instance_types::SEQ_ONE_BYTE_STRING_TYPE => {
                *shared_map.m() = MaybeDirectHandle::from_handle::<Map, _>(self.shared_seq_one_byte_string_map());
                StringTransitionStrategy::InPlace
            }
            instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE => {
                *shared_map.m() = MaybeDirectHandle::from_handle::<Map, _>(self.shared_external_two_byte_string_map());
                StringTransitionStrategy::InPlace
            }
            instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE => {
                *shared_map.m() = MaybeDirectHandle::from_handle::<Map, _>(self.shared_external_one_byte_string_map());
                StringTransitionStrategy::InPlace
            }
            instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
                *shared_map.m() =
                    MaybeDirectHandle::from_handle::<Map, _>(self.shared_uncached_external_two_byte_string_map());
                StringTransitionStrategy::InPlace
            }
            instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
                *shared_map.m() =
                    MaybeDirectHandle::from_handle::<Map, _>(self.shared_uncached_external_one_byte_string_map());
                StringTransitionStrategy::InPlace
            }
            _ => StringTransitionStrategy::Copy,
        }
    }

    /// Create or lookup a single character string made up of a utf16 surrogate
    /// pair.
    pub unsafe fn new_surrogate_pair_string(&self, lead: u16, trail: u16) -> DirectHandle<String> {
        rt::dcheck!(lead >= 0xD800);
        rt::dcheck!(lead <= 0xDBFF);
        rt::dcheck!(trail >= 0xDC00);
        rt::dcheck!(trail <= 0xDFFF);
        let str_ = <DirectHandle<SeqTwoByteString>>::from_handle(
            self.isolate()
                .factory()
                .new_raw_two_byte_string(2, AllocationType::Young, AllocationHint::new())
                .to_handle_checked(),
        );
        let no_gc = DisallowGarbageCollection::new();
        let dest = str_.get_chars(no_gc);
        *dest.add(0).m() = lead;
        *dest.add(1).m() = trail;
        DirectHandle::from_direct_handle_seq_two_byte_string(str_)
    }

    /// Same, but always copies (never creates a SlicedString).
    /// {str} must be flat, {length} must be non-zero.
    pub unsafe fn new_copied_substring(&self, str_: DirectHandle<String>, begin: u32, length: u32) -> Handle_2<String> {
        // DCHECK(str->is_flat());  // Callers must flatten.
        rt::dcheck!(length > 0); // Callers must handle empty string.
        let one_byte: bool = {
            let no_gc = DisallowGarbageCollection::new();
            rt::local!(FlatContent, mut flat = str_.get_flat_content(no_gc.p()));
            if flat.is_one_byte() {
                true
            } else {
                String::is_one_byte(flat.to_uc16_vector().data().offset(begin as isize), length)
            }
        };
        if one_byte {
            let result =
                self.new_raw_one_byte_string(length, AllocationType::Young, AllocationHint::new()).to_handle_checked();
            let no_gc = DisallowGarbageCollection::new();
            let dest = result.get_chars(no_gc);
            String::write_to_flat(str_.deref(), dest, begin, length);
            Handle_2::<String>::from_handle(result)
        } else {
            let result =
                self.new_raw_two_byte_string(length, AllocationType::Young, AllocationHint::new()).to_handle_checked();
            let no_gc = DisallowGarbageCollection::new();
            let dest = result.get_chars(no_gc);
            String::write_to_flat(str_.deref(), dest, begin, length);
            Handle_2::<String>::from_handle(result)
        }
    }

    /// Same, but allocates a shared string in shared space.
    pub unsafe fn new_copied_substring_shared(
        &self,
        str_: DirectHandle<String>,
        begin: u32,
        length: u32,
    ) -> Handle_2<String> {
        // DCHECK(str->is_flat());  // Callers must flatten.
        rt::dcheck!(length > 0); // Callers must handle empty string.
        let one_byte: bool = {
            let no_gc = DisallowGarbageCollection::new();
            rt::local!(FlatContent, mut flat = str_.get_flat_content(no_gc.p()));
            if flat.is_one_byte() {
                true
            } else {
                String::is_one_byte(flat.to_uc16_vector().data().offset(begin as isize), length)
            }
        };
        if one_byte {
            let result = self.new_raw_shared_one_byte_string(length).to_handle_checked();
            let no_gc = DisallowGarbageCollection::new();
            let _publish_guard =
                rt::scoped(SharedObjectConditionalSafePublishGuard::new(result.deref().base, SharedFlag::new(true)));
            let dest = result.get_chars(no_gc);
            String::write_to_flat(str_.deref(), dest, begin, length);
            Handle_2::<String>::from_handle(result)
        } else {
            let result = self.new_raw_shared_two_byte_string(length).to_handle_checked();
            let no_gc = DisallowGarbageCollection::new();
            let _publish_guard =
                rt::scoped(SharedObjectConditionalSafePublishGuard::new(result.deref().base, SharedFlag::new(true)));
            let dest = result.get_chars(no_gc);
            String::write_to_flat(str_.deref(), dest, begin, length);
            Handle_2::<String>::from_handle(result)
        }
    }

    /// Create a new string object which holds a proper substring of a string.
    pub unsafe fn new_proper_sub_string(
        &self,
        mut str_: DirectHandle<String>,
        begin: u32,
        end: u32,
    ) -> Handle_2<String> {
        // DCHECK_LE(begin, str->length());
        // DCHECK_LE(end, str->length());
        str_ = String::flatten_isolate_string_direct_handle(self.isolate(), str_, AllocationType::Young);
        if begin >= end {
            return Handle_2::from_handle(self.empty_string());
        }
        let length = end.wrapping_sub(begin);
        if length == 1 {
            return self.lookup_single_character_string_from_code(str_.get(begin));
        }
        if length == 2 {
            // Optimization for 2-byte strings often used as keys in a decompression
            // dictionary.  Check whether we already have the string in the string
            // table to prevent creation of many unnecessary strings.
            let c1 = str_.get(begin);
            let c2 = str_.get(begin + 1);
            return self.make_or_find_two_character_string(c1, c2);
        }
        if !FlagValues::STRING_SLICES.to_value() || length < SlicedString::MIN_LENGTH {
            return self.new_copied_substring(str_, begin, length);
        }
        let mut offset = begin as i32;
        if is_sliced_string_heap_object(str_.deref().base) {
            let slice = cast::<SlicedString, String, _, DirectHandle<SlicedString>>(str_);
            str_ = direct_handle_tagged::<String, _, Handle_2<String>>(slice.parent(), self.isolate());
            offset = offset.wrapping_add((*slice.arrow().arrow().arrow()).offset());
        }
        if is_thin_string_heap_object(str_.deref().base) {
            let thin = cast::<ThinString, String, _, DirectHandle<ThinString>>(str_);
            str_ = <DirectHandle<String>>::from_direct_handle_internalized_string(direct_handle_tagged(
                thin.actual(),
                self.isolate(),
            ));
        }
        // DCHECK(is_seq_string(*str) || is_external_string(*str));
        let map = <DirectHandle<Map>>::from_handle(if str_.is_one_byte_representation() {
            self.sliced_one_byte_string_map()
        } else {
            self.sliced_two_byte_string_map()
        });
        let slice = cast::<SlicedString, HeapObject, _, Tagged<SlicedString>>(self.make(map, AllocationType::Young));
        slice.set_raw_hash_field(Name::EMPTY_HASH_FIELD as u32);
        slice.set_length(length);
        slice.set_parent(str_.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        slice.set_offset(offset);
        Handle_2::from_handle(handle::<_, Handle_2<SlicedString>>(slice, self.isolate()))
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Creates a new external String object.  There are two String encodings
    /// in the system: one-byte and two-byte.  Unlike other String types, it does
    /// not make sense to have a UTF-8 factory function for external strings,
    /// because we cannot change the underlying buffer.  Note that these strings
    /// are backed by a string resource that resides outside the V8 heap.
    pub unsafe fn new_external_string_from_one_byte(
        &self,
        resource: Ptr<ExternalOneByteStringResource>,
    ) -> MaybeHandle<String> {
        let length = resource.length();
        if length > String::MAX_LENGTH as usize {
            throw_new_error!(self.isolate(), new_invalid_string_length_error());
        }
        if length == 0 {
            return MaybeHandle::from_handle(self.empty_string());
        }
        let map = <DirectHandle<Map>>::from_handle(if resource.dyn_is_cacheable() {
            self.external_one_byte_string_map()
        } else {
            self.uncached_external_one_byte_string_map()
        });
        let wrapper = ExternalStringResourceWrapper::make(self.isolate());
        let external_string = cast::<ExternalOneByteString, HeapObject, _, Tagged<ExternalOneByteString>>(
            self.make(map, AllocationType::Old),
        );
        external_string.init_pointer_table_fields(self.isolate());
        external_string.set_length(length as u32);
        external_string.set_raw_hash_field(Name::EMPTY_HASH_FIELD as u32);
        wrapper.set_resource(resource.cast());
        external_string.set_resource_wrapper(self.isolate(), wrapper);
        self.isolate().heap_mut().register_external_string(Tagged::from_tagged(external_string));
        MaybeHandle::from_handle(Handle_2::with_object(<Tagged<String>>::from_tagged(external_string), self.isolate()))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn new_external_string_from_two_byte(
        &self,
        resource: Ptr<ExternalStringResource>,
    ) -> MaybeHandle<String> {
        let length = resource.length();
        if length > String::MAX_LENGTH as usize {
            throw_new_error!(self.isolate(), new_invalid_string_length_error());
        }
        if length == 0 {
            return MaybeHandle::from_handle(self.empty_string());
        }
        let map = <DirectHandle<Map>>::from_handle(if resource.dyn_is_cacheable() {
            self.external_two_byte_string_map()
        } else {
            self.uncached_external_two_byte_string_map()
        });
        let wrapper = ExternalStringResourceWrapper::make(self.isolate());
        let string = cast::<ExternalTwoByteString, HeapObject, _, Tagged<ExternalTwoByteString>>(
            self.make(map, AllocationType::Old),
        );
        string.init_pointer_table_fields(self.isolate());
        string.set_length(length as u32);
        string.set_raw_hash_field(Name::EMPTY_HASH_FIELD as u32);
        wrapper.set_resource(resource.cast());
        string.set_resource_wrapper(self.isolate(), wrapper);
        self.isolate().heap_mut().register_external_string(Tagged::from_tagged(string));
        MaybeHandle::from_handle(Handle_2::with_object(string, self.isolate()))
    }

    pub unsafe fn new_js_string_iterator(&self, string: Handle_2<String>) -> DirectHandle<JSStringIterator> {
        let map = <DirectHandle<Map>>::with_object(
            self.isolate().native_context().initial_string_iterator_map(),
            self.isolate(),
        );
        let flat_string = <DirectHandle<String>>::from_handle(String::flatten_isolate_string_handle(
            self.isolate(),
            string,
            AllocationType::Young,
        ));
        let iterator = <DirectHandle<JSStringIterator>>::from_handle(cast::<
            JSStringIterator,
            JSObject,
            _,
            Handle_2<JSStringIterator>,
        >(self.new_js_object_from_map(
            map,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )));
        let raw = iterator.deref();
        raw.set_string(flat_string.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        raw.set_index(0);
        iterator
    }

    pub unsafe fn new_symbol_internal(&self, kind: PrivateSymbolKind, allocation: AllocationType) -> Tagged<Symbol> {
        rt::dcheck!(!matches!(allocation, AllocationType::Young));
        // Statically ensure that it is safe to allocate symbols in paged spaces.
        const { assert!(size_of::<Symbol>() <= MAX_REGULAR_HEAP_OBJECT_SIZE as usize) };
        let symbol = cast::<Symbol, HeapObject, _, Tagged<Symbol>>(self.allocate_raw_with_immortal_map(
            size_of::<Symbol>() as i32,
            allocation,
            Tagged::from_tagged_read_only(self.read_only_roots().symbol_map()),
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        ));
        // Generate a random hash value.
        let hash = self.isolate().generate_identity_hash(BitField::<u32, 2, 30, u32>::MAX);
        symbol.set_raw_hash_field(Name::create_hash_field_value(hash as u32, HashFieldType::Hash));
        if self.isolate().read_only_heap().roots_init_complete() {
            symbol.set_description(
                TaggedUnion::from_tagged_read_only(self.read_only_roots().undefined_value()),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        } else {
            // Can't use setter during bootstrapping as its typecheck tries to access
            // the roots table before it is initialized.
            symbol.description.store_heap_object_ptr(
                symbol.deref().cast(),
                <TaggedUnion<Union<String, Undefined>>>::from_tagged_read_only(
                    self.read_only_roots().undefined_value(),
                ),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        }
        symbol.set_flags(SymbolFlags::new(0));
        symbol.set_private_symbol_kind(kind);
        symbol
    }

    /// Create a symbol in old or read-only space.
    pub unsafe fn new_symbol(&self, allocation: AllocationType) -> Handle_2<Symbol> {
        handle(self.new_symbol_internal(PrivateSymbolKind::Public, allocation), self.isolate())
    }

    pub unsafe fn new_private_symbol(&self, allocation: AllocationType) -> Handle_2<Symbol> {
        rt::dcheck!(!matches!(allocation, AllocationType::Young));
        let symbol = self.new_symbol_internal(PrivateSymbolKind::Internal, allocation);
        handle(symbol, self.isolate())
    }

    pub unsafe fn new_private_name_symbol(&self, name: DirectHandle<String>) -> DirectHandle<Symbol> {
        let symbol = self.new_symbol_internal(PrivateSymbolKind::FieldName, AllocationType::Old);
        symbol.set_description(TaggedUnion::from_tagged(name.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        direct_handle_tagged(symbol, self.isolate())
    }

    pub unsafe fn new_private_brand_symbol(&self, name: DirectHandle<String>) -> DirectHandle<Symbol> {
        let symbol = self.new_symbol_internal(PrivateSymbolKind::Brand, AllocationType::Old);
        symbol.set_description(TaggedUnion::from_tagged(name.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        direct_handle_tagged(symbol, self.isolate())
    }

    /// Allocates new context with given map, sets length and initializes the
    /// after-header part with uninitialized values and leaves the context header
    /// uninitialized.
    pub unsafe fn new_context_internal(
        &self,
        map: DirectHandle<Map>,
        size: i32,
        variadic_part_length: i32,
        allocation: AllocationType,
    ) -> Tagged<Context> {
        rt::dcheck!(Context::TODO_HEADER_SIZE <= size);
        rt::dcheck!(is_aligned_i32_i32(size, TAGGED_SIZE));
        rt::dcheck!(ContextField::MIN_CONTEXT_SLOTS as i32 <= variadic_part_length);
        rt::dcheck!(Context::size_for(variadic_part_length) <= size);
        let result = self.allocator().allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
            size,
            allocation,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        result.set_map_after_allocation(self.isolate(), map.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let context = cast::<Context, HeapObject, _, Tagged<Context>>(result);
        context.set_length(variadic_part_length);
        // DCHECK_EQ(context->size_from_map(*map), size);
        if size > Context::TODO_HEADER_SIZE {
            let start = context.raw_field(Context::TODO_HEADER_SIZE);
            let end = context.raw_field(size);
            let slot_count = end.sub(start.base);
            memset_tagged_slot_base(start.base, TaggedUnion::from_tagged(self.undefined_value().deref()), slot_count);
        }
        context
    }

    /// Create a global (but otherwise uninitialized) context.
    /// Creates new maps and new native context and wires them up.
    ///
    /// +-+------------->|NativeContext|
    /// | |                    |
    /// | |                   map
    /// | |                    v
    /// | |              |context_map| <Map(NATIVE_CONTEXT_TYPE)>
    /// | |                  |   |
    /// | +--native_context--+  map
    /// |                        v
    /// |   +------->|contextful_meta_map| <Map(MAP_TYPE)>
    /// |   |             |      |
    /// |   +-----map-----+      |
    /// |                        |
    /// +-----native_context-----+
    pub unsafe fn new_native_context(&self) -> Handle_2<NativeContext> {
        // All maps that belong to this new native context will have this meta map.
        // The native context does not exist yet, so create the map as contextless
        // for now.
        let contextful_meta_map = <DirectHandle<Map>>::from_handle(self.new_contextless_map(
            instance_types::MAP_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        contextful_meta_map.set_map(self.isolate(), contextful_meta_map.deref());
        let context_map = self.new_map_with_meta_map(
            contextful_meta_map,
            instance_types::NATIVE_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        if V8_FLAGS.log_maps.to_value() {
            log!(
                self.isolate(),
                map_event(
                    c"NewNativeContext".p(),
                    <DirectHandle<Map>>::from_handle(self.isolate().factory().meta_map()),
                    contextful_meta_map,
                    c"contextful meta map".p()
                )
            );
            log!(
                self.isolate(),
                map_event(
                    c"NewNativeContext".p(),
                    <DirectHandle<Map>>::from_handle(self.isolate().factory().meta_map()),
                    context_map,
                    c"native context map".p()
                )
            );
        }
        let context = cast::<NativeContext, Context, _, Tagged<NativeContext>>(self.new_context_internal(
            context_map,
            NativeContext::SIZE as i32,
            ContextField::NATIVE_CONTEXT_SLOTS as i32,
            AllocationType::Old,
        ));
        contextful_meta_map.set_native_context(context, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        context_map.set_native_context(context, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        context.set_meta_map(contextful_meta_map.deref());
        context.set_scope_info(self.native_scope_info().deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        context.set_previous(Tagged::new(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        context.set_extension(self.undefined_value().deref().base, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        context.set_errors_thrown(Smi::zero());
        context.set_is_wasm_js_installed(Smi::zero());
        context.set_is_wasm_jspi_installed(Smi::zero());
        context.set_math_random_index(Smi::zero());
        context.set_serialized_objects(self.empty_fixed_array().deref().base);
        context.init_microtask_queue(IsolateForPointerCompression::new(self.isolate()), Ptr::null());
        context.set_retained_maps(TaggedObject::from_tagged_impl(self.empty_weak_array_list().deref().base.base));
        handle(context, self.isolate())
    }

    /// Create a script context.
    pub unsafe fn new_script_context(
        &self,
        outer: DirectHandle<NativeContext>,
        scope_info: DirectHandle<ScopeInfo>,
    ) -> DirectHandle<Context> {
        // DCHECK(scope_info->is_script_scope());
        let variadic_part_length = scope_info.context_length();
        let context = self.new_context_internal(
            direct_handle_tagged(outer.script_context_map(), self.isolate()),
            Context::size_for(variadic_part_length),
            variadic_part_length,
            AllocationType::Old,
        );
        context.set_scope_info(scope_info.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        context.set_previous(Tagged::from_tagged(outer.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // DCHECK(context->is_script_context());
        direct_handle_tagged(context, self.isolate())
    }

    /// Create an empty script context table.
    pub unsafe fn new_script_context_table(&self) -> Handle_2<ScriptContextTable> {
        ScriptContextTable::make(self.isolate(), INITIAL_CAPACITY, AllocationType::Young)
    }
}

pub const INITIAL_CAPACITY: u32 = 0;

impl Factory {
    /// Create a module context.
    pub unsafe fn new_module_context(
        &self,
        module: DirectHandle<SourceTextModule>,
        outer: DirectHandle<NativeContext>,
        scope_info: DirectHandle<ScopeInfo>,
    ) -> DirectHandle<Context> {
        // TODO(v8:13567): Const tracking let in module contexts.
        // DCHECK_EQ(scope_info->scope_type(), MODULE_SCOPE);
        let variadic_part_length = scope_info.context_length();
        let context = self.new_context_internal(
            DirectHandle::from_handle(self.isolate().module_context_map()),
            Context::size_for(variadic_part_length),
            variadic_part_length,
            AllocationType::Old,
        );
        context.set_scope_info(scope_info.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        context.set_previous(Tagged::from_tagged(outer.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        context.set_extension(module.deref().base, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // DCHECK(context->is_module_context());
        direct_handle_tagged(context, self.isolate())
    }

    /// Create a function or eval context.
    pub unsafe fn new_function_context(
        &self,
        outer: DirectHandle<Context>,
        scope_info: DirectHandle<ScopeInfo>,
    ) -> DirectHandle<Context> {
        let map: DirectHandle<Map> = match scope_info.scope_type() {
            ScopeType::EVAL_SCOPE => <DirectHandle<Map>>::from_handle(self.isolate().eval_context_map()),
            ScopeType::FUNCTION_SCOPE => <DirectHandle<Map>>::from_handle(self.isolate().function_context_map()),
            _ => unreachable!(),
        };
        let variadic_part_length = scope_info.context_length();
        let context = self.new_context_internal(
            map,
            Context::size_for(variadic_part_length),
            variadic_part_length,
            AllocationType::Young,
        );
        context.set_scope_info(scope_info.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        context.set_previous(outer.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        direct_handle_tagged(context, self.isolate())
    }

    /// Create a catch context.
    pub unsafe fn new_catch_context(
        &self,
        previous: DirectHandle<Context>,
        scope_info: DirectHandle<ScopeInfo>,
        thrown_object: DirectHandle<Object, Handle<Object>>,
    ) -> DirectHandle<Context> {
        // DCHECK_EQ(scope_info->scope_type(), CATCH_SCOPE);
        const { assert!(ContextField::MIN_CONTEXT_SLOTS as i32 == ContextField::THROWN_OBJECT_INDEX as i32) };
        // TODO(ishell): Take the details from CatchContext class.
        let variadic_part_length = ContextField::MIN_CONTEXT_SLOTS as i32 + 1;
        let context = self.new_context_internal(
            DirectHandle::from_handle(self.isolate().catch_context_map()),
            Context::size_for(variadic_part_length),
            variadic_part_length,
            AllocationType::Young,
        );
        rt::dcheck!(HeapLayout::in_young_generation_heap_object(context.base));
        context.set_scope_info(scope_info.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        context.set_previous(previous.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        context.set_no_cell(
            ContextField::THROWN_OBJECT_INDEX as i32,
            thrown_object.deref_object(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        direct_handle_tagged(context, self.isolate())
    }

    pub unsafe fn new_debug_evaluate_context(
        &self,
        previous: DirectHandle<Context>,
        scope_info: DirectHandle<ScopeInfo>,
        extension: DirectHandle<JSReceiver>,
        wrapped: DirectHandle<Context>,
    ) -> Handle_2<Context> {
        // DCHECK(scope_info->is_debug_evaluate_scope());
        let ext: DirectHandle<HeapObject> = if extension.is_null() {
            <DirectHandle<HeapObject>>::from_handle(cast::<HeapObject, Undefined, _, Handle_2<HeapObject>>(
                self.undefined_value(),
            ))
        } else {
            cast::<HeapObject, JSReceiver, _, DirectHandle<HeapObject>>(extension)
        };
        // TODO(ishell): Take the details from DebugEvaluateContextContext class.
        let variadic_part_length = ContextField::MIN_CONTEXT_EXTENDED_SLOTS as i32 + 1;
        let context = self.new_context_internal(
            DirectHandle::from_handle(self.isolate().debug_evaluate_context_map()),
            Context::size_for(variadic_part_length),
            variadic_part_length,
            AllocationType::Young,
        );
        rt::dcheck!(HeapLayout::in_young_generation_heap_object(context.base));
        context.set_scope_info(scope_info.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        context.set_previous(previous.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        context.set_extension(ext.deref_heap_object(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        if !wrapped.is_null() {
            context.set_no_cell(
                ContextField::WRAPPED_CONTEXT_INDEX as i32,
                TaggedObject::from_tagged_impl(wrapped.deref().base.base),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        }
        handle(context, self.isolate())
    }

    /// Create a 'with' context.
    pub unsafe fn new_with_context(
        &self,
        previous: DirectHandle<Context>,
        scope_info: DirectHandle<ScopeInfo>,
        extension: DirectHandle<JSReceiver>,
    ) -> Handle_2<Context> {
        // DCHECK_EQ(scope_info->scope_type(), WITH_SCOPE);
        // TODO(ishell): Take the details from WithContext class.
        let variadic_part_length = ContextField::MIN_CONTEXT_EXTENDED_SLOTS as i32;
        let context = self.new_context_internal(
            DirectHandle::from_handle(self.isolate().with_context_map()),
            Context::size_for(variadic_part_length),
            variadic_part_length,
            AllocationType::Young,
        );
        rt::dcheck!(HeapLayout::in_young_generation_heap_object(context.base));
        context.set_scope_info(scope_info.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        context.set_previous(previous.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        context.set_extension(extension.deref().base, WriteBarrierMode::SKIP_WRITE_BARRIER);
        handle(context, self.isolate())
    }

    /// Create a block context.
    pub unsafe fn new_block_context(
        &self,
        previous: DirectHandle<Context>,
        scope_info: DirectHandle<ScopeInfo>,
    ) -> DirectHandle<Context> {
        // DCHECK_IMPLIES(scope_info->scope_type() != BLOCK_SCOPE, scope_info->scope_type() == CLASS_SCOPE);
        let variadic_part_length = scope_info.context_length();
        let context = self.new_context_internal(
            DirectHandle::from_handle(self.isolate().block_context_map()),
            Context::size_for(variadic_part_length),
            variadic_part_length,
            AllocationType::Young,
        );
        rt::dcheck!(HeapLayout::in_young_generation_heap_object(context.base));
        context.set_scope_info(scope_info.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        context.set_previous(previous.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        direct_handle_tagged(context, self.isolate())
    }

    /// Create a context that's used by builtin functions.
    ///
    /// These are similar to function context but don't have a previous
    /// context or any scope info. These are used to store spec defined
    /// context values.
    pub unsafe fn new_builtin_context(
        &self,
        native_context: DirectHandle<NativeContext>,
        variadic_part_length: i32,
    ) -> DirectHandle<Context> {
        rt::dcheck!(ContextField::MIN_CONTEXT_SLOTS as i32 <= variadic_part_length);
        let context = self.new_context_internal(
            DirectHandle::from_handle(self.isolate().function_context_map()),
            Context::size_for(variadic_part_length),
            variadic_part_length,
            AllocationType::Young,
        );
        rt::dcheck!(HeapLayout::in_young_generation_heap_object(context.base));
        context.set_scope_info(
            Tagged::from_tagged_read_only(self.read_only_roots().empty_scope_info()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        context.set_previous(Tagged::from_tagged(native_context.deref()), WriteBarrierMode::SKIP_WRITE_BARRIER);
        direct_handle_tagged(context, self.isolate())
    }

    /// Create a context cell with a const value.
    pub unsafe fn new_context_cell(
        &self,
        value: DirectHandle<JSAny, Handle<JSAny>>,
        allocation_type: AllocationType,
    ) -> DirectHandle<ContextCell> {
        let cell = cast::<ContextCell, HeapObject, _, Tagged<ContextCell>>(
            self.make(DirectHandle::from_handle(self.context_cell_map()), allocation_type),
        );
        cell.set_tagged_value(value.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        cell.set_dependent_code(
            DependentCode::empty_dependent_code(Ptr::to(&mut ReadOnlyRoots::from_isolate(self.isolate()))),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        cell.set_float64_value(0.0);
        cell.set_state(ContextCellState::Const);
        direct_handle_tagged(cell, self.isolate())
    }

    pub unsafe fn new_aliased_arguments_entry(
        &self,
        mut aliased_context_slot: i32,
    ) -> DirectHandle<AliasedArgumentsEntry> {
        FactoryBase::<Self>::make_3::<AliasedArgumentsEntry, { AllocationType::Young as u8 }, Ptr<i32>, i32>(
            self,
            aliased_context_slot.p(),
        )
    }

    pub unsafe fn new_accessor_info(&self) -> DirectHandle<AccessorInfo> {
        let info = cast::<AccessorInfo, HeapObject, _, Tagged<AccessorInfo>>(
            self.make(DirectHandle::from_handle(self.accessor_info_map()), AllocationType::Old),
        );
        info.set_data(
            TaggedObject::from_tagged_impl(self.undefined_value().deref().base.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        info.set_name(Tagged::from_tagged(self.empty_string().deref()), WriteBarrierMode::SKIP_WRITE_BARRIER);
        // Must clear the flags, it was initialized as undefined.
        info.set_flags(AccessorInfoFlags::new());
        info.set_is_sloppy(true);
        info.set_initial_property_attributes(NONE);
        info.init_getter(IsolateForSandbox::from_isolate(self.isolate()), NULL_ADDRESS);
        info.init_setter(IsolateForSandbox::from_isolate(self.isolate()), NULL_ADDRESS);
        info.clear_padding();
        direct_handle_tagged(info, self.isolate())
    }

    pub unsafe fn new_access_check_info(&self) -> DirectHandle<AccessCheckInfo> {
        FactoryBase::<Self>::make_2::<AccessCheckInfo, { AllocationType::Old as u8 }, ()>(self)
    }

    pub unsafe fn new_interceptor_info(
        &self,
        kind: InterceptorKind,
        allocation: AllocationType,
    ) -> DirectHandle<InterceptorInfo> {
        let info = cast::<InterceptorInfo, HeapObject, _, Tagged<InterceptorInfo>>(
            self.make(DirectHandle::from_handle(self.interceptor_info_map()), allocation),
        );
        info.set_data(
            TaggedObject::from_tagged_impl(self.undefined_value().deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        info.set_flags(InterceptorInfoFlags::new().with_named(matches!(kind, InterceptorKind::Named)));
        info.clear_padding();
        info.init_named_getter();
        info.init_named_setter();
        info.init_named_query();
        info.init_named_descriptor();
        info.init_named_deleter();
        info.init_named_enumerator();
        info.init_named_definer();
        info.init_indexed_index_of();
        info.init_indexed_iterable_to_list();
        direct_handle_tagged(info, self.isolate())
    }

    pub unsafe fn new_error_stack_data(
        &self,
        mut raw_data_for_call_site_infos_or_formatted_stack: DirectHandle<
            UnionStringFixedArray,
            Handle<UnionStringFixedArray>,
        >,
        mut stack_trace: DirectHandle<StackTraceInfo>,
    ) -> DirectHandle<ErrorStackData> {
        FactoryBase::<Self>::make::<
            ErrorStackData,
            { AllocationType::Young as u8 },
            Ptr<DirectHandle<UnionStringFixedArray, Handle<UnionStringFixedArray>>>,
            DirectHandle<UnionStringFixedArray, Handle<UnionStringFixedArray>>,
            DirectHandle<StackTraceInfo>,
            DirectHandle<StackTraceInfo>,
            (),
        >(self, raw_data_for_call_site_infos_or_formatted_stack.p(), stack_trace.p())
    }

    pub unsafe fn process_new_script(&self, script: DirectHandle<Script>, script_event_type: ScriptEventType) {
        let script_id = script.id();
        if script_id != Script::TEMPORARY_SCRIPT_ID {
            let mut scripts = <DirectHandle<WeakArrayList>>::from_handle(self.script_list());
            scripts = WeakArrayList::append(
                self.isolate(),
                scripts,
                MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_script(script)),
                AllocationType::Old,
            );
            self.isolate().heap_mut().set_script_list(scripts.deref());
        }
        if is_string_heap_object(script.source().base) && self.isolate().needs_source_positions() {
            Script::init_line_ends(self.isolate(), script);
        }
        log!(self.isolate(), script_event(script_event_type, script_id));
    }

    pub unsafe fn clone_script(
        &self,
        mut script: DirectHandle<Script>,
        mut source: DirectHandle<String>,
    ) -> Handle_2<Script> {
        let mut script_id = self.isolate().get_next_script_id();
        let new_script_handle = indirect_handle_with_isolate(
            FactoryBase::<Self>::make_direct_handle::<
                Script,
                { AllocationType::Old as u8 },
                Ptr<i32>,
                Script,
                String,
                Handle_2<String>,
                i32,
            >(self, script.p(), source.p(), script_id.p()),
            self.isolate(),
        );
        self.process_new_script(DirectHandle::from_handle(new_script_handle), ScriptEventType::Create);
        new_script_handle
    }

    /// Allocate various microtasks.
    pub unsafe fn new_callable_task(
        &self,
        mut callable: DirectHandle<JSReceiver>,
        mut context: DirectHandle<NativeContext>,
    ) -> DirectHandle<CallableTask> {
        // DCHECK(is_callable(*callable));
        // V8_ENABLE_CONTINUATION_PRESERVED_EMBEDDER_DATA
        FactoryBase::<Self>::make_direct_handle::<
            CallableTask,
            { AllocationType::Young as u8 },
            Handle<Object>,
            JSReceiver,
            NativeContext,
            Handle_2<NativeContext>,
            Handle<Object>,
        >(
            self,
            callable.p(),
            context.p(),
            Ptr::to(&mut self.isolate().isolate_data_mut().continuation_preserved_embedder_data_handle()),
        )
    }

    pub unsafe fn new_callback_task(
        &self,
        mut callback: DirectHandle<Foreign>,
        mut data: DirectHandle<Object, Handle<Object>>,
    ) -> DirectHandle<CallbackTask> {
        // V8_ENABLE_CONTINUATION_PRESERVED_EMBEDDER_DATA
        FactoryBase::<Self>::make_direct_handle::<
            CallbackTask,
            { AllocationType::Young as u8 },
            Handle<Object>,
            Foreign,
            Object,
            Handle<Object>,
            Handle<Object>,
        >(
            self,
            callback.p(),
            data.p(),
            Ptr::to(&mut self.isolate().isolate_data_mut().continuation_preserved_embedder_data_handle()),
        )
    }

    pub unsafe fn new_promise_resolve_thenable_job_task(
        &self,
        mut promise_to_resolve: DirectHandle<JSPromise>,
        mut thenable: DirectHandle<JSReceiver>,
        mut then: DirectHandle<JSReceiver>,
        mut context: DirectHandle<Context>,
    ) -> DirectHandle<PromiseResolveThenableJobTask> {
        // DCHECK(is_callable(*then));
        // V8_ENABLE_CONTINUATION_PRESERVED_EMBEDDER_DATA
        FactoryBase::<Self>::make_ref::<
            PromiseResolveThenableJobTask,
            { AllocationType::Young as u8 },
            Ptr<DirectHandle<JSReceiver>>,
            Handle<Object>,
            DirectHandle<JSPromise>,
            JSReceiver,
            Handle_2<JSReceiver>,
            DirectHandle<JSReceiver>,
            DirectHandle<Context>,
            Handle<Object>,
            DirectHandle<JSPromise>,
        >(
            self,
            promise_to_resolve.p(),
            thenable.p(),
            then.p(),
            context.p(),
            Ptr::to(&mut self.isolate().isolate_data_mut().continuation_preserved_embedder_data_handle()),
        )
    }

    pub unsafe fn new_wasm_trusted_instance_data(&self) -> DirectHandle<WasmTrustedInstanceData> {
        let result = trusted_cast::<WasmTrustedInstanceData, HeapObject, _, Tagged<WasmTrustedInstanceData>>(
            self.allocate_raw_with_immortal_map(
                WasmTrustedInstanceData::SIZE as i32,
                AllocationType::Trusted,
                Tagged::from_tagged_read_only(self.read_only_roots().wasm_trusted_instance_data_map()),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        // Published after fields are initialized on the caller side.
        result.init_dont_publish(self.isolate());
        let begin = TAGGED_FIELD_OFFSETS.p().begin();
        let end = TAGGED_FIELD_OFFSETS.p().end();
        while !eq_wrap_iter(begin, end) {
            let offset = *begin.deref() as i32;
            result
                .raw_field(offset)
                .store(TaggedObject::from_tagged_impl(self.read_only_roots().undefined_value().base.base.base));
            begin.inc();
        }
        let begin_2 = PROTECTED_FIELD_OFFSETS.p().begin();
        let end_2 = PROTECTED_FIELD_OFFSETS.p().end();
        while !eq_wrap_iter(begin_2, end_2) {
            let offset = *begin_2.deref() as i32;
            result.clear_protected_pointer_field(offset);
            begin_2.inc();
        }
        direct_handle_tagged(result, self.isolate())
    }

    pub unsafe fn new_wasm_dispatch_table(
        &self,
        length: i32,
        table_type: CanonicalValueType,
    ) -> DirectHandle<WasmDispatchTable> {
        let _cmp = length <= WasmDispatchTable::MAX_LENGTH;
        rt::check!(_cmp, v8_fatal, c"length <= WasmDispatchTable::kMaxLength");
        let mut offheap_data = <DirectHandle<TrustedManaged<WasmDispatchTableData>>>::new();
        if length > 0 {
            // TODO(jkummerow): Any chance to get a better estimate?
            let estimated_offheap_size: usize = 0;
            offheap_data =
                TrustedManaged::<WasmDispatchTableData>::from(self.isolate(), estimated_offheap_size, make_shared());
        }
        let bytes = WasmDispatchTable::size_for(length);
        let result = unchecked_cast_heap_object::<Tagged<WasmDispatchTable>>(self.allocate_raw_with_immortal_map(
            bytes,
            AllocationType::Trusted,
            Tagged::from_tagged_read_only(self.read_only_roots().wasm_dispatch_table_map()),
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        ));
        result.write_field::<i32>(WasmDispatchTable::LENGTH_OFFSET, length);
        result.write_field::<i32>(WasmDispatchTable::CAPACITY_OFFSET, length);
        if length > 0 {
            result.set_protected_offheap_data(offheap_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            result.clear_protected_offheap_data();
        }
        result.set_protected_uses(
            self.empty_protected_weak_fixed_array().deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        result.set_table_type(table_type);
        for i in 0..length {
            result.clear(i, NewOrExistingEntry::NewEntry);
        }
        result.init_and_publish(self.isolate());
        direct_handle_tagged(result, self.isolate())
    }

    pub unsafe fn new_wasm_dispatch_table_for_imports(&self, length: i32) -> DirectHandle<WasmDispatchTableForImports> {
        let _cmp = length <= WasmDispatchTableForImports::MAX_LENGTH;
        rt::check!(_cmp, v8_fatal, c"length <= WasmDispatchTableForImports::kMaxLength");
        // Very rough estimate: half the imports need wrappers, each wrapper needs
        // an entry in a std::unordered_map<int, std::shared_ptr<...>>, the map
        // is probably about half full.
        let per_entry_size: usize =
            size_of::<i32>() + size_of::<shared_ptr<WasmWrapperHandle>>() + 2 * size_of::<Ptr<rt::c_void>>();
        let estimated_offheap_size = (length as usize).wrapping_mul(per_entry_size);
        let offheap_data =
            TrustedManaged::<WasmDispatchTableData>::from(self.isolate(), estimated_offheap_size, make_shared());
        let bytes = WasmDispatchTableForImports::size_for(length);
        let result =
            unchecked_cast_heap_object::<Tagged<WasmDispatchTableForImports>>(self.allocate_raw_with_immortal_map(
                bytes,
                AllocationType::Trusted,
                Tagged::from_tagged_read_only(self.read_only_roots().wasm_dispatch_table_for_imports_map()),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ));
        result.write_field::<i32>(WasmDispatchTableForImports::LENGTH_OFFSET, length);
        result.set_protected_offheap_data(offheap_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        for i in 0..length {
            result.clear(i, NewOrExistingEntry::NewEntry);
        }
        direct_handle_tagged(result, self.isolate())
    }

    pub unsafe fn new_wasm_type_info(
        &self,
        type_: CanonicalValueType,
        element_type: CanonicalValueType,
        opt_parent: DirectHandle<Map>,
        num_supertypes: i32,
        shared: SharedFlag,
    ) -> DirectHandle<WasmTypeInfo> {
        // We allocate WasmTypeInfo objects in old space for two reasons:
        // (1) They are referenced by Maps, which are assumed to be long-lived,
        //     so allocating the WTI in old space is a bit more efficient.
        // (2) The object visitors need to read the WasmTypeInfo to find tagged
        //     fields in Wasm structs; in the middle of a GC cycle that's only
        //     safe to do if the WTI is in old space.
        //
        // We round up the requested number of supertypes to
        // MINIMUM_SUPERTYPE_ARRAY_SIZE, so that generated code can skip the bounds
        // check when the index is statically known to be sufficiently small.
        // {num_supertypes-1} supertypes will be copied from {opt_parent}'s
        // supertypes list, then {opt_parent} is appended.
        let min_supertypes = MINIMUM_SUPERTYPE_ARRAY_SIZE as i32;
        let actual_supertypes = min_supertypes.max(num_supertypes);
        let map = self.wasm_type_info_map().deref();
        let result = cast::<WasmTypeInfo, HeapObject, _, Tagged<WasmTypeInfo>>(self.allocate_raw_with_immortal_map(
            WasmTypeInfo::size_for(actual_supertypes),
            if *shared.to_ref() { AllocationType::SharedOld } else { AllocationType::Old },
            map,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        ));
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(result.base, shared));
        result.set_supertypes_length(actual_supertypes);
        let mut i: i32 = 0;
        if !opt_parent.is_null() {
            let parent_type_info = opt_parent.wasm_type_info();
            while i < num_supertypes.wrapping_sub(1) {
                result.set_supertypes(
                    i,
                    parent_type_info.supertypes_with_i32(i),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                i += 1;
            }
            result.set_supertypes(
                i,
                TaggedObject::from_tagged_impl(opt_parent.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            i = i.wrapping_add(1);
        }
        while i < actual_supertypes {
            result.set_supertypes(
                i,
                TaggedObject::from_tagged_impl(self.undefined_value().deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            i += 1;
        }
        result.set_canonical_type(type_.raw_bit_field());
        result.set_canonical_element_type(element_type.raw_bit_field());
        direct_handle_tagged(result, self.isolate())
    }

    pub unsafe fn new_wasm_import_data(
        &self,
        callable: DirectHandle<HeapObject>,
        suspend: Suspend,
        importing_instance_data: MaybeDirectHandle<WasmTrustedInstanceData>,
        sig: Ptr<CanonicalSig>,
    ) -> DirectHandle<WasmImportData> {
        let wrapper_budget_cell = <DirectHandle<Cell>>::from_handle(
            self.new_cell_with_value(Smi::from_int(V8_FLAGS.wasm_wrapper_tiering_budget.to_value())),
        );
        let map = self.wasm_import_data_map().deref();
        let result =
            trusted_cast::<WasmImportData, HeapObject, _, Tagged<WasmImportData>>(self.allocate_raw_with_immortal_map(
                map.instance_size(),
                AllocationType::Trusted,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ));
        result.set_native_context(self.isolate().native_context().deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result.set_callable(
            TaggedUnion::from_tagged_union(cast::<
                Union<Undefined, JSReceiver>,
                HeapObject,
                _,
                TaggedUnion<Union<Undefined, JSReceiver>>,
            >(callable.deref_heap_object())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        result.set_suspend(suspend);
        if importing_instance_data.is_null() {
            result.clear_importing_instance_data();
        } else {
            result.set_importing_instance_data(
                importing_instance_data.to_handle_checked().deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        result.set_wrapper_budget(wrapper_budget_cell.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result.set_sig(sig);
        direct_handle_tagged(result, self.isolate())
    }

    pub unsafe fn new_wasm_fast_api_call_data(
        &self,
        signature: DirectHandle<HeapObject>,
        callback_data: DirectHandle<Object, Handle<Object>>,
    ) -> DirectHandle<WasmFastApiCallData> {
        let map = self.wasm_fast_api_call_data_map().deref();
        let result = cast::<WasmFastApiCallData, HeapObject, _, Tagged<WasmFastApiCallData>>(
            self.allocate_raw_with_immortal_map(
                map.instance_size(),
                AllocationType::Old,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        result.set_signature(signature.deref_heap_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result.set_callback_data(callback_data.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result.set_cached_map(
            TaggedUnionMapWeak::from_tagged_read_only(self.read_only_roots().null_value()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        direct_handle_tagged(result, self.isolate())
    }

    pub unsafe fn new_wasm_internal_function(
        &self,
        implicit_arg: DirectHandle<TrustedObject>,
        mut function_index: i32,
        mut call_target: WasmCodePointer,
        mut sig: Ptr<CanonicalSig>,
    ) -> DirectHandle<WasmInternalFunction> {
        FactoryBase::<Self>::make_ref::<
            WasmInternalFunction,
            { AllocationType::Trusted as u8 },
            DirectHandleWasmTrustedInstanceData,
            Ptr<Ptr<CanonicalSig>>,
            Ptr<Isolate>,
            Union<WasmTrustedInstanceData, WasmImportData>,
            Handle<Union<WasmTrustedInstanceData, WasmImportData>>,
            i32,
            WasmCodePointer,
            Ptr<CanonicalSig>,
            Isolate,
        >(
            self,
            Ptr::to(&mut self.isolate()),
            Ptr::to(&mut trusted_cast::<
                Union<WasmTrustedInstanceData, WasmImportData>,
                TrustedObject,
                _,
                DirectHandleWasmTrustedInstanceData,
            >(implicit_arg)),
            function_index.p(),
            call_target.p(),
            sig.p(),
        )
    }

    pub unsafe fn new_wasm_func_ref(
        &self,
        mut internal_function: DirectHandle<WasmInternalFunction>,
        mut rtt: DirectHandle<Map>,
    ) -> DirectHandle<WasmFuncRef> {
        FactoryBase::<Self>::make::<
            WasmFuncRef,
            { AllocationType::Old as u8 },
            Ptr<DirectHandle<WasmInternalFunction>>,
            DirectHandle<WasmInternalFunction>,
            DirectHandle<Map>,
            DirectHandle<Map>,
            (),
        >(self, internal_function.p(), rtt.p())
    }

    pub unsafe fn new_wasm_resume_data(
        &self,
        suspender: DirectHandle<WasmSuspenderObject>,
        on_resume: OnResume,
    ) -> DirectHandle<WasmResumeData> {
        let map = self.wasm_resume_data_map().deref();
        let result =
            cast::<WasmResumeData, HeapObject, _, Tagged<WasmResumeData>>(self.allocate_raw_with_immortal_map(
                map.instance_size(),
                AllocationType::Old,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ));
        result.set_trusted_suspender(suspender.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result.set_on_resume(on_resume as i32);
        direct_handle_tagged(result, self.isolate())
    }

    pub unsafe fn new_wasm_suspender_object(&self) -> DirectHandle<WasmSuspenderObject> {
        let map = self.wasm_suspender_object_map().deref();
        let suspender = trusted_cast::<WasmSuspenderObject, HeapObject, _, Tagged<WasmSuspenderObject>>(
            self.allocate_raw_with_immortal_map(
                map.instance_size(),
                AllocationType::Trusted,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        suspender.set_stack(Ptr::null());
        suspender.clear_parent();
        suspender.set_promise(
            TaggedUnion::from_tagged(self.undefined_value().deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        suspender.set_resume(
            TaggedUnion::from_tagged(self.undefined_value().deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        suspender.set_reject(
            TaggedUnion::from_tagged(self.undefined_value().deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        suspender.init_and_publish(self.isolate());
        direct_handle_tagged(suspender, self.isolate())
    }

    pub unsafe fn new_wasm_suspender_object_initialized(&self) -> DirectHandle<WasmSuspenderObject> {
        let promise = <DirectHandle<JSPromise>>::from_handle(self.new_js_promise(DirectHandle::new()));
        let suspender = self.new_wasm_suspender_object();
        suspender.set_promise(TaggedUnion::from_tagged(promise.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // Instantiate the callable object which resumes this Suspender. This will be
        // used implicitly as the onFulfilled callback of the returned JS promise.
        let resume_data = self.new_wasm_resume_data(suspender, OnResume::Continue);
        let resume_sfi = self.new_shared_function_info_for_wasm_resume(resume_data);
        let context = <DirectHandle<Context>>::from_handle_native_context(self.isolate().native_context());
        let resume: DirectHandle<JSObject> = {
            rt::local!(t = JSFunctionBuilder::construct(self.isolate(), resume_sfi, context));
            <DirectHandle<JSObject>>::from_handle_js_function(t.build())
        };
        let reject_data = self.isolate().factory().new_wasm_resume_data(suspender, OnResume::Throw);
        let reject_sfi = self.isolate().factory().new_shared_function_info_for_wasm_resume(reject_data);
        let reject: DirectHandle<JSObject> = {
            rt::local!(t = JSFunctionBuilder::construct(self.isolate(), reject_sfi, context));
            <DirectHandle<JSObject>>::from_handle_js_function(t.build())
        };
        suspender.set_resume(TaggedUnion::from_tagged(resume.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        suspender.set_reject(TaggedUnion::from_tagged(reject.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        suspender
    }

    pub unsafe fn new_wasm_continuation_object(
        &self,
        stack_obj: DirectHandle<WasmStackObject>,
    ) -> DirectHandle<WasmContinuationObject> {
        let map = self.wasm_continuation_object_map().deref();
        let obj = cast::<WasmContinuationObject, HeapObject, _, Tagged<WasmContinuationObject>>(
            self.allocate_raw_with_immortal_map(
                map.instance_size(),
                AllocationType::Young,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        let cont = <DirectHandle<WasmContinuationObject>>::with_object(obj, self.isolate());
        cont.set_stack_obj(stack_obj.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        cont
    }

    pub unsafe fn new_wasm_stack_object(&self, stack: Ptr<StackMemory>) -> DirectHandle<WasmStackObject> {
        let map = self.wasm_stack_object_map().deref();
        let obj = cast::<WasmStackObject, HeapObject, _, Tagged<WasmStackObject>>(self.allocate_raw_with_immortal_map(
            map.instance_size(),
            AllocationType::Young,
            map,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        ));
        let result = <DirectHandle<WasmStackObject>>::with_object(obj, self.isolate());
        result.init_stack(IsolateForSandbox::from_isolate(self.isolate()), stack);
        result
    }

    pub unsafe fn new_wasm_exported_function_data(
        &self,
        instance_data: DirectHandle<WasmTrustedInstanceData>,
        func_ref: DirectHandle<WasmFuncRef>,
        internal_function: DirectHandle<WasmInternalFunction>,
        wrapper_budget: i32,
        promise: Promise,
    ) -> DirectHandle<WasmExportedFunctionData> {
        let func_index = internal_function.function_index();
        let wrapper_budget_cell =
            <DirectHandle<Cell>>::from_handle(self.new_cell_with_value(Smi::from_int(wrapper_budget)));
        let map = self.wasm_exported_function_data_map().deref();
        let result = trusted_cast::<WasmExportedFunctionData, HeapObject, _, Tagged<WasmExportedFunctionData>>(
            self.allocate_raw_with_immortal_map(
                map.instance_size(),
                AllocationType::Trusted,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        result.set_func_ref(func_ref.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result.set_internal(internal_function.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result.set_instance_data(instance_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result.set_function_index(func_index);
        result.set_wrapper_budget(wrapper_budget_cell.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // We can't skip the write barrier because Code objects are not immovable.
        result.set_c_wrapper_code(
            self.isolate().builtins().code_handle(builtin::Illegal).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        result.set_packed_args_size(0);
        result.set_js_promise_flags(
            (<BitField<Suspend, 0, 1>>::encode(Suspend::NoSuspend) | <BitField<Promise, 1, 1>>::encode(promise)) as i32,
        );
        result.init_and_publish(self.isolate());
        direct_handle_tagged(result, self.isolate())
    }

    pub unsafe fn new_wasm_capi_function_data(
        &self,
        call_target: usize,
        embedder_data: DirectHandle<CppGCManagedBase>,
        rtt: DirectHandle<Map>,
        sig: Ptr<CanonicalSig>,
    ) -> DirectHandle<WasmCapiFunctionData> {
        let import_data = self.new_wasm_import_data(
            DirectHandle::from_handle_undefined(self.undefined_value()),
            Suspend::NoSuspend,
            MaybeDirectHandle::from_direct_handle(<DirectHandle<WasmTrustedInstanceData>>::new()),
            sig,
        );
        let internal = self.new_wasm_internal_function(
            <DirectHandle<TrustedObject>>::from_direct_handle_wasm_import_data(import_data),
            -1,
            get_process_wide_wasm_code_pointer_table().get_or_create_handle_for_native_function(call_target),
            sig,
        );
        let func_ref = self.new_wasm_func_ref(internal, rtt);
        // We have no generic wrappers for C-API functions, so we don't need to
        // set any call origin on {import_data}.
        let map = self.wasm_capi_function_data_map().deref();
        let result = trusted_cast::<WasmCapiFunctionData, HeapObject, _, Tagged<WasmCapiFunctionData>>(
            self.allocate_raw_with_immortal_map(
                map.instance_size(),
                AllocationType::Trusted,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        result.set_func_ref(func_ref.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result.set_internal(internal.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result.set_embedder_data(embedder_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result.set_js_promise_flags(
            (<BitField<Suspend, 0, 1>>::encode(Suspend::NoSuspend)
                | <BitField<Promise, 1, 1>>::encode(Promise::NoPromise)) as i32,
        );
        result.init_and_publish(self.isolate());
        direct_handle_tagged(result, self.isolate())
    }

    /// The resulting array will be uninitialized, which means GC might fail for
    /// reference arrays until initialization. Follow this up with a
    /// {DisallowGarbageCollection} scope until initialization.
    pub unsafe fn new_wasm_array_uninitialized(
        &self,
        length: u32,
        map: DirectHandle<Map>,
        allocation: AllocationType,
    ) -> Tagged<WasmArray> {
        let element_size = WasmArray::decode_element_size_from_map(map.deref());
        rt::dcheck!(length <= WasmArray::max_length_u32(element_size as u32) as u32);
        let is_shared = matches!(allocation, AllocationType::SharedOld);
        // DCHECK_EQ(is_shared, HeapLayout::in_writable_shared_space(*map));
        let raw = self.allocate_raw(
            WasmArray::size_for_i32(element_size, length as i32, SharedFlag::from_copy(is_shared)),
            allocation,
            if is_shared { AllocationAlignment::DoubleAligned } else { AllocationAlignment::TaggedAligned },
            AllocationHint::new(),
        );
        raw.set_map_after_allocation(self.isolate(), map.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let result = cast::<WasmArray, HeapObject, _, Tagged<WasmArray>>(raw);
        result.set_raw_properties_or_hash_relaxed_store_tag(
            TaggedUnionSwissNameDictionary::from_tagged(self.empty_fixed_array().deref()),
            RELAXED_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        result.set_length(length);
        result
    }

    pub unsafe fn new_wasm_array(
        &self,
        element_type: ValueType,
        length: u32,
        initial_value: WasmValue,
        map: DirectHandle<Map>,
        allocation: AllocationType,
        write_barrier: WriteBarrierMode,
    ) -> DirectHandle<WasmArray> {
        let result = self.new_wasm_array_uninitialized(length, map, allocation);
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.base, allocation));
        if element_type.is_numeric() {
            if initial_value.zero_byte_representation() {
                rt::memset(
                    Ptr::new(result.element_address(0) as *mut rt::c_void),
                    0i32,
                    length.wrapping_mul(element_type.value_kind_size() as u32) as usize,
                );
            } else {
                let packed = initial_value.packed(element_type);
                for i in 0..length {
                    let address = result.element_address(i);
                    packed.copy_to(Ptr::new(address as *mut u8));
                }
            }
        } else {
            for i in 0..length {
                result.set_tagged_element(i, initial_value.to_ref(), write_barrier);
            }
        }
        direct_handle_tagged(result, self.isolate())
    }

    pub unsafe fn new_wasm_array_from_elements(
        &self,
        type_: Ptr<ArrayType>,
        elements: Vector<WasmValue>,
        map: DirectHandle<Map>,
        allocation: AllocationType,
    ) -> DirectHandle<WasmArray> {
        let length = elements.size() as u32;
        let result = self.new_wasm_array_uninitialized(length, map, allocation);
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.base, allocation));
        if type_.element_type().is_numeric() {
            for i in 0..length {
                let address = result.element_address(i);
                elements.index(i as usize).packed(type_.element_type()).copy_to(Ptr::new(address as *mut u8));
            }
        } else {
            for i in 0..length {
                result.set_tagged_element(
                    i,
                    elements.index(i as usize).to_ref(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        direct_handle_tagged(result, self.isolate())
    }

    pub unsafe fn new_wasm_array_from_memory(
        &self,
        length: u32,
        map: DirectHandle<Map>,
        allocation: AllocationType,
        element_type: CanonicalValueType,
        source: Vector<u8>,
    ) -> DirectHandle<WasmArray> {
        rt::dcheck!(element_type.base.is_numeric());
        let result = self.new_wasm_array_uninitialized(length, map, allocation);
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.base, allocation));
        let byte_length = length.wrapping_mul(element_type.value_kind_size() as u32) as usize;
        // DCHECK_LE(byte_length, source.size());
        mem_copy(Ptr::new(result.element_address(0) as *mut rt::c_void), source.data().cast(), byte_length);
        direct_handle_tagged(result, self.isolate())
    }

    /// Returns a handle to a WasmArray if successful, or a Smi containing a
    /// {MessageTemplate} if computing the array's elements leads to an error.
    pub unsafe fn new_wasm_array_from_element_segment(
        &self,
        trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
        segment_index: u32,
        start_offset: u32,
        length: u32,
        map: DirectHandle<Map>,
        allocation: AllocationType,
        element_type: CanonicalValueType,
    ) -> DirectHandle<Object, Handle<Object>> {
        rt::dcheck!(element_type.base.is_ref());
        // If the element segment has not been initialized yet, lazily initialize it
        // now.
        let opt_error = initialize_element_segment(
            self.isolate(),
            trusted_instance_data,
            segment_index,
            PrecreateExternal::OnlyInternalFunction,
        );
        if opt_error.has_value() {
            return DirectHandle::from_direct_handle_smi(direct_handle_tagged(
                Smi::from_enum_message_template(*opt_error.value_mut()),
                self.isolate(),
            ));
        }
        let elements = direct_handle_tagged::<FixedArray, _, Handle_2<FixedArray>>(
            cast::<FixedArray, Object, _, Tagged<FixedArray>>(
                trusted_instance_data.element_segments().get(segment_index),
            ),
            self.isolate(),
        );
        let result = self.new_wasm_array_uninitialized(length, map, allocation);
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.base, allocation));
        if length > 0 {
            let mut wb_mode = WriteBarrierMode::UPDATE_WRITE_BARRIER;
            if matches!(allocation, AllocationType::Young) {
                wb_mode = WriteBarrierMode::SKIP_WRITE_BARRIER;
            }
            self.isolate().heap_mut().copy_range_compressed_object_slot(
                result.base,
                result.element_slot(0),
                elements.raw_field_of_element_at(start_offset),
                length,
                wb_mode,
            );
        }
        DirectHandle::from_direct_handle_wasm_array(direct_handle_tagged(result, self.isolate()))
    }

    /// The resulting struct will be uninitialized, which means GC might fail for
    /// reference structs until initialization. Follow this up with a
    /// {DisallowGarbageCollection} scope until initialization.
    pub unsafe fn new_wasm_struct_uninitialized(
        &self,
        type_: Ptr<StructType>,
        map: DirectHandle<Map>,
        allocation: AllocationType,
    ) -> Handle_2<WasmStruct> {
        // DCHECK_IMPLIES(type->is_shared(), allocation == AllocationType::SharedOld);
        let alignment: AllocationAlignment = if *type_.is_shared().to_ref() {
            AllocationAlignment::DoubleAligned
        } else {
            AllocationAlignment::TaggedAligned
        };
        let raw = self.allocate_raw(WasmStruct::size(type_), allocation, alignment, AllocationHint::new());
        raw.set_map_after_allocation(self.isolate(), map.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let result = cast::<WasmStruct, HeapObject, _, Tagged<WasmStruct>>(raw);
        result.set_raw_properties_or_hash_relaxed_store_tag(
            TaggedUnionSwissNameDictionary::from_tagged(self.empty_fixed_array().deref()),
            RELAXED_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        handle(result, self.isolate())
    }

    pub unsafe fn new_wasm_custom_map_uninitialized(
        &self,
        descriptor: Ptr<StructType>,
        described_index: CanonicalTypeIndex,
        described_size: i32,
        described_instance_type: InstanceType,
        rtt_parent: DirectHandle<Map>,
        num_supertypes: i32,
        map: DirectHandle<Map>,
    ) -> Handle_2<WasmCustomMap> {
        let shared = descriptor.is_shared();
        let no_array_element = WASM_BOTTOM.to_canonical_value_type();
        // If we had a CanonicalHeapType, we could use that here.
        let heaptype = CanonicalValueType::ref_(described_index, shared, RefTypeKind::Struct);
        let type_info = self.new_wasm_type_info(heaptype, no_array_element, rtt_parent, num_supertypes, shared);
        // Allocate in old space because we expect descriptors to be long-lived.
        let allocation: AllocationType = if *shared.to_ref() { AllocationType::SharedOld } else { AllocationType::Old };
        let alignment: AllocationAlignment =
            if *shared.to_ref() { AllocationAlignment::DoubleAligned } else { AllocationAlignment::TaggedAligned };
        let descriptor_size = WasmCustomMap::size(descriptor);
        // DCHECK_EQ(descriptor_size, WasmStruct::decode_instance_size_from_map(*map));
        let raw = self.allocate_raw(descriptor_size, allocation, alignment, AllocationHint::new());
        raw.set_map_after_allocation(self.isolate(), map.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let result = cast::<WasmCustomMap, HeapObject, _, Tagged<WasmCustomMap>>(raw);
        let inobject_properties: i32 = 0;
        // If NO_ELEMENTS were supported, we could use that here.
        let elements_kind = ElementsKind::TERMINAL_FAST_ELEMENTS_KIND;
        let roots = ReadOnlyRoots::from_isolate(self.isolate());
        self.initialize_map(
            Tagged::from_tagged(result),
            described_instance_type,
            VARIABLE_SIZE_SENTINEL,
            elements_kind,
            inobject_properties,
            roots,
            false,
        );
        result.set_native_context_for_wrapper(
            self.isolate().raw_native_context(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        result.set_wasm_type_info(type_info.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result.set_is_extensible(false);
        result.set_immediate_supertype_map(rtt_parent.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result.set_js_wrapper(
            TaggedUnion::from_tagged(self.null_value().deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmStruct::encode_instance_size_in_map(described_size, Tagged::from_tagged(result));
        self.isolate().counters().maps_created().increment(1);
        handle(result, self.isolate())
    }

    /// TODO(jkummerow): Replace with ...Uninitialized variant.
    pub unsafe fn new_wasm_struct(
        &self,
        type_: Ptr<StructType>,
        args: Ptr<WasmValue>,
        map: DirectHandle<Map>,
    ) -> DirectHandle<WasmStruct> {
        let alignment: AllocationAlignment = if *type_.is_shared().to_ref() {
            AllocationAlignment::DoubleAligned
        } else {
            AllocationAlignment::TaggedAligned
        };
        let raw = self.allocate_raw(
            WasmStruct::size(type_),
            if *type_.is_shared().to_ref() { AllocationType::SharedOld } else { AllocationType::Young },
            alignment,
            AllocationHint::new(),
        );
        raw.set_map_after_allocation(self.isolate(), map.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let result = cast::<WasmStruct, HeapObject, _, Tagged<WasmStruct>>(raw);
        result.set_raw_properties_or_hash_relaxed_store_tag(
            TaggedUnionSwissNameDictionary::from_tagged(self.empty_fixed_array().deref()),
            RELAXED_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(result.base, type_.is_shared()));
        let mut i: u32 = 0;
        while i < type_.field_count() {
            let mut offset = type_.field_offset(i) as i32;
            if type_.field(i).is_numeric() {
                let address = result.raw_field_address(offset);
                args.offset(i as isize).packed(type_.field(i)).copy_to(Ptr::new(address as *mut u8));
            } else {
                offset = offset.wrapping_add(WasmStruct::HEADER_SIZE);
                <TaggedField<Object>>::store_i32(result.base, offset, args.offset(i as isize).to_ref().deref_object());
            }
            i += 1;
        }
        direct_handle_tagged(result, self.isolate())
    }

    pub unsafe fn new_shared_function_info_for_wasm_exported_function(
        &self,
        name: DirectHandle<String>,
        data: DirectHandle<WasmExportedFunctionData>,
        len: i32,
        adapt: AdaptArguments,
    ) -> DirectHandle<SharedFunctionInfo> {
        DirectHandle::from_handle(self.new_shared_function_info_string(
            MaybeDirectHandle::from_direct_handle(name),
            MaybeDirectHandle::<HeapObject>::from_direct_handle_wasm_exported_function_data(data),
            builtin::NoBuiltinId,
            len,
            adapt,
            FunctionKind::NormalFunction,
        ))
    }

    pub unsafe fn new_shared_function_info_for_wasm_resume(
        &self,
        data: DirectHandle<WasmResumeData>,
    ) -> DirectHandle<SharedFunctionInfo> {
        DirectHandle::from_handle(self.new_shared_function_info_string(
            MaybeDirectHandle::new(),
            MaybeDirectHandle::<HeapObject>::from_direct_handle_wasm_resume_data(data),
            builtin::NoBuiltinId,
            1,
            ADAPT,
            FunctionKind::NormalFunction,
        ))
    }

    pub unsafe fn new_shared_function_info_for_wasm_capi_function(
        &self,
        data: DirectHandle<WasmCapiFunctionData>,
    ) -> DirectHandle<SharedFunctionInfo> {
        DirectHandle::from_handle(self.new_shared_function_info_string(
            MaybeDirectHandle::new(),
            MaybeDirectHandle::<HeapObject>::from_direct_handle_wasm_capi_function_data(data),
            builtin::NoBuiltinId,
            0,
            DONT_ADAPT,
            FunctionKind::ConciseMethod,
        ))
    }

    pub unsafe fn new_cell_with_value(&self, mut value: TaggedSmi) -> Handle_2<Cell> {
        indirect_handle_with_isolate(
            FactoryBase::<Self>::make_3::<Cell, { AllocationType::Old as u8 }, Ptr<TaggedSmi>, TaggedSmi>(
                self,
                value.p(),
            ),
            self.isolate(),
        )
    }

    pub unsafe fn new_cell(&self) -> Handle_2<Cell> {
        indirect_handle_with_isolate(
            FactoryBase::<Self>::make_2::<Cell, { AllocationType::Old as u8 }, ()>(self),
            self.isolate(),
        )
    }

    pub unsafe fn new_no_closures_cell(&self) -> DirectHandle<FeedbackCell> {
        FactoryBase::<Self>::make_3::<
            FeedbackCell,
            { AllocationType::Old as u8 },
            TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>,
            TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>,
        >(self, Ptr::to(&mut self.read_only_roots().no_closures_cell_map()))
    }

    pub unsafe fn new_one_closure_cell(
        &self,
        mut value: DirectHandle<ClosureFeedbackCellArray>,
    ) -> DirectHandle<FeedbackCell> {
        FactoryBase::<Self>::make::<
            FeedbackCell,
            { AllocationType::Old as u8 },
            TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>,
            TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>,
            DirectHandle<ClosureFeedbackCellArray>,
            DirectHandle<ClosureFeedbackCellArray>,
            (),
        >(self, Ptr::to(&mut self.read_only_roots().one_closure_cell_map()), value.p())
    }

    pub unsafe fn new_many_closures_cell(&self, allocation: AllocationType) -> DirectHandle<FeedbackCell> {
        FactoryBase::<Self>::make_with_allocation_feedback_cell_factory(
            self,
            allocation,
            Ptr::to(&mut self.read_only_roots().many_closures_cell_map()),
        )
    }

    pub unsafe fn new_property_cell(
        &self,
        name: DirectHandle<Name>,
        details: PropertyDetails,
        value: DirectHandle<Object, Handle<Object>>,
        allocation: AllocationType,
    ) -> Handle_2<PropertyCell> {
        // DCHECK(is_unique_name(*name));
        const { assert!(size_of::<PropertyCell>() <= MAX_REGULAR_HEAP_OBJECT_SIZE as usize) };
        let cell = cast::<PropertyCell, HeapObject, _, Tagged<PropertyCell>>(self.allocate_raw_with_immortal_map(
            size_of::<PropertyCell>() as i32,
            allocation,
            self.global_property_cell_map().deref(),
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        ));
        cell.set_dependent_code(
            DependentCode::empty_dependent_code(Ptr::to(&mut ReadOnlyRoots::from_isolate(self.isolate()))),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let mode: WriteBarrierMode = if matches!(allocation, AllocationType::Young) {
            WriteBarrierMode::SKIP_WRITE_BARRIER
        } else {
            WriteBarrierMode::UPDATE_WRITE_BARRIER
        };
        cell.set_name(name.deref(), mode);
        cell.set_value(value.deref_object(), mode);
        cell.set_property_details_raw(details.as_smi(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        handle(cell, self.isolate())
    }

    pub unsafe fn new_protector(&self) -> DirectHandle<PropertyCell> {
        DirectHandle::from_handle(self.new_property_cell(
            DirectHandle::from_handle_internalized_string(self.empty_string()),
            PropertyDetails::empty(PropertyCellType::ConstantType),
            DirectHandle::from_direct_handle_smi(direct_handle_tagged(
                Smi::from_int(Protectors::PROTECTOR_VALID),
                self.isolate(),
            )),
            AllocationType::Old,
        ))
    }

    pub unsafe fn new_transition_array(&self, number_of_transitions: u32, slack: u32) -> DirectHandle<TransitionArray> {
        let capacity = TransitionArray::length_for(number_of_transitions.wrapping_add(slack) as i32) as u32;
        let array =
            <DirectHandle<TransitionArray>>::from_handle(cast::<
                TransitionArray,
                WeakFixedArray,
                _,
                Handle_2<TransitionArray>,
            >(self.new_weak_fixed_array_with_map::<Isolate>(
                Tagged::from_tagged_read_only(self.read_only_roots().transition_array_map()),
                capacity,
                AllocationType::Old,
            )));
        // Transition arrays are AllocationType::Old. When black allocation is on we
        // have to add the transition array to the list of
        // encountered_transition_arrays.
        let heap = self.isolate().heap_mut();
        if heap.incremental_marking().black_allocation() {
            heap.mark_compact_collector().add_transition_array(array.deref());
        }
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set(
            &array,
            TransitionArray::PROTOTYPE_TRANSITIONS_INDEX as u32,
            Smi::zero(),
        );
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set(
            &array,
            TransitionArray::SIDE_STEP_TRANSITIONS_INDEX as u32,
            Smi::zero(),
        );
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set(
            &array,
            TransitionArray::TRANSITION_LENGTH_INDEX as u32,
            Smi::from_uint(number_of_transitions),
        );
        array
    }

    /// Allocate a tenured AllocationSite. Its payload is null.
    pub unsafe fn new_allocation_site(&self) -> Handle_2<AllocationSite> {
        let site = Handle_2::with_object(
            cast::<AllocationSite, HeapObject, _, Tagged<AllocationSite>>(
                self.make(DirectHandle::from_handle(self.allocation_site_map()), AllocationType::Old),
            ),
            self.isolate(),
        );
        site.initialize();
        site
    }

    #[inline(always)]
    pub unsafe fn new_map_impl_2(
        &self,
        meta_map_provider: impl Fn() -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> + Copy,
        map_size: i32,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle_2<Map> {
        // DCHECK(!InstanceTypeChecker::MayHaveMapCheckFastCase(type));
        // DCHECK_IMPLIES(InstanceTypeChecker::is_js_object(type) && !Map::can_have_fast_transitionable_elements_kind(type),
        //     is_dictionary_elements_kind(elements_kind) || is_terminal_elements_kind(elements_kind));
        // DCHECK(allocation_type == AllocationType::Map || allocation_type == AllocationType::SharedMap);
        let result = self.allocator().allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
            map_size,
            allocation_type,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let roots = ReadOnlyRoots::from_isolate(self.isolate());
        result.set_map_after_allocation(
            self.isolate(),
            Tagged::from_tagged_read_only(meta_map_provider()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        check_implies!(is_js_receiver(type_), V8HeapCompressionScheme::compress_object(result.base.ptr()) > crate::static_roots::NonJsReceiverMapLimit, c"InstanceTypeChecker::IsJSReceiver(type) implies V8HeapCompressionScheme::CompressObject(result.ptr()) > InstanceTypeChecker::kNonJsReceiverMapLimit");
        self.isolate().counters().maps_created().increment(1);
        handle(
            self.initialize_map(
                cast::<Map, HeapObject, _, _>(result),
                type_,
                instance_size,
                elements_kind,
                inobject_properties,
                roots,
                false,
            ),
            self.isolate(),
        )
    }

    /// Initializes the fields of a newly created Map using roots from the
    /// passed-in Heap. Exposed for tests and heap setup; other code should just
    /// call new_map which takes care of it.
    pub unsafe fn initialize_map(
        &self,
        map: Tagged<Map>,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        roots: ReadOnlyRoots,
        during_bootstrap: bool,
    ) -> Tagged<Map> {
        map.set_bit_field(MapBits1::new(0));
        map.set_bit_field2(MapBits2::from_u8(BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)));
        let bit_field3 = (<BitField<i32, 0, 10>>::encode::<{ <BitField<i32, 0, 10>>::MAX }, { BIT_FIELD_SHIFT_0 }>(
            INVALID_ENUM_CACHE_SENTINEL,
        ) | <BitField<bool, 22, 1>>::encode::<{ BIT_FIELD_SHIFT_22 }>(true)
            | <BitField<i32, 29, 3>>::encode::<{ <BitField<i32, 29, 3>>::MAX }, { BIT_FIELD_SHIFT_29 }>(
                Map::NO_SLACK_TRACKING,
            )
            | <BitField<bool, 27, 1>>::encode::<{ BIT_FIELD_SHIFT_27 }>(true)) as i32;
        map.set_bit_field3(MapBits3::from_u32(bit_field3 as u32));
        map.set_instance_type(type_);
        if during_bootstrap {
            map.init_prototype_and_constructor_or_back_pointer_during_bootstrap(roots);
        } else {
            map.init_prototype_and_constructor_or_back_pointer(roots);
        }
        map.set_instance_size(instance_size);
        if is_js_object(type_) {
            // JSObjects that may be allocated in RO space must have RO maps. No other
            // JS objects have RO maps.
            rt::dcheck!(is_maybe_read_only_js_object(type_) == ReadOnlyHeap::contains_heap_object(map.base));
            map.set_in_object_properties_start_in_words_i32(
                (instance_size / TAGGED_SIZE).wrapping_sub(inobject_properties),
            );
            // DCHECK_EQ(map->get_in_object_properties(), inobject_properties);
            map.set_prototype_validity_cell(
                TaggedUnion::from_tagged_read_only(roots.invalid_prototype_validity_cell()),
                RELAXED_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            rt::dcheck!(inobject_properties == 0);
            map.set_inobject_properties_start_or_constructor_function_index(0);
            map.set_prototype_validity_cell(
                TaggedUnion::from_tagged_smi(Map::NO_VALIDITY_CELL_SENTINEL),
                RELAXED_STORE,
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        }
        map.set_dependent_code(DependentCode::empty_dependent_code(roots.p()), WriteBarrierMode::SKIP_WRITE_BARRIER);
        map.set_raw_transitions(TaggedUnion::from_tagged_smi(Smi::zero()), WriteBarrierMode::SKIP_WRITE_BARRIER);
        map.set_in_object_unused_property_fields(inobject_properties);
        map.set_instance_descriptors_i32(
            Tagged::from_tagged_read_only(roots.empty_descriptor_array()),
            0,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        // Must be called only after |instance_type| and |instance_size| are set.
        map.set_visitor_id(Map::get_visitor_id(map));
        // DCHECK(!map->is_in_retained_map_list());
        map.set_elements_kind(elements_kind);
        if V8_FLAGS.log_maps.to_value() {
            log!(self.isolate(), map_create(map));
        }
        map
    }

    /// Allocates and initializes a new Map.
    pub unsafe fn new_map(
        &self,
        meta_map_holder: DirectHandle<HeapObject>,
        map_size: i32,
        instance_type: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle_2<Map> {
        let meta_map_provider = move || -> Tagged<Map> {
            // Tie new map to the same native context as given |meta_map_holder| object.
            let meta_map = meta_map_holder.map();
            rt::dcheck!(is_meta_map(meta_map));
            meta_map
        };
        let map = self.new_map_impl(
            meta_map_provider,
            map_size,
            instance_type,
            instance_size,
            elements_kind,
            inobject_properties,
            allocation_type,
        );
        map
    }

    pub unsafe fn new_map_with_meta_map_i32(
        &self,
        meta_map: DirectHandle<Map>,
        map_size: i32,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle<Map> {
        // DCHECK_EQ(*meta_map, meta_map->map());
        let meta_map_provider = move || -> Tagged<Map> {
            // Use given meta map.
            meta_map.deref()
        };
        let map = <DirectHandle<Map>>::from_handle(self.new_map_impl(
            meta_map_provider,
            map_size,
            type_,
            instance_size,
            elements_kind,
            inobject_properties,
            allocation_type,
        ));
        map
    }

    pub unsafe fn new_extended_map_with_meta_map(
        &self,
        meta_map: DirectHandle<Map>,
        map_kind: ExtendedMapKind,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle<ExtendedMap> {
        // DCHECK_EQ(*meta_map, meta_map->map());
        let map_size = extended_map_size_for_kind(map_kind);
        rt::dcheck!(map_size >= ExtendedMap::MINIMUM_SIZE);
        let meta_map_provider = move || -> Tagged<Map> {
            // Use given meta map.
            meta_map.deref()
        };
        let map =
            <DirectHandle<ExtendedMap>>::from_handle(unchecked_cast::<_, Handle_2<ExtendedMap>>(self.new_map_impl(
                meta_map_provider,
                map_size,
                type_,
                instance_size,
                elements_kind,
                inobject_properties,
                allocation_type,
            )));
        map.set_is_extended_map(true);
        map.set_map_kind_and_size(map_kind, map_size);
        // Factory methods must initialize all tagged fields.
        let fields_count = map_size.wrapping_sub(ExtendedMap::START_OF_STRONG_EXTENDED_FIELDS_OFFSET) / TAGGED_SIZE;
        if fields_count > 0 {
            memset_tagged_slot_base(
                map.raw_field(ExtendedMap::START_OF_STRONG_EXTENDED_FIELDS_OFFSET).base,
                TaggedUnion::from_tagged_read_only(self.read_only_roots().undefined_value()),
                fields_count as usize,
            );
        }
        map
    }

    pub unsafe fn new_contextful_map(
        &self,
        creation_context_holder: DirectHandle<JSReceiver>,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle<Map> {
        // TODO(ishell): There should probably be a DCHECK(IsNCSpecific(type)) here.
        let meta_map_provider = move || -> Tagged<Map> {
            // Tie new map to the creation context of given |creation_context_holder|
            // object.
            let meta_map = creation_context_holder.map().map();
            rt::dcheck!(is_meta_map(meta_map));
            meta_map
        };
        let map = <DirectHandle<Map>>::from_handle(self.new_map_impl(
            meta_map_provider,
            Map::SIZE,
            type_,
            instance_size,
            elements_kind,
            inobject_properties,
            allocation_type,
        ));
        map
    }

    pub unsafe fn new_contextful_map_native_context(
        &self,
        native_context: DirectHandle<NativeContext>,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle<Map> {
        // DCHECK(InstanceTypeChecker::IsNativeContextSpecific(type) || #if V8_ENABLE_WEBASSEMBLY
        //     InstanceTypeChecker::is_wasm_struct(type) || InstanceTypeChecker::is_wasm_custom_map(type) || #endif
        //     InstanceTypeChecker::is_map(type));
        let meta_map_provider = move || -> Tagged<Map> {
            // Tie new map to given native context.
            native_context.meta_map()
        };
        let map = <DirectHandle<Map>>::from_handle(self.new_map_impl(
            meta_map_provider,
            Map::SIZE,
            type_,
            instance_size,
            elements_kind,
            inobject_properties,
            allocation_type,
        ));
        map
    }

    pub unsafe fn new_contextful_map_native_context_extended_map_kind(
        &self,
        native_context: DirectHandle<NativeContext>,
        map_kind: ExtendedMapKind,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle<ExtendedMap> {
        // DCHECK(InstanceTypeChecker::IsNativeContextSpecific(type) || #if V8_ENABLE_WEBASSEMBLY
        //     InstanceTypeChecker::is_wasm_struct(type) || #endif InstanceTypeChecker::is_map(type));
        let meta_map = <DirectHandle<Map>>::with_object(native_context.meta_map(), self.isolate());
        self.new_extended_map_with_meta_map(
            meta_map,
            map_kind,
            type_,
            instance_size,
            elements_kind,
            inobject_properties,
            allocation_type,
        )
    }

    pub unsafe fn new_contextful_map_for_current_context(
        &self,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle_2<Map> {
        // DCHECK(InstanceTypeChecker::IsNativeContextSpecific(type) || InstanceTypeChecker::is_map(type));
        let meta_map_provider = move || -> Tagged<Map> {
            // Tie new map to current native context.
            self.isolate().raw_native_context().meta_map()
        };
        let map = self.new_map_impl(
            meta_map_provider,
            Map::SIZE,
            type_,
            instance_size,
            elements_kind,
            inobject_properties,
            allocation_type,
        );
        map
    }

    pub unsafe fn new_contextless_map(
        &self,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle_2<Map> {
        // DCHECK(!InstanceTypeChecker::IsNativeContextSpecific(type) || type == NATIVE_CONTEXT_TYPE || type ==
        //     JS_GLOBAL_PROXY_TYPE || type == JS_SPECIAL_API_OBJECT_TYPE || InstanceTypeChecker::is_map(type));
        let meta_map_provider = move || -> TaggedReadOnly<ReadOnly<Map>, Tagged<Map>> {
            // The new map is not tied to any context.
            ReadOnlyRoots::from_isolate(self.isolate()).meta_map()
        };
        let map = self.new_map_impl_2(
            meta_map_provider,
            Map::SIZE,
            type_,
            instance_size,
            elements_kind,
            inobject_properties,
            allocation_type,
        );
        map
    }

    /// Returns a deep copy of the JavaScript object.
    /// Properties and elements are copied too.
    pub unsafe fn copy_js_object(&self, source: DirectHandle<JSObject>) -> Handle_2<JSObject> {
        self.copy_js_object_with_allocation_site(source, DirectHandle::new())
    }
}

/// We can only clone regexps, normal objects, api objects, errors or arrays.
/// Copying anything else will break invariants.
#[inline]
pub unsafe fn is_cloneable(instance_type: InstanceType) -> bool {
    if is_js_api_object(instance_type) {
        return true;
    }
    match instance_type {
        instance_types::JS_OBJECT_TYPE
        | instance_types::JS_ARRAY_TYPE
        | instance_types::JS_REG_EXP_TYPE
        | instance_types::JS_ERROR_TYPE
        | instance_types::JS_SPECIAL_API_OBJECT_TYPE
        | instance_types::WASM_GLOBAL_OBJECT_TYPE
        | instance_types::WASM_INSTANCE_OBJECT_TYPE
        | instance_types::WASM_MEMORY_OBJECT_TYPE
        | instance_types::WASM_MODULE_OBJECT_TYPE
        | instance_types::WASM_TABLE_OBJECT_TYPE => true,
        _ => false,
    }
}

impl Factory {
    /// Same as above, but also takes an AllocationSite to be recorded in the
    /// AllocationSiteCache.
    pub unsafe fn copy_js_object_with_allocation_site(
        &self,
        source: DirectHandle<JSObject>,
        site: DirectHandle<AllocationSite>,
    ) -> Handle_2<JSObject> {
        let raw_map = source.map();
        let instance_type = raw_map.instance_type();
        check!(is_cloneable(instance_type), c"IsCloneable(instance_type)");
        // DCHECK_IMPLIES(!site.is_null(), AllocationSite::can_track(instance_type));
        let object_size = raw_map.instance_size();
        let raw_clone = self.allocator().allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
            object_size,
            AllocationType::Young,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        rt::dcheck!(HeapLayout::in_young_generation_heap_object(raw_clone));
        Heap::copy_block(
            raw_clone.address(),
            HeapObject::address(&source),
            SafeHeapObjectSize::new(object_size as u32),
        );
        let clone = Handle_2::with_object(cast::<JSObject, HeapObject, _, Tagged<JSObject>>(raw_clone), self.isolate());
        let elements = source.elements();
        // Update elements if necessary.
        if *Ptr::to(&mut elements.ulength()).value_move() > 0 {
            let mut elem = <Tagged<FixedArrayBase>>::new();
            if elements.map().base.base.eq(self.fixed_cow_array_map().deref().base.base) {
                elem = elements;
            } else if source.has_double_elements() {
                elem.assign::<FixedDoubleArray, _>(
                    self.copy_fixed_double_array(handle(
                        cast::<FixedDoubleArray, FixedArrayBase, _, Tagged<FixedDoubleArray>>(elements),
                        self.isolate(),
                    ))
                    .deref(),
                );
            } else {
                elem.assign::<FixedArray, _>(
                    self.copy_fixed_array(handle(
                        cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(elements),
                        self.isolate(),
                    ))
                    .deref(),
                );
            }
            clone.set_elements(elem, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        // Update properties if necessary.
        if source.has_fast_properties() {
            let properties = source.property_array();
            if *Ptr::to(&mut properties.length()).value_move() > 0 {
                // TODO(gsathya): Do not copy hash code.
                let prop = <DirectHandle<PropertyArray>>::from_handle(self.copy_array_with_map_property_array(
                    direct_handle_tagged(properties, self.isolate()),
                    direct_handle_tagged(properties.map(), self.isolate()),
                    AllocationType::Young,
                ));
                clone.set_raw_properties_or_hash_relaxed_store_tag(
                    unchecked_cast_2(prop.deref()),
                    RELAXED_STORE,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        } else {
            let copied_properties = DirectHandle::<Object, Handle<Object>>::from_handle_fixed_array(
                self.copy_fixed_array(Handle_2::from_handle(handle::<_, Handle_2<NameDictionary>>(
                    source.property_dictionary(),
                    self.isolate(),
                ))),
            );
            clone.set_raw_properties_or_hash_relaxed_store_tag(
                casting::unchecked_cast(copied_properties.deref_object()),
                RELAXED_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        if !site.is_null() {
            // DCHECK(AllocationSite::should_track(clone->get_elements_kind()));
            self.isolate().allocation_site_cache().update(cast::<JSArray, JSObject, _, _>(clone.deref()), site.deref());
        }
        clone
    }
}

pub unsafe fn initialize_length<T: Copy>(array: Tagged<T>, length: u32) {
    array.arrow().cast::<FixedArrayBase>().set_length(length);
}

pub unsafe fn initialize_length_trusted_fixed_array(array: Tagged<TrustedFixedArray>, length: u32) {
    array.set_length(length);
}

pub unsafe fn initialize_length_property_array(array: Tagged<PropertyArray>, length: u32) {
    array.initialize_length(length);
}

#[inline]
pub unsafe fn init_embedder_fields(obj: Tagged<JSObject>, initial_value: TaggedObject) {
    let mut i: i32 = 0;
    while i < obj.get_embedder_field_count() {
        Ptr::to(&mut EmbedderDataSlot::with_object(obj, i)).initialize(initial_value);
        i += 1;
    }
}

impl Factory {
    pub unsafe fn copy_array_with_map_property_array(
        &self,
        src: DirectHandle<PropertyArray>,
        map: DirectHandle<Map>,
        allocation: AllocationType,
    ) -> Handle_2<PropertyArray> {
        let len = *Ptr::to(&mut src.length()).value_move();
        let new_object = self.allocate_raw_fixed_array(len, allocation);
        let no_gc = DisallowGarbageCollection::new();
        new_object.set_map_after_allocation(self.isolate(), map.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        let result = cast::<PropertyArray, HeapObject, _, Tagged<PropertyArray>>(new_object);
        initialize_length_property_array(result, len);
        // Copy the content.
        rt::object!(WriteBarrierModeScope, mut mode = result.get_write_barrier_mode(no_gc));
        PropertyArray::copy_elements(self.isolate(), result, 0, src.deref(), 0, len as i32, mode.deref());
        handle(result, self.isolate())
    }
}

pub trait CopyElements<Derived>: Sized {
    unsafe fn copy_elements(
        isolate: Ptr<Isolate>,
        dst: Tagged<Derived>,
        dst_index: u32,
        src: Tagged<Derived>,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    );
}

impl Factory {
    pub unsafe fn copy_array_and_grow_fixed_array(
        &self,
        src: DirectHandle<FixedArray>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle_2<FixedArray> {
        // DCHECK_LT(0, grow_by);
        let old_len = *Ptr::to(&mut src.length()).value_move();
        // DCHECK_LE(grow_by + old_len, static_cast<uint32_t>(MAX_INT));
        let new_len = old_len.wrapping_add(grow_by);
        // TODO(jgruber,v8:14345): Use T::Allocate instead.
        let new_object = self.allocate_raw_fixed_array(new_len, allocation);
        let no_gc = DisallowGarbageCollection::new();
        new_object.set_map_after_allocation(self.isolate(), src.map(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        let result = cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(new_object);
        initialize_length(result, new_len);
        // Copy the content.
        rt::object!(WriteBarrierModeScope, mut mode = result.get_write_barrier_mode(no_gc));
        <TaggedArrayBase<FixedArray, Object>>::copy_elements(
            self.isolate(),
            result,
            0,
            src.deref(),
            0,
            old_len,
            mode.deref(),
        );
        // TODO(jgruber,v8:14345): Enable the static assert once all T's support it:
        // static_assert(T::ELEMENT_SIZE == TAGGED_SIZE);
        memset_tagged_slot_base(
            result.raw_field_of_element_at(old_len).base,
            TaggedUnion::from_tagged_read_only(self.read_only_roots().undefined_value()),
            grow_by as usize,
        );
        handle(result, self.isolate())
    }

    pub unsafe fn copy_array_and_grow_property_array(
        &self,
        src: DirectHandle<PropertyArray>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle_2<PropertyArray> {
        // DCHECK_LT(0, grow_by);
        let old_len = *Ptr::to(&mut src.length()).value_move();
        // DCHECK_LE(grow_by + old_len, static_cast<uint32_t>(MAX_INT));
        let new_len = old_len.wrapping_add(grow_by);
        // TODO(jgruber,v8:14345): Use T::Allocate instead.
        let new_object = self.allocate_raw_fixed_array(new_len, allocation);
        let no_gc = DisallowGarbageCollection::new();
        new_object.set_map_after_allocation(self.isolate(), src.map(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        let result = cast::<PropertyArray, HeapObject, _, Tagged<PropertyArray>>(new_object);
        initialize_length_property_array(result, new_len);
        // Copy the content.
        rt::object!(WriteBarrierModeScope, mut mode = result.get_write_barrier_mode(no_gc));
        PropertyArray::copy_elements(self.isolate(), result, 0, src.deref(), 0, old_len as i32, mode.deref());
        // TODO(jgruber,v8:14345): Enable the static assert once all T's support it:
        // static_assert(T::ELEMENT_SIZE == TAGGED_SIZE);
        memset_tagged_slot_base(
            result.raw_field_of_element_at(old_len as i32).base,
            TaggedUnion::from_tagged_read_only(self.read_only_roots().undefined_value()),
            grow_by as usize,
        );
        handle(result, self.isolate())
    }

    pub unsafe fn copy_array_and_grow_trusted_fixed_array(
        &self,
        src: DirectHandle<TrustedFixedArray>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle_2<TrustedFixedArray> {
        // DCHECK_LT(0, grow_by);
        let old_len = *Ptr::to(&mut src.length()).value_move();
        // DCHECK_LE(grow_by + old_len, static_cast<uint32_t>(MAX_INT));
        let new_len = old_len.wrapping_add(grow_by);
        // TODO(jgruber,v8:14345): Use T::Allocate instead.
        let new_object = self.allocate_raw_fixed_array(new_len, allocation);
        let no_gc = DisallowGarbageCollection::new();
        new_object.set_map_after_allocation(self.isolate(), src.map(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        let result = trusted_cast::<TrustedFixedArray, HeapObject, _, Tagged<TrustedFixedArray>>(new_object);
        initialize_length_trusted_fixed_array(result, new_len);
        // Copy the content.
        rt::object!(WriteBarrierModeScope, mut mode = result.get_write_barrier_mode(no_gc));
        TaggedArrayBase::<TrustedFixedArray, Object, TrustedFixedArrayBase>::copy_elements(
            self.isolate(),
            result,
            0,
            src.deref(),
            0,
            old_len,
            mode.deref(),
        );
        // TODO(jgruber,v8:14345): Enable the static assert once all T's support it:
        // static_assert(T::ELEMENT_SIZE == TAGGED_SIZE);
        memset_tagged_slot_base(
            result.raw_field_of_element_at(old_len).base,
            TaggedUnion::from_tagged_read_only(self.read_only_roots().undefined_value()),
            grow_by as usize,
        );
        handle(result, self.isolate())
    }

    pub unsafe fn copy_array_and_grow_weak_fixed_array(
        &self,
        src: DirectHandle<WeakFixedArray>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle_2<WeakFixedArray> {
        // DCHECK_LT(0, grow_by);
        let old_len = *Ptr::to(&mut src.length()).value_move();
        // DCHECK_LE(grow_by + old_len, static_cast<uint32_t>(MAX_INT));
        let new_len = old_len.wrapping_add(grow_by);
        // TODO(jgruber,v8:14345): Use T::Allocate instead.
        let new_object = self.allocate_raw_fixed_array(new_len, allocation);
        let no_gc = DisallowGarbageCollection::new();
        new_object.set_map_after_allocation(self.isolate(), src.map(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        let result = cast::<WeakFixedArray, HeapObject, _, Tagged<WeakFixedArray>>(new_object);
        initialize_length(result, new_len);
        // Copy the content.
        rt::object!(WriteBarrierModeScope, mut mode = result.get_write_barrier_mode(no_gc));
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::copy_elements(
            self.isolate(),
            result,
            0,
            src.deref(),
            0,
            old_len,
            mode.deref(),
        );
        // TODO(jgruber,v8:14345): Enable the static assert once all T's support it:
        // static_assert(T::ELEMENT_SIZE == TAGGED_SIZE);
        memset_tagged_slot_base(
            CompressedObjectSlot::from_slot_base(result.raw_field_of_element_at(old_len).base).base,
            TaggedUnion::from_tagged_read_only(self.read_only_roots().undefined_value()),
            grow_by as usize,
        );
        handle(result, self.isolate())
    }

    pub unsafe fn copy_fixed_array_with_map(
        &self,
        array: DirectHandle<FixedArray>,
        map: DirectHandle<Map>,
        allocation: AllocationType,
    ) -> Handle_2<FixedArray> {
        self.copy_array_with_map::<_, Object>(array, map, allocation)
    }

    pub unsafe fn new_uninitialized_weak_array_list(
        &self,
        capacity: u32,
        allocation: AllocationType,
    ) -> Handle_2<WeakArrayList> {
        if capacity == 0 {
            return self.empty_weak_array_list();
        }
        let heap_object = self.allocate_raw_weak_array_list(capacity, allocation);
        heap_object.set_map_after_allocation(
            self.isolate(),
            self.weak_array_list_map().deref(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let result = cast::<WeakArrayList, HeapObject, _, Tagged<WeakArrayList>>(heap_object);
        result.set_length(0);
        result.set_capacity(capacity);
        handle(result, self.isolate())
    }

    pub unsafe fn new_weak_array_list(&self, capacity: u32, allocation: AllocationType) -> DirectHandle<WeakArrayList> {
        let result =
            <DirectHandle<WeakArrayList>>::from_handle(self.new_uninitialized_weak_array_list(capacity, allocation));
        memset_tagged_slot_base(
            result.raw_field_of_first_element_2().base,
            TaggedUnion::from_tagged_read_only(self.read_only_roots().undefined_value()),
            capacity as usize,
        );
        result
    }

    pub unsafe fn copy_fixed_array_and_grow(
        &self,
        array: DirectHandle<FixedArray>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle_2<FixedArray> {
        self.copy_array_and_grow_fixed_array(array, grow_by, allocation)
    }

    pub unsafe fn copy_trusted_fixed_array_and_grow(
        &self,
        array: DirectHandle<TrustedFixedArray>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle_2<TrustedFixedArray> {
        self.copy_array_and_grow_trusted_fixed_array(array, grow_by, allocation)
    }

    // DCHECK(!is_transition_array(*src));  // Compacted by GC, this code doesn't work
    pub unsafe fn copy_weak_fixed_array(&self, src: DirectHandle<WeakFixedArray>) -> DirectHandle<WeakFixedArray> {
        DirectHandle::from_handle(self.copy_array_with_map::<_, MaybeObject>(
            src,
            DirectHandle::from_handle(self.weak_fixed_array_map()),
            AllocationType::Old,
        ))
    }

    // DCHECK(!is_transition_array(*src));  // Compacted by GC, this code doesn't work
    pub unsafe fn copy_weak_fixed_array_and_grow(
        &self,
        src: DirectHandle<WeakFixedArray>,
        grow_by: u32,
    ) -> DirectHandle<WeakFixedArray> {
        DirectHandle::from_handle(self.copy_array_and_grow_weak_fixed_array(src, grow_by, AllocationType::Old))
    }

    pub unsafe fn copy_weak_array_list_and_grow(
        &self,
        src: DirectHandle<WeakArrayList>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle_2<WeakArrayList> {
        let old_capacity = *Ptr::to(&mut src.capacity()).value_move();
        let new_capacity = old_capacity.wrapping_add(grow_by);
        rt::dcheck!(new_capacity >= old_capacity);
        let result = self.new_uninitialized_weak_array_list(new_capacity, allocation);
        let no_gc = DisallowGarbageCollection::new();
        let raw = result.deref();
        let old_len = *Ptr::to(&mut src.length()).value_move();
        raw.set_length(old_len);
        // Copy the content.
        rt::object!(WriteBarrierModeScope, mut mode = raw.get_write_barrier_mode(no_gc));
        raw.copy_elements(self.isolate(), 0, src.deref(), 0, old_len, mode.deref());
        memset_tagged_slot_base(
            raw.raw_field_of_element_at(old_len).base,
            TaggedUnion::from_tagged_read_only(self.read_only_roots().undefined_value()),
            new_capacity.wrapping_sub(old_len) as usize,
        );
        result
    }

    pub unsafe fn compact_weak_array_list(
        &self,
        src: DirectHandle<WeakArrayList>,
        new_capacity: u32,
        allocation: AllocationType,
    ) -> DirectHandle<WeakArrayList> {
        let result = <DirectHandle<WeakArrayList>>::from_handle(
            self.new_uninitialized_weak_array_list(new_capacity, allocation),
        );
        // Copy the content.
        let no_gc = DisallowGarbageCollection::new();
        let raw_src = src.deref();
        let raw_result = result.deref();
        rt::object!(WriteBarrierModeScope, mut mode = raw_result.get_write_barrier_mode(no_gc));
        let mut copy_to: u32 = 0;
        let length = *Ptr::to(&mut raw_src.length()).value_move();
        for i in 0..length {
            let element = raw_src.get(i);
            if element.is_cleared_weak() {
                continue;
            }
            raw_result.set_maybe_object(copy_to, element, mode.deref());
            copy_to = copy_to.wrapping_add(1);
        }
        raw_result.set_length(copy_to);
        memset_tagged_slot_base(
            raw_result.raw_field_of_element_at(copy_to).base,
            TaggedUnion::from_tagged_read_only(self.read_only_roots().undefined_value()),
            new_capacity.wrapping_sub(copy_to) as usize,
        );
        result
    }

    pub unsafe fn copy_property_array_and_grow(
        &self,
        array: DirectHandle<PropertyArray>,
        grow_by: u32,
    ) -> DirectHandle<PropertyArray> {
        DirectHandle::from_handle(self.copy_array_and_grow_property_array(array, grow_by, AllocationType::Young))
    }

    pub unsafe fn copy_fixed_array_up_to(
        &self,
        array: DirectHandle<FixedArray>,
        new_len: u32,
        allocation: AllocationType,
    ) -> Handle_2<FixedArray> {
        // DCHECK_LE(new_len, array->ulength().value());
        if new_len == 0 {
            return self.empty_fixed_array();
        }
        let heap_object = self.allocate_raw_fixed_array(new_len, allocation);
        let no_gc = DisallowGarbageCollection::new();
        heap_object.set_map_after_allocation(
            self.isolate(),
            self.fixed_array_map().deref(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let result = cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(heap_object);
        result.set_length(new_len);
        // Copy the content.
        rt::object!(WriteBarrierModeScope, mut mode = result.get_write_barrier_mode(no_gc));
        result.copy_elements(self.isolate(), 0, array.deref(), 0, new_len, mode.deref());
        handle(result, self.isolate())
    }

    pub unsafe fn copy_fixed_array(&self, array: Handle_2<FixedArray>) -> Handle_2<FixedArray> {
        if *Ptr::to(&mut array.ulength()).value_move() == 0 {
            return array;
        }
        self.copy_array_with_map::<_, Object>(
            <DirectHandle<FixedArray>>::from_handle(array),
            direct_handle_tagged(array.map(), self.isolate()),
            AllocationType::Young,
        )
    }

    pub unsafe fn copy_fixed_double_array(&self, array: Handle_2<FixedDoubleArray>) -> Handle_2<FixedDoubleArray> {
        let len = *Ptr::to(&mut array.ulength()).value_move();
        if len == 0 {
            return array;
        }
        let result = cast::<FixedDoubleArray, FixedArrayBase, _, Handle_2<FixedDoubleArray>>(
            self.new_fixed_double_array(len, AllocationType::Young),
        );
        Heap::copy_block(
            result.address().wrapping_add(offset_of!(FixedDoubleArray, base.base.length)),
            array.address().wrapping_add(offset_of!(FixedDoubleArray, base.base.length)),
            SafeHeapObjectSize::new(
                (<PrimitiveArrayBase<FixedDoubleArray, f64>>::size_for(len as i32) as usize)
                    .wrapping_sub(offset_of!(FixedDoubleArray, base.base.length)) as u32,
            ),
        );
        result
    }

    /// Creates a new HeapNumber in read-only space if possible otherwise old
    /// space.
    pub unsafe fn new_heap_number_for_code_assembler(&self, value: f64) -> Handle_2<HeapNumber> {
        let num = self.isolate().roots_table().find_heap_number(value);
        if !num.base.is_null() {
            return num;
        }
        // Add known HeapNumber constants to the read only roots. This ensures
        // r/o snapshots to be deterministic.
        rt::dcheck!(!self.can_allocate_in_read_only_space());
        self.new_heap_number_old(value)
    }

    pub unsafe fn new_error_js_function_with_args(
        &self,
        constructor: DirectHandle<JSFunction>,
        template_index: MessageTemplate,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> Handle_2<JSObject> {
        rt::scoped!(HandleScope, scope = HandleScope::new(self.isolate()));
        scope.close_and_escape(ErrorUtils::make_generic_error(
            self.isolate(),
            constructor,
            template_index,
            args,
            FrameSkipMode::SKIP_NONE,
        ))
    }

    /// Interface for creating error objects.
    pub unsafe fn new_error_js_function_string(
        &self,
        constructor: DirectHandle<JSFunction>,
        message: DirectHandle<String>,
        mut options: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<JSObject> {
        // Construct a new error object. If an exception is thrown, use the exception
        // as the result.

        let no_caller = DirectHandle::<Object, Handle<Object>>::new();
        if options.is_null() {
            options = DirectHandle::<Object, Handle<Object>>::from_handle_undefined(self.undefined_value());
        }
        ErrorUtils::construct_with_mode(
            self.isolate(),
            constructor,
            DirectHandle::from_direct_handle_js_function(constructor),
            DirectHandle::from_direct_handle(message),
            options,
            FrameSkipMode::SKIP_NONE,
            no_caller,
            StackTraceCollection::Enabled,
        )
        .to_handle_checked()
    }

    /// https://tc39.es/proposal-shadowrealm/#sec-create-type-error-copy
    pub unsafe fn shadow_realm_new_type_error_copy_object(
        &self,
        original: DirectHandle<Object, Handle<Object>>,
        template_index: MessageTemplate,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> DirectHandle<JSObject> {
        ErrorUtils::shadow_realm_construct_type_error_copy(self.isolate(), original, template_index, args)
    }

    pub unsafe fn new_invalid_string_length_error(&self) -> DirectHandle<Object, Handle<Object>> {
        if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            fatal_no_security_impact(c"Aborting on invalid string length".p(), rt::va!());
        }
        // Invalidate the "string length" protector.
        if Protectors::is_string_length_overflow_lookup_chain_intact(self.isolate()) {
            Protectors::invalidate_string_length_overflow_lookup_chain(self.isolate());
        }
        DirectHandle::from_handle_js_object(self.new_range_error(MessageTemplate::InvalidStringLength))
    }

    pub unsafe fn new_suppressed_error_at_disposal(
        &self,
        isolate: Ptr<Isolate>,
        error: DirectHandle<Object, Handle<Object>>,
        suppressed_error: DirectHandle<Object, Handle<Object>>,
    ) -> DirectHandle<JSObject> {
        let err = <DirectHandle<JSObject>>::from_handle(
            self.new_suppressed_error(MessageTemplate::SuppressedErrorDuringDisposal),
        );
        JSObject::set_own_property_ignore_attributes(
            err,
            DirectHandle::from_handle_internalized_string(isolate.factory().error_string_2()),
            error,
            DONT_ENUM,
        )
        .assert();
        JSObject::set_own_property_ignore_attributes(
            err,
            DirectHandle::from_handle_internalized_string(isolate.factory().suppressed_string()),
            suppressed_error,
            DONT_ENUM,
        )
        .assert();
        err
    }

    pub unsafe fn new_error_with_args_object_2(
        &self,
        template_index: MessageTemplate,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> Handle_2<JSObject> {
        let raw_native_context = self.isolate().raw_native_context();
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_2::with_object(raw_native_context.error_function(), self.isolate());
        self.new_error_js_function_with_args(DirectHandle::from_handle(ctor_function), template_index, args)
    }

    pub unsafe fn new_eval_error_with_args_object_2(
        &self,
        template_index: MessageTemplate,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> Handle_2<JSObject> {
        let raw_native_context = self.isolate().raw_native_context();
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_2::with_object(raw_native_context.eval_error_function(), self.isolate());
        self.new_error_js_function_with_args(DirectHandle::from_handle(ctor_function), template_index, args)
    }

    pub unsafe fn new_range_error_with_args_object_2(
        &self,
        template_index: MessageTemplate,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> Handle_2<JSObject> {
        let raw_native_context = self.isolate().raw_native_context();
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_2::with_object(raw_native_context.range_error_function(), self.isolate());
        self.new_error_js_function_with_args(DirectHandle::from_handle(ctor_function), template_index, args)
    }

    pub unsafe fn new_reference_error_with_args_object_2(
        &self,
        template_index: MessageTemplate,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> Handle_2<JSObject> {
        let raw_native_context = self.isolate().raw_native_context();
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_2::with_object(raw_native_context.reference_error_function(), self.isolate());
        self.new_error_js_function_with_args(DirectHandle::from_handle(ctor_function), template_index, args)
    }

    pub unsafe fn new_syntax_error_with_args_object(
        &self,
        template_index: MessageTemplate,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> Handle_2<JSObject> {
        let raw_native_context = self.isolate().raw_native_context();
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_2::with_object(raw_native_context.syntax_error_function(), self.isolate());
        self.new_error_js_function_with_args(DirectHandle::from_handle(ctor_function), template_index, args)
    }

    pub unsafe fn new_suppressed_error_with_args(
        &self,
        template_index: MessageTemplate,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> Handle_2<JSObject> {
        let raw_native_context = self.isolate().raw_native_context();
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_2::with_object(raw_native_context.suppressed_error_function(), self.isolate());
        self.new_error_js_function_with_args(DirectHandle::from_handle(ctor_function), template_index, args)
    }

    pub unsafe fn new_type_error_with_args_object(
        &self,
        template_index: MessageTemplate,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> Handle_2<JSObject> {
        let raw_native_context = self.isolate().raw_native_context();
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_2::with_object(raw_native_context.type_error_function(), self.isolate());
        self.new_error_js_function_with_args(DirectHandle::from_handle(ctor_function), template_index, args)
    }

    pub unsafe fn new_wasm_compile_error(
        &self,
        template_index: MessageTemplate,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> Handle_2<JSObject> {
        let raw_native_context = self.isolate().raw_native_context();
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_2::with_object(raw_native_context.wasm_compile_error_function(), self.isolate());
        self.new_error_js_function_with_args(DirectHandle::from_handle(ctor_function), template_index, args)
    }

    pub unsafe fn new_wasm_link_error(
        &self,
        template_index: MessageTemplate,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> Handle_2<JSObject> {
        let raw_native_context = self.isolate().raw_native_context();
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_2::with_object(raw_native_context.wasm_link_error_function(), self.isolate());
        self.new_error_js_function_with_args(DirectHandle::from_handle(ctor_function), template_index, args)
    }

    pub unsafe fn new_wasm_suspend_error_with_args(
        &self,
        template_index: MessageTemplate,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> Handle_2<JSObject> {
        let raw_native_context = self.isolate().raw_native_context();
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_2::with_object(raw_native_context.wasm_suspend_error_function(), self.isolate());
        self.new_error_js_function_with_args(DirectHandle::from_handle(ctor_function), template_index, args)
    }

    pub unsafe fn new_wasm_runtime_error_with_args(
        &self,
        template_index: MessageTemplate,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> Handle_2<JSObject> {
        let raw_native_context = self.isolate().raw_native_context();
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_2::with_object(raw_native_context.wasm_runtime_error_function(), self.isolate());
        self.new_error_js_function_with_args(DirectHandle::from_handle(ctor_function), template_index, args)
    }

    pub unsafe fn new_function_prototype(&self, function: DirectHandle<JSFunction>) -> DirectHandle<JSObject> {
        // Make sure to use globals from the function's context, since the function
        // can be from a different context.
        let native_context = <DirectHandle<NativeContext>>::with_object(function.native_context(), self.isolate());
        let new_map: DirectHandle<Map> = if is_async_generator_function(function.shared().kind()) {
            direct_handle_tagged::<Map, _, Handle_2<Map>>(
                native_context.async_generator_object_prototype_map(),
                self.isolate(),
            )
        } else if is_resumable_function(function.shared().kind()) {
            // Generator and async function prototypes can share maps since they
            // don't have "constructor" properties.
            direct_handle_tagged::<Map, _, Handle_2<Map>>(
                native_context.generator_object_prototype_map(),
                self.isolate(),
            )
        } else {
            // Each function prototype gets a fresh map to avoid unwanted sharing of
            // maps between prototypes of different constructors.
            let object_function =
                <DirectHandle<JSFunction>>::with_object(native_context.object_function(), self.isolate());
            // DCHECK(object_function->has_initial_map());
            direct_handle_tagged::<Map, _, Handle_2<Map>>(object_function.initial_map(), self.isolate())
        };
        // DCHECK(!new_map->is_prototype_map());
        let prototype = <DirectHandle<JSObject>>::from_handle(self.new_js_object_from_map(
            new_map,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        if !is_resumable_function(function.shared().kind()) {
            JSObject::add_property(
                self.isolate(),
                prototype,
                DirectHandle::from_handle_internalized_string(self.constructor_string()),
                DirectHandle::from_direct_handle_js_function(function),
                DONT_ENUM,
            );
        }
        prototype
    }

    /// Create an External object for V8's external API.
    pub unsafe fn new_external(
        &self,
        value: Ptr<rt::c_void>,
        tag: ExternalPointerTag,
        allocation_type: AllocationType,
    ) -> Handle_2<JSObject> {
        let external = cast::<JSExternalObject, JSObject, _, Handle_2<JSExternalObject>>(self.new_js_object_from_map(
            DirectHandle::from_handle(self.external_map()),
            allocation_type,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        external.init_value(IsolateForSandbox::from_isolate(self.isolate()), tag, value);
        Handle_2::from_handle(external)
    }

    /// Create a CppHeapExternal object for V8's external API.
    pub unsafe fn new_cpp_heap_external(&self, allocation_type: AllocationType) -> Handle_2<CppHeapExternalObject> {
        let external = cast::<CppHeapExternalObject, HeapObject, _, Tagged<CppHeapExternalObject>>(
            self.make(DirectHandle::from_handle(self.cpp_heap_external_map()), allocation_type),
        );
        Ptr::to(&mut CppHeapObjectWrapper::new(external)).initialize_cpp_heap_wrapper();
        handle(external, self.isolate())
    }

    pub unsafe fn new_cpp_gc_managed_base(&self, allocation_type: AllocationType) -> Handle_2<CppGCManagedBase> {
        let managed = cast::<CppGCManagedBase, HeapObject, _, Tagged<CppGCManagedBase>>(
            self.make(DirectHandle::from_handle(self.cpp_gc_managed_base_map()), allocation_type),
        );
        managed.setup_lazily_initialized_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper));
        handle(managed, self.isolate())
    }

    /// Allocates a new code object and initializes it to point to the given
    /// off-heap entry point.
    ///
    /// Note it wouldn't be strictly necessary to create new Code objects, instead
    /// Code::instruction_start and instruction_stream could be reset. But creating
    /// a new Code object doesn't hurt much (it only makes mksnapshot slightly more
    /// expensive) and has real benefits:
    /// - it moves all special-casing to mksnapshot-time; at normal runtime, the
    ///   system only sees a) non-builtin Code objects (not in RO space, with
    ///   instruction_stream set) and b) builtin Code objects (maybe in RO space,
    ///   without instruction_stream set).
    /// - it's a convenient bottleneck to make the RO-space allocation decision.
    pub unsafe fn new_code_object_for_embedded_builtin(
        &self,
        code: DirectHandle<Code>,
        off_heap_entry: usize,
    ) -> DirectHandle<Code> {
        check_not_null!(self.isolate().embedded_blob_code(), c"(isolate()->embedded_blob_code()) != nullptr");
        let _cmp = cmp_ne_impl_i32(0, self.isolate().embedded_blob_code_size());
        rt::check!(_cmp, v8_fatal, c"0 != isolate()->embedded_blob_code_size()");
        check!(Builtins::IsIsolateIndependentBuiltin(code.deref()), c"Builtins::IsIsolateIndependentBuiltin(*code)");
        // DCHECK(code->has_instruction_stream());  // Just generated as on-heap code.
        // DCHECK(Builtins::is_builtin_id(code->builtin_id()));
        // DCHECK_EQ(code->inlined_bytecode_size(), 0);
        // DCHECK_EQ(code->osr_offset(), BytecodeOffset::None());
        // DCHECK_EQ(code->raw_deoptimization_data_or_interpreter_data(), Smi::zero());
        // .. because we don't explicitly initialize these flags:
        // DCHECK(!code->marked_for_deoptimization());
        // DCHECK(!code->can_have_weak_objects());
        // DCHECK(!code->embedded_objects_cleared());
        // This check would fail. We explicitly clear any existing position tables
        // below. Note this isn't strictly necessary - we could keep the position
        // tables if we'd properly allocate them into RO space when needed.
        // DCHECK_EQ(code->raw_position_table(), *empty_byte_array());

        // bytecode_offset_table=
        // source_position_table=
        let new_code_options = NewCodeOptions {
            kind: code.kind(),
            builtin: code.builtin_id(),
            is_context_specialized: code.is_context_specialized(),
            is_turbofanned: code.is_turbofanned(),
            parameter_count: code.parameter_count(),
            instruction_size: code.instruction_size(),
            metadata_size: code.metadata_size(),
            inlined_bytecode_size: code.inlined_bytecode_size(),
            osr_offset: code.osr_offset(),
            handler_table_offset: code.handler_table_offset(),
            constant_pool_offset: code.constant_pool_offset(),
            code_comments_offset: code.code_comments_offset(),
            jump_table_info_offset: code.jump_table_info_offset(),
            unwinding_info_offset: code.unwinding_info_offset(),
            bytecode_or_interpreter_data: MaybeHandle::new(),
            deoptimization_data: MaybeHandle::new(),
            bytecode_offset_table: MaybeHandle::new(),
            source_position_table: MaybeHandle::new(),
            instruction_stream: MaybeHandle::new(),
            instruction_start: off_heap_entry,
        };
        let new_code = self.new_code(new_code_options.p());
        DirectHandle::from_handle(new_code)
    }

    pub unsafe fn copy_bytecode_array(&self, source: DirectHandle<BytecodeArray>) -> DirectHandle<BytecodeArray> {
        // We don't validate bytecode when copying it, as we assume that the source
        // bytecode was verified before. This DCHECK makes this assumption explicit
        // (BytecodeArrays are unpublished until they are verified).
        check!(source.is_published(IsolateForSandbox::from_isolate(self.isolate())), c"source->IsPublished(isolate())");
        let wrapper = self.new_bytecode_wrapper::<Isolate>(AllocationType::Old);
        let size = BytecodeArray::size_for(source.length());
        let copy =
            trusted_cast::<BytecodeArray, HeapObject, _, Tagged<BytecodeArray>>(self.allocate_raw_with_immortal_map(
                size,
                AllocationType::Trusted,
                self.bytecode_array_map().deref(),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ));
        let raw_source = source.deref();
        copy.set_length(raw_source.length());
        copy.set_frame_size(raw_source.frame_size());
        copy.set_parameter_count(raw_source.parameter_count());
        copy.set_max_arguments(raw_source.max_arguments());
        copy.set_incoming_new_target_or_generator_register(raw_source.incoming_new_target_or_generator_register());
        copy.set_constant_pool(raw_source.constant_pool(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        copy.set_handler_table(raw_source.handler_table(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        copy.set_wrapper(wrapper.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        if raw_source.has_source_position_table_with_acquire_load_tag(ACQUIRE_LOAD) {
            copy.set_source_position_table(
                raw_source.source_position_table_with_acquire_load_tag(ACQUIRE_LOAD),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            // Initialize the slot before set_source_positions_coverage_flags reads it.
            copy.clear_source_position_table(RELEASE_STORE);
            copy.set_source_positions_coverage_flags(
                raw_source.coverage_enabled_for_source_positions(),
                raw_source.block_coverage_enabled_for_source_positions(),
            );
        }
        raw_source.copy_bytecodes_to(copy);
        copy.init_and_publish(self.isolate());
        wrapper.set_bytecode(copy, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        direct_handle_tagged(copy, self.isolate())
    }

    /// Allocates and initializes a new JavaScript object based on a
    /// constructor.
    /// JS objects are allocated in old space when allocated by the bootstrapper
    /// and runtime.
    pub unsafe fn new_js_object(
        &self,
        constructor: DirectHandle<JSFunction>,
        allocation: AllocationType,
        new_js_object_type: NewJSObjectType,
    ) -> Handle_2<JSObject> {
        JSFunction::ensure_has_initial_map(self.isolate(), constructor);
        let map = <DirectHandle<Map>>::with_object(constructor.initial_map(), self.isolate());
        // new_js_object_from_map does not support creating dictionary mode objects. Need
        // to use new_slow_js_object_from_map instead.
        // DCHECK(!map->is_dictionary_map());
        self.new_js_object_from_map(
            map,
            allocation,
            MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
            new_js_object_type,
        )
    }

    /// JSObject without a prototype, in dictionary mode.
    pub unsafe fn new_slow_js_object_with_null_proto(&self) -> Handle_2<JSObject> {
        let result = self.new_slow_js_object_from_map(DirectHandle::from_handle(
            self.isolate().slow_object_with_null_prototype_map(),
        ));
        result
    }

    /// JSObject without a prototype.
    pub unsafe fn new_js_object_with_null_proto(&self) -> Handle_2<JSObject> {
        let map = <DirectHandle<Map>>::with_object(self.isolate().object_function().initial_map(), self.isolate());
        let map_with_null_proto =
            <DirectHandle<Map>>::from_handle(Map::transition_root_map_to_prototype_for_new_object(
                self.isolate(),
                map,
                DirectHandle::from_handle_null(self.null_value()),
            ));
        self.new_js_object_from_map(
            map_with_null_proto,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )
    }

    /// Global objects are allocated in old space and initialized based on a
    /// constructor.
    pub unsafe fn new_js_global_object(&self, constructor: DirectHandle<JSFunction>) -> Handle_2<JSGlobalObject> {
        // DCHECK(constructor->has_initial_map());
        let map = <DirectHandle<Map>>::with_object(constructor.initial_map(), self.isolate());
        // DCHECK(map->is_dictionary_map());
        // Make sure no field properties are described in the initial map.
        // This guarantees us that normalizing the properties does not
        // require us to change property values to PropertyCells.
        // DCHECK_EQ(map->get_in_object_properties(), 0);
        // Make sure we don't have a ton of pre-allocated slots in the
        // global objects. They will be unused once we normalize the object.
        // DCHECK_EQ(map->unused_property_fields(), 0);
        // Initial size of the backing store to avoid resize of the storage during
        // bootstrapping. The size differs between the JS global object ad the
        // builtins object.
        let initial_size: i32 = 64;
        // Allocate a dictionary object for backing storage.
        let at_least_space_for = map.number_of_own_descriptors().wrapping_mul(2).wrapping_add(initial_size);
        let dictionary =
            BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::make::<
                _,
                0,
                { BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::OBJECT_HASH_INDEX },
            >(
                self.isolate(), at_least_space_for, AllocationType::Young, MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY
            );
        // The global object might be created from an object template with accessors.
        // Fill these accessors into the dictionary.
        let descs = <DirectHandle<DescriptorArray>>::with_object(map.instance_descriptors(), self.isolate());
        let range = map.iterate_own_descriptors();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            {
                let i = begin.deref();
                let details = descs.get_details(i);
                // Only accessors are expected.
                rt::dcheck!(matches!(details.kind(), PropertyKind::Accessor));
                let d = PropertyDetails::with_kind(
                    PropertyKind::Accessor,
                    details.attributes(),
                    PropertyCellType::Mutable,
                    0,
                );
                let name = <DirectHandle<Name>>::with_object(descs.get_key(i), self.isolate());
                let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
                    descs.get_strong_value(i),
                    self.isolate(),
                );
                let cell = <DirectHandle<PropertyCell>>::from_handle(self.new_property_cell(
                    name,
                    d,
                    value,
                    AllocationType::Old,
                ));
                // |dictionary| already contains enough space for all properties.
                use_!(Use::new(Ptr::to(
                    &mut BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::add_handle::<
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
                        self.isolate(),
                        dictionary,
                        name,
                        DirectHandle::<Object, Handle<Object>>::from_direct_handle_property_cell(cell),
                        d,
                        Ptr::null()
                    )
                )));
            }
            begin.inc();
        }
        // Allocate the global object and initialize it with the backing store.
        let global = Handle_2::with_object(
            cast::<JSGlobalObject, HeapObject, _, Tagged<JSGlobalObject>>(self.make(map, AllocationType::Old)),
            self.isolate(),
        );
        self.initialize_js_object_from_map(
            map.deref(),
            Tagged::from_tagged(global.deref()),
            optional_3::from_value_3::<_, GlobalDictionary>(dictionary.deref()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        // Create a new map for the global object.
        let new_map = <DirectHandle<Map>>::from_handle(Map::copy_drop_descriptors(self.isolate(), map));
        let raw_map = new_map.deref();
        raw_map.set_may_have_interesting_properties(true);
        raw_map.set_is_dictionary_map(true);
        log!(self.isolate(), map_details(raw_map));
        // Set up the global object as a normalized object.
        global.set_global_dictionary(dictionary.deref(), RELEASE_STORE, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        global.set_map_isolate::<Isolate>(self.isolate(), raw_map, RELEASE_STORE);
        // Make sure result is a global object with properties in dictionary.
        // DCHECK(is_js_global_object(*global) && !global->has_fast_properties());
        global
    }

    /// Initializes a JSObject based on its map.
    pub unsafe fn initialize_js_object_from_map(
        &self,
        map: Tagged<Map>,
        obj: Tagged<JSObject>,
        maybe_properties: optional_3<TaggedUnionSwissNameDictionary>,
        new_js_object_type: NewJSObjectType,
    ) {
        if !maybe_properties.base.has_value() {
            obj.set_raw_properties_or_hash(
                TaggedUnionSwissNameDictionary::from_tagged(self.empty_fixed_array().deref()),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        } else {
            obj.set_raw_properties_or_hash_relaxed_store_tag(
                unchecked_cast_union_2(*maybe_properties.value_mut()),
                RELAXED_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        obj.initialize_elements();
        // TODO(1240798): Initialize the object's body using valid initial values
        // according to the object's initial map.  For example, if the map's
        // instance type is JS_ARRAY_TYPE, the length field should be initialized
        // to a number (e.g. Smi::zero()) and the elements initialized to a
        // fixed array (e.g. Heap::empty_fixed_array()).  Currently, the object
        // verification code has to cope with (temporarily) invalid objects.  See
        // for example, JSArray::JSArrayVerify).
        rt::dcheck!(
            is_js_api_wrapper_object_map(map)
                == matches!(new_js_object_type, NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper)
        );
        self.initialize_js_object_body(
            obj,
            map,
            if matches!(new_js_object_type, NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper) {
                JSAPIObjectWithEmbedderSlots::HEADER_SIZE
            } else {
                JSObject::HEADER_SIZE
            },
            new_js_object_type,
        );
        if matches!(new_js_object_type, NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper) {
            Ptr::to(&mut CppHeapObjectWrapper::from_js_object(obj)).initialize_cpp_heap_wrapper();
        }
    }

    /// Initializes JSObject body starting at given offset.
    pub unsafe fn initialize_js_object_body(
        &self,
        obj: Tagged<JSObject>,
        map: Tagged<Map>,
        start_offset: i32,
        new_js_object_type: NewJSObjectType,
    ) {
        if start_offset == map.instance_size() {
            return;
        }
        // DCHECK_LT(start_offset, map->instance_size());
        // We cannot always fill with one_pointer_filler_map because objects
        // created from API functions expect their embedder fields to be initialized
        // with undefined_value.
        // Pre-allocated fields need to be initialized with undefined_value as well
        // so that object accesses before the constructor completes (e.g. in the
        // debugger) will not cause a crash.

        // In case of Array subclassing the |map| could already be transitioned
        // to different elements kind from the initial map on which we track slack.
        let in_progress = map.is_inobject_slack_tracking_in_progress();
        obj.initialize_body(map, start_offset, in_progress, new_js_object_type);
        if in_progress {
            map.find_root_map().inobject_slack_tracking_step(self.isolate());
        }
    }

    /// Allocates and initializes a new JavaScript object based on a map.
    /// Passing an allocation site means that the object will be tracked in the
    /// allocation site cache.
    /// JS objects are allocated in old space when allocated by the bootstrapper
    /// and runtime.
    pub unsafe fn new_js_object_from_map(
        &self,
        map: DirectHandle<Map>,
        allocation: AllocationType,
        maybe_allocation_site: MaybeDirectHandle<AllocationSite>,
        new_js_object_type: NewJSObjectType,
    ) -> Handle_2<JSObject> {
        // JSFunctions should be allocated using AllocateFunction to be
        // properly initialized.
        // DCHECK(!InstanceTypeChecker::is_js_function(*map));
        // Both types of global objects should be allocated using
        // AllocateGlobalObject to be properly initialized.
        // DCHECK_NE(map->instance_type(), JS_GLOBAL_OBJECT_TYPE);
        let js_obj = cast::<JSObject, HeapObject, _, Tagged<JSObject>>(self.make(map, allocation));
        let mut allocation_site = <DirectHandle<AllocationSite>>::new();
        if matches!(allocation, AllocationType::Young) && maybe_allocation_site.to(allocation_site.p()) {
            // DCHECK(V8_ALLOCATION_SITE_TRACKING_BOOL);
            // DCHECK(AllocationSite::can_track(map->instance_type()));
            // DCHECK(AllocationSite::should_track(map->elements_kind()));
            self.isolate()
                .allocation_site_cache()
                .update(cast::<JSArray, JSObject, _, _>(js_obj), allocation_site.deref());
        }
        self.initialize_js_object_from_map(map.deref(), js_obj, optional_3::new(), new_js_object_type);
        // DCHECK(js_obj->has_fast_elements() || (isolate()->bootstrapper()->is_active() || *map == isolate()
        //     ->raw_native_context() ->js_array_template_literal_object_map()) ||
        //     js_obj->has_typed_array_or_rab_gsab_typed_array_elements() || js_obj->has_fast_string_wrapper_elements() ||
        //     js_obj->HasFastArgumentsElements() || js_obj->has_dictionary_elements());
        handle(js_obj, self.isolate())
    }

    /// Like new_js_object_from_map, but includes allocating a properties dictionary.);
    pub unsafe fn new_slow_js_object_from_map_with_capacity(
        &self,
        map: DirectHandle<Map>,
        capacity: i32,
        allocation: AllocationType,
        allocation_site: MaybeDirectHandle<AllocationSite>,
        new_js_object_type: NewJSObjectType,
    ) -> Handle_2<JSObject> {
        // DCHECK(map->is_dictionary_map());
        let object_properties = <DirectHandle<HeapObject>>::from_handle_name_dictionary(NameDictionary::make::<_, 0>(
            self.isolate(),
            capacity,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        ));
        let js_object = self.new_js_object_from_map(map, allocation, allocation_site, new_js_object_type);
        js_object.set_raw_properties_or_hash_relaxed_store_tag(
            unchecked_cast_heap_object(object_properties.deref_heap_object()),
            RELAXED_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        js_object
    }

    pub unsafe fn new_slow_js_object_from_map(&self, map: DirectHandle<Map>) -> Handle_2<JSObject> {
        self.new_slow_js_object_from_map_with_capacity(
            map,
            NameDictionary::INITIAL_CAPACITY,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )
    }

    /// Allocates and initializes a new JavaScript object with the given
    /// {prototype} and {properties}. The newly created object will be
    /// in dictionary properties mode. The {elements} can either be the
    /// empty fixed array, in which case the resulting object will have
    /// fast elements, or a NumberDictionary, in which case the resulting
    /// object will have dictionary elements.
    pub unsafe fn new_slow_js_object_with_properties_and_elements(
        &self,
        prototype: DirectHandle<JSPrototype, Handle<JSPrototype>>,
        properties: DirectHandle<HeapObject>,
        elements: DirectHandle<FixedArrayBase>,
    ) -> DirectHandle<JSObject> {
        rt::dcheck!(is_property_dictionary_heap_object(properties.deref_heap_object()));
        let mut object_map = <DirectHandle<Map>>::from_handle(self.isolate().slow_object_with_object_prototype_map());
        if object_map.prototype().base.base.ne(prototype.deref_2().base.base) {
            object_map = <DirectHandle<Map>>::from_handle(Map::transition_root_map_to_prototype_for_new_object(
                self.isolate(),
                object_map,
                prototype,
            ));
        }
        // DCHECK(object_map->is_dictionary_map());
        let object = <DirectHandle<JSObject>>::from_handle(self.new_js_object_from_map(
            object_map,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        object.set_raw_properties_or_hash(
            unchecked_cast_heap_object(properties.deref_heap_object()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if elements.deref().base.base.ne(self.read_only_roots().empty_fixed_array().base.base.base) {
            // DCHECK(is_number_dictionary(*elements));
            object_map =
                JSObject::get_elements_transition_map(self.isolate(), object, ElementsKind::DICTIONARY_ELEMENTS);
            JSObject::migrate_to_map(self.isolate(), object, object_map, 0);
            object.set_elements(elements.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        object
    }

    /// Create a JSArray with a specified length and elements initialized
    /// according to the specified mode.
    pub unsafe fn new_js_array_elements_kind(
        &self,
        elements_kind: ElementsKind,
        length: u32,
        capacity: u32,
        mode: ArrayStorageAllocationMode,
        allocation: AllocationType,
    ) -> Handle_2<JSArray> {
        rt::dcheck!(capacity >= length);
        if capacity == 0 {
            return self.new_js_array_with_elements_u32(
                DirectHandle::from_handle_fixed_array(self.empty_fixed_array()),
                elements_kind,
                length,
                allocation,
            );
        }
        rt::scoped!(HandleScope, inner_scope = HandleScope::new(self.isolate()));
        let elms = self.new_js_array_storage(elements_kind, capacity, mode);
        inner_scope.close_and_escape(self.new_js_array_with_unverified_elements(
            elms,
            elements_kind,
            length,
            allocation,
        ))
    }

    /// Create a JSArray with the given elements.
    pub unsafe fn new_js_array_with_elements_u32(
        &self,
        elements: DirectHandle<FixedArrayBase>,
        elements_kind: ElementsKind,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_2<JSArray> {
        let array = self.new_js_array_with_unverified_elements(elements, elements_kind, length, allocation);
        array
    }

    /// Creates a new JSArray with the given backing storage. Performs no
    /// verification of the backing storage because it may not yet be filled.
    pub unsafe fn new_js_array_with_unverified_elements(
        &self,
        elements: DirectHandle<FixedArrayBase>,
        elements_kind: ElementsKind,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_2<JSArray> {
        // DCHECK_LE(length, elements->ulength().value());
        let native_context = self.isolate().raw_native_context();
        let mut map = native_context.get_initial_js_array_map(elements_kind);
        if map.base.is_null() {
            let array_function = native_context.array_function();
            map = array_function.initial_map();
        }
        self.new_js_array_with_unverified_elements_map(
            direct_handle_tagged(map, self.isolate()),
            elements,
            length,
            allocation,
        )
    }

    pub unsafe fn new_js_array_with_unverified_elements_map(
        &self,
        map: DirectHandle<Map>,
        elements: DirectHandle<FixedArrayBase>,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_2<JSArray> {
        let array = cast::<JSArray, JSObject, _, Handle_2<JSArray>>(self.new_js_object_from_map(
            map,
            allocation,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let raw = array.deref();
        raw.set_elements(elements.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        raw.set_length(Smi::from_uint(length));
        array
    }

    pub unsafe fn new_js_array_for_template_literal_array(
        &self,
        cooked_strings: DirectHandle<FixedArray>,
        raw_strings: DirectHandle<FixedArray>,
        function_literal_id: i32,
        slot_id: i32,
    ) -> DirectHandle<JSArray> {
        let raw_strings_len = *Ptr::to(&mut raw_strings.ulength()).value_move();
        let raw_object = <DirectHandle<JSArray>>::from_handle(self.new_js_array_with_elements_u32(
            DirectHandle::from_direct_handle_fixed_array(raw_strings),
            ElementsKind::PACKED_ELEMENTS,
            raw_strings_len,
            AllocationType::Old,
        ));
        JSReceiver::set_integrity_level(
            self.isolate(),
            DirectHandle::from_direct_handle_js_array(raw_object),
            FROZEN,
            ShouldThrow::ThrowOnError,
        )
        .to_checked();
        let native_context = <DirectHandle<NativeContext>>::from_handle(self.isolate().native_context());
        let cooked_strings_len = *Ptr::to(&mut cooked_strings.ulength()).value_move();
        let template_object = cast::<TemplateLiteralObject, JSArray, _, Handle_2<TemplateLiteralObject>>(
            self.new_js_array_with_unverified_elements_map(
                direct_handle_tagged(native_context.js_array_template_literal_object_map(), self.isolate()),
                DirectHandle::from_direct_handle_fixed_array(cooked_strings),
                cooked_strings_len,
                AllocationType::Old,
            ),
        );
        let raw_template_object = template_object.deref();
        // DCHECK_EQ(raw_template_object->map(), native_context->js_array_template_literal_object_map());
        raw_template_object.set_raw(raw_object.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        raw_template_object.set_function_literal_id(function_literal_id);
        raw_template_object.set_slot_id(slot_id);
        <DirectHandle<JSArray>>::from_handle_template_literal_object(template_object)
    }

    pub unsafe fn new_js_array_storage_js_array(
        &self,
        array: DirectHandle<JSArray>,
        length: u32,
        capacity: u32,
        mode: ArrayStorageAllocationMode,
    ) {
        rt::dcheck!(capacity >= length);
        if capacity == 0 {
            let raw = array.deref();
            raw.set_length(Smi::zero());
            raw.set_elements(
                Tagged::from_tagged(self.empty_fixed_array().deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return;
        }
        let _inner_scope = rt::scoped(HandleScope::new(self.isolate()));
        let elms = self.new_js_array_storage(array.get_elements_kind(), capacity, mode);
        let raw = array.deref();
        raw.set_elements(elms.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        raw.set_length(Smi::from_uint(length));
    }

    /// Creates the backing storage for a JSArray. This handle must be discarded
    /// before returning the JSArray reference to code outside Factory, which might
    /// decide to left-trim the backing store. To avoid unnecessary HandleScopes,
    /// this method requires capacity greater than zero.
    pub unsafe fn new_js_array_storage(
        &self,
        elements_kind: ElementsKind,
        capacity: u32,
        mode: ArrayStorageAllocationMode,
    ) -> DirectHandle<FixedArrayBase> {
        rt::dcheck!(capacity > 0);
        let elms: DirectHandle<FixedArrayBase> = if is_double_elements_kind(elements_kind) {
            if matches!(mode, ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS) {
                <DirectHandle<FixedArrayBase>>::from_handle(
                    self.new_fixed_double_array(capacity, AllocationType::Young),
                )
            } else {
                self.new_fixed_double_array_with_holes(capacity)
            }
        } else if matches!(mode, ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS) {
            <DirectHandle<FixedArrayBase>>::from_handle_fixed_array(self.new_fixed_array(
                capacity,
                AllocationType::Young,
                AllocationHint::new(),
            ))
        } else {
            <DirectHandle<FixedArrayBase>>::from_handle_fixed_array(
                self.new_fixed_array_with_holes(capacity, AllocationType::Young),
            )
        };
        elms
    }

    pub unsafe fn new_js_weak_map(&self) -> Handle_2<JSWeakMap> {
        let native_context = self.isolate().raw_native_context();
        let map = <DirectHandle<Map>>::with_object(native_context.js_weak_map_fun().initial_map(), self.isolate());
        let weakmap = Handle_2::with_object(
            cast::<JSWeakMap, JSObject, _, Tagged<JSWeakMap>>(
                self.new_js_object_from_map(
                    map,
                    AllocationType::Young,
                    MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                    NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                )
                .deref(),
            ),
            self.isolate(),
        );
        {
            // Do not leak handles for the hash table, it would make entries strong.
            let _scope = rt::scoped(HandleScope::new(self.isolate()));
            JSWeakCollection::initialize(
                <DirectHandle<JSWeakCollection>>::from_handle_js_weak_map(weakmap),
                self.isolate(),
            );
        }
        weakmap
    }

    pub unsafe fn new_js_module_namespace(&self) -> DirectHandle<JSModuleNamespace> {
        let map = <DirectHandle<Map>>::from_handle(self.isolate().js_module_namespace_map());
        let module_namespace = <DirectHandle<JSModuleNamespace>>::from_handle(cast::<
            JSModuleNamespace,
            JSObject,
            _,
            Handle_2<JSModuleNamespace>,
        >(self.new_js_object_from_map(
            map,
            AllocationType::Young,
            MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        )));
        let index = FieldIndex::for_descriptor(
            map.deref(),
            InternalIndex::new(JSModuleNamespace::TO_STRING_TAG_INDEX as usize),
        );
        module_namespace.fast_property_at_put(
            index,
            TaggedObject::from_tagged_impl(self.read_only_roots().module_string().base.base.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        module_namespace
    }

    pub unsafe fn new_js_deferred_module_namespace(&self) -> DirectHandle<JSDeferredModuleNamespace> {
        let map = <DirectHandle<Map>>::from_handle(self.isolate().js_deferred_module_namespace_map());
        let deferred_namespace =
            <DirectHandle<JSDeferredModuleNamespace>>::from_handle(cast::<
                JSDeferredModuleNamespace,
                JSObject,
                _,
                Handle_2<JSDeferredModuleNamespace>,
            >(self.new_js_object_from_map(
                map,
                AllocationType::Young,
                MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
                NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
            )));
        let index = FieldIndex::for_descriptor(
            map.deref(),
            InternalIndex::new(JSModuleNamespace::TO_STRING_TAG_INDEX as usize),
        );
        deferred_namespace.fast_property_at_put(
            index,
            TaggedObject::from_tagged_impl(self.read_only_roots().deferred_module_string().base.base.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        deferred_namespace
    }

    pub unsafe fn new_js_wrapped_function(
        &self,
        creation_context: DirectHandle<NativeContext>,
        target: DirectHandle<Object, Handle<Object>>,
    ) -> DirectHandle<JSWrappedFunction> {
        rt::dcheck!(is_callable(target.deref_object()));
        let map = <DirectHandle<Map>>::with_object(
            cast::<Map, Object, _, Tagged<Map>>(
                creation_context.get_no_cell(ContextField::WRAPPED_FUNCTION_MAP_INDEX as i32),
            ),
            self.isolate(),
        );
        // 2. Let wrapped be ! MakeBasicObject(internalSlotsList).
        // 3. Set wrapped.[[Prototype]] to
        // callerRealm.[[Intrinsics]].[[%Function->prototype%]].
        // 4. Set wrapped.[[Call]] as described in 2.1.
        let wrapped = <DirectHandle<JSWrappedFunction>>::from_handle(cast::<
            JSWrappedFunction,
            JSObject,
            _,
            Handle_2<JSWrappedFunction>,
        >(
            self.isolate().factory().new_js_object_from_map(
                map,
                AllocationType::Young,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ),
        ));
        // 5. Set wrapped.[[WrappedTargetFunction]] to Target.
        wrapped.set_wrapped_target_function(
            cast::<JSCallable, Object, _, _>(target.deref_object()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 6. Set wrapped.[[Realm]] to callerRealm.
        wrapped.set_context(creation_context.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // TODO(v8:11989): https://github.com/tc39/proposal-shadowrealm/pull/348

        wrapped
    }

    pub unsafe fn new_js_generator_object(
        &self,
        function: DirectHandle<JSFunction>,
    ) -> DirectHandle<JSGeneratorObject> {
        // DCHECK(is_resumable_function(function->shared()->kind()));
        JSFunction::ensure_has_initial_map(self.isolate(), function);
        let map = <DirectHandle<Map>>::with_object(function.initial_map(), self.isolate());
        // DCHECK(map->instance_type() == JS_GENERATOR_OBJECT_TYPE || map->instance_type() ==
        //     JS_ASYNC_GENERATOR_OBJECT_TYPE);
        DirectHandle::from_handle(cast::<JSGeneratorObject, JSObject, _, Handle_2<JSGeneratorObject>>(
            self.new_js_object_from_map(
                map,
                AllocationType::Young,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ),
        ))
    }

    pub unsafe fn new_js_disposable_stack_base(&self) -> DirectHandle<JSDisposableStackBase> {
        let native_context = <DirectHandle<NativeContext>>::from_handle(self.isolate().native_context());
        let map = <DirectHandle<Map>>::with_object(native_context.js_disposable_stack_map(), self.isolate());
        let disposable_stack =
            <DirectHandle<JSDisposableStackBase>>::from_handle(cast::<
                JSDisposableStackBase,
                JSObject,
                _,
                Handle_2<JSDisposableStackBase>,
            >(self.new_js_object_from_map(
                map,
                AllocationType::Young,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            )));
        disposable_stack.set_status(JSDisposableStackBaseStatus::new(0));
        disposable_stack
    }

    pub unsafe fn new_js_sync_disposable_stack(&self, map: DirectHandle<Map>) -> DirectHandle<JSSyncDisposableStack> {
        let disposable_stack =
            <DirectHandle<JSSyncDisposableStack>>::from_handle(cast::<
                JSSyncDisposableStack,
                JSObject,
                _,
                Handle_2<JSSyncDisposableStack>,
            >(self.new_js_object_from_map(
                map,
                AllocationType::Young,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            )));
        disposable_stack.set_status(JSDisposableStackBaseStatus::new(0));
        disposable_stack
    }

    pub unsafe fn new_js_async_disposable_stack(&self, map: DirectHandle<Map>) -> DirectHandle<JSAsyncDisposableStack> {
        let disposable_stack =
            <DirectHandle<JSAsyncDisposableStack>>::from_handle(cast::<
                JSAsyncDisposableStack,
                JSObject,
                _,
                Handle_2<JSAsyncDisposableStack>,
            >(self.new_js_object_from_map(
                map,
                AllocationType::Young,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            )));
        disposable_stack.set_status(JSDisposableStackBaseStatus::new(0));
        disposable_stack
    }

    pub unsafe fn new_source_text_module(
        &self,
        sfi: DirectHandle<SharedFunctionInfo>,
    ) -> DirectHandle<SourceTextModule> {
        let module_info = <DirectHandle<SourceTextModuleInfo>>::with_object(
            sfi.scope_info().module_descriptor_info(),
            self.isolate(),
        );
        let exports =
            <DirectHandle<ObjectHashTable>>::from_handle(HashTable::<ObjectHashTable, ObjectHashTableShape>::make(
                self.isolate(),
                module_info.regular_export_count(),
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            ));
        let regular_exports = <DirectHandle<FixedArray>>::from_handle(self.new_fixed_array(
            module_info.regular_export_count(),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let regular_imports_len = *Ptr::to(&mut module_info.regular_imports().ulength()).value_move();
        let regular_imports = <DirectHandle<FixedArray>>::from_handle(self.new_fixed_array(
            regular_imports_len,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let requested_modules_length = *Ptr::to(&mut module_info.module_requests().ulength()).value_move();
        let requested_modules = <DirectHandle<FixedArray>>::from_handle(if requested_modules_length > 0 {
            self.new_fixed_array(requested_modules_length, AllocationType::Young, AllocationHint::new())
        } else {
            self.empty_fixed_array()
        });
        let roots = ReadOnlyRoots::from_isolate(self.isolate());
        let module = cast::<SourceTextModule, HeapObject, _, Tagged<SourceTextModule>>(
            self.make(DirectHandle::from_handle(self.source_text_module_map()), AllocationType::Old),
        );
        module.set_code(TaggedUnion::from_tagged(sfi.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        module.set_status(ModuleStatus::Unlinked as i32);
        module.set_module_namespace(
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        module.set_deferred_module_namespace(
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        module.set_exports(exports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        module.set_regular_exports(regular_exports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        module.set_regular_imports(regular_imports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        module.set_hash(self.isolate().generate_identity_hash(Smi::MAX_VALUE as u32));
        module.set_requested_modules(requested_modules.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        module.set_exception(
            TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        module.set_top_level_capability(
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        module.set_import_meta(
            TaggedUnion::from_tagged_read_only(roots.the_hole_value()),
            RELEASE_STORE,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        module.set_dfs_index(-1);
        module.set_dfs_ancestor_index(-1);
        module.set_flags(SourceTextModuleFlags::new(0));
        module.set_has_toplevel_await(is_module_with_top_level_await(sfi.kind()));
        module.set_async_evaluation_ordinal(SourceTextModule::NOT_ASYNC_EVALUATED);
        module.set_cycle_root(
            TaggedUnion::from_tagged_read_only(roots.the_hole_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        module.set_async_parent_modules(
            Tagged::from_tagged_read_only(roots.empty_array_list()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        module.set_pending_async_dependencies(0);
        direct_handle_tagged(module, self.isolate())
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn new_synthetic_module(
        &self,
        module_name: DirectHandle<String>,
        export_names: DirectHandle<FixedArray>,
        evaluation_steps: Option<unsafe fn(usize, usize) -> MaybeLocal<v8_promise::Promise>>,
        host_defined_options: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<SyntheticModule> {
        let roots = ReadOnlyRoots::from_isolate(self.isolate());
        let exports_len = *Ptr::to(&mut export_names.ulength()).value_move();
        let exports =
            <DirectHandle<ObjectHashTable>>::from_handle(HashTable::<ObjectHashTable, ObjectHashTableShape>::make(
                self.isolate(),
                exports_len,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            ));
        let evaluation_steps_foreign = <DirectHandle<Foreign>>::from_handle(
            self.new_foreign::<{ SYNTHETIC_MODULE_TAG }>(rt::fn_address(evaluation_steps), AllocationType::Young),
        );
        let module = cast::<SyntheticModule, HeapObject, _, Tagged<SyntheticModule>>(
            self.make(DirectHandle::from_handle(self.synthetic_module_map()), AllocationType::Old),
        );
        module.set_hash(self.isolate().generate_identity_hash(Smi::MAX_VALUE as u32));
        module.set_module_namespace(
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        module.set_deferred_module_namespace(
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        module.set_status(ModuleStatus::Unlinked as i32);
        module.set_exception(
            TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        module.set_top_level_capability(
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        module.set_name(module_name.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        module.set_export_names(export_names.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        module.set_exports(exports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        module.set_evaluation_steps(evaluation_steps_foreign.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        module.set_host_defined_options(host_defined_options.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        handle(module, self.isolate())
    }

    pub unsafe fn new_js_array_buffer(
        &self,
        mut backing_store: shared_ptr<BackingStore>,
        allocation: AllocationType,
    ) -> Handle_2<JSArrayBuffer> {
        let _backing_store = rt::guard(backing_store.p());
        let map = <DirectHandle<Map>>::with_object(
            self.isolate().native_context().array_buffer_fun().initial_map(),
            self.isolate(),
        );
        let mut resizable_by_js = ResizableFlag::new(false);
        if *backing_store.is_resizable_by_js().to_ref() {
            resizable_by_js = ResizableFlag::new(true);
        }
        let result = cast::<JSArrayBuffer, JSObject, _, Handle_2<JSArrayBuffer>>(self.new_js_object_from_map(
            map,
            allocation,
            MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        ));
        result.setup(
            SharedFlag::new(false),
            resizable_by_js,
            shared_ptr::new_move(backing_store.p()),
            self.isolate(),
            TaggedUnion::from_tagged_smi(JSArrayBuffer::NO_VIEW),
        );
        result
    }

    pub unsafe fn new_js_array_buffer_and_backing_store(
        &self,
        byte_length: usize,
        initialized: InitializedFlag,
        allocation: AllocationType,
    ) -> MaybeHandle<JSArrayBuffer> {
        self.new_js_array_buffer_and_backing_store_usize(
            byte_length,
            byte_length,
            initialized,
            ResizableFlag::new(false),
            allocation,
        )
    }

    pub unsafe fn new_js_array_buffer_and_backing_store_usize(
        &self,
        byte_length: usize,
        max_byte_length: usize,
        initialized: InitializedFlag,
        resizable: ResizableFlag,
        allocation: AllocationType,
    ) -> MaybeHandle<JSArrayBuffer> {
        rt::dcheck!(byte_length <= max_byte_length);
        rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = unique_ptr::<BackingStore, default_delete<BackingStore>>::from_ptrrtcvoid(Ptr::null()));
        if *resizable.to_ref() {
            let mut page_size: usize = 0;
            let mut initial_pages: usize = 0;
            let mut max_pages: usize = 0;
            if JSArrayBuffer::get_resizable_backing_store_page_configuration(
                self.isolate(),
                byte_length,
                max_byte_length,
                ShouldThrow::DontThrow,
                page_size.p(),
                initial_pages.p(),
                max_pages.p(),
            )
            .is_nothing()
            {
                return MaybeHandle::new();
            }
            backing_store.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(BackingStore::try_allocate_and_partially_commit_memory(
                    self.isolate(),
                    byte_length,
                    max_byte_length,
                    page_size,
                    initial_pages,
                    max_pages,
                    WasmMemoryFlag::NotWasm,
                    SharedFlag::new(false),
                    HasGuardRegions::new(false),
                ))
                .0,
            ));
            if !backing_store.to_bool() {
                return MaybeHandle::new();
            }
        } else if byte_length > 0 {
            backing_store.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(BackingStore::allocate(
                    self.isolate(),
                    byte_length,
                    SharedFlag::new(false),
                    initialized,
                ))
                .0,
            ));
            if !backing_store.to_bool() {
                return MaybeHandle::new();
            }
        }
        let map = <DirectHandle<Map>>::with_object(
            self.isolate().native_context().array_buffer_fun().initial_map(),
            self.isolate(),
        );
        let array_buffer = cast::<JSArrayBuffer, JSObject, _, Handle_2<JSArrayBuffer>>(self.new_js_object_from_map(
            map,
            allocation,
            MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        ));
        array_buffer.setup(
            SharedFlag::new(false),
            resizable,
            shared_ptr::from_unique_ptr(backing_store.p()),
            self.isolate(),
            TaggedUnion::from_tagged_smi(JSArrayBuffer::NO_VIEW),
        );
        MaybeHandle::from_handle(array_buffer)
    }

    pub unsafe fn new_js_shared_array_buffer(
        &self,
        mut backing_store: shared_ptr<BackingStore>,
    ) -> Handle_2<JSArrayBuffer> {
        let _backing_store = rt::guard(backing_store.p());
        let map = <DirectHandle<Map>>::with_object(
            self.isolate().native_context().shared_array_buffer_fun().initial_map(),
            self.isolate(),
        );
        let result = cast::<JSArrayBuffer, JSObject, _, Handle_2<JSArrayBuffer>>(self.new_js_object_from_map(
            map,
            AllocationType::Young,
            MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        ));
        let resizable: ResizableFlag = if *backing_store.is_resizable_by_js().to_ref() {
            ResizableFlag::new(true)
        } else {
            ResizableFlag::new(false)
        };
        result.setup(
            SharedFlag::new(true),
            resizable,
            shared_ptr::new_move(backing_store.p()),
            self.isolate(),
            TaggedUnion::from_tagged_smi(JSArrayBuffer::NO_VIEW),
        );
        result
    }

    pub unsafe fn new_js_iterator_result(
        &self,
        value: DirectHandle<Object, Handle<Object>>,
        done: bool,
    ) -> DirectHandle<JSIteratorResult> {
        let map =
            <DirectHandle<Map>>::with_object(self.isolate().native_context().iterator_result_map(), self.isolate());
        let js_iter_result = <DirectHandle<JSIteratorResult>>::from_handle(cast::<
            JSIteratorResult,
            JSObject,
            _,
            Handle_2<JSIteratorResult>,
        >(self.new_js_object_from_map(
            map,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )));
        let raw = js_iter_result.deref();
        raw.set_value(value.deref_object(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        raw.set_done(
            TaggedObject::from_tagged_impl(self.to_boolean(done).deref().base.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        js_iter_result
    }

    pub unsafe fn new_js_async_from_sync_iterator(
        &self,
        sync_iterator: DirectHandle<JSReceiver>,
        next: DirectHandle<Object, Handle<Object>>,
    ) -> DirectHandle<JSAsyncFromSyncIterator> {
        let map = <DirectHandle<Map>>::with_object(
            self.isolate().native_context().async_from_sync_iterator_map(),
            self.isolate(),
        );
        let iterator = <DirectHandle<JSAsyncFromSyncIterator>>::from_handle(cast::<
            JSAsyncFromSyncIterator,
            JSObject,
            _,
            Handle_2<JSAsyncFromSyncIterator>,
        >(self.new_js_object_from_map(
            map,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )));
        let raw = iterator.deref();
        raw.set_sync_iterator(sync_iterator.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        raw.set_next(next.deref_object(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        iterator
    }

    pub unsafe fn new_js_map(&self) -> DirectHandle<JSMap> {
        let map = <DirectHandle<Map>>::with_object(self.isolate().native_context().js_map_map(), self.isolate());
        let js_map = <DirectHandle<JSMap>>::from_handle(cast::<JSMap, JSObject, _, Handle_2<JSMap>>(
            self.new_js_object_from_map(
                map,
                AllocationType::Young,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ),
        ));
        JSMap::initialize(js_map, self.isolate());
        js_map
    }

    pub unsafe fn new_js_set(&self) -> DirectHandle<JSSet> {
        let map = <DirectHandle<Map>>::with_object(self.isolate().native_context().js_set_map(), self.isolate());
        let js_set = <DirectHandle<JSSet>>::from_handle(cast::<JSSet, JSObject, _, Handle_2<JSSet>>(
            self.new_js_object_from_map(
                map,
                AllocationType::Young,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ),
        ));
        JSSet::initialize(js_set, self.isolate());
        js_set
    }

    pub unsafe fn type_and_size_for_elements_kind(
        kind: ElementsKind,
        array_type: Ptr<ExternalArrayType>,
        element_size: Ptr<usize>,
    ) {
        match kind {
            ElementsKind::UINT8_ELEMENTS => {
                *array_type.m() = EXTERNAL_UINT8_ARRAY;
                *element_size.m() = size_of::<u8>();
            }
            ElementsKind::INT8_ELEMENTS => {
                *array_type.m() = EXTERNAL_INT8_ARRAY;
                *element_size.m() = size_of::<i8>();
            }
            ElementsKind::UINT16_ELEMENTS => {
                *array_type.m() = EXTERNAL_UINT16_ARRAY;
                *element_size.m() = size_of::<u16>();
            }
            ElementsKind::INT16_ELEMENTS => {
                *array_type.m() = EXTERNAL_INT16_ARRAY;
                *element_size.m() = size_of::<i16>();
            }
            ElementsKind::UINT32_ELEMENTS => {
                *array_type.m() = EXTERNAL_UINT32_ARRAY;
                *element_size.m() = size_of::<u32>();
            }
            ElementsKind::INT32_ELEMENTS => {
                *array_type.m() = EXTERNAL_INT32_ARRAY;
                *element_size.m() = size_of::<i32>();
            }
            ElementsKind::BIGUINT64_ELEMENTS => {
                *array_type.m() = EXTERNAL_BIG_UINT64_ARRAY;
                *element_size.m() = size_of::<usize>();
            }
            ElementsKind::BIGINT64_ELEMENTS => {
                *array_type.m() = EXTERNAL_BIGINT64_ARRAY;
                *element_size.m() = size_of::<isize>();
            }
            ElementsKind::UINT8_CLAMPED_ELEMENTS => {
                *array_type.m() = EXTERNAL_UINT8_CLAMPED_ARRAY;
                *element_size.m() = size_of::<u8>();
            }
            ElementsKind::FLOAT32_ELEMENTS => {
                *array_type.m() = EXTERNAL_FLOAT32_ARRAY;
                *element_size.m() = size_of::<f32>();
            }
            ElementsKind::FLOAT64_ELEMENTS => {
                *array_type.m() = EXTERNAL_FLOAT64_ARRAY;
                *element_size.m() = size_of::<f64>();
            }
            ElementsKind::FLOAT16_ELEMENTS => {
                *array_type.m() = EXTERNAL_FLOAT16_ARRAY;
                *element_size.m() = size_of::<u16>();
            }
            ElementsKind::RAB_GSAB_UINT8_ELEMENTS => {
                *array_type.m() = EXTERNAL_UINT8_ARRAY;
                *element_size.m() = size_of::<u8>();
            }
            ElementsKind::RAB_GSAB_INT8_ELEMENTS => {
                *array_type.m() = EXTERNAL_INT8_ARRAY;
                *element_size.m() = size_of::<i8>();
            }
            ElementsKind::RAB_GSAB_UINT16_ELEMENTS => {
                *array_type.m() = EXTERNAL_UINT16_ARRAY;
                *element_size.m() = size_of::<u16>();
            }
            ElementsKind::RAB_GSAB_INT16_ELEMENTS => {
                *array_type.m() = EXTERNAL_INT16_ARRAY;
                *element_size.m() = size_of::<i16>();
            }
            ElementsKind::RAB_GSAB_UINT32_ELEMENTS => {
                *array_type.m() = EXTERNAL_UINT32_ARRAY;
                *element_size.m() = size_of::<u32>();
            }
            ElementsKind::RAB_GSAB_INT32_ELEMENTS => {
                *array_type.m() = EXTERNAL_INT32_ARRAY;
                *element_size.m() = size_of::<i32>();
            }
            ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS => {
                *array_type.m() = EXTERNAL_BIG_UINT64_ARRAY;
                *element_size.m() = size_of::<usize>();
            }
            ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS => {
                *array_type.m() = EXTERNAL_BIGINT64_ARRAY;
                *element_size.m() = size_of::<isize>();
            }
            ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS => {
                *array_type.m() = EXTERNAL_UINT8_CLAMPED_ARRAY;
                *element_size.m() = size_of::<u8>();
            }
            ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS => {
                *array_type.m() = EXTERNAL_FLOAT32_ARRAY;
                *element_size.m() = size_of::<f32>();
            }
            ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS => {
                *array_type.m() = EXTERNAL_FLOAT64_ARRAY;
                *element_size.m() = size_of::<f64>();
            }
            ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS => {
                *array_type.m() = EXTERNAL_FLOAT16_ARRAY;
                *element_size.m() = size_of::<u16>();
            }
            _ => {
                unreachable!();
            }
        }
    }

    pub unsafe fn new_js_array_buffer_view(
        &self,
        map: DirectHandle<Map>,
        elements: DirectHandle<FixedArrayBase>,
        buffer: DirectHandle<JSArrayBuffer>,
        byte_offset: usize,
        byte_length: usize,
    ) -> Handle_2<JSArrayBufferView> {
        if !is_rab_gsab_typed_array_elements_kind(map.elements_kind()) {
            check_le!(byte_length, buffer.get_byte_length(), c"byte_length <= buffer->GetByteLength()");
            check_le!(byte_offset, buffer.get_byte_length(), c"byte_offset <= buffer->GetByteLength()");
            check_le!(
                byte_offset.wrapping_add(byte_length),
                buffer.get_byte_length(),
                c"byte_offset + byte_length <= buffer->GetByteLength()"
            );
        }
        let array_buffer_view =
            cast::<JSArrayBufferView, JSObject, _, Handle_2<JSArrayBufferView>>(self.new_js_object_from_map(
                map,
                AllocationType::Young,
                MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
                NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
            ));
        let raw = array_buffer_view.deref();
        raw.set_elements(elements.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        raw.set_buffer(buffer.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        raw.set_byte_offset(byte_offset);
        raw.set_byte_length(byte_length);
        raw.set_bit_field(JSArrayBufferViewBits::new(0));
        buffer.attach_view(array_buffer_view.deref());
        // TODO(v8) remove once embedder data slots are always zero-initialized.
        init_embedder_fields(Tagged::from_tagged(raw), TaggedObject::from_tagged_impl(Smi::zero().base));
        rt::dcheck!(JSObject::get_embedder_field_count(&raw) == ArrayBufferView::EMBEDDER_FIELD_COUNT);
        array_buffer_view
    }

    /// Creates a new JSTypedArray with the specified buffer.
    pub unsafe fn new_js_typed_array(
        &self,
        type_: ExternalArrayType,
        buffer: DirectHandle<JSArrayBuffer>,
        byte_offset: usize,
        mut length: usize,
        is_length_tracking: bool,
    ) -> Handle_2<JSTypedArray> {
        let mut element_size: usize = 0;
        let mut elements_kind = ElementsKind::PACKED_SMI_ELEMENTS;
        JSTypedArray::for_fixed_typed_array(type_, element_size.p(), elements_kind.p());
        let is_backed_by_rab = *buffer.is_resizable_by_js().to_ref() && !*buffer.is_shared().to_ref();
        let map: DirectHandle<Map> = if is_backed_by_rab || is_length_tracking {
            direct_handle_tagged::<Map, _, Handle_2<Map>>(
                self.isolate().raw_native_context().typed_array_elements_kind_to_rab_gsab_ctor_map(elements_kind),
                self.isolate(),
            )
        } else {
            direct_handle_tagged::<Map, _, Handle_2<Map>>(
                self.isolate().raw_native_context().typed_array_elements_kind_to_ctor_map(elements_kind),
                self.isolate(),
            )
        };
        if is_length_tracking {
            // Security: enforce the invariant that length-tracking TypedArrays have
            // their length and byte_length set to 0.
            length = 0;
        }
        check_le!(
            length,
            rt::div(JSTypedArray::MAX_BYTE_LENGTH, element_size),
            c"length <= JSTypedArray::kMaxByteLength / element_size"
        );
        check_eq_2!(0, rt::rem(byte_offset, element_size), c"0 == byte_offset % element_size");
        let byte_length = length.wrapping_mul(element_size);
        let typed_array =
            cast::<JSTypedArray, JSArrayBufferView, _, Handle_2<JSTypedArray>>(self.new_js_array_buffer_view(
                map,
                DirectHandle::from_handle_byte_array(self.empty_byte_array()),
                buffer,
                byte_offset,
                byte_length,
            ));
        let raw = typed_array.deref();
        raw.set_off_heap_data_ptr(self.isolate(), buffer.backing_store(), byte_offset);
        raw.set_is_length_tracking(is_length_tracking);
        raw.set_is_backed_by_rab(is_backed_by_rab);
        typed_array
    }

    pub unsafe fn new_js_data_view_or_rab_gsab_data_view(
        &self,
        buffer: DirectHandle<JSArrayBuffer>,
        byte_offset: usize,
        mut byte_length: usize,
        is_length_tracking: bool,
    ) -> Handle_2<JSDataViewOrRabGsabDataView> {
        if is_length_tracking {
            // Security: enforce the invariant that length-tracking DataViews have their
            // byte_length set to 0.
            byte_length = 0;
        }
        let is_backed_by_rab = !*buffer.is_shared().to_ref() && *buffer.is_resizable_by_js().to_ref();
        let map: DirectHandle<Map> = if is_backed_by_rab || is_length_tracking {
            direct_handle_tagged::<Map, _, Handle_2<Map>>(
                self.isolate().native_context().js_rab_gsab_data_view_map(),
                self.isolate(),
            )
        } else {
            direct_handle_tagged::<Map, _, Handle_2<Map>>(
                self.isolate().native_context().data_view_fun().initial_map(),
                self.isolate(),
            )
        };
        let obj = cast::<JSDataViewOrRabGsabDataView, JSArrayBufferView, _, Handle_2<JSDataViewOrRabGsabDataView>>(
            self.new_js_array_buffer_view(
                map,
                DirectHandle::from_handle_fixed_array(self.empty_fixed_array()),
                buffer,
                byte_offset,
                byte_length,
            ),
        );
        obj.set_data_pointer(self.isolate(), buffer.backing_store().cast::<u8>().add(byte_offset).cast());
        obj.set_is_length_tracking(is_length_tracking);
        obj.set_is_backed_by_rab(is_backed_by_rab);
        obj
    }

    pub unsafe fn new_js_uint8_array_set_from_result(
        &self,
        read: DirectHandle<Number, Handle<Number>>,
        written: DirectHandle<Number, Handle<Number>>,
    ) -> DirectHandle<JSUint8ArraySetFromResult> {
        let map = <DirectHandle<Map>>::with_object(
            self.isolate().native_context().set_unit8_array_result_map(),
            self.isolate(),
        );
        let js_uint8_array_set_from_result =
            <DirectHandle<JSUint8ArraySetFromResult>>::from_handle(cast::<
                JSUint8ArraySetFromResult,
                JSObject,
                _,
                Handle_2<JSUint8ArraySetFromResult>,
            >(self.new_js_object_from_map(
                map,
                AllocationType::Young,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            )));
        let raw = js_uint8_array_set_from_result.deref();
        raw.set_read(read.deref().base, WriteBarrierMode::SKIP_WRITE_BARRIER);
        raw.set_written(written.deref().base, WriteBarrierMode::SKIP_WRITE_BARRIER);
        js_uint8_array_set_from_result
    }

    /// Allocates a bound function. If direct handles are enabled, it is the
    /// responsibility of the caller to ensure that the memory pointed to by
    /// `bound_args` is scanned during CSS, e.g., it comes from a
    /// `DirectHandleVector<Object>`.
    pub unsafe fn new_js_bound_function(
        &self,
        target_function: DirectHandle<JSReceiver>,
        bound_this: DirectHandle<JSAny, Handle<JSAny>>,
        bound_args: Vector<DirectHandle<Object, Handle<Object>>>,
        prototype: DirectHandle<JSPrototype, Handle<JSPrototype>>,
    ) -> MaybeDirectHandle<JSBoundFunction> {
        // DCHECK(is_callable(*target_function));
        const { assert!(Code::MAX_ARGUMENTS as u32 <= FixedArray::MAX_LENGTH) };
        if bound_args.length() >= Code::MAX_ARGUMENTS {
            throw_new_error_5!(self.isolate(), new_range_error(MessageTemplate::TooManyArguments));
        }
        rt::object!(
            save = SaveAndSwitchContext::construct(
                self.isolate(),
                Tagged::from_tagged(*Ptr::to(&mut target_function.get_creation_context()).value_move())
            )
        );
        // Create the [[BoundArguments]] for the result.
        let bound_arguments: DirectHandle<FixedArray>;
        if bound_args.empty() {
            bound_arguments = <DirectHandle<FixedArray>>::from_handle(self.empty_fixed_array());
        } else {
            bound_arguments = <DirectHandle<FixedArray>>::from_handle(self.new_fixed_array(
                bound_args.length() as u32,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            let mut i: i32 = 0;
            while i < bound_args.length() {
                bound_arguments.set_value(i as u32, (*bound_args.index(i as usize)).deref_object(), DEFAULT_MODE);
                i += 1;
            }
        }
        // Setup the map for the JSBoundFunction instance.
        let mut map = <DirectHandle<Map>>::from_handle(if is_constructor_heap_object(target_function.deref().base) {
            self.isolate().bound_function_with_constructor_map()
        } else {
            self.isolate().bound_function_without_constructor_map()
        });
        if map.prototype().base.base.ne(prototype.deref_2().base.base) {
            map = <DirectHandle<Map>>::from_handle(Map::transition_root_map_to_prototype_for_new_object(
                self.isolate(),
                map,
                prototype,
            ));
        }
        // DCHECK_EQ(IsConstructor(*target_function), map->is_constructor());
        // Setup the JSBoundFunction instance.
        let result =
            <DirectHandle<JSBoundFunction>>::from_handle(
                cast::<JSBoundFunction, JSObject, _, Handle_2<JSBoundFunction>>(self.new_js_object_from_map(
                    map,
                    AllocationType::Young,
                    MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                    NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                )),
            );
        let raw = result.deref();
        raw.set_bound_target_function(
            cast::<JSCallable, JSReceiver, _, _>(target_function.deref()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        raw.set_bound_this(TaggedUnion::from_tagged_union_3(bound_this.deref()), WriteBarrierMode::SKIP_WRITE_BARRIER);
        raw.set_bound_arguments(bound_arguments.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        MaybeDirectHandle::from_direct_handle(result)
    }

    /// Allocates a Harmony proxy.
    /// ES6 section 9.5.15 ProxyCreate (target, handler)
    pub unsafe fn new_js_proxy(
        &self,
        target: DirectHandle<JSReceiver>,
        handler: DirectHandle<JSReceiver>,
        revocable: bool,
    ) -> Handle_2<JSProxy> {
        // Allocate the proxy object.
        let map = <DirectHandle<Map>>::from_handle(if is_callable_heap_object(target.deref().base) {
            if is_constructor_heap_object(target.deref().base) {
                self.isolate().proxy_constructor_map()
            } else {
                self.isolate().proxy_callable_map()
            }
        } else {
            self.isolate().proxy_map()
        });
        // DCHECK(is_null(map->prototype()));
        let result = cast::<JSProxy, HeapObject, _, Tagged<JSProxy>>(self.make(map, AllocationType::Young));
        result.initialize_properties(self.isolate());
        result.set_target(TaggedUnion::from_tagged(target.deref()), WriteBarrierMode::SKIP_WRITE_BARRIER);
        result.set_handler(TaggedUnion::from_tagged(handler.deref()), WriteBarrierMode::SKIP_WRITE_BARRIER);
        result.set_flags(<BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(revocable) as i32);
        handle(result, self.isolate())
    }

    pub unsafe fn new_uninitialized_js_global_proxy(&self, size: i32) -> Handle_2<JSGlobalProxy> {
        // Create an empty shell of a JSGlobalProxy that needs to be reinitialized
        // via reinitialize_js_global_proxy later.
        let map = <DirectHandle<Map>>::from_handle(self.new_contextless_map(
            instance_types::JS_GLOBAL_PROXY_TYPE,
            size,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        // Maintain invariant expected from any JSGlobalProxy.
        let raw = map.deref();
        raw.set_is_access_check_needed(true);
        raw.set_may_have_interesting_properties(true);
        log!(self.isolate(), map_details(raw));
        let proxy = cast::<JSGlobalProxy, JSObject, _, Handle_2<JSGlobalProxy>>(self.new_js_object_from_map(
            map,
            AllocationType::Old,
            MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        ));
        // Create identity hash early in case there is any JS collection containing
        // a global proxy key and needs to be rehashed after deserialization.
        proxy.get_or_create_identity_hash(self.isolate());
        proxy
    }

    /// Reinitialize an JSGlobalProxy based on a constructor.  The object
    /// must have the same size as objects allocated using the
    /// constructor.  The object is reinitialized and behaves as an
    /// object that has been freshly allocated using the constructor.
    pub unsafe fn reinitialize_js_global_proxy(
        &self,
        object: DirectHandle<JSGlobalProxy>,
        constructor: DirectHandle<JSFunction>,
    ) {
        // DCHECK(constructor->has_initial_map());
        let mut map = <DirectHandle<Map>>::with_object(constructor.initial_map(), self.isolate());
        let old_map = <DirectHandle<Map>>::with_object(object.map(), self.isolate());
        // The proxy's hash should be retained across reinitialization.
        let raw_properties_or_hash = DirectHandle::<Object, Handle<Object>>::with_object_object(
            object.raw_properties_or_hash().base,
            self.isolate(),
        );
        if old_map.is_prototype_map() {
            map = <DirectHandle<Map>>::from_handle(Map::copy(
                self.isolate(),
                map,
                c"CopyAsPrototypeForJSGlobalProxy".p(),
                TransitionKindFlag::SPECIAL_TRANSITION,
            ));
            map.set_is_prototype_map(true);
        }
        JSObject::notify_map_change(old_map, map, self.isolate());
        old_map.notify_leaf_map_layout_change(self.isolate());
        // Check that the already allocated object has the same size and type as
        // objects allocated using the constructor.
        // DCHECK(map->instance_size() == old_map->instance_size());
        // DCHECK(map->instance_type() == old_map->instance_type());
        // In order to keep heap in consistent state there must be no allocations
        // before object re-initialization is finished.
        // Reset the map for the object.
        let raw = object.deref();
        raw.set_map_isolate::<Isolate>(self.isolate(), map.deref(), RELEASE_STORE);
        // Reinitialize the object from the constructor map.
        self.initialize_js_object_from_map(
            map.deref(),
            Tagged::from_tagged(raw),
            optional_3::from_value(casting::unchecked_cast::<TaggedUnionSwissNameDictionary>(
                raw_properties_or_hash.deref_object(),
            )),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        // Ensure that the object and constructor belongs to the same native context.
        // DCHECK_EQ(object->map()->map(), constructor->map()->map());
    }

    /// Allocates a new JSMessageObject object.
    pub unsafe fn new_js_message_object(
        &self,
        message: MessageTemplate,
        argument: DirectHandle<Object, Handle<Object>>,
        start_position: i32,
        end_position: i32,
        shared_info: DirectHandle<SharedFunctionInfo>,
        bytecode_offset: i32,
        script: DirectHandle<Script>,
        stack_trace: DirectHandle<StackTraceInfo>,
    ) -> Handle_2<JSMessageObject> {
        let map = <DirectHandle<Map>>::from_handle(self.message_object_map());
        let message_obj =
            cast::<JSMessageObject, HeapObject, _, Tagged<JSMessageObject>>(self.make(map, AllocationType::Young));
        message_obj.set_raw_properties_or_hash(
            TaggedUnionSwissNameDictionary::from_tagged(self.empty_fixed_array().deref()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        message_obj.initialize_elements();
        message_obj
            .set_elements(Tagged::from_tagged(self.empty_fixed_array().deref()), WriteBarrierMode::SKIP_WRITE_BARRIER);
        message_obj.set_type(message);
        if argument.is_null() {
            message_obj.set_argument(
                TaggedObject::from_tagged_impl(self.the_hole_value().deref().base.base),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        } else {
            message_obj.set_argument(argument.deref_object(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        }
        message_obj.set_start_position(start_position);
        message_obj.set_end_position(end_position);
        message_obj.set_script(script.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        if start_position >= 0 {
            // If there's a start_position, then there's no need to store the
            // SharedFunctionInfo as it will never be necessary to regenerate the
            // position.
            message_obj.set_shared_info(
                TaggedObject::from_tagged_impl(Smi::from_int(-1).base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            message_obj.set_bytecode_offset(Smi::from_int(0));
        } else {
            message_obj.set_bytecode_offset(Smi::from_int(bytecode_offset));
            if shared_info.is_null() {
                message_obj.set_shared_info(
                    TaggedObject::from_tagged_impl(Smi::from_int(-1).base),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                rt::dcheck!(bytecode_offset == -1);
            } else {
                message_obj.set_shared_info(
                    TaggedObject::from_tagged_impl(shared_info.deref().base.base),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
                rt::dcheck!(bytecode_offset >= FUNCTION_ENTRY_BYTECODE_OFFSET);
            }
        }
        if stack_trace.is_null() {
            message_obj.set_stack_trace(
                TaggedUnion::from_tagged(self.the_hole_value().deref()),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        } else {
            message_obj
                .set_stack_trace(TaggedUnion::from_tagged(stack_trace.deref()), WriteBarrierMode::SKIP_WRITE_BARRIER);
        }
        message_obj.set_error_level(v8_isolate::Isolate::MESSAGE_ERROR as i32);
        handle(message_obj, self.isolate())
    }

    /// Allocates a new SharedFunctionInfo object.
    pub unsafe fn new_shared_function_info_for_api_function(
        &self,
        maybe_name: MaybeDirectHandle<String>,
        function_template_info: DirectHandle<FunctionTemplateInfo>,
        kind: FunctionKind,
    ) -> Handle_2<SharedFunctionInfo> {
        self.new_shared_function_info_string(
            maybe_name,
            MaybeDirectHandle::<HeapObject>::from_direct_handle_function_template_info(function_template_info),
            builtin::NoBuiltinId,
            function_template_info.length() as i32,
            DONT_ADAPT,
            kind,
        )
    }

    pub unsafe fn new_shared_function_info_for_builtin(
        &self,
        maybe_name: MaybeDirectHandle<String>,
        builtin: Builtin,
        len: i32,
        adapt: AdaptArguments,
        kind: FunctionKind,
    ) -> Handle_2<SharedFunctionInfo> {
        self.new_shared_function_info_string(maybe_name, MaybeDirectHandle::new(), builtin, len, adapt, kind)
    }

    pub unsafe fn new_interpreter_data(
        &self,
        bytecode_array: DirectHandle<BytecodeArray>,
        code: DirectHandle<Code>,
    ) -> DirectHandle<InterpreterData> {
        let map = self.interpreter_data_map().deref();
        let interpreter_data = trusted_cast::<InterpreterData, HeapObject, _, Tagged<InterpreterData>>(
            self.allocate_raw_with_immortal_map(
                map.instance_size(),
                AllocationType::Trusted,
                self.interpreter_data_map().deref(),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        interpreter_data.set_bytecode_array(bytecode_array.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        interpreter_data.set_interpreter_trampoline(code.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        interpreter_data.init_and_publish(self.isolate());
        direct_handle_tagged(interpreter_data, self.isolate())
    }

    pub unsafe fn size_to_string(&self, value: usize, check_cache: bool) -> Handle_2<String> {
        let cache_mode: NumberCacheMode = if check_cache { NumberCacheMode::Both } else { NumberCacheMode::Ignore };
        let result: Handle_2<String> = if value <= Smi::MAX_VALUE as usize {
            let int32v = value as i32;
            // SmiToString sets the hash when needed, we can return immediately.
            return self.smi_to_string(Smi::from_int(int32v), cache_mode);
        } else if value as f64 <= MAX_SAFE_INTEGER {
            let double_value = value as f64;
            // The value is already out of Smi range, so canonicalization can't
            // succeed. Skip it.
            self.double_to_string(double_value, false, cache_mode)
        } else {
            rt::local!(arr, [i8; NUMBER_TO_STRING_BUFFER_SIZE as usize]);
            let buffer = Vector::<i8>::with_data(arr.cast(), rt::len(arr));
            // Build the string backwards from the least significant digit.
            let mut i = buffer.length();
            let mut value_copy = value;
            i = i.wrapping_sub(1);
            *buffer.index(i as usize).m() = 0;
            loop {
                i = i.wrapping_sub(1);
                *buffer.index(i as usize).m() = (b'0' as usize + value_copy % 10) as i8;
                value_copy /= 10;
                if value_copy <= 0 {
                    break;
                }
            }
            let string = buffer.begin().offset(i as isize);
            // No way to cache this; we'd need an {Object} to use as key.
            self.new_string_from_ascii_checked(string, AllocationType::Young)
        };
        let raw = result.deref();
        if value <= JSArray::MAX_ARRAY_INDEX as usize && raw.raw_hash_field() == Name::EMPTY_HASH_FIELD as u32 {
            let raw_hash_field = StringHasher::make_array_index_hash_with_seed(
                value as u32,
                raw.length(),
                HashSeed::from_read_only_roots(self.read_only_roots()),
            );
            raw.set_raw_hash_field(raw_hash_field);
        }
        result
    }

    pub unsafe fn new_debug_info(&self, shared: DirectHandle<SharedFunctionInfo>) -> Handle_2<DebugInfo> {
        // DCHECK(!shared->has_debug_info(isolate()));
        let debug_info =
            trusted_cast::<DebugInfo, HeapObject, _, Tagged<DebugInfo>>(self.allocate_raw_with_immortal_map(
                size_of::<DebugInfo>() as i32,
                AllocationType::Trusted,
                self.debug_info_map().deref(),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ));
        let raw_shared = shared.deref();
        debug_info.set_flags(DebugInfoFlags::new(DebugInfoFlag::None as u32), RELAXED_STORE);
        debug_info.set_shared(raw_shared, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        debug_info.set_debugger_hints(DebuggerHints::new(0));
        // DCHECK_EQ(DebugInfo::NO_DEBUGGING_ID, debug_info->debugging_id());
        debug_info.set_break_points(self.empty_fixed_array().deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        debug_info.set_coverage_info(
            TaggedUnion::from_tagged(self.undefined_value().deref()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        debug_info.clear_original_bytecode_array();
        debug_info.clear_debug_bytecode_array();
        debug_info.init_and_publish(self.isolate());
        handle(debug_info, self.isolate())
    }

    pub unsafe fn new_break_point_info(&self, mut source_position: i32) -> DirectHandle<BreakPointInfo> {
        FactoryBase::<Self>::make_3::<BreakPointInfo, { AllocationType::Old as u8 }, Ptr<i32>, i32>(
            self,
            source_position.p(),
        )
    }

    pub unsafe fn new_break_point(&self, mut id: i32, mut condition: DirectHandle<String>) -> Handle_2<BreakPoint> {
        indirect_handle_with_isolate(
            FactoryBase::<Self>::make::<
                BreakPoint,
                { AllocationType::Old as u8 },
                Ptr<i32>,
                i32,
                DirectHandle<String>,
                DirectHandle<String>,
                (),
            >(self, id.p(), condition.p()),
            self.isolate(),
        )
    }

    pub unsafe fn new_call_site_info(
        &self,
        mut receiver_or_instance: DirectHandle<JSAny, Handle<JSAny>>,
        mut function: DirectHandleSmiJSFunction,
        mut code_object: DirectHandleCode,
        mut code_offset_or_source_position: i32,
        mut flags: i32,
    ) -> Handle_2<CallSiteInfo> {
        indirect_handle_with_isolate(
            FactoryBase::<Self>::make_ref::<
                CallSiteInfo,
                { AllocationType::Young as u8 },
                Ptr<DirectHandleSmiJSFunction>,
                Ptr<i32>,
                DirectHandle<JSAny, Handle<JSAny>>,
                Union<Smi, JSFunction>,
                Handle<Union<Smi, JSFunction>>,
                DirectHandleCode,
                i32,
                i32,
                DirectHandle<JSAny, Handle<JSAny>>,
            >(
                self,
                receiver_or_instance.p(),
                function.p(),
                code_object.p(),
                code_offset_or_source_position.p(),
                flags.p(),
            ),
            self.isolate(),
        )
    }

    // DCHECK_GE(bytecode_offset_or_source_position, 0);
    pub unsafe fn new_stack_frame_info(
        &self,
        mut shared_or_script: DirectHandleSharedFunctionInfo,
        mut bytecode_offset_or_source_position: i32,
        mut function_name: DirectHandle<String>,
        mut is_constructor: bool,
    ) -> DirectHandle<StackFrameInfo> {
        FactoryBase::<Self>::make_ref_2::<
            StackFrameInfo,
            { AllocationType::Young as u8 },
            Union<SharedFunctionInfo, Script>,
            Handle<Union<SharedFunctionInfo, Script>>,
            i32,
            String,
            bool,
            (),
        >(
            self, shared_or_script.p(), bytecode_offset_or_source_position.p(), function_name.p(), is_constructor.p()
        )
    }

    pub unsafe fn new_stack_trace_info(&self, mut frames: DirectHandle<FixedArray>) -> Handle_2<StackTraceInfo> {
        indirect_handle_with_isolate(
            FactoryBase::<Self>::make::<
                StackTraceInfo,
                { AllocationType::Young as u8 },
                i32,
                i32,
                DirectHandle<FixedArray>,
                DirectHandle<FixedArray>,
                (),
            >(self, Ptr::to(&mut self.isolate().heap_mut().next_stack_trace_id()), frames.p()),
            self.isolate(),
        )
    }

    pub unsafe fn new_debug_script_scope_info(
        &self,
        mut numeric_data: DirectHandle<ByteArray>,
        mut string_table: DirectHandle<FixedArray>,
    ) -> Handle_2<DebugScriptScopeInfo> {
        indirect_handle_with_isolate(
            FactoryBase::<Self>::make::<
                DebugScriptScopeInfo,
                { AllocationType::Old as u8 },
                Ptr<DirectHandle<ByteArray>>,
                DirectHandle<ByteArray>,
                DirectHandle<FixedArray>,
                DirectHandle<FixedArray>,
                (),
            >(self, numeric_data.p(), string_table.p()),
            self.isolate(),
        )
    }

    pub unsafe fn new_arguments_object(&self, callee: DirectHandle<JSFunction>, length: i32) -> Handle_2<JSObject> {
        let strict_mode_callee = is_strict(callee.shared().language_mode()) || !callee.shared().has_simple_parameters();
        if strict_mode_callee {
            self.new_strict_arguments_object(callee, length)
        } else {
            self.new_sloppy_arguments_object(callee, length)
        }
    }

    pub unsafe fn new_strict_arguments_object(
        &self,
        callee: DirectHandle<JSFunction>,
        length: i32,
    ) -> Handle_2<JSObject> {
        let map = <DirectHandle<Map>>::from_handle(self.isolate().strict_arguments_map());
        rt::dcheck!(!self.isolate().has_exception());
        let result = self.new_js_object_from_map(
            map,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        let value = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(length), self.isolate());
        Object::set_property_isolate(
            self.isolate(),
            DirectHandle::from_handle_js_object(result),
            DirectHandle::from_handle_internalized_string(self.length_string()),
            DirectHandle::from_direct_handle_smi(value),
            StoreOrigin::MaybeKeyed,
            just(ShouldThrow::ThrowOnError),
        )
        .assert();
        result
    }

    pub unsafe fn new_sloppy_arguments_object(
        &self,
        callee: DirectHandle<JSFunction>,
        length: i32,
    ) -> Handle_2<JSObject> {
        let map = <DirectHandle<Map>>::from_handle(self.isolate().sloppy_arguments_map());
        rt::dcheck!(!self.isolate().has_exception());
        let result = self.new_js_object_from_map(
            map,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        let value = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(length), self.isolate());
        Object::set_property_isolate(
            self.isolate(),
            DirectHandle::from_handle_js_object(result),
            DirectHandle::from_handle_internalized_string(self.length_string()),
            DirectHandle::from_direct_handle_smi(value),
            StoreOrigin::MaybeKeyed,
            just(ShouldThrow::ThrowOnError),
        )
        .assert();
        Object::set_property_isolate(
            self.isolate(),
            DirectHandle::from_handle_js_object(result),
            DirectHandle::from_handle_internalized_string(self.callee_string()),
            DirectHandle::from_direct_handle_js_function(callee),
            StoreOrigin::MaybeKeyed,
            just(ShouldThrow::ThrowOnError),
        )
        .assert();
        result
    }

    /// Return a map for given number of properties using the map cache in the
    /// native context.
    pub unsafe fn object_literal_map_from_cache(
        &self,
        context: DirectHandle<NativeContext>,
        number_of_properties: i32,
    ) -> Handle_2<Map> {
        // Use initial slow object proto map for too many properties.
        if number_of_properties >= JSObject::MAP_CACHE_SIZE {
            return handle(context.slow_object_with_object_prototype_map(), self.isolate());
        }
        // TODO(chromium:1503456): remove once fixed.
        check_le!(0, number_of_properties, c"0 <= number_of_properties");
        let cache = <DirectHandle<WeakFixedArray>>::with_object(
            cast::<WeakFixedArray, Object, _, Tagged<WeakFixedArray>>(context.map_cache()),
            self.isolate(),
        );
        // Check to see whether there is a matching element in the cache.
        let result = cache.get(number_of_properties as u32);
        let mut heap_object = TaggedHeapObject::new();
        if result.get_heap_object_if_weak_weak(heap_object.p()) {
            let map = cast::<Map, HeapObject, _, Tagged<Map>>(heap_object);
            // DCHECK(!map->is_dictionary_map());
            return handle(map, self.isolate());
        }
        // Create a new map and add it to the cache.
        let map = Map::create(self.isolate(), number_of_properties);
        // DCHECK(!map->is_dictionary_map());
        cache.set_value(
            number_of_properties as u32,
            TaggedUnion::from_tagged_weak(make_weak(map.deref())),
            DEFAULT_MODE,
        );
        map
    }

    pub unsafe fn new_mega_dom_handler(
        &self,
        accessor: MaybeObjectDirectHandle,
        context: MaybeObjectDirectHandle,
    ) -> DirectHandle<MegaDomHandler> {
        let map = <DirectHandle<Map>>::from_handle(self.mega_dom_handler_map());
        let handler =
            cast::<MegaDomHandler, HeapObject, _, Tagged<MegaDomHandler>>(self.make(map, AllocationType::Old));
        handler.set_accessor(accessor.deref(), RELEASE_STORE, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        handler.set_context(context.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        direct_handle_tagged(handler, self.isolate())
    }

    pub unsafe fn new_load_handler(&self, data_count: i32, allocation: AllocationType) -> Handle_2<LoadHandler> {
        let map: DirectHandle<Map> = match data_count {
            1 => <DirectHandle<Map>>::from_handle(self.load_handler1_map()),
            2 => <DirectHandle<Map>>::from_handle(self.load_handler2_map()),
            3 => <DirectHandle<Map>>::from_handle(self.load_handler3_map()),
            4 => <DirectHandle<Map>>::from_handle(self.load_handler4_map()),
            5 => <DirectHandle<Map>>::from_handle(self.load_handler5_map()),
            _ => unreachable!(),
        };
        handle(cast::<LoadHandler, HeapObject, _, Tagged<LoadHandler>>(self.make(map, allocation)), self.isolate())
    }

    pub unsafe fn new_store_handler(&self, data_count: i32) -> Handle_2<StoreHandler> {
        let map: DirectHandle<Map> = match data_count {
            0 => <DirectHandle<Map>>::from_handle(self.store_handler0_map()),
            1 => <DirectHandle<Map>>::from_handle(self.store_handler1_map()),
            2 => <DirectHandle<Map>>::from_handle(self.store_handler2_map()),
            3 => <DirectHandle<Map>>::from_handle(self.store_handler3_map()),
            _ => unreachable!(),
        };
        handle(
            cast::<StoreHandler, HeapObject, _, Tagged<StoreHandler>>(self.make(map, AllocationType::Old)),
            self.isolate(),
        )
    }

    /// Creates a new FixedArray that holds the data associated with the
    /// atom regexp and stores it in the regexp.
    pub unsafe fn set_regexp_atom_data(
        &self,
        regexp: DirectHandle<JSRegExp>,
        original_source: DirectHandle<String>,
        escaped_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        pattern: DirectHandle<String>,
    ) {
        let regexp_data = self.new_atom_regexp_data(original_source, escaped_source, flags, pattern);
        regexp.set_data(regexp_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// Creates a new IrRegExpData associated with the irregexp regexp and stores
    /// it in the regexp.
    pub unsafe fn set_regexp_irregexp_data(
        &self,
        regexp: DirectHandle<JSRegExp>,
        original_source: DirectHandle<String>,
        escaped_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        capture_count: i32,
        backtrack_limit: u32,
        bit_field: u32,
        capture_name_map: DirectHandle<TrustedFixedArray>,
    ) {
        let regexp_data = self.new_ir_regexp_data(
            original_source,
            escaped_source,
            flags,
            capture_count,
            backtrack_limit,
            bit_field,
            capture_name_map,
        );
        regexp.set_data(regexp_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// Creates a new IrRegExpData associated with the experimental regexp and
    /// stores it in the regexp.
    pub unsafe fn set_regexp_experimental_data(
        &self,
        regexp: DirectHandle<JSRegExp>,
        original_source: DirectHandle<String>,
        escaped_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        capture_count: i32,
        capture_name_map: DirectHandle<TrustedFixedArray>,
    ) {
        let regexp_data =
            self.new_experimental_regexp_data(original_source, escaped_source, flags, capture_count, capture_name_map);
        regexp.set_data(regexp_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn new_atom_regexp_data(
        &self,
        original_source: DirectHandle<String>,
        escaped_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        pattern: DirectHandle<String>,
    ) -> DirectHandle<RegExpData> {
        let wrapper = self.new_regexp_data_wrapper();
        let size = size_of::<AtomRegExpData>() as i32;
        let result = self.allocate_raw_with_immortal_map(
            size,
            AllocationType::Trusted,
            Tagged::from_tagged_read_only(self.read_only_roots().atom_regexp_data_map()),
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let instance = trusted_cast::<AtomRegExpData, HeapObject, _, Tagged<AtomRegExpData>>(result);
        instance.set_type_tag(RegExpDataType::ATOM);
        instance.set_original_source(original_source.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        instance.set_escaped_source(escaped_source.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        instance.set_flags(flags);
        instance.set_pattern(pattern.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        instance.set_capture_count(JSRegExp::ATOM_CAPTURE_COUNT);
        instance.clear_irregexp_data();
        let can_tier_up =
            V8_FLAGS.regexp_tier_up_atoms.to_value() && pattern.length() <= AtomRegExpData::MAX_LENGTH_FOR_TIER_UP;
        instance.set_ticks_until_tier_up(if can_tier_up {
            V8_FLAGS.regexp_tier_up_atoms_ticks.to_value()
        } else {
            JSRegExp::UNINITIALIZED_VALUE
        });
        instance.clear_quick_check();
        let raw_wrapper = wrapper.deref();
        instance.set_wrapper(raw_wrapper, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        instance.init_and_publish(self.isolate());
        raw_wrapper.set_data(Tagged::from_tagged(instance), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        <DirectHandle<RegExpData>>::from_direct_handle_atom_regexp_data(direct_handle_tagged(instance, self.isolate()))
    }

    pub unsafe fn new_ir_regexp_data(
        &self,
        original_source: DirectHandle<String>,
        escaped_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        capture_count: i32,
        backtrack_limit: u32,
        bit_field: u32,
        capture_name_map: DirectHandle<TrustedFixedArray>,
    ) -> DirectHandle<RegExpData> {
        let wrapper = self.new_regexp_data_wrapper();
        let size = size_of::<IrRegExpData>() as i32;
        let result = self.allocate_raw_with_immortal_map(
            size,
            AllocationType::Trusted,
            Tagged::from_tagged_read_only(self.read_only_roots().ir_regexp_data_map()),
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let instance = trusted_cast::<IrRegExpData, HeapObject, _, Tagged<IrRegExpData>>(result);
        instance.set_type_tag(RegExpDataType::IRREGEXP);
        instance.set_original_source(original_source.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        instance.set_escaped_source(escaped_source.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        instance.set_flags(flags);
        instance.clear_latin1_code();
        instance.clear_uc16_code();
        instance.clear_latin1_bytecode();
        instance.clear_uc16_bytecode();
        instance.set_capture_name_map(capture_name_map);
        instance.set_max_register_count(JSRegExp::UNINITIALIZED_VALUE);
        instance.set_capture_count(capture_count);
        let ticks_until_tier_up: i32 = if V8_FLAGS.regexp_tier_up.to_value() {
            V8_FLAGS.regexp_tier_up_ticks.to_value()
        } else {
            JSRegExp::UNINITIALIZED_VALUE
        };
        instance.set_ticks_until_tier_up(ticks_until_tier_up);
        instance.set_backtrack_limit(backtrack_limit as i32);
        instance.set_bit_field(IrRegExpDataBits::from_u32(bit_field));
        instance.clear_quick_check();
        let raw_wrapper = wrapper.deref();
        instance.set_wrapper(raw_wrapper, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        instance.init_and_publish(self.isolate());
        raw_wrapper.set_data(Tagged::from_tagged(instance), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        <DirectHandle<RegExpData>>::from_direct_handle_ir_regexp_data(direct_handle_tagged(instance, self.isolate()))
    }

    pub unsafe fn new_experimental_regexp_data(
        &self,
        original_source: DirectHandle<String>,
        escaped_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        capture_count: i32,
        capture_name_map: DirectHandle<TrustedFixedArray>,
    ) -> DirectHandle<RegExpData> {
        let wrapper = self.new_regexp_data_wrapper();
        let size = size_of::<IrRegExpData>() as i32;
        let result = self.allocate_raw_with_immortal_map(
            size,
            AllocationType::Trusted,
            Tagged::from_tagged_read_only(self.read_only_roots().ir_regexp_data_map()),
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let instance = trusted_cast::<IrRegExpData, HeapObject, _, Tagged<IrRegExpData>>(result);
        // TODO(mbid,v8:10765): At the moment the ExperimentalRegExpData is just an
        // alias of IrRegExpData, with most fields set to some default/uninitialized
        // value. This is because EXPERIMENTAL and IRREGEXP regexps take the same code
        // path in `regexp_exec_internal`, which reads off various fields from this
        // struct. `regexp_exec_internal` should probably distinguish between
        // EXPERIMENTAL and IRREGEXP, and then we can get rid of all the IRREGEXP only
        // fields.
        instance.set_type_tag(RegExpDataType::EXPERIMENTAL);
        instance.set_original_source(original_source.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        instance.set_escaped_source(escaped_source.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        instance.set_flags(flags);
        instance.clear_latin1_code();
        instance.clear_uc16_code();
        instance.clear_latin1_bytecode();
        instance.clear_uc16_bytecode();
        instance.set_capture_name_map(capture_name_map);
        instance.set_max_register_count(JSRegExp::UNINITIALIZED_VALUE);
        instance.set_capture_count(capture_count);
        instance.set_ticks_until_tier_up(JSRegExp::UNINITIALIZED_VALUE);
        instance.set_backtrack_limit(JSRegExp::UNINITIALIZED_VALUE);
        instance.set_bit_field(IrRegExpDataBits::from_u32(0));
        instance.clear_quick_check();
        let raw_wrapper = wrapper.deref();
        instance.set_wrapper(raw_wrapper, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        instance.init_and_publish(self.isolate());
        raw_wrapper.set_data(Tagged::from_tagged(instance), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        <DirectHandle<RegExpData>>::from_direct_handle_ir_regexp_data(direct_handle_tagged(instance, self.isolate()))
    }

    /// Returns the value for a known global constant (a property of the global
    /// object which is neither configurable nor writable) like 'undefined'.
    /// Returns a null handle when the given name is unknown.
    pub unsafe fn global_constant_for(&self, name: DirectHandle<Name>) -> DirectHandle<Object, Handle<Object>> {
        if Name::equals_isolate(
            self.isolate(),
            name,
            DirectHandle::from_handle_internalized_string(self.undefined_string()),
        ) {
            return DirectHandle::from_handle_undefined(self.undefined_value());
        }
        if Name::equals_isolate(self.isolate(), name, DirectHandle::from_handle_internalized_string(self.nan_string()))
        {
            return DirectHandle::from_handle_heap_number(self.nan_value());
        }
        if Name::equals_isolate(
            self.isolate(),
            name,
            DirectHandle::from_handle_internalized_string(self.infinity_string()),
        ) {
            return DirectHandle::from_handle_heap_number(self.infinity_value());
        }
        DirectHandle::from_handle(Handle::<Object>::null())
    }

    /// Converts the given to_primitive hint to its string representation.
    pub unsafe fn to_primitive_hint_string(&self, hint: ToPrimitiveHint) -> DirectHandle<String> {
        match hint {
            ToPrimitiveHint::Default => <DirectHandle<String>>::from_handle_internalized_string(self.default_string()),
            ToPrimitiveHint::Number => <DirectHandle<String>>::from_handle_internalized_string(self.number_string_2()),
            ToPrimitiveHint::String => <DirectHandle<String>>::from_handle_internalized_string(self.string_string_2()),
        }
    }

    pub unsafe fn create_function_map(
        &self,
        function_mode: FunctionMode,
        maybe_empty_function: MaybeDirectHandle<JSFunction>,
    ) -> DirectHandle<Map> {
        let has_prototype = is_function_mode_with_prototype(function_mode);
        let instance_type: InstanceType;
        let header_size: i32;
        if has_prototype {
            instance_type = instance_types::JS_FUNCTION_TYPE;
            header_size = JSFunctionWithPrototype::HEADER_SIZE;
        } else {
            instance_type = instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE;
            header_size = JSFunctionWithoutPrototype::HEADER_SIZE;
        }
        let descriptors_count: i32 = if has_prototype { 3 } else { 2 };
        let mut inobject_properties_count: i32 = 0;
        if is_function_mode_with_name(function_mode) {
            inobject_properties_count = inobject_properties_count.wrapping_add(1);
        }
        let map = <DirectHandle<Map>>::from_handle(self.new_contextful_map_for_current_context(
            instance_type,
            header_size.wrapping_add(inobject_properties_count.wrapping_mul(TAGGED_SIZE)),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            inobject_properties_count,
            AllocationType::Map,
        ));
        let raw_map = map.deref();
        raw_map.set_is_constructor(has_prototype);
        raw_map.set_is_callable(true);
        let mut empty_function = <DirectHandle<JSFunction>>::new();
        if maybe_empty_function.to_handle(empty_function.p()) {
            // Temporarily set constructor to empty function to calm down map verifier.
            map.set_constructor(
                TaggedObject::from_tagged_impl(empty_function.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            Map::set_prototype_isolate(
                self.isolate(),
                map,
                DirectHandle::from_direct_handle_js_function(empty_function),
                true,
            );
        } else {
            // |maybe_empty_function| is allowed to be empty only during empty function
            // creation.
            rt::dcheck!(is_undefined_object(Context::get_no_cell(
                &self.isolate().raw_native_context(),
                ContextField::EMPTY_FUNCTION_INDEX as i32
            )));
        }
        //
        // Setup descriptors array.
        //
        Map::ensure_descriptor_slack(self.isolate(), map, descriptors_count);
        let ro_attribs = DONT_ENUM | DONT_DELETE | READ_ONLY;
        let rw_attribs = DONT_ENUM | DONT_DELETE;
        let roc_attribs = DONT_ENUM | READ_ONLY;
        let mut field_index: i32 = 0;
        const { assert!(JSFunctionOrBoundFunctionOrWrappedFunction::LENGTH_DESCRIPTOR_INDEX == 0) };
        // Add length accessor.
        let mut d = Descriptor::accessor_constant(
            DirectHandle::from_handle_internalized_string(self.length_string()),
            DirectHandle::<Object, Handle<Object>>::from_handle_accessor_info(self.function_length_accessor()),
            roc_attribs,
        );
        map.append_descriptor(self.isolate(), d.p());
        const { assert!(JSFunctionOrBoundFunctionOrWrappedFunction::NAME_DESCRIPTOR_INDEX == 1) };
        if is_function_mode_with_name(function_mode) {
            // Add name field.
            let name = <DirectHandle<Name>>::from_handle_internalized_string(self.isolate().factory().name_string());
            let mut d = Descriptor::data_field_isolate(
                self.isolate(),
                name,
                map.get_in_object_property_offset(field_index),
                roc_attribs,
                Representation::tagged(),
                true,
            );
            field_index = field_index.wrapping_add(1);
            map.append_descriptor(self.isolate(), d.p());
        } else {
            // Add name accessor.
            let mut d = Descriptor::accessor_constant(
                DirectHandle::from_handle_internalized_string(self.name_string()),
                DirectHandle::<Object, Handle<Object>>::from_handle_accessor_info(self.function_name_accessor()),
                roc_attribs,
            );
            map.append_descriptor(self.isolate(), d.p());
        }
        if is_function_mode_with_prototype(function_mode) {
            // Add prototype accessor.
            let attribs: PropertyAttributes =
                if is_function_mode_with_writable_prototype(function_mode) { rw_attribs } else { ro_attribs };
            let mut d = Descriptor::accessor_constant(
                DirectHandle::from_handle_internalized_string(self.prototype_string()),
                DirectHandle::<Object, Handle<Object>>::from_handle_accessor_info(self.function_prototype_accessor()),
                attribs,
            );
            map.append_descriptor(self.isolate(), d.p());
        }
        rt::dcheck!(inobject_properties_count == field_index);
        // DCHECK_EQ(0, map->instance_descriptors()->number_of_slack_descriptors());
        log!(self.isolate(), map_details(map.deref()));
        map
    }

    pub unsafe fn create_class_function_map(&self, empty_function: DirectHandle<JSFunction>) -> DirectHandle<Map> {
        let map = <DirectHandle<Map>>::from_handle(self.new_contextful_map_for_current_context(
            instance_types::JS_CLASS_CONSTRUCTOR_TYPE,
            JSFunctionWithPrototype::MIN_SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        let raw_map = map.deref();
        raw_map.set_is_constructor(true);
        raw_map.set_is_prototype_map(true);
        raw_map.set_is_callable(true);
        // Temporarily set constructor to empty function to calm down map verifier.
        raw_map.set_constructor(
            TaggedObject::from_tagged_impl(empty_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_prototype_isolate(
            self.isolate(),
            map,
            DirectHandle::from_direct_handle_js_function(empty_function),
            true,
        );
        //
        // Setup descriptors array.
        //
        Map::ensure_descriptor_slack(self.isolate(), map, 2);
        let ro_attribs = DONT_ENUM | DONT_DELETE | READ_ONLY;
        let roc_attribs = DONT_ENUM | READ_ONLY;
        // Add length accessor.
        let mut d = Descriptor::accessor_constant(
            DirectHandle::from_handle_internalized_string(self.length_string()),
            DirectHandle::<Object, Handle<Object>>::from_handle_accessor_info(self.function_length_accessor()),
            roc_attribs,
        );
        map.append_descriptor(self.isolate(), d.p());
        // Add prototype accessor.
        let mut d = Descriptor::accessor_constant(
            DirectHandle::from_handle_internalized_string(self.prototype_string()),
            DirectHandle::<Object, Handle<Object>>::from_handle_accessor_info(self.function_prototype_accessor()),
            ro_attribs,
        );
        map.append_descriptor(self.isolate(), d.p());
        log!(self.isolate(), map_details(map.deref()));
        map
    }

    pub unsafe fn new_js_promise_without_hook(&self) -> Handle_2<JSPromise> {
        let promise = cast::<JSPromise, JSObject, _, Handle_2<JSPromise>>(self.new_js_object(
            DirectHandle::from_handle(self.isolate().promise_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let raw = promise.deref();
        raw.set_reactions_or_result(TaggedUnion::from_tagged_smi(Smi::zero()), WriteBarrierMode::SKIP_WRITE_BARRIER);
        raw.set_flags(JSPromiseFlags::new());
        // TODO(v8) remove once embedder data slots are always zero-initialized.
        init_embedder_fields(Tagged::from_tagged(promise.deref()), TaggedObject::from_tagged_impl(Smi::zero().base));
        // DCHECK_EQ(raw->get_embedder_field_count(), v8::Promise::EMBEDDER_FIELD_COUNT);
        promise
    }

    /// Creates a new JSPromise and runs the PromiseHook kInit event. If `parent`
    /// is non-null it is reported as the parent promise (e.g. for promise chains
    /// created via Promise.prototype.then); otherwise the parent is undefined.
    pub unsafe fn new_js_promise(&self, parent: DirectHandle<Object, Handle<Object>>) -> Handle_2<JSPromise> {
        let promise = self.new_js_promise_without_hook();
        let hook_parent: DirectHandle<Object, Handle<Object>> = if parent.is_null() {
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(self.undefined_value())
        } else {
            parent
        };
        self.isolate().run_all_promise_hooks(PromiseHookType::Init, DirectHandle::from_handle(promise), hook_parent);
        promise
    }

    pub unsafe fn create_promise_all_resolve_element_context(
        &self,
        capability: DirectHandle<PromiseCapability>,
    ) -> DirectHandle<Context> {
        let context = self.isolate().factory().new_builtin_context(
            DirectHandle::from_handle(self.isolate().native_context()),
            PromiseBuiltins::PROMISE_ALL_RESOLVE_ELEMENT_LENGTH as i32,
        );
        context.set_no_cell(
            PromiseBuiltins::PROMISE_ALL_RESOLVE_ELEMENT_REMAINING_SLOT as i32,
            TaggedObject::from_tagged_impl(Smi::from_int(1).base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        context.set_no_cell(
            PromiseBuiltins::PROMISE_ALL_RESOLVE_ELEMENT_CAPABILITY_SLOT as i32,
            TaggedObject::from_tagged_impl(capability.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        context.set_no_cell(
            PromiseBuiltins::PROMISE_ALL_RESOLVE_ELEMENT_VALUES_SLOT as i32,
            TaggedObject::from_tagged_impl(self.empty_fixed_array().deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        context
    }

    pub unsafe fn create_promise_resolving_functions_context(
        &self,
        promise: DirectHandle<JSPromise>,
    ) -> DirectHandle<Context> {
        let context = self.isolate().factory().new_builtin_context(
            DirectHandle::from_handle(self.isolate().native_context()),
            PromiseBuiltins::PROMISE_CONTEXT_LENGTH as i32,
        );
        context.set_no_cell(
            PromiseBuiltins::PROMISE_IF_NOT_RESOLVED_SLOT as i32,
            TaggedObject::from_tagged_impl(promise.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        context.set_no_cell(
            PromiseBuiltins::DEBUG_EVENT_SLOT as i32,
            TaggedObject::from_tagged_impl(self.false_value().deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        rt::dcheck!(PromiseBuiltins::PROMISE_CONTEXT_LENGTH as i32 == ContextField::MIN_CONTEXT_SLOTS as i32 + 2);
        context
    }

    pub unsafe fn create_promise_all_resolve_element_function(
        &self,
        context: DirectHandle<Context>,
        index: i32,
    ) -> DirectHandle<JSFunction> {
        let sfi = direct_handle_tagged::<SharedFunctionInfo, _, Handle_2<SharedFunctionInfo>>(
            self.isolate().heap_mut().promise_all_resolve_element_closure_shared_fun(),
            self.isolate(),
        );
        let function: DirectHandle<JSFunction> = {
            rt::local!(t = JSFunctionBuilder::construct(self.isolate(), sfi, context));
            <DirectHandle<JSFunction>>::from_handle(t.build())
        };
        function.set_raw_properties_or_hash(
            TaggedUnionSwissNameDictionary::from_tagged_smi(Smi::from_int(index)),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        function
    }

    pub unsafe fn create_promise_capability_object(
        &self,
        mut promise: DirectHandle<JSPromise>,
        mut resolve: DirectHandle<JSFunction>,
        mut reject: DirectHandle<JSFunction>,
    ) -> DirectHandle<PromiseCapability> {
        FactoryBase::<Self>::make_direct_handle::<
            PromiseCapability,
            { AllocationType::Young as u8 },
            Ptr<DirectHandle<JSFunction>>,
            JSPromise,
            JSFunction,
            Handle_2<JSFunction>,
            DirectHandle<JSFunction>,
        >(self, promise.p(), resolve.p(), reject.p())
    }

    pub unsafe fn can_allocate_in_read_only_space(&self) -> bool { self.allocator().can_allocate_in_read_only_space() }

    pub unsafe fn empty_string_root_is_initialized(&self) -> bool {
        *self.isolate().roots_table().index_mut(RootIndex::KemptyString) != NULL_ADDRESS
    }

    pub unsafe fn allocation_type_for_in_place_internalizable_string(&self) -> AllocationType {
        self.isolate().heap_mut().allocation_type_for_in_place_internalizable_strings()
    }

    /// For testing only. Creates a sloppy function without code.
    pub unsafe fn new_function_for_testing(&self, name: DirectHandle<String>) -> Handle_2<JSFunction> {
        let info = <DirectHandle<SharedFunctionInfo>>::from_handle(self.new_shared_function_info_for_builtin(
            MaybeDirectHandle::from_direct_handle(name),
            builtin::Illegal,
            0,
            DONT_ADAPT,
            FunctionKind::NormalFunction,
        ));
        info.set_language_mode(LanguageMode::Sloppy);
        rt::local!(
            t = JSFunctionBuilder::construct(
                self.isolate(),
                info,
                <DirectHandle<Context>>::from_handle_native_context(self.isolate().native_context())
            )
        );
        t.build()
    }
}

#[inline]
pub unsafe fn initialize_template(that: Tagged<TemplateInfo>, is_cacheable: bool) {
    that.set_template_info_flags(TemplateInfoFlags::new(0));
    that.set_serial_number(TemplateInfo::UNINITIALIZED_SERIAL_NUMBER as u32);
    that.set_is_cacheable(is_cacheable);
}

#[inline]
pub unsafe fn initialize_template_with_properties(
    that: Tagged<TemplateInfoWithProperties>,
    roots: ReadOnlyRoots,
    is_cacheable: bool,
) {
    initialize_template(Tagged::from_tagged(that), is_cacheable);
    that.set_number_of_properties(0);
    that.set_property_list(
        TaggedUnion::from_tagged_read_only(roots.undefined_value()),
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    that.set_property_accessors(
        TaggedUnion::from_tagged_read_only(roots.undefined_value()),
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
}

impl Factory {
    pub unsafe fn new_function_template_info(
        &self,
        length: i32,
        do_not_cache: bool,
    ) -> DirectHandle<FunctionTemplateInfo> {
        let obj = cast::<FunctionTemplateInfo, HeapObject, _, Tagged<FunctionTemplateInfo>>(
            self.allocate_raw_with_immortal_map(
                size_of::<FunctionTemplateInfo>() as i32,
                AllocationType::Old,
                Tagged::from_tagged_read_only(self.read_only_roots().function_template_info_map()),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        // Disallow GC until all fields of obj have acceptable types.
        let raw = obj;
        let roots = ReadOnlyRoots::from_isolate(self.isolate());
        initialize_template_with_properties(Tagged::from_tagged(raw), roots, !do_not_cache);
        raw.set_class_name(
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        raw.set_interface_name(
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        raw.set_signature(
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        raw.set_rare_data(
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            RELEASE_STORE,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        raw.set_shared_function_info(
            TaggedUnion::from_tagged_read_only(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        raw.set_cached_property_name(
            TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        raw.set_flag(FunctionTemplateInfoFlags::new(0), RELAXED_STORE);
        raw.set_undetectable(false);
        raw.set_needs_access_check(false);
        raw.set_accept_any_receiver(true);
        raw.set_exception_context(ExceptionContext::Unknown as u32);
        raw.set_length(length as i16);
        raw.set_instance_type(0);
        raw.init_callback(IsolateForSandbox::from_isolate(self.isolate()), NULL_ADDRESS);
        raw.set_callback_data(
            TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
            RELEASE_STORE,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        direct_handle_tagged(obj, self.isolate())
    }

    pub unsafe fn new_object_template_info(
        &self,
        constructor: DirectHandle<FunctionTemplateInfo>,
        do_not_cache: bool,
    ) -> DirectHandle<ObjectTemplateInfo> {
        let obj =
            cast::<ObjectTemplateInfo, HeapObject, _, Tagged<ObjectTemplateInfo>>(self.allocate_raw_with_immortal_map(
                size_of::<ObjectTemplateInfo>() as i32,
                AllocationType::Old,
                Tagged::from_tagged_read_only(self.read_only_roots().object_template_info_map()),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ));
        // Disallow GC until all fields of obj have acceptable types.
        let raw = obj;
        let roots = ReadOnlyRoots::from_isolate(self.isolate());
        initialize_template_with_properties(Tagged::from_tagged(raw), roots, !do_not_cache);
        if constructor.is_null() {
            raw.set_constructor(
                TaggedUnion::from_tagged_read_only(roots.undefined_value()),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        } else {
            raw.set_constructor(TaggedUnion::from_tagged(constructor.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        raw.set_data(ObjectTemplateInfoFlags::new(0));
        direct_handle_tagged(obj, self.isolate())
    }

    pub unsafe fn new_dictionary_template_info(
        &self,
        property_names: DirectHandle<FixedArray>,
    ) -> DirectHandle<DictionaryTemplateInfo> {
        let map = <DirectHandle<Map>>::from_handle(self.dictionary_template_info_map());
        let obj = cast::<DictionaryTemplateInfo, HeapObject, _, Tagged<DictionaryTemplateInfo>>(
            self.allocate_raw_with_immortal_map(
                size_of::<DictionaryTemplateInfo>() as i32,
                AllocationType::Old,
                map.deref(),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        initialize_template(Tagged::from_tagged(obj), true);
        obj.set_property_names(property_names.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        direct_handle_tagged(obj, self.isolate())
    }

    pub unsafe fn new_trusted_foreign(&self, addr: usize) -> Handle_2<TrustedForeign> {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        const { assert!(size_of::<TrustedForeign>() <= MAX_REGULAR_HEAP_OBJECT_SIZE as usize) };
        let map = self.trusted_foreign_map().deref();
        let foreign =
            trusted_cast::<TrustedForeign, HeapObject, _, Tagged<TrustedForeign>>(self.allocate_raw_with_immortal_map(
                map.instance_size(),
                AllocationType::Trusted,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ));
        foreign.set_foreign_address(addr);
        handle(foreign, self.isolate())
    }
}

impl JSFunctionBuilder {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        sfi: DirectHandle<SharedFunctionInfo>,
        context: DirectHandle<Context>,
    ) {
        self.m().isolate = isolate;
        self.m().sfi = sfi;
        self.m().context = context;
        self.m().maybe_map = MaybeDirectHandle::<Map>::new();
        self.m().maybe_feedback_cell = MaybeDirectHandle::<FeedbackCell>::new();
        self.m().maybe_code = MaybeDirectHandle::<Code>::new();
        self.m().allocation_type = AllocationType::Old;
    }

    pub unsafe fn build(&self) -> Handle_2<JSFunction> {
        let mut code = <DirectHandle<Code>>::new();
        if !self.maybe_code.to_handle(code.p()) {
            code = direct_handle_tagged::<Code, _, Handle_2<Code>>(self.sfi.get_code(self.isolate), self.isolate);
        }
        // Retain the code across the call to build_raw, because it allocates and can
        // trigger code to be flushed. Otherwise the SFI's compiled state and the
        // function's compiled state can diverge, and the call to post_instantiation
        // below can fail to initialize the feedback vector.
        let mut is_compiled_scope = self.sfi.is_compiled_scope_isolate(self.isolate);
        let result = self.build_raw(code);
        if matches!(code.kind(), CodeKind::BASELINE) {
            JSFunction::ensure_feedback_vector(self.isolate, DirectHandle::from_handle(result), is_compiled_scope.p());
        }
        Compiler::post_instantiation(self.isolate, DirectHandle::from_handle(result), is_compiled_scope.p());
        result
    }

    pub unsafe fn build_raw(&self, code: DirectHandle<Code>) -> Handle_2<JSFunction> {
        let isolate = self.isolate;
        let factory = self.isolate.factory();
        let mut map = <DirectHandle<Map>>::new();
        if !self.maybe_map.to_handle(map.p()) {
            // No specific map requested, use the default.
            map = direct_handle_tagged::<Map, _, Handle_2<Map>>(
                cast::<Map, Object, _, Tagged<Map>>(
                    self.context.native_context().get_no_cell(self.sfi.function_map_index()),
                ),
                self.isolate,
            );
        }
        // DCHECK(InstanceTypeChecker::is_js_function(*map));
        let mut many_closures_cell = false;
        // Allocation.
        let function = cast::<JSFunction, HeapObject, _, Tagged<JSFunction>>(factory.make(map, self.allocation_type));
        // Transition the feedback cell after allocating the JSFunction. This is so
        // that the leap-tiering-relevant one-to-many feedback cell mutation below
        // happens atomically with the closure count increase here, without the
        // object verifier potentially observing a many-closures cell with context
        // specialised code.
        let mut feedback_cell = <DirectHandle<FeedbackCell>>::new();
        let mut cell_transition = ClosureCountTransition::NoneToOne;
        if self.maybe_feedback_cell.to_handle(feedback_cell.p()) {
            // Track the newly-created closure.
            cell_transition = feedback_cell.increment_closure_count(self.isolate);
        } else {
            // Fall back to the many_closures_cell.
            feedback_cell = <DirectHandle<FeedbackCell>>::from_handle(self.isolate.factory().many_closures_cell());
            cell_transition = ClosureCountTransition::Many;
            many_closures_cell = true;
        }
        let mode: WriteBarrierMode = if matches!(self.allocation_type, AllocationType::Young) {
            WriteBarrierMode::SKIP_WRITE_BARRIER
        } else {
            WriteBarrierMode::UPDATE_WRITE_BARRIER
        };
        // Header initialization.
        function.initialize_properties(isolate);
        function.initialize_elements();
        function.set_shared(self.sfi.deref(), mode);
        function.set_context_release_store_tag(self.context.deref(), RELEASE_STORE, mode);
        function.set_raw_feedback_cell(feedback_cell.deref(), mode);
        if !many_closures_cell {
            // TODO(olivf, 42204201): Here we are explicitly not updating (only
            // potentially initializing) the code. Worst case the dispatch handle
            // still contains bytecode or compile_lazy and we'll tier on the next call.
            // Otoh, if we would update_code we would risk tiering down already
            // existing closures with optimized code installed.
            // DCHECK_NE(*feedback_cell, *isolate->factory()->many_closures_cell());
            // DCHECK_NE(feedback_cell->dispatch_handle(), NULL_JS_DISPATCH_HANDLE);
            let dispatch_handle = feedback_cell.dispatch_handle();
            let jdt = self.isolate.js_dispatch_table();
            let old_code = jdt.get_code(dispatch_handle);
            // TODO(olivf): We should go through the cases where this is still
            // needed and maybe find some alternative to initialize it correctly
            // from the beginning.
            if old_code.is_builtin() {
                jdt.set_code_keep_tiering_request(dispatch_handle, code.deref(), function.base, isolate, mode);
                function.set_dispatch_handle(dispatch_handle, mode);
            } else {
                // On a transition of a feedback cell from one closure to many, make
                // sure that the code on the feedback cell isn't native context
                // specialized, and if it was, eagerly re-optimize.
                if matches!(cell_transition, ClosureCountTransition::OneToMany) && old_code.is_context_specialized() {
                    jdt.set_code_keep_tiering_request(dispatch_handle, code.deref(), function.base, isolate, mode);
                    function.set_dispatch_handle(dispatch_handle, mode);
                    // DCHECK(old_code->kind() == CodeKind::MAGLEV || old_code->kind() == CodeKind::TURBOFAN_JS);
                    if !old_code.marked_for_deoptimization() {
                        function.request_optimization(isolate, old_code.kind(), ConcurrencyMode::Concurrent);
                    }
                } else {
                    function.set_dispatch_handle(dispatch_handle, mode);
                }
            }
        }
        let header_size: i32;
        if function.has_prototype_slot() {
            header_size = JSFunctionWithPrototype::HEADER_SIZE;
            function.set_prototype_or_initial_map(
                TaggedUnionMapJSReceiver::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).the_hole_value()),
                RELEASE_STORE,
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        } else {
            header_size = JSFunctionWithoutPrototype::HEADER_SIZE;
        }
        // DCHECK_EQ(JSObject::get_header_size(*map), header_size);
        // Potentially body initialization.
        factory.initialize_js_object_body(
            Tagged::from_tagged(function),
            map.deref(),
            header_size,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        let function_handle = handle::<_, Handle_2<JSFunction>>(function, self.isolate);
        // If the FeedbackCell doesn't have a dispatch handle, we need to allocate a
        // dispatch entry now. This should only be the case for functions using the
        // generic many_closures_cell (for example builtin functions), and only for
        // functions using certain kinds of code.
        if many_closures_cell {
            // We currently only expect to see these kinds of Code here. For BASELINE
            // code, we will allocate a FeedbackCell after building the JSFunction. See
            // JSFunctionBuilder::Build.
            // DCHECK(code->kind() == CodeKind::BUILTIN || code->kind() == CodeKind::JS_TO_WASM_FUNCTION || code->kind() ==
            //     CodeKind::BASELINE);
            // TODO(saelo): in the future, we probably want to use
            // code->parameter_count() here instead, but not all Code objects know
            // their parameter count yet.
            function_handle.clear_dispatch_handle();
            JSFunction::allocate_dispatch_handle(
                DirectHandle::from_handle(function_handle),
                isolate,
                self.sfi.internal_formal_parameter_count_with_receiver(),
                code,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            // DCHECK_NE(function_handle->dispatch_handle(), NULL_JS_DISPATCH_HANDLE);
        }
        function_handle
    }
}

impl Factory {
    pub unsafe fn new_hash_seed_wrapper(&self) -> Handle_2<HashSeedWrapper> {
        const { assert!(size_of::<HashSeedWrapper>() <= MAX_REGULAR_HEAP_OBJECT_SIZE as usize) };
        let map = Tagged::from_tagged_read_only(self.read_only_roots().hash_seed_wrapper_map());
        let data_offset: usize = offset_of!(HashSeedWrapper, data);
        const { assert!(offset_of!(HashSeedWrapper, data) == 4 || offset_of!(HashSeedWrapper, data) == 8) };
        let alignment: AllocationAlignment =
            if data_offset == 4 { AllocationAlignment::DoubleUnaligned } else { AllocationAlignment::DoubleAligned };
        let result = self.allocate_raw_with_immortal_map(
            size_of::<HashSeedWrapper>() as i32,
            AllocationType::ReadOnly,
            map,
            alignment,
            AllocationHint::new(),
        );
        handle(cast::<HashSeedWrapper, HeapObject, _, Tagged<HashSeedWrapper>>(result), self.isolate())
    }

    pub unsafe fn new_js_dispatch_handle(
        &self,
        parameter_count: u16,
        code: DirectHandle<Code>,
        space: Ptr<ExternalEntityTableSpace<JSDispatchEntry, 536870912>>,
    ) -> JSDispatchHandle {
        let gc_interval = self.isolate().heap_mut().dispatch_table_gc_interval();
        if gc_interval > 0 {
            if self.isolate().heap_mut().increment_dispatch_table_allocations() % gc_interval == 0 {
                self.isolate().heap_mut().collect_all_garbage(
                    GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
                    GarbageCollectionReason::Testing,
                    NO_GC_CALLBACK_FLAGS,
                    PerformHeapLimitCheck::new(true),
                );
            }
        }
        FactoryBase::<Self>::new_js_dispatch_handle(self, parameter_count, code, space)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/factory.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
