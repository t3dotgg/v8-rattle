// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/factory-inl.h, src/heap/factory.cc, src/heap/factory.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::{v8_isolate, v8_promise};
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_exception::ExceptionContext;
use crate::include::v8_internal::{ExternalPointerTag, NULL_ADDRESS};
use crate::include::v8_local_handle::{MaybeLocal, New};
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just_move};
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalOneByteStringResourceVtable, ExternalStringResource,
    ExternalStringResourceBase, ExternalStringResourceBaseVtable, ExternalStringResourceVtable,
};
use crate::include::v8_promise::PromiseHookType;
use crate::lib::array::array;
use crate::lib::bit::bit_ceil;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{UniquePtrBackingStore_2, UniquePtrU16ArrayU16, UniquePtrU8ArrayU8, make_shared_2, shared_ptr};
use crate::lib::optional::{OptionalSmi, optional};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::opaque::{
    AdaptArgumentsTag, ClearFreedMemoryModeTag, HasGuardRegionsTag, HeapObjectSizeTag, InitializedFlagTag,
    JSDispatchHandleAliasTag, PerformHeapLimitCheckTag, ResizableFlagTag, SharedFlagTag,
};
use crate::src::base::atomicops::{relaxed_load_i16, relaxed_memcpy, relaxed_store_i16};
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_22, BIT_FIELD_SHIFT_27, BIT_FIELD_SHIFT_29, BitFieldBool0U32, BitFieldBool0U8,
    BitFieldBool22, BitFieldBool27, BitFieldI32_0_10, BitFieldI32_29, BitFieldPromise, BitFieldSuspend,
    BitFieldU32_2_30,
};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{
    check, check_implies, check_le, check_le_2, check_not_null, cmp_eq_impl_i32_usize, cmp_le_impl_i32,
    cmp_ne_impl_usize_i32, fatal_no_security_impact, unreachable, v8_fatal,
};
use crate::src::base::macros::{Use, use_2};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{
    ConstVector, Vector, one_byte_vector_with_length, static_one_byte_vector, vector_of_initializer_list,
};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_promise::PromiseBuiltins;
use crate::src::builtins::constants_table_builder::BuiltinsConstantsTableBuilder;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::compiler::Compiler;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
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
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::copies::base::logging::cmp_ne_impl_i32_2;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfilerData;
use crate::src::execution::isolate::{Isolate, SaveAndSwitchContext, throw_new_error_3, throw_new_error_4};
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::{ErrorUtils, FrameSkipMode, MessageLocation, StackTraceCollection};
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleByteArrayFixedInt32Array, DirectHandleByteArrayFixedUInt32Array, DirectHandleHeapNumber,
    DirectHandleJSFunction, DirectHandleNullJSPrototype, DirectHandleScript, DirectHandleWasmImportData, Handle,
    HandleHeapNumber, HandleInterpreterData, HandleScope, direct_handle_tagged, handle, handle_local_isolate,
    handle_ptr, indirect_handle_with_isolate, unchecked_cast,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle, MaybeHandle, MaybeHandleBytecodeArray, MaybeObjectDirectHandle, NULL_MAYBE_HANDLE,
};
use crate::src::heap::allocation_result::AllocationOrigin;
use crate::src::heap::factory_base::{FactoryBase, NUMBER_TO_STRING_BUFFER_SIZE, NewCodeOptions, NumberCacheMode};
use crate::src::heap::heap::{CopyOrMoveRangeImpl, GCFlag, Heap, HeapCopyRangeClosure, HeapCopyRangeClosure_2};
use crate::src::heap::heap_allocator::{AllocationRetryMode, HeapAllocator};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking_progress_tracker::MarkingProgressTracker;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::ic::handler_configuration::{LoadHandler, StoreHandler};
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::logging::log::{V8FileLogger, log};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::{casting, ordered_hash_table};
use crate::src::objects::allocation_site::{AllocationSite, AllocationSiteCache};
use crate::src::objects::api_callbacks::{
    AccessCheckInfo, AccessorInfo, AccessorInfoFlags, InterceptorInfo, InterceptorInfoFlags,
};
use crate::src::objects::arguments::AliasedArgumentsEntry;
use crate::src::objects::backing_store::{BackingStore, WasmMemoryFlag};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::call_site_info::CallSiteInfo;
use crate::src::objects::casting::{
    cast, trusted_cast, unchecked_cast_2, unchecked_cast_heap_object, unchecked_cast_union_2,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot, New_2};
use crate::src::objects::contexts::{
    Context, ContextCell, ContextCellState, ContextField, NativeContext, Objects_2, ScriptContextTable,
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
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata, FeedbackVector};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{
    ArrayList, DEFAULT_MODE, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase,
    TaggedArrayBaseTrustedFixedArray, TaggedArrayBaseWeakArrayList, TrustedFixedArray, TrustedWeakFixedArray,
    WeakArrayList, WeakFixedArray,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, SetLength, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{
    ByteArray, FixedDoubleArray, FixedIntegerArrayBase, MAX_LENGTH, PrimitiveArrayBase, TrustedByteArray,
};
use crate::src::objects::foreign::{Foreign, TrustedForeign};
use crate::src::objects::function_kind::{
    FunctionKind, is_async_generator_function, is_module_with_top_level_await, is_resumable_function,
};
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::{HashTable, ObjectHashTable, ObjectHashTableShape, RegisteredSymbolTable};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, is_internalized_string_heap_object, is_sliced_string_heap_object,
    is_string_heap_object, is_thin_string_heap_object,
};
use crate::src::objects::hole::{Hole, TheHole};
use crate::src::objects::instance_type::{
    InstanceType, is_internalized_string_map, is_js_api_object, is_js_object, is_js_receiver, is_one_byte_string_map,
    is_shared_string,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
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
    RegExpDataWrapper,
};
use crate::src::objects::literal_objects::{ObjectBoilerplateDescription, PrototypeSharedClosureInfo};
use crate::src::objects::managed::{CppGCManagedBase, TrustedManaged};
use crate::src::objects::map::{ExtendedMap, Map, MapBits1, MapBits2, MapBits3, extended_map_size_for_kind};
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::microtask::{CallableTask, CallbackTask};
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace, Module, ModuleStatus};
use crate::src::objects::name::{HashFieldType, Name, PrivateSymbolKind, Symbol, SymbolFlags, is_unique_name_name};
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::objects::{
    Object, SharedObjectConditionalSafePublishGuard, TransitionKindFlag, VARIABLE_SIZE_SENTINEL, WriteBarrierMode,
    is_callable_heap_object, is_constructor_heap_object,
};
use crate::src::objects::oddball::{Boolean, Null, Undefined};
use crate::src::objects::ordered_hash_table::{
    DataTableSizeFor, Initialize, OrderedHashMap, OrderedHashSet, PaddingOffset, SmallOrderedHashMap,
    SmallOrderedHashSet, SmallOrderedHashTable, SmallOrderedHashTableImpl, SmallOrderedNameDictionary,
};
use crate::src::objects::pod_array::PodArrayI32;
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
use crate::src::objects::slots::{SLOT_DATA_SIZE_U32, memset_tagged_slot_base};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{SourceTextModule, SourceTextModuleFlags, SourceTextModuleInfo};
use crate::src::objects::string::{
    Construct, ExternalOneByteString, ExternalString, ExternalStringResourceWrapper, ExternalTwoByteString,
    FlatContent, GetChars, InternalizedString, PrepareForInsertion, SeqOneByteString, SeqSubStringKeyVtable,
    SeqTwoByteString, SharedStringAccessGuardIfNeeded, SlicedString, String, ThinString,
};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::struct_::{ForInEnumeratorHolder, Tuple2};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged::{
    Tagged, TaggedArrayListUnion, TaggedCellUnion, TaggedCoverageInfo, TaggedFunctionTemplateInfoUndefined,
    TaggedFunctionTemplateRareData, TaggedHeapObject, TaggedJSObjectOrUndefined, TaggedJSPromise, TaggedJSPrototype,
    TaggedJSReceiver, TaggedMapReadOnly, TaggedMaybeObject, TaggedNullUnion, TaggedObject,
    TaggedSharedFunctionInfoScript, TaggedSharedFunctionInfoUndefined, TaggedSmi, TaggedSmiUnionCell,
    TaggedSmiUnionMapTransitionArray, TaggedSourceTextModuleUnion, TaggedStackTraceInfo, TaggedStringUnion,
    TaggedTheHoleUnionJSObject, TaggedUndefinedUnionJSReceiver, TaggedUnion, TaggedWasmCustomMapWrapper, make_weak,
};
use crate::src::objects::tagged_field::{TaggedField, TaggedMemberString};
use crate::src::objects::templates::{
    DictionaryTemplateInfo, FunctionTemplateInfo, FunctionTemplateInfoFlags, ObjectTemplateInfo,
    ObjectTemplateInfoFlags, TemplateInfo, TemplateInfoFlags, TemplateInfoWithProperties,
};
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::turbofan_types::{
    TurbofanBitsetType, TurbofanHeapConstantType, TurbofanOtherNumberConstantType, TurbofanRangeType, TurbofanType,
    TurbofanTypeHighBits, TurbofanTypeLowBits, TurbofanUnionType,
};
use crate::src::objects::turboshaft_types::{
    TurboshaftFloat64RangeType, TurboshaftFloat64SetType, TurboshaftFloat64Type, TurboshaftFloatSpecialValues,
    TurboshaftWord32RangeType, TurboshaftWord32SetType, TurboshaftWord64RangeType, TurboshaftWord64SetType,
};
use crate::src::objects::union::{
    Union, UnionBytecodeArray, UnionHeapNumberBigInt, UnionHeapNumberFixedArray, UnionHeapNumberSourceTextModule,
    UnionHeapObject, UnionJSFunctionJSBoundFunction, UnionJSFunctionSharedFunctionInfo, UnionMapTheHole,
    UnionPromiseReaction, UnionSwissNameDictionary,
};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable};
use crate::src::sandbox::external_entity_table::ExternalEntityTableSpace;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::sandbox::js_dispatch_table::{JSDispatchEntry, JSDispatchTable};
use crate::src::strings::string_hasher::StringHasher;
use crate::src::strings::unicode::{UnicodeConfig, Utf8Variant};
use crate::src::strings::unicode_decoder::{
    DecoderTraitsStrictUtf8Decoder, DecoderTraitsUtf8Decoder, DecoderTraitsWtf8Decoder, StrictUtf8Decoder, Utf8Decoder,
    Utf8DecoderBase, Wtf8Decoder,
};
use crate::src::utils::memcopy::{CopyChars, copy_chars_u16_u16, copy_chars_u16_u8, copy_chars_u8_u8, mem_copy};
use crate::src::utils::utils::{BytecodeOffset, CompareCharsEqual};
use crate::src::wasm::module_instantiate::{PrecreateExternal, Promise, Suspend, initialize_element_segment};
use crate::src::wasm::stacks::StackMemory;
use crate::src::wasm::struct_types::{ArrayType, StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalTypeIndex, CanonicalValueType, RefTypeKind, ValueType, WASM_BOTTOM,
};
use crate::src::wasm::wasm_code_pointer_table::{WasmCodePointerTable, get_process_wide_wasm_code_pointer_table};
use crate::src::wasm::wasm_constants::MINIMUM_SUPERTYPE_ARRAY_SIZE;
use crate::src::wasm::wasm_objects::{
    NewOrExistingEntry, OnResume, PROTECTED_FIELD_OFFSETS, TAGGED_FIELD_OFFSETS, WasmArray, WasmCapiFunctionData,
    WasmContinuationObject, WasmCustomMap, WasmDispatchTable, WasmDispatchTableData, WasmDispatchTableForImports,
    WasmExportedFunctionData, WasmFastApiCallData, WasmFuncRef, WasmFunctionData, WasmImportData, WasmInternalFunction,
    WasmResumeData, WasmStackObject, WasmStruct, WasmSuspenderObject, WasmTrustedInstanceData, WasmTypeInfo,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::zone::zone_containers::ZoneVector;
use crate::third_party::utf8_decoder::generalized_utf8_decoder::GeneralizedUtf8DfaDecoder;
use crate::third_party::utf8_decoder::utf8_decoder::Utf8DfaDecoder;
use rt::offset_of;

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
    pub isolate: *mut Isolate,
    pub sfi: DirectHandle<SharedFunctionInfo>,
    pub context: DirectHandle<Context>,
    pub maybe_map: MaybeDirectHandle<Map>,
    pub maybe_feedback_cell: MaybeDirectHandle<FeedbackCell>,
    pub maybe_code: MaybeDirectHandle<Code>,
    pub allocation_type: AllocationType,
}

impl JSFunctionBuilder {
    #[inline]
    pub unsafe fn set_map(this: *mut Self, v: DirectHandle<Map>) -> *mut Self {
        (*this).maybe_map = MaybeDirectHandle::<Map>::from_direct_handle(v);
        this
    }

    #[inline]
    pub unsafe fn set_allocation_type(this: *mut Self, v: AllocationType) -> *mut Self {
        (*this).allocation_type = v;
        this
    }

    #[inline]
    pub unsafe fn set_feedback_cell(this: *mut Self, v: DirectHandle<FeedbackCell>) -> *mut Self {
        (*this).maybe_feedback_cell = MaybeDirectHandle::<FeedbackCell>::from_direct_handle(v);
        this
    }

    /// Explicitly sets the initial Code object installed into the
    /// JSDispatchTable instead of querying SharedFunctionInfo::get_code.
    #[inline]
    pub unsafe fn set_code(this: *mut Self, v: DirectHandle<Code>) -> *mut Self {
        (*this).maybe_code = MaybeDirectHandle::<Code>::from_direct_handle(v);
        this
    }
}

/// Allows creation of InstructionStream objects. It provides two build
/// methods, one of which tries to gracefully handle allocation failure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeBuilder {
    pub isolate: *mut Isolate,
    pub local_isolate: *mut LocalIsolate,
    pub code_desc: *const CodeDesc,
    pub kind: CodeKind,
    pub self_reference: MaybeHandle<Object>,
    pub builtin: Builtin,
    pub inlined_bytecode_size: u32,
    pub osr_offset: BytecodeOffset,
    pub bytecode_offset_table: MaybeHandle<TrustedByteArray>,
    pub source_position_table: MaybeHandle<TrustedByteArray>,
    pub deoptimization_data: MaybeHandle<DeoptimizationData>,
    pub interpreter_data: MaybeHandleBytecodeArray,
    pub profiler_data: *mut BasicBlockProfilerData,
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
    pub unsafe fn set_self_reference(this: *mut Self, self_reference: Handle<Object>) -> *mut Self {
        (*this).self_reference = MaybeHandle::<Object>::from_handle::<Object>(self_reference);
        this
    }

    #[inline]
    pub unsafe fn set_builtin(this: *mut Self, builtin: Builtin) -> *mut Self {
        (*this).builtin = builtin;
        this
    }

    #[inline]
    pub unsafe fn set_inlined_bytecode_size(this: *mut Self, size: u32) -> *mut Self {
        (*this).inlined_bytecode_size = size;
        this
    }

    #[inline]
    pub unsafe fn set_osr_offset(this: *mut Self, offset: BytecodeOffset) -> *mut Self {
        (*this).osr_offset = offset;
        this
    }

    #[inline]
    pub unsafe fn set_source_position_table(this: *mut Self, table: Handle<TrustedByteArray>) -> *mut Self {
        (*this).source_position_table = MaybeHandle::<TrustedByteArray>::from_handle::<TrustedByteArray>(table);
        this
    }

    #[inline]
    pub unsafe fn set_bytecode_offset_table(this: *mut Self, table: Handle<TrustedByteArray>) -> *mut Self {
        (*this).bytecode_offset_table = MaybeHandle::<TrustedByteArray>::from_handle::<TrustedByteArray>(table);
        this
    }

    #[inline]
    pub unsafe fn set_deoptimization_data(this: *mut Self, deopt_data: Handle<DeoptimizationData>) -> *mut Self {
        (*this).deoptimization_data = MaybeHandle::<DeoptimizationData>::from_handle::<DeoptimizationData>(deopt_data);
        this
    }

    #[inline]
    pub unsafe fn set_is_context_specialized(this: *mut Self) -> *mut Self {
        (*this).is_context_specialized = true;
        this
    }

    #[inline]
    pub unsafe fn set_is_turbofanned(this: *mut Self) -> *mut Self {
        (*this).is_turbofanned = true;
        this
    }

    #[inline]
    pub unsafe fn set_stack_slots(this: *mut Self, stack_slots: i32) -> *mut Self {
        (*this).stack_slots = stack_slots as u32;
        this
    }

    #[inline]
    pub unsafe fn set_parameter_count(this: *mut Self, parameter_count: u16) -> *mut Self {
        (*this).parameter_count = parameter_count;
        this
    }

    #[inline]
    pub unsafe fn set_profiler_data(this: *mut Self, profiler_data: *mut BasicBlockProfilerData) -> *mut Self {
        (*this).profiler_data = profiler_data;
        this
    }
}

impl Factory {
    #[inline]
    pub unsafe fn new_string_from_utf8_u8(
        this: *mut Self,
        str_: ConstVector<u8>,
        utf8_variant: Utf8Variant,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        Self::new_string_from_utf8_u8_unicode_config(this, str_, UnicodeConfig::new(utf8_variant), allocation)
    }

    #[inline]
    pub unsafe fn new_map_with_meta_map(
        this: *mut Self,
        meta_map: DirectHandle<Map>,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle<Map> {
        Self::new_map_with_meta_map_i32(
            this,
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
        this: *mut Self,
        capacity: i32,
        mut elements_kind: ElementsKind,
        allocation: AllocationType,
    ) -> Handle<JSArray> {
        if capacity != 0 {
            elements_kind = get_holey_elements_kind(elements_kind);
        }
        Self::new_js_array_elements_kind(
            this,
            elements_kind,
            0,
            capacity as u32,
            ArrayStorageAllocationMode::INITIALIZE_ARRAY_ELEMENTS_WITH_HOLE,
            allocation,
        )
    }

    #[inline]
    pub unsafe fn new_error_js_function_js_function(
        this: *mut Self,
        constructor: DirectHandle<JSFunction>,
        template_index: MessageTemplate,
    ) -> DirectHandle<JSObject> {
        DirectHandle::<JSObject>::from_handle(Self::new_error_js_function_with_args(
            this,
            constructor,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::new()),
        ))
    }

    #[inline]
    pub unsafe fn new_error_js_function<Args0: Copy, T: Copy>(
        this: *mut Self,
        constructor: DirectHandle<JSFunction>,
        template_index: MessageTemplate,
        args: Args0,
    ) -> DirectHandle<JSObject>
    where
        DirectHandle<Object>: New<Args0, T>,
    {
        DirectHandle::<JSObject>::from_handle(Self::new_error_js_function_with_args(
            this,
            constructor,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[<DirectHandle<Object> as New<Args0, T>>::new(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size: 1,
            }),
        ))
    }

    #[inline]
    pub unsafe fn new_error_with_args<Args0: Copy, T: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Args0,
    ) -> Handle<JSObject>
    where
        DirectHandle<Object>: New<Args0, T>,
    {
        Self::new_error_with_args_object(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[<DirectHandle<Object> as New<Args0, T>>::new(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_args<T: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<T>,
    ) -> Handle<JSObject>
    where
        DirectHandle<Object>: New<DirectHandle<T>, T>,
    {
        Self::new_range_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[<DirectHandle<Object> as New<DirectHandle<T>, T>>::new(args)]
                    as *const [DirectHandle<Object>; 1] as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_args_handle_direct_handle<T: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<InternalizedString>,
        args_3: DirectHandle<T>,
    ) -> Handle<JSObject>
    where
        DirectHandle<Object>: New<DirectHandle<T>, T>,
    {
        Self::new_range_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_handle_internalized_string(args),
                    <DirectHandle<Object> as New<DirectHandle<T>, T>>::new(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_args_handle<Args1: Copy, T: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String>,
        args_3: Args1,
    ) -> Handle<JSObject>
    where
        DirectHandle<Object>: New<Args1, T>,
    {
        Self::new_range_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_handle_string(args),
                    <DirectHandle<Object> as New<Args1, T>>::new(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_reference_error_with_args<Args0: Copy, T: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Args0,
    ) -> Handle<JSObject>
    where
        DirectHandle<Object>: New<Args0, T>,
    {
        Self::new_reference_error_with_args_object(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[<DirectHandle<Object> as New<Args0, T>>::new(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args<Args0: Copy, T: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Args0,
    ) -> Handle<JSObject>
    where
        DirectHandle<Object>: New<Args0, T>,
    {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[<DirectHandle<Object> as New<Args0, T>>::new(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args<Args0: Copy, Args1: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Args0,
        args_3: Args1,
    ) -> Handle<JSObject>
    where
        DirectHandle<Object>: New<Args0, T> + New<Args1, U>,
    {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    <DirectHandle<Object> as New<Args0, T>>::new(args),
                    <DirectHandle<Object> as New<Args1, U>>::new(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_object_direct_handle<T: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<T>,
        args_3: DirectHandle<Object>,
    ) -> Handle<JSObject>
    where
        DirectHandle<Object>: New<DirectHandle<T>, T>,
    {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[<DirectHandle<Object> as New<DirectHandle<T>, T>>::new(args), args_3]
                    as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_and_args<T: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<Name>,
        args_3: Handle<String>,
        args_4: DirectHandle<T>,
    ) -> Handle<JSObject>
    where
        DirectHandle<Object>: New<DirectHandle<T>, T>,
    {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_direct_handle_name(args),
                    DirectHandle::<Object>::from_handle_string(args_3),
                    <DirectHandle<Object> as New<DirectHandle<T>, T>>::new(args_4),
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_direct_handle<T: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<Object>,
        args_3: DirectHandle<T>,
    ) -> Handle<JSObject>
    where
        DirectHandle<Object>: New<DirectHandle<T>, T>,
    {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[args, <DirectHandle<Object> as New<DirectHandle<T>, T>>::new(args_3)]
                    as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_string<Args1: Copy, T: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String>,
        args_3: Args1,
    ) -> Handle<JSObject>
    where
        DirectHandle<Object>: New<Args1, T>,
    {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_handle_string(args),
                    <DirectHandle<Object> as New<Args1, T>>::new(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn internalize_string_direct_handle<T: Copy>(
        this: *mut Self,
        string: DirectHandle<T>,
    ) -> DirectHandle<String>
    where
        DirectHandle<String>: New<DirectHandle<T>, T>,
    {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if is_internalized_string_heap_object(string.deref().base) {
            return <DirectHandle<String> as New<DirectHandle<T>, T>>::new(string);
        }
        DirectHandle::from_direct_handle_internalized_string(StringTable::lookup_string(
            Isolate::string_table(Self::isolate(this)),
            Self::isolate(this),
            <DirectHandle<String> as New<DirectHandle<T>, T>>::new(string),
        ))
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
    pub unsafe fn new_string_from_static_chars<const N: usize>(
        this: *mut Self,
        str_: *const [i8; N],
        allocation: AllocationType,
    ) -> Handle<String> {
        FactoryBase::<Self>::new_string_from_one_byte(
            this as *mut FactoryBase<Self>,
            static_one_byte_vector::<N>(str_),
            allocation,
        )
        .to_handle_checked()
    }

    /// Foreign objects are allocated in old space when allocated by the
    /// bootstrapper.
    pub unsafe fn new_foreign<const TAG: u16>(
        this: *mut Self,
        addr: usize,
        allocation_type: AllocationType,
    ) -> Handle<Foreign> {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map = FactoryBase::<Self>::foreign_map::<Isolate>(this as *mut FactoryBase<Self>).deref();
        let foreign = cast::<TaggedHeapObject, Tagged<Foreign>, Foreign, HeapObject>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                Map::instance_size(map.arrow()),
                allocation_type,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        Foreign::init_foreign_address::<TAG>(
            foreign.arrow(),
            IsolateForSandbox::new::<Isolate>(Self::isolate(this)),
            addr,
        );
        handle::<Tagged<Foreign>, Foreign>(foreign, Self::isolate(this))
    }

    pub unsafe fn allocate_small_ordered_hash_table<T: Copy>(
        this: *mut Self,
        map: DirectHandle<Map>,
        mut capacity: i32,
        allocation: AllocationType,
    ) -> Handle<T>
    where
        SmallOrderedHashTableImpl<T>: DataTableSizeFor + PaddingOffset + Initialize,
    {
        // Capacity must be a power of two, since we depend on being able
        // to divide and multiple by 2 (LOAD_FACTOR) to derive capacity
        // from number of buckets. If we decide to change LOAD_FACTOR
        // to something other than 2, capacity should be stored as another
        // field of this object.
        capacity = bit_ceil::<u32>(SmallOrderedHashTable::MIN_CAPACITY.max(capacity) as u32) as i32;
        capacity = capacity.min(SmallOrderedHashTable::MAX_CAPACITY);
        let size = SmallOrderedHashTableImpl::<T>::size_for(capacity);
        let result = FactoryBase::<Self>::allocate_raw_with_immortal_map(
            this as *mut FactoryBase<Self>,
            size,
            allocation,
            map.deref(),
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let table =
            Handle::<T>::with_object(cast::<TaggedHeapObject, Tagged<T>, T, HeapObject>(result), Self::isolate(this));
        <SmallOrderedHashTableImpl<T> as Initialize>::initialize(
            table.arrow().arrow() as *mut SmallOrderedHashTableImpl<T>,
            Self::isolate(this),
            capacity,
        );
        table
    }

    pub unsafe fn internalize_sub_string_direct_handle<SeqString: Copy, T: Copy>(
        this: *mut Self,
        string: DirectHandle<SeqString>,
        from: u32,
        length: u32,
    ) -> Handle<String>
    where
        SeqSubStringKeyVtable<SeqString>: Construct<SeqString> + PrepareForInsertion,
        *const u8: CompareCharsEqual<T>,
        *const u16: CompareCharsEqual<T>,
        SeqString: GetChars<T>,
    {
        // Callers should handle the empty and one-char case themselves.
        rt::local!(
            SeqSubStringKeyVtable<SeqString>,
            key = <SeqSubStringKeyVtable<SeqString> as Construct<SeqString>>::construct(
                Self::isolate(this),
                string,
                from as i32,
                length as i32
            )
        );
        Handle::from_handle::<InternalizedString>(FactoryBase::<Self>::internalize_string_with_key::<
            SeqSubStringKeyVtable<SeqString>,
            Isolate,
            T,
        >(this as *mut FactoryBase<Self>, key))
    }

    pub unsafe fn internalize_sub_string<SeqString: Copy, T: Copy>(
        this: *mut Self,
        string: Handle<SeqString>,
        from: u32,
        length: u32,
    ) -> Handle<String>
    where
        SeqSubStringKeyVtable<SeqString>: Construct<SeqString> + PrepareForInsertion,
        *const u8: CompareCharsEqual<T>,
        *const u16: CompareCharsEqual<T>,
        SeqString: GetChars<T>,
    {
        // Callers should handle the empty and one-char case themselves.
        rt::local!(
            SeqSubStringKeyVtable<SeqString>,
            key = <SeqSubStringKeyVtable<SeqString> as Construct<SeqString>>::construct(
                Self::isolate(this),
                DirectHandle::<SeqString>::from_handle(string),
                from as i32,
                length as i32
            )
        );
        Handle::from_handle::<InternalizedString>(FactoryBase::<Self>::internalize_string_with_key::<
            SeqSubStringKeyVtable<SeqString>,
            Isolate,
            T,
        >(this as *mut FactoryBase<Self>, key))
    }

    /// Creates an internalized copy of an external string. |string| must be
    /// of type StringClass.
    pub unsafe fn internalize_external_string<StringClass: Copy>(
        this: *mut Self,
        string: DirectHandle<String>,
    ) -> DirectHandle<InternalizedString> {
        let map = FactoryBase::<Self>::get_in_place_internalized_string_map::<Isolate>(
            this as *mut FactoryBase<Self>,
            HeapObject::map(string.arrow().arrow().arrow() as *const HeapObject),
        )
        .to_handle_checked();
        let external_string = cast::<TaggedHeapObject, Tagged<StringClass>, StringClass, HeapObject>(Self::make(
            this,
            map,
            AllocationType::Old,
        ));
        ExternalString::init_pointer_table_fields(external_string.arrow() as *mut ExternalString, Self::isolate(this));
        let cast_string = cast::<Tagged<String>, Tagged<StringClass>, StringClass, String>(string.deref());
        String::set_length(
            external_string.arrow() as *mut String,
            String::length(cast_string.arrow() as *const String),
        );
        Name::set_raw_hash_field(
            external_string.arrow() as *mut Name,
            Name::raw_hash_field(cast_string.arrow() as *const Name),
        );
        Heap::register_external_string(
            Isolate::heap(Self::isolate(this)),
            <Tagged<String>>::from_tagged::<StringClass>(external_string),
        );
        direct_handle_tagged::<Tagged<InternalizedString>, InternalizedString>(
            cast::<Tagged<StringClass>, Tagged<InternalizedString>, InternalizedString, StringClass>(external_string),
            Self::isolate(this),
        )
    }

    // ------

    /// MetaMapProviderFunc is supposed to be a function returning Tagged<Map>.
    /// For example,  std::function<Tagged<Map>()>.
    #[inline(always)]
    pub unsafe fn new_map_impl<T: Copy>(
        this: *mut Self,
        meta_map_provider: *mut T,
        map_size: i32,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle<Map>
    where
        T: Call_2,
    {
        let result = HeapAllocator::allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
            Self::allocator(this),
            map_size,
            allocation_type,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let roots = ReadOnlyRoots::from_isolate(Self::isolate(this));
        HeapObject::set_map_after_allocation::<Isolate>(
            result.arrow(),
            Self::isolate(this),
            <T as Call_2>::call(meta_map_provider),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        check_implies!(is_js_receiver(type_), V8HeapCompressionSchemeImpl::<MainCage>::compress_object(result.base.ptr()) > crate::static_roots::NonJsReceiverMapLimit, c"InstanceTypeChecker::IsJSReceiver(type) implies V8HeapCompressionScheme::CompressObject(result.ptr()) > InstanceTypeChecker::kNonJsReceiverMapLimit");
        StatsCounter::increment(Counters::maps_created(Isolate::counters(Self::isolate(this))), 1);
        handle::<Tagged<Map>, Map>(
            Self::initialize_map(
                this,
                cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(result),
                type_,
                instance_size,
                elements_kind,
                inobject_properties,
                roots,
                false,
            ),
            Self::isolate(this),
        )
    }

    pub unsafe fn copy_array_with_map<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        src: DirectHandle<T>,
        map: DirectHandle<Map>,
        allocation: AllocationType,
    ) -> Handle<T>
    where
        V: New_2,
        T: Objects_2<U>,
        *mut Heap: CopyOrMoveRangeImpl<V, HeapCopyRangeClosure<V>, HeapCopyRangeClosure_2<V>>,
    {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            src.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let new_object = FactoryBase::<Self>::allocate_raw_fixed_array(this as *mut FactoryBase<Self>, len, allocation);
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        HeapObject::set_map_after_allocation::<Isolate>(
            new_object.arrow(),
            Self::isolate(this),
            map.deref(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let result = cast::<TaggedHeapObject, Tagged<T>, T, HeapObject>(new_object);
        initialize_length::<T, FixedArrayBase>(result, len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::get_write_barrier_mode(&raw mut mode, result.arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        <TaggedArrayBase<T, U>>::copy_elements::<V>(
            Self::isolate(this),
            result,
            0,
            src.deref(),
            0,
            len,
            WriteBarrierModeScope::deref(&raw mut mode),
        );
        handle::<Tagged<T>, T>(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn new_error_js_function_string(
        this: *mut Self,
        constructor: DirectHandle<JSFunction>,
        template_index: MessageTemplate,
        args: Handle<String>,
    ) -> DirectHandle<JSObject> {
        DirectHandle::<JSObject>::from_handle(Self::new_error_js_function_with_args(
            this,
            constructor,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_string(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size: 1,
            }),
        ))
    }

    #[inline]
    pub unsafe fn shadow_realm_new_type_error_copy(
        this: *mut Self,
        original: DirectHandle<Object>,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
    ) -> DirectHandle<JSObject> {
        Self::shadow_realm_new_type_error_copy_object(
            this,
            original,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_direct_handle(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_error(this: *mut Self, template_index: MessageTemplate) -> Handle<JSObject> {
        Self::new_error_with_args_object(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::new()),
        )
    }

    #[inline]
    pub unsafe fn new_error_with_args_string(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String>,
        args_3: Handle<String>,
    ) -> Handle<JSObject> {
        Self::new_error_with_args_object(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_handle_string(args),
                    DirectHandle::<Object>::from_handle_string(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_eval_error(this: *mut Self, template_index: MessageTemplate) -> Handle<JSObject> {
        Self::new_eval_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::new()),
        )
    }

    #[inline]
    pub unsafe fn new_eval_error_with_args_object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<Object>,
    ) -> Handle<JSObject> {
        Self::new_eval_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_eval_error_with_args_string(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String>,
    ) -> Handle<JSObject> {
        Self::new_eval_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_string(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_range_error(this: *mut Self, template_index: MessageTemplate) -> Handle<JSObject> {
        Self::new_range_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::new()),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_args_and_args_object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<Object>,
        args_3: Handle<String>,
        args_4: DirectHandle<String>,
    ) -> Handle<JSObject> {
        Self::new_range_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    args,
                    DirectHandle::<Object>::from_handle_string(args_3),
                    DirectHandle::<Object>::from_direct_handle(args_4),
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_args_object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<Object>,
    ) -> Handle<JSObject> {
        Self::new_range_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[args] as *const [DirectHandle<Object>; 1] as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_args_and_args_string_direct_handle(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
        args_3: DirectHandle<String>,
        args_4: DirectHandle<String>,
    ) -> Handle<JSObject> {
        Self::new_range_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_direct_handle(args),
                    DirectHandle::<Object>::from_direct_handle(args_3),
                    DirectHandle::<Object>::from_direct_handle(args_4),
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_args_handle_object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<InternalizedString>,
        args_3: DirectHandle<Object>,
    ) -> Handle<JSObject> {
        Self::new_range_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_internalized_string(args), args_3]
                    as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_args_internalized_string(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<InternalizedString>,
    ) -> Handle<JSObject> {
        Self::new_range_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_internalized_string(args)]
                    as *const [DirectHandle<Object>; 1] as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_args_and_args_string_handle(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String>,
        args_3: Handle<String>,
        args_4: Handle<Object>,
    ) -> Handle<JSObject> {
        Self::new_range_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_handle_string(args),
                    DirectHandle::<Object>::from_handle_string(args_3),
                    DirectHandle::<Object>::from_handle(args_4),
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_args_handle_string(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String>,
        args_3: Handle<String>,
    ) -> Handle<JSObject> {
        Self::new_range_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_handle_string(args),
                    DirectHandle::<Object>::from_handle_string(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_args_string(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String>,
    ) -> Handle<JSObject> {
        Self::new_range_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_string(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_range_error_with_args_number(
        this: *mut Self,
        template_index: MessageTemplate,
        args: HandleHeapNumber,
    ) -> Handle<JSObject> {
        Self::new_range_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_number(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_reference_error(this: *mut Self, template_index: MessageTemplate) -> Handle<JSObject> {
        Self::new_reference_error_with_args_object(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::new()),
        )
    }

    #[inline]
    pub unsafe fn new_reference_error_with_args_name(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<Name>,
    ) -> Handle<JSObject> {
        Self::new_reference_error_with_args_object(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_name(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_reference_error_with_args_string(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String>,
    ) -> Handle<JSObject> {
        Self::new_reference_error_with_args_object(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_string(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_suppressed_error(this: *mut Self, template_index: MessageTemplate) -> Handle<JSObject> {
        Self::new_suppressed_error_with_args(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::new()),
        )
    }

    #[inline]
    pub unsafe fn new_syntax_error(this: *mut Self, template_index: MessageTemplate) -> Handle<JSObject> {
        Self::new_syntax_error_with_args_object(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::new()),
        )
    }

    #[inline]
    pub unsafe fn new_syntax_error_with_args_string(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
        args_3: DirectHandle<String>,
        args_4: DirectHandle<String>,
    ) -> Handle<JSObject> {
        Self::new_syntax_error_with_args_object(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_direct_handle(args),
                    DirectHandle::<Object>::from_direct_handle(args_3),
                    DirectHandle::<Object>::from_direct_handle(args_4),
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_syntax_error_with_args_and_args_string_direct_handle_string_direct_handle(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
        args_3: DirectHandle<String>,
    ) -> Handle<JSObject> {
        Self::new_syntax_error_with_args_object(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_direct_handle(args),
                    DirectHandle::<Object>::from_direct_handle(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_syntax_error_with_args_and_args_string_direct_handle_string_handle(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
        args_3: Handle<String>,
    ) -> Handle<JSObject> {
        Self::new_syntax_error_with_args_object(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_direct_handle(args),
                    DirectHandle::<Object>::from_handle_string(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_syntax_error_with_args_string_direct_handle(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
    ) -> Handle<JSObject> {
        Self::new_syntax_error_with_args_object(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_direct_handle(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_syntax_error_with_args_and_args_string_handle(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String>,
        args_3: DirectHandle<String>,
    ) -> Handle<JSObject> {
        Self::new_syntax_error_with_args_object(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_handle_string(args),
                    DirectHandle::<Object>::from_direct_handle(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_syntax_error_with_args_string_handle(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String>,
    ) -> Handle<JSObject> {
        Self::new_syntax_error_with_args_object(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_string(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error(this: *mut Self, template_index: MessageTemplate) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::new()),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_and_args_name(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<Name>,
        args_3: Handle<UnionHeapNumberBigInt>,
        args_4: DirectHandle<Object>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_direct_handle_name(args),
                    DirectHandle::<Object>::from_handle_js_any(args_3),
                    args_4,
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_object_object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<Object>,
        args_3: DirectHandle<Object>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[args, args_3] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_and_args_object_direct_handle(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<Object>,
        args_3: Handle<String>,
        args_4: DirectHandle<UnionHeapNumberBigInt>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    args,
                    DirectHandle::<Object>::from_handle_string(args_3),
                    DirectHandle::<Object>::from_direct_handle_js_any(args_4),
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<Object>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[args] as *const [DirectHandle<Object>; 1] as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_and_args_string_direct_handle(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
        args_3: DirectHandle<String>,
        args_4: DirectHandle<Object>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_direct_handle(args),
                    DirectHandle::<Object>::from_direct_handle(args_3),
                    args_4,
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_string_string_direct_handle(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<String>,
        args_3: Handle<String>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_direct_handle(args),
                    DirectHandle::<Object>::from_handle_string(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_boolean(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<Boolean>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_boolean(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_heap_object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<HeapObject>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_heap_object(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_object_internalized_string(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<InternalizedString>,
        args_3: DirectHandle<Object>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_internalized_string(args), args_3]
                    as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_and_args_internalized_string(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<InternalizedString>,
        args_3: Handle<String>,
        args_4: DirectHandle<JSArray>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_handle_internalized_string(args),
                    DirectHandle::<Object>::from_handle_string(args_3),
                    DirectHandle::<Object>::from_direct_handle_js_array(args_4),
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_internalized_string(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<InternalizedString>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_internalized_string(args)]
                    as *const [DirectHandle<Object>; 1] as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_name(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<Name>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_name(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_internalized_string_null(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<Null>,
        args_3: Handle<InternalizedString>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_handle_null(args),
                    DirectHandle::<Object>::from_handle_internalized_string(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_and_args_object_handle(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<Object>,
        args_3: DirectHandle<Name>,
        args_4: DirectHandle<JSReceiver>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_handle(args),
                    DirectHandle::<Object>::from_direct_handle_name(args_3),
                    DirectHandle::<Object>::from_direct_handle_js_receiver(args_4),
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_object_string(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String>,
        args_3: DirectHandle<Object>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_string(args), args_3] as *const [DirectHandle<Object>; 2]
                    as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_internalized_string_string(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String>,
        args_3: Handle<InternalizedString>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_handle_string(args),
                    DirectHandle::<Object>::from_handle_internalized_string(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_js_array_buffer(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String>,
        args_3: Handle<JSArrayBuffer>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_handle_string(args),
                    DirectHandle::<Object>::from_handle_js_array_buffer(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_js_object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String>,
        args_3: Handle<JSObject>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_handle_string(args),
                    DirectHandle::<Object>::from_handle_js_object(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_js_receiver(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String>,
        args_3: Handle<JSReceiver>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_handle_string(args),
                    DirectHandle::<Object>::from_handle_js_receiver(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_and_args_string_handle(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String>,
        args_3: Handle<Object>,
        args_4: Handle<String>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_handle_string(args),
                    DirectHandle::<Object>::from_handle(args_3),
                    DirectHandle::<Object>::from_handle_string(args_4),
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_string_string_handle(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String>,
        args_3: Handle<String>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_handle_string(args),
                    DirectHandle::<Object>::from_handle_string(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_js_any(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String>,
        args_3: Handle<UnionHeapNumberBigInt>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_handle_string(args),
                    DirectHandle::<Object>::from_handle_js_any(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_string(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_string(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_symbol(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<Symbol>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_symbol(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_js_any(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<UnionHeapNumberBigInt>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_js_any(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_js_array(
        this: *mut Self,
        template_index: MessageTemplate,
        args: HandleHeapNumber,
        args_3: DirectHandle<JSArray>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[
                    DirectHandle::<Object>::from_handle_number(args),
                    DirectHandle::<Object>::from_direct_handle_js_array(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_type_error_with_args_and_args_object_number(
        this: *mut Self,
        template_index: MessageTemplate,
        args: HandleHeapNumber,
        args_3: DirectHandle<Object>,
    ) -> Handle<JSObject> {
        Self::new_type_error_with_args_object_2(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin: &[DirectHandle::<Object>::from_handle_number(args), args_3] as *const [DirectHandle<Object>; 2]
                    as *const DirectHandle<Object>,
                __size: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn new_wasm_suspend_error(this: *mut Self, template_index: MessageTemplate) -> Handle<JSObject> {
        Self::new_wasm_suspend_error_with_args(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::new()),
        )
    }

    #[inline]
    pub unsafe fn new_wasm_runtime_error(this: *mut Self, template_index: MessageTemplate) -> Handle<JSObject> {
        Self::new_wasm_runtime_error_with_args(
            this,
            template_index,
            vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::new()),
        )
    }

    #[inline]
    pub unsafe fn uint32_to_string(this: *mut Self, value: u32, check_cache: bool) -> DirectHandle<String> {
        DirectHandle::<String>::from_handle(Self::size_to_string(this, value as usize, check_cache))
    }

    #[inline]
    pub unsafe fn new_for_test(
        this: *mut Self,
        map: DirectHandle<Map>,
        allocation: AllocationType,
    ) -> TaggedHeapObject {
        Self::make(this, map, allocation)
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate {
        // Downcast to the privately inherited sub-class using c-style casts to
        // avoid undefined behavior (as static_cast cannot cast across private
        // bases).
        // NOLINTNEXTLINE (google-readability-casting)
        // NOLINT(readability/casting)
        this as *mut Isolate
    }

    #[inline]
    pub unsafe fn api_private_symbol_table(this: *mut Self) -> Handle<RegisteredSymbolTable> {
        Handle::<RegisteredSymbolTable>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ApiPrivateSymbolTable,
        ))
    }

    #[inline]
    pub unsafe fn api_symbol_table(this: *mut Self) -> Handle<RegisteredSymbolTable> {
        Handle::<RegisteredSymbolTable>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ApiSymbolTable,
        ))
    }

    #[inline]
    pub unsafe fn arguments_iterator_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ArgumentsIteratorAccessor,
        ))
    }

    #[inline]
    pub unsafe fn array_buffer_detaching_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ArrayBufferDetachingProtector,
        ))
    }

    #[inline]
    pub unsafe fn array_buffer_mutable_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ArrayBufferMutableProtector,
        ))
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_fulfilled_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ArrayFromAsyncArrayLikeOnFulfilledSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_rejected_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ArrayFromAsyncArrayLikeOnRejectedSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_fulfilled_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ArrayFromAsyncIterableOnFulfilledSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_rejected_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ArrayFromAsyncIterableOnRejectedSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn array_iterator_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ArrayIteratorProtector,
        ))
    }

    #[inline]
    pub unsafe fn array_length_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ArrayLengthAccessor,
        ))
    }

    #[inline]
    pub unsafe fn array_species_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ArraySpeciesProtector,
        ))
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_fulfilled_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::AsyncDisposableStackOnFulfilledSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_rejected_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::AsyncDisposableStackOnRejectedSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_dispose_from_sync_dispose_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::AsyncDisposeFromSyncDisposeSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_from_sync_iterator_close_sync_and_rethrow_shared_fun(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_function_await_reject_closure_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::AsyncFunctionAwaitRejectClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_function_await_resolve_closure_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::AsyncFunctionAwaitResolveClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_generator_await_reject_closure_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::AsyncGeneratorAwaitRejectClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_generator_await_resolve_closure_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::AsyncGeneratorAwaitResolveClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_reject_closure_shared_fun(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::AsyncGeneratorReturnClosedRejectClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::AsyncGeneratorReturnClosedResolveClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_generator_return_resolve_closure_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::AsyncGeneratorReturnResolveClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_generator_yield_with_await_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::AsyncGeneratorYieldWithAwaitResolveClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_iterator_value_unwrap_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::AsyncIteratorValueUnwrapSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn basic_block_profiling_data(this: *mut Self) -> Handle<ArrayList> {
        Handle::<ArrayList>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::BasicBlockProfilingData,
        ))
    }

    #[inline]
    pub unsafe fn bound_function_length_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::BoundFunctionLengthAccessor,
        ))
    }

    #[inline]
    pub unsafe fn bound_function_name_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::BoundFunctionNameAccessor,
        ))
    }

    #[inline]
    pub unsafe fn builtins_constants_table(this: *mut Self) -> Handle<FixedArray> {
        Handle::<FixedArray>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::BuiltinsConstantsTable,
        ))
    }

    #[inline]
    pub unsafe fn cached_bigint_divisor(this: *mut Self) -> Handle<Object> {
        Handle::<Object>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::CachedBigIntDivisor,
        ))
    }

    #[inline]
    pub unsafe fn construct_stub_create_deopt_pc_offset(this: *mut Self) -> Handle<Smi> {
        Handle::<Smi>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ConstructStubCreateDeoptPCOffset,
        ))
    }

    #[inline]
    pub unsafe fn construct_stub_invoke_deopt_pc_offset(this: *mut Self) -> Handle<Smi> {
        Handle::<Smi>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ConstructStubInvokeDeoptPCOffset,
        ))
    }

    #[inline]
    pub unsafe fn current_microtask(this: *mut Self) -> Handle<HeapObject> {
        Handle::<HeapObject>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::CurrentMicrotask,
        ))
    }

    #[inline]
    pub unsafe fn deopt_pc_offset_after_adapt_shadow_stack(this: *mut Self) -> Handle<Smi> {
        Handle::<Smi>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::DeoptPCOffsetAfterAdaptShadowStack,
        ))
    }

    #[inline]
    pub unsafe fn detached_contexts(this: *mut Self) -> Handle<WeakArrayList> {
        Handle::<WeakArrayList>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::DetachedContexts,
        ))
    }

    #[inline]
    pub unsafe fn double_string_cache(this: *mut Self) -> Handle<DoubleStringCache> {
        Handle::<DoubleStringCache>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::DoubleStringCache,
        ))
    }

    #[inline]
    pub unsafe fn empty_protected_fixed_array(this: *mut Self) -> Handle<ProtectedFixedArray> {
        Handle::<ProtectedFixedArray>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::EmptyProtectedFixedArray,
        ))
    }

    #[inline]
    pub unsafe fn empty_protected_weak_fixed_array(this: *mut Self) -> Handle<ProtectedWeakFixedArray> {
        Handle::<ProtectedWeakFixedArray>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::EmptyProtectedWeakFixedArray,
        ))
    }

    #[inline]
    pub unsafe fn empty_script(this: *mut Self) -> Handle<Script> {
        Handle::<Script>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::EmptyScript,
        ))
    }

    #[inline]
    pub unsafe fn empty_trusted_byte_array(this: *mut Self) -> Handle<TrustedByteArray> {
        Handle::<TrustedByteArray>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::EmptyTrustedByteArray,
        ))
    }

    #[inline]
    pub unsafe fn empty_trusted_fixed_array(this: *mut Self) -> Handle<TrustedFixedArray> {
        Handle::<TrustedFixedArray>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::EmptyTrustedFixedArray,
        ))
    }

    #[inline]
    pub unsafe fn empty_trusted_weak_fixed_array(this: *mut Self) -> Handle<TrustedWeakFixedArray> {
        Handle::<TrustedWeakFixedArray>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::EmptyTrustedWeakFixedArray,
        ))
    }

    #[inline]
    pub unsafe fn empty_wasm_dispatch_table(this: *mut Self) -> Handle<WasmDispatchTable> {
        Handle::<WasmDispatchTable>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::EmptyWasmDispatchTable,
        ))
    }

    #[inline]
    pub unsafe fn error_stack_getter_fun_template(this: *mut Self) -> Handle<FunctionTemplateInfo> {
        Handle::<FunctionTemplateInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ErrorStackGetterSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn error_stack_setter_fun_template(this: *mut Self) -> Handle<FunctionTemplateInfo> {
        Handle::<FunctionTemplateInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ErrorStackSetterSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn feedback_vectors_for_profiling_tools(this: *mut Self) -> Handle<Object> {
        Handle::<Object>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::FeedbackVectorsForProfilingTools,
        ))
    }

    #[inline]
    pub unsafe fn function_length_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::FunctionLengthAccessor,
        ))
    }

    #[inline]
    pub unsafe fn function_name_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::FunctionNameAccessor,
        ))
    }

    #[inline]
    pub unsafe fn function_prototype_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::FunctionPrototypeAccessor,
        ))
    }

    #[inline]
    pub unsafe fn functions_marked_for_disabled_eager_inlining(this: *mut Self) -> Handle<Object> {
        Handle::<Object>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::FunctionsMarkedForDisabledEagerInlining,
        ))
    }

    #[inline]
    pub unsafe fn functions_marked_for_manual_optimization(this: *mut Self) -> Handle<Object> {
        Handle::<Object>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::FunctionsMarkedForManualOptimization,
        ))
    }

    #[inline]
    pub unsafe fn interpreter_entry_return_pc_offset(this: *mut Self) -> Handle<Smi> {
        Handle::<Smi>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::InterpreterEntryReturnPCOffset,
        ))
    }

    #[inline]
    pub unsafe fn is_concat_spreadable_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::IsConcatSpreadableProtector,
        ))
    }

    #[inline]
    pub unsafe fn js_to_wasm_wrappers(this: *mut Self) -> Handle<ProtectedWeakFixedArray> {
        Handle::<ProtectedWeakFixedArray>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::JSToWasmWrappers,
        ))
    }

    #[inline]
    pub unsafe fn last_debugging_id(this: *mut Self) -> Handle<Smi> {
        Handle::<Smi>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::LastDebuggingId,
        ))
    }

    #[inline]
    pub unsafe fn last_script_id(this: *mut Self) -> Handle<Smi> {
        Handle::<Smi>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::LastScriptId,
        ))
    }

    #[inline]
    pub unsafe fn last_stack_trace_id(this: *mut Self) -> Handle<Smi> {
        Handle::<Smi>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::LastStackTraceId,
        ))
    }

    #[inline]
    pub unsafe fn lazy_closure_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::InstantiateLazyClosureAccessor,
        ))
    }

    #[inline]
    pub unsafe fn locals_block_list_cache(this: *mut Self) -> Handle<HeapObject> {
        Handle::<HeapObject>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::DebugLocalsBlockListCache,
        ))
    }

    #[inline]
    pub unsafe fn map_iterator_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::MapIteratorProtector,
        ))
    }

    #[inline]
    pub unsafe fn materialized_objects(this: *mut Self) -> Handle<FixedArray> {
        Handle::<FixedArray>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::MaterializedObjects,
        ))
    }

    #[inline]
    pub unsafe fn mega_dom_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::MegaDOMProtector,
        ))
    }

    #[inline]
    pub unsafe fn message_listeners(this: *mut Self) -> Handle<ArrayList> {
        Handle::<ArrayList>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::MessageListeners,
        ))
    }

    #[inline]
    pub unsafe fn module_namespace_property_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ModuleNamespaceEntryAccessor,
        ))
    }

    #[inline]
    pub unsafe fn next_cached_bigint_divisor(this: *mut Self) -> Handle<Object> {
        Handle::<Object>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::NextCachedBigIntDivisor,
        ))
    }

    #[inline]
    pub unsafe fn next_template_serial_number(this: *mut Self) -> Handle<Smi> {
        Handle::<Smi>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::NextTemplateSerialNumber,
        ))
    }

    #[inline]
    pub unsafe fn no_date_time_configuration_change_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::NoDateTimeConfigurationChangeProtector,
        ))
    }

    #[inline]
    pub unsafe fn no_elements_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::NoElementsProtector,
        ))
    }

    #[inline]
    pub unsafe fn no_profiling_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::NoProfilingProtector,
        ))
    }

    #[inline]
    pub unsafe fn no_undetectable_objects_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::NoUndetectableObjectsProtector,
        ))
    }

    #[inline]
    pub unsafe fn number_string_not_regexp_like_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::NumberStringNotRegexpLikeProtector,
        ))
    }

    #[inline]
    pub unsafe fn promise_all_resolve_element_closure_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::PromiseAllResolveElementClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_all_settled_reject_element_closure_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::PromiseAllSettledRejectElementClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_all_settled_resolve_element_closure_shared_fun(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::PromiseAllSettledResolveElementClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_any_reject_element_closure_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::PromiseAnyRejectElementClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_capability_default_reject_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::PromiseCapabilityDefaultRejectSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_capability_default_resolve_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::PromiseCapabilityDefaultResolveSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_catch_finally_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::PromiseCatchFinallySharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_get_capabilities_executor_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::PromiseGetCapabilitiesExecutorSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_hook_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::PromiseHookProtector,
        ))
    }

    #[inline]
    pub unsafe fn promise_resolve_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::PromiseResolveProtector,
        ))
    }

    #[inline]
    pub unsafe fn promise_species_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::PromiseSpeciesProtector,
        ))
    }

    #[inline]
    pub unsafe fn promise_then_finally_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::PromiseThenFinallySharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_then_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::PromiseThenProtector,
        ))
    }

    #[inline]
    pub unsafe fn promise_thrower_finally_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::PromiseThrowerFinallySharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_value_thunk_finally_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::PromiseValueThunkFinallySharedFun,
        ))
    }

    #[inline]
    pub unsafe fn proxy_revoke_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ProxyRevokeSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn public_symbol_table(this: *mut Self) -> Handle<RegisteredSymbolTable> {
        Handle::<RegisteredSymbolTable>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::PublicSymbolTable,
        ))
    }

    #[inline]
    pub unsafe fn regexp_match_global_atom_cache(this: *mut Self) -> Handle<FixedArray> {
        Handle::<FixedArray>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::RegExpMatchGlobalAtomCache,
        ))
    }

    #[inline]
    pub unsafe fn regexp_multiple_cache(this: *mut Self) -> Handle<FixedArray> {
        Handle::<FixedArray>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::RegExpMultipleCache,
        ))
    }

    #[inline]
    pub unsafe fn regexp_species_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::RegExpSpeciesProtector,
        ))
    }

    #[inline]
    pub unsafe fn regexp_split_cache(this: *mut Self) -> Handle<FixedArray> {
        Handle::<FixedArray>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::RegExpSplitCache,
        ))
    }

    #[inline]
    pub unsafe fn script_list(this: *mut Self) -> Handle<WeakArrayList> {
        Handle::<WeakArrayList>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ScriptList,
        ))
    }

    #[inline]
    pub unsafe fn serialized_global_proxy_sizes(this: *mut Self) -> Handle<FixedArray> {
        Handle::<FixedArray>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::SerializedGlobalProxySizes,
        ))
    }

    #[inline]
    pub unsafe fn serialized_objects(this: *mut Self) -> Handle<HeapObject> {
        Handle::<HeapObject>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::SerializedObjects,
        ))
    }

    #[inline]
    pub unsafe fn set_iterator_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::SetIteratorProtector,
        ))
    }

    #[inline]
    pub unsafe fn shadow_realm_import_value_fulfilled_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ShadowRealmImportValueFulfilledSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn shared_wasm_memories(this: *mut Self) -> Handle<WeakArrayList> {
        Handle::<WeakArrayList>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::SharedWasmMemories,
        ))
    }

    #[inline]
    pub unsafe fn smi_string_cache(this: *mut Self) -> Handle<SmiStringCache> {
        Handle::<SmiStringCache>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::SmiStringCache,
        ))
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_fulfilled_sfi(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::SourceTextModuleExecuteAsyncModuleFulfilledSFI,
        ))
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_rejected_sfi(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::SourceTextModuleExecuteAsyncModuleRejectedSFI,
        ))
    }

    #[inline]
    pub unsafe fn string_iterator_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::StringIteratorProtector,
        ))
    }

    #[inline]
    pub unsafe fn string_length_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::StringLengthAccessor,
        ))
    }

    #[inline]
    pub unsafe fn string_length_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::StringLengthProtector,
        ))
    }

    #[inline]
    pub unsafe fn string_split_cache(this: *mut Self) -> Handle<FixedArray> {
        Handle::<FixedArray>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::StringSplitCache,
        ))
    }

    #[inline]
    pub unsafe fn string_wrapper_to_primitive_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::StringWrapperToPrimitiveProtector,
        ))
    }

    #[inline]
    pub unsafe fn typed_array_species_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::TypedArraySpeciesProtector,
        ))
    }

    #[inline]
    pub unsafe fn value_unavailable_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::ValueUnavailableAccessor,
        ))
    }

    #[inline]
    pub unsafe fn wasm_canonical_rtts(this: *mut Self) -> Handle<WeakFixedArray> {
        Handle::<WeakFixedArray>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::WasmCanonicalRtts,
        ))
    }

    #[inline]
    pub unsafe fn wasm_shared_canonical_rtts(this: *mut Self) -> Handle<WeakFixedArray> {
        Handle::<WeakFixedArray>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::WasmSharedCanonicalRtts,
        ))
    }

    #[inline]
    pub unsafe fn weak_refs_keep_during_job(this: *mut Self) -> Handle<HeapObject> {
        Handle::<HeapObject>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::WeakRefsKeepDuringJob,
        ))
    }

    #[inline]
    pub unsafe fn wrapped_function_length_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::WrappedFunctionLengthAccessor,
        ))
    }

    #[inline]
    pub unsafe fn wrapped_function_name_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::with_location(RootsTable::index_mut(
            Isolate::roots_table(Self::isolate(this)),
            RootIndex::WrappedFunctionNameAccessor,
        ))
    }
}

pub trait InternalizeString<T>: Sized {
    unsafe fn internalize_string(this: *mut Factory, string: Handle<T>) -> Handle<String>;
}

impl Factory {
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
        this: *mut Self,
        string: Handle<SeqOneByteString>,
    ) -> Handle<String> {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if is_internalized_string_heap_object(string.deref().base) {
            return Handle::from_handle::<SeqOneByteString>(string);
        }
        Handle::from_handle::<InternalizedString>(indirect_handle_with_isolate::<InternalizedString>(
            StringTable::lookup_string(
                Isolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                DirectHandle::<String>::from_handle_seq_one_byte_string(string),
            ),
            Self::isolate(this),
        ))
    }

    #[inline]
    pub unsafe fn internalize_string_seq_two_byte_string(
        this: *mut Self,
        string: Handle<SeqTwoByteString>,
    ) -> Handle<String> {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if is_internalized_string_heap_object(string.deref().base) {
            return Handle::from_handle::<SeqTwoByteString>(string);
        }
        Handle::from_handle::<InternalizedString>(indirect_handle_with_isolate::<InternalizedString>(
            StringTable::lookup_string(
                Isolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                DirectHandle::<String>::from_handle_seq_two_byte_string(string),
            ),
            Self::isolate(this),
        ))
    }

    #[inline]
    pub unsafe fn internalize_string_string(this: *mut Self, string: Handle<String>) -> Handle<String> {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if is_internalized_string_heap_object(string.deref().base) {
            return string;
        }
        Handle::from_handle::<InternalizedString>(indirect_handle_with_isolate::<InternalizedString>(
            StringTable::lookup_string(
                Isolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                DirectHandle::<String>::from_handle(string),
            ),
            Self::isolate(this),
        ))
    }
}

impl InternalizeString<SeqOneByteString> for Factory {
    #[inline(always)]
    unsafe fn internalize_string(this: *mut Self, string: Handle<SeqOneByteString>) -> Handle<String> {
        Factory::internalize_string_seq_one_byte_string(this, string)
    }
}

impl InternalizeString<SeqTwoByteString> for Factory {
    #[inline(always)]
    unsafe fn internalize_string(this: *mut Self, string: Handle<SeqTwoByteString>) -> Handle<String> {
        Factory::internalize_string_seq_two_byte_string(this, string)
    }
}

impl Factory {
    #[inline]
    pub unsafe fn internalize_name_name(this: *mut Self, name: Handle<Name>) -> Handle<Name> {
        // T should be a subtype of Name, which is enforced by the second template
        // argument.
        if is_unique_name_name(name.deref()) {
            return name;
        }
        Handle::from_handle::<InternalizedString>(indirect_handle_with_isolate::<InternalizedString>(
            StringTable::lookup_string(
                Isolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                DirectHandle::<String>::from_handle(cast::<Handle<Name>, Handle<String>, String, Name>(name)),
            ),
            Self::isolate(this),
        ))
    }

    #[inline]
    pub unsafe fn internalize_string_direct_handle_string(
        this: *mut Self,
        string: DirectHandle<String>,
    ) -> DirectHandle<String> {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if is_internalized_string_heap_object(string.deref().base) {
            return string;
        }
        DirectHandle::from_direct_handle_internalized_string(StringTable::lookup_string(
            Isolate::string_table(Self::isolate(this)),
            Self::isolate(this),
            string,
        ))
    }

    #[inline]
    pub unsafe fn internalize_name_name_2(this: *mut Self, name: DirectHandle<Name>) -> DirectHandle<Name> {
        // T should be a subtype of Name, which is enforced by the second template
        // argument.
        if is_unique_name_name(name.deref()) {
            return name;
        }
        DirectHandle::from_direct_handle_internalized_string(StringTable::lookup_string(
            Isolate::string_table(Self::isolate(this)),
            Self::isolate(this),
            cast::<DirectHandle<Name>, DirectHandle<String>, String, Name>(name),
        ))
    }

    /// Create a new string object which holds a substring of a string.
    #[inline]
    pub unsafe fn new_sub_string_direct_handle(
        this: *mut Self,
        str_: DirectHandle<String>,
        begin: u32,
        end: u32,
    ) -> DirectHandle<String> {
        if begin == 0 && end == String::length(str_.arrow().arrow().arrow()) {
            return str_;
        }
        DirectHandle::from_handle(Self::new_proper_sub_string(this, str_, begin, end))
    }

    #[inline]
    pub unsafe fn new_sub_string_handle(this: *mut Self, str_: Handle<String>, begin: u32, end: u32) -> Handle<String> {
        if begin == 0 && end == String::length(str_.arrow().arrow()) {
            return str_;
        }
        Self::new_proper_sub_string(this, DirectHandle::<String>::from_handle(str_), begin, end)
    }

    #[inline]
    pub unsafe fn new_js_array_with_elements(
        this: *mut Self,
        elements: DirectHandle<FixedArrayBase>,
        elements_kind: ElementsKind,
        allocation: AllocationType,
    ) -> Handle<JSArray> {
        Self::new_js_array_with_elements_u32(
            this,
            elements,
            elements_kind,
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                elements.arrow().arrow().arrow(),
            )),
            allocation,
        )
    }

    /// Calls new_js_object_from_map or new_slow_js_object_from_map depending on whether the
    /// map is a dictionary map.
    #[inline]
    pub unsafe fn new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
        this: *mut Self,
        map: DirectHandle<Map>,
        number_of_slow_properties: i32,
        allocation: AllocationType,
        allocation_site: MaybeDirectHandle<AllocationSite>,
        new_js_object_type: NewJSObjectType,
    ) -> Handle<JSObject> {
        let js_object: Handle<JSObject> = if Map::is_dictionary_map(map.arrow().arrow().arrow()) {
            Self::new_slow_js_object_from_map_with_capacity(
                this,
                map,
                number_of_slow_properties,
                allocation,
                allocation_site,
                new_js_object_type,
            )
        } else {
            Self::new_js_object_from_map(this, map, allocation, allocation_site, new_js_object_type)
        };
        js_object
    }

    #[inline]
    pub unsafe fn new_fast_or_slow_js_object_from_map(this: *mut Self, map: DirectHandle<Map>) -> Handle<JSObject> {
        Self::new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
            this,
            map,
            NameDictionary::INITIAL_CAPACITY,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )
    }

    #[inline]
    pub unsafe fn read_only_roots(this: *const Self) -> ReadOnlyRoots {
        ReadOnlyRoots::from_isolate(Self::isolate(this))
    }

    #[inline(always)]
    pub unsafe fn allocator(this: *const Self) -> *mut HeapAllocator {
        Heap::allocator(Isolate::heap(Self::isolate(this)))
    }
}

impl CodeBuilder {
    #[inline]
    pub unsafe fn set_empty_source_position_table(this: *mut Self) -> *mut Self {
        Self::set_source_position_table(this, Factory::empty_trusted_byte_array(Isolate::factory((*this).isolate)))
    }

    #[inline]
    pub unsafe fn set_interpreter_data(this: *mut Self, interpreter_data: HandleInterpreterData) -> *mut Self {
        // This DCHECK requires this function to be in -inl.h.
        (*this).interpreter_data =
            MaybeHandleBytecodeArray::from_handle::<Union<BytecodeArray, InterpreterData>>(interpreter_data);
        this
    }

    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, desc: *const CodeDesc, kind: CodeKind) {
        (*this).isolate = isolate;
        (*this).local_isolate = Isolate::main_thread_local_isolate((*this).isolate);
        (*this).code_desc = desc;
        (*this).kind = kind;
        (*this).self_reference = MaybeHandle::<Object>::new();
        (*this).builtin = builtin::NoBuiltinId;
        (*this).inlined_bytecode_size = 0;
        (*this).osr_offset = BytecodeOffset::none();
        (*this).bytecode_offset_table = MaybeHandle::<TrustedByteArray>::new();
        (*this).source_position_table = MaybeHandle::<TrustedByteArray>::new();
        (*this).deoptimization_data = MaybeHandle::<DeoptimizationData>::new();
        (*this).interpreter_data = MaybeHandleBytecodeArray::new();
        (*this).profiler_data = std::ptr::null_mut::<BasicBlockProfilerData>();
        (*this).is_context_specialized = false;
        (*this).is_turbofanned = false;
        (*this).stack_slots = 0;
        (*this).parameter_count = 0;
    }

    /// TODO(victorgomes): Remove Isolate dependency from CodeBuilder.
    pub unsafe fn construct_with_local_isolate(
        this: *mut Self,
        local_isolate: *mut LocalIsolate,
        desc: *const CodeDesc,
        kind: CodeKind,
    ) {
        (*this).isolate = LocalIsolate::get_main_thread_isolate_unsafe(local_isolate);
        (*this).local_isolate = local_isolate;
        (*this).code_desc = desc;
        (*this).kind = kind;
        (*this).self_reference = MaybeHandle::<Object>::new();
        (*this).builtin = builtin::NoBuiltinId;
        (*this).inlined_bytecode_size = 0;
        (*this).osr_offset = BytecodeOffset::none();
        (*this).bytecode_offset_table = MaybeHandle::<TrustedByteArray>::new();
        (*this).source_position_table = MaybeHandle::<TrustedByteArray>::new();
        (*this).deoptimization_data = MaybeHandle::<DeoptimizationData>::new();
        (*this).interpreter_data = MaybeHandleBytecodeArray::new();
        (*this).profiler_data = std::ptr::null_mut::<BasicBlockProfilerData>();
        (*this).is_context_specialized = false;
        (*this).is_turbofanned = false;
        (*this).stack_slots = 0;
        (*this).parameter_count = 0;
    }

    pub unsafe fn new_trusted_byte_array(this: *mut Self, length: u32) -> DirectHandle<TrustedByteArray> {
        DirectHandle::from_handle(FactoryBase::<LocalFactory>::new_trusted_byte_array(
            LocalIsolate::factory((*this).local_isolate) as *mut FactoryBase<LocalFactory>,
            length,
            AllocationType::Trusted,
        ))
    }

    pub unsafe fn new_code(this: *mut Self, options: *const NewCodeOptions) -> Handle<Code> {
        FactoryBase::<LocalFactory>::new_code(
            LocalIsolate::factory((*this).local_isolate) as *mut FactoryBase<LocalFactory>,
            options,
        )
    }

    pub unsafe fn build_internal(this: *mut Self, retry_allocation_or_fail: bool) -> MaybeHandle<Code> {
        let reloc_info = Self::new_trusted_byte_array(this, (*(*this).code_desc).reloc_size as u32);
        // Basic block profiling data for builtins is stored in the JS heap rather
        // than in separately-allocated C++ objects. Allocate that data now if
        // appropriate.
        let mut on_heap_profiler_data = DirectHandle::<OnHeapBasicBlockProfilerData>::new();
        if !(*this).profiler_data.is_null() && Isolate::is_generating_embedded_builtins((*this).isolate) {
            on_heap_profiler_data = BasicBlockProfilerData::copy_to_js_heap((*this).profiler_data, (*this).isolate);
            // Add the on-heap data to a global list, which keeps it alive and allows
            // iteration.
            let list = DirectHandle::<ArrayList>::with_object(
                Heap::basic_block_profiling_data(Isolate::heap((*this).isolate)),
                (*this).isolate,
            );
            let new_list = ArrayList::add_object(
                (*this).isolate,
                list,
                DirectHandle::<Object>::from_direct_handle_on_heap_basic_block_profiler_data(on_heap_profiler_data),
                AllocationType::Old,
            );
            Heap::set_basic_block_profiling_data_direct_handle(Isolate::heap((*this).isolate), new_list);
        }
        let istream_allocation = Self::allocate_uninitialized_instruction_stream(this, retry_allocation_or_fail);
        if istream_allocation.is_null() {
            return MaybeHandle::new();
        }
        // The InstructionStream object has not been fully initialized yet. We
        // rely on the fact that no allocation will happen from this point on.
        let raw_istream = InstructionStream::initialize(
            istream_allocation,
            <Tagged<Map>>::from_tagged_read_only(
                ReadOnlyRoots::from_local_isolate((*this).local_isolate).instruction_stream_map(),
            ),
            CodeDesc::body_size((*this).code_desc) as u32,
            (*(*this).code_desc).constant_pool_offset,
            reloc_info.deref(),
        );
        let istream =
            handle_local_isolate::<Tagged<InstructionStream>, InstructionStream>(raw_istream, (*this).local_isolate);
        // instruction_start=
        let new_code_options = NewCodeOptions {
            kind: (*this).kind,
            builtin: (*this).builtin,
            is_context_specialized: (*this).is_context_specialized,
            is_turbofanned: (*this).is_turbofanned,
            parameter_count: (*this).parameter_count,
            instruction_size: CodeDesc::instruction_size((*this).code_desc),
            metadata_size: CodeDesc::metadata_size((*this).code_desc),
            inlined_bytecode_size: (*this).inlined_bytecode_size,
            osr_offset: (*this).osr_offset,
            handler_table_offset: CodeDesc::handler_table_offset_relative((*this).code_desc),
            constant_pool_offset: CodeDesc::constant_pool_offset_relative((*this).code_desc),
            code_comments_offset: CodeDesc::code_comments_offset_relative((*this).code_desc),
            jump_table_info_offset: CodeDesc::jump_table_info_offset_relative((*this).code_desc),
            unwinding_info_offset: CodeDesc::unwinding_info_offset_relative((*this).code_desc),
            bytecode_or_interpreter_data: (*this).interpreter_data,
            deoptimization_data: (*this).deoptimization_data,
            bytecode_offset_table: (*this).bytecode_offset_table,
            source_position_table: (*this).source_position_table,
            instruction_stream: MaybeHandle::<InstructionStream>::from_handle::<InstructionStream>(istream),
            instruction_start: NULL_ADDRESS,
        };
        let code = Self::new_code(this, &raw const new_code_options);
        let raw_istream = istream.deref();
        // Allow self references to created code object by patching the handle to
        // point to the newly allocated InstructionStream object.
        let mut self_reference = Handle::<Object>::new();
        if (*this).self_reference.to_handle(&raw mut self_reference) {
            if Isolate::is_generating_embedded_builtins((*this).isolate) {
                BuiltinsConstantsTableBuilder::patch_self_reference(
                    Isolate::builtins_constants_table_builder((*this).isolate),
                    DirectHandle::<Object>::from_handle(self_reference),
                    istream,
                );
            }
            Handle::<Object>::patch_value_object(
                &raw mut self_reference,
                TaggedObject::from_tagged_impl(raw_istream.base.base),
            );
        }
        // Likewise, any references to the basic block counters marker need to be
        // updated to point to the newly-allocated counters array.
        if !on_heap_profiler_data.is_null() {
            BuiltinsConstantsTableBuilder::patch_basic_block_counters_reference(
                Isolate::builtins_constants_table_builder((*this).isolate),
                handle::<Tagged<ByteArray>, ByteArray>(
                    OnHeapBasicBlockProfilerData::counts(on_heap_profiler_data.arrow().arrow().arrow()),
                    (*this).isolate,
                ),
            );
        }
        InstructionStream::finalize(
            istream.arrow().arrow(),
            code.deref(),
            reloc_info.deref(),
            *(*this).code_desc,
            Isolate::heap((*this).isolate),
        );
        // TODO(leszeks): Remove stack_slots, it's already in the instruction stream.
        MaybeHandle::from_handle::<Code>(code)
    }

    /// Return an allocation suitable for InstructionStreams but without writing
    /// the map.
    pub unsafe fn allocate_uninitialized_instruction_stream(
        this: *mut Self,
        retry_allocation_or_fail: bool,
    ) -> TaggedHeapObject {
        let heap = LocalIsolate::heap((*this).local_isolate);
        let mut result = TaggedHeapObject::new();
        let object_size = InstructionStream::size_for(CodeDesc::body_size((*this).code_desc));
        if retry_allocation_or_fail {
            // Only allowed to do `retry_allocation_or_fail` from the main thread.
            // TODO(leszeks): Remove the retrying allocation, always use try_build in
            // the code builder.
            result = HeapAllocator::allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
                Heap::allocator(LocalHeap::heap(heap)),
                object_size,
                AllocationType::Code,
                AllocationOrigin::Runtime,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            );
            check!(!result.is_null(), c"!result.is_null()");
            let _cmp = cmp_ne_impl_usize_i32(result.base.ptr() & CONTIGUOUS_READ_ONLY_SPACE_MASK, 0);
            rt::check!(_cmp, v8_fatal, c"result.ptr() & kContiguousReadOnlySpaceMask != 0");
            return result;
        }
        // Return null if we cannot allocate the code object.
        result = LocalHeap::allocate_raw_with::<{ AllocationRetryMode::LightRetry as u32 }>(
            heap,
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
    pub unsafe fn try_build(this: *mut Self) -> MaybeHandle<Code> { Self::build_internal(this, false) }

    /// Builds a new code object (fully initialized). All header fields of the
    /// associated InstructionStream are immutable and the InstructionStream
    /// object is write protected.
    pub unsafe fn build(this: *mut Self) -> Handle<Code> { Self::build_internal(this, true).to_handle_checked() }
}

pub trait AllocateRaw: Sized {
    unsafe fn allocate_raw(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject;
}

impl Factory {
    /// ------
    /// Customization points for FactoryBase
    pub unsafe fn allocate_raw(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        HeapAllocator::allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
            Self::allocator(this),
            size,
            allocation,
            AllocationOrigin::Runtime,
            alignment,
            hint,
        )
    }
}

impl AllocateRaw for Factory {
    #[inline(always)]
    unsafe fn allocate_raw(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        Factory::allocate_raw(this, size, allocation, alignment, hint)
    }
}

impl Factory {
    /// Creates a heap object based on the map. The fields of the heap object are
    /// not initialized, it's the responsibility of the caller to do that.
    pub unsafe fn make(this: *mut Self, map: DirectHandle<Map>, allocation: AllocationType) -> TaggedHeapObject {
        let size = Map::instance_size(map.arrow().arrow().arrow());
        let result = HeapAllocator::allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
            Self::allocator(this),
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
        HeapObject::set_map_after_allocation::<Isolate>(
            result.arrow(),
            Self::isolate(this),
            map.deref(),
            write_barrier_mode,
        );
        result
    }

    /// Allocate a block of memory of the given AllocationType (filled with a
    /// filler). Used as a fall-back for generated code when the space is full.
    pub unsafe fn new_filler_object(
        this: *mut Self,
        size: i32,
        alignment: AllocationAlignment,
        allocation: AllocationType,
        origin: AllocationOrigin,
    ) -> DirectHandle<HeapObject> {
        let heap = Isolate::heap(Self::isolate(this));
        let result = HeapAllocator::allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
            Self::allocator(this),
            size,
            allocation,
            origin,
            alignment,
            AllocationHint::new(),
        );
        Heap::create_filler_object_at(
            heap,
            result.address(),
            size,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::from_move(false),
            optional::<AllocationType>::from_v_ref(allocation),
        );
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result, allocation));
        DirectHandle::<HeapObject>::with_object_heap_object(result, Self::isolate(this))
    }

    /// Create a new PrototypeInfo struct.
    pub unsafe fn new_prototype_info(this: *mut Self) -> DirectHandle<PrototypeInfo> {
        FactoryBase::<Self>::make::<PrototypeInfo, Isolate, { AllocationType::Old as u8 }>(
            this as *mut FactoryBase<Self>,
        )
    }

    pub unsafe fn new_prototype_shared_closure_info(
        this: *mut Self,
        mut object_boilerplate_description: DirectHandle<ObjectBoilerplateDescription>,
        mut context: DirectHandle<Context>,
        mut feedback_array: DirectHandle<ClosureFeedbackCellArray>,
    ) -> DirectHandle<PrototypeSharedClosureInfo> {
        FactoryBase::<Self>::make_direct_handle_ref_direct_handle_ref::<
            ObjectBoilerplateDescription,
            ClosureFeedbackCellArray,
            DirectHandle<Context>,
            PrototypeSharedClosureInfo,
            Tagged<ClosureFeedbackCellArray>,
            Tagged<Context>,
            *mut DirectHandle<Context>,
            { AllocationType::Old as u8 },
        >(
            this as *mut FactoryBase<Self>,
            &raw mut object_boilerplate_description,
            &raw mut feedback_array,
            &raw mut context,
        )
    }

    /// Create a new EnumCache struct.
    pub unsafe fn new_enum_cache(
        this: *mut Self,
        mut keys: DirectHandle<FixedArray>,
        mut indices: DirectHandle<FixedArray>,
        allocation: AllocationType,
    ) -> DirectHandle<EnumCache> {
        FactoryBase::<Self>::make_with_allocation_allocation_type_direct_handle_ref_direct_handle_ref::<
            FixedArray,
            FixedArray,
            EnumCache,
            Tagged<FixedArray>,
            Tagged<FixedArray>,
            Isolate,
        >(this as *mut FactoryBase<Self>, allocation, &raw mut keys, &raw mut indices)
    }

    /// Create a new Tuple2 struct.
    pub unsafe fn new_tuple2(
        this: *mut Self,
        mut value1: DirectHandle<Object>,
        mut value2: DirectHandle<Object>,
        allocation: AllocationType,
    ) -> DirectHandle<Tuple2> {
        FactoryBase::<Self>::make_with_allocation_allocation_type_direct_handle_ref_direct_handle_ref::<
            Object,
            Object,
            Tuple2,
            TaggedObject,
            TaggedObject,
            Isolate,
        >(this as *mut FactoryBase<Self>, allocation, &raw mut value1, &raw mut value2)
    }

    pub unsafe fn new_tuple2_relaxed_store_tag(
        this: *mut Self,
        mut value1: DirectHandle<Object>,
        mut value2: DirectHandle<Object>,
        mut tag: RelaxedStoreTag,
        allocation: AllocationType,
    ) -> DirectHandle<Tuple2> {
        FactoryBase::<Self>::make_with_allocation_ref::<
            Object,
            Object,
            RelaxedStoreTag,
            Tuple2,
            TaggedObject,
            TaggedObject,
        >(this as *mut FactoryBase<Self>, allocation, &raw mut value1, &raw mut value2, &raw mut tag)
    }

    pub unsafe fn new_for_in_enumerator_holder(
        this: *mut Self,
        mut enum_cache_map: DirectHandle<Map>,
        mut named_keys: DirectHandle<FixedArray>,
        mut elements_length: TaggedSmi,
        mut cache_length: TaggedSmi,
        allocation: AllocationType,
    ) -> DirectHandle<ForInEnumeratorHolder> {
        FactoryBase::<Self>::make_with_allocation_smi(
            this as *mut FactoryBase<Self>,
            allocation,
            &raw mut enum_cache_map,
            &raw mut named_keys,
            &raw mut elements_length,
            &raw mut cache_length,
        )
    }

    pub unsafe fn new_hole(this: *mut Self) -> DirectHandle<Hole> { unreachable!() }

    /// Allocates a property array initialized with undefined values.
    pub unsafe fn new_property_array(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> DirectHandle<PropertyArray> {
        if length == 0 {
            return DirectHandle::from_handle(FactoryBase::<Self>::empty_property_array::<Isolate>(
                this as *mut FactoryBase<Self>,
            ));
        }
        let result = FactoryBase::<Self>::allocate_raw_fixed_array(this as *mut FactoryBase<Self>, length, allocation);
        HeapObject::set_map_after_allocation::<Isolate>(
            result.arrow(),
            Self::isolate(this),
            FactoryBase::<Self>::property_array_map::<Isolate>(this as *mut FactoryBase<Self>).deref(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let array = cast::<TaggedHeapObject, Tagged<PropertyArray>, PropertyArray, HeapObject>(result);
        PropertyArray::initialize_length(array.arrow(), length);
        memset_tagged_slot_base::<CompressedObjectSlot>(
            PropertyArray::data_start(array.arrow()).base,
            TaggedMaybeObject::from_tagged_read_only::<Undefined>(Self::read_only_roots(this).undefined_value()),
            length as usize,
        );
        direct_handle_tagged::<Tagged<PropertyArray>, PropertyArray>(array, Self::isolate(this))
    }

    /// Tries allocating a fixed array initialized with undefined values.
    /// In case of an allocation failure (OOM) an empty handle is returned.
    /// The caller has to manually signal an
    /// v8::internal::Heap::fatal_process_out_of_memory typically by calling
    /// NewFixedArray as a fallback.
    pub unsafe fn try_new_fixed_array(
        this: *mut Self,
        length: u32,
        allocation_type: AllocationType,
    ) -> MaybeHandle<FixedArray> {
        if length == 0 {
            return MaybeHandle::from_handle::<FixedArray>(FactoryBase::<Self>::empty_fixed_array(
                this as *mut FactoryBase<Self>,
            ));
        }
        let size = <TaggedArrayBase<FixedArray, Object>>::size_for(length as i32);
        let heap = Isolate::heap(Self::isolate(this));
        let allocation = Heap::allocate_raw(
            heap,
            size,
            allocation_type,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        let mut result = TaggedHeapObject::new();
        if !allocation.to::<TaggedHeapObject, HeapObject>(&raw mut result) {
            return MaybeHandle::new();
        }
        if size > Heap::max_regular_heap_object_size(heap, allocation_type)
            && (*V8_FLAGS.p()).use_marking_progress_bar.to_bool()
        {
            MarkingProgressTracker::enable(
                MutablePage::marking_progress_tracker(
                    LargePage::from_heap_object(Self::isolate(this), result) as *mut MutablePage
                ),
                size as usize,
            );
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            result.arrow(),
            Self::isolate(this),
            FactoryBase::<Self>::fixed_array_map(this as *mut FactoryBase<Self>).deref(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let array = cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(result);
        FixedArrayBase::set_length(array.arrow() as *mut FixedArrayBase, length);
        memset_tagged_slot_base::<CompressedObjectSlot>(
            <TaggedArrayBase<FixedArray, Object>>::raw_field_of_first_element::<CompressedObjectSlot, MainCage>(
                array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            )
            .base,
            TaggedMaybeObject::from_tagged::<Undefined>(
                FactoryBase::<Self>::undefined_value(this as *mut FactoryBase<Self>).deref(),
            ),
            length as usize,
        );
        MaybeHandle::from_handle::<FixedArray>(handle::<Tagged<FixedArray>, FixedArray>(array, Self::isolate(this)))
    }

    /// Allocates a feedback vector whose slots are initialized with undefined
    /// values.
    pub unsafe fn new_feedback_vector(
        this: *mut Self,
        shared: DirectHandle<SharedFunctionInfo>,
        closure_feedback_cell_array: DirectHandle<ClosureFeedbackCellArray>,
        parent_feedback_cell: DirectHandle<FeedbackCell>,
    ) -> Handle<FeedbackVector> {
        let length =
            FeedbackMetadata::slot_count(SharedFunctionInfo::feedback_metadata(shared.arrow().arrow().arrow()).arrow());
        let size = FeedbackVector::size_for(length);
        let mut witness = rt::room!(AllocationWitness);
        FactoryBase::<Self>::allocate_with_witness(
            &raw mut witness,
            this as *mut FactoryBase<Self>,
            size,
            AllocationType::Old,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let p = HeapObject::operator_new(size_of::<FeedbackVector>(), &raw const witness) as *mut FeedbackVector;
        FeedbackVector::construct(
            p,
            &raw const witness,
            length,
            shared.deref(),
            closure_feedback_cell_array.deref(),
            parent_feedback_cell.deref(),
        );
        handle_ptr::<FeedbackVector>(p, Self::isolate(this))
    }

    /// Allocates a clean embedder data array with given capacity.
    pub unsafe fn new_embedder_data_array(this: *mut Self, length: i32) -> DirectHandle<EmbedderDataArray> {
        let size = EmbedderDataArray::size_for(length);
        let array = cast::<TaggedHeapObject, Tagged<EmbedderDataArray>, EmbedderDataArray, HeapObject>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                size,
                AllocationType::Young,
                FactoryBase::<Self>::embedder_data_array_map::<Isolate>(this as *mut FactoryBase<Self>).deref(),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        EmbedderDataArray::set_length(array.arrow(), length);
        if length > 0 {
            for i in 0..length {
                // TODO(v8): consider initializing embedded data array with Smi::zero().
                EmbedderDataSlot::initialize(
                    &mut EmbedderDataSlot::new(array, i),
                    TaggedObject::from_tagged_impl(
                        FactoryBase::<Self>::undefined_value(this as *mut FactoryBase<Self>).deref().base.base,
                    ),
                );
            }
        }
        direct_handle_tagged::<Tagged<EmbedderDataArray>, EmbedderDataArray>(array, Self::isolate(this))
    }

    pub unsafe fn new_turboshaft_word32_range_type(
        this: *mut Self,
        from: u32,
        to: u32,
        allocation: AllocationType,
    ) -> Handle<TurboshaftWord32RangeType> {
        let result = Handle::<TurboshaftWord32RangeType>::with_object(
            cast::<TaggedHeapObject, Tagged<TurboshaftWord32RangeType>, TurboshaftWord32RangeType, HeapObject>(
                FactoryBase::<Self>::allocate_raw_with_immortal_map(
                    this as *mut FactoryBase<Self>,
                    size_of::<TurboshaftWord32RangeType>() as i32,
                    allocation,
                    FactoryBase::<Self>::turboshaft_word32range_type_map::<Isolate>(this as *mut FactoryBase<Self>)
                        .deref(),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            ),
            Self::isolate(this),
        );
        TurboshaftWord32RangeType::set_from(result.arrow().arrow(), from);
        TurboshaftWord32RangeType::set_to(result.arrow().arrow(), to);
        result
    }

    pub unsafe fn new_turboshaft_word32_set_type(
        this: *mut Self,
        set_size: u32,
        allocation: AllocationType,
    ) -> Handle<TurboshaftWord32SetType> {
        let result = Handle::<TurboshaftWord32SetType>::with_object(
            cast::<TaggedHeapObject, Tagged<TurboshaftWord32SetType>, TurboshaftWord32SetType, HeapObject>(
                FactoryBase::<Self>::allocate_raw_with_immortal_map(
                    this as *mut FactoryBase<Self>,
                    TurboshaftWord32SetType::size_for(set_size as i32),
                    allocation,
                    FactoryBase::<Self>::turboshaft_word32set_type_map::<Isolate>(this as *mut FactoryBase<Self>)
                        .deref(),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            ),
            Self::isolate(this),
        );
        TurboshaftWord32SetType::set_set_size(result.arrow().arrow(), set_size);
        result
    }

    pub unsafe fn new_turboshaft_word64_range_type(
        this: *mut Self,
        from_high: u32,
        from_low: u32,
        to_high: u32,
        to_low: u32,
        allocation: AllocationType,
    ) -> Handle<TurboshaftWord64RangeType> {
        let result = Handle::<TurboshaftWord64RangeType>::with_object(
            cast::<TaggedHeapObject, Tagged<TurboshaftWord64RangeType>, TurboshaftWord64RangeType, HeapObject>(
                FactoryBase::<Self>::allocate_raw_with_immortal_map(
                    this as *mut FactoryBase<Self>,
                    size_of::<TurboshaftWord64RangeType>() as i32,
                    allocation,
                    FactoryBase::<Self>::turboshaft_word64range_type_map::<Isolate>(this as *mut FactoryBase<Self>)
                        .deref(),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            ),
            Self::isolate(this),
        );
        TurboshaftWord64RangeType::set_from_high(result.arrow().arrow(), from_high);
        TurboshaftWord64RangeType::set_from_low(result.arrow().arrow(), from_low);
        TurboshaftWord64RangeType::set_to_high(result.arrow().arrow(), to_high);
        TurboshaftWord64RangeType::set_to_low(result.arrow().arrow(), to_low);
        result
    }

    pub unsafe fn new_turboshaft_word64_set_type(
        this: *mut Self,
        set_size: u32,
        allocation: AllocationType,
    ) -> Handle<TurboshaftWord64SetType> {
        let result = Handle::<TurboshaftWord64SetType>::with_object(
            cast::<TaggedHeapObject, Tagged<TurboshaftWord64SetType>, TurboshaftWord64SetType, HeapObject>(
                FactoryBase::<Self>::allocate_raw_with_immortal_map(
                    this as *mut FactoryBase<Self>,
                    TurboshaftWord64SetType::size_for(set_size as i32),
                    allocation,
                    FactoryBase::<Self>::turboshaft_word64set_type_map::<Isolate>(this as *mut FactoryBase<Self>)
                        .deref(),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            ),
            Self::isolate(this),
        );
        TurboshaftWord64SetType::set_set_size(result.arrow().arrow(), set_size);
        result
    }

    pub unsafe fn new_turboshaft_float64_range_type(
        this: *mut Self,
        special_values: u32,
        padding: u32,
        min: f64,
        max: f64,
        allocation: AllocationType,
    ) -> Handle<TurboshaftFloat64RangeType> {
        let result = Handle::<TurboshaftFloat64RangeType>::with_object(
            cast::<TaggedHeapObject, Tagged<TurboshaftFloat64RangeType>, TurboshaftFloat64RangeType, HeapObject>(
                FactoryBase::<Self>::allocate_raw_with_immortal_map(
                    this as *mut FactoryBase<Self>,
                    size_of::<TurboshaftFloat64RangeType>() as i32,
                    allocation,
                    FactoryBase::<Self>::turboshaft_float64range_type_map::<Isolate>(this as *mut FactoryBase<Self>)
                        .deref(),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            ),
            Self::isolate(this),
        );
        TurboshaftFloat64Type::set_special_values(
            result.arrow().arrow() as *mut TurboshaftFloat64Type,
            TurboshaftFloatSpecialValues::new(special_values),
        );
        TurboshaftFloat64RangeType::set_min(result.arrow().arrow(), min);
        TurboshaftFloat64RangeType::set_max(result.arrow().arrow(), max);
        result
    }

    pub unsafe fn new_turboshaft_float64_set_type(
        this: *mut Self,
        special_values: u32,
        set_size: u32,
        allocation: AllocationType,
    ) -> Handle<TurboshaftFloat64SetType> {
        let result = Handle::<TurboshaftFloat64SetType>::with_object(
            cast::<TaggedHeapObject, Tagged<TurboshaftFloat64SetType>, TurboshaftFloat64SetType, HeapObject>(
                FactoryBase::<Self>::allocate_raw_with_immortal_map(
                    this as *mut FactoryBase<Self>,
                    TurboshaftFloat64SetType::size_for(set_size as i32),
                    allocation,
                    FactoryBase::<Self>::turboshaft_float64set_type_map::<Isolate>(this as *mut FactoryBase<Self>)
                        .deref(),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            ),
            Self::isolate(this),
        );
        TurboshaftFloat64Type::set_special_values(
            result.arrow().arrow() as *mut TurboshaftFloat64Type,
            TurboshaftFloatSpecialValues::new(special_values),
        );
        TurboshaftFloat64SetType::set_set_size(result.arrow().arrow(), set_size);
        result
    }

    pub unsafe fn new_turbofan_bitset_type(
        this: *mut Self,
        bitset_low: u32,
        bitset_high: u32,
        allocation: AllocationType,
    ) -> Handle<TurbofanBitsetType> {
        let result = Handle::<TurbofanBitsetType>::with_object(
            cast::<TaggedHeapObject, Tagged<TurbofanBitsetType>, TurbofanBitsetType, HeapObject>(
                FactoryBase::<Self>::allocate_raw_with_immortal_map(
                    this as *mut FactoryBase<Self>,
                    size_of::<TurbofanBitsetType>() as i32,
                    allocation,
                    FactoryBase::<Self>::turbofan_bitset_type_map::<Isolate>(this as *mut FactoryBase<Self>).deref(),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            ),
            Self::isolate(this),
        );
        TurbofanBitsetType::set_bitset_low(result.arrow().arrow(), TurbofanTypeLowBits::new(bitset_low));
        TurbofanBitsetType::set_bitset_high(result.arrow().arrow(), TurbofanTypeHighBits::new(bitset_high));
        result
    }

    pub unsafe fn new_turbofan_union_type(
        this: *mut Self,
        type1: DirectHandle<TurbofanType>,
        type2: DirectHandle<TurbofanType>,
        allocation: AllocationType,
    ) -> Handle<TurbofanUnionType> {
        let result = Handle::<TurbofanUnionType>::with_object(
            cast::<TaggedHeapObject, Tagged<TurbofanUnionType>, TurbofanUnionType, HeapObject>(
                FactoryBase::<Self>::allocate_raw_with_immortal_map(
                    this as *mut FactoryBase<Self>,
                    size_of::<TurbofanUnionType>() as i32,
                    allocation,
                    FactoryBase::<Self>::turbofan_union_type_map::<Isolate>(this as *mut FactoryBase<Self>).deref(),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            ),
            Self::isolate(this),
        );
        TurbofanUnionType::set_type1(result.arrow().arrow(), type1.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        TurbofanUnionType::set_type2(result.arrow().arrow(), type2.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        result
    }

    pub unsafe fn new_turbofan_range_type(
        this: *mut Self,
        min: f64,
        max: f64,
        allocation: AllocationType,
    ) -> Handle<TurbofanRangeType> {
        let result = Handle::<TurbofanRangeType>::with_object(
            cast::<TaggedHeapObject, Tagged<TurbofanRangeType>, TurbofanRangeType, HeapObject>(
                FactoryBase::<Self>::allocate_raw_with_immortal_map(
                    this as *mut FactoryBase<Self>,
                    size_of::<TurbofanRangeType>() as i32,
                    allocation,
                    FactoryBase::<Self>::turbofan_range_type_map::<Isolate>(this as *mut FactoryBase<Self>).deref(),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            ),
            Self::isolate(this),
        );
        TurbofanRangeType::set_min(result.arrow().arrow(), min);
        TurbofanRangeType::set_max(result.arrow().arrow(), max);
        result
    }

    pub unsafe fn new_turbofan_heap_constant_type(
        this: *mut Self,
        constant: DirectHandle<HeapObject>,
        allocation: AllocationType,
    ) -> Handle<TurbofanHeapConstantType> {
        let result = Handle::<TurbofanHeapConstantType>::with_object(
            cast::<TaggedHeapObject, Tagged<TurbofanHeapConstantType>, TurbofanHeapConstantType, HeapObject>(
                FactoryBase::<Self>::allocate_raw_with_immortal_map(
                    this as *mut FactoryBase<Self>,
                    size_of::<TurbofanHeapConstantType>() as i32,
                    allocation,
                    FactoryBase::<Self>::turbofan_heap_constant_type_map::<Isolate>(this as *mut FactoryBase<Self>)
                        .deref(),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            ),
            Self::isolate(this),
        );
        TurbofanHeapConstantType::set_constant(
            result.arrow().arrow(),
            constant.deref_heap_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        result
    }

    pub unsafe fn new_turbofan_other_number_constant_type(
        this: *mut Self,
        constant: f64,
        allocation: AllocationType,
    ) -> Handle<TurbofanOtherNumberConstantType> {
        let result = Handle::<TurbofanOtherNumberConstantType>::with_object(
            cast::<
                TaggedHeapObject,
                Tagged<TurbofanOtherNumberConstantType>,
                TurbofanOtherNumberConstantType,
                HeapObject,
            >(FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                size_of::<TurbofanOtherNumberConstantType>() as i32,
                allocation,
                FactoryBase::<Self>::turbofan_other_number_constant_type_map::<Isolate>(this as *mut FactoryBase<Self>)
                    .deref(),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            )),
            Self::isolate(this),
        );
        TurbofanOtherNumberConstantType::set_constant(result.arrow().arrow(), constant);
        result
    }

    pub unsafe fn new_on_heap_basic_block_profiler_data(
        this: *mut Self,
        block_ids: DirectHandleByteArrayFixedInt32Array,
        counts: DirectHandleByteArrayFixedUInt32Array,
        branches: DirectHandle<PodArrayI32>,
        name: DirectHandle<String>,
        schedule: DirectHandle<String>,
        code: DirectHandle<String>,
        hash: i32,
        allocation: AllocationType,
    ) -> Handle<OnHeapBasicBlockProfilerData> {
        let result = Handle::<OnHeapBasicBlockProfilerData>::with_object(
            cast::<TaggedHeapObject, Tagged<OnHeapBasicBlockProfilerData>, OnHeapBasicBlockProfilerData, HeapObject>(
                FactoryBase::<Self>::allocate_raw_with_immortal_map(
                    this as *mut FactoryBase<Self>,
                    size_of::<OnHeapBasicBlockProfilerData>() as i32,
                    allocation,
                    FactoryBase::<Self>::on_heap_basic_block_profiler_data_map::<Isolate>(
                        this as *mut FactoryBase<Self>,
                    )
                    .deref(),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            ),
            Self::isolate(this),
        );
        let mode: WriteBarrierMode = if matches!(allocation, AllocationType::Young) {
            WriteBarrierMode::SKIP_WRITE_BARRIER
        } else {
            WriteBarrierMode::UPDATE_WRITE_BARRIER
        };
        OnHeapBasicBlockProfilerData::set_block_ids(
            result.arrow().arrow(),
            <Tagged<ByteArray>>::from_tagged::<FixedIntegerArrayBase<i32, ByteArray>>(block_ids.deref()),
            mode,
        );
        OnHeapBasicBlockProfilerData::set_counts(
            result.arrow().arrow(),
            <Tagged<ByteArray>>::from_tagged::<FixedIntegerArrayBase<u32, ByteArray>>(counts.deref()),
            mode,
        );
        OnHeapBasicBlockProfilerData::set_branches(
            result.arrow().arrow(),
            <Tagged<ByteArray>>::from_tagged::<PodArrayI32>(branches.deref()),
            mode,
        );
        OnHeapBasicBlockProfilerData::set_name(result.arrow().arrow(), name.deref(), mode);
        OnHeapBasicBlockProfilerData::set_schedule(result.arrow().arrow(), schedule.deref(), mode);
        OnHeapBasicBlockProfilerData::set_code(result.arrow().arrow(), code.deref(), mode);
        OnHeapBasicBlockProfilerData::set_hash(result.arrow().arrow(), Smi::from_int(hash));
        result
    }

    /// Allocate a new fixed double array with hole values.
    pub unsafe fn new_fixed_double_array_with_holes(this: *mut Self, length: u32) -> DirectHandle<FixedArrayBase> {
        let array = DirectHandle::<FixedArrayBase>::from_handle(FactoryBase::<Self>::new_fixed_double_array(
            this as *mut FactoryBase<Self>,
            length,
            AllocationType::Young,
        ));
        if length > 0 {
            FixedDoubleArray::fill_with_holes(
                cast::<DirectHandle<FixedArrayBase>, DirectHandle<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
                    array,
                )
                .arrow()
                .arrow()
                .arrow(),
                0,
                length,
            );
        }
        array
    }

    pub unsafe fn new_small_ordered_hash_set(
        this: *mut Self,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle<SmallOrderedHashSet> {
        Self::allocate_small_ordered_hash_table::<SmallOrderedHashSet>(
            this,
            DirectHandle::<Map>::from_handle(FactoryBase::<Self>::small_ordered_hash_set_map::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
            capacity,
            allocation,
        )
    }

    pub unsafe fn new_small_ordered_hash_map(
        this: *mut Self,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle<SmallOrderedHashMap> {
        Self::allocate_small_ordered_hash_table::<SmallOrderedHashMap>(
            this,
            DirectHandle::<Map>::from_handle(FactoryBase::<Self>::small_ordered_hash_map_map::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
            capacity,
            allocation,
        )
    }

    pub unsafe fn new_small_ordered_name_dictionary(
        this: *mut Self,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle<SmallOrderedNameDictionary> {
        let dict = Self::allocate_small_ordered_hash_table::<SmallOrderedNameDictionary>(
            this,
            DirectHandle::<Map>::from_handle(FactoryBase::<Self>::small_ordered_name_dictionary_map::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
            capacity,
            allocation,
        );
        SmallOrderedNameDictionary::set_hash(dict.arrow().arrow(), PropertyArray::NO_HASH_SENTINEL);
        dict
    }

    pub unsafe fn new_ordered_hash_set(this: *mut Self) -> Handle<OrderedHashSet> {
        OrderedHashSet::allocate(Self::isolate(this), ordered_hash_table::INITIAL_CAPACITY, AllocationType::Young)
            .to_handle_checked()
    }

    pub unsafe fn new_ordered_hash_map(this: *mut Self) -> Handle<OrderedHashMap> {
        OrderedHashMap::allocate(Self::isolate(this), ordered_hash_table::INITIAL_CAPACITY, AllocationType::Young)
            .to_handle_checked()
    }

    /// Allocates a NameDictionary with an internal capacity calculated such that
    /// |at_least_space_for| entries can be added without reallocating.
    pub unsafe fn new_name_dictionary(this: *mut Self, at_least_space_for: i32) -> DirectHandle<NameDictionary> {
        DirectHandle::from_handle(NameDictionary::make::<Isolate>(
            Self::isolate(this),
            at_least_space_for,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        ))
    }

    /// Create a new PropertyDescriptorObject struct.
    pub unsafe fn new_property_descriptor_object(this: *mut Self) -> DirectHandle<PropertyDescriptorObject> {
        FactoryBase::<Self>::make::<PropertyDescriptorObject, Isolate, { AllocationType::Young as u8 }>(
            this as *mut FactoryBase<Self>,
        )
    }

    pub unsafe fn create_canonical_empty_swiss_name_dictionary(this: *mut Self) -> DirectHandle<SwissNameDictionary> {
        // This function is only supposed to be used to create the canonical empty
        // version and should not be used afterwards.
        let roots = ReadOnlyRoots::from_isolate(Self::isolate(this));
        let empty_meta_table = DirectHandle::<ByteArray>::from_handle(FactoryBase::<Self>::new_byte_array(
            this as *mut FactoryBase<Self>,
            SwissNameDictionary::META_TABLE_ENUMERATION_DATA_START_INDEX,
            AllocationType::ReadOnly,
            AllocationAlignment::TaggedAligned,
        ));
        let map = <Tagged<Map>>::from_tagged_read_only(roots.swiss_name_dictionary_map());
        let size = SwissNameDictionary::size_for(0) as i32;
        let obj = FactoryBase::<Self>::allocate_raw_with_immortal_map(
            this as *mut FactoryBase<Self>,
            size,
            AllocationType::ReadOnly,
            map,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result = cast::<TaggedHeapObject, Tagged<SwissNameDictionary>, SwissNameDictionary, HeapObject>(obj);
        SwissNameDictionary::initialize_isolate(result.arrow(), Self::isolate(this), empty_meta_table.deref(), 0);
        direct_handle_tagged::<Tagged<SwissNameDictionary>, SwissNameDictionary>(result, Self::isolate(this))
    }

    /// Finds the internalized copy for string in the string table.
    /// If not found, a new string is added to the table and returned.
    /// Internalized strings are created in the old generation (data space).
    pub unsafe fn internalize_utf8_string(
        this: *mut Self,
        str_: basic_string_view<i8, CharTraitsI8>,
    ) -> Handle<String> {
        let utf8_data = one_byte_vector_with_length(str_.data(), str_.size());
        rt::local!(decoder = Utf8Decoder::construct(utf8_data));
        if (*decoder).base.is_ascii() {
            return Handle::from_handle::<InternalizedString>(FactoryBase::<Self>::internalize_string_u8::<Isolate>(
                this as *mut FactoryBase<Self>,
                utf8_data,
            ));
        }
        if (*decoder).base.is_one_byte() {
            rt::scoped!(
                UniquePtrU8ArrayU8,
                buffer = UniquePtrU8ArrayU8::with_ptr(rt::operator_new(rt::array_size::<u8>(
                    (*decoder).base.utf16_length() as usize,
                    0
                )) as *mut u8)
            );
            Utf8DecoderBase::<Utf8Decoder>::decode::<
                { Utf8DfaDecoder::ACCEPT },
                Utf8DfaDecoder,
                { DecoderTraitsUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES },
            >(decoder as *mut Utf8DecoderBase<Utf8Decoder>, buffer.get(), utf8_data);
            return Handle::from_handle::<InternalizedString>(FactoryBase::<Self>::internalize_string_u8::<Isolate>(
                this as *mut FactoryBase<Self>,
                ConstVector::<u8>::with_data(buffer.get(), (*decoder).base.utf16_length() as usize),
            ));
        }
        rt::scoped!(
            UniquePtrU16ArrayU16,
            buffer = UniquePtrU16ArrayU16::with_ptr(rt::operator_new(rt::array_size::<u16>(
                (*decoder).base.utf16_length() as usize,
                0
            )) as *mut u16)
        );
        Utf8DecoderBase::<Utf8Decoder>::decode_u16::<
            { Utf8DfaDecoder::ACCEPT },
            Utf8DfaDecoder,
            { DecoderTraitsUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES },
        >(decoder as *mut Utf8DecoderBase<Utf8Decoder>, buffer.get(), utf8_data);
        Handle::from_handle::<InternalizedString>(FactoryBase::<Self>::internalize_string_u16::<Isolate>(
            this as *mut FactoryBase<Self>,
            ConstVector::<u16>::with_data(buffer.get(), (*decoder).base.utf16_length() as usize),
        ))
    }
}

pub unsafe fn throw_invalid_encoded_string_bytes(isolate: *mut Isolate, message: MessageTemplate) {
    let error_obj =
        DirectHandle::<JSObject>::from_handle(Factory::new_wasm_runtime_error(Isolate::factory(isolate), message));
    JSObject::add_property(
        isolate,
        error_obj,
        DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::wasm_uncatchable_symbol::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        DirectHandle::<Object>::from_handle_true(FactoryBase::<Factory>::true_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
        NONE,
    );
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(error_obj.deref().base.base),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonSharedStringPolicy {
    pub _empty: u8,
}

impl NonSharedStringPolicy {
    #[inline]
    pub unsafe fn allocate_one_byte_string(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<SeqOneByteString> {
        FactoryBase::<Factory>::new_raw_one_byte_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length,
            allocation,
            AllocationHint::new(),
        )
    }

    #[inline]
    pub unsafe fn allocate_two_byte_string(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<SeqTwoByteString> {
        FactoryBase::<Factory>::new_raw_two_byte_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length,
            allocation,
            AllocationHint::new(),
        )
    }
}

pub trait AllocateOneByteString: Sized {
    unsafe fn allocate_one_byte_string(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<SeqOneByteString>;
}

impl AllocateOneByteString for NonSharedStringPolicy {
    #[inline(always)]
    unsafe fn allocate_one_byte_string(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<SeqOneByteString> {
        NonSharedStringPolicy::allocate_one_byte_string(isolate, length, allocation)
    }
}

pub trait AllocateTwoByteString: Sized {
    unsafe fn allocate_two_byte_string(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<SeqTwoByteString>;
}

impl AllocateTwoByteString for NonSharedStringPolicy {
    #[inline(always)]
    unsafe fn allocate_two_byte_string(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<SeqTwoByteString> {
        NonSharedStringPolicy::allocate_two_byte_string(isolate, length, allocation)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringPolicy {
    pub _empty: u8,
}

impl SharedStringPolicy {
    #[inline]
    pub unsafe fn allocate_one_byte_string(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<SeqOneByteString> {
        FactoryBase::<Factory>::new_raw_shared_one_byte_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length,
        )
    }

    #[inline]
    pub unsafe fn allocate_two_byte_string(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<SeqTwoByteString> {
        FactoryBase::<Factory>::new_raw_shared_two_byte_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length,
        )
    }
}

impl AllocateOneByteString for SharedStringPolicy {
    #[inline(always)]
    unsafe fn allocate_one_byte_string(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<SeqOneByteString> {
        SharedStringPolicy::allocate_one_byte_string(isolate, length, allocation)
    }
}

impl AllocateTwoByteString for SharedStringPolicy {
    #[inline(always)]
    unsafe fn allocate_two_byte_string(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<SeqTwoByteString> {
        SharedStringPolicy::allocate_two_byte_string(isolate, length, allocation)
    }
}

pub unsafe fn new_string_from_bytes<PeekBytes: Copy, StringPolicy: Copy>(
    isolate: *mut Isolate,
    peek_bytes: PeekBytes,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String>
where
    PeekBytes: Call_3,
    StringPolicy: AllocateOneByteString + AllocateTwoByteString,
{
    let mut decoder = Wtf16Decoder::new(<PeekBytes as Call_3>::call(&raw const peek_bytes));
    if decoder.is_invalid() {
        if !matches!(message, MessageTemplate::None) {
            throw_invalid_encoded_string_bytes(isolate, message);
        }
        return MaybeHandle::new();
    }
    if decoder.utf16_length() == 0 {
        return MaybeHandle::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>));
    }
    synchronization_point!(basic_string_view::<i8, CharTraitsI8> {
        __data: c"NewStringFromBytes".as_ptr(),
        __size: 18,
        _of: std::marker::PhantomData
    });
    if decoder.is_one_byte() {
        if decoder.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Wtf16Decoder::decode::<u8>(
                &raw mut decoder,
                &raw mut codepoint as *mut u8,
                <PeekBytes as Call_3>::call(&raw const peek_bytes),
            );
            return MaybeHandle::from_handle::<String>(
                FactoryBase::<Factory>::lookup_single_character_string_from_code(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !<StringPolicy as AllocateOneByteString>::allocate_one_byte_string(
            isolate,
            decoder.utf16_length(),
            allocation,
        )
        .to(&raw mut result)
        {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.deref().base, allocation));
        Wtf16Decoder::decode::<u8>(
            &raw mut decoder,
            SeqOneByteString::get_chars(result.arrow().arrow(), no_gc),
            <PeekBytes as Call_3>::call(&raw const peek_bytes),
        );
        return MaybeHandle::from_handle::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !<StringPolicy as AllocateTwoByteString>::allocate_two_byte_string(isolate, decoder.utf16_length(), allocation)
        .to(&raw mut result)
    {
        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    let _publish_guard =
        rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.deref().base, allocation));
    Wtf16Decoder::decode::<u16>(
        &raw mut decoder,
        SeqTwoByteString::get_chars(result.arrow().arrow(), no_gc),
        <PeekBytes as Call_3>::call(&raw const peek_bytes),
    );
    MaybeHandle::from_handle::<SeqTwoByteString>(result)
}

pub unsafe fn new_string_from_bytes_strict_utf8_decoder<PeekBytes: Copy, StringPolicy: Copy>(
    isolate: *mut Isolate,
    peek_bytes: PeekBytes,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String>
where
    PeekBytes: Call,
    StringPolicy: AllocateOneByteString + AllocateTwoByteString,
{
    rt::local!(decoder = StrictUtf8Decoder::construct(<PeekBytes as Call>::call(&raw const peek_bytes)));
    if (*decoder).is_invalid() {
        if !matches!(message, MessageTemplate::None) {
            throw_invalid_encoded_string_bytes(isolate, message);
        }
        return MaybeHandle::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>));
    }
    synchronization_point!(basic_string_view::<i8, CharTraitsI8> {
        __data: c"NewStringFromBytes".as_ptr(),
        __size: 18,
        _of: std::marker::PhantomData
    });
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase::<StrictUtf8Decoder>::decode::<
                { Utf8DfaDecoder::ACCEPT },
                Utf8DfaDecoder,
                { DecoderTraitsStrictUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES },
            >(
                decoder as *mut Utf8DecoderBase<StrictUtf8Decoder>,
                &raw mut codepoint as *mut u8,
                <PeekBytes as Call>::call(&raw const peek_bytes),
            );
            return MaybeHandle::from_handle::<String>(
                FactoryBase::<Factory>::lookup_single_character_string_from_code(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !<StringPolicy as AllocateOneByteString>::allocate_one_byte_string(
            isolate,
            (*decoder).base.utf16_length() as u32,
            allocation,
        )
        .to(&raw mut result)
        {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.deref().base, allocation));
        Utf8DecoderBase::<StrictUtf8Decoder>::decode::<
            { Utf8DfaDecoder::ACCEPT },
            Utf8DfaDecoder,
            { DecoderTraitsStrictUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES },
        >(
            decoder as *mut Utf8DecoderBase<StrictUtf8Decoder>,
            SeqOneByteString::get_chars(result.arrow().arrow(), no_gc),
            <PeekBytes as Call>::call(&raw const peek_bytes),
        );
        return MaybeHandle::from_handle::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !<StringPolicy as AllocateTwoByteString>::allocate_two_byte_string(
        isolate,
        (*decoder).base.utf16_length() as u32,
        allocation,
    )
    .to(&raw mut result)
    {
        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    let _publish_guard =
        rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.deref().base, allocation));
    Utf8DecoderBase::<StrictUtf8Decoder>::decode_u16::<
        { Utf8DfaDecoder::ACCEPT },
        Utf8DfaDecoder,
        { DecoderTraitsStrictUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES },
    >(
        decoder as *mut Utf8DecoderBase<StrictUtf8Decoder>,
        SeqTwoByteString::get_chars(result.arrow().arrow(), no_gc),
        <PeekBytes as Call>::call(&raw const peek_bytes),
    );
    MaybeHandle::from_handle::<SeqTwoByteString>(result)
}

pub trait NewStringFromBytes<PeekBytes, Decoder, StringPolicy>: Sized {
    unsafe fn new_string_from_bytes(
        isolate: *mut Isolate,
        peek_bytes: PeekBytes,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String>;
}

pub unsafe fn new_string_from_bytes_utf8_decoder<PeekBytes: Copy, StringPolicy: Copy>(
    isolate: *mut Isolate,
    peek_bytes: PeekBytes,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String>
where
    PeekBytes: Call,
    StringPolicy: AllocateOneByteString + AllocateTwoByteString,
{
    rt::local!(decoder = Utf8Decoder::construct(<PeekBytes as Call>::call(&raw const peek_bytes)));
    if (*decoder).is_invalid() {
        if !matches!(message, MessageTemplate::None) {
            throw_invalid_encoded_string_bytes(isolate, message);
        }
        return MaybeHandle::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>));
    }
    synchronization_point!(basic_string_view::<i8, CharTraitsI8> {
        __data: c"NewStringFromBytes".as_ptr(),
        __size: 18,
        _of: std::marker::PhantomData
    });
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase::<Utf8Decoder>::decode::<
                { Utf8DfaDecoder::ACCEPT },
                Utf8DfaDecoder,
                { DecoderTraitsUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES },
            >(
                decoder as *mut Utf8DecoderBase<Utf8Decoder>,
                &raw mut codepoint as *mut u8,
                <PeekBytes as Call>::call(&raw const peek_bytes),
            );
            return MaybeHandle::from_handle::<String>(
                FactoryBase::<Factory>::lookup_single_character_string_from_code(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !<StringPolicy as AllocateOneByteString>::allocate_one_byte_string(
            isolate,
            (*decoder).base.utf16_length() as u32,
            allocation,
        )
        .to(&raw mut result)
        {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.deref().base, allocation));
        Utf8DecoderBase::<Utf8Decoder>::decode::<
            { Utf8DfaDecoder::ACCEPT },
            Utf8DfaDecoder,
            { DecoderTraitsUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES },
        >(
            decoder as *mut Utf8DecoderBase<Utf8Decoder>,
            SeqOneByteString::get_chars(result.arrow().arrow(), no_gc),
            <PeekBytes as Call>::call(&raw const peek_bytes),
        );
        return MaybeHandle::from_handle::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !<StringPolicy as AllocateTwoByteString>::allocate_two_byte_string(
        isolate,
        (*decoder).base.utf16_length() as u32,
        allocation,
    )
    .to(&raw mut result)
    {
        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    let _publish_guard =
        rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.deref().base, allocation));
    Utf8DecoderBase::<Utf8Decoder>::decode_u16::<
        { Utf8DfaDecoder::ACCEPT },
        Utf8DfaDecoder,
        { DecoderTraitsUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES },
    >(
        decoder as *mut Utf8DecoderBase<Utf8Decoder>,
        SeqTwoByteString::get_chars(result.arrow().arrow(), no_gc),
        <PeekBytes as Call>::call(&raw const peek_bytes),
    );
    MaybeHandle::from_handle::<SeqTwoByteString>(result)
}

pub unsafe fn new_string_from_bytes_wtf8_decoder<PeekBytes: Copy, StringPolicy: Copy>(
    isolate: *mut Isolate,
    peek_bytes: PeekBytes,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String>
where
    PeekBytes: Call,
    StringPolicy: AllocateOneByteString + AllocateTwoByteString,
{
    rt::local!(decoder = Wtf8Decoder::construct(<PeekBytes as Call>::call(&raw const peek_bytes)));
    if (*decoder).is_invalid() {
        if !matches!(message, MessageTemplate::None) {
            throw_invalid_encoded_string_bytes(isolate, message);
        }
        return MaybeHandle::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>));
    }
    synchronization_point!(basic_string_view::<i8, CharTraitsI8> {
        __data: c"NewStringFromBytes".as_ptr(),
        __size: 18,
        _of: std::marker::PhantomData
    });
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase::<Wtf8Decoder>::decode::<
                { GeneralizedUtf8DfaDecoder::ACCEPT },
                GeneralizedUtf8DfaDecoder,
                { DecoderTraitsWtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES },
            >(
                decoder as *mut Utf8DecoderBase<Wtf8Decoder>,
                &raw mut codepoint as *mut u8,
                <PeekBytes as Call>::call(&raw const peek_bytes),
            );
            return MaybeHandle::from_handle::<String>(
                FactoryBase::<Factory>::lookup_single_character_string_from_code(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !<StringPolicy as AllocateOneByteString>::allocate_one_byte_string(
            isolate,
            (*decoder).base.utf16_length() as u32,
            allocation,
        )
        .to(&raw mut result)
        {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.deref().base, allocation));
        Utf8DecoderBase::<Wtf8Decoder>::decode::<
            { GeneralizedUtf8DfaDecoder::ACCEPT },
            GeneralizedUtf8DfaDecoder,
            { DecoderTraitsWtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES },
        >(
            decoder as *mut Utf8DecoderBase<Wtf8Decoder>,
            SeqOneByteString::get_chars(result.arrow().arrow(), no_gc),
            <PeekBytes as Call>::call(&raw const peek_bytes),
        );
        return MaybeHandle::from_handle::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !<StringPolicy as AllocateTwoByteString>::allocate_two_byte_string(
        isolate,
        (*decoder).base.utf16_length() as u32,
        allocation,
    )
    .to(&raw mut result)
    {
        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    let _publish_guard =
        rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.deref().base, allocation));
    Utf8DecoderBase::<Wtf8Decoder>::decode_u16::<
        { GeneralizedUtf8DfaDecoder::ACCEPT },
        GeneralizedUtf8DfaDecoder,
        { DecoderTraitsWtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES },
    >(
        decoder as *mut Utf8DecoderBase<Wtf8Decoder>,
        SeqTwoByteString::get_chars(result.arrow().arrow(), no_gc),
        <PeekBytes as Call>::call(&raw const peek_bytes),
    );
    MaybeHandle::from_handle::<SeqTwoByteString>(result)
}

impl<PeekBytes: Copy, StringPolicy: Copy> NewStringFromBytes<PeekBytes, StrictUtf8Decoder, StringPolicy>
    for *mut Isolate
where
    PeekBytes: Call,
    StringPolicy: AllocateOneByteString + AllocateTwoByteString,
{
    #[inline(always)]
    unsafe fn new_string_from_bytes(
        isolate: Self,
        peek_bytes: PeekBytes,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String> {
        new_string_from_bytes_strict_utf8_decoder::<PeekBytes, StringPolicy>(isolate, peek_bytes, allocation, message)
    }
}

impl<PeekBytes: Copy, StringPolicy: Copy> NewStringFromBytes<PeekBytes, Utf8Decoder, StringPolicy> for *mut Isolate
where
    PeekBytes: Call,
    StringPolicy: AllocateOneByteString + AllocateTwoByteString,
{
    #[inline(always)]
    unsafe fn new_string_from_bytes(
        isolate: Self,
        peek_bytes: PeekBytes,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String> {
        new_string_from_bytes_utf8_decoder::<PeekBytes, StringPolicy>(isolate, peek_bytes, allocation, message)
    }
}

impl<PeekBytes: Copy, StringPolicy: Copy> NewStringFromBytes<PeekBytes, Wtf8Decoder, StringPolicy> for *mut Isolate
where
    PeekBytes: Call,
    StringPolicy: AllocateOneByteString + AllocateTwoByteString,
{
    #[inline(always)]
    unsafe fn new_string_from_bytes(
        isolate: Self,
        peek_bytes: PeekBytes,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String> {
        new_string_from_bytes_wtf8_decoder::<PeekBytes, StringPolicy>(isolate, peek_bytes, allocation, message)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilder {
    pub _empty: u8,
}

impl StringBuilder {
    #[inline]
    pub unsafe fn build<PeekBytes: Copy, Decoder: Copy>(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: PeekBytes,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String>
    where
        *mut Isolate: NewStringFromBytes<PeekBytes, Decoder, NonSharedStringPolicy>,
    {
        <*mut Isolate as NewStringFromBytes<PeekBytes, Decoder, NonSharedStringPolicy>>::new_string_from_bytes(
            isolate, peek_bytes, allocation, message,
        )
    }
}

pub trait Build<PeekBytes, Decoder>: Sized {
    unsafe fn build(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: PeekBytes,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String>;
}

impl<PeekBytes: Copy, Decoder: Copy> Build<PeekBytes, Decoder> for StringBuilder
where
    *mut Isolate: NewStringFromBytes<PeekBytes, Decoder, NonSharedStringPolicy>,
{
    #[inline(always)]
    unsafe fn build(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: PeekBytes,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String> {
        StringBuilder::build::<PeekBytes, Decoder>(this, isolate, peek_bytes, allocation, message)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringBuilder {
    pub _empty: u8,
}

impl SharedStringBuilder {
    #[inline]
    pub unsafe fn build<PeekBytes: Copy, Decoder: Copy>(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: PeekBytes,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String>
    where
        *mut Isolate: NewStringFromBytes<PeekBytes, Decoder, SharedStringPolicy>,
    {
        <*mut Isolate as NewStringFromBytes<PeekBytes, Decoder, SharedStringPolicy>>::new_string_from_bytes(
            isolate, peek_bytes, allocation, message,
        )
    }
}

impl<PeekBytes: Copy, Decoder: Copy> Build<PeekBytes, Decoder> for SharedStringBuilder
where
    *mut Isolate: NewStringFromBytes<PeekBytes, Decoder, SharedStringPolicy>,
{
    #[inline(always)]
    unsafe fn build(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: PeekBytes,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String> {
        SharedStringBuilder::build::<PeekBytes, Decoder>(this, isolate, peek_bytes, allocation, message)
    }
}

pub unsafe fn new_string_from_utf8_variant<PeekBytes: Copy, StringBuilder: Copy>(
    isolate: *mut Isolate,
    peek_bytes: PeekBytes,
    utf8_variant: Utf8Variant,
    mut string_builder: StringBuilder,
    allocation: AllocationType,
) -> MaybeHandle<String>
where
    StringBuilder: Build<PeekBytes, Utf8Decoder> + Build<PeekBytes, StrictUtf8Decoder> + Build<PeekBytes, Wtf8Decoder>,
{
    match utf8_variant {
        Utf8Variant::LossyUtf8 => <StringBuilder as Build<PeekBytes, Utf8Decoder>>::build(
            &raw mut string_builder,
            isolate,
            peek_bytes,
            allocation,
            MessageTemplate::None,
        ),
        Utf8Variant::Utf8 => <StringBuilder as Build<PeekBytes, StrictUtf8Decoder>>::build(
            &raw mut string_builder,
            isolate,
            peek_bytes,
            allocation,
            MessageTemplate::WasmTrapStringInvalidUtf8,
        ),
        Utf8Variant::Utf8NoTrap => <StringBuilder as Build<PeekBytes, StrictUtf8Decoder>>::build(
            &raw mut string_builder,
            isolate,
            peek_bytes,
            allocation,
            MessageTemplate::None,
        ),
        Utf8Variant::Wtf8 => <StringBuilder as Build<PeekBytes, Wtf8Decoder>>::build(
            &raw mut string_builder,
            isolate,
            peek_bytes,
            allocation,
            MessageTemplate::WasmTrapStringInvalidWtf8,
        ),
    }
}

#[inline]
pub unsafe fn copy_bytes(ret: *mut UniqueArray<u8>, src: *const i8, length: usize) {
    <UniqueArray<u8>>::new_for_overwrite(ret, length);
    let _copy = rt::guard(ret);
    relaxed_memcpy(<UniqueArray<u8>>::data(ret) as *mut i8, src, length);
    core::mem::forget(_copy);
}

#[inline]
pub unsafe fn copy_code_units(ret: *mut UniqueArray<u16>, src: *const i16, length: usize) {
    <UniqueArray<u16>>::new_for_overwrite(ret, length);
    let _copy = rt::guard(ret);
    for i in 0..length {
        let dest = <UniqueArray<u16>>::data(ret).add(i) as *mut i16;
        relaxed_store_i16(dest, relaxed_load_i16(src.add(i)));
    }
    core::mem::forget(_copy);
}

impl Factory {
    pub unsafe fn new_string_from_utf8_u8_unicode_config(
        this: *mut Self,
        mut string: ConstVector<u8>,
        mut config: UnicodeConfig,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        if string.size() > MAX_INT as usize {
            // The Utf8Decode can't handle longer inputs, and we couldn't create
            // strings from them anyway.
            throw_new_error_4!(Self::isolate(this));
        }
        rt::scoped!(UniqueArray<u8>, private_copy = <UniqueArray<u8>>::new());
        if config.source_shared() {
            {
                rt::temp!(t, UniqueArray<u8>);
                copy_bytes(t.p(), string.data() as *const i8, string.size());
                <UniqueArray<u8>>::assign(&raw mut private_copy, t.live());
            }
        }
        let peek_bytes = FactoryNewStringFromUtf8Closure {
            config: &raw mut config,
            private_copy: &raw mut private_copy,
            string: &raw mut string,
        };
        if config.dest_shared() {
            return new_string_from_utf8_variant::<FactoryNewStringFromUtf8Closure, SharedStringBuilder>(
                Self::isolate(this),
                peek_bytes,
                config.variant(),
                SharedStringBuilder { _empty: 0 },
                AllocationType::SharedOld,
            );
        }
        new_string_from_utf8_variant::<FactoryNewStringFromUtf8Closure, StringBuilder>(
            Self::isolate(this),
            peek_bytes,
            config.variant(),
            StringBuilder { _empty: 0 },
            allocation,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryNewStringFromUtf8Closure {
    pub config: *mut UnicodeConfig,
    pub private_copy: *mut UniqueArray<u8>,
    pub string: *mut ConstVector<u8>,
}

impl FactoryNewStringFromUtf8Closure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> ConstVector<u8> {
        if (*(*this).config).source_shared() {
            return ConstVector::from_span_2(<UniqueArray<u8>>::as_span((*this).private_copy));
        }
        *(*this).string
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self) -> ConstVector<u8>;
}

impl Call for FactoryNewStringFromUtf8Closure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> ConstVector<u8> { FactoryNewStringFromUtf8Closure::call(this) }
}

impl Factory {
    /// UTF8 strings are allocated in old space when used for regexp literal
    /// patterns and flags in the parser.
    pub unsafe fn new_string_from_utf8(
        this: *mut Self,
        str_: basic_string_view<i8, CharTraitsI8>,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        Self::new_string_from_utf8_u8(
            this,
            one_byte_vector_with_length(str_.data(), str_.size()),
            Utf8Variant::LossyUtf8,
            allocation,
        )
    }

    pub unsafe fn new_string_from_utf8_wasm_array(
        this: *mut Self,
        mut array: DirectHandle<WasmArray>,
        mut start: u32,
        end: u32,
        mut config: UnicodeConfig,
    ) -> MaybeDirectHandle<String> {
        // {end - start} can never be more than what the Utf8Decoder can handle.
        let mut length = end.wrapping_sub(start);
        rt::scoped!(UniqueArray<u8>, private_copy = <UniqueArray<u8>>::new());
        if config.source_shared() {
            {
                rt::temp!(t, UniqueArray<u8>);
                copy_bytes(
                    t.p(),
                    WasmArray::element_address(array.arrow().arrow().arrow(), start) as *const i8,
                    length as usize,
                );
                <UniqueArray<u8>>::assign(&raw mut private_copy, t.live());
            }
        }
        let peek_bytes = FactoryNewStringFromUtf8Closure_2 {
            config: &raw mut config,
            private_copy: &raw mut private_copy,
            array: &raw mut array,
            start: &raw mut start,
            length: &raw mut length,
        };
        if config.dest_shared() {
            return MaybeDirectHandle::from_maybe_handle(new_string_from_utf8_variant::<
                FactoryNewStringFromUtf8Closure_2,
                SharedStringBuilder,
            >(
                Self::isolate(this),
                peek_bytes,
                config.variant(),
                SharedStringBuilder { _empty: 0 },
                AllocationType::SharedOld,
            ));
        }
        MaybeDirectHandle::from_maybe_handle(new_string_from_utf8_variant::<
            FactoryNewStringFromUtf8Closure_2,
            StringBuilder,
        >(
            Self::isolate(this),
            peek_bytes,
            config.variant(),
            StringBuilder { _empty: 0 },
            AllocationType::Young,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryNewStringFromUtf8Closure_2 {
    pub config: *mut UnicodeConfig,
    pub private_copy: *mut UniqueArray<u8>,
    pub array: *mut DirectHandle<WasmArray>,
    pub start: *mut u32,
    pub length: *mut u32,
}

impl FactoryNewStringFromUtf8Closure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> ConstVector<u8> {
        if (*(*this).config).source_shared() {
            return ConstVector::from_span_2(<UniqueArray<u8>>::as_span((*this).private_copy));
        }
        let contents = WasmArray::element_address((*(*this).array).arrow().arrow().arrow(), 0) as *const u8;
        ConstVector::with_data(contents.offset(*(*this).start as isize), *(*this).length as usize)
    }
}

impl Call for FactoryNewStringFromUtf8Closure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> ConstVector<u8> { FactoryNewStringFromUtf8Closure_2::call(this) }
}

impl Factory {
    pub unsafe fn new_string_from_utf8_byte_array(
        this: *mut Self,
        mut array: DirectHandle<ByteArray>,
        mut start: u32,
        mut end: u32,
        utf8_variant: Utf8Variant,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        // {end - start} can never be more than what the Utf8Decoder can handle.
        const { assert!(MAX_LENGTH <= MAX_INT as u32) };
        let peek_bytes =
            FactoryNewStringFromUtf8Closure_3 { array: &raw mut array, start: &raw mut start, end: &raw mut end };
        new_string_from_utf8_variant::<FactoryNewStringFromUtf8Closure_3, StringBuilder>(
            Self::isolate(this),
            peek_bytes,
            utf8_variant,
            StringBuilder { _empty: 0 },
            allocation,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryNewStringFromUtf8Closure_3 {
    pub array: *mut DirectHandle<ByteArray>,
    pub start: *mut u32,
    pub end: *mut u32,
}

impl FactoryNewStringFromUtf8Closure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> ConstVector<u8> {
        let contents = <PrimitiveArrayBase<ByteArray, u8>>::begin(
            (*(*this).array).arrow().arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
        ) as *const u8;
        ConstVector::with_data(
            contents.offset(*(*this).start as isize),
            (*(*this).end).wrapping_sub(*(*this).start) as usize,
        )
    }
}

impl Call for FactoryNewStringFromUtf8Closure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> ConstVector<u8> { FactoryNewStringFromUtf8Closure_3::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Wtf16Decoder {
    pub length: u32,
    pub is_one_byte: bool,
}

impl Wtf16Decoder {
    #[inline]
    pub unsafe fn new(data: ConstVector<u16>) -> Self {
        let mut this = Self { length: data.size() as u32, is_one_byte: false };
        this.is_one_byte = String::is_one_byte(data.begin(), this.length);
        this
    }

    #[inline]
    pub unsafe fn is_invalid(self) -> bool { false }

    #[inline]
    pub unsafe fn is_one_byte(self) -> bool { self.is_one_byte }

    #[inline]
    pub unsafe fn utf16_length(self) -> u32 { self.length }

    #[inline]
    pub unsafe fn decode<Char: Copy>(this: *mut Self, out: *mut Char, data: ConstVector<u16>)
    where
        *mut Char: CopyChars<u16>,
    {
        <*mut Char as CopyChars<u16>>::copy_chars(out, data.begin(), (*this).length as usize);
    }
}

impl Factory {
    pub unsafe fn new_string_from_utf16(
        this: *mut Self,
        mut array: DirectHandle<WasmArray>,
        mut start: u32,
        end: u32,
        mut config: UnicodeConfig,
    ) -> MaybeDirectHandle<String> {
        // {end - start} can never be more than what the Utf8Decoder can handle.
        let mut length = end.wrapping_sub(start);
        if length > String::MAX_LENGTH {
            throw_new_error_3!(Self::isolate(this));
        }
        rt::scoped!(UniqueArray<u16>, private_copy = <UniqueArray<u16>>::new());
        if config.source_shared() {
            {
                rt::temp!(t, UniqueArray<u16>);
                copy_code_units(
                    t.p(),
                    WasmArray::element_address(array.arrow().arrow().arrow(), start) as *const i16,
                    length as usize,
                );
                <UniqueArray<u16>>::assign(&raw mut private_copy, t.live());
            }
        }
        let peek_bytes = NewStringFromUtf16Closure {
            config: &raw mut config,
            private_copy: &raw mut private_copy,
            array: &raw mut array,
            start: &raw mut start,
            length: &raw mut length,
        };
        if config.dest_shared() {
            return MaybeDirectHandle::from_maybe_handle(new_string_from_bytes::<
                NewStringFromUtf16Closure,
                SharedStringPolicy,
            >(
                Self::isolate(this),
                peek_bytes,
                AllocationType::SharedOld,
                MessageTemplate::None,
            ));
        }
        MaybeDirectHandle::from_maybe_handle(new_string_from_bytes::<NewStringFromUtf16Closure, NonSharedStringPolicy>(
            Self::isolate(this),
            peek_bytes,
            AllocationType::Young,
            MessageTemplate::None,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewStringFromUtf16Closure {
    pub config: *mut UnicodeConfig,
    pub private_copy: *mut UniqueArray<u16>,
    pub array: *mut DirectHandle<WasmArray>,
    pub start: *mut u32,
    pub length: *mut u32,
}

impl NewStringFromUtf16Closure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> ConstVector<u16> {
        if (*(*this).config).source_shared() {
            return ConstVector::from_span_2(<UniqueArray<u16>>::as_span((*this).private_copy));
        }
        let contents = WasmArray::element_address((*(*this).array).arrow().arrow().arrow(), 0) as *const u16;
        ConstVector::with_data(contents.offset(*(*this).start as isize), *(*this).length as usize)
    }
}

pub trait Call_3: Sized {
    unsafe fn call(this: *const Self) -> ConstVector<u16>;
}

impl Call_3 for NewStringFromUtf16Closure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> ConstVector<u16> { NewStringFromUtf16Closure::call(this) }
}

impl Factory {
    pub unsafe fn wasm_string_add_shared(
        this: *mut Self,
        left: DirectHandle<String>,
        right: DirectHandle<String>,
    ) -> MaybeDirectHandle<String> {
        let left_length = String::length(left.arrow().arrow().arrow());
        let right_length = String::length(right.arrow().arrow().arrow());
        if left_length == 0 {
            return MaybeDirectHandle::from_direct_handle(right);
        }
        if right_length == 0 {
            return MaybeDirectHandle::from_direct_handle(left);
        }
        let length = left_length.wrapping_add(right_length);
        if length > String::MAX_LENGTH {
            throw_new_error_3!(Self::isolate(this));
        }
        let one_byte_repr = String::is_one_byte_representation(left.arrow().arrow().arrow())
            && String::is_one_byte_representation(right.arrow().arrow().arrow());
        if one_byte_repr {
            let result = DirectHandle::<SeqOneByteString>::from_handle(
                FactoryBase::<Self>::new_raw_shared_one_byte_string(this as *mut FactoryBase<Self>, length)
                    .to_handle_checked(),
            );
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(
                result.deref().base,
                StrongAlias::<SharedFlagTag, bool>::from_move(true),
            ));
            rt::scoped!(
                SharedStringAccessGuardIfNeeded,
                access_guard = SharedStringAccessGuardIfNeeded::with_isolate(Self::isolate(this))
            );
            let dest = SeqOneByteString::get_chars_with_access_guard(
                result.arrow().arrow().arrow(),
                no_gc,
                &raw const access_guard,
            );
            let src = String::get_direct_string_chars::<u8, ExternalOneByteString, SeqOneByteString>(
                left.arrow().arrow().arrow(),
                &raw const no_gc,
                &raw const access_guard,
            );
            copy_chars_u8_u8(dest, src, left_length as usize);
            let src = String::get_direct_string_chars::<u8, ExternalOneByteString, SeqOneByteString>(
                right.arrow().arrow().arrow(),
                &raw const no_gc,
                &raw const access_guard,
            );
            copy_chars_u8_u8(dest.offset(left_length as isize), src, right_length as usize);
            MaybeDirectHandle::<String>::from_direct_handle_seq_one_byte_string(result)
        } else {
            let result = DirectHandle::<SeqTwoByteString>::from_handle(
                FactoryBase::<Self>::new_raw_shared_two_byte_string(this as *mut FactoryBase<Self>, length)
                    .to_handle_checked(),
            );
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            rt::scoped!(
                SharedStringAccessGuardIfNeeded,
                access_guard = SharedStringAccessGuardIfNeeded::with_isolate(Self::isolate(this))
            );
            let dest = SeqTwoByteString::get_chars_with_access_guard(
                result.arrow().arrow().arrow(),
                no_gc,
                &raw const access_guard,
            );
            String::write_to_flat_with_access_guard::<u16>(left.deref(), dest, 0, left_length, &raw const access_guard);
            String::write_to_flat_with_access_guard::<u16>(
                right.deref(),
                dest.offset(left_length as isize),
                0,
                right_length,
                &raw const access_guard,
            );
            MaybeDirectHandle::<String>::from_direct_handle_seq_two_byte_string(result)
        }
    }

    pub unsafe fn new_string_from_two_byte_ptr(
        this: *mut Self,
        string: *const u16,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        if length == 0 {
            return MaybeHandle::from_handle::<InternalizedString>(FactoryBase::<Self>::empty_string(
                this as *mut FactoryBase<Self>,
            ));
        }
        if String::is_one_byte(string, length) {
            if length == 1 {
                return MaybeHandle::from_handle::<String>(
                    FactoryBase::<Self>::lookup_single_character_string_from_code(
                        this as *mut FactoryBase<Self>,
                        *string.add(0),
                    ),
                );
            }
            let mut result = Handle::<SeqOneByteString>::new();
            if !FactoryBase::<Self>::new_raw_one_byte_string(
                this as *mut FactoryBase<Self>,
                length,
                allocation,
                AllocationHint::new(),
            )
            .to(&raw mut result)
            {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            copy_chars_u16_u8(SeqOneByteString::get_chars(result.arrow().arrow(), no_gc), string, length as usize);
            MaybeHandle::<String>::from_handle::<SeqOneByteString>(result)
        } else {
            let mut result = Handle::<SeqTwoByteString>::new();
            if !FactoryBase::<Self>::new_raw_two_byte_string(
                this as *mut FactoryBase<Self>,
                length,
                allocation,
                AllocationHint::new(),
            )
            .to(&raw mut result)
            {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            copy_chars_u16_u16(SeqTwoByteString::get_chars(result.arrow().arrow(), no_gc), string, length as usize);
            MaybeHandle::<String>::from_handle::<SeqTwoByteString>(result)
        }
    }

    pub unsafe fn new_string_from_two_byte(
        this: *mut Self,
        string: ConstVector<u16>,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        if string.size() > String::MAX_LENGTH as usize {
            throw_new_error_4!(Self::isolate(this));
        }
        Self::new_string_from_two_byte_ptr(this, string.begin(), string.size() as u32, allocation)
    }

    pub unsafe fn new_string_from_two_byte_zone_vector(
        this: *mut Self,
        string: *const ZoneVector<u16>,
        allocation: AllocationType,
    ) -> MaybeDirectHandle<String> {
        if ZoneVector::<u16>::size(string) > String::MAX_LENGTH as usize {
            throw_new_error_3!(Self::isolate(this));
        }
        MaybeDirectHandle::from_maybe_handle(Self::new_string_from_two_byte_ptr(
            this,
            ZoneVector::<u16>::data_const(string),
            ZoneVector::<u16>::size(string) as u32,
            allocation,
        ))
    }

    /// Usually the two-byte encodings are in the native endianness, but for
    /// WebAssembly linear memory, they are explicitly little-endian.
    pub unsafe fn new_string_from_two_byte_little_endian(
        this: *mut Self,
        mut str_: ConstVector<u16>,
        mut config: UnicodeConfig,
    ) -> MaybeDirectHandle<String> {
        if str_.size() > String::MAX_LENGTH as usize {
            throw_new_error_3!(Self::isolate(this));
        }
        rt::scoped!(UniqueArray<u16>, private_copy = <UniqueArray<u16>>::new());
        if config.source_shared() {
            {
                rt::temp!(t, UniqueArray<u16>);
                copy_code_units(t.p(), str_.data() as *const i16, str_.size());
                <UniqueArray<u16>>::assign(&raw mut private_copy, t.live());
            }
        }
        let peek_bytes = NewStringFromTwoByteLittleEndianClosure {
            config: &raw mut config,
            private_copy: &raw mut private_copy,
            str_: &raw mut str_,
        };
        if config.dest_shared() {
            return MaybeDirectHandle::from_maybe_handle(new_string_from_bytes::<
                NewStringFromTwoByteLittleEndianClosure,
                SharedStringPolicy,
            >(
                Self::isolate(this),
                peek_bytes,
                AllocationType::SharedOld,
                MessageTemplate::None,
            ));
        }
        MaybeDirectHandle::from_maybe_handle(new_string_from_bytes::<
            NewStringFromTwoByteLittleEndianClosure,
            NonSharedStringPolicy,
        >(
            Self::isolate(this),
            peek_bytes,
            AllocationType::Young,
            MessageTemplate::None,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewStringFromTwoByteLittleEndianClosure {
    pub config: *mut UnicodeConfig,
    pub private_copy: *mut UniqueArray<u16>,
    pub str_: *mut ConstVector<u16>,
}

impl NewStringFromTwoByteLittleEndianClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> ConstVector<u16> {
        if (*(*this).config).source_shared() {
            return ConstVector::from_span_2(<UniqueArray<u16>>::as_span((*this).private_copy));
        }
        *(*this).str_
    }
}

impl Call_3 for NewStringFromTwoByteLittleEndianClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> ConstVector<u16> { NewStringFromTwoByteLittleEndianClosure::call(this) }
}

impl Factory {
    /// `known_one_byte_content` indicates that `string`'s content fits in one
    /// byte; the impl then allocates a SeqOneByteString even when `string`'s
    /// representation is two-byte.
    pub unsafe fn new_internalized_string_impl(
        this: *mut Self,
        string: DirectHandle<String>,
        len: i32,
        hash_field: u32,
        known_one_byte_content: bool,
    ) -> DirectHandle<InternalizedString> {
        if known_one_byte_content {
            let result = DirectHandle::<SeqOneByteString>::from_handle(
                FactoryBase::<Self>::allocate_raw_one_byte_internalized_string::<Isolate>(
                    this as *mut FactoryBase<Self>,
                    len,
                    hash_field,
                ),
            );
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            String::write_to_flat::<u8>(
                string.deref(),
                SeqOneByteString::get_chars(result.arrow().arrow().arrow(), no_gc),
                0,
                len as u32,
            );
            return cast::<
                DirectHandle<SeqOneByteString>,
                DirectHandle<InternalizedString>,
                InternalizedString,
                SeqOneByteString,
            >(result);
        }
        let result = DirectHandle::<SeqTwoByteString>::from_handle(
            FactoryBase::<Self>::allocate_raw_two_byte_internalized_string::<Isolate>(
                this as *mut FactoryBase<Self>,
                len,
                hash_field,
            ),
        );
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        String::write_to_flat::<u16>(
            string.deref(),
            SeqTwoByteString::get_chars(result.arrow().arrow().arrow(), no_gc),
            0,
            len as u32,
        );
        cast::<DirectHandle<SeqTwoByteString>, DirectHandle<InternalizedString>, InternalizedString, SeqTwoByteString>(
            result,
        )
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
        this: *mut Self,
        string: DirectHandle<String>,
        internalized_map: *mut MaybeDirectHandle<Map>,
        known_one_byte_content: bool,
    ) -> StringTransitionStrategy {
        // The serializer requires internalized strings to be in ReadOnlySpace s.t.
        // other objects referencing the string can be allocated in RO space
        // themselves.
        if Isolate::enable_ro_allocation_for_snapshot(Self::isolate(this))
            && Isolate::serializer_enabled(Self::isolate(this))
        {
            return StringTransitionStrategy::Copy;
        }
        // Do not internalize young strings in-place: This allows us to ignore both
        // string table and stub cache on scavenges.
        if HeapLayout::in_young_generation_heap_object(string.deref().base) {
            return StringTransitionStrategy::Copy;
        }
        // If the string table is shared, we need to copy if the string is not already
        // in the shared heap.
        if FlagValues::SHARED_STRING_TABLE.to_bool() && !HeapLayout::in_any_shared_space(string.deref().base) {
            return StringTransitionStrategy::Copy;
        }
        // If the string table is not shared and the string is in shared space, we
        // need to copy the string to the local heap.
        if !FlagValues::SHARED_STRING_TABLE.to_bool() && HeapLayout::in_any_shared_space(string.deref().base) {
            return StringTransitionStrategy::Copy;
        }
        // This method may be called concurrently, so snapshot the map from the input
        // string instead of the calling IsType methods on HeapObject, which would
        // reload the map each time.
        let map = HeapObject::map(string.arrow().arrow().arrow() as *const HeapObject);
        *internalized_map =
            FactoryBase::<Self>::get_in_place_internalized_string_map::<Isolate>(this as *mut FactoryBase<Self>, map);
        if !(*internalized_map).is_null() {
            // The map says 2-byte but the caller verified the content fits in one
            // byte; fall back to Copy so new_internalized_string_impl can allocate a
            // one-byte internalized string. Otherwise the in-place map swap would
            // lock the wider representation in for the lifetime of the intern entry.
            if known_one_byte_content && !is_one_byte_string_map(map) {
                *internalized_map = MaybeDirectHandle::<Map>::new();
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
        this: *mut Self,
        string: DirectHandle<String>,
        shared_map: *mut MaybeDirectHandle<Map>,
    ) -> StringTransitionStrategy {
        // TODO(pthier): Avoid copying LO-space strings. Update page flags instead.
        if !HeapLayout::in_any_shared_space(string.deref().base) {
            return StringTransitionStrategy::Copy;
        }
        let instance_type =
            Map::instance_type(HeapObject::map(string.arrow().arrow().arrow() as *const HeapObject).arrow());
        if is_shared_string(instance_type) {
            return StringTransitionStrategy::AlreadyTransitioned;
        }
        match instance_type {
            instance_types::SEQ_TWO_BYTE_STRING_TYPE => {
                *shared_map = MaybeDirectHandle::<Map>::from_handle::<Map>(
                    FactoryBase::<Self>::shared_seq_two_byte_string_map::<Isolate>(this as *mut FactoryBase<Self>),
                );
                StringTransitionStrategy::InPlace
            }
            instance_types::SEQ_ONE_BYTE_STRING_TYPE => {
                *shared_map = MaybeDirectHandle::<Map>::from_handle::<Map>(
                    FactoryBase::<Self>::shared_seq_one_byte_string_map::<Isolate>(this as *mut FactoryBase<Self>),
                );
                StringTransitionStrategy::InPlace
            }
            instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE => {
                *shared_map = MaybeDirectHandle::<Map>::from_handle::<Map>(
                    FactoryBase::<Self>::shared_external_two_byte_string_map::<Isolate>(this as *mut FactoryBase<Self>),
                );
                StringTransitionStrategy::InPlace
            }
            instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE => {
                *shared_map = MaybeDirectHandle::<Map>::from_handle::<Map>(
                    FactoryBase::<Self>::shared_external_one_byte_string_map::<Isolate>(this as *mut FactoryBase<Self>),
                );
                StringTransitionStrategy::InPlace
            }
            instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
                *shared_map = MaybeDirectHandle::<Map>::from_handle::<Map>(
                    FactoryBase::<Self>::shared_uncached_external_two_byte_string_map::<Isolate>(
                        this as *mut FactoryBase<Self>,
                    ),
                );
                StringTransitionStrategy::InPlace
            }
            instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
                *shared_map = MaybeDirectHandle::<Map>::from_handle::<Map>(
                    FactoryBase::<Self>::shared_uncached_external_one_byte_string_map::<Isolate>(
                        this as *mut FactoryBase<Self>,
                    ),
                );
                StringTransitionStrategy::InPlace
            }
            _ => StringTransitionStrategy::Copy,
        }
    }

    /// Create or lookup a single character string made up of a utf16 surrogate
    /// pair.
    pub unsafe fn new_surrogate_pair_string(this: *mut Self, lead: u16, trail: u16) -> DirectHandle<String> {
        let str_ = DirectHandle::<SeqTwoByteString>::from_handle(
            FactoryBase::<Self>::new_raw_two_byte_string(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Self>,
                2,
                AllocationType::Young,
                AllocationHint::new(),
            )
            .to_handle_checked(),
        );
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let dest = SeqTwoByteString::get_chars(str_.arrow().arrow().arrow(), no_gc);
        *dest.add(0) = lead;
        *dest.add(1) = trail;
        DirectHandle::from_direct_handle_seq_two_byte_string(str_)
    }

    /// Same, but always copies (never creates a SlicedString).
    /// {str} must be flat, {length} must be non-zero.
    pub unsafe fn new_copied_substring(
        this: *mut Self,
        str_: DirectHandle<String>,
        begin: u32,
        length: u32,
    ) -> Handle<String> {
        let one_byte: bool = {
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            let mut flat = rt::room!(FlatContent);
            String::get_flat_content(&raw mut flat, str_.arrow().arrow().arrow(), &raw const no_gc);
            if FlatContent::is_one_byte(&raw const flat) {
                true
            } else {
                String::is_one_byte(FlatContent::to_uc16_vector(&raw const flat).data().offset(begin as isize), length)
            }
        };
        if one_byte {
            let result = FactoryBase::<Self>::new_raw_one_byte_string(
                this as *mut FactoryBase<Self>,
                length,
                AllocationType::Young,
                AllocationHint::new(),
            )
            .to_handle_checked();
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            let dest = SeqOneByteString::get_chars(result.arrow().arrow(), no_gc);
            String::write_to_flat::<u8>(str_.deref(), dest, begin, length);
            Handle::<String>::from_handle::<SeqOneByteString>(result)
        } else {
            let result = FactoryBase::<Self>::new_raw_two_byte_string(
                this as *mut FactoryBase<Self>,
                length,
                AllocationType::Young,
                AllocationHint::new(),
            )
            .to_handle_checked();
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            let dest = SeqTwoByteString::get_chars(result.arrow().arrow(), no_gc);
            String::write_to_flat::<u16>(str_.deref(), dest, begin, length);
            Handle::<String>::from_handle::<SeqTwoByteString>(result)
        }
    }

    /// Same, but allocates a shared string in shared space.
    pub unsafe fn new_copied_substring_shared(
        this: *mut Self,
        str_: DirectHandle<String>,
        begin: u32,
        length: u32,
    ) -> Handle<String> {
        let one_byte: bool = {
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            let mut flat = rt::room!(FlatContent);
            String::get_flat_content(&raw mut flat, str_.arrow().arrow().arrow(), &raw const no_gc);
            if FlatContent::is_one_byte(&raw const flat) {
                true
            } else {
                String::is_one_byte(FlatContent::to_uc16_vector(&raw const flat).data().offset(begin as isize), length)
            }
        };
        if one_byte {
            let result = FactoryBase::<Self>::new_raw_shared_one_byte_string(this as *mut FactoryBase<Self>, length)
                .to_handle_checked();
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(
                result.deref().base,
                StrongAlias::<SharedFlagTag, bool>::from_move(true),
            ));
            let dest = SeqOneByteString::get_chars(result.arrow().arrow(), no_gc);
            String::write_to_flat::<u8>(str_.deref(), dest, begin, length);
            Handle::<String>::from_handle::<SeqOneByteString>(result)
        } else {
            let result = FactoryBase::<Self>::new_raw_shared_two_byte_string(this as *mut FactoryBase<Self>, length)
                .to_handle_checked();
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(
                result.deref().base,
                StrongAlias::<SharedFlagTag, bool>::from_move(true),
            ));
            let dest = SeqTwoByteString::get_chars(result.arrow().arrow(), no_gc);
            String::write_to_flat::<u16>(str_.deref(), dest, begin, length);
            Handle::<String>::from_handle::<SeqTwoByteString>(result)
        }
    }

    /// Create a new string object which holds a proper substring of a string.
    pub unsafe fn new_proper_sub_string(
        this: *mut Self,
        mut str_: DirectHandle<String>,
        begin: u32,
        end: u32,
    ) -> Handle<String> {
        str_ = String::flatten_isolate_string_direct_handle(Self::isolate(this), str_, AllocationType::Young);
        if begin >= end {
            return Handle::from_handle::<InternalizedString>(FactoryBase::<Self>::empty_string(
                this as *mut FactoryBase<Self>,
            ));
        }
        let length = end.wrapping_sub(begin);
        if length == 1 {
            return FactoryBase::<Self>::lookup_single_character_string_from_code(
                this as *mut FactoryBase<Self>,
                String::get(str_.arrow().arrow().arrow(), begin),
            );
        }
        if length == 2 {
            // Optimization for 2-byte strings often used as keys in a decompression
            // dictionary.  Check whether we already have the string in the string
            // table to prevent creation of many unnecessary strings.
            let c1 = String::get(str_.arrow().arrow().arrow(), begin);
            let c2 = String::get(str_.arrow().arrow().arrow(), begin + 1);
            return FactoryBase::<Self>::make_or_find_two_character_string::<Isolate>(
                this as *mut FactoryBase<Self>,
                c1,
                c2,
            );
        }
        if !FlagValues::STRING_SLICES.to_bool() || length < SlicedString::MIN_LENGTH {
            return Self::new_copied_substring(this, str_, begin, length);
        }
        let mut offset = begin as i32;
        if is_sliced_string_heap_object(str_.deref().base) {
            let slice = cast::<DirectHandle<String>, DirectHandle<SlicedString>, SlicedString, String>(str_);
            str_ = direct_handle_tagged::<Tagged<String>, String>(
                SlicedString::parent(slice.arrow().arrow().arrow()),
                Self::isolate(this),
            );
            offset = offset.wrapping_add(SlicedString::offset(slice.arrow().arrow().arrow()));
        }
        if is_thin_string_heap_object(str_.deref().base) {
            let thin = cast::<DirectHandle<String>, DirectHandle<ThinString>, ThinString, String>(str_);
            str_ = DirectHandle::<String>::from_direct_handle_internalized_string(direct_handle_tagged::<
                Tagged<InternalizedString>,
                InternalizedString,
            >(
                ThinString::actual(thin.arrow().arrow().arrow()),
                Self::isolate(this),
            ));
        }
        let map =
            DirectHandle::<Map>::from_handle(if String::is_one_byte_representation(str_.arrow().arrow().arrow()) {
                FactoryBase::<Self>::sliced_one_byte_string_map::<Isolate>(this as *mut FactoryBase<Self>)
            } else {
                FactoryBase::<Self>::sliced_two_byte_string_map::<Isolate>(this as *mut FactoryBase<Self>)
            });
        let slice = cast::<TaggedHeapObject, Tagged<SlicedString>, SlicedString, HeapObject>(Self::make(
            this,
            map,
            AllocationType::Young,
        ));
        Name::set_raw_hash_field(slice.arrow() as *mut Name, Name::EMPTY_HASH_FIELD as u32);
        String::set_length(slice.arrow() as *mut String, length);
        SlicedString::set_parent(slice.arrow(), str_.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        SlicedString::set_offset(slice.arrow(), offset);
        Handle::from_handle::<SlicedString>(handle::<Tagged<SlicedString>, SlicedString>(slice, Self::isolate(this)))
    }

    /// Creates a new external String object.  There are two String encodings
    /// in the system: one-byte and two-byte.  Unlike other String types, it does
    /// not make sense to have a UTF-8 factory function for external strings,
    /// because we cannot change the underlying buffer.  Note that these strings
    /// are backed by a string resource that resides outside the V8 heap.
    pub unsafe fn new_external_string_from_one_byte(
        this: *mut Self,
        resource: *mut ExternalOneByteStringResource,
    ) -> MaybeHandle<String> {
        let length: usize = ((**(resource as *const *const ExternalOneByteStringResourceVtable)).length)(resource);
        if length > String::MAX_LENGTH as usize {
            throw_new_error_4!(Self::isolate(this));
        }
        if length == 0 {
            return MaybeHandle::from_handle::<InternalizedString>(FactoryBase::<Self>::empty_string(
                this as *mut FactoryBase<Self>,
            ));
        }
        let map = DirectHandle::<Map>::from_handle(
            if ((**(resource as *const *const ExternalStringResourceBaseVtable)).is_cacheable)(
                resource as *const ExternalStringResourceBase,
            ) {
                FactoryBase::<Self>::external_one_byte_string_map::<Isolate>(this as *mut FactoryBase<Self>)
            } else {
                FactoryBase::<Self>::uncached_external_one_byte_string_map::<Isolate>(this as *mut FactoryBase<Self>)
            },
        );
        let wrapper = ExternalStringResourceWrapper::make(Self::isolate(this));
        let external_string = cast::<TaggedHeapObject, Tagged<ExternalOneByteString>, ExternalOneByteString, HeapObject>(
            Self::make(this, map, AllocationType::Old),
        );
        ExternalString::init_pointer_table_fields(external_string.arrow() as *mut ExternalString, Self::isolate(this));
        String::set_length(external_string.arrow() as *mut String, length as u32);
        Name::set_raw_hash_field(external_string.arrow() as *mut Name, Name::EMPTY_HASH_FIELD as u32);
        ExternalStringResourceWrapper::set_resource(wrapper, resource as *mut ExternalStringResourceBase);
        ExternalString::set_resource_wrapper(
            external_string.arrow() as *mut ExternalString,
            Self::isolate(this),
            wrapper,
        );
        Heap::register_external_string(
            Isolate::heap(Self::isolate(this)),
            <Tagged<String>>::from_tagged::<ExternalOneByteString>(external_string),
        );
        MaybeHandle::from_handle::<String>(Handle::<String>::with_object(
            <Tagged<String>>::from_tagged::<ExternalOneByteString>(external_string),
            Self::isolate(this),
        ))
    }

    pub unsafe fn new_external_string_from_two_byte(
        this: *mut Self,
        resource: *mut ExternalStringResource,
    ) -> MaybeHandle<String> {
        let length: usize = ((**(resource as *const *const ExternalStringResourceVtable)).length)(resource);
        if length > String::MAX_LENGTH as usize {
            throw_new_error_4!(Self::isolate(this));
        }
        if length == 0 {
            return MaybeHandle::from_handle::<InternalizedString>(FactoryBase::<Self>::empty_string(
                this as *mut FactoryBase<Self>,
            ));
        }
        let map = DirectHandle::<Map>::from_handle(
            if ((**(resource as *const *const ExternalStringResourceBaseVtable)).is_cacheable)(
                resource as *const ExternalStringResourceBase,
            ) {
                FactoryBase::<Self>::external_two_byte_string_map::<Isolate>(this as *mut FactoryBase<Self>)
            } else {
                FactoryBase::<Self>::uncached_external_two_byte_string_map::<Isolate>(this as *mut FactoryBase<Self>)
            },
        );
        let wrapper = ExternalStringResourceWrapper::make(Self::isolate(this));
        let string = cast::<TaggedHeapObject, Tagged<ExternalTwoByteString>, ExternalTwoByteString, HeapObject>(
            Self::make(this, map, AllocationType::Old),
        );
        ExternalString::init_pointer_table_fields(string.arrow() as *mut ExternalString, Self::isolate(this));
        String::set_length(string.arrow() as *mut String, length as u32);
        Name::set_raw_hash_field(string.arrow() as *mut Name, Name::EMPTY_HASH_FIELD as u32);
        ExternalStringResourceWrapper::set_resource(wrapper, resource as *mut ExternalStringResourceBase);
        ExternalString::set_resource_wrapper(string.arrow() as *mut ExternalString, Self::isolate(this), wrapper);
        Heap::register_external_string(
            Isolate::heap(Self::isolate(this)),
            <Tagged<String>>::from_tagged::<ExternalTwoByteString>(string),
        );
        MaybeHandle::from_handle::<ExternalTwoByteString>(Handle::<ExternalTwoByteString>::with_object(
            string,
            Self::isolate(this),
        ))
    }

    pub unsafe fn new_js_string_iterator(this: *mut Self, string: Handle<String>) -> DirectHandle<JSStringIterator> {
        let map = DirectHandle::<Map>::with_object(
            Context::initial_string_iterator_map(
                Isolate::native_context(Self::isolate(this)).arrow().arrow() as *const Context
            ),
            Self::isolate(this),
        );
        let flat_string = DirectHandle::<String>::from_handle(String::flatten_isolate_string_handle(
            Self::isolate(this),
            string,
            AllocationType::Young,
        ));
        let iterator = DirectHandle::<JSStringIterator>::from_handle(cast::<
            Handle<JSObject>,
            Handle<JSStringIterator>,
            JSStringIterator,
            JSObject,
        >(Self::new_js_object_from_map(
            this,
            map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )));
        let raw = iterator.deref();
        JSStringIterator::set_string(raw.arrow(), flat_string.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        JSStringIterator::set_index(raw.arrow(), 0);
        iterator
    }

    pub unsafe fn new_symbol_internal(
        this: *mut Self,
        kind: PrivateSymbolKind,
        allocation: AllocationType,
    ) -> Tagged<Symbol> {
        // Statically ensure that it is safe to allocate symbols in paged spaces.
        const { assert!(size_of::<Symbol>() <= MAX_REGULAR_HEAP_OBJECT_SIZE as usize) };
        let symbol = cast::<TaggedHeapObject, Tagged<Symbol>, Symbol, HeapObject>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                size_of::<Symbol>() as i32,
                allocation,
                <Tagged<Map>>::from_tagged_read_only(Self::read_only_roots(this).symbol_map()),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        // Generate a random hash value.
        let hash = Isolate::generate_identity_hash(Self::isolate(this), BitFieldU32_2_30::MAX);
        Name::set_raw_hash_field(
            symbol.arrow() as *mut Name,
            Name::create_hash_field_value(hash as u32, HashFieldType::Hash),
        );
        if ReadOnlyHeap::roots_init_complete(Isolate::read_only_heap(Self::isolate(this))) {
            Symbol::set_description(
                symbol.arrow(),
                TaggedStringUnion::from_tagged_read_only::<Undefined>(Self::read_only_roots(this).undefined_value()),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        } else {
            // Can't use setter during bootstrapping as its typecheck tries to access
            // the roots table before it is initialized.
            TaggedMemberString::store_heap_object_ptr(
                &raw mut (*symbol.arrow()).description,
                symbol.deref() as *mut HeapObject,
                TaggedStringUnion::from_tagged_read_only::<Undefined>(Self::read_only_roots(this).undefined_value()),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        }
        Symbol::set_flags(symbol.arrow(), SymbolFlags::new(0));
        Symbol::set_private_symbol_kind(symbol.arrow(), kind);
        symbol
    }

    /// Create a symbol in old or read-only space.
    pub unsafe fn new_symbol(this: *mut Self, allocation: AllocationType) -> Handle<Symbol> {
        handle::<Tagged<Symbol>, Symbol>(
            Self::new_symbol_internal(this, PrivateSymbolKind::Public, allocation),
            Self::isolate(this),
        )
    }

    pub unsafe fn new_private_symbol(this: *mut Self, allocation: AllocationType) -> Handle<Symbol> {
        let symbol = Self::new_symbol_internal(this, PrivateSymbolKind::Internal, allocation);
        handle::<Tagged<Symbol>, Symbol>(symbol, Self::isolate(this))
    }

    pub unsafe fn new_private_name_symbol(this: *mut Self, name: DirectHandle<String>) -> DirectHandle<Symbol> {
        let symbol = Self::new_symbol_internal(this, PrivateSymbolKind::FieldName, AllocationType::Old);
        Symbol::set_description(
            symbol.arrow(),
            TaggedStringUnion::from_tagged::<String>(name.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        direct_handle_tagged::<Tagged<Symbol>, Symbol>(symbol, Self::isolate(this))
    }

    pub unsafe fn new_private_brand_symbol(this: *mut Self, name: DirectHandle<String>) -> DirectHandle<Symbol> {
        let symbol = Self::new_symbol_internal(this, PrivateSymbolKind::Brand, AllocationType::Old);
        Symbol::set_description(
            symbol.arrow(),
            TaggedStringUnion::from_tagged::<String>(name.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        direct_handle_tagged::<Tagged<Symbol>, Symbol>(symbol, Self::isolate(this))
    }

    /// Allocates new context with given map, sets length and initializes the
    /// after-header part with uninitialized values and leaves the context header
    /// uninitialized.
    pub unsafe fn new_context_internal(
        this: *mut Self,
        map: DirectHandle<Map>,
        size: i32,
        variadic_part_length: i32,
        allocation: AllocationType,
    ) -> Tagged<Context> {
        let result = HeapAllocator::allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
            Self::allocator(this),
            size,
            allocation,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            result.arrow(),
            Self::isolate(this),
            map.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let context = cast::<TaggedHeapObject, Tagged<Context>, Context, HeapObject>(result);
        Context::set_length(context.arrow(), variadic_part_length);
        if size > Context::TODO_HEADER_SIZE {
            let start = HeapObject::raw_field(context.arrow() as *const HeapObject, Context::TODO_HEADER_SIZE);
            let end = HeapObject::raw_field(context.arrow() as *const HeapObject, size);
            let slot_count = end.base.sub::<{ SLOT_DATA_SIZE_U32 }>(start.base);
            memset_tagged_slot_base::<CompressedObjectSlot>(
                start.base,
                TaggedMaybeObject::from_tagged::<Undefined>(
                    FactoryBase::<Self>::undefined_value(this as *mut FactoryBase<Self>).deref(),
                ),
                slot_count,
            );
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
    ///
    pub unsafe fn new_native_context(this: *mut Self) -> Handle<NativeContext> {
        // All maps that belong to this new native context will have this meta map.
        // The native context does not exist yet, so create the map as contextless
        // for now.
        let contextful_meta_map = DirectHandle::<Map>::from_handle(Self::new_contextless_map(
            this,
            instance_types::MAP_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        HeapObject::set_map(
            contextful_meta_map.arrow().arrow().arrow() as *mut HeapObject,
            Self::isolate(this),
            contextful_meta_map.deref(),
        );
        let context_map = Self::new_map_with_meta_map(
            this,
            contextful_meta_map,
            instance_types::NATIVE_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        if (*V8_FLAGS.p()).log_maps.to_bool() {
            if (*V8_FLAGS.p()).log.to_bool() {
                V8FileLogger::map_event(
                    Isolate::v8_file_logger(Self::isolate(this)),
                    c"NewNativeContext".as_ptr(),
                    DirectHandle::<Map>::from_handle(FactoryBase::<Self>::meta_map::<Isolate>(Isolate::factory(
                        Self::isolate(this),
                    )
                        as *mut FactoryBase<Self>)),
                    contextful_meta_map,
                    c"contextful meta map".as_ptr(),
                    DirectHandle::<HeapObject>::new(),
                );
            }
            if (*V8_FLAGS.p()).log.to_bool() {
                V8FileLogger::map_event(
                    Isolate::v8_file_logger(Self::isolate(this)),
                    c"NewNativeContext".as_ptr(),
                    DirectHandle::<Map>::from_handle(FactoryBase::<Self>::meta_map::<Isolate>(Isolate::factory(
                        Self::isolate(this),
                    )
                        as *mut FactoryBase<Self>)),
                    context_map,
                    c"native context map".as_ptr(),
                    DirectHandle::<HeapObject>::new(),
                );
            }
        }
        let context =
            cast::<Tagged<Context>, Tagged<NativeContext>, NativeContext, Context>(Self::new_context_internal(
                this,
                context_map,
                NativeContext::SIZE as i32,
                ContextField::NATIVE_CONTEXT_SLOTS as i32,
                AllocationType::Old,
            ));
        Map::set_native_context(
            contextful_meta_map.arrow().arrow().arrow(),
            context,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_native_context(context_map.arrow().arrow().arrow(), context, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Context::set_meta_map(context.arrow() as *mut Context, contextful_meta_map.deref());
        Context::set_scope_info(
            context.arrow() as *mut Context,
            FactoryBase::<Self>::native_scope_info::<Isolate>(this as *mut FactoryBase<Self>).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_previous(
            context.arrow() as *mut Context,
            <Tagged<Context>>::new(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_extension(
            context.arrow() as *mut Context,
            FactoryBase::<Self>::undefined_value(this as *mut FactoryBase<Self>).deref().base,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_errors_thrown(context.arrow() as *mut Context, Smi::zero());
        Context::set_is_wasm_js_installed(context.arrow() as *mut Context, Smi::zero());
        Context::set_is_wasm_jspi_installed(context.arrow() as *mut Context, Smi::zero());
        Context::set_math_random_index(context.arrow() as *mut Context, Smi::zero());
        Context::set_serialized_objects(
            context.arrow() as *mut Context,
            FactoryBase::<Self>::empty_fixed_array(this as *mut FactoryBase<Self>).deref().base,
        );
        NativeContext::init_microtask_queue(
            context.arrow(),
            IsolateForPointerCompression::new(Self::isolate(this)),
            std::ptr::null_mut::<MicrotaskQueue>(),
        );
        Context::set_retained_maps(
            context.arrow() as *mut Context,
            TaggedObject::from_tagged_impl(
                FactoryBase::<Self>::empty_weak_array_list::<Isolate>(this as *mut FactoryBase<Self>).deref().base.base,
            ),
        );
        handle::<Tagged<NativeContext>, NativeContext>(context, Self::isolate(this))
    }

    /// Create a script context.
    pub unsafe fn new_script_context(
        this: *mut Self,
        outer: DirectHandle<NativeContext>,
        scope_info: DirectHandle<ScopeInfo>,
    ) -> DirectHandle<Context> {
        let variadic_part_length = ScopeInfo::context_length(scope_info.arrow().arrow().arrow());
        let context = Self::new_context_internal(
            this,
            direct_handle_tagged::<Tagged<Map>, Map>(
                Context::script_context_map(outer.arrow().arrow().arrow() as *const Context),
                Self::isolate(this),
            ),
            Context::size_for(variadic_part_length),
            variadic_part_length,
            AllocationType::Old,
        );
        Context::set_scope_info(context.arrow(), scope_info.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Context::set_previous(
            context.arrow(),
            <Tagged<Context>>::from_tagged::<NativeContext>(outer.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        direct_handle_tagged::<Tagged<Context>, Context>(context, Self::isolate(this))
    }

    /// Create an empty script context table.
    pub unsafe fn new_script_context_table(this: *mut Self) -> Handle<ScriptContextTable> {
        ScriptContextTable::make(Self::isolate(this), INITIAL_CAPACITY, AllocationType::Young)
    }
}

pub const INITIAL_CAPACITY: u32 = 0;

impl Factory {
    /// Create a module context.
    pub unsafe fn new_module_context(
        this: *mut Self,
        module: DirectHandle<SourceTextModule>,
        outer: DirectHandle<NativeContext>,
        scope_info: DirectHandle<ScopeInfo>,
    ) -> DirectHandle<Context> {
        // TODO(v8:13567): Const tracking let in module contexts.
        let variadic_part_length = ScopeInfo::context_length(scope_info.arrow().arrow().arrow());
        let context = Self::new_context_internal(
            this,
            DirectHandle::<Map>::from_handle(Isolate::module_context_map(Self::isolate(this))),
            Context::size_for(variadic_part_length),
            variadic_part_length,
            AllocationType::Old,
        );
        Context::set_scope_info(context.arrow(), scope_info.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Context::set_previous(
            context.arrow(),
            <Tagged<Context>>::from_tagged::<NativeContext>(outer.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_extension(context.arrow(), module.deref().base, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        direct_handle_tagged::<Tagged<Context>, Context>(context, Self::isolate(this))
    }

    /// Create a function or eval context.
    pub unsafe fn new_function_context(
        this: *mut Self,
        outer: DirectHandle<Context>,
        scope_info: DirectHandle<ScopeInfo>,
    ) -> DirectHandle<Context> {
        let map: DirectHandle<Map> = match ScopeInfo::scope_type(scope_info.arrow().arrow().arrow()) {
            ScopeType::EVAL_SCOPE => DirectHandle::<Map>::from_handle(Isolate::eval_context_map(Self::isolate(this))),
            ScopeType::FUNCTION_SCOPE => {
                DirectHandle::<Map>::from_handle(Isolate::function_context_map(Self::isolate(this)))
            }
            _ => unreachable!(),
        };
        let variadic_part_length = ScopeInfo::context_length(scope_info.arrow().arrow().arrow());
        let context = Self::new_context_internal(
            this,
            map,
            Context::size_for(variadic_part_length),
            variadic_part_length,
            AllocationType::Young,
        );
        Context::set_scope_info(context.arrow(), scope_info.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Context::set_previous(context.arrow(), outer.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        direct_handle_tagged::<Tagged<Context>, Context>(context, Self::isolate(this))
    }

    /// Create a catch context.
    pub unsafe fn new_catch_context(
        this: *mut Self,
        previous: DirectHandle<Context>,
        scope_info: DirectHandle<ScopeInfo>,
        thrown_object: DirectHandle<Object>,
    ) -> DirectHandle<Context> {
        const { assert!(ContextField::MIN_CONTEXT_SLOTS as i32 == ContextField::THROWN_OBJECT_INDEX as i32) };
        // TODO(ishell): Take the details from CatchContext class.
        let variadic_part_length = ContextField::MIN_CONTEXT_SLOTS as i32 + 1;
        let context = Self::new_context_internal(
            this,
            DirectHandle::<Map>::from_handle(Isolate::catch_context_map(Self::isolate(this))),
            Context::size_for(variadic_part_length),
            variadic_part_length,
            AllocationType::Young,
        );
        Context::set_scope_info(context.arrow(), scope_info.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        Context::set_previous(context.arrow(), previous.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        Context::set_no_cell(
            context.arrow(),
            ContextField::THROWN_OBJECT_INDEX as i32,
            thrown_object.deref_object(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        direct_handle_tagged::<Tagged<Context>, Context>(context, Self::isolate(this))
    }

    pub unsafe fn new_debug_evaluate_context(
        this: *mut Self,
        previous: DirectHandle<Context>,
        scope_info: DirectHandle<ScopeInfo>,
        extension: DirectHandle<JSReceiver>,
        wrapped: DirectHandle<Context>,
    ) -> Handle<Context> {
        let ext: DirectHandle<HeapObject> = if extension.is_null() {
            DirectHandle::<HeapObject>::from_handle(
                cast::<Handle<Undefined>, Handle<HeapObject>, HeapObject, Undefined>(
                    FactoryBase::<Self>::undefined_value(this as *mut FactoryBase<Self>),
                ),
            )
        } else {
            cast::<DirectHandle<JSReceiver>, DirectHandle<HeapObject>, HeapObject, JSReceiver>(extension)
        };
        // TODO(ishell): Take the details from DebugEvaluateContextContext class.
        let variadic_part_length = ContextField::MIN_CONTEXT_EXTENDED_SLOTS as i32 + 1;
        let context = Self::new_context_internal(
            this,
            DirectHandle::<Map>::from_handle(Isolate::debug_evaluate_context_map(Self::isolate(this))),
            Context::size_for(variadic_part_length),
            variadic_part_length,
            AllocationType::Young,
        );
        Context::set_scope_info(context.arrow(), scope_info.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        Context::set_previous(context.arrow(), previous.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        Context::set_extension(context.arrow(), ext.deref_heap_object(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        if !wrapped.is_null() {
            Context::set_no_cell(
                context.arrow(),
                ContextField::WRAPPED_CONTEXT_INDEX as i32,
                TaggedObject::from_tagged_impl(wrapped.deref().base.base),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        }
        handle::<Tagged<Context>, Context>(context, Self::isolate(this))
    }

    /// Create a 'with' context.
    pub unsafe fn new_with_context(
        this: *mut Self,
        previous: DirectHandle<Context>,
        scope_info: DirectHandle<ScopeInfo>,
        extension: DirectHandle<JSReceiver>,
    ) -> Handle<Context> {
        // TODO(ishell): Take the details from WithContext class.
        let variadic_part_length = ContextField::MIN_CONTEXT_EXTENDED_SLOTS as i32;
        let context = Self::new_context_internal(
            this,
            DirectHandle::<Map>::from_handle(Isolate::with_context_map(Self::isolate(this))),
            Context::size_for(variadic_part_length),
            variadic_part_length,
            AllocationType::Young,
        );
        Context::set_scope_info(context.arrow(), scope_info.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        Context::set_previous(context.arrow(), previous.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        Context::set_extension(context.arrow(), extension.deref().base, WriteBarrierMode::SKIP_WRITE_BARRIER);
        handle::<Tagged<Context>, Context>(context, Self::isolate(this))
    }

    /// Create a block context.
    pub unsafe fn new_block_context(
        this: *mut Self,
        previous: DirectHandle<Context>,
        scope_info: DirectHandle<ScopeInfo>,
    ) -> DirectHandle<Context> {
        let variadic_part_length = ScopeInfo::context_length(scope_info.arrow().arrow().arrow());
        let context = Self::new_context_internal(
            this,
            DirectHandle::<Map>::from_handle(Isolate::block_context_map(Self::isolate(this))),
            Context::size_for(variadic_part_length),
            variadic_part_length,
            AllocationType::Young,
        );
        Context::set_scope_info(context.arrow(), scope_info.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        Context::set_previous(context.arrow(), previous.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        direct_handle_tagged::<Tagged<Context>, Context>(context, Self::isolate(this))
    }

    /// Create a context that's used by builtin functions.
    ///
    /// These are similar to function context but don't have a previous
    /// context or any scope info. These are used to store spec defined
    /// context values.
    pub unsafe fn new_builtin_context(
        this: *mut Self,
        native_context: DirectHandle<NativeContext>,
        variadic_part_length: i32,
    ) -> DirectHandle<Context> {
        let context = Self::new_context_internal(
            this,
            DirectHandle::<Map>::from_handle(Isolate::function_context_map(Self::isolate(this))),
            Context::size_for(variadic_part_length),
            variadic_part_length,
            AllocationType::Young,
        );
        Context::set_scope_info(
            context.arrow(),
            <Tagged<ScopeInfo>>::from_tagged_read_only(Self::read_only_roots(this).empty_scope_info()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Context::set_previous(
            context.arrow(),
            <Tagged<Context>>::from_tagged::<NativeContext>(native_context.deref()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        direct_handle_tagged::<Tagged<Context>, Context>(context, Self::isolate(this))
    }

    /// Create a context cell with a const value.
    pub unsafe fn new_context_cell(
        this: *mut Self,
        value: DirectHandle<UnionHeapNumberBigInt>,
        allocation_type: AllocationType,
    ) -> DirectHandle<ContextCell> {
        let cell = cast::<TaggedHeapObject, Tagged<ContextCell>, ContextCell, HeapObject>(Self::make(
            this,
            DirectHandle::<Map>::from_handle(FactoryBase::<Self>::context_cell_map::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
            allocation_type,
        ));
        ContextCell::set_tagged_value(cell.arrow(), value.deref_3(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        ContextCell::set_dependent_code(
            cell.arrow(),
            DependentCode::empty_dependent_code(&ReadOnlyRoots::from_isolate(Self::isolate(this))),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        ContextCell::set_float64_value(cell.arrow(), 0.0);
        ContextCell::set_state(cell.arrow(), ContextCellState::Const);
        direct_handle_tagged::<Tagged<ContextCell>, ContextCell>(cell, Self::isolate(this))
    }

    pub unsafe fn new_aliased_arguments_entry(
        this: *mut Self,
        mut aliased_context_slot: i32,
    ) -> DirectHandle<AliasedArgumentsEntry> {
        FactoryBase::<Self>::make_3::<i32, AliasedArgumentsEntry, { AllocationType::Young as u8 }>(
            this as *mut FactoryBase<Self>,
            &raw mut aliased_context_slot,
        )
    }

    pub unsafe fn new_accessor_info(this: *mut Self) -> DirectHandle<AccessorInfo> {
        let info = cast::<TaggedHeapObject, Tagged<AccessorInfo>, AccessorInfo, HeapObject>(Self::make(
            this,
            DirectHandle::<Map>::from_handle(FactoryBase::<Self>::accessor_info_map::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
            AllocationType::Old,
        ));
        AccessorInfo::set_data(
            info.arrow(),
            TaggedObject::from_tagged_impl(
                FactoryBase::<Self>::undefined_value(this as *mut FactoryBase<Self>).deref().base.base,
            ),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        AccessorInfo::set_name(
            info.arrow(),
            <Tagged<Name>>::from_tagged::<InternalizedString>(
                FactoryBase::<Self>::empty_string(this as *mut FactoryBase<Self>).deref(),
            ),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        // Must clear the flags, it was initialized as undefined.
        AccessorInfo::set_flags(info.arrow(), AccessorInfoFlags::new());
        AccessorInfo::set_is_sloppy(info.arrow(), true);
        AccessorInfo::set_initial_property_attributes(info.arrow(), NONE);
        AccessorInfo::init_getter(info.arrow(), IsolateForSandbox::new::<Isolate>(Self::isolate(this)), NULL_ADDRESS);
        AccessorInfo::init_setter(info.arrow(), IsolateForSandbox::new::<Isolate>(Self::isolate(this)), NULL_ADDRESS);
        AccessorInfo::clear_padding(info.arrow());
        direct_handle_tagged::<Tagged<AccessorInfo>, AccessorInfo>(info, Self::isolate(this))
    }

    pub unsafe fn new_access_check_info(this: *mut Self) -> DirectHandle<AccessCheckInfo> {
        FactoryBase::<Self>::make::<AccessCheckInfo, Isolate, { AllocationType::Old as u8 }>(
            this as *mut FactoryBase<Self>,
        )
    }

    pub unsafe fn new_interceptor_info(
        this: *mut Self,
        kind: InterceptorKind,
        allocation: AllocationType,
    ) -> DirectHandle<InterceptorInfo> {
        let info = cast::<TaggedHeapObject, Tagged<InterceptorInfo>, InterceptorInfo, HeapObject>(Self::make(
            this,
            DirectHandle::<Map>::from_handle(FactoryBase::<Self>::interceptor_info_map::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
            allocation,
        ));
        InterceptorInfo::set_data(
            info.arrow(),
            TaggedObject::from_tagged_impl(
                FactoryBase::<Self>::undefined_value(this as *mut FactoryBase<Self>).deref().base.base,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        InterceptorInfo::set_flags(
            info.arrow(),
            InterceptorInfoFlags::new().with_named(matches!(kind, InterceptorKind::Named)),
        );
        InterceptorInfo::clear_padding(info.arrow());
        InterceptorInfo::init_named_getter(info.arrow());
        InterceptorInfo::init_named_setter(info.arrow());
        InterceptorInfo::init_named_query(info.arrow());
        InterceptorInfo::init_named_descriptor(info.arrow());
        InterceptorInfo::init_named_deleter(info.arrow());
        InterceptorInfo::init_named_enumerator(info.arrow());
        InterceptorInfo::init_named_definer(info.arrow());
        InterceptorInfo::init_indexed_index_of(info.arrow());
        InterceptorInfo::init_indexed_iterable_to_list(info.arrow());
        direct_handle_tagged::<Tagged<InterceptorInfo>, InterceptorInfo>(info, Self::isolate(this))
    }

    pub unsafe fn new_error_stack_data(
        this: *mut Self,
        mut raw_data_for_call_site_infos_or_formatted_stack: DirectHandle<UnionHeapNumberFixedArray>,
        mut stack_trace: DirectHandle<StackTraceInfo>,
    ) -> DirectHandle<ErrorStackData> {
        FactoryBase::<Self>::make_stack_trace_info(
            this as *mut FactoryBase<Self>,
            &raw mut raw_data_for_call_site_infos_or_formatted_stack,
            &raw mut stack_trace,
        )
    }
}

pub trait ProcessNewScript: Sized {
    unsafe fn process_new_script(this: *mut Self, script: DirectHandle<Script>, script_event_type: ScriptEventType);
}

impl Factory {
    pub unsafe fn process_new_script(
        this: *mut Self,
        script: DirectHandle<Script>,
        script_event_type: ScriptEventType,
    ) {
        let script_id = Script::id(script.arrow().arrow().arrow());
        if script_id != Script::TEMPORARY_SCRIPT_ID {
            let mut scripts = DirectHandle::<WeakArrayList>::from_handle(Self::script_list(this));
            scripts = WeakArrayList::append(
                Self::isolate(this),
                scripts,
                MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_script(script)),
                AllocationType::Old,
            );
            Heap::set_script_list(Isolate::heap(Self::isolate(this)), scripts.deref());
        }
        if is_string_heap_object(Script::source(script.arrow().arrow().arrow()).base)
            && Isolate::needs_source_positions(Self::isolate(this))
        {
            Script::init_line_ends(Self::isolate(this), script);
        }
        if (*V8_FLAGS.p()).log.to_bool() {
            V8FileLogger::script_event(Isolate::v8_file_logger(Self::isolate(this)), script_event_type, script_id);
        }
    }
}

impl ProcessNewScript for Factory {
    #[inline(always)]
    unsafe fn process_new_script(this: *mut Self, script: DirectHandle<Script>, script_event_type: ScriptEventType) {
        Factory::process_new_script(this, script, script_event_type)
    }
}

impl Factory {
    pub unsafe fn clone_script(
        this: *mut Self,
        mut script: DirectHandle<Script>,
        mut source: DirectHandle<String>,
    ) -> Handle<Script> {
        let mut script_id = Isolate::get_next_script_id(Self::isolate(this));
        let new_script_handle = indirect_handle_with_isolate::<Script>(
            FactoryBase::<Self>::make_string_direct_handle_ref(
                this as *mut FactoryBase<Self>,
                &raw mut script,
                &raw mut source,
                &raw mut script_id,
            ),
            Self::isolate(this),
        );
        Self::process_new_script(this, DirectHandle::<Script>::from_handle(new_script_handle), ScriptEventType::Create);
        new_script_handle
    }

    /// Allocate various microtasks.
    pub unsafe fn new_callable_task(
        this: *mut Self,
        mut callable: DirectHandle<JSReceiver>,
        mut context: DirectHandle<NativeContext>,
    ) -> DirectHandle<CallableTask> {
        // V8_ENABLE_CONTINUATION_PRESERVED_EMBEDDER_DATA
        FactoryBase::<Self>::make_direct_handle_ref_direct_handle_ref::<
            JSReceiver,
            NativeContext,
            Handle<Object>,
            CallableTask,
            Tagged<NativeContext>,
            TaggedObject,
            Handle<Object>,
            { AllocationType::Young as u8 },
        >(
            this as *mut FactoryBase<Self>,
            &raw mut callable,
            &raw mut context,
            &mut IsolateData::continuation_preserved_embedder_data_handle(Isolate::isolate_data_mut(Self::isolate(
                this,
            ))),
        )
    }

    pub unsafe fn new_callback_task(
        this: *mut Self,
        mut callback: DirectHandle<Foreign>,
        mut data: DirectHandle<Object>,
    ) -> DirectHandle<CallbackTask> {
        // V8_ENABLE_CONTINUATION_PRESERVED_EMBEDDER_DATA
        FactoryBase::<Self>::make_direct_handle_ref_direct_handle_ref::<
            Foreign,
            Object,
            Handle<Object>,
            CallbackTask,
            TaggedObject,
            TaggedObject,
            Handle<Object>,
            { AllocationType::Young as u8 },
        >(
            this as *mut FactoryBase<Self>,
            &raw mut callback,
            &raw mut data,
            &mut IsolateData::continuation_preserved_embedder_data_handle(Isolate::isolate_data_mut(Self::isolate(
                this,
            ))),
        )
    }

    pub unsafe fn new_promise_resolve_thenable_job_task(
        this: *mut Self,
        mut promise_to_resolve: DirectHandle<JSPromise>,
        mut thenable: DirectHandle<JSReceiver>,
        mut then: DirectHandle<JSReceiver>,
        mut context: DirectHandle<Context>,
    ) -> DirectHandle<PromiseResolveThenableJobTask> {
        // V8_ENABLE_CONTINUATION_PRESERVED_EMBEDDER_DATA
        FactoryBase::<Self>::make_2::<
            DirectHandle<JSPromise>,
            JSReceiver,
            DirectHandle<JSReceiver>,
            DirectHandle<Context>,
            Handle<Object>,
            PromiseResolveThenableJobTask,
            DirectHandle<JSPromise>,
            *mut DirectHandle<JSReceiver>,
            Handle<Object>,
            { AllocationType::Young as u8 },
        >(
            this as *mut FactoryBase<Self>,
            &raw mut promise_to_resolve,
            &raw mut thenable,
            &raw mut then,
            &raw mut context,
            &mut IsolateData::continuation_preserved_embedder_data_handle(Isolate::isolate_data_mut(Self::isolate(
                this,
            ))),
        )
    }

    pub unsafe fn new_wasm_trusted_instance_data(this: *mut Self) -> DirectHandle<WasmTrustedInstanceData> {
        let result =
            trusted_cast::<TaggedHeapObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, HeapObject>(
                FactoryBase::<Self>::allocate_raw_with_immortal_map(
                    this as *mut FactoryBase<Self>,
                    WasmTrustedInstanceData::SIZE as i32,
                    AllocationType::Trusted,
                    <Tagged<Map>>::from_tagged_read_only(Self::read_only_roots(this).wasm_trusted_instance_data_map()),
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            );
        // Published after fields are initialized on the caller side.
        ExposedTrustedObject::init_dont_publish(result.arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        let mut begin = array::<u16, 13>::begin_const(TAGGED_FIELD_OFFSETS.p());
        let end = array::<u16, 13>::end_const(TAGGED_FIELD_OFFSETS.p());
        while !eq_wrap_iter_wrap_iter::<u16>(begin, end) {
            let offset = *begin.deref() as i32;
            HeapObject::raw_field(result.arrow() as *const HeapObject, offset)
                .store(TaggedObject::from_tagged_impl(Self::read_only_roots(this).undefined_value().base.base.base));
            __wrap_iter::<*const u16>::inc(&raw mut begin);
        }
        let mut begin_2 = array::<u16, 8>::begin_const(PROTECTED_FIELD_OFFSETS.p());
        let end_2 = array::<u16, 8>::end_const(PROTECTED_FIELD_OFFSETS.p());
        while !eq_wrap_iter_wrap_iter::<u16>(begin_2, end_2) {
            let offset = *begin_2.deref() as i32;
            TrustedObject::clear_protected_pointer_field(result.arrow() as *mut TrustedObject, offset);
            __wrap_iter::<*const u16>::inc(&raw mut begin_2);
        }
        direct_handle_tagged::<Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData>(result, Self::isolate(this))
    }

    pub unsafe fn new_wasm_dispatch_table(
        this: *mut Self,
        length: i32,
        table_type: CanonicalValueType,
    ) -> DirectHandle<WasmDispatchTable> {
        let _cmp = cmp_le_impl_i32(length, WasmDispatchTable::MAX_LENGTH);
        rt::check!(_cmp, v8_fatal, c"length <= WasmDispatchTable::kMaxLength");
        let mut offheap_data = DirectHandle::<TrustedManaged<WasmDispatchTableData>>::new();
        if length > 0 {
            // TODO(jkummerow): Any chance to get a better estimate?
            let estimated_offheap_size: usize = 0;
            offheap_data = TrustedManaged::<WasmDispatchTableData>::from(
                Self::isolate(this),
                estimated_offheap_size,
                make_shared_2::<WasmDispatchTableData>(),
            );
        }
        let bytes = WasmDispatchTable::size_for(length);
        let result = unchecked_cast_heap_object::<Tagged<WasmDispatchTable>>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                bytes,
                AllocationType::Trusted,
                <Tagged<Map>>::from_tagged_read_only(Self::read_only_roots(this).wasm_dispatch_table_map()),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        HeapObject::write_field::<i32>(result.arrow() as *const HeapObject, WasmDispatchTable::LENGTH_OFFSET, length);
        HeapObject::write_field::<i32>(result.arrow() as *const HeapObject, WasmDispatchTable::CAPACITY_OFFSET, length);
        if length > 0 {
            WasmDispatchTable::set_protected_offheap_data(
                result.arrow(),
                offheap_data.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            WasmDispatchTable::clear_protected_offheap_data(result.arrow());
        }
        WasmDispatchTable::set_protected_uses(
            result.arrow(),
            Self::empty_protected_weak_fixed_array(this).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmDispatchTable::set_table_type(result.arrow(), table_type);
        for i in 0..length {
            WasmDispatchTable::clear(result.arrow(), i, NewOrExistingEntry::NewEntry);
        }
        ExposedTrustedObject::init_and_publish(result.arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        direct_handle_tagged::<Tagged<WasmDispatchTable>, WasmDispatchTable>(result, Self::isolate(this))
    }

    pub unsafe fn new_wasm_dispatch_table_for_imports(
        this: *mut Self,
        length: i32,
    ) -> DirectHandle<WasmDispatchTableForImports> {
        let _cmp = cmp_le_impl_i32(length, WasmDispatchTableForImports::MAX_LENGTH);
        rt::check!(_cmp, v8_fatal, c"length <= WasmDispatchTableForImports::kMaxLength");
        // Very rough estimate: half the imports need wrappers, each wrapper needs
        // an entry in a std::unordered_map<int, std::shared_ptr<...>>, the map
        // is probably about half full.
        let per_entry_size: usize =
            size_of::<i32>() + size_of::<shared_ptr<WasmWrapperHandle>>() + 2 * size_of::<*mut rt::c_void>();
        let estimated_offheap_size = (length as usize).wrapping_mul(per_entry_size);
        let offheap_data = TrustedManaged::<WasmDispatchTableData>::from(
            Self::isolate(this),
            estimated_offheap_size,
            make_shared_2::<WasmDispatchTableData>(),
        );
        let bytes = WasmDispatchTableForImports::size_for(length);
        let result = unchecked_cast_heap_object::<Tagged<WasmDispatchTableForImports>>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                bytes,
                AllocationType::Trusted,
                <Tagged<Map>>::from_tagged_read_only(Self::read_only_roots(this).wasm_dispatch_table_for_imports_map()),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        HeapObject::write_field::<i32>(
            result.arrow() as *const HeapObject,
            WasmDispatchTableForImports::LENGTH_OFFSET,
            length,
        );
        WasmDispatchTableForImports::set_protected_offheap_data(
            result.arrow(),
            offheap_data.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        for i in 0..length {
            WasmDispatchTableForImports::clear(result.arrow(), i, NewOrExistingEntry::NewEntry);
        }
        direct_handle_tagged::<Tagged<WasmDispatchTableForImports>, WasmDispatchTableForImports>(
            result,
            Self::isolate(this),
        )
    }

    pub unsafe fn new_wasm_type_info(
        this: *mut Self,
        type_: CanonicalValueType,
        element_type: CanonicalValueType,
        opt_parent: DirectHandle<Map>,
        num_supertypes: i32,
        shared: StrongAlias<SharedFlagTag, bool>,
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
        let map = FactoryBase::<Self>::wasm_type_info_map::<Isolate>(this as *mut FactoryBase<Self>).deref();
        let result = cast::<TaggedHeapObject, Tagged<WasmTypeInfo>, WasmTypeInfo, HeapObject>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                WasmTypeInfo::size_for(actual_supertypes),
                if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const shared) {
                    AllocationType::SharedOld
                } else {
                    AllocationType::Old
                },
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(result.base, shared));
        WasmTypeInfo::set_supertypes_length(result.arrow(), actual_supertypes);
        let mut i: i32 = 0;
        if !opt_parent.is_null() {
            let parent_type_info = Map::wasm_type_info(opt_parent.arrow().arrow().arrow());
            while i < num_supertypes.wrapping_sub(1) {
                WasmTypeInfo::set_supertypes(
                    result.arrow(),
                    i,
                    WasmTypeInfo::supertypes_with_i(parent_type_info.arrow(), i),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                i += 1;
            }
            WasmTypeInfo::set_supertypes(
                result.arrow(),
                i,
                TaggedObject::from_tagged_impl(opt_parent.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            i = i.wrapping_add(1);
        }
        while i < actual_supertypes {
            WasmTypeInfo::set_supertypes(
                result.arrow(),
                i,
                TaggedObject::from_tagged_impl(
                    FactoryBase::<Self>::undefined_value(this as *mut FactoryBase<Self>).deref().base.base,
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            i += 1;
        }
        WasmTypeInfo::set_canonical_type(result.arrow(), type_.base.raw_bit_field());
        WasmTypeInfo::set_canonical_element_type(result.arrow(), element_type.base.raw_bit_field());
        direct_handle_tagged::<Tagged<WasmTypeInfo>, WasmTypeInfo>(result, Self::isolate(this))
    }

    pub unsafe fn new_wasm_import_data(
        this: *mut Self,
        callable: DirectHandle<HeapObject>,
        suspend: Suspend,
        importing_instance_data: MaybeDirectHandle<WasmTrustedInstanceData>,
        sig: *const CanonicalSig,
    ) -> DirectHandle<WasmImportData> {
        let wrapper_budget_cell = DirectHandle::<Cell>::from_handle(Self::new_cell_with_value(
            this,
            Smi::from_int((*V8_FLAGS.p()).wasm_wrapper_tiering_budget.to_i32()),
        ));
        let map = FactoryBase::<Self>::wasm_import_data_map::<Isolate>(this as *mut FactoryBase<Self>).deref();
        let result = trusted_cast::<TaggedHeapObject, Tagged<WasmImportData>, WasmImportData, HeapObject>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                Map::instance_size(map.arrow()),
                AllocationType::Trusted,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        WasmImportData::set_native_context(
            result.arrow(),
            Isolate::native_context(Self::isolate(this)).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmImportData::set_callable(
            result.arrow(),
            TaggedJSReceiver::from_tagged_union::<Union<Undefined, JSReceiver>>(cast::<
                TaggedHeapObject,
                TaggedUndefinedUnionJSReceiver,
                Union<Undefined, JSReceiver>,
                HeapObject,
            >(
                callable.deref_heap_object()
            )),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmImportData::set_suspend(result.arrow(), suspend);
        if importing_instance_data.is_null() {
            WasmImportData::clear_importing_instance_data(result.arrow());
        } else {
            WasmImportData::set_importing_instance_data(
                result.arrow(),
                importing_instance_data.to_handle_checked().deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        WasmImportData::set_wrapper_budget(
            result.arrow(),
            wrapper_budget_cell.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmImportData::set_sig(result.arrow(), sig);
        direct_handle_tagged::<Tagged<WasmImportData>, WasmImportData>(result, Self::isolate(this))
    }

    pub unsafe fn new_wasm_fast_api_call_data(
        this: *mut Self,
        signature: DirectHandle<HeapObject>,
        callback_data: DirectHandle<Object>,
    ) -> DirectHandle<WasmFastApiCallData> {
        let map = FactoryBase::<Self>::wasm_fast_api_call_data_map::<Isolate>(this as *mut FactoryBase<Self>).deref();
        let result = cast::<TaggedHeapObject, Tagged<WasmFastApiCallData>, WasmFastApiCallData, HeapObject>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                Map::instance_size(map.arrow()),
                AllocationType::Old,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        WasmFastApiCallData::set_signature(
            result.arrow(),
            signature.deref_heap_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmFastApiCallData::set_callback_data(
            result.arrow(),
            callback_data.deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmFastApiCallData::set_cached_map(
            result.arrow(),
            TaggedNullUnion::from_tagged_read_only::<Null>(Self::read_only_roots(this).null_value()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        direct_handle_tagged::<Tagged<WasmFastApiCallData>, WasmFastApiCallData>(result, Self::isolate(this))
    }

    pub unsafe fn new_wasm_internal_function(
        this: *mut Self,
        implicit_arg: DirectHandle<TrustedObject>,
        mut function_index: i32,
        mut call_target: WasmCodePointer,
        mut sig: *const CanonicalSig,
    ) -> DirectHandle<WasmInternalFunction> {
        FactoryBase::<Self>::make_2::<
            *mut Isolate,
            Union<WasmTrustedInstanceData, WasmImportData>,
            i32,
            WasmCodePointer,
            *const CanonicalSig,
            WasmInternalFunction,
            Isolate,
            DirectHandleWasmImportData,
            *mut *const CanonicalSig,
            { AllocationType::Trusted as u8 },
        >(
            this as *mut FactoryBase<Self>,
            &mut Self::isolate(this),
            &mut trusted_cast::<
                DirectHandle<TrustedObject>,
                DirectHandleWasmImportData,
                Union<WasmTrustedInstanceData, WasmImportData>,
                TrustedObject,
            >(implicit_arg),
            &raw mut function_index,
            &raw mut call_target,
            &raw mut sig,
        )
    }

    pub unsafe fn new_wasm_func_ref(
        this: *mut Self,
        mut internal_function: DirectHandle<WasmInternalFunction>,
        mut rtt: DirectHandle<Map>,
    ) -> DirectHandle<WasmFuncRef> {
        FactoryBase::<Self>::make_old::<
            DirectHandle<WasmInternalFunction>,
            DirectHandle<Map>,
            WasmFuncRef,
            DirectHandle<Map>,
            Tagged<WasmInternalFunction>,
            Tagged<Map>,
            Isolate,
        >(this as *mut FactoryBase<Self>, &raw mut internal_function, &raw mut rtt)
    }

    pub unsafe fn new_wasm_resume_data(
        this: *mut Self,
        suspender: DirectHandle<WasmSuspenderObject>,
        on_resume: OnResume,
    ) -> DirectHandle<WasmResumeData> {
        let map = FactoryBase::<Self>::wasm_resume_data_map::<Isolate>(this as *mut FactoryBase<Self>).deref();
        let result = cast::<TaggedHeapObject, Tagged<WasmResumeData>, WasmResumeData, HeapObject>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                Map::instance_size(map.arrow()),
                AllocationType::Old,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        WasmResumeData::set_trusted_suspender(
            result.arrow(),
            suspender.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmResumeData::set_on_resume(result.arrow(), on_resume as i32);
        direct_handle_tagged::<Tagged<WasmResumeData>, WasmResumeData>(result, Self::isolate(this))
    }

    pub unsafe fn new_wasm_suspender_object(this: *mut Self) -> DirectHandle<WasmSuspenderObject> {
        let map = FactoryBase::<Self>::wasm_suspender_object_map::<Isolate>(this as *mut FactoryBase<Self>).deref();
        let suspender = trusted_cast::<TaggedHeapObject, Tagged<WasmSuspenderObject>, WasmSuspenderObject, HeapObject>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                Map::instance_size(map.arrow()),
                AllocationType::Trusted,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        WasmSuspenderObject::set_stack(suspender.arrow(), std::ptr::null_mut::<StackMemory>());
        WasmSuspenderObject::clear_parent(suspender.arrow());
        WasmSuspenderObject::set_promise(
            suspender.arrow(),
            TaggedJSPromise::from_tagged::<Undefined>(
                FactoryBase::<Self>::undefined_value(this as *mut FactoryBase<Self>).deref(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmSuspenderObject::set_resume(
            suspender.arrow(),
            TaggedJSObjectOrUndefined::from_tagged::<Undefined>(
                FactoryBase::<Self>::undefined_value(this as *mut FactoryBase<Self>).deref(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmSuspenderObject::set_reject(
            suspender.arrow(),
            TaggedJSObjectOrUndefined::from_tagged::<Undefined>(
                FactoryBase::<Self>::undefined_value(this as *mut FactoryBase<Self>).deref(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        ExposedTrustedObject::init_and_publish(suspender.arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        direct_handle_tagged::<Tagged<WasmSuspenderObject>, WasmSuspenderObject>(suspender, Self::isolate(this))
    }

    pub unsafe fn new_wasm_suspender_object_initialized(this: *mut Self) -> DirectHandle<WasmSuspenderObject> {
        let promise = DirectHandle::<JSPromise>::from_handle(Self::new_js_promise(this, DirectHandle::<Object>::new()));
        let suspender = Self::new_wasm_suspender_object(this);
        WasmSuspenderObject::set_promise(
            suspender.arrow().arrow().arrow(),
            TaggedJSPromise::from_tagged::<JSPromise>(promise.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Instantiate the callable object which resumes this Suspender. This will be
        // used implicitly as the onFulfilled callback of the returned JS promise.
        let resume_data = Self::new_wasm_resume_data(this, suspender, OnResume::Continue);
        let resume_sfi = Self::new_shared_function_info_for_wasm_resume(this, resume_data);
        let context = DirectHandle::<Context>::from_handle_native_context(Isolate::native_context(Self::isolate(this)));
        let resume: DirectHandle<JSObject> = {
            rt::local!(t = JSFunctionBuilder::construct(Self::isolate(this), resume_sfi, context));
            DirectHandle::<JSObject>::from_handle_js_function(JSFunctionBuilder::build(t))
        };
        let reject_data = Self::new_wasm_resume_data(Isolate::factory(Self::isolate(this)), suspender, OnResume::Throw);
        let reject_sfi =
            Self::new_shared_function_info_for_wasm_resume(Isolate::factory(Self::isolate(this)), reject_data);
        let reject: DirectHandle<JSObject> = {
            rt::local!(t = JSFunctionBuilder::construct(Self::isolate(this), reject_sfi, context));
            DirectHandle::<JSObject>::from_handle_js_function(JSFunctionBuilder::build(t))
        };
        WasmSuspenderObject::set_resume(
            suspender.arrow().arrow().arrow(),
            TaggedJSObjectOrUndefined::from_tagged::<JSObject>(resume.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmSuspenderObject::set_reject(
            suspender.arrow().arrow().arrow(),
            TaggedJSObjectOrUndefined::from_tagged::<JSObject>(reject.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        suspender
    }

    pub unsafe fn new_wasm_continuation_object(
        this: *mut Self,
        stack_obj: DirectHandle<WasmStackObject>,
    ) -> DirectHandle<WasmContinuationObject> {
        let map = FactoryBase::<Self>::wasm_continuation_object_map::<Isolate>(this as *mut FactoryBase<Self>).deref();
        let obj = cast::<TaggedHeapObject, Tagged<WasmContinuationObject>, WasmContinuationObject, HeapObject>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                Map::instance_size(map.arrow()),
                AllocationType::Young,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        let cont = DirectHandle::<WasmContinuationObject>::with_object(obj, Self::isolate(this));
        WasmContinuationObject::set_stack_obj(
            cont.arrow().arrow().arrow(),
            stack_obj.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        cont
    }

    pub unsafe fn new_wasm_stack_object(this: *mut Self, stack: *mut StackMemory) -> DirectHandle<WasmStackObject> {
        let map = FactoryBase::<Self>::wasm_stack_object_map::<Isolate>(this as *mut FactoryBase<Self>).deref();
        let obj = cast::<TaggedHeapObject, Tagged<WasmStackObject>, WasmStackObject, HeapObject>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                Map::instance_size(map.arrow()),
                AllocationType::Young,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        let result = DirectHandle::<WasmStackObject>::with_object(obj, Self::isolate(this));
        WasmStackObject::init_stack(
            result.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(Self::isolate(this)),
            stack,
        );
        result
    }

    pub unsafe fn new_wasm_exported_function_data(
        this: *mut Self,
        instance_data: DirectHandle<WasmTrustedInstanceData>,
        func_ref: DirectHandle<WasmFuncRef>,
        internal_function: DirectHandle<WasmInternalFunction>,
        wrapper_budget: i32,
        promise: Promise,
    ) -> DirectHandle<WasmExportedFunctionData> {
        let func_index = WasmInternalFunction::function_index(internal_function.arrow().arrow().arrow());
        let wrapper_budget_cell =
            DirectHandle::<Cell>::from_handle(Self::new_cell_with_value(this, Smi::from_int(wrapper_budget)));
        let map =
            FactoryBase::<Self>::wasm_exported_function_data_map::<Isolate>(this as *mut FactoryBase<Self>).deref();
        let result =
            trusted_cast::<TaggedHeapObject, Tagged<WasmExportedFunctionData>, WasmExportedFunctionData, HeapObject>(
                FactoryBase::<Self>::allocate_raw_with_immortal_map(
                    this as *mut FactoryBase<Self>,
                    Map::instance_size(map.arrow()),
                    AllocationType::Trusted,
                    map,
                    AllocationAlignment::TaggedAligned,
                    AllocationHint::new(),
                ),
            );
        WasmFunctionData::set_func_ref(
            result.arrow() as *mut WasmFunctionData,
            func_ref.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmFunctionData::set_internal(
            result.arrow() as *mut WasmFunctionData,
            internal_function.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmExportedFunctionData::set_instance_data(
            result.arrow(),
            instance_data.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmExportedFunctionData::set_function_index(result.arrow(), func_index);
        WasmExportedFunctionData::set_wrapper_budget(
            result.arrow(),
            wrapper_budget_cell.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // We can't skip the write barrier because Code objects are not immovable.
        WasmExportedFunctionData::set_c_wrapper_code(
            result.arrow(),
            Builtins::code_handle(Isolate::builtins(Self::isolate(this)), builtin::Illegal).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmExportedFunctionData::set_packed_args_size(result.arrow(), 0);
        WasmFunctionData::set_js_promise_flags(
            result.arrow() as *mut WasmFunctionData,
            (BitFieldSuspend::encode_suspend(Suspend::NoSuspend) | BitFieldPromise::encode_promise(promise)) as i32,
        );
        ExposedTrustedObject::init_and_publish(result.arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        direct_handle_tagged::<Tagged<WasmExportedFunctionData>, WasmExportedFunctionData>(result, Self::isolate(this))
    }

    pub unsafe fn new_wasm_capi_function_data(
        this: *mut Self,
        call_target: usize,
        embedder_data: DirectHandle<CppGCManagedBase>,
        rtt: DirectHandle<Map>,
        sig: *const CanonicalSig,
    ) -> DirectHandle<WasmCapiFunctionData> {
        let import_data = Self::new_wasm_import_data(
            this,
            DirectHandle::<HeapObject>::from_handle_undefined(FactoryBase::<Self>::undefined_value(
                this as *mut FactoryBase<Self>,
            )),
            Suspend::NoSuspend,
            MaybeDirectHandle::<WasmTrustedInstanceData>::from_direct_handle(
                DirectHandle::<WasmTrustedInstanceData>::new(),
            ),
            sig,
        );
        let internal = Self::new_wasm_internal_function(
            this,
            DirectHandle::<TrustedObject>::from_direct_handle_wasm_import_data(import_data),
            -1,
            WasmCodePointerTable::get_or_create_handle_for_native_function(
                get_process_wide_wasm_code_pointer_table(),
                call_target,
            ),
            sig,
        );
        let func_ref = Self::new_wasm_func_ref(this, internal, rtt);
        // We have no generic wrappers for C-API functions, so we don't need to
        // set any call origin on {import_data}.
        let map = FactoryBase::<Self>::wasm_capi_function_data_map::<Isolate>(this as *mut FactoryBase<Self>).deref();
        let result = trusted_cast::<TaggedHeapObject, Tagged<WasmCapiFunctionData>, WasmCapiFunctionData, HeapObject>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                Map::instance_size(map.arrow()),
                AllocationType::Trusted,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        WasmFunctionData::set_func_ref(
            result.arrow() as *mut WasmFunctionData,
            func_ref.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmFunctionData::set_internal(
            result.arrow() as *mut WasmFunctionData,
            internal.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmCapiFunctionData::set_embedder_data(
            result.arrow(),
            embedder_data.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmFunctionData::set_js_promise_flags(
            result.arrow() as *mut WasmFunctionData,
            (BitFieldSuspend::encode_suspend(Suspend::NoSuspend) | BitFieldPromise::encode_promise(Promise::NoPromise))
                as i32,
        );
        ExposedTrustedObject::init_and_publish(result.arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        direct_handle_tagged::<Tagged<WasmCapiFunctionData>, WasmCapiFunctionData>(result, Self::isolate(this))
    }

    /// The resulting array will be uninitialized, which means GC might fail for
    /// reference arrays until initialization. Follow this up with a
    /// {DisallowGarbageCollection} scope until initialization.
    pub unsafe fn new_wasm_array_uninitialized(
        this: *mut Self,
        length: u32,
        map: DirectHandle<Map>,
        allocation: AllocationType,
    ) -> Tagged<WasmArray> {
        let element_size = WasmArray::decode_element_size_from_map(map.deref());
        let is_shared = matches!(allocation, AllocationType::SharedOld);
        let raw = Self::allocate_raw(
            this,
            WasmArray::size_for_i32(element_size, length as i32, StrongAlias::<SharedFlagTag, bool>::new(is_shared)),
            allocation,
            if is_shared { AllocationAlignment::DoubleAligned } else { AllocationAlignment::TaggedAligned },
            AllocationHint::new(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            raw.arrow(),
            Self::isolate(this),
            map.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let result = cast::<TaggedHeapObject, Tagged<WasmArray>, WasmArray, HeapObject>(raw);
        JSReceiver::set_raw_properties_or_hash_relaxed_store_tag(
            result.arrow() as *mut JSReceiver,
            TaggedUnion::<UnionSwissNameDictionary, TaggedObject>::from_tagged::<FixedArray>(
                FactoryBase::<Self>::empty_fixed_array(this as *mut FactoryBase<Self>).deref(),
            ),
            RELAXED_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmArray::set_length(result.arrow(), length);
        result
    }

    pub unsafe fn new_wasm_array(
        this: *mut Self,
        element_type: ValueType,
        length: u32,
        mut initial_value: WasmValue,
        map: DirectHandle<Map>,
        allocation: AllocationType,
        write_barrier: WriteBarrierMode,
    ) -> DirectHandle<WasmArray> {
        let result = Self::new_wasm_array_uninitialized(this, length, map, allocation);
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.base, allocation));
        if element_type.base.is_numeric() {
            if WasmValue::zero_byte_representation(&raw mut initial_value) {
                rt::memset(
                    WasmArray::element_address(result.arrow(), 0) as *mut rt::c_void,
                    0i32,
                    length.wrapping_mul(element_type.base.value_kind_size() as u32) as usize,
                );
            } else {
                let packed = WasmValue::packed(&raw const initial_value, element_type);
                for i in 0..length {
                    let address = WasmArray::element_address(result.arrow(), i);
                    WasmValue::copy_to(&raw const packed, address as *mut u8);
                }
            }
        } else {
            for i in 0..length {
                WasmArray::set_tagged_element(
                    result.arrow(),
                    i,
                    WasmValue::to_ref(&raw const initial_value),
                    write_barrier,
                );
            }
        }
        direct_handle_tagged::<Tagged<WasmArray>, WasmArray>(result, Self::isolate(this))
    }

    pub unsafe fn new_wasm_array_from_elements(
        this: *mut Self,
        type_: *const ArrayType,
        elements: Vector<WasmValue>,
        map: DirectHandle<Map>,
        allocation: AllocationType,
    ) -> DirectHandle<WasmArray> {
        let length = elements.size() as u32;
        let result = Self::new_wasm_array_uninitialized(this, length, map, allocation);
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.base, allocation));
        if (*type_).element_type().base.is_numeric() {
            for i in 0..length {
                let address = WasmArray::element_address(result.arrow(), i);
                WasmValue::copy_to(
                    &WasmValue::packed(elements.index(i as usize), (*type_).element_type()),
                    address as *mut u8,
                );
            }
        } else {
            for i in 0..length {
                WasmArray::set_tagged_element(
                    result.arrow(),
                    i,
                    WasmValue::to_ref(elements.index(i as usize)),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        direct_handle_tagged::<Tagged<WasmArray>, WasmArray>(result, Self::isolate(this))
    }

    pub unsafe fn new_wasm_array_from_memory(
        this: *mut Self,
        length: u32,
        map: DirectHandle<Map>,
        allocation: AllocationType,
        element_type: CanonicalValueType,
        source: ConstVector<u8>,
    ) -> DirectHandle<WasmArray> {
        let result = Self::new_wasm_array_uninitialized(this, length, map, allocation);
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.base, allocation));
        let byte_length = length.wrapping_mul(element_type.base.value_kind_size() as u32) as usize;
        mem_copy(
            WasmArray::element_address(result.arrow(), 0) as *mut rt::c_void,
            source.data() as *const rt::c_void,
            byte_length,
        );
        direct_handle_tagged::<Tagged<WasmArray>, WasmArray>(result, Self::isolate(this))
    }

    /// Returns a handle to a WasmArray if successful, or a Smi containing a
    /// {MessageTemplate} if computing the array's elements leads to an error.
    pub unsafe fn new_wasm_array_from_element_segment(
        this: *mut Self,
        trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
        segment_index: u32,
        start_offset: u32,
        length: u32,
        map: DirectHandle<Map>,
        allocation: AllocationType,
        element_type: CanonicalValueType,
    ) -> DirectHandle<Object> {
        // If the element segment has not been initialized yet, lazily initialize it
        // now.
        let mut opt_error = initialize_element_segment(
            Self::isolate(this),
            trusted_instance_data,
            segment_index,
            PrecreateExternal::OnlyInternalFunction,
        );
        if opt_error.base.base.base.base.base.has_value() {
            return DirectHandle::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                Smi::from_enum_message_template(*optional::<MessageTemplate>::value_mut(&raw mut opt_error)),
                Self::isolate(this),
            ));
        }
        let elements = direct_handle_tagged::<Tagged<FixedArray>, FixedArray>(
            cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                WasmTrustedInstanceData::element_segments(trusted_instance_data.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                segment_index,
            )),
            Self::isolate(this),
        );
        let result = Self::new_wasm_array_uninitialized(this, length, map, allocation);
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(result.base, allocation));
        if length > 0 {
            let mut wb_mode = WriteBarrierMode::UPDATE_WRITE_BARRIER;
            if matches!(allocation, AllocationType::Young) {
                wb_mode = WriteBarrierMode::SKIP_WRITE_BARRIER;
            }
            Heap::copy_range::<CompressedObjectSlot>(
                Isolate::heap(Self::isolate(this)),
                result.base,
                WasmArray::element_slot(result.arrow(), 0),
                <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
                    elements.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    start_offset,
                ),
                length,
                wb_mode,
            );
        }
        DirectHandle::from_direct_handle_wasm_array(direct_handle_tagged::<Tagged<WasmArray>, WasmArray>(
            result,
            Self::isolate(this),
        ))
    }

    /// The resulting struct will be uninitialized, which means GC might fail for
    /// reference structs until initialization. Follow this up with a
    /// {DisallowGarbageCollection} scope until initialization.
    pub unsafe fn new_wasm_struct_uninitialized(
        this: *mut Self,
        type_: *const StructType,
        map: DirectHandle<Map>,
        allocation: AllocationType,
    ) -> Handle<WasmStruct> {
        let alignment: AllocationAlignment =
            if *StrongAlias::<SharedFlagTag, bool>::to_bool(&StructTypeBase::is_shared(type_ as *const StructTypeBase))
            {
                AllocationAlignment::DoubleAligned
            } else {
                AllocationAlignment::TaggedAligned
            };
        let raw = Self::allocate_raw(this, WasmStruct::size(type_), allocation, alignment, AllocationHint::new());
        HeapObject::set_map_after_allocation::<Isolate>(
            raw.arrow(),
            Self::isolate(this),
            map.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let result = cast::<TaggedHeapObject, Tagged<WasmStruct>, WasmStruct, HeapObject>(raw);
        JSReceiver::set_raw_properties_or_hash_relaxed_store_tag(
            result.arrow() as *mut JSReceiver,
            TaggedUnion::<UnionSwissNameDictionary, TaggedObject>::from_tagged::<FixedArray>(
                FactoryBase::<Self>::empty_fixed_array(this as *mut FactoryBase<Self>).deref(),
            ),
            RELAXED_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        handle::<Tagged<WasmStruct>, WasmStruct>(result, Self::isolate(this))
    }

    pub unsafe fn new_wasm_custom_map_uninitialized(
        this: *mut Self,
        descriptor: *const StructType,
        described_index: CanonicalTypeIndex,
        described_size: i32,
        described_instance_type: InstanceType,
        rtt_parent: DirectHandle<Map>,
        num_supertypes: i32,
        map: DirectHandle<Map>,
    ) -> Handle<WasmCustomMap> {
        let shared = StructTypeBase::is_shared(descriptor as *const StructTypeBase);
        let no_array_element = WASM_BOTTOM.base.to_canonical_value_type();
        // If we had a CanonicalHeapType, we could use that here.
        let heaptype = CanonicalValueType::ref_(described_index, shared, RefTypeKind::Struct);
        let type_info = Self::new_wasm_type_info(this, heaptype, no_array_element, rtt_parent, num_supertypes, shared);
        // Allocate in old space because we expect descriptors to be long-lived.
        let allocation: AllocationType = if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const shared) {
            AllocationType::SharedOld
        } else {
            AllocationType::Old
        };
        let alignment: AllocationAlignment = if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const shared) {
            AllocationAlignment::DoubleAligned
        } else {
            AllocationAlignment::TaggedAligned
        };
        let descriptor_size = WasmCustomMap::size(descriptor);
        let raw = Self::allocate_raw(this, descriptor_size, allocation, alignment, AllocationHint::new());
        HeapObject::set_map_after_allocation::<Isolate>(
            raw.arrow(),
            Self::isolate(this),
            map.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let result = cast::<TaggedHeapObject, Tagged<WasmCustomMap>, WasmCustomMap, HeapObject>(raw);
        let inobject_properties: i32 = 0;
        // If NO_ELEMENTS were supported, we could use that here.
        let elements_kind = ElementsKind::TERMINAL_FAST_ELEMENTS_KIND;
        let roots = ReadOnlyRoots::from_isolate(Self::isolate(this));
        Self::initialize_map(
            this,
            <Tagged<Map>>::from_tagged::<WasmCustomMap>(result),
            described_instance_type,
            VARIABLE_SIZE_SENTINEL,
            elements_kind,
            inobject_properties,
            roots,
            false,
        );
        WasmCustomMap::set_native_context_for_wrapper(
            result.arrow(),
            Isolate::raw_native_context(Self::isolate(this)),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_wasm_type_info(result.arrow() as *mut Map, type_info.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Map::set_is_extensible(result.arrow() as *mut Map, false);
        Map::set_immediate_supertype_map(
            result.arrow() as *mut Map,
            rtt_parent.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmCustomMap::set_js_wrapper(
            result.arrow(),
            TaggedWasmCustomMapWrapper::from_tagged::<Null>(
                FactoryBase::<Self>::null_value(this as *mut FactoryBase<Self>).deref(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WasmStruct::encode_instance_size_in_map(described_size, <Tagged<Map>>::from_tagged::<WasmCustomMap>(result));
        StatsCounter::increment(Counters::maps_created(Isolate::counters(Self::isolate(this))), 1);
        handle::<Tagged<WasmCustomMap>, WasmCustomMap>(result, Self::isolate(this))
    }

    /// TODO(jkummerow): Replace with ...Uninitialized variant.
    pub unsafe fn new_wasm_struct(
        this: *mut Self,
        type_: *const StructType,
        args: *mut WasmValue,
        map: DirectHandle<Map>,
    ) -> DirectHandle<WasmStruct> {
        let alignment: AllocationAlignment =
            if *StrongAlias::<SharedFlagTag, bool>::to_bool(&StructTypeBase::is_shared(type_ as *const StructTypeBase))
            {
                AllocationAlignment::DoubleAligned
            } else {
                AllocationAlignment::TaggedAligned
            };
        let raw = Self::allocate_raw(
            this,
            WasmStruct::size(type_),
            if *StrongAlias::<SharedFlagTag, bool>::to_bool(&StructTypeBase::is_shared(type_ as *const StructTypeBase))
            {
                AllocationType::SharedOld
            } else {
                AllocationType::Young
            },
            alignment,
            AllocationHint::new(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            raw.arrow(),
            Self::isolate(this),
            map.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let result = cast::<TaggedHeapObject, Tagged<WasmStruct>, WasmStruct, HeapObject>(raw);
        JSReceiver::set_raw_properties_or_hash_relaxed_store_tag(
            result.arrow() as *mut JSReceiver,
            TaggedUnion::<UnionSwissNameDictionary, TaggedObject>::from_tagged::<FixedArray>(
                FactoryBase::<Self>::empty_fixed_array(this as *mut FactoryBase<Self>).deref(),
            ),
            RELAXED_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(
            result.base,
            StructTypeBase::is_shared(type_ as *const StructTypeBase),
        ));
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            let mut offset = StructTypeBase::field_offset(type_ as *const StructTypeBase, i) as i32;
            if StructType::field(type_, i).base.is_numeric() {
                let address = WasmStruct::raw_field_address(result.arrow(), offset);
                WasmValue::copy_to(
                    &WasmValue::packed(args.offset(i as isize), StructType::field(type_, i)),
                    address as *mut u8,
                );
            } else {
                offset = offset.wrapping_add(WasmStruct::HEADER_SIZE);
                <TaggedField<Object>>::store_i32::<TaggedObject>(
                    result.base,
                    offset,
                    WasmValue::to_ref(args.offset(i as isize)).deref_object(),
                );
            }
            i += 1;
        }
        direct_handle_tagged::<Tagged<WasmStruct>, WasmStruct>(result, Self::isolate(this))
    }

    pub unsafe fn new_shared_function_info_for_wasm_exported_function(
        this: *mut Self,
        name: DirectHandle<String>,
        data: DirectHandle<WasmExportedFunctionData>,
        len: i32,
        adapt: StrongAlias<AdaptArgumentsTag, bool>,
    ) -> DirectHandle<SharedFunctionInfo> {
        DirectHandle::from_handle(FactoryBase::<Self>::new_shared_function_info_string::<Isolate>(
            this as *mut FactoryBase<Self>,
            MaybeDirectHandle::<String>::from_direct_handle(name),
            MaybeDirectHandle::<HeapObject>::from_direct_handle_wasm_exported_function_data(data),
            builtin::NoBuiltinId,
            len,
            adapt,
            FunctionKind::NormalFunction,
        ))
    }

    pub unsafe fn new_shared_function_info_for_wasm_resume(
        this: *mut Self,
        data: DirectHandle<WasmResumeData>,
    ) -> DirectHandle<SharedFunctionInfo> {
        DirectHandle::from_handle(FactoryBase::<Self>::new_shared_function_info_string::<Isolate>(
            this as *mut FactoryBase<Self>,
            MaybeDirectHandle::<String>::new(),
            MaybeDirectHandle::<HeapObject>::from_direct_handle_wasm_resume_data(data),
            builtin::NoBuiltinId,
            1,
            ADAPT,
            FunctionKind::NormalFunction,
        ))
    }

    pub unsafe fn new_shared_function_info_for_wasm_capi_function(
        this: *mut Self,
        data: DirectHandle<WasmCapiFunctionData>,
    ) -> DirectHandle<SharedFunctionInfo> {
        DirectHandle::from_handle(FactoryBase::<Self>::new_shared_function_info_string::<Isolate>(
            this as *mut FactoryBase<Self>,
            MaybeDirectHandle::<String>::new(),
            MaybeDirectHandle::<HeapObject>::from_direct_handle_wasm_capi_function_data(data),
            builtin::NoBuiltinId,
            0,
            DONT_ADAPT,
            FunctionKind::ConciseMethod,
        ))
    }

    pub unsafe fn new_cell_with_value(this: *mut Self, mut value: TaggedSmi) -> Handle<Cell> {
        indirect_handle_with_isolate::<Cell>(
            FactoryBase::<Self>::make_3::<TaggedSmi, Cell, { AllocationType::Old as u8 }>(
                this as *mut FactoryBase<Self>,
                &raw mut value,
            ),
            Self::isolate(this),
        )
    }

    pub unsafe fn new_cell(this: *mut Self) -> Handle<Cell> {
        indirect_handle_with_isolate::<Cell>(
            FactoryBase::<Self>::make::<Cell, Isolate, { AllocationType::Old as u8 }>(this as *mut FactoryBase<Self>),
            Self::isolate(this),
        )
    }

    pub unsafe fn new_no_closures_cell(this: *mut Self) -> DirectHandle<FeedbackCell> {
        FactoryBase::<Self>::make_3::<TaggedMapReadOnly, FeedbackCell, { AllocationType::Old as u8 }>(
            this as *mut FactoryBase<Self>,
            &mut Self::read_only_roots(this).no_closures_cell_map(),
        )
    }

    pub unsafe fn new_one_closure_cell(
        this: *mut Self,
        mut value: DirectHandle<ClosureFeedbackCellArray>,
    ) -> DirectHandle<FeedbackCell> {
        FactoryBase::<Self>::make_direct_handle_ref::<
            TaggedMapReadOnly,
            ClosureFeedbackCellArray,
            FeedbackCell,
            Isolate,
            { AllocationType::Old as u8 },
        >(
            this as *mut FactoryBase<Self>, &mut Self::read_only_roots(this).one_closure_cell_map(), &raw mut value
        )
    }

    pub unsafe fn new_many_closures_cell(this: *mut Self, allocation: AllocationType) -> DirectHandle<FeedbackCell> {
        FactoryBase::<Self>::make_with_allocation_3::<TaggedMapReadOnly, FeedbackCell>(
            this as *mut FactoryBase<Self>,
            allocation,
            &mut Self::read_only_roots(this).many_closures_cell_map(),
        )
    }

    pub unsafe fn new_property_cell(
        this: *mut Self,
        name: DirectHandle<Name>,
        details: PropertyDetails,
        value: DirectHandle<Object>,
        allocation: AllocationType,
    ) -> Handle<PropertyCell> {
        const { assert!(size_of::<PropertyCell>() <= MAX_REGULAR_HEAP_OBJECT_SIZE as usize) };
        let cell = cast::<TaggedHeapObject, Tagged<PropertyCell>, PropertyCell, HeapObject>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                size_of::<PropertyCell>() as i32,
                allocation,
                FactoryBase::<Self>::global_property_cell_map::<Isolate>(this as *mut FactoryBase<Self>).deref(),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        PropertyCell::set_dependent_code(
            cell.arrow(),
            DependentCode::empty_dependent_code(&ReadOnlyRoots::from_isolate(Self::isolate(this))),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let mode: WriteBarrierMode = if matches!(allocation, AllocationType::Young) {
            WriteBarrierMode::SKIP_WRITE_BARRIER
        } else {
            WriteBarrierMode::UPDATE_WRITE_BARRIER
        };
        PropertyCell::set_name(cell.arrow(), name.deref(), mode);
        PropertyCell::set_value(cell.arrow(), value.deref_object(), mode);
        PropertyCell::set_property_details_raw(cell.arrow(), details.as_smi(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        handle::<Tagged<PropertyCell>, PropertyCell>(cell, Self::isolate(this))
    }

    pub unsafe fn new_protector(this: *mut Self) -> DirectHandle<PropertyCell> {
        DirectHandle::from_handle(Self::new_property_cell(
            this,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Self>::empty_string(
                this as *mut FactoryBase<Self>,
            )),
            PropertyDetails::empty(PropertyCellType::ConstantType),
            DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                Smi::from_int(Protectors::PROTECTOR_VALID),
                Self::isolate(this),
            )),
            AllocationType::Old,
        ))
    }

    pub unsafe fn new_transition_array(
        this: *mut Self,
        number_of_transitions: u32,
        slack: u32,
    ) -> DirectHandle<TransitionArray> {
        let capacity = TransitionArray::length_for(number_of_transitions.wrapping_add(slack) as i32) as u32;
        let array = DirectHandle::<TransitionArray>::from_handle(cast::<
            Handle<WeakFixedArray>,
            Handle<TransitionArray>,
            TransitionArray,
            WeakFixedArray,
        >(
            FactoryBase::<Self>::new_weak_fixed_array_with_map::<Isolate>(
                this as *mut FactoryBase<Self>,
                <Tagged<Map>>::from_tagged_read_only(Self::read_only_roots(this).transition_array_map()),
                capacity,
                AllocationType::Old,
            ),
        ));
        // Transition arrays are AllocationType::Old. When black allocation is on we
        // have to add the transition array to the list of
        // encountered_transition_arrays.
        let heap = Isolate::heap(Self::isolate(this));
        if IncrementalMarking::black_allocation(Heap::incremental_marking(heap)) {
            MarkCompactCollector::add_transition_array(Heap::mark_compact_collector(heap), array.deref());
        }
        <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::set_union(
            array.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
            TransitionArray::PROTOTYPE_TRANSITIONS_INDEX as u32,
            Smi::zero(),
        );
        <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::set_union(
            array.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
            TransitionArray::SIDE_STEP_TRANSITIONS_INDEX as u32,
            Smi::zero(),
        );
        <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::set_union(
            array.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
            TransitionArray::TRANSITION_LENGTH_INDEX as u32,
            Smi::from_uint(number_of_transitions),
        );
        array
    }

    /// Allocate a tenured AllocationSite. Its payload is null.
    pub unsafe fn new_allocation_site(this: *mut Self) -> Handle<AllocationSite> {
        let site = Handle::<AllocationSite>::with_object(
            cast::<TaggedHeapObject, Tagged<AllocationSite>, AllocationSite, HeapObject>(Self::make(
                this,
                DirectHandle::<Map>::from_handle(FactoryBase::<Self>::allocation_site_map::<Isolate>(
                    this as *mut FactoryBase<Self>,
                )),
                AllocationType::Old,
            )),
            Self::isolate(this),
        );
        AllocationSite::initialize(site.arrow().arrow());
        site
    }

    #[inline(always)]
    pub unsafe fn new_map_impl_new_contextless_map_closure(
        this: *mut Self,
        meta_map_provider: *mut NewContextlessMapClosure,
        map_size: i32,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle<Map> {
        let result = HeapAllocator::allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
            Self::allocator(this),
            map_size,
            allocation_type,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let roots = ReadOnlyRoots::from_isolate(Self::isolate(this));
        HeapObject::set_map_after_allocation::<Isolate>(
            result.arrow(),
            Self::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(NewContextlessMapClosure::call(meta_map_provider)),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        check_implies!(is_js_receiver(type_), V8HeapCompressionSchemeImpl::<MainCage>::compress_object(result.base.ptr()) > crate::static_roots::NonJsReceiverMapLimit, c"InstanceTypeChecker::IsJSReceiver(type) implies V8HeapCompressionScheme::CompressObject(result.ptr()) > InstanceTypeChecker::kNonJsReceiverMapLimit");
        StatsCounter::increment(Counters::maps_created(Isolate::counters(Self::isolate(this))), 1);
        handle::<Tagged<Map>, Map>(
            Self::initialize_map(
                this,
                cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(result),
                type_,
                instance_size,
                elements_kind,
                inobject_properties,
                roots,
                false,
            ),
            Self::isolate(this),
        )
    }

    /// Initializes the fields of a newly created Map using roots from the
    /// passed-in Heap. Exposed for tests and heap setup; other code should just
    /// call new_map which takes care of it.
    pub unsafe fn initialize_map(
        this: *mut Self,
        map: Tagged<Map>,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        roots: ReadOnlyRoots,
        during_bootstrap: bool,
    ) -> Tagged<Map> {
        Map::set_bit_field(map.arrow(), MapBits1::new(0));
        Map::set_bit_field2(map.arrow(), MapBits2::from_u8(BitFieldBool0U8::encode::<{ BIT_FIELD_SHIFT_0 }>(true)));
        let bit_field3 = (BitFieldI32_0_10::encode_i32::<{ BitFieldI32_0_10::MAX }, { BIT_FIELD_SHIFT_0 }>(
            INVALID_ENUM_CACHE_SENTINEL,
        ) | BitFieldBool22::encode_bool::<{ BIT_FIELD_SHIFT_22 }>(true)
            | BitFieldI32_29::encode_i32::<{ BitFieldI32_29::MAX }, { BIT_FIELD_SHIFT_29 }>(Map::NO_SLACK_TRACKING)
            | BitFieldBool27::encode_bool::<{ BIT_FIELD_SHIFT_27 }>(true)) as i32;
        Map::set_bit_field3(map.arrow(), MapBits3::from_u32(bit_field3 as u32));
        Map::set_instance_type(map.arrow(), type_);
        if during_bootstrap {
            Map::init_prototype_and_constructor_or_back_pointer_during_bootstrap(map.arrow(), roots);
        } else {
            Map::init_prototype_and_constructor_or_back_pointer(map.arrow(), roots);
        }
        Map::set_instance_size(map.arrow(), instance_size);
        if is_js_object(type_) {
            // JSObjects that may be allocated in RO space must have RO maps. No other
            // JS objects have RO maps.
            Map::set_in_object_properties_start_in_words_i32(
                map.arrow(),
                (instance_size / TAGGED_SIZE).wrapping_sub(inobject_properties),
            );
            Map::set_prototype_validity_cell(
                map.arrow(),
                TaggedSmiUnionCell::from_tagged_read_only::<Cell>(roots.invalid_prototype_validity_cell()),
                RELAXED_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            Map::set_inobject_properties_start_or_constructor_function_index(map.arrow(), 0);
            Map::set_prototype_validity_cell(
                map.arrow(),
                TaggedSmiUnionCell::from_tagged_smi(Map::NO_VALIDITY_CELL_SENTINEL),
                RELAXED_STORE,
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        }
        Map::set_dependent_code(
            map.arrow(),
            DependentCode::empty_dependent_code(&raw const roots),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Map::set_raw_transitions(
            map.arrow(),
            TaggedSmiUnionMapTransitionArray::from_tagged_smi(Smi::zero()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Map::set_in_object_unused_property_fields(map.arrow(), inobject_properties);
        Map::set_instance_descriptors_i32(
            map.arrow(),
            <Tagged<DescriptorArray>>::from_tagged_read_only(roots.empty_descriptor_array()),
            0,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        // Must be called only after |instance_type| and |instance_size| are set.
        Map::set_visitor_id(map.arrow(), Map::get_visitor_id(map));
        Map::set_elements_kind(map.arrow(), elements_kind);
        if (*V8_FLAGS.p()).log_maps.to_bool() {
            if (*V8_FLAGS.p()).log.to_bool() {
                V8FileLogger::map_create(Isolate::v8_file_logger(Self::isolate(this)), map);
            }
        }
        map
    }

    /// Allocates and initializes a new Map.
    pub unsafe fn new_map(
        this: *mut Self,
        meta_map_holder: DirectHandle<HeapObject>,
        map_size: i32,
        instance_type: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle<Map> {
        let mut meta_map_provider = NewMapClosure { meta_map_holder };
        let map = Self::new_map_impl::<NewMapClosure>(
            this,
            &raw mut meta_map_provider,
            map_size,
            instance_type,
            instance_size,
            elements_kind,
            inobject_properties,
            allocation_type,
        );
        map
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewMapClosure {
    pub meta_map_holder: DirectHandle<HeapObject>,
}

impl NewMapClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Tagged<Map> {
        // Tie new map to the same native context as given |meta_map_holder| object.
        let meta_map = HeapObject::map((*this).meta_map_holder.arrow().arrow_heap_object().arrow());
        meta_map
    }
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self) -> Tagged<Map>;
}

impl Call_2 for NewMapClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> Tagged<Map> { NewMapClosure::call(this) }
}

impl Factory {
    pub unsafe fn new_map_with_meta_map_i32(
        this: *mut Self,
        meta_map: DirectHandle<Map>,
        map_size: i32,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle<Map> {
        let mut meta_map_provider = NewMapWithMetaMapClosure { meta_map };
        let map = DirectHandle::<Map>::from_handle(Self::new_map_impl::<NewMapWithMetaMapClosure>(
            this,
            &raw mut meta_map_provider,
            map_size,
            type_,
            instance_size,
            elements_kind,
            inobject_properties,
            allocation_type,
        ));
        map
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewMapWithMetaMapClosure {
    pub meta_map: DirectHandle<Map>,
}

impl NewMapWithMetaMapClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Tagged<Map> {
        // Use given meta map.
        (*this).meta_map.deref()
    }
}

impl Call_2 for NewMapWithMetaMapClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> Tagged<Map> { NewMapWithMetaMapClosure::call(this) }
}

impl Factory {
    pub unsafe fn new_extended_map_with_meta_map(
        this: *mut Self,
        meta_map: DirectHandle<Map>,
        map_kind: ExtendedMapKind,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle<ExtendedMap> {
        let map_size = extended_map_size_for_kind(map_kind);
        let mut meta_map_provider = NewExtendedMapWithMetaMapClosure { meta_map };
        let map = DirectHandle::<ExtendedMap>::from_handle(unchecked_cast::<Map, ExtendedMap>(Self::new_map_impl::<
            NewExtendedMapWithMetaMapClosure,
        >(
            this,
            &raw mut meta_map_provider,
            map_size,
            type_,
            instance_size,
            elements_kind,
            inobject_properties,
            allocation_type,
        )));
        Map::set_is_extended_map(map.arrow().arrow().arrow() as *mut Map, true);
        ExtendedMap::set_map_kind_and_size(map.arrow().arrow().arrow(), map_kind, map_size);
        // Factory methods must initialize all tagged fields.
        let fields_count = map_size.wrapping_sub(ExtendedMap::START_OF_STRONG_EXTENDED_FIELDS_OFFSET) / TAGGED_SIZE;
        if fields_count > 0 {
            memset_tagged_slot_base::<CompressedObjectSlot>(
                HeapObject::raw_field(
                    map.arrow().arrow().arrow() as *const HeapObject,
                    ExtendedMap::START_OF_STRONG_EXTENDED_FIELDS_OFFSET,
                )
                .base,
                TaggedMaybeObject::from_tagged_read_only::<Undefined>(Self::read_only_roots(this).undefined_value()),
                fields_count as usize,
            );
        }
        map
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewExtendedMapWithMetaMapClosure {
    pub meta_map: DirectHandle<Map>,
}

impl NewExtendedMapWithMetaMapClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Tagged<Map> {
        // Use given meta map.
        (*this).meta_map.deref()
    }
}

impl Call_2 for NewExtendedMapWithMetaMapClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> Tagged<Map> { NewExtendedMapWithMetaMapClosure::call(this) }
}

impl Factory {
    pub unsafe fn new_contextful_map(
        this: *mut Self,
        creation_context_holder: DirectHandle<JSReceiver>,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle<Map> {
        // TODO(ishell): There should probably be a DCHECK(IsNCSpecific(type)) here.
        let mut meta_map_provider = FactoryNewContextfulMapClosure { creation_context_holder };
        let map = DirectHandle::<Map>::from_handle(Self::new_map_impl::<FactoryNewContextfulMapClosure>(
            this,
            &raw mut meta_map_provider,
            Map::SIZE,
            type_,
            instance_size,
            elements_kind,
            inobject_properties,
            allocation_type,
        ));
        map
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryNewContextfulMapClosure {
    pub creation_context_holder: DirectHandle<JSReceiver>,
}

impl FactoryNewContextfulMapClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Tagged<Map> {
        // Tie new map to the creation context of given |creation_context_holder|
        // object.
        let meta_map = HeapObject::map(
            HeapObject::map((*this).creation_context_holder.arrow().arrow().arrow() as *const HeapObject).arrow()
                as *const HeapObject,
        );
        meta_map
    }
}

impl Call_2 for FactoryNewContextfulMapClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> Tagged<Map> { FactoryNewContextfulMapClosure::call(this) }
}

impl Factory {
    pub unsafe fn new_contextful_map_native_context(
        this: *mut Self,
        native_context: DirectHandle<NativeContext>,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle<Map> {
        let mut meta_map_provider = FactoryNewContextfulMapClosure_2 { native_context };
        let map = DirectHandle::<Map>::from_handle(Self::new_map_impl::<FactoryNewContextfulMapClosure_2>(
            this,
            &raw mut meta_map_provider,
            Map::SIZE,
            type_,
            instance_size,
            elements_kind,
            inobject_properties,
            allocation_type,
        ));
        map
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryNewContextfulMapClosure_2 {
    pub native_context: DirectHandle<NativeContext>,
}

impl FactoryNewContextfulMapClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Tagged<Map> {
        // Tie new map to given native context.
        Context::meta_map((*this).native_context.arrow().arrow().arrow() as *const Context)
    }
}

impl Call_2 for FactoryNewContextfulMapClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> Tagged<Map> { FactoryNewContextfulMapClosure_2::call(this) }
}

impl Factory {
    pub unsafe fn new_contextful_map_native_context_extended_map_kind(
        this: *mut Self,
        native_context: DirectHandle<NativeContext>,
        map_kind: ExtendedMapKind,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle<ExtendedMap> {
        let meta_map = DirectHandle::<Map>::with_object(
            Context::meta_map(native_context.arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        Self::new_extended_map_with_meta_map(
            this,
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
        this: *mut Self,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle<Map> {
        let mut meta_map_provider = NewContextfulMapForCurrentContextClosure { this_: this };
        let map = Self::new_map_impl::<NewContextfulMapForCurrentContextClosure>(
            this,
            &raw mut meta_map_provider,
            Map::SIZE,
            type_,
            instance_size,
            elements_kind,
            inobject_properties,
            allocation_type,
        );
        map
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewContextfulMapForCurrentContextClosure {
    pub this_: *mut Factory,
}

impl NewContextfulMapForCurrentContextClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Tagged<Map> {
        // Tie new map to current native context.
        Context::meta_map(Isolate::raw_native_context(Factory::isolate((*this).this_)).arrow() as *const Context)
    }
}

impl Call_2 for NewContextfulMapForCurrentContextClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> Tagged<Map> { NewContextfulMapForCurrentContextClosure::call(this) }
}

impl Factory {
    pub unsafe fn new_contextless_map(
        this: *mut Self,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle<Map> {
        let mut meta_map_provider = NewContextlessMapClosure { this_: this };
        let map = Self::new_map_impl_new_contextless_map_closure(
            this,
            &raw mut meta_map_provider,
            Map::SIZE,
            type_,
            instance_size,
            elements_kind,
            inobject_properties,
            allocation_type,
        );
        map
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewContextlessMapClosure {
    pub this_: *mut Factory,
}

impl NewContextlessMapClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TaggedMapReadOnly {
        // The new map is not tied to any context.
        ReadOnlyRoots::from_isolate(Factory::isolate((*this).this_)).meta_map()
    }
}

impl Factory {
    /// Returns a deep copy of the JavaScript object.
    /// Properties and elements are copied too.
    pub unsafe fn copy_js_object(this: *mut Self, source: DirectHandle<JSObject>) -> Handle<JSObject> {
        Self::copy_js_object_with_allocation_site(this, source, DirectHandle::<AllocationSite>::new())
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
        this: *mut Self,
        source: DirectHandle<JSObject>,
        site: DirectHandle<AllocationSite>,
    ) -> Handle<JSObject> {
        let raw_map = HeapObject::map(source.arrow().arrow().arrow() as *const HeapObject);
        let instance_type = Map::instance_type(raw_map.arrow());
        check!(is_cloneable(instance_type), c"IsCloneable(instance_type)");
        let object_size = Map::instance_size(raw_map.arrow());
        let raw_clone = HeapAllocator::allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
            Self::allocator(this),
            object_size,
            AllocationType::Young,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        Heap::copy_block(
            raw_clone.address(),
            HeapObject::address(source.arrow().arrow().arrow() as *const HeapObject),
            StrongAlias::<HeapObjectSizeTag, u32>::from_move(object_size as u32),
        );
        let clone = Handle::<JSObject>::with_object(
            cast::<TaggedHeapObject, Tagged<JSObject>, JSObject, HeapObject>(raw_clone),
            Self::isolate(this),
        );
        let elements = JSObject::elements(source.arrow().arrow().arrow());
        // Update elements if necessary.
        if *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(elements.arrow())) > 0 {
            let mut elem = <Tagged<FixedArrayBase>>::new();
            if HeapObject::map(elements.arrow() as *const HeapObject).base.base.eq(
                FactoryBase::<Self>::fixed_cow_array_map::<Isolate>(this as *mut FactoryBase<Self>).deref().base.base,
            ) {
                elem = elements;
            } else if JSObject::has_double_elements(source.arrow().arrow().arrow()) {
                <Tagged<FixedArrayBase>>::assign::<Tagged<FixedDoubleArray>, FixedDoubleArray>(
                    &raw mut elem,
                    Self::copy_fixed_double_array(
                        this,
                        handle::<Tagged<FixedDoubleArray>, FixedDoubleArray>(
                            cast::<Tagged<FixedArrayBase>, Tagged<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
                                elements,
                            ),
                            Self::isolate(this),
                        ),
                    )
                    .deref(),
                );
            } else {
                <Tagged<FixedArrayBase>>::assign::<Tagged<FixedArray>, FixedArray>(
                    &raw mut elem,
                    Self::copy_fixed_array(
                        this,
                        handle::<Tagged<FixedArray>, FixedArray>(
                            cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(elements),
                            Self::isolate(this),
                        ),
                    )
                    .deref(),
                );
            }
            JSObject::set_elements(clone.arrow().arrow(), elem, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        // Update properties if necessary.
        if JSReceiver::has_fast_properties(source.arrow().arrow().arrow() as *const JSReceiver) {
            let properties = JSReceiver::property_array(source.arrow().arrow().arrow() as *const JSReceiver);
            if *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut PropertyArray::length(properties.arrow())) > 0 {
                // TODO(gsathya): Do not copy hash code.
                let prop = DirectHandle::<PropertyArray>::from_handle(Self::copy_array_with_map_property_array(
                    this,
                    direct_handle_tagged::<Tagged<PropertyArray>, PropertyArray>(properties, Self::isolate(this)),
                    direct_handle_tagged::<Tagged<Map>, Map>(
                        HeapObject::map(properties.arrow() as *const HeapObject),
                        Self::isolate(this),
                    ),
                    AllocationType::Young,
                ));
                JSReceiver::set_raw_properties_or_hash_relaxed_store_tag(
                    clone.arrow().arrow() as *mut JSReceiver,
                    unchecked_cast_2::<PropertyArray, TaggedUnion<UnionSwissNameDictionary, TaggedObject>>(
                        prop.deref(),
                    ),
                    RELAXED_STORE,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        } else {
            let copied_properties = DirectHandle::<Object>::from_handle_fixed_array(Self::copy_fixed_array(
                this,
                Handle::<FixedArray>::from_handle::<NameDictionary>(handle::<Tagged<NameDictionary>, NameDictionary>(
                    JSReceiver::property_dictionary(source.arrow().arrow().arrow() as *const JSReceiver),
                    Self::isolate(this),
                )),
            ));
            JSReceiver::set_raw_properties_or_hash_relaxed_store_tag(
                clone.arrow().arrow() as *mut JSReceiver,
                casting::unchecked_cast::<TaggedUnion<UnionSwissNameDictionary, TaggedObject>>(
                    copied_properties.deref_object(),
                ),
                RELAXED_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        if !site.is_null() {
            AllocationSiteCache::update(
                Isolate::allocation_site_cache(Self::isolate(this)),
                cast::<Tagged<JSObject>, Tagged<JSArray>, JSArray, JSObject>(clone.deref()),
                site.deref(),
            );
        }
        clone
    }
}

pub unsafe fn initialize_length<T: Copy, U: Copy>(array: Tagged<T>, length: u32)
where
    U: SetLength,
{
    <U as SetLength>::set_length(array.arrow() as *mut U, length);
}

pub unsafe fn initialize_length_property_array(array: Tagged<PropertyArray>, length: u32) {
    PropertyArray::initialize_length(array.arrow(), length);
}

#[inline]
pub unsafe fn init_embedder_fields(obj: Tagged<JSObject>, initial_value: TaggedObject) {
    let mut i: i32 = 0;
    while i < JSObject::get_embedder_field_count(obj.arrow()) {
        EmbedderDataSlot::initialize(&mut EmbedderDataSlot::with_object(obj, i), initial_value);
        i += 1;
    }
}

impl Factory {
    pub unsafe fn copy_array_with_map_property_array(
        this: *mut Self,
        src: DirectHandle<PropertyArray>,
        map: DirectHandle<Map>,
        allocation: AllocationType,
    ) -> Handle<PropertyArray> {
        let len =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut PropertyArray::length(src.arrow().arrow().arrow()));
        let new_object = FactoryBase::<Self>::allocate_raw_fixed_array(this as *mut FactoryBase<Self>, len, allocation);
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        HeapObject::set_map_after_allocation::<Isolate>(
            new_object.arrow(),
            Self::isolate(this),
            map.deref(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let result = cast::<TaggedHeapObject, Tagged<PropertyArray>, PropertyArray, HeapObject>(new_object);
        initialize_length_property_array(result, len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::get_write_barrier_mode(&raw mut mode, result.arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        PropertyArray::copy_elements(
            Self::isolate(this),
            result,
            0,
            src.deref(),
            0,
            len as i32,
            WriteBarrierModeScope::deref(&raw mut mode),
        );
        handle::<Tagged<PropertyArray>, PropertyArray>(result, Self::isolate(this))
    }

    pub unsafe fn copy_array_and_grow_fixed_array(
        this: *mut Self,
        src: DirectHandle<FixedArray>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle<FixedArray> {
        let old_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            src.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let new_len = old_len.wrapping_add(grow_by);
        // TODO(jgruber,v8:14345): Use T::Allocate instead.
        let new_object =
            FactoryBase::<Self>::allocate_raw_fixed_array(this as *mut FactoryBase<Self>, new_len, allocation);
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        HeapObject::set_map_after_allocation::<Isolate>(
            new_object.arrow(),
            Self::isolate(this),
            HeapObject::map(src.arrow().arrow().arrow() as *const HeapObject),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let result = cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(new_object);
        initialize_length::<FixedArray, FixedArrayBase>(result, new_len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::get_write_barrier_mode(&raw mut mode, result.arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        <TaggedArrayBase<FixedArray, Object>>::copy_elements::<CompressedObjectSlot>(
            Self::isolate(this),
            result,
            0,
            src.deref(),
            0,
            old_len,
            WriteBarrierModeScope::deref(&raw mut mode),
        );
        // TODO(jgruber,v8:14345): Enable the static assert once all T's support it:
        // static_assert(T::ELEMENT_SIZE == TAGGED_SIZE);
        memset_tagged_slot_base::<CompressedObjectSlot>(
            <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
                result.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                old_len,
            )
            .base,
            TaggedMaybeObject::from_tagged_read_only::<Undefined>(Self::read_only_roots(this).undefined_value()),
            grow_by as usize,
        );
        handle::<Tagged<FixedArray>, FixedArray>(result, Self::isolate(this))
    }

    pub unsafe fn copy_array_and_grow_property_array(
        this: *mut Self,
        src: DirectHandle<PropertyArray>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle<PropertyArray> {
        let old_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut PropertyArray::length(src.arrow().arrow().arrow()));
        let new_len = old_len.wrapping_add(grow_by);
        // TODO(jgruber,v8:14345): Use T::Allocate instead.
        let new_object =
            FactoryBase::<Self>::allocate_raw_fixed_array(this as *mut FactoryBase<Self>, new_len, allocation);
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        HeapObject::set_map_after_allocation::<Isolate>(
            new_object.arrow(),
            Self::isolate(this),
            HeapObject::map(src.arrow().arrow().arrow() as *const HeapObject),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let result = cast::<TaggedHeapObject, Tagged<PropertyArray>, PropertyArray, HeapObject>(new_object);
        initialize_length_property_array(result, new_len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::get_write_barrier_mode(&raw mut mode, result.arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        PropertyArray::copy_elements(
            Self::isolate(this),
            result,
            0,
            src.deref(),
            0,
            old_len as i32,
            WriteBarrierModeScope::deref(&raw mut mode),
        );
        // TODO(jgruber,v8:14345): Enable the static assert once all T's support it:
        // static_assert(T::ELEMENT_SIZE == TAGGED_SIZE);
        memset_tagged_slot_base::<CompressedObjectSlot>(
            PropertyArray::raw_field_of_element_at(result.arrow(), old_len as i32).base,
            TaggedMaybeObject::from_tagged_read_only::<Undefined>(Self::read_only_roots(this).undefined_value()),
            grow_by as usize,
        );
        handle::<Tagged<PropertyArray>, PropertyArray>(result, Self::isolate(this))
    }

    pub unsafe fn copy_array_and_grow_trusted_fixed_array(
        this: *mut Self,
        src: DirectHandle<TrustedFixedArray>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle<TrustedFixedArray> {
        let old_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
            src.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
        ));
        let new_len = old_len.wrapping_add(grow_by);
        // TODO(jgruber,v8:14345): Use T::Allocate instead.
        let new_object =
            FactoryBase::<Self>::allocate_raw_fixed_array(this as *mut FactoryBase<Self>, new_len, allocation);
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        HeapObject::set_map_after_allocation::<Isolate>(
            new_object.arrow(),
            Self::isolate(this),
            HeapObject::map(src.arrow().arrow().arrow() as *const HeapObject),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let result =
            trusted_cast::<TaggedHeapObject, Tagged<TrustedFixedArray>, TrustedFixedArray, HeapObject>(new_object);
        initialize_length::<TrustedFixedArray, TrustedFixedArrayBase>(result, new_len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::get_write_barrier_mode(&raw mut mode, result.arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        TaggedArrayBaseTrustedFixedArray::copy_elements::<CompressedObjectSlot>(
            Self::isolate(this),
            result,
            0,
            src.deref(),
            0,
            old_len,
            WriteBarrierModeScope::deref(&raw mut mode),
        );
        // TODO(jgruber,v8:14345): Enable the static assert once all T's support it:
        // static_assert(T::ELEMENT_SIZE == TAGGED_SIZE);
        memset_tagged_slot_base::<CompressedObjectSlot>(
            TaggedArrayBaseTrustedFixedArray::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
                result.arrow() as *const TaggedArrayBaseTrustedFixedArray,
                old_len,
            )
            .base,
            TaggedMaybeObject::from_tagged_read_only::<Undefined>(Self::read_only_roots(this).undefined_value()),
            grow_by as usize,
        );
        handle::<Tagged<TrustedFixedArray>, TrustedFixedArray>(result, Self::isolate(this))
    }

    pub unsafe fn copy_array_and_grow_weak_fixed_array(
        this: *mut Self,
        src: DirectHandle<WeakFixedArray>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle<WeakFixedArray> {
        let old_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            src.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let new_len = old_len.wrapping_add(grow_by);
        // TODO(jgruber,v8:14345): Use T::Allocate instead.
        let new_object =
            FactoryBase::<Self>::allocate_raw_fixed_array(this as *mut FactoryBase<Self>, new_len, allocation);
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        HeapObject::set_map_after_allocation::<Isolate>(
            new_object.arrow(),
            Self::isolate(this),
            HeapObject::map(src.arrow().arrow().arrow() as *const HeapObject),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let result = cast::<TaggedHeapObject, Tagged<WeakFixedArray>, WeakFixedArray, HeapObject>(new_object);
        initialize_length::<WeakFixedArray, FixedArrayBase>(result, new_len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::get_write_barrier_mode(&raw mut mode, result.arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::copy_elements::<CompressedMaybeObjectSlot>(
            Self::isolate(this),
            result,
            0,
            src.deref(),
            0,
            old_len,
            WriteBarrierModeScope::deref(&raw mut mode),
        );
        // TODO(jgruber,v8:14345): Enable the static assert once all T's support it:
        // static_assert(T::ELEMENT_SIZE == TAGGED_SIZE);
        memset_tagged_slot_base::<CompressedObjectSlot>(
            CompressedObjectSlot::from_slot_base::<CompressedMaybeObjectSlot>(
                <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::raw_field_of_element_at::<
                    CompressedMaybeObjectSlot,
                    MainCage,
                >(result.arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>, old_len)
                .base,
            )
            .base,
            TaggedMaybeObject::from_tagged_read_only::<Undefined>(Self::read_only_roots(this).undefined_value()),
            grow_by as usize,
        );
        handle::<Tagged<WeakFixedArray>, WeakFixedArray>(result, Self::isolate(this))
    }

    pub unsafe fn copy_fixed_array_with_map(
        this: *mut Self,
        array: DirectHandle<FixedArray>,
        map: DirectHandle<Map>,
        allocation: AllocationType,
    ) -> Handle<FixedArray> {
        Self::copy_array_with_map::<FixedArray, Object, CompressedObjectSlot>(this, array, map, allocation)
    }

    pub unsafe fn new_uninitialized_weak_array_list(
        this: *mut Self,
        capacity: u32,
        allocation: AllocationType,
    ) -> Handle<WeakArrayList> {
        if capacity == 0 {
            return FactoryBase::<Self>::empty_weak_array_list::<Isolate>(this as *mut FactoryBase<Self>);
        }
        let heap_object =
            FactoryBase::<Self>::allocate_raw_weak_array_list(this as *mut FactoryBase<Self>, capacity, allocation);
        HeapObject::set_map_after_allocation::<Isolate>(
            heap_object.arrow(),
            Self::isolate(this),
            FactoryBase::<Self>::weak_array_list_map::<Isolate>(this as *mut FactoryBase<Self>).deref(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let result = cast::<TaggedHeapObject, Tagged<WeakArrayList>, WeakArrayList, HeapObject>(heap_object);
        WeakArrayList::set_length(result.arrow(), 0);
        TaggedArrayBaseWeakArrayList::set_capacity(result.arrow() as *mut TaggedArrayBaseWeakArrayList, capacity);
        handle::<Tagged<WeakArrayList>, WeakArrayList>(result, Self::isolate(this))
    }

    pub unsafe fn new_weak_array_list(
        this: *mut Self,
        capacity: u32,
        allocation: AllocationType,
    ) -> DirectHandle<WeakArrayList> {
        let result = DirectHandle::<WeakArrayList>::from_handle(Self::new_uninitialized_weak_array_list(
            this, capacity, allocation,
        ));
        memset_tagged_slot_base::<CompressedMaybeObjectSlot>(
            TaggedArrayBaseWeakArrayList::raw_field_of_first_element::<CompressedMaybeObjectSlot, MainCage>(
                result.arrow().arrow().arrow() as *const TaggedArrayBaseWeakArrayList,
            )
            .base,
            TaggedMaybeObject::from_tagged_read_only::<Undefined>(Self::read_only_roots(this).undefined_value()),
            capacity as usize,
        );
        result
    }

    pub unsafe fn copy_fixed_array_and_grow(
        this: *mut Self,
        array: DirectHandle<FixedArray>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle<FixedArray> {
        Self::copy_array_and_grow_fixed_array(this, array, grow_by, allocation)
    }

    pub unsafe fn copy_trusted_fixed_array_and_grow(
        this: *mut Self,
        array: DirectHandle<TrustedFixedArray>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle<TrustedFixedArray> {
        Self::copy_array_and_grow_trusted_fixed_array(this, array, grow_by, allocation)
    }

    pub unsafe fn copy_weak_fixed_array(
        this: *mut Self,
        src: DirectHandle<WeakFixedArray>,
    ) -> DirectHandle<WeakFixedArray> {
        DirectHandle::from_handle(
            Self::copy_array_with_map::<WeakFixedArray, UnionHeapObject, CompressedMaybeObjectSlot>(
                this,
                src,
                DirectHandle::<Map>::from_handle(FactoryBase::<Self>::weak_fixed_array_map::<Isolate>(
                    this as *mut FactoryBase<Self>,
                )),
                AllocationType::Old,
            ),
        )
    }

    pub unsafe fn copy_weak_fixed_array_and_grow(
        this: *mut Self,
        src: DirectHandle<WeakFixedArray>,
        grow_by: u32,
    ) -> DirectHandle<WeakFixedArray> {
        DirectHandle::from_handle(Self::copy_array_and_grow_weak_fixed_array(this, src, grow_by, AllocationType::Old))
    }

    pub unsafe fn copy_weak_array_list_and_grow(
        this: *mut Self,
        src: DirectHandle<WeakArrayList>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle<WeakArrayList> {
        let old_capacity =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::capacity(src.arrow().arrow().arrow()));
        let new_capacity = old_capacity.wrapping_add(grow_by);
        let result = Self::new_uninitialized_weak_array_list(this, new_capacity, allocation);
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let raw = result.deref();
        let old_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(src.arrow().arrow().arrow()));
        WeakArrayList::set_length(raw.arrow(), old_len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::get_write_barrier_mode(&raw mut mode, raw.arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        WeakArrayList::copy_elements(
            raw.arrow(),
            Self::isolate(this),
            0,
            src.deref(),
            0,
            old_len,
            WriteBarrierModeScope::deref(&raw mut mode),
        );
        memset_tagged_slot_base::<CompressedMaybeObjectSlot>(
            TaggedArrayBaseWeakArrayList::raw_field_of_element_at::<CompressedMaybeObjectSlot, MainCage>(
                raw.arrow() as *const TaggedArrayBaseWeakArrayList,
                old_len,
            )
            .base,
            TaggedMaybeObject::from_tagged_read_only::<Undefined>(Self::read_only_roots(this).undefined_value()),
            new_capacity.wrapping_sub(old_len) as usize,
        );
        result
    }

    pub unsafe fn compact_weak_array_list(
        this: *mut Self,
        src: DirectHandle<WeakArrayList>,
        new_capacity: u32,
        allocation: AllocationType,
    ) -> DirectHandle<WeakArrayList> {
        let result = DirectHandle::<WeakArrayList>::from_handle(Self::new_uninitialized_weak_array_list(
            this,
            new_capacity,
            allocation,
        ));
        // Copy the content.
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let raw_src = src.deref();
        let raw_result = result.deref();
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::get_write_barrier_mode(&raw mut mode, raw_result.arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        let mut copy_to: u32 = 0;
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(raw_src.arrow()));
        for i in 0..length {
            let element = WeakArrayList::get(raw_src.arrow(), i);
            if element.base.is_cleared() {
                continue;
            }
            WeakArrayList::set_maybe_object(
                raw_result.arrow(),
                copy_to,
                element,
                WriteBarrierModeScope::deref(&raw mut mode),
            );
            copy_to = copy_to.wrapping_add(1);
        }
        WeakArrayList::set_length(raw_result.arrow(), copy_to);
        memset_tagged_slot_base::<CompressedMaybeObjectSlot>(
            TaggedArrayBaseWeakArrayList::raw_field_of_element_at::<CompressedMaybeObjectSlot, MainCage>(
                raw_result.arrow() as *const TaggedArrayBaseWeakArrayList,
                copy_to,
            )
            .base,
            TaggedMaybeObject::from_tagged_read_only::<Undefined>(Self::read_only_roots(this).undefined_value()),
            new_capacity.wrapping_sub(copy_to) as usize,
        );
        result
    }

    pub unsafe fn copy_property_array_and_grow(
        this: *mut Self,
        array: DirectHandle<PropertyArray>,
        grow_by: u32,
    ) -> DirectHandle<PropertyArray> {
        DirectHandle::from_handle(Self::copy_array_and_grow_property_array(this, array, grow_by, AllocationType::Young))
    }

    pub unsafe fn copy_fixed_array_up_to(
        this: *mut Self,
        array: DirectHandle<FixedArray>,
        new_len: u32,
        allocation: AllocationType,
    ) -> Handle<FixedArray> {
        if new_len == 0 {
            return FactoryBase::<Self>::empty_fixed_array(this as *mut FactoryBase<Self>);
        }
        let heap_object =
            FactoryBase::<Self>::allocate_raw_fixed_array(this as *mut FactoryBase<Self>, new_len, allocation);
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        HeapObject::set_map_after_allocation::<Isolate>(
            heap_object.arrow(),
            Self::isolate(this),
            FactoryBase::<Self>::fixed_array_map(this as *mut FactoryBase<Self>).deref(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let result = cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(heap_object);
        FixedArrayBase::set_length(result.arrow() as *mut FixedArrayBase, new_len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::get_write_barrier_mode(&raw mut mode, result.arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        FixedArray::copy_elements(
            result.arrow(),
            Self::isolate(this),
            0,
            array.deref(),
            0,
            new_len,
            WriteBarrierModeScope::deref(&raw mut mode),
        );
        handle::<Tagged<FixedArray>, FixedArray>(result, Self::isolate(this))
    }

    pub unsafe fn copy_fixed_array(this: *mut Self, array: Handle<FixedArray>) -> Handle<FixedArray> {
        if *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            array.arrow().arrow() as *const FixedArrayBase
        )) == 0
        {
            return array;
        }
        Self::copy_array_with_map::<FixedArray, Object, CompressedObjectSlot>(
            this,
            DirectHandle::<FixedArray>::from_handle(array),
            direct_handle_tagged::<Tagged<Map>, Map>(
                HeapObject::map(array.arrow().arrow() as *const HeapObject),
                Self::isolate(this),
            ),
            AllocationType::Young,
        )
    }

    pub unsafe fn copy_fixed_double_array(
        this: *mut Self,
        array: Handle<FixedDoubleArray>,
    ) -> Handle<FixedDoubleArray> {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            array.arrow().arrow() as *const FixedArrayBase
        ));
        if len == 0 {
            return array;
        }
        let result = cast::<Handle<FixedArrayBase>, Handle<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
            FactoryBase::<Self>::new_fixed_double_array(this as *mut FactoryBase<Self>, len, AllocationType::Young),
        );
        Heap::copy_block(
            HeapObject::address(result.arrow().arrow() as *const HeapObject)
                .wrapping_add(offset_of!(FixedDoubleArray, base.base.length)),
            HeapObject::address(array.arrow().arrow() as *const HeapObject)
                .wrapping_add(offset_of!(FixedDoubleArray, base.base.length)),
            StrongAlias::<HeapObjectSizeTag, u32>::from_move(
                (<PrimitiveArrayBase<FixedDoubleArray, f64>>::size_for(len as i32) as usize)
                    .wrapping_sub(offset_of!(FixedDoubleArray, base.base.length)) as u32,
            ),
        );
        result
    }

    /// Creates a new HeapNumber in read-only space if possible otherwise old
    /// space.
    pub unsafe fn new_heap_number_for_code_assembler(this: *mut Self, value: f64) -> Handle<HeapNumber> {
        let num = RootsTable::find_heap_number(Isolate::roots_table(Self::isolate(this)), value);
        if !num.base.is_null() {
            return num;
        }
        // Add known HeapNumber constants to the read only roots. This ensures
        // r/o snapshots to be deterministic.
        FactoryBase::<Self>::new_heap_number_old(this as *mut FactoryBase<Self>, value)
    }

    pub unsafe fn new_error_js_function_with_args(
        this: *mut Self,
        constructor: DirectHandle<JSFunction>,
        template_index: MessageTemplate,
        args: ConstVector<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        rt::scoped!(HandleScope, scope = HandleScope::new(Self::isolate(this)));
        HandleScope::close_and_escape::<JSObject>(
            &raw mut scope,
            ErrorUtils::make_generic_error(
                Self::isolate(this),
                constructor,
                template_index,
                args,
                FrameSkipMode::SKIP_NONE,
            ),
        )
    }

    /// Interface for creating error objects.
    pub unsafe fn new_error_js_function_string_2(
        this: *mut Self,
        constructor: DirectHandle<JSFunction>,
        message: DirectHandle<String>,
        mut options: DirectHandle<Object>,
    ) -> Handle<JSObject> {
        // Construct a new error object. If an exception is thrown, use the exception
        // as the result.

        let no_caller = DirectHandle::<Object>::new();
        if options.is_null() {
            options = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Self>::undefined_value(
                this as *mut FactoryBase<Self>,
            ));
        }
        ErrorUtils::construct_with_mode(
            Self::isolate(this),
            constructor,
            DirectHandle::<Object>::from_direct_handle_js_function(constructor),
            DirectHandle::<Object>::from_direct_handle(message),
            options,
            FrameSkipMode::SKIP_NONE,
            no_caller,
            StackTraceCollection::Enabled,
        )
        .to_handle_checked()
    }

    /// https://tc39.es/proposal-shadowrealm/#sec-create-type-error-copy
    pub unsafe fn shadow_realm_new_type_error_copy_object(
        this: *mut Self,
        original: DirectHandle<Object>,
        template_index: MessageTemplate,
        args: ConstVector<DirectHandle<Object>>,
    ) -> DirectHandle<JSObject> {
        ErrorUtils::shadow_realm_construct_type_error_copy(Self::isolate(this), original, template_index, args)
    }

    pub unsafe fn new_invalid_string_length_error(this: *mut Self) -> DirectHandle<Object> {
        if (*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool() {
            fatal_no_security_impact(c"Aborting on invalid string length".as_ptr(), rt::va!());
        }
        // Invalidate the "string length" protector.
        if Protectors::is_string_length_overflow_lookup_chain_intact(Self::isolate(this)) {
            Protectors::invalidate_string_length_overflow_lookup_chain(Self::isolate(this));
        }
        DirectHandle::from_handle_js_object(Self::new_range_error(this, MessageTemplate::InvalidStringLength))
    }

    pub unsafe fn new_suppressed_error_at_disposal(
        this: *mut Self,
        isolate: *mut Isolate,
        error: DirectHandle<Object>,
        suppressed_error: DirectHandle<Object>,
    ) -> DirectHandle<JSObject> {
        let err = DirectHandle::<JSObject>::from_handle(Self::new_suppressed_error(
            this,
            MessageTemplate::SuppressedErrorDuringDisposal,
        ));
        JSObject::set_own_property_ignore_attributes(
            err,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Self>::error_string_2::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Self>,
            )),
            error,
            DONT_ENUM,
        )
        .assert();
        JSObject::set_own_property_ignore_attributes(
            err,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Self>::suppressed_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Self>,
            )),
            suppressed_error,
            DONT_ENUM,
        )
        .assert();
        err
    }

    pub unsafe fn new_error_with_args_object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: ConstVector<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::with_object(
            Context::error_function(raw_native_context.arrow() as *const Context),
            Self::isolate(this),
        );
        Self::new_error_js_function_with_args(
            this,
            DirectHandle::<JSFunction>::from_handle(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn new_eval_error_with_args_object_2(
        this: *mut Self,
        template_index: MessageTemplate,
        args: ConstVector<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::with_object(
            Context::eval_error_function(raw_native_context.arrow() as *const Context),
            Self::isolate(this),
        );
        Self::new_error_js_function_with_args(
            this,
            DirectHandle::<JSFunction>::from_handle(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn new_range_error_with_args_object_2(
        this: *mut Self,
        template_index: MessageTemplate,
        args: ConstVector<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::with_object(
            Context::range_error_function(raw_native_context.arrow() as *const Context),
            Self::isolate(this),
        );
        Self::new_error_js_function_with_args(
            this,
            DirectHandle::<JSFunction>::from_handle(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn new_reference_error_with_args_object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: ConstVector<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::with_object(
            Context::reference_error_function(raw_native_context.arrow() as *const Context),
            Self::isolate(this),
        );
        Self::new_error_js_function_with_args(
            this,
            DirectHandle::<JSFunction>::from_handle(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn new_syntax_error_with_args_object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: ConstVector<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::with_object(
            Context::syntax_error_function(raw_native_context.arrow() as *const Context),
            Self::isolate(this),
        );
        Self::new_error_js_function_with_args(
            this,
            DirectHandle::<JSFunction>::from_handle(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn new_suppressed_error_with_args(
        this: *mut Self,
        template_index: MessageTemplate,
        args: ConstVector<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::with_object(
            Context::suppressed_error_function(raw_native_context.arrow() as *const Context),
            Self::isolate(this),
        );
        Self::new_error_js_function_with_args(
            this,
            DirectHandle::<JSFunction>::from_handle(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn new_type_error_with_args_object_2(
        this: *mut Self,
        template_index: MessageTemplate,
        args: ConstVector<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::with_object(
            Context::type_error_function(raw_native_context.arrow() as *const Context),
            Self::isolate(this),
        );
        Self::new_error_js_function_with_args(
            this,
            DirectHandle::<JSFunction>::from_handle(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn new_wasm_compile_error(
        this: *mut Self,
        template_index: MessageTemplate,
        args: ConstVector<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::with_object(
            Context::wasm_compile_error_function(raw_native_context.arrow() as *const Context),
            Self::isolate(this),
        );
        Self::new_error_js_function_with_args(
            this,
            DirectHandle::<JSFunction>::from_handle(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn new_wasm_link_error(
        this: *mut Self,
        template_index: MessageTemplate,
        args: ConstVector<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::with_object(
            Context::wasm_link_error_function(raw_native_context.arrow() as *const Context),
            Self::isolate(this),
        );
        Self::new_error_js_function_with_args(
            this,
            DirectHandle::<JSFunction>::from_handle(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn new_wasm_suspend_error_with_args(
        this: *mut Self,
        template_index: MessageTemplate,
        args: ConstVector<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::with_object(
            Context::wasm_suspend_error_function(raw_native_context.arrow() as *const Context),
            Self::isolate(this),
        );
        Self::new_error_js_function_with_args(
            this,
            DirectHandle::<JSFunction>::from_handle(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn new_wasm_runtime_error_with_args(
        this: *mut Self,
        template_index: MessageTemplate,
        args: ConstVector<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            v8_fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::with_object(
            Context::wasm_runtime_error_function(raw_native_context.arrow() as *const Context),
            Self::isolate(this),
        );
        Self::new_error_js_function_with_args(
            this,
            DirectHandle::<JSFunction>::from_handle(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn new_function_prototype(
        this: *mut Self,
        function: DirectHandle<JSFunction>,
    ) -> DirectHandle<JSObject> {
        // Make sure to use globals from the function's context, since the function
        // can be from a different context.
        let native_context = DirectHandle::<NativeContext>::with_object(
            JSFunction::native_context(function.arrow().arrow().arrow()),
            Self::isolate(this),
        );
        let new_map: DirectHandle<Map> = if is_async_generator_function(SharedFunctionInfo::kind(
            JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
        )) {
            direct_handle_tagged::<Tagged<Map>, Map>(
                Context::async_generator_object_prototype_map(native_context.arrow().arrow().arrow() as *const Context),
                Self::isolate(this),
            )
        } else if is_resumable_function(SharedFunctionInfo::kind(
            JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
        )) {
            // Generator and async function prototypes can share maps since they
            // don't have "constructor" properties.
            direct_handle_tagged::<Tagged<Map>, Map>(
                Context::generator_object_prototype_map(native_context.arrow().arrow().arrow() as *const Context),
                Self::isolate(this),
            )
        } else {
            // Each function prototype gets a fresh map to avoid unwanted sharing of
            // maps between prototypes of different constructors.
            let object_function = DirectHandle::<JSFunction>::with_object(
                Context::object_function(native_context.arrow().arrow().arrow() as *const Context),
                Self::isolate(this),
            );
            direct_handle_tagged::<Tagged<Map>, Map>(
                JSFunction::initial_map(object_function.arrow().arrow().arrow()),
                Self::isolate(this),
            )
        };
        let prototype = DirectHandle::<JSObject>::from_handle(Self::new_js_object_from_map(
            this,
            new_map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        if !is_resumable_function(SharedFunctionInfo::kind(
            JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
        )) {
            JSObject::add_property(
                Self::isolate(this),
                prototype,
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Self>::constructor_string(
                    this as *mut FactoryBase<Self>,
                )),
                DirectHandle::<Object>::from_direct_handle_js_function(function),
                DONT_ENUM,
            );
        }
        prototype
    }

    /// Create an External object for V8's external API.
    pub unsafe fn new_external(
        this: *mut Self,
        value: *mut rt::c_void,
        tag: ExternalPointerTag,
        allocation_type: AllocationType,
    ) -> Handle<JSObject> {
        let external = cast::<Handle<JSObject>, Handle<JSExternalObject>, JSExternalObject, JSObject>(
            Self::new_js_object_from_map(
                this,
                DirectHandle::<Map>::from_handle(FactoryBase::<Self>::external_map::<Isolate>(
                    this as *mut FactoryBase<Self>,
                )),
                allocation_type,
                MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ),
        );
        JSExternalObject::init_value(
            external.arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(Self::isolate(this)),
            tag,
            value,
        );
        Handle::from_handle::<JSExternalObject>(external)
    }

    /// Create a CppHeapExternal object for V8's external API.
    pub unsafe fn new_cpp_heap_external(
        this: *mut Self,
        allocation_type: AllocationType,
    ) -> Handle<CppHeapExternalObject> {
        let external =
            cast::<TaggedHeapObject, Tagged<CppHeapExternalObject>, CppHeapExternalObject, HeapObject>(Self::make(
                this,
                DirectHandle::<Map>::from_handle(FactoryBase::<Self>::cpp_heap_external_map::<Isolate>(
                    this as *mut FactoryBase<Self>,
                )),
                allocation_type,
            ));
        CppHeapObjectWrapper::initialize_cpp_heap_wrapper(&mut CppHeapObjectWrapper::new(external));
        handle::<Tagged<CppHeapExternalObject>, CppHeapExternalObject>(external, Self::isolate(this))
    }

    pub unsafe fn new_cpp_gc_managed_base(
        this: *mut Self,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManagedBase> {
        let managed = cast::<TaggedHeapObject, Tagged<CppGCManagedBase>, CppGCManagedBase, HeapObject>(Self::make(
            this,
            DirectHandle::<Map>::from_handle(FactoryBase::<Self>::cpp_gc_managed_base_map::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
            allocation_type,
        ));
        HeapObject::setup_lazily_initialized_cpp_heap_pointer_field(
            managed.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
        );
        handle::<Tagged<CppGCManagedBase>, CppGCManagedBase>(managed, Self::isolate(this))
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
        this: *mut Self,
        code: DirectHandle<Code>,
        off_heap_entry: usize,
    ) -> DirectHandle<Code> {
        check_not_null!(
            Isolate::embedded_blob_code(Self::isolate(this)),
            c"(isolate()->embedded_blob_code()) != nullptr"
        );
        let _cmp = cmp_ne_impl_i32_2(0, Isolate::embedded_blob_code_size(Self::isolate(this)));
        rt::check!(_cmp, v8_fatal, c"0 != isolate()->embedded_blob_code_size()");
        check!(Builtins::IsIsolateIndependentBuiltin(code.deref()), c"Builtins::IsIsolateIndependentBuiltin(*code)");
        // .. because we don't explicitly initialize these flags:
        // This check would fail. We explicitly clear any existing position tables
        // below. Note this isn't strictly necessary - we could keep the position
        // tables if we'd properly allocate them into RO space when needed.
        // DCHECK_EQ(code->raw_position_table(), *empty_byte_array());

        // bytecode_offset_table=
        // source_position_table=
        let new_code_options = NewCodeOptions {
            kind: Code::kind(code.arrow().arrow().arrow()),
            builtin: Code::builtin_id(code.arrow().arrow().arrow()),
            is_context_specialized: Code::is_context_specialized(code.arrow().arrow().arrow()),
            is_turbofanned: Code::is_turbofanned(code.arrow().arrow().arrow()),
            parameter_count: Code::parameter_count(code.arrow().arrow().arrow()),
            instruction_size: Code::instruction_size(code.arrow().arrow().arrow()),
            metadata_size: Code::metadata_size(code.arrow().arrow().arrow()),
            inlined_bytecode_size: Code::inlined_bytecode_size(code.arrow().arrow().arrow()),
            osr_offset: Code::osr_offset(code.arrow().arrow().arrow()),
            handler_table_offset: Code::handler_table_offset(code.arrow().arrow().arrow()),
            constant_pool_offset: Code::constant_pool_offset(code.arrow().arrow().arrow()),
            code_comments_offset: Code::code_comments_offset(code.arrow().arrow().arrow()),
            jump_table_info_offset: Code::jump_table_info_offset(code.arrow().arrow().arrow()),
            unwinding_info_offset: Code::unwinding_info_offset(code.arrow().arrow().arrow()),
            bytecode_or_interpreter_data: MaybeHandleBytecodeArray::new(),
            deoptimization_data: MaybeHandle::<DeoptimizationData>::new(),
            bytecode_offset_table: MaybeHandle::<TrustedByteArray>::new(),
            source_position_table: MaybeHandle::<TrustedByteArray>::new(),
            instruction_stream: MaybeHandle::<InstructionStream>::new(),
            instruction_start: off_heap_entry,
        };
        let new_code = FactoryBase::<Self>::new_code(this as *mut FactoryBase<Self>, &raw const new_code_options);
        DirectHandle::from_handle(new_code)
    }

    pub unsafe fn copy_bytecode_array(
        this: *mut Self,
        source: DirectHandle<BytecodeArray>,
    ) -> DirectHandle<BytecodeArray> {
        // We don't validate bytecode when copying it, as we assume that the source
        // bytecode was verified before. This DCHECK makes this assumption explicit
        // (BytecodeArrays are unpublished until they are verified).
        check!(
            ExposedTrustedObject::is_published(
                source.arrow().arrow().arrow() as *const ExposedTrustedObject,
                IsolateForSandbox::new::<Isolate>(Self::isolate(this))
            ),
            c"source->IsPublished(isolate())"
        );
        let wrapper =
            FactoryBase::<Self>::new_bytecode_wrapper::<Isolate>(this as *mut FactoryBase<Self>, AllocationType::Old);
        let size = BytecodeArray::size_for(BytecodeArray::length(source.arrow().arrow().arrow()));
        let copy = trusted_cast::<TaggedHeapObject, Tagged<BytecodeArray>, BytecodeArray, HeapObject>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                size,
                AllocationType::Trusted,
                FactoryBase::<Self>::bytecode_array_map::<Isolate>(this as *mut FactoryBase<Self>).deref(),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        let raw_source = source.deref();
        BytecodeArray::set_length(copy.arrow(), BytecodeArray::length(raw_source.arrow()));
        BytecodeArray::set_frame_size(copy.arrow(), BytecodeArray::frame_size(raw_source.arrow()));
        BytecodeArray::set_parameter_count(copy.arrow(), BytecodeArray::parameter_count(raw_source.arrow()));
        BytecodeArray::set_max_arguments(copy.arrow(), BytecodeArray::max_arguments(raw_source.arrow()));
        BytecodeArray::set_incoming_new_target_or_generator_register(
            copy.arrow(),
            BytecodeArray::incoming_new_target_or_generator_register(raw_source.arrow()),
        );
        BytecodeArray::set_constant_pool(
            copy.arrow(),
            BytecodeArray::constant_pool(raw_source.arrow()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        BytecodeArray::set_handler_table(
            copy.arrow(),
            BytecodeArray::handler_table(raw_source.arrow()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        BytecodeArray::set_wrapper(copy.arrow(), wrapper.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        if BytecodeArray::has_source_position_table_with_acquire_load_tag(raw_source.arrow(), ACQUIRE_LOAD) {
            BytecodeArray::set_source_position_table(
                copy.arrow(),
                BytecodeArray::source_position_table_with_acquire_load_tag(raw_source.arrow(), ACQUIRE_LOAD),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            // Initialize the slot before set_source_positions_coverage_flags reads it.
            BytecodeArray::clear_source_position_table(copy.arrow(), RELEASE_STORE);
            BytecodeArray::set_source_positions_coverage_flags(
                copy.arrow(),
                BytecodeArray::coverage_enabled_for_source_positions(raw_source.arrow()),
                BytecodeArray::block_coverage_enabled_for_source_positions(raw_source.arrow()),
            );
        }
        BytecodeArray::copy_bytecodes_to(raw_source.arrow(), copy);
        ExposedTrustedObject::init_and_publish(copy.arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        BytecodeWrapper::set_bytecode(wrapper.arrow().arrow().arrow(), copy, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        direct_handle_tagged::<Tagged<BytecodeArray>, BytecodeArray>(copy, Self::isolate(this))
    }

    /// Allocates and initializes a new JavaScript object based on a
    /// constructor.
    /// JS objects are allocated in old space when allocated by the bootstrapper
    /// and runtime.
    pub unsafe fn new_js_object(
        this: *mut Self,
        constructor: DirectHandle<JSFunction>,
        allocation: AllocationType,
        new_js_object_type: NewJSObjectType,
    ) -> Handle<JSObject> {
        JSFunction::ensure_has_initial_map(Self::isolate(this), constructor);
        let map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(constructor.arrow().arrow().arrow()),
            Self::isolate(this),
        );
        // new_js_object_from_map does not support creating dictionary mode objects. Need
        // to use new_slow_js_object_from_map instead.
        Self::new_js_object_from_map(
            this,
            map,
            allocation,
            MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
            new_js_object_type,
        )
    }

    /// JSObject without a prototype, in dictionary mode.
    pub unsafe fn new_slow_js_object_with_null_proto(this: *mut Self) -> Handle<JSObject> {
        let result = Self::new_slow_js_object_from_map(
            this,
            DirectHandle::<Map>::from_handle(Isolate::slow_object_with_null_prototype_map(Self::isolate(this))),
        );
        result
    }

    /// JSObject without a prototype.
    pub unsafe fn new_js_object_with_null_proto(this: *mut Self) -> Handle<JSObject> {
        let map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(Isolate::object_function(Self::isolate(this)).arrow().arrow()),
            Self::isolate(this),
        );
        let map_with_null_proto =
            DirectHandle::<Map>::from_handle(Map::transition_root_map_to_prototype_for_new_object(
                Self::isolate(this),
                map,
                DirectHandleNullJSPrototype::from_handle_null(FactoryBase::<Self>::null_value(
                    this as *mut FactoryBase<Self>,
                )),
            ));
        Self::new_js_object_from_map(
            this,
            map_with_null_proto,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )
    }

    /// Global objects are allocated in old space and initialized based on a
    /// constructor.
    pub unsafe fn new_js_global_object(
        this: *mut Self,
        constructor: DirectHandle<JSFunction>,
    ) -> Handle<JSGlobalObject> {
        let map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(constructor.arrow().arrow().arrow()),
            Self::isolate(this),
        );
        // Make sure no field properties are described in the initial map.
        // This guarantees us that normalizing the properties does not
        // require us to change property values to PropertyCells.
        // Make sure we don't have a ton of pre-allocated slots in the
        // global objects. They will be unused once we normalize the object.
        // Initial size of the backing store to avoid resize of the storage during
        // bootstrapping. The size differs between the JS global object ad the
        // builtins object.
        let initial_size: i32 = 64;
        // Allocate a dictionary object for backing storage.
        let at_least_space_for =
            Map::number_of_own_descriptors(map.arrow().arrow().arrow()).wrapping_mul(2).wrapping_add(initial_size);
        let dictionary = BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::make::<
            Isolate,
            { BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::OBJECT_HASH_INDEX },
        >(
            Self::isolate(this),
            at_least_space_for,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        );
        // The global object might be created from an object template with accessors.
        // Fill these accessors into the dictionary.
        let descs = DirectHandle::<DescriptorArray>::with_object(
            Map::instance_descriptors(map.arrow().arrow().arrow()),
            Self::isolate(this),
        );
        let mut range = Map::iterate_own_descriptors(map.arrow().arrow().arrow());
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            {
                let i = InternalIndex::deref(&raw mut begin);
                let details = DescriptorArray::get_details(descs.arrow().arrow().arrow(), i);
                // Only accessors are expected.
                let d = PropertyDetails::with_kind(
                    PropertyKind::Accessor,
                    details.attributes(),
                    PropertyCellType::Mutable,
                    0,
                );
                let name = DirectHandle::<Name>::with_object(
                    DescriptorArray::get_key(descs.arrow().arrow().arrow(), i),
                    Self::isolate(this),
                );
                let value = DirectHandle::<Object>::with_object_object(
                    DescriptorArray::get_strong_value(descs.arrow().arrow().arrow(), i),
                    Self::isolate(this),
                );
                let cell = DirectHandle::<PropertyCell>::from_handle(Self::new_property_cell(
                    this,
                    name,
                    d,
                    value,
                    AllocationType::Old,
                ));
                // |dictionary| already contains enough space for all properties.
                use_2!(Use::new::<MaybeHandle<GlobalDictionary>>(&mut BaseNameDictionary::<
                    GlobalDictionary,
                    GlobalDictionaryShape,
                >::add_handle::<
                    GlobalDictionaryShape,
                    GlobalDictionaryShape,
                    (),
                    0,
                    0,
                    0,
                >(
                    Self::isolate(this),
                    dictionary,
                    name,
                    DirectHandle::<Object>::from_direct_handle_property_cell(cell),
                    d,
                    std::ptr::null_mut::<InternalIndex>()
                )));
            }
            InternalIndex::inc(&raw mut begin);
        }
        // Allocate the global object and initialize it with the backing store.
        let global = Handle::<JSGlobalObject>::with_object(
            cast::<TaggedHeapObject, Tagged<JSGlobalObject>, JSGlobalObject, HeapObject>(Self::make(
                this,
                map,
                AllocationType::Old,
            )),
            Self::isolate(this),
        );
        Self::initialize_js_object_from_map(
            this,
            map.deref(),
            <Tagged<JSObject>>::from_tagged::<JSGlobalObject>(global.deref()),
            OptionalSmi::from_v_6::<Tagged<GlobalDictionary>, GlobalDictionary>(dictionary.deref()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        // Create a new map for the global object.
        let new_map = DirectHandle::<Map>::from_handle(Map::copy_drop_descriptors(Self::isolate(this), map));
        let raw_map = new_map.deref();
        Map::set_may_have_interesting_properties(raw_map.arrow(), true);
        Map::set_is_dictionary_map(raw_map.arrow(), true);
        if (*V8_FLAGS.p()).log.to_bool() {
            V8FileLogger::map_details(Isolate::v8_file_logger(Self::isolate(this)), raw_map);
        }
        // Set up the global object as a normalized object.
        JSGlobalObject::set_global_dictionary(
            global.arrow().arrow(),
            dictionary.deref(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        HeapObject::set_map_isolate::<Isolate>(
            global.arrow().arrow() as *mut HeapObject,
            Self::isolate(this),
            raw_map,
            RELEASE_STORE,
        );
        // Make sure result is a global object with properties in dictionary.
        global
    }

    /// Initializes a JSObject based on its map.
    pub unsafe fn initialize_js_object_from_map(
        this: *mut Self,
        map: Tagged<Map>,
        obj: Tagged<JSObject>,
        mut maybe_properties: OptionalSmi,
        new_js_object_type: NewJSObjectType,
    ) {
        if !maybe_properties.base.base.base.base.base.has_value() {
            JSReceiver::set_raw_properties_or_hash(
                obj.arrow() as *mut JSReceiver,
                TaggedUnion::<UnionSwissNameDictionary, TaggedObject>::from_tagged::<FixedArray>(
                    FactoryBase::<Self>::empty_fixed_array(this as *mut FactoryBase<Self>).deref(),
                ),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        } else {
            JSReceiver::set_raw_properties_or_hash_relaxed_store_tag(
                obj.arrow() as *mut JSReceiver,
                unchecked_cast_union_2::<UnionSwissNameDictionary, TaggedUnion<UnionSwissNameDictionary, TaggedObject>>(
                    *OptionalSmi::value_mut(&raw mut maybe_properties),
                ),
                RELAXED_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        JSObject::initialize_elements(obj.arrow());
        // TODO(1240798): Initialize the object's body using valid initial values
        // according to the object's initial map.  For example, if the map's
        // instance type is JS_ARRAY_TYPE, the length field should be initialized
        // to a number (e.g. Smi::zero()) and the elements initialized to a
        // fixed array (e.g. Heap::empty_fixed_array()).  Currently, the object
        // verification code has to cope with (temporarily) invalid objects.  See
        // for example, JSArray::JSArrayVerify).
        Self::initialize_js_object_body(
            this,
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
            CppHeapObjectWrapper::initialize_cpp_heap_wrapper(&mut CppHeapObjectWrapper::from_js_object(obj));
        }
    }

    /// Initializes JSObject body starting at given offset.
    pub unsafe fn initialize_js_object_body(
        this: *mut Self,
        obj: Tagged<JSObject>,
        map: Tagged<Map>,
        start_offset: i32,
        new_js_object_type: NewJSObjectType,
    ) {
        if start_offset == Map::instance_size(map.arrow()) {
            return;
        }
        // We cannot always fill with one_pointer_filler_map because objects
        // created from API functions expect their embedder fields to be initialized
        // with undefined_value.
        // Pre-allocated fields need to be initialized with undefined_value as well
        // so that object accesses before the constructor completes (e.g. in the
        // debugger) will not cause a crash.

        // In case of Array subclassing the |map| could already be transitioned
        // to different elements kind from the initial map on which we track slack.
        let in_progress = Map::is_inobject_slack_tracking_in_progress(map.arrow());
        JSObject::initialize_body(obj.arrow(), map, start_offset, in_progress, new_js_object_type);
        if in_progress {
            Map::inobject_slack_tracking_step(Map::find_root_map(map.arrow()).arrow(), Self::isolate(this));
        }
    }

    /// Allocates and initializes a new JavaScript object based on a map.
    /// Passing an allocation site means that the object will be tracked in the
    /// allocation site cache.
    /// JS objects are allocated in old space when allocated by the bootstrapper
    /// and runtime.
    pub unsafe fn new_js_object_from_map(
        this: *mut Self,
        map: DirectHandle<Map>,
        allocation: AllocationType,
        maybe_allocation_site: MaybeDirectHandle<AllocationSite>,
        new_js_object_type: NewJSObjectType,
    ) -> Handle<JSObject> {
        // JSFunctions should be allocated using AllocateFunction to be
        // properly initialized.
        // Both types of global objects should be allocated using
        // AllocateGlobalObject to be properly initialized.
        let js_obj =
            cast::<TaggedHeapObject, Tagged<JSObject>, JSObject, HeapObject>(Self::make(this, map, allocation));
        let mut allocation_site = DirectHandle::<AllocationSite>::new();
        if matches!(allocation, AllocationType::Young) && maybe_allocation_site.to(&raw mut allocation_site) {
            AllocationSiteCache::update(
                Isolate::allocation_site_cache(Self::isolate(this)),
                cast::<Tagged<JSObject>, Tagged<JSArray>, JSArray, JSObject>(js_obj),
                allocation_site.deref(),
            );
        }
        Self::initialize_js_object_from_map(this, map.deref(), js_obj, OptionalSmi::new(), new_js_object_type);
        handle::<Tagged<JSObject>, JSObject>(js_obj, Self::isolate(this))
    }

    /// Like new_js_object_from_map, but includes allocating a properties dictionary.);
    pub unsafe fn new_slow_js_object_from_map_with_capacity(
        this: *mut Self,
        map: DirectHandle<Map>,
        capacity: i32,
        allocation: AllocationType,
        allocation_site: MaybeDirectHandle<AllocationSite>,
        new_js_object_type: NewJSObjectType,
    ) -> Handle<JSObject> {
        let object_properties =
            DirectHandle::<HeapObject>::from_handle_name_dictionary(NameDictionary::make::<Isolate>(
                Self::isolate(this),
                capacity,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            ));
        let js_object = Self::new_js_object_from_map(this, map, allocation, allocation_site, new_js_object_type);
        JSReceiver::set_raw_properties_or_hash_relaxed_store_tag(
            js_object.arrow().arrow() as *mut JSReceiver,
            unchecked_cast_heap_object::<TaggedUnion<UnionSwissNameDictionary, TaggedObject>>(
                object_properties.deref_heap_object(),
            ),
            RELAXED_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        js_object
    }

    pub unsafe fn new_slow_js_object_from_map(this: *mut Self, map: DirectHandle<Map>) -> Handle<JSObject> {
        Self::new_slow_js_object_from_map_with_capacity(
            this,
            map,
            NameDictionary::INITIAL_CAPACITY,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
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
        this: *mut Self,
        prototype: DirectHandleNullJSPrototype,
        properties: DirectHandle<HeapObject>,
        elements: DirectHandle<FixedArrayBase>,
    ) -> DirectHandle<JSObject> {
        let mut object_map =
            DirectHandle::<Map>::from_handle(Isolate::slow_object_with_object_prototype_map(Self::isolate(this)));
        if Map::prototype(object_map.arrow().arrow().arrow()).base.base.ne(prototype.deref_2().base.base) {
            object_map = DirectHandle::<Map>::from_handle(Map::transition_root_map_to_prototype_for_new_object(
                Self::isolate(this),
                object_map,
                prototype,
            ));
        }
        let object = DirectHandle::<JSObject>::from_handle(Self::new_js_object_from_map(
            this,
            object_map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSReceiver::set_raw_properties_or_hash(
            object.arrow().arrow().arrow() as *mut JSReceiver,
            unchecked_cast_heap_object::<TaggedUnion<UnionSwissNameDictionary, TaggedObject>>(
                properties.deref_heap_object(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if elements.deref().base.base.ne(Self::read_only_roots(this).empty_fixed_array().base.base.base) {
            object_map =
                JSObject::get_elements_transition_map(Self::isolate(this), object, ElementsKind::DICTIONARY_ELEMENTS);
            JSObject::migrate_to_map(Self::isolate(this), object, object_map, 0);
            JSObject::set_elements(
                object.arrow().arrow().arrow(),
                elements.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        object
    }

    /// Create a JSArray with a specified length and elements initialized
    /// according to the specified mode.
    pub unsafe fn new_js_array_elements_kind(
        this: *mut Self,
        elements_kind: ElementsKind,
        length: u32,
        capacity: u32,
        mode: ArrayStorageAllocationMode,
        allocation: AllocationType,
    ) -> Handle<JSArray> {
        if capacity == 0 {
            return Self::new_js_array_with_elements_u32(
                this,
                DirectHandle::<FixedArrayBase>::from_handle_fixed_array(FactoryBase::<Self>::empty_fixed_array(
                    this as *mut FactoryBase<Self>,
                )),
                elements_kind,
                length,
                allocation,
            );
        }
        rt::scoped!(HandleScope, inner_scope = HandleScope::new(Self::isolate(this)));
        let elms = Self::new_js_array_storage(this, elements_kind, capacity, mode);
        HandleScope::close_and_escape::<JSArray>(
            &raw mut inner_scope,
            Self::new_js_array_with_unverified_elements(this, elms, elements_kind, length, allocation),
        )
    }

    /// Create a JSArray with the given elements.
    pub unsafe fn new_js_array_with_elements_u32(
        this: *mut Self,
        elements: DirectHandle<FixedArrayBase>,
        elements_kind: ElementsKind,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<JSArray> {
        let array = Self::new_js_array_with_unverified_elements(this, elements, elements_kind, length, allocation);
        array
    }

    /// Creates a new JSArray with the given backing storage. Performs no
    /// verification of the backing storage because it may not yet be filled.
    pub unsafe fn new_js_array_with_unverified_elements(
        this: *mut Self,
        elements: DirectHandle<FixedArrayBase>,
        elements_kind: ElementsKind,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<JSArray> {
        let native_context = Isolate::raw_native_context(Self::isolate(this));
        let mut map = Context::get_initial_js_array_map(native_context.arrow() as *const Context, elements_kind);
        if map.base.is_null() {
            let array_function = Context::array_function(native_context.arrow() as *const Context);
            map = JSFunction::initial_map(array_function.arrow());
        }
        Self::new_js_array_with_unverified_elements_map(
            this,
            direct_handle_tagged::<Tagged<Map>, Map>(map, Self::isolate(this)),
            elements,
            length,
            allocation,
        )
    }

    pub unsafe fn new_js_array_with_unverified_elements_map(
        this: *mut Self,
        map: DirectHandle<Map>,
        elements: DirectHandle<FixedArrayBase>,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<JSArray> {
        let array = cast::<Handle<JSObject>, Handle<JSArray>, JSArray, JSObject>(Self::new_js_object_from_map(
            this,
            map,
            allocation,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let raw = array.deref();
        JSObject::set_elements(raw.arrow() as *mut JSObject, elements.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        JSArray::set_length(raw.arrow(), Smi::from_uint(length));
        array
    }

    pub unsafe fn new_js_array_for_template_literal_array(
        this: *mut Self,
        cooked_strings: DirectHandle<FixedArray>,
        raw_strings: DirectHandle<FixedArray>,
        function_literal_id: i32,
        slot_id: i32,
    ) -> DirectHandle<JSArray> {
        let raw_strings_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            raw_strings.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let raw_object = DirectHandle::<JSArray>::from_handle(Self::new_js_array_with_elements_u32(
            this,
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(raw_strings),
            ElementsKind::PACKED_ELEMENTS,
            raw_strings_len,
            AllocationType::Old,
        ));
        Maybe::<bool>::to_checked(&JSReceiver::set_integrity_level(
            Self::isolate(this),
            DirectHandle::<JSReceiver>::from_direct_handle_js_array(raw_object),
            FROZEN,
            ShouldThrow::ThrowOnError,
        ));
        let native_context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(Self::isolate(this)));
        let cooked_strings_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            cooked_strings.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let template_object = cast::<Handle<JSArray>, Handle<TemplateLiteralObject>, TemplateLiteralObject, JSArray>(
            Self::new_js_array_with_unverified_elements_map(
                this,
                direct_handle_tagged::<Tagged<Map>, Map>(
                    Context::js_array_template_literal_object_map(
                        native_context.arrow().arrow().arrow() as *const Context
                    ),
                    Self::isolate(this),
                ),
                DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(cooked_strings),
                cooked_strings_len,
                AllocationType::Old,
            ),
        );
        let raw_template_object = template_object.deref();
        TemplateLiteralObject::set_raw(
            raw_template_object.arrow(),
            raw_object.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        TemplateLiteralObject::set_function_literal_id(raw_template_object.arrow(), function_literal_id);
        TemplateLiteralObject::set_slot_id(raw_template_object.arrow(), slot_id);
        DirectHandle::<JSArray>::from_handle_template_literal_object(template_object)
    }

    pub unsafe fn new_js_array_storage_js_array(
        this: *mut Self,
        array: DirectHandle<JSArray>,
        length: u32,
        capacity: u32,
        mode: ArrayStorageAllocationMode,
    ) {
        if capacity == 0 {
            let raw = array.deref();
            JSArray::set_length(raw.arrow(), Smi::zero());
            JSObject::set_elements(
                raw.arrow() as *mut JSObject,
                <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(
                    FactoryBase::<Self>::empty_fixed_array(this as *mut FactoryBase<Self>).deref(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return;
        }
        let _inner_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let elms = Self::new_js_array_storage(
            this,
            JSObject::get_elements_kind(array.arrow().arrow().arrow() as *const JSObject),
            capacity,
            mode,
        );
        let raw = array.deref();
        JSObject::set_elements(raw.arrow() as *mut JSObject, elms.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        JSArray::set_length(raw.arrow(), Smi::from_uint(length));
    }

    /// Creates the backing storage for a JSArray. This handle must be discarded
    /// before returning the JSArray reference to code outside Factory, which might
    /// decide to left-trim the backing store. To avoid unnecessary HandleScopes,
    /// this method requires capacity greater than zero.
    pub unsafe fn new_js_array_storage(
        this: *mut Self,
        elements_kind: ElementsKind,
        capacity: u32,
        mode: ArrayStorageAllocationMode,
    ) -> DirectHandle<FixedArrayBase> {
        let elms: DirectHandle<FixedArrayBase> = if is_double_elements_kind(elements_kind) {
            if matches!(mode, ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS) {
                DirectHandle::<FixedArrayBase>::from_handle(FactoryBase::<Self>::new_fixed_double_array(
                    this as *mut FactoryBase<Self>,
                    capacity,
                    AllocationType::Young,
                ))
            } else {
                Self::new_fixed_double_array_with_holes(this, capacity)
            }
        } else if matches!(mode, ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS) {
            DirectHandle::<FixedArrayBase>::from_handle_fixed_array(FactoryBase::<Self>::new_fixed_array(
                this as *mut FactoryBase<Self>,
                capacity,
                AllocationType::Young,
                AllocationHint::new(),
            ))
        } else {
            DirectHandle::<FixedArrayBase>::from_handle_fixed_array(FactoryBase::<Self>::new_fixed_array_with_holes::<
                Isolate,
            >(
                this as *mut FactoryBase<Self>,
                capacity,
                AllocationType::Young,
            ))
        };
        elms
    }

    pub unsafe fn new_js_weak_map(this: *mut Self) -> Handle<JSWeakMap> {
        let native_context = Isolate::raw_native_context(Self::isolate(this));
        let map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(Context::js_weak_map_fun(native_context.arrow() as *const Context).arrow()),
            Self::isolate(this),
        );
        let weakmap = Handle::<JSWeakMap>::with_object(
            cast::<Tagged<JSObject>, Tagged<JSWeakMap>, JSWeakMap, JSObject>(
                Self::new_js_object_from_map(
                    this,
                    map,
                    AllocationType::Young,
                    MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                    NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                )
                .deref(),
            ),
            Self::isolate(this),
        );
        {
            // Do not leak handles for the hash table, it would make entries strong.
            let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
            JSWeakCollection::initialize(
                DirectHandle::<JSWeakCollection>::from_handle_js_weak_map(weakmap),
                Self::isolate(this),
            );
        }
        weakmap
    }

    pub unsafe fn new_js_module_namespace(this: *mut Self) -> DirectHandle<JSModuleNamespace> {
        let map = DirectHandle::<Map>::from_handle(Isolate::js_module_namespace_map(Self::isolate(this)));
        let module_namespace = DirectHandle::<JSModuleNamespace>::from_handle(cast::<
            Handle<JSObject>,
            Handle<JSModuleNamespace>,
            JSModuleNamespace,
            JSObject,
        >(Self::new_js_object_from_map(
            this,
            map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        )));
        let index = FieldIndex::for_descriptor(
            map.deref(),
            InternalIndex::new(JSModuleNamespace::TO_STRING_TAG_INDEX as usize),
        );
        JSObject::fast_property_at_put(
            module_namespace.arrow().arrow().arrow() as *mut JSObject,
            index,
            TaggedObject::from_tagged_impl(Self::read_only_roots(this).module_string().base.base.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        module_namespace
    }

    pub unsafe fn new_js_deferred_module_namespace(this: *mut Self) -> DirectHandle<JSDeferredModuleNamespace> {
        let map = DirectHandle::<Map>::from_handle(Isolate::js_deferred_module_namespace_map(Self::isolate(this)));
        let deferred_namespace =
            DirectHandle::<JSDeferredModuleNamespace>::from_handle(cast::<
                Handle<JSObject>,
                Handle<JSDeferredModuleNamespace>,
                JSDeferredModuleNamespace,
                JSObject,
            >(Self::new_js_object_from_map(
                this,
                map,
                AllocationType::Young,
                MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
                NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
            )));
        let index = FieldIndex::for_descriptor(
            map.deref(),
            InternalIndex::new(JSModuleNamespace::TO_STRING_TAG_INDEX as usize),
        );
        JSObject::fast_property_at_put(
            deferred_namespace.arrow().arrow().arrow() as *mut JSObject,
            index,
            TaggedObject::from_tagged_impl(Self::read_only_roots(this).deferred_module_string().base.base.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        deferred_namespace
    }

    pub unsafe fn new_js_wrapped_function(
        this: *mut Self,
        creation_context: DirectHandle<NativeContext>,
        target: DirectHandle<Object>,
    ) -> DirectHandle<JSWrappedFunction> {
        let map = DirectHandle::<Map>::with_object(
            cast::<TaggedObject, Tagged<Map>, Map, Object>(Context::get_no_cell(
                creation_context.arrow().arrow().arrow() as *mut Context,
                ContextField::WRAPPED_FUNCTION_MAP_INDEX as i32,
            )),
            Self::isolate(this),
        );
        // 2. Let wrapped be ! MakeBasicObject(internalSlotsList).
        // 3. Set wrapped.[[Prototype]] to
        // callerRealm.[[Intrinsics]].[[%Function->prototype%]].
        // 4. Set wrapped.[[Call]] as described in 2.1.
        let wrapped = DirectHandle::<JSWrappedFunction>::from_handle(cast::<
            Handle<JSObject>,
            Handle<JSWrappedFunction>,
            JSWrappedFunction,
            JSObject,
        >(Self::new_js_object_from_map(
            Isolate::factory(Self::isolate(this)),
            map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )));
        // 5. Set wrapped.[[WrappedTargetFunction]] to Target.
        JSWrappedFunction::set_wrapped_target_function(
            wrapped.arrow().arrow().arrow(),
            cast::<TaggedObject, TaggedUnion<UnionJSFunctionJSBoundFunction>, UnionJSFunctionJSBoundFunction, Object>(
                target.deref_object(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 6. Set wrapped.[[Realm]] to callerRealm.
        JSWrappedFunction::set_context(
            wrapped.arrow().arrow().arrow(),
            creation_context.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // TODO(v8:11989): https://github.com/tc39/proposal-shadowrealm/pull/348

        wrapped
    }

    pub unsafe fn new_js_generator_object(
        this: *mut Self,
        function: DirectHandle<JSFunction>,
    ) -> DirectHandle<JSGeneratorObject> {
        JSFunction::ensure_has_initial_map(Self::isolate(this), function);
        let map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(function.arrow().arrow().arrow()),
            Self::isolate(this),
        );
        DirectHandle::from_handle(cast::<Handle<JSObject>, Handle<JSGeneratorObject>, JSGeneratorObject, JSObject>(
            Self::new_js_object_from_map(
                this,
                map,
                AllocationType::Young,
                MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ),
        ))
    }

    pub unsafe fn new_js_disposable_stack_base(this: *mut Self) -> DirectHandle<JSDisposableStackBase> {
        let native_context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(Self::isolate(this)));
        let map = DirectHandle::<Map>::with_object(
            Context::js_disposable_stack_map(native_context.arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let disposable_stack =
            DirectHandle::<JSDisposableStackBase>::from_handle(cast::<
                Handle<JSObject>,
                Handle<JSDisposableStackBase>,
                JSDisposableStackBase,
                JSObject,
            >(Self::new_js_object_from_map(
                this,
                map,
                AllocationType::Young,
                MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            )));
        JSDisposableStackBase::set_status(
            disposable_stack.arrow().arrow().arrow(),
            JSDisposableStackBaseStatus::new(0),
        );
        disposable_stack
    }

    pub unsafe fn new_js_sync_disposable_stack(
        this: *mut Self,
        map: DirectHandle<Map>,
    ) -> DirectHandle<JSSyncDisposableStack> {
        let disposable_stack =
            DirectHandle::<JSSyncDisposableStack>::from_handle(cast::<
                Handle<JSObject>,
                Handle<JSSyncDisposableStack>,
                JSSyncDisposableStack,
                JSObject,
            >(Self::new_js_object_from_map(
                this,
                map,
                AllocationType::Young,
                MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            )));
        JSDisposableStackBase::set_status(
            disposable_stack.arrow().arrow().arrow() as *mut JSDisposableStackBase,
            JSDisposableStackBaseStatus::new(0),
        );
        disposable_stack
    }

    pub unsafe fn new_js_async_disposable_stack(
        this: *mut Self,
        map: DirectHandle<Map>,
    ) -> DirectHandle<JSAsyncDisposableStack> {
        let disposable_stack =
            DirectHandle::<JSAsyncDisposableStack>::from_handle(cast::<
                Handle<JSObject>,
                Handle<JSAsyncDisposableStack>,
                JSAsyncDisposableStack,
                JSObject,
            >(Self::new_js_object_from_map(
                this,
                map,
                AllocationType::Young,
                MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            )));
        JSDisposableStackBase::set_status(
            disposable_stack.arrow().arrow().arrow() as *mut JSDisposableStackBase,
            JSDisposableStackBaseStatus::new(0),
        );
        disposable_stack
    }

    pub unsafe fn new_source_text_module(
        this: *mut Self,
        sfi: DirectHandle<SharedFunctionInfo>,
    ) -> DirectHandle<SourceTextModule> {
        let module_info = DirectHandle::<SourceTextModuleInfo>::with_object(
            ScopeInfo::module_descriptor_info(SharedFunctionInfo::scope_info(sfi.arrow().arrow().arrow()).arrow()),
            Self::isolate(this),
        );
        let exports =
            DirectHandle::<ObjectHashTable>::from_handle(HashTable::<ObjectHashTable, ObjectHashTableShape>::make(
                Self::isolate(this),
                SourceTextModuleInfo::regular_export_count(module_info.arrow().arrow().arrow()),
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            ));
        let regular_exports = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Self>::new_fixed_array(
            this as *mut FactoryBase<Self>,
            SourceTextModuleInfo::regular_export_count(module_info.arrow().arrow().arrow()),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let regular_imports_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            SourceTextModuleInfo::regular_imports(module_info.arrow().arrow().arrow()).arrow() as *const FixedArrayBase,
        ));
        let regular_imports = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Self>::new_fixed_array(
            this as *mut FactoryBase<Self>,
            regular_imports_len,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let requested_modules_length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            SourceTextModuleInfo::module_requests(module_info.arrow().arrow().arrow()).arrow() as *const FixedArrayBase,
        ));
        let requested_modules = DirectHandle::<FixedArray>::from_handle(if requested_modules_length > 0 {
            FactoryBase::<Self>::new_fixed_array(
                this as *mut FactoryBase<Self>,
                requested_modules_length,
                AllocationType::Young,
                AllocationHint::new(),
            )
        } else {
            FactoryBase::<Self>::empty_fixed_array(this as *mut FactoryBase<Self>)
        });
        let roots = ReadOnlyRoots::from_isolate(Self::isolate(this));
        let module = cast::<TaggedHeapObject, Tagged<SourceTextModule>, SourceTextModule, HeapObject>(Self::make(
            this,
            DirectHandle::<Map>::from_handle(FactoryBase::<Self>::source_text_module_map::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
            AllocationType::Old,
        ));
        SourceTextModule::set_code(
            module.arrow(),
            <TaggedUnion<UnionJSFunctionSharedFunctionInfo>>::from_tagged::<SharedFunctionInfo>(sfi.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Module::set_status(module.arrow() as *mut Module, ModuleStatus::Unlinked as i32);
        Module::set_module_namespace(
            module.arrow() as *mut Module,
            TaggedCellUnion::from_tagged_read_only::<Undefined>(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Module::set_deferred_module_namespace(
            module.arrow() as *mut Module,
            TaggedCellUnion::from_tagged_read_only::<Undefined>(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Module::set_exports(module.arrow() as *mut Module, exports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        SourceTextModule::set_regular_exports(
            module.arrow(),
            regular_exports.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        SourceTextModule::set_regular_imports(
            module.arrow(),
            regular_imports.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Module::set_hash(
            module.arrow() as *mut Module,
            Isolate::generate_identity_hash(Self::isolate(this), Smi::MAX_VALUE as u32),
        );
        SourceTextModule::set_requested_modules(
            module.arrow(),
            requested_modules.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Module::set_exception(
            module.arrow() as *mut Module,
            TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Module::set_top_level_capability(
            module.arrow() as *mut Module,
            TaggedJSPromise::from_tagged_read_only::<Undefined>(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        SourceTextModule::set_import_meta(
            module.arrow(),
            TaggedTheHoleUnionJSObject::from_tagged_read_only::<TheHole>(roots.the_hole_value()),
            RELEASE_STORE,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        SourceTextModule::set_dfs_index(module.arrow(), -1);
        SourceTextModule::set_dfs_ancestor_index(module.arrow(), -1);
        SourceTextModule::set_flags(module.arrow(), SourceTextModuleFlags::new(0));
        SourceTextModule::set_has_toplevel_await(
            module.arrow(),
            is_module_with_top_level_await(SharedFunctionInfo::kind(sfi.arrow().arrow().arrow())),
        );
        SourceTextModule::set_async_evaluation_ordinal(module.arrow(), SourceTextModule::NOT_ASYNC_EVALUATED);
        SourceTextModule::set_cycle_root(
            module.arrow(),
            TaggedSourceTextModuleUnion::from_tagged_read_only::<TheHole>(roots.the_hole_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        SourceTextModule::set_async_parent_modules(
            module.arrow(),
            <Tagged<ArrayList>>::from_tagged_read_only(roots.empty_array_list()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        SourceTextModule::set_pending_async_dependencies(module.arrow(), 0);
        direct_handle_tagged::<Tagged<SourceTextModule>, SourceTextModule>(module, Self::isolate(this))
    }

    pub unsafe fn new_synthetic_module(
        this: *mut Self,
        module_name: DirectHandle<String>,
        export_names: DirectHandle<FixedArray>,
        evaluation_steps: Option<unsafe fn(usize, usize) -> MaybeLocal<v8_promise::Promise>>,
        host_defined_options: DirectHandle<Object>,
    ) -> Handle<SyntheticModule> {
        let roots = ReadOnlyRoots::from_isolate(Self::isolate(this));
        let exports_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            export_names.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let exports =
            DirectHandle::<ObjectHashTable>::from_handle(HashTable::<ObjectHashTable, ObjectHashTableShape>::make(
                Self::isolate(this),
                exports_len,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            ));
        let evaluation_steps_foreign = DirectHandle::<Foreign>::from_handle(Self::new_foreign::<82>(
            this,
            rt::fn_address(evaluation_steps),
            AllocationType::Young,
        ));
        let module = cast::<TaggedHeapObject, Tagged<SyntheticModule>, SyntheticModule, HeapObject>(Self::make(
            this,
            DirectHandle::<Map>::from_handle(FactoryBase::<Self>::synthetic_module_map::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
            AllocationType::Old,
        ));
        Module::set_hash(
            module.arrow() as *mut Module,
            Isolate::generate_identity_hash(Self::isolate(this), Smi::MAX_VALUE as u32),
        );
        Module::set_module_namespace(
            module.arrow() as *mut Module,
            TaggedCellUnion::from_tagged_read_only::<Undefined>(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Module::set_deferred_module_namespace(
            module.arrow() as *mut Module,
            TaggedCellUnion::from_tagged_read_only::<Undefined>(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Module::set_status(module.arrow() as *mut Module, ModuleStatus::Unlinked as i32);
        Module::set_exception(
            module.arrow() as *mut Module,
            TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Module::set_top_level_capability(
            module.arrow() as *mut Module,
            TaggedJSPromise::from_tagged_read_only::<Undefined>(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        SyntheticModule::set_name(module.arrow(), module_name.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        SyntheticModule::set_export_names(module.arrow(), export_names.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Module::set_exports(module.arrow() as *mut Module, exports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        SyntheticModule::set_evaluation_steps(
            module.arrow(),
            evaluation_steps_foreign.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        SyntheticModule::set_host_defined_options(
            module.arrow(),
            host_defined_options.deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        handle::<Tagged<SyntheticModule>, SyntheticModule>(module, Self::isolate(this))
    }

    pub unsafe fn new_js_array_buffer(
        this: *mut Self,
        mut backing_store: shared_ptr<BackingStore>,
        allocation: AllocationType,
    ) -> Handle<JSArrayBuffer> {
        let _backing_store = rt::guard(&raw mut backing_store);
        let map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(
                Context::array_buffer_fun(
                    Isolate::native_context(Self::isolate(this)).arrow().arrow() as *const Context
                )
                .arrow(),
            ),
            Self::isolate(this),
        );
        let mut resizable_by_js = StrongAlias::<ResizableFlagTag, bool>::from_move(false);
        if *StrongAlias::<ResizableFlagTag, bool>::to_bool(&BackingStore::is_resizable_by_js(backing_store.arrow())) {
            resizable_by_js = StrongAlias::<ResizableFlagTag, bool>::from_move(true);
        }
        let result =
            cast::<Handle<JSObject>, Handle<JSArrayBuffer>, JSArrayBuffer, JSObject>(Self::new_js_object_from_map(
                this,
                map,
                allocation,
                MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
                NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
            ));
        JSArrayBuffer::setup(
            result.arrow().arrow(),
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
            resizable_by_js,
            <shared_ptr<BackingStore>>::new_move(&raw mut backing_store),
            Self::isolate(this),
            TaggedMaybeObject::from_tagged_smi(JSArrayBuffer::NO_VIEW),
        );
        result
    }

    pub unsafe fn new_js_array_buffer_and_backing_store(
        this: *mut Self,
        byte_length: usize,
        initialized: StrongAlias<InitializedFlagTag, bool>,
        allocation: AllocationType,
    ) -> MaybeHandle<JSArrayBuffer> {
        Self::new_js_array_buffer_and_backing_store_usize(
            this,
            byte_length,
            byte_length,
            initialized,
            StrongAlias::<ResizableFlagTag, bool>::from_move(false),
            allocation,
        )
    }

    pub unsafe fn new_js_array_buffer_and_backing_store_usize(
        this: *mut Self,
        byte_length: usize,
        max_byte_length: usize,
        initialized: StrongAlias<InitializedFlagTag, bool>,
        resizable: StrongAlias<ResizableFlagTag, bool>,
        allocation: AllocationType,
    ) -> MaybeHandle<JSArrayBuffer> {
        rt::scoped!(
            UniquePtrBackingStore_2,
            backing_store = UniquePtrBackingStore_2::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
        );
        if *StrongAlias::<ResizableFlagTag, bool>::to_bool(&raw const resizable) {
            let mut page_size: usize = 0;
            let mut initial_pages: usize = 0;
            let mut max_pages: usize = 0;
            if JSArrayBuffer::get_resizable_backing_store_page_configuration(
                Self::isolate(this),
                byte_length,
                max_byte_length,
                ShouldThrow::DontThrow,
                &raw mut page_size,
                &raw mut initial_pages,
                &raw mut max_pages,
            )
            .is_nothing()
            {
                return MaybeHandle::new();
            }
            UniquePtrBackingStore_2::assign_move_unique_ptr_move(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::try_allocate_and_partially_commit_memory(
                    Self::isolate(this),
                    byte_length,
                    max_byte_length,
                    page_size,
                    initial_pages,
                    max_pages,
                    WasmMemoryFlag::NotWasm,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    StrongAlias::<HasGuardRegionsTag, bool>::from_move(false),
                ))
                .0,
            );
            if !backing_store.to_bool() {
                return MaybeHandle::new();
            }
        } else if byte_length > 0 {
            UniquePtrBackingStore_2::assign_move_unique_ptr_move(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::allocate(
                    Self::isolate(this),
                    byte_length,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    initialized,
                ))
                .0,
            );
            if !backing_store.to_bool() {
                return MaybeHandle::new();
            }
        }
        let map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(
                Context::array_buffer_fun(
                    Isolate::native_context(Self::isolate(this)).arrow().arrow() as *const Context
                )
                .arrow(),
            ),
            Self::isolate(this),
        );
        let array_buffer =
            cast::<Handle<JSObject>, Handle<JSArrayBuffer>, JSArrayBuffer, JSObject>(Self::new_js_object_from_map(
                this,
                map,
                allocation,
                MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
                NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
            ));
        JSArrayBuffer::setup(
            array_buffer.arrow().arrow(),
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
            resizable,
            <shared_ptr<BackingStore>>::from_unique_ptr(&raw mut backing_store),
            Self::isolate(this),
            TaggedMaybeObject::from_tagged_smi(JSArrayBuffer::NO_VIEW),
        );
        MaybeHandle::from_handle::<JSArrayBuffer>(array_buffer)
    }

    pub unsafe fn new_js_shared_array_buffer(
        this: *mut Self,
        mut backing_store: shared_ptr<BackingStore>,
    ) -> Handle<JSArrayBuffer> {
        let _backing_store = rt::guard(&raw mut backing_store);
        let map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(
                Context::shared_array_buffer_fun(
                    Isolate::native_context(Self::isolate(this)).arrow().arrow() as *const Context
                )
                .arrow(),
            ),
            Self::isolate(this),
        );
        let result =
            cast::<Handle<JSObject>, Handle<JSArrayBuffer>, JSArrayBuffer, JSObject>(Self::new_js_object_from_map(
                this,
                map,
                AllocationType::Young,
                MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
                NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
            ));
        let resizable: StrongAlias<ResizableFlagTag, bool> = if *StrongAlias::<ResizableFlagTag, bool>::to_bool(
            &BackingStore::is_resizable_by_js(backing_store.arrow()),
        ) {
            StrongAlias::<ResizableFlagTag, bool>::from_move(true)
        } else {
            StrongAlias::<ResizableFlagTag, bool>::from_move(false)
        };
        JSArrayBuffer::setup(
            result.arrow().arrow(),
            StrongAlias::<SharedFlagTag, bool>::from_move(true),
            resizable,
            <shared_ptr<BackingStore>>::new_move(&raw mut backing_store),
            Self::isolate(this),
            TaggedMaybeObject::from_tagged_smi(JSArrayBuffer::NO_VIEW),
        );
        result
    }

    pub unsafe fn new_js_iterator_result(
        this: *mut Self,
        value: DirectHandle<Object>,
        done: bool,
    ) -> DirectHandle<JSIteratorResult> {
        let map = DirectHandle::<Map>::with_object(
            Context::iterator_result_map(Isolate::native_context(Self::isolate(this)).arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let js_iter_result = DirectHandle::<JSIteratorResult>::from_handle(cast::<
            Handle<JSObject>,
            Handle<JSIteratorResult>,
            JSIteratorResult,
            JSObject,
        >(Self::new_js_object_from_map(
            this,
            map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )));
        let raw = js_iter_result.deref();
        JSIteratorResult::set_value(raw.arrow(), value.deref_object(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        JSIteratorResult::set_done(
            raw.arrow(),
            TaggedObject::from_tagged_impl(
                FactoryBase::<Self>::to_boolean(this as *mut FactoryBase<Self>, done).deref().base.base,
            ),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        js_iter_result
    }

    pub unsafe fn new_js_async_from_sync_iterator(
        this: *mut Self,
        sync_iterator: DirectHandle<JSReceiver>,
        next: DirectHandle<Object>,
    ) -> DirectHandle<JSAsyncFromSyncIterator> {
        let map = DirectHandle::<Map>::with_object(
            Context::async_from_sync_iterator_map(
                Isolate::native_context(Self::isolate(this)).arrow().arrow() as *const Context
            ),
            Self::isolate(this),
        );
        let iterator = DirectHandle::<JSAsyncFromSyncIterator>::from_handle(cast::<
            Handle<JSObject>,
            Handle<JSAsyncFromSyncIterator>,
            JSAsyncFromSyncIterator,
            JSObject,
        >(Self::new_js_object_from_map(
            this,
            map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )));
        let raw = iterator.deref();
        JSAsyncFromSyncIterator::set_sync_iterator(
            raw.arrow(),
            sync_iterator.deref(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        JSAsyncFromSyncIterator::set_next(raw.arrow(), next.deref_object(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        iterator
    }

    pub unsafe fn new_js_map(this: *mut Self) -> DirectHandle<JSMap> {
        let map = DirectHandle::<Map>::with_object(
            Context::js_map_map(Isolate::native_context(Self::isolate(this)).arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let js_map = DirectHandle::<JSMap>::from_handle(cast::<Handle<JSObject>, Handle<JSMap>, JSMap, JSObject>(
            Self::new_js_object_from_map(
                this,
                map,
                AllocationType::Young,
                MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ),
        ));
        JSMap::initialize(js_map, Self::isolate(this));
        js_map
    }

    pub unsafe fn new_js_set(this: *mut Self) -> DirectHandle<JSSet> {
        let map = DirectHandle::<Map>::with_object(
            Context::js_set_map(Isolate::native_context(Self::isolate(this)).arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let js_set = DirectHandle::<JSSet>::from_handle(cast::<Handle<JSObject>, Handle<JSSet>, JSSet, JSObject>(
            Self::new_js_object_from_map(
                this,
                map,
                AllocationType::Young,
                MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ),
        ));
        JSSet::initialize(js_set, Self::isolate(this));
        js_set
    }

    pub unsafe fn type_and_size_for_elements_kind(
        kind: ElementsKind,
        array_type: *mut ExternalArrayType,
        element_size: *mut usize,
    ) {
        match kind {
            ElementsKind::UINT8_ELEMENTS => {
                *array_type = EXTERNAL_UINT8_ARRAY;
                *element_size = size_of::<u8>();
            }
            ElementsKind::INT8_ELEMENTS => {
                *array_type = EXTERNAL_INT8_ARRAY;
                *element_size = size_of::<i8>();
            }
            ElementsKind::UINT16_ELEMENTS => {
                *array_type = EXTERNAL_UINT16_ARRAY;
                *element_size = size_of::<u16>();
            }
            ElementsKind::INT16_ELEMENTS => {
                *array_type = EXTERNAL_INT16_ARRAY;
                *element_size = size_of::<i16>();
            }
            ElementsKind::UINT32_ELEMENTS => {
                *array_type = EXTERNAL_UINT32_ARRAY;
                *element_size = size_of::<u32>();
            }
            ElementsKind::INT32_ELEMENTS => {
                *array_type = EXTERNAL_INT32_ARRAY;
                *element_size = size_of::<i32>();
            }
            ElementsKind::BIGUINT64_ELEMENTS => {
                *array_type = EXTERNAL_BIG_UINT64_ARRAY;
                *element_size = size_of::<usize>();
            }
            ElementsKind::BIGINT64_ELEMENTS => {
                *array_type = EXTERNAL_BIGINT64_ARRAY;
                *element_size = size_of::<isize>();
            }
            ElementsKind::UINT8_CLAMPED_ELEMENTS => {
                *array_type = EXTERNAL_UINT8_CLAMPED_ARRAY;
                *element_size = size_of::<u8>();
            }
            ElementsKind::FLOAT32_ELEMENTS => {
                *array_type = EXTERNAL_FLOAT32_ARRAY;
                *element_size = size_of::<f32>();
            }
            ElementsKind::FLOAT64_ELEMENTS => {
                *array_type = EXTERNAL_FLOAT64_ARRAY;
                *element_size = size_of::<f64>();
            }
            ElementsKind::FLOAT16_ELEMENTS => {
                *array_type = EXTERNAL_FLOAT16_ARRAY;
                *element_size = size_of::<u16>();
            }
            ElementsKind::RAB_GSAB_UINT8_ELEMENTS => {
                *array_type = EXTERNAL_UINT8_ARRAY;
                *element_size = size_of::<u8>();
            }
            ElementsKind::RAB_GSAB_INT8_ELEMENTS => {
                *array_type = EXTERNAL_INT8_ARRAY;
                *element_size = size_of::<i8>();
            }
            ElementsKind::RAB_GSAB_UINT16_ELEMENTS => {
                *array_type = EXTERNAL_UINT16_ARRAY;
                *element_size = size_of::<u16>();
            }
            ElementsKind::RAB_GSAB_INT16_ELEMENTS => {
                *array_type = EXTERNAL_INT16_ARRAY;
                *element_size = size_of::<i16>();
            }
            ElementsKind::RAB_GSAB_UINT32_ELEMENTS => {
                *array_type = EXTERNAL_UINT32_ARRAY;
                *element_size = size_of::<u32>();
            }
            ElementsKind::RAB_GSAB_INT32_ELEMENTS => {
                *array_type = EXTERNAL_INT32_ARRAY;
                *element_size = size_of::<i32>();
            }
            ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS => {
                *array_type = EXTERNAL_BIG_UINT64_ARRAY;
                *element_size = size_of::<usize>();
            }
            ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS => {
                *array_type = EXTERNAL_BIGINT64_ARRAY;
                *element_size = size_of::<isize>();
            }
            ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS => {
                *array_type = EXTERNAL_UINT8_CLAMPED_ARRAY;
                *element_size = size_of::<u8>();
            }
            ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS => {
                *array_type = EXTERNAL_FLOAT32_ARRAY;
                *element_size = size_of::<f32>();
            }
            ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS => {
                *array_type = EXTERNAL_FLOAT64_ARRAY;
                *element_size = size_of::<f64>();
            }
            ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS => {
                *array_type = EXTERNAL_FLOAT16_ARRAY;
                *element_size = size_of::<u16>();
            }
            _ => {
                unreachable!();
            }
        }
    }

    pub unsafe fn new_js_array_buffer_view(
        this: *mut Self,
        map: DirectHandle<Map>,
        elements: DirectHandle<FixedArrayBase>,
        buffer: DirectHandle<JSArrayBuffer>,
        byte_offset: usize,
        byte_length: usize,
    ) -> Handle<JSArrayBufferView> {
        if !is_rab_gsab_typed_array_elements_kind(Map::elements_kind(map.arrow().arrow().arrow())) {
            check_le!(
                byte_length,
                JSArrayBuffer::get_byte_length(buffer.arrow().arrow().arrow()),
                c"byte_length <= buffer->GetByteLength()"
            );
            check_le!(
                byte_offset,
                JSArrayBuffer::get_byte_length(buffer.arrow().arrow().arrow()),
                c"byte_offset <= buffer->GetByteLength()"
            );
            check_le!(
                byte_offset.wrapping_add(byte_length),
                JSArrayBuffer::get_byte_length(buffer.arrow().arrow().arrow()),
                c"byte_offset + byte_length <= buffer->GetByteLength()"
            );
        }
        let array_buffer_view = cast::<Handle<JSObject>, Handle<JSArrayBufferView>, JSArrayBufferView, JSObject>(
            Self::new_js_object_from_map(
                this,
                map,
                AllocationType::Young,
                MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
                NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
            ),
        );
        let raw = array_buffer_view.deref();
        JSObject::set_elements(raw.arrow() as *mut JSObject, elements.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        JSArrayBufferView::set_buffer(raw.arrow(), buffer.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        JSArrayBufferView::set_byte_offset(raw.arrow(), byte_offset);
        JSArrayBufferView::set_byte_length(raw.arrow(), byte_length);
        JSArrayBufferView::set_bit_field(raw.arrow(), JSArrayBufferViewBits::new(0));
        JSArrayBuffer::attach_view(buffer.arrow().arrow().arrow(), array_buffer_view.deref());
        // TODO(v8) remove once embedder data slots are always zero-initialized.
        init_embedder_fields(
            <Tagged<JSObject>>::from_tagged::<JSArrayBufferView>(raw),
            TaggedObject::from_tagged_impl(Smi::zero().base),
        );
        array_buffer_view
    }

    /// Creates a new JSTypedArray with the specified buffer.
    pub unsafe fn new_js_typed_array(
        this: *mut Self,
        type_: ExternalArrayType,
        buffer: DirectHandle<JSArrayBuffer>,
        byte_offset: usize,
        mut length: usize,
        is_length_tracking: bool,
    ) -> Handle<JSTypedArray> {
        let mut element_size: usize = 0;
        let mut elements_kind = ElementsKind::PACKED_SMI_ELEMENTS;
        JSTypedArray::for_fixed_typed_array(type_, &raw mut element_size, &raw mut elements_kind);
        let is_backed_by_rab = *StrongAlias::<ResizableFlagTag, bool>::to_bool(&JSArrayBuffer::is_resizable_by_js(
            buffer.arrow().arrow().arrow(),
        )) && !*StrongAlias::<SharedFlagTag, bool>::to_bool(&JSArrayBuffer::is_shared(
            buffer.arrow().arrow().arrow(),
        ));
        let map: DirectHandle<Map> = if is_backed_by_rab || is_length_tracking {
            direct_handle_tagged::<Tagged<Map>, Map>(
                NativeContext::typed_array_elements_kind_to_rab_gsab_ctor_map(
                    Isolate::raw_native_context(Self::isolate(this)).arrow(),
                    elements_kind,
                ),
                Self::isolate(this),
            )
        } else {
            direct_handle_tagged::<Tagged<Map>, Map>(
                NativeContext::typed_array_elements_kind_to_ctor_map(
                    Isolate::raw_native_context(Self::isolate(this)).arrow(),
                    elements_kind,
                ),
                Self::isolate(this),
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
        let _cmp = cmp_eq_impl_i32_usize(0, rt::rem(byte_offset, element_size));
        rt::check!(_cmp, v8_fatal, c"0 == byte_offset % element_size");
        let byte_length = length.wrapping_mul(element_size);
        let typed_array = cast::<Handle<JSArrayBufferView>, Handle<JSTypedArray>, JSTypedArray, JSArrayBufferView>(
            Self::new_js_array_buffer_view(
                this,
                map,
                DirectHandle::<FixedArrayBase>::from_handle_byte_array(
                    FactoryBase::<Self>::empty_byte_array::<Isolate>(this as *mut FactoryBase<Self>),
                ),
                buffer,
                byte_offset,
                byte_length,
            ),
        );
        let raw = typed_array.deref();
        JSTypedArray::set_off_heap_data_ptr(
            raw.arrow(),
            Self::isolate(this),
            JSArrayBuffer::backing_store(buffer.arrow().arrow().arrow()),
            byte_offset,
        );
        JSArrayBufferView::set_is_length_tracking(raw.arrow() as *mut JSArrayBufferView, is_length_tracking);
        JSArrayBufferView::set_is_backed_by_rab(raw.arrow() as *mut JSArrayBufferView, is_backed_by_rab);
        typed_array
    }

    pub unsafe fn new_js_data_view_or_rab_gsab_data_view(
        this: *mut Self,
        buffer: DirectHandle<JSArrayBuffer>,
        byte_offset: usize,
        mut byte_length: usize,
        is_length_tracking: bool,
    ) -> Handle<JSDataViewOrRabGsabDataView> {
        if is_length_tracking {
            // Security: enforce the invariant that length-tracking DataViews have their
            // byte_length set to 0.
            byte_length = 0;
        }
        let is_backed_by_rab =
            !*StrongAlias::<SharedFlagTag, bool>::to_bool(&JSArrayBuffer::is_shared(buffer.arrow().arrow().arrow()))
                && *StrongAlias::<ResizableFlagTag, bool>::to_bool(&JSArrayBuffer::is_resizable_by_js(
                    buffer.arrow().arrow().arrow(),
                ));
        let map: DirectHandle<Map> = if is_backed_by_rab || is_length_tracking {
            direct_handle_tagged::<Tagged<Map>, Map>(
                Context::js_rab_gsab_data_view_map(
                    Isolate::native_context(Self::isolate(this)).arrow().arrow() as *const Context
                ),
                Self::isolate(this),
            )
        } else {
            direct_handle_tagged::<Tagged<Map>, Map>(
                JSFunction::initial_map(
                    Context::data_view_fun(
                        Isolate::native_context(Self::isolate(this)).arrow().arrow() as *const Context
                    )
                    .arrow(),
                ),
                Self::isolate(this),
            )
        };
        let obj = cast::<
            Handle<JSArrayBufferView>,
            Handle<JSDataViewOrRabGsabDataView>,
            JSDataViewOrRabGsabDataView,
            JSArrayBufferView,
        >(Self::new_js_array_buffer_view(
            this,
            map,
            DirectHandle::<FixedArrayBase>::from_handle_fixed_array(FactoryBase::<Self>::empty_fixed_array(
                this as *mut FactoryBase<Self>,
            )),
            buffer,
            byte_offset,
            byte_length,
        ));
        JSDataViewOrRabGsabDataView::set_data_pointer(
            obj.arrow().arrow(),
            Self::isolate(this),
            (JSArrayBuffer::backing_store(buffer.arrow().arrow().arrow()) as *mut u8).add(byte_offset)
                as *mut rt::c_void,
        );
        JSArrayBufferView::set_is_length_tracking(obj.arrow().arrow() as *mut JSArrayBufferView, is_length_tracking);
        JSArrayBufferView::set_is_backed_by_rab(obj.arrow().arrow() as *mut JSArrayBufferView, is_backed_by_rab);
        obj
    }

    pub unsafe fn new_js_uint8_array_set_from_result(
        this: *mut Self,
        read: DirectHandleHeapNumber,
        written: DirectHandleHeapNumber,
    ) -> DirectHandle<JSUint8ArraySetFromResult> {
        let map = DirectHandle::<Map>::with_object(
            Context::set_unit8_array_result_map(
                Isolate::native_context(Self::isolate(this)).arrow().arrow() as *const Context
            ),
            Self::isolate(this),
        );
        let js_uint8_array_set_from_result =
            DirectHandle::<JSUint8ArraySetFromResult>::from_handle(cast::<
                Handle<JSObject>,
                Handle<JSUint8ArraySetFromResult>,
                JSUint8ArraySetFromResult,
                JSObject,
            >(Self::new_js_object_from_map(
                this,
                map,
                AllocationType::Young,
                MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            )));
        let raw = js_uint8_array_set_from_result.deref();
        JSUint8ArraySetFromResult::set_read(raw.arrow(), read.deref_3().base, WriteBarrierMode::SKIP_WRITE_BARRIER);
        JSUint8ArraySetFromResult::set_written(
            raw.arrow(),
            written.deref_3().base,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        js_uint8_array_set_from_result
    }

    /// Allocates a bound function. If direct handles are enabled, it is the
    /// responsibility of the caller to ensure that the memory pointed to by
    /// `bound_args` is scanned during CSS, e.g., it comes from a
    /// `DirectHandleVector<Object>`.
    pub unsafe fn new_js_bound_function(
        this: *mut Self,
        target_function: DirectHandle<JSReceiver>,
        bound_this: DirectHandle<UnionHeapNumberBigInt>,
        bound_args: Vector<DirectHandle<Object>>,
        prototype: DirectHandleNullJSPrototype,
    ) -> MaybeDirectHandle<JSBoundFunction> {
        const { assert!(Code::MAX_ARGUMENTS as u32 <= FixedArray::MAX_LENGTH) };
        if bound_args.length() >= Code::MAX_ARGUMENTS {
            let isolate = Self::isolate(this);
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Self::new_range_error(Isolate::factory(isolate), MessageTemplate::TooManyArguments)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        rt::object!(
            save = SaveAndSwitchContext::construct(
                Self::isolate(this),
                <Tagged<Context>>::from_tagged::<NativeContext>(*optional::<Tagged<NativeContext>>::value_mut_3(
                    &mut JSReceiver::get_creation_context(target_function.arrow().arrow().arrow())
                ))
            )
        );
        // Create the [[BoundArguments]] for the result.
        let bound_arguments: DirectHandle<FixedArray>;
        if bound_args.empty() {
            bound_arguments = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Self>::empty_fixed_array(
                this as *mut FactoryBase<Self>,
            ));
        } else {
            bound_arguments = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Self>::new_fixed_array(
                this as *mut FactoryBase<Self>,
                bound_args.length() as u32,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            let mut i: i32 = 0;
            while i < bound_args.length() {
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    bound_arguments.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                    (*bound_args.index(i as usize)).deref_object(),
                    DEFAULT_MODE,
                );
                i += 1;
            }
        }
        // Setup the map for the JSBoundFunction instance.
        let mut map = DirectHandle::<Map>::from_handle(if is_constructor_heap_object(target_function.deref().base) {
            Isolate::bound_function_with_constructor_map(Self::isolate(this))
        } else {
            Isolate::bound_function_without_constructor_map(Self::isolate(this))
        });
        if Map::prototype(map.arrow().arrow().arrow()).base.base.ne(prototype.deref_2().base.base) {
            map = DirectHandle::<Map>::from_handle(Map::transition_root_map_to_prototype_for_new_object(
                Self::isolate(this),
                map,
                prototype,
            ));
        }
        // Setup the JSBoundFunction instance.
        let result = DirectHandle::<JSBoundFunction>::from_handle(cast::<
            Handle<JSObject>,
            Handle<JSBoundFunction>,
            JSBoundFunction,
            JSObject,
        >(Self::new_js_object_from_map(
            this,
            map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )));
        let raw = result.deref();
        JSBoundFunction::set_bound_target_function(
            raw.arrow(),
            cast::<
                Tagged<JSReceiver>,
                TaggedUnion<UnionJSFunctionJSBoundFunction>,
                UnionJSFunctionJSBoundFunction,
                JSReceiver,
            >(target_function.deref()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        JSBoundFunction::set_bound_this(
            raw.arrow(),
            TaggedUnion::<UnionHeapNumberSourceTextModule, TaggedObject>::from_tagged_union_2::<UnionHeapNumberBigInt>(
                bound_this.deref_3(),
            ),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        JSBoundFunction::set_bound_arguments(
            raw.arrow(),
            bound_arguments.deref(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        MaybeDirectHandle::from_direct_handle(result)
    }

    /// Allocates a Harmony proxy.
    /// ES6 section 9.5.15 ProxyCreate (target, handler)
    pub unsafe fn new_js_proxy(
        this: *mut Self,
        target: DirectHandle<JSReceiver>,
        handler: DirectHandle<JSReceiver>,
        revocable: bool,
    ) -> Handle<JSProxy> {
        // Allocate the proxy object.
        let map = DirectHandle::<Map>::from_handle(if is_callable_heap_object(target.deref().base) {
            if is_constructor_heap_object(target.deref().base) {
                Isolate::proxy_constructor_map(Self::isolate(this))
            } else {
                Isolate::proxy_callable_map(Self::isolate(this))
            }
        } else {
            Isolate::proxy_map(Self::isolate(this))
        });
        let result = cast::<TaggedHeapObject, Tagged<JSProxy>, JSProxy, HeapObject>(Self::make(
            this,
            map,
            AllocationType::Young,
        ));
        JSReceiver::initialize_properties(result.arrow() as *mut JSReceiver, Self::isolate(this));
        JSProxy::set_target(
            result.arrow(),
            TaggedJSPrototype::from_tagged::<JSReceiver>(target.deref()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        JSProxy::set_handler(
            result.arrow(),
            TaggedJSPrototype::from_tagged::<JSReceiver>(handler.deref()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        JSProxy::set_flags(result.arrow(), BitFieldBool0U32::encode_bool::<{ BIT_FIELD_SHIFT_0 }>(revocable) as i32);
        handle::<Tagged<JSProxy>, JSProxy>(result, Self::isolate(this))
    }

    pub unsafe fn new_uninitialized_js_global_proxy(this: *mut Self, size: i32) -> Handle<JSGlobalProxy> {
        // Create an empty shell of a JSGlobalProxy that needs to be reinitialized
        // via reinitialize_js_global_proxy later.
        let map = DirectHandle::<Map>::from_handle(Self::new_contextless_map(
            this,
            instance_types::JS_GLOBAL_PROXY_TYPE,
            size,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        // Maintain invariant expected from any JSGlobalProxy.
        let raw = map.deref();
        Map::set_is_access_check_needed(raw.arrow(), true);
        Map::set_may_have_interesting_properties(raw.arrow(), true);
        if (*V8_FLAGS.p()).log.to_bool() {
            V8FileLogger::map_details(Isolate::v8_file_logger(Self::isolate(this)), raw);
        }
        let proxy =
            cast::<Handle<JSObject>, Handle<JSGlobalProxy>, JSGlobalProxy, JSObject>(Self::new_js_object_from_map(
                this,
                map,
                AllocationType::Old,
                MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
                NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
            ));
        // Create identity hash early in case there is any JS collection containing
        // a global proxy key and needs to be rehashed after deserialization.
        JSReceiver::get_or_create_identity_hash(proxy.arrow().arrow() as *mut JSReceiver, Self::isolate(this));
        proxy
    }

    /// Reinitialize an JSGlobalProxy based on a constructor.  The object
    /// must have the same size as objects allocated using the
    /// constructor.  The object is reinitialized and behaves as an
    /// object that has been freshly allocated using the constructor.
    pub unsafe fn reinitialize_js_global_proxy(
        this: *mut Self,
        object: DirectHandle<JSGlobalProxy>,
        constructor: DirectHandle<JSFunction>,
    ) {
        let mut map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(constructor.arrow().arrow().arrow()),
            Self::isolate(this),
        );
        let old_map = DirectHandle::<Map>::with_object(
            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
            Self::isolate(this),
        );
        // The proxy's hash should be retained across reinitialization.
        let raw_properties_or_hash = DirectHandle::<Object>::with_object_object(
            JSReceiver::raw_properties_or_hash(object.arrow().arrow().arrow() as *const JSReceiver).base,
            Self::isolate(this),
        );
        if Map::is_prototype_map(old_map.arrow().arrow().arrow()) {
            map = DirectHandle::<Map>::from_handle(Map::copy(
                Self::isolate(this),
                map,
                c"CopyAsPrototypeForJSGlobalProxy".as_ptr(),
                TransitionKindFlag::SPECIAL_TRANSITION,
            ));
            Map::set_is_prototype_map(map.arrow().arrow().arrow(), true);
        }
        JSObject::notify_map_change(old_map, map, Self::isolate(this));
        Map::notify_leaf_map_layout_change(old_map.arrow().arrow().arrow(), Self::isolate(this));
        // Check that the already allocated object has the same size and type as
        // objects allocated using the constructor.
        // In order to keep heap in consistent state there must be no allocations
        // before object re-initialization is finished.
        // Reset the map for the object.
        let raw = object.deref();
        HeapObject::set_map_isolate::<Isolate>(
            raw.arrow() as *mut HeapObject,
            Self::isolate(this),
            map.deref(),
            RELEASE_STORE,
        );
        // Reinitialize the object from the constructor map.
        Self::initialize_js_object_from_map(
            this,
            map.deref(),
            <Tagged<JSObject>>::from_tagged::<JSGlobalProxy>(raw),
            OptionalSmi::from_v(casting::unchecked_cast::<TaggedUnion<UnionSwissNameDictionary, TaggedObject>>(
                raw_properties_or_hash.deref_object(),
            )),
            NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
        );
        // Ensure that the object and constructor belongs to the same native context.
    }

    /// Allocates a new JSMessageObject object.
    pub unsafe fn new_js_message_object(
        this: *mut Self,
        message: MessageTemplate,
        argument: DirectHandle<Object>,
        start_position: i32,
        end_position: i32,
        shared_info: DirectHandle<SharedFunctionInfo>,
        bytecode_offset: i32,
        script: DirectHandle<Script>,
        stack_trace: DirectHandle<StackTraceInfo>,
    ) -> Handle<JSMessageObject> {
        let map = DirectHandle::<Map>::from_handle(FactoryBase::<Self>::message_object_map::<Isolate>(
            this as *mut FactoryBase<Self>,
        ));
        let message_obj = cast::<TaggedHeapObject, Tagged<JSMessageObject>, JSMessageObject, HeapObject>(Self::make(
            this,
            map,
            AllocationType::Young,
        ));
        JSReceiver::set_raw_properties_or_hash(
            message_obj.arrow() as *mut JSReceiver,
            TaggedUnion::<UnionSwissNameDictionary, TaggedObject>::from_tagged::<FixedArray>(
                FactoryBase::<Self>::empty_fixed_array(this as *mut FactoryBase<Self>).deref(),
            ),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        JSObject::initialize_elements(message_obj.arrow() as *mut JSObject);
        JSObject::set_elements(
            message_obj.arrow() as *mut JSObject,
            <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(
                FactoryBase::<Self>::empty_fixed_array(this as *mut FactoryBase<Self>).deref(),
            ),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        JSMessageObject::set_type(message_obj.arrow(), message);
        if argument.is_null() {
            JSMessageObject::set_argument(
                message_obj.arrow(),
                TaggedObject::from_tagged_impl(
                    FactoryBase::<Self>::the_hole_value(this as *mut FactoryBase<Self>).deref().base.base,
                ),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        } else {
            JSMessageObject::set_argument(
                message_obj.arrow(),
                argument.deref_object(),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        }
        JSMessageObject::set_start_position(message_obj.arrow(), start_position);
        JSMessageObject::set_end_position(message_obj.arrow(), end_position);
        JSMessageObject::set_script(message_obj.arrow(), script.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        if start_position >= 0 {
            // If there's a start_position, then there's no need to store the
            // SharedFunctionInfo as it will never be necessary to regenerate the
            // position.
            JSMessageObject::set_shared_info(
                message_obj.arrow(),
                TaggedObject::from_tagged_impl(Smi::from_int(-1).base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            JSMessageObject::set_bytecode_offset(message_obj.arrow(), Smi::from_int(0));
        } else {
            JSMessageObject::set_bytecode_offset(message_obj.arrow(), Smi::from_int(bytecode_offset));
            if shared_info.is_null() {
                JSMessageObject::set_shared_info(
                    message_obj.arrow(),
                    TaggedObject::from_tagged_impl(Smi::from_int(-1).base),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            } else {
                JSMessageObject::set_shared_info(
                    message_obj.arrow(),
                    TaggedObject::from_tagged_impl(shared_info.deref().base.base),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
            }
        }
        if stack_trace.is_null() {
            JSMessageObject::set_stack_trace(
                message_obj.arrow(),
                TaggedStackTraceInfo::from_tagged::<TheHole>(
                    FactoryBase::<Self>::the_hole_value(this as *mut FactoryBase<Self>).deref(),
                ),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        } else {
            JSMessageObject::set_stack_trace(
                message_obj.arrow(),
                TaggedStackTraceInfo::from_tagged::<StackTraceInfo>(stack_trace.deref()),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        }
        JSMessageObject::set_error_level(message_obj.arrow(), v8_isolate::Isolate::MESSAGE_ERROR as i32);
        handle::<Tagged<JSMessageObject>, JSMessageObject>(message_obj, Self::isolate(this))
    }

    /// Allocates a new SharedFunctionInfo object.
    pub unsafe fn new_shared_function_info_for_api_function(
        this: *mut Self,
        maybe_name: MaybeDirectHandle<String>,
        function_template_info: DirectHandle<FunctionTemplateInfo>,
        kind: FunctionKind,
    ) -> Handle<SharedFunctionInfo> {
        FactoryBase::<Self>::new_shared_function_info_string::<Isolate>(
            this as *mut FactoryBase<Self>,
            maybe_name,
            MaybeDirectHandle::<HeapObject>::from_direct_handle_function_template_info(function_template_info),
            builtin::NoBuiltinId,
            FunctionTemplateInfo::length(function_template_info.arrow().arrow().arrow()) as i32,
            DONT_ADAPT,
            kind,
        )
    }

    pub unsafe fn new_shared_function_info_for_builtin(
        this: *mut Self,
        maybe_name: MaybeDirectHandle<String>,
        builtin: Builtin,
        len: i32,
        adapt: StrongAlias<AdaptArgumentsTag, bool>,
        kind: FunctionKind,
    ) -> Handle<SharedFunctionInfo> {
        FactoryBase::<Self>::new_shared_function_info_string::<Isolate>(
            this as *mut FactoryBase<Self>,
            maybe_name,
            MaybeDirectHandle::<HeapObject>::new(),
            builtin,
            len,
            adapt,
            kind,
        )
    }

    pub unsafe fn new_interpreter_data(
        this: *mut Self,
        bytecode_array: DirectHandle<BytecodeArray>,
        code: DirectHandle<Code>,
    ) -> DirectHandle<InterpreterData> {
        let map = FactoryBase::<Self>::interpreter_data_map::<Isolate>(this as *mut FactoryBase<Self>).deref();
        let interpreter_data = trusted_cast::<TaggedHeapObject, Tagged<InterpreterData>, InterpreterData, HeapObject>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                Map::instance_size(map.arrow()),
                AllocationType::Trusted,
                FactoryBase::<Self>::interpreter_data_map::<Isolate>(this as *mut FactoryBase<Self>).deref(),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        InterpreterData::set_bytecode_array(
            interpreter_data.arrow(),
            bytecode_array.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        InterpreterData::set_interpreter_trampoline(
            interpreter_data.arrow(),
            code.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        ExposedTrustedObject::init_and_publish(
            interpreter_data.arrow() as *mut ExposedTrustedObject,
            Self::isolate(this),
        );
        direct_handle_tagged::<Tagged<InterpreterData>, InterpreterData>(interpreter_data, Self::isolate(this))
    }

    pub unsafe fn size_to_string(this: *mut Self, value: usize, check_cache: bool) -> Handle<String> {
        let cache_mode: NumberCacheMode = if check_cache { NumberCacheMode::Both } else { NumberCacheMode::Ignore };
        let result: Handle<String> = if value <= Smi::MAX_VALUE as usize {
            let int32v = value as i32;
            // SmiToString sets the hash when needed, we can return immediately.
            return FactoryBase::<Self>::smi_to_string(
                this as *mut FactoryBase<Self>,
                Smi::from_int(int32v),
                cache_mode,
            );
        } else if value as f64 <= MAX_SAFE_INTEGER {
            let double_value = value as f64;
            // The value is already out of Smi range, so canonicalization can't
            // succeed. Skip it.
            FactoryBase::<Self>::double_to_string(this as *mut FactoryBase<Self>, double_value, false, cache_mode)
        } else {
            rt::local!(arr, [i8; NUMBER_TO_STRING_BUFFER_SIZE as usize]);
            let buffer = Vector::<i8>::with_data(arr as *mut i8, rt::len(arr));
            // Build the string backwards from the least significant digit.
            let mut i = buffer.length();
            let mut value_copy = value;
            i = i.wrapping_sub(1);
            *buffer.index(i as usize) = 0;
            loop {
                i = i.wrapping_sub(1);
                *buffer.index(i as usize) = (b'0' as usize + value_copy % 10) as i8;
                value_copy /= 10;
                if value_copy <= 0 {
                    break;
                }
            }
            let string = buffer.begin().offset(i as isize);
            // No way to cache this; we'd need an {Object} to use as key.
            FactoryBase::<Self>::new_string_from_ascii_checked(
                this as *mut FactoryBase<Self>,
                string,
                AllocationType::Young,
            )
        };
        let raw = result.deref();
        if value <= JSArray::MAX_ARRAY_INDEX as usize
            && Name::raw_hash_field(raw.arrow() as *const Name) == Name::EMPTY_HASH_FIELD as u32
        {
            let raw_hash_field = StringHasher::make_array_index_hash_with_seed(
                value as u32,
                String::length(raw.arrow()),
                HashSeed::from_read_only_roots(Self::read_only_roots(this)),
            );
            Name::set_raw_hash_field(raw.arrow() as *mut Name, raw_hash_field);
        }
        result
    }

    pub unsafe fn new_debug_info(this: *mut Self, shared: DirectHandle<SharedFunctionInfo>) -> Handle<DebugInfo> {
        let debug_info = trusted_cast::<TaggedHeapObject, Tagged<DebugInfo>, DebugInfo, HeapObject>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                size_of::<DebugInfo>() as i32,
                AllocationType::Trusted,
                FactoryBase::<Self>::debug_info_map::<Isolate>(this as *mut FactoryBase<Self>).deref(),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        let raw_shared = shared.deref();
        DebugInfo::set_flags(debug_info.arrow(), DebugInfoFlags::new(DebugInfoFlag::None as u32), RELAXED_STORE);
        DebugInfo::set_shared(debug_info.arrow(), raw_shared, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        DebugInfo::set_debugger_hints(debug_info.arrow(), DebuggerHints::new(0));
        DebugInfo::set_break_points(
            debug_info.arrow(),
            FactoryBase::<Self>::empty_fixed_array(this as *mut FactoryBase<Self>).deref(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        DebugInfo::set_coverage_info(
            debug_info.arrow(),
            TaggedCoverageInfo::from_tagged::<Undefined>(
                FactoryBase::<Self>::undefined_value(this as *mut FactoryBase<Self>).deref(),
            ),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        DebugInfo::clear_original_bytecode_array(debug_info.arrow());
        DebugInfo::clear_debug_bytecode_array(debug_info.arrow());
        ExposedTrustedObject::init_and_publish(debug_info.arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        handle::<Tagged<DebugInfo>, DebugInfo>(debug_info, Self::isolate(this))
    }

    pub unsafe fn new_break_point_info(this: *mut Self, mut source_position: i32) -> DirectHandle<BreakPointInfo> {
        FactoryBase::<Self>::make_3::<i32, BreakPointInfo, { AllocationType::Old as u8 }>(
            this as *mut FactoryBase<Self>,
            &raw mut source_position,
        )
    }

    pub unsafe fn new_break_point(
        this: *mut Self,
        mut id: i32,
        mut condition: DirectHandle<String>,
    ) -> Handle<BreakPoint> {
        indirect_handle_with_isolate::<BreakPoint>(
            FactoryBase::<Self>::make_direct_handle_ref::<
                i32,
                String,
                BreakPoint,
                Isolate,
                { AllocationType::Old as u8 },
            >(this as *mut FactoryBase<Self>, &raw mut id, &raw mut condition),
            Self::isolate(this),
        )
    }

    pub unsafe fn new_call_site_info(
        this: *mut Self,
        mut receiver_or_instance: DirectHandle<UnionHeapNumberBigInt>,
        mut function: DirectHandleJSFunction,
        mut code_object: DirectHandle<UnionBytecodeArray>,
        mut code_offset_or_source_position: i32,
        mut flags: i32,
    ) -> Handle<CallSiteInfo> {
        indirect_handle_with_isolate::<CallSiteInfo>(
            FactoryBase::<Self>::make_2::<
                DirectHandle<UnionHeapNumberBigInt>,
                Union<Smi, JSFunction>,
                DirectHandle<UnionBytecodeArray>,
                i32,
                i32,
                CallSiteInfo,
                DirectHandle<UnionHeapNumberBigInt>,
                *mut DirectHandleJSFunction,
                *mut i32,
                { AllocationType::Young as u8 },
            >(
                this as *mut FactoryBase<Self>,
                &raw mut receiver_or_instance,
                &raw mut function,
                &raw mut code_object,
                &raw mut code_offset_or_source_position,
                &raw mut flags,
            ),
            Self::isolate(this),
        )
    }

    pub unsafe fn new_stack_frame_info(
        this: *mut Self,
        mut shared_or_script: DirectHandleScript,
        mut bytecode_offset_or_source_position: i32,
        mut function_name: DirectHandle<String>,
        mut is_constructor: bool,
    ) -> DirectHandle<StackFrameInfo> {
        FactoryBase::<Self>::make_ref::<
            Union<SharedFunctionInfo, Script>,
            i32,
            String,
            bool,
            StackFrameInfo,
            TaggedSharedFunctionInfoScript,
            Isolate,
            { AllocationType::Young as u8 },
        >(
            this as *mut FactoryBase<Self>,
            &raw mut shared_or_script,
            &raw mut bytecode_offset_or_source_position,
            &raw mut function_name,
            &raw mut is_constructor,
        )
    }

    pub unsafe fn new_stack_trace_info(
        this: *mut Self,
        mut frames: DirectHandle<FixedArray>,
    ) -> Handle<StackTraceInfo> {
        indirect_handle_with_isolate::<StackTraceInfo>(
            FactoryBase::<Self>::make_direct_handle_ref::<
                i32,
                FixedArray,
                StackTraceInfo,
                Isolate,
                { AllocationType::Young as u8 },
            >(
                this as *mut FactoryBase<Self>,
                &mut Heap::next_stack_trace_id(Isolate::heap(Self::isolate(this))),
                &raw mut frames,
            ),
            Self::isolate(this),
        )
    }

    pub unsafe fn new_debug_script_scope_info(
        this: *mut Self,
        mut numeric_data: DirectHandle<ByteArray>,
        mut string_table: DirectHandle<FixedArray>,
    ) -> Handle<DebugScriptScopeInfo> {
        indirect_handle_with_isolate::<DebugScriptScopeInfo>(
            FactoryBase::<Self>::make_old::<
                DirectHandle<ByteArray>,
                DirectHandle<FixedArray>,
                DebugScriptScopeInfo,
                DirectHandle<FixedArray>,
                Tagged<ByteArray>,
                Tagged<FixedArray>,
                Isolate,
            >(this as *mut FactoryBase<Self>, &raw mut numeric_data, &raw mut string_table),
            Self::isolate(this),
        )
    }

    pub unsafe fn new_arguments_object(
        this: *mut Self,
        callee: DirectHandle<JSFunction>,
        length: i32,
    ) -> Handle<JSObject> {
        let strict_mode_callee =
            is_strict(SharedFunctionInfo::language_mode(JSFunction::shared(callee.arrow().arrow().arrow()).arrow()))
                || !SharedFunctionInfo::has_simple_parameters(
                    JSFunction::shared(callee.arrow().arrow().arrow()).arrow(),
                );
        if strict_mode_callee {
            Self::new_strict_arguments_object(this, callee, length)
        } else {
            Self::new_sloppy_arguments_object(this, callee, length)
        }
    }

    pub unsafe fn new_strict_arguments_object(
        this: *mut Self,
        callee: DirectHandle<JSFunction>,
        length: i32,
    ) -> Handle<JSObject> {
        let map = DirectHandle::<Map>::from_handle(Isolate::strict_arguments_map(Self::isolate(this)));
        let result = Self::new_js_object_from_map(
            this,
            map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        let value = DirectHandle::<Smi>::with_object_smi(Smi::from_int(length), Self::isolate(this));
        Object::set_property_isolate(
            Self::isolate(this),
            DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_object(result),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Self>::length_string(
                this as *mut FactoryBase<Self>,
            )),
            DirectHandle::<Object>::from_direct_handle_smi(value),
            StoreOrigin::MaybeKeyed,
            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
        )
        .assert();
        result
    }

    pub unsafe fn new_sloppy_arguments_object(
        this: *mut Self,
        callee: DirectHandle<JSFunction>,
        length: i32,
    ) -> Handle<JSObject> {
        let map = DirectHandle::<Map>::from_handle(Isolate::sloppy_arguments_map(Self::isolate(this)));
        let result = Self::new_js_object_from_map(
            this,
            map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        let value = DirectHandle::<Smi>::with_object_smi(Smi::from_int(length), Self::isolate(this));
        Object::set_property_isolate(
            Self::isolate(this),
            DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_object(result),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Self>::length_string(
                this as *mut FactoryBase<Self>,
            )),
            DirectHandle::<Object>::from_direct_handle_smi(value),
            StoreOrigin::MaybeKeyed,
            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
        )
        .assert();
        Object::set_property_isolate(
            Self::isolate(this),
            DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_object(result),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Self>::callee_string::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_function(callee),
            StoreOrigin::MaybeKeyed,
            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
        )
        .assert();
        result
    }

    /// Return a map for given number of properties using the map cache in the
    /// native context.
    pub unsafe fn object_literal_map_from_cache(
        this: *mut Self,
        context: DirectHandle<NativeContext>,
        number_of_properties: i32,
    ) -> Handle<Map> {
        // Use initial slow object proto map for too many properties.
        if number_of_properties >= JSObject::MAP_CACHE_SIZE {
            return handle::<Tagged<Map>, Map>(
                Context::slow_object_with_object_prototype_map(context.arrow().arrow().arrow() as *const Context),
                Self::isolate(this),
            );
        }
        // TODO(chromium:1503456): remove once fixed.
        check_le_2!(0, number_of_properties, c"0 <= number_of_properties");
        let cache = DirectHandle::<WeakFixedArray>::with_object(
            cast::<TaggedObject, Tagged<WeakFixedArray>, WeakFixedArray, Object>(Context::map_cache(
                context.arrow().arrow().arrow() as *const Context,
            )),
            Self::isolate(this),
        );
        // Check to see whether there is a matching element in the cache.
        let result = <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
            cache.arrow().arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
            number_of_properties as u32,
        );
        let mut heap_object = TaggedHeapObject::new();
        if result.base.get_heap_object_if_weak(&raw mut heap_object) {
            let map = cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(heap_object);
            return handle::<Tagged<Map>, Map>(map, Self::isolate(this));
        }
        // Create a new map and add it to the cache.
        let map = Map::create(Self::isolate(this), number_of_properties);
        <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::set_value_u32(
            cache.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
            number_of_properties as u32,
            TaggedMaybeObject::from_tagged_weak::<Map>(make_weak::<Map>(map.deref())),
            DEFAULT_MODE,
        );
        map
    }

    pub unsafe fn new_mega_dom_handler(
        this: *mut Self,
        accessor: MaybeObjectDirectHandle,
        context: MaybeObjectDirectHandle,
    ) -> DirectHandle<MegaDomHandler> {
        let map = DirectHandle::<Map>::from_handle(FactoryBase::<Self>::mega_dom_handler_map::<Isolate>(
            this as *mut FactoryBase<Self>,
        ));
        let handler = cast::<TaggedHeapObject, Tagged<MegaDomHandler>, MegaDomHandler, HeapObject>(Self::make(
            this,
            map,
            AllocationType::Old,
        ));
        MegaDomHandler::set_accessor(
            handler.arrow(),
            accessor.deref(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        MegaDomHandler::set_context(handler.arrow(), context.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        direct_handle_tagged::<Tagged<MegaDomHandler>, MegaDomHandler>(handler, Self::isolate(this))
    }

    pub unsafe fn new_load_handler(
        this: *mut Self,
        data_count: i32,
        allocation: AllocationType,
    ) -> Handle<LoadHandler> {
        let map: DirectHandle<Map> = match data_count {
            1 => DirectHandle::<Map>::from_handle(FactoryBase::<Self>::load_handler1_map::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
            2 => DirectHandle::<Map>::from_handle(FactoryBase::<Self>::load_handler2_map::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
            3 => DirectHandle::<Map>::from_handle(FactoryBase::<Self>::load_handler3_map::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
            4 => DirectHandle::<Map>::from_handle(FactoryBase::<Self>::load_handler4_map::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
            5 => DirectHandle::<Map>::from_handle(FactoryBase::<Self>::load_handler5_map::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
            _ => unreachable!(),
        };
        handle::<Tagged<LoadHandler>, LoadHandler>(
            cast::<TaggedHeapObject, Tagged<LoadHandler>, LoadHandler, HeapObject>(Self::make(this, map, allocation)),
            Self::isolate(this),
        )
    }

    pub unsafe fn new_store_handler(this: *mut Self, data_count: i32) -> Handle<StoreHandler> {
        let map: DirectHandle<Map> = match data_count {
            0 => DirectHandle::<Map>::from_handle(FactoryBase::<Self>::store_handler0_map::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
            1 => DirectHandle::<Map>::from_handle(FactoryBase::<Self>::store_handler1_map::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
            2 => DirectHandle::<Map>::from_handle(FactoryBase::<Self>::store_handler2_map::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
            3 => DirectHandle::<Map>::from_handle(FactoryBase::<Self>::store_handler3_map::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
            _ => unreachable!(),
        };
        handle::<Tagged<StoreHandler>, StoreHandler>(
            cast::<TaggedHeapObject, Tagged<StoreHandler>, StoreHandler, HeapObject>(Self::make(
                this,
                map,
                AllocationType::Old,
            )),
            Self::isolate(this),
        )
    }

    /// Creates a new FixedArray that holds the data associated with the
    /// atom regexp and stores it in the regexp.
    pub unsafe fn set_regexp_atom_data(
        this: *mut Self,
        regexp: DirectHandle<JSRegExp>,
        original_source: DirectHandle<String>,
        escaped_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        pattern: DirectHandle<String>,
    ) {
        let regexp_data = Self::new_atom_regexp_data(this, original_source, escaped_source, flags, pattern);
        JSRegExp::set_data(regexp.arrow().arrow().arrow(), regexp_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// Creates a new IrRegExpData associated with the irregexp regexp and stores
    /// it in the regexp.
    pub unsafe fn set_regexp_irregexp_data(
        this: *mut Self,
        regexp: DirectHandle<JSRegExp>,
        original_source: DirectHandle<String>,
        escaped_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        capture_count: i32,
        backtrack_limit: u32,
        bit_field: u32,
        capture_name_map: DirectHandle<TrustedFixedArray>,
    ) {
        let regexp_data = Self::new_ir_regexp_data(
            this,
            original_source,
            escaped_source,
            flags,
            capture_count,
            backtrack_limit,
            bit_field,
            capture_name_map,
        );
        JSRegExp::set_data(regexp.arrow().arrow().arrow(), regexp_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// Creates a new IrRegExpData associated with the experimental regexp and
    /// stores it in the regexp.
    pub unsafe fn set_regexp_experimental_data(
        this: *mut Self,
        regexp: DirectHandle<JSRegExp>,
        original_source: DirectHandle<String>,
        escaped_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        capture_count: i32,
        capture_name_map: DirectHandle<TrustedFixedArray>,
    ) {
        let regexp_data = Self::new_experimental_regexp_data(
            this,
            original_source,
            escaped_source,
            flags,
            capture_count,
            capture_name_map,
        );
        JSRegExp::set_data(regexp.arrow().arrow().arrow(), regexp_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn new_atom_regexp_data(
        this: *mut Self,
        original_source: DirectHandle<String>,
        escaped_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        pattern: DirectHandle<String>,
    ) -> DirectHandle<RegExpData> {
        let wrapper = FactoryBase::<Self>::new_regexp_data_wrapper::<Isolate>(this as *mut FactoryBase<Self>);
        let size = size_of::<AtomRegExpData>() as i32;
        let result = FactoryBase::<Self>::allocate_raw_with_immortal_map(
            this as *mut FactoryBase<Self>,
            size,
            AllocationType::Trusted,
            <Tagged<Map>>::from_tagged_read_only(Self::read_only_roots(this).atom_regexp_data_map()),
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let instance = trusted_cast::<TaggedHeapObject, Tagged<AtomRegExpData>, AtomRegExpData, HeapObject>(result);
        RegExpData::set_type_tag(instance.arrow() as *mut RegExpData, RegExpDataType::ATOM);
        RegExpData::set_original_source(
            instance.arrow() as *mut RegExpData,
            original_source.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        RegExpData::set_escaped_source(
            instance.arrow() as *mut RegExpData,
            escaped_source.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        RegExpData::set_flags(instance.arrow() as *mut RegExpData, flags);
        AtomRegExpData::set_pattern(instance.arrow(), pattern.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        RegExpData::clear_quick_check(instance.arrow() as *mut RegExpData);
        let raw_wrapper = wrapper.deref();
        RegExpData::set_wrapper(
            instance.arrow() as *mut RegExpData,
            raw_wrapper,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        ExposedTrustedObject::init_and_publish(instance.arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        RegExpDataWrapper::set_data(
            raw_wrapper.arrow(),
            <Tagged<RegExpData>>::from_tagged::<AtomRegExpData>(instance),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        DirectHandle::<RegExpData>::from_direct_handle_atom_regexp_data(direct_handle_tagged::<
            Tagged<AtomRegExpData>,
            AtomRegExpData,
        >(instance, Self::isolate(this)))
    }

    pub unsafe fn new_ir_regexp_data(
        this: *mut Self,
        original_source: DirectHandle<String>,
        escaped_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        capture_count: i32,
        backtrack_limit: u32,
        bit_field: u32,
        capture_name_map: DirectHandle<TrustedFixedArray>,
    ) -> DirectHandle<RegExpData> {
        let wrapper = FactoryBase::<Self>::new_regexp_data_wrapper::<Isolate>(this as *mut FactoryBase<Self>);
        let size = size_of::<IrRegExpData>() as i32;
        let result = FactoryBase::<Self>::allocate_raw_with_immortal_map(
            this as *mut FactoryBase<Self>,
            size,
            AllocationType::Trusted,
            <Tagged<Map>>::from_tagged_read_only(Self::read_only_roots(this).ir_regexp_data_map()),
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let instance = trusted_cast::<TaggedHeapObject, Tagged<IrRegExpData>, IrRegExpData, HeapObject>(result);
        RegExpData::set_type_tag(instance.arrow() as *mut RegExpData, RegExpDataType::IRREGEXP);
        RegExpData::set_original_source(
            instance.arrow() as *mut RegExpData,
            original_source.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        RegExpData::set_escaped_source(
            instance.arrow() as *mut RegExpData,
            escaped_source.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        RegExpData::set_flags(instance.arrow() as *mut RegExpData, flags);
        IrRegExpData::clear_latin1_code(instance.arrow());
        IrRegExpData::clear_uc16_code(instance.arrow());
        IrRegExpData::clear_latin1_bytecode(instance.arrow());
        IrRegExpData::clear_uc16_bytecode(instance.arrow());
        IrRegExpData::set_capture_name_map(instance.arrow(), capture_name_map);
        IrRegExpData::set_max_register_count(instance.arrow(), JSRegExp::UNINITIALIZED_VALUE);
        IrRegExpData::set_capture_count(instance.arrow(), capture_count);
        let ticks_until_tier_up: i32 = if (*V8_FLAGS.p()).regexp_tier_up.to_bool() {
            (*V8_FLAGS.p()).regexp_tier_up_ticks.to_i32()
        } else {
            JSRegExp::UNINITIALIZED_VALUE
        };
        IrRegExpData::set_ticks_until_tier_up(instance.arrow(), ticks_until_tier_up);
        IrRegExpData::set_backtrack_limit(instance.arrow(), backtrack_limit as i32);
        IrRegExpData::set_bit_field(instance.arrow(), IrRegExpDataBits::from_u32(bit_field));
        RegExpData::clear_quick_check(instance.arrow() as *mut RegExpData);
        let raw_wrapper = wrapper.deref();
        RegExpData::set_wrapper(
            instance.arrow() as *mut RegExpData,
            raw_wrapper,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        ExposedTrustedObject::init_and_publish(instance.arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        RegExpDataWrapper::set_data(
            raw_wrapper.arrow(),
            <Tagged<RegExpData>>::from_tagged::<IrRegExpData>(instance),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        DirectHandle::<RegExpData>::from_direct_handle_ir_regexp_data(direct_handle_tagged::<
            Tagged<IrRegExpData>,
            IrRegExpData,
        >(instance, Self::isolate(this)))
    }

    pub unsafe fn new_experimental_regexp_data(
        this: *mut Self,
        original_source: DirectHandle<String>,
        escaped_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        capture_count: i32,
        capture_name_map: DirectHandle<TrustedFixedArray>,
    ) -> DirectHandle<RegExpData> {
        let wrapper = FactoryBase::<Self>::new_regexp_data_wrapper::<Isolate>(this as *mut FactoryBase<Self>);
        let size = size_of::<IrRegExpData>() as i32;
        let result = FactoryBase::<Self>::allocate_raw_with_immortal_map(
            this as *mut FactoryBase<Self>,
            size,
            AllocationType::Trusted,
            <Tagged<Map>>::from_tagged_read_only(Self::read_only_roots(this).ir_regexp_data_map()),
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let instance = trusted_cast::<TaggedHeapObject, Tagged<IrRegExpData>, IrRegExpData, HeapObject>(result);
        // TODO(mbid,v8:10765): At the moment the ExperimentalRegExpData is just an
        // alias of IrRegExpData, with most fields set to some default/uninitialized
        // value. This is because EXPERIMENTAL and IRREGEXP regexps take the same code
        // path in `regexp_exec_internal`, which reads off various fields from this
        // struct. `regexp_exec_internal` should probably distinguish between
        // EXPERIMENTAL and IRREGEXP, and then we can get rid of all the IRREGEXP only
        // fields.
        RegExpData::set_type_tag(instance.arrow() as *mut RegExpData, RegExpDataType::EXPERIMENTAL);
        RegExpData::set_original_source(
            instance.arrow() as *mut RegExpData,
            original_source.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        RegExpData::set_escaped_source(
            instance.arrow() as *mut RegExpData,
            escaped_source.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        RegExpData::set_flags(instance.arrow() as *mut RegExpData, flags);
        IrRegExpData::clear_latin1_code(instance.arrow());
        IrRegExpData::clear_uc16_code(instance.arrow());
        IrRegExpData::clear_latin1_bytecode(instance.arrow());
        IrRegExpData::clear_uc16_bytecode(instance.arrow());
        IrRegExpData::set_capture_name_map(instance.arrow(), capture_name_map);
        IrRegExpData::set_max_register_count(instance.arrow(), JSRegExp::UNINITIALIZED_VALUE);
        IrRegExpData::set_capture_count(instance.arrow(), capture_count);
        IrRegExpData::set_ticks_until_tier_up(instance.arrow(), JSRegExp::UNINITIALIZED_VALUE);
        IrRegExpData::set_backtrack_limit(instance.arrow(), JSRegExp::UNINITIALIZED_VALUE);
        IrRegExpData::set_bit_field(instance.arrow(), IrRegExpDataBits::from_u32(0));
        RegExpData::clear_quick_check(instance.arrow() as *mut RegExpData);
        let raw_wrapper = wrapper.deref();
        RegExpData::set_wrapper(
            instance.arrow() as *mut RegExpData,
            raw_wrapper,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        ExposedTrustedObject::init_and_publish(instance.arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        RegExpDataWrapper::set_data(
            raw_wrapper.arrow(),
            <Tagged<RegExpData>>::from_tagged::<IrRegExpData>(instance),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        DirectHandle::<RegExpData>::from_direct_handle_ir_regexp_data(direct_handle_tagged::<
            Tagged<IrRegExpData>,
            IrRegExpData,
        >(instance, Self::isolate(this)))
    }

    /// Returns the value for a known global constant (a property of the global
    /// object which is neither configurable nor writable) like 'undefined'.
    /// Returns a null handle when the given name is unknown.
    pub unsafe fn global_constant_for(this: *mut Self, name: DirectHandle<Name>) -> DirectHandle<Object> {
        if Name::equals_isolate(
            Self::isolate(this),
            name,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Self>::undefined_string(
                this as *mut FactoryBase<Self>,
            )),
        ) {
            return DirectHandle::from_handle_undefined(FactoryBase::<Self>::undefined_value(
                this as *mut FactoryBase<Self>,
            ));
        }
        if Name::equals_isolate(
            Self::isolate(this),
            name,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Self>::nan_string::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
        ) {
            return DirectHandle::from_handle_heap_number(FactoryBase::<Self>::nan_value(
                this as *mut FactoryBase<Self>,
            ));
        }
        if Name::equals_isolate(
            Self::isolate(this),
            name,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Self>::infinity_string::<Isolate>(
                this as *mut FactoryBase<Self>,
            )),
        ) {
            return DirectHandle::from_handle_heap_number(FactoryBase::<Self>::infinity_value::<Isolate>(
                this as *mut FactoryBase<Self>,
            ));
        }
        DirectHandle::from_handle(Handle::<Object>::null())
    }

    /// Converts the given to_primitive hint to its string representation.
    pub unsafe fn to_primitive_hint_string(this: *mut Self, hint: ToPrimitiveHint) -> DirectHandle<String> {
        match hint {
            ToPrimitiveHint::Default => DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Self>::default_string::<Isolate>(this as *mut FactoryBase<Self>),
            ),
            ToPrimitiveHint::Number => DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Self>::number_string_2::<Isolate>(this as *mut FactoryBase<Self>),
            ),
            ToPrimitiveHint::String => DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Self>::string_string_2::<Isolate>(this as *mut FactoryBase<Self>),
            ),
        }
    }

    pub unsafe fn create_function_map(
        this: *mut Self,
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
        let map = DirectHandle::<Map>::from_handle(Self::new_contextful_map_for_current_context(
            this,
            instance_type,
            header_size.wrapping_add(inobject_properties_count.wrapping_mul(TAGGED_SIZE)),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            inobject_properties_count,
            AllocationType::Map,
        ));
        let raw_map = map.deref();
        Map::set_is_constructor(raw_map.arrow(), has_prototype);
        Map::set_is_callable(raw_map.arrow(), true);
        let mut empty_function = DirectHandle::<JSFunction>::new();
        if maybe_empty_function.to_handle(&raw mut empty_function) {
            // Temporarily set constructor to empty function to calm down map verifier.
            Map::set_constructor(
                map.arrow().arrow().arrow(),
                TaggedObject::from_tagged_impl(empty_function.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            Map::set_prototype_isolate(
                Self::isolate(this),
                map,
                DirectHandleNullJSPrototype::from_direct_handle_js_function(empty_function),
                true,
            );
        } else {
            // |maybe_empty_function| is allowed to be empty only during empty function
            // creation.
        }
        //
        // Setup descriptors array.
        //
        Map::ensure_descriptor_slack(Self::isolate(this), map, descriptors_count);
        let ro_attribs = DONT_ENUM | DONT_DELETE | READ_ONLY;
        let rw_attribs = DONT_ENUM | DONT_DELETE;
        let roc_attribs = DONT_ENUM | READ_ONLY;
        let mut field_index: i32 = 0;
        const { assert!(JSFunctionOrBoundFunctionOrWrappedFunction::LENGTH_DESCRIPTOR_INDEX == 0) };
        // Add length accessor.
        let mut d = Descriptor::accessor_constant(
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Self>::length_string(
                this as *mut FactoryBase<Self>,
            )),
            DirectHandle::<Object>::from_handle_accessor_info(Self::function_length_accessor(this)),
            roc_attribs,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        const { assert!(JSFunctionOrBoundFunctionOrWrappedFunction::NAME_DESCRIPTOR_INDEX == 1) };
        if is_function_mode_with_name(function_mode) {
            // Add name field.
            let name = DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Self>::name_string(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Self>,
            ));
            let mut d = Descriptor::data_field_isolate(
                Self::isolate(this),
                name,
                Map::get_in_object_property_offset(map.arrow().arrow().arrow(), field_index),
                roc_attribs,
                Representation::tagged(),
                true,
            );
            field_index = field_index.wrapping_add(1);
            Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        } else {
            // Add name accessor.
            let mut d = Descriptor::accessor_constant(
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Self>::name_string(
                    this as *mut FactoryBase<Self>,
                )),
                DirectHandle::<Object>::from_handle_accessor_info(Self::function_name_accessor(this)),
                roc_attribs,
            );
            Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        }
        if is_function_mode_with_prototype(function_mode) {
            // Add prototype accessor.
            let attribs: PropertyAttributes =
                if is_function_mode_with_writable_prototype(function_mode) { rw_attribs } else { ro_attribs };
            let mut d = Descriptor::accessor_constant(
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Self>::prototype_string(
                    this as *mut FactoryBase<Self>,
                )),
                DirectHandle::<Object>::from_handle_accessor_info(Self::function_prototype_accessor(this)),
                attribs,
            );
            Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        }
        log!(Self::isolate(this), map);
        map
    }

    pub unsafe fn create_class_function_map(
        this: *mut Self,
        empty_function: DirectHandle<JSFunction>,
    ) -> DirectHandle<Map> {
        let map = DirectHandle::<Map>::from_handle(Self::new_contextful_map_for_current_context(
            this,
            instance_types::JS_CLASS_CONSTRUCTOR_TYPE,
            JSFunctionWithPrototype::MIN_SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        let raw_map = map.deref();
        Map::set_is_constructor(raw_map.arrow(), true);
        Map::set_is_prototype_map(raw_map.arrow(), true);
        Map::set_is_callable(raw_map.arrow(), true);
        // Temporarily set constructor to empty function to calm down map verifier.
        Map::set_constructor(
            raw_map.arrow(),
            TaggedObject::from_tagged_impl(empty_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_direct_handle_js_function(empty_function),
            true,
        );
        //
        // Setup descriptors array.
        //
        Map::ensure_descriptor_slack(Self::isolate(this), map, 2);
        let ro_attribs = DONT_ENUM | DONT_DELETE | READ_ONLY;
        let roc_attribs = DONT_ENUM | READ_ONLY;
        // Add length accessor.
        let mut d = Descriptor::accessor_constant(
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Self>::length_string(
                this as *mut FactoryBase<Self>,
            )),
            DirectHandle::<Object>::from_handle_accessor_info(Self::function_length_accessor(this)),
            roc_attribs,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // Add prototype accessor.
        let mut d = Descriptor::accessor_constant(
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Self>::prototype_string(
                this as *mut FactoryBase<Self>,
            )),
            DirectHandle::<Object>::from_handle_accessor_info(Self::function_prototype_accessor(this)),
            ro_attribs,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        log!(Self::isolate(this), map);
        map
    }

    pub unsafe fn new_js_promise_without_hook(this: *mut Self) -> Handle<JSPromise> {
        let promise = cast::<Handle<JSObject>, Handle<JSPromise>, JSPromise, JSObject>(Self::new_js_object(
            this,
            DirectHandle::<JSFunction>::from_handle(Isolate::promise_function(Self::isolate(this))),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let raw = promise.deref();
        JSPromise::set_reactions_or_result(
            raw.arrow(),
            TaggedUnion::<UnionPromiseReaction, TaggedObject>::from_tagged_smi(Smi::zero()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        JSPromise::set_flags(raw.arrow(), JSPromiseFlags::new());
        // TODO(v8) remove once embedder data slots are always zero-initialized.
        init_embedder_fields(
            <Tagged<JSObject>>::from_tagged::<JSPromise>(promise.deref()),
            TaggedObject::from_tagged_impl(Smi::zero().base),
        );
        promise
    }

    /// Creates a new JSPromise and runs the PromiseHook kInit event. If `parent`
    /// is non-null it is reported as the parent promise (e.g. for promise chains
    /// created via Promise.prototype.then); otherwise the parent is undefined.
    pub unsafe fn new_js_promise(this: *mut Self, parent: DirectHandle<Object>) -> Handle<JSPromise> {
        let promise = Self::new_js_promise_without_hook(this);
        let hook_parent: DirectHandle<Object> = if parent.is_null() {
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Self>::undefined_value(
                this as *mut FactoryBase<Self>,
            ))
        } else {
            parent
        };
        Isolate::run_all_promise_hooks(
            Self::isolate(this),
            PromiseHookType::Init,
            DirectHandle::<JSPromise>::from_handle(promise),
            hook_parent,
        );
        promise
    }

    pub unsafe fn create_promise_all_resolve_element_context(
        this: *mut Self,
        capability: DirectHandle<PromiseCapability>,
    ) -> DirectHandle<Context> {
        let context = Self::new_builtin_context(
            Isolate::factory(Self::isolate(this)),
            DirectHandle::<NativeContext>::from_handle(Isolate::native_context(Self::isolate(this))),
            PromiseBuiltins::PROMISE_ALL_RESOLVE_ELEMENT_LENGTH as i32,
        );
        Context::set_no_cell(
            context.arrow().arrow().arrow(),
            PromiseBuiltins::PROMISE_ALL_RESOLVE_ELEMENT_REMAINING_SLOT as i32,
            TaggedObject::from_tagged_impl(Smi::from_int(1).base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_no_cell(
            context.arrow().arrow().arrow(),
            PromiseBuiltins::PROMISE_ALL_RESOLVE_ELEMENT_CAPABILITY_SLOT as i32,
            TaggedObject::from_tagged_impl(capability.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_no_cell(
            context.arrow().arrow().arrow(),
            PromiseBuiltins::PROMISE_ALL_RESOLVE_ELEMENT_VALUES_SLOT as i32,
            TaggedObject::from_tagged_impl(
                FactoryBase::<Self>::empty_fixed_array(this as *mut FactoryBase<Self>).deref().base.base,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        context
    }

    pub unsafe fn create_promise_resolving_functions_context(
        this: *mut Self,
        promise: DirectHandle<JSPromise>,
    ) -> DirectHandle<Context> {
        let context = Self::new_builtin_context(
            Isolate::factory(Self::isolate(this)),
            DirectHandle::<NativeContext>::from_handle(Isolate::native_context(Self::isolate(this))),
            PromiseBuiltins::PROMISE_CONTEXT_LENGTH as i32,
        );
        Context::set_no_cell(
            context.arrow().arrow().arrow(),
            PromiseBuiltins::PROMISE_IF_NOT_RESOLVED_SLOT as i32,
            TaggedObject::from_tagged_impl(promise.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_no_cell(
            context.arrow().arrow().arrow(),
            PromiseBuiltins::DEBUG_EVENT_SLOT as i32,
            TaggedObject::from_tagged_impl(
                FactoryBase::<Self>::false_value(this as *mut FactoryBase<Self>).deref().base.base,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        context
    }

    pub unsafe fn create_promise_all_resolve_element_function(
        this: *mut Self,
        context: DirectHandle<Context>,
        index: i32,
    ) -> DirectHandle<JSFunction> {
        let sfi = direct_handle_tagged::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
            Heap::promise_all_resolve_element_closure_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        );
        let function: DirectHandle<JSFunction> = {
            rt::local!(t = JSFunctionBuilder::construct(Self::isolate(this), sfi, context));
            DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(t))
        };
        JSReceiver::set_raw_properties_or_hash(
            function.arrow().arrow().arrow() as *mut JSReceiver,
            TaggedUnion::<UnionSwissNameDictionary, TaggedObject>::from_tagged_smi(Smi::from_int(index)),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        function
    }

    pub unsafe fn create_promise_capability_object(
        this: *mut Self,
        mut promise: DirectHandle<JSPromise>,
        mut resolve: DirectHandle<JSFunction>,
        mut reject: DirectHandle<JSFunction>,
    ) -> DirectHandle<PromiseCapability> {
        FactoryBase::<Self>::make_js_function(
            this as *mut FactoryBase<Self>,
            &raw mut promise,
            &raw mut resolve,
            &raw mut reject,
        )
    }
}

pub trait CanAllocateInReadOnlySpace: Sized {
    unsafe fn can_allocate_in_read_only_space(this: *mut Self) -> bool;
}

impl Factory {
    pub unsafe fn can_allocate_in_read_only_space(this: *mut Self) -> bool {
        HeapAllocator::can_allocate_in_read_only_space(Self::allocator(this))
    }
}

impl CanAllocateInReadOnlySpace for Factory {
    #[inline(always)]
    unsafe fn can_allocate_in_read_only_space(this: *mut Self) -> bool {
        Factory::can_allocate_in_read_only_space(this)
    }
}

impl Factory {
    pub unsafe fn empty_string_root_is_initialized(this: *mut Self) -> bool {
        *RootsTable::index_mut(Isolate::roots_table(Self::isolate(this)), RootIndex::kempty_string) != NULL_ADDRESS
    }
}

pub trait AllocationTypeForInPlaceInternalizableString: Sized {
    unsafe fn allocation_type_for_in_place_internalizable_string(this: *mut Self) -> AllocationType;
}

impl Factory {
    pub unsafe fn allocation_type_for_in_place_internalizable_string(this: *mut Self) -> AllocationType {
        Heap::allocation_type_for_in_place_internalizable_strings(Isolate::heap(Self::isolate(this)))
    }
}

impl AllocationTypeForInPlaceInternalizableString for Factory {
    #[inline(always)]
    unsafe fn allocation_type_for_in_place_internalizable_string(this: *mut Self) -> AllocationType {
        Factory::allocation_type_for_in_place_internalizable_string(this)
    }
}

impl Factory {
    /// For testing only. Creates a sloppy function without code.
    pub unsafe fn new_function_for_testing(this: *mut Self, name: DirectHandle<String>) -> Handle<JSFunction> {
        let info = DirectHandle::<SharedFunctionInfo>::from_handle(Self::new_shared_function_info_for_builtin(
            this,
            MaybeDirectHandle::<String>::from_direct_handle(name),
            builtin::Illegal,
            0,
            DONT_ADAPT,
            FunctionKind::NormalFunction,
        ));
        SharedFunctionInfo::set_language_mode(info.arrow().arrow().arrow(), LanguageMode::Sloppy);
        {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    Self::isolate(this),
                    info,
                    DirectHandle::<Context>::from_handle_native_context(Isolate::native_context(Self::isolate(this)))
                )
            );
            JSFunctionBuilder::build(t)
        }
    }
}

#[inline]
pub unsafe fn initialize_template(that: Tagged<TemplateInfo>, is_cacheable: bool) {
    TemplateInfo::set_template_info_flags(that.arrow(), TemplateInfoFlags::new(0));
    TemplateInfo::set_serial_number(that.arrow(), TemplateInfo::UNINITIALIZED_SERIAL_NUMBER as u32);
    TemplateInfo::set_is_cacheable(that.arrow(), is_cacheable);
}

#[inline]
pub unsafe fn initialize_template_with_properties(
    that: Tagged<TemplateInfoWithProperties>,
    roots: ReadOnlyRoots,
    is_cacheable: bool,
) {
    initialize_template(<Tagged<TemplateInfo>>::from_tagged::<TemplateInfoWithProperties>(that), is_cacheable);
    TemplateInfoWithProperties::set_number_of_properties(that.arrow(), 0);
    TemplateInfoWithProperties::set_property_list(
        that.arrow(),
        TaggedArrayListUnion::from_tagged_read_only::<Undefined>(roots.undefined_value()),
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    TemplateInfoWithProperties::set_property_accessors(
        that.arrow(),
        TaggedArrayListUnion::from_tagged_read_only::<Undefined>(roots.undefined_value()),
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
}

impl Factory {
    pub unsafe fn new_function_template_info(
        this: *mut Self,
        length: i32,
        do_not_cache: bool,
    ) -> DirectHandle<FunctionTemplateInfo> {
        let obj = cast::<TaggedHeapObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, HeapObject>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                size_of::<FunctionTemplateInfo>() as i32,
                AllocationType::Old,
                <Tagged<Map>>::from_tagged_read_only(Self::read_only_roots(this).function_template_info_map()),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        // Disallow GC until all fields of obj have acceptable types.
        let raw = obj;
        let roots = ReadOnlyRoots::from_isolate(Self::isolate(this));
        initialize_template_with_properties(
            <Tagged<TemplateInfoWithProperties>>::from_tagged::<FunctionTemplateInfo>(raw),
            roots,
            !do_not_cache,
        );
        FunctionTemplateInfo::set_class_name(
            raw.arrow(),
            TaggedStringUnion::from_tagged_read_only::<Undefined>(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_interface_name(
            raw.arrow(),
            TaggedStringUnion::from_tagged_read_only::<Undefined>(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_signature(
            raw.arrow(),
            TaggedFunctionTemplateInfoUndefined::from_tagged_read_only::<Undefined>(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_rare_data(
            raw.arrow(),
            TaggedFunctionTemplateRareData::from_tagged_read_only::<Undefined>(roots.undefined_value()),
            RELEASE_STORE,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_shared_function_info(
            raw.arrow(),
            TaggedSharedFunctionInfoUndefined::from_tagged_read_only::<Undefined>(roots.undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_cached_property_name(
            raw.arrow(),
            TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_flag(raw.arrow(), FunctionTemplateInfoFlags::new(0), RELAXED_STORE);
        FunctionTemplateInfo::set_undetectable(raw.arrow(), false);
        FunctionTemplateInfo::set_needs_access_check(raw.arrow(), false);
        FunctionTemplateInfo::set_accept_any_receiver(raw.arrow(), true);
        FunctionTemplateInfo::set_exception_context(raw.arrow(), ExceptionContext::Unknown as u32);
        FunctionTemplateInfo::set_length(raw.arrow(), length as i16);
        FunctionTemplateInfo::set_instance_type(raw.arrow(), 0);
        FunctionTemplateInfo::init_callback(
            raw.arrow(),
            IsolateForSandbox::new::<Isolate>(Self::isolate(this)),
            NULL_ADDRESS,
        );
        FunctionTemplateInfo::set_callback_data(
            raw.arrow(),
            TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
            RELEASE_STORE,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        direct_handle_tagged::<Tagged<FunctionTemplateInfo>, FunctionTemplateInfo>(obj, Self::isolate(this))
    }

    pub unsafe fn new_object_template_info(
        this: *mut Self,
        constructor: DirectHandle<FunctionTemplateInfo>,
        do_not_cache: bool,
    ) -> DirectHandle<ObjectTemplateInfo> {
        let obj = cast::<TaggedHeapObject, Tagged<ObjectTemplateInfo>, ObjectTemplateInfo, HeapObject>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                size_of::<ObjectTemplateInfo>() as i32,
                AllocationType::Old,
                <Tagged<Map>>::from_tagged_read_only(Self::read_only_roots(this).object_template_info_map()),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        // Disallow GC until all fields of obj have acceptable types.
        let raw = obj;
        let roots = ReadOnlyRoots::from_isolate(Self::isolate(this));
        initialize_template_with_properties(
            <Tagged<TemplateInfoWithProperties>>::from_tagged::<ObjectTemplateInfo>(raw),
            roots,
            !do_not_cache,
        );
        if constructor.is_null() {
            ObjectTemplateInfo::set_constructor(
                raw.arrow(),
                TaggedFunctionTemplateInfoUndefined::from_tagged_read_only::<Undefined>(roots.undefined_value()),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        } else {
            ObjectTemplateInfo::set_constructor(
                raw.arrow(),
                TaggedFunctionTemplateInfoUndefined::from_tagged::<FunctionTemplateInfo>(constructor.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        ObjectTemplateInfo::set_data(raw.arrow(), ObjectTemplateInfoFlags::new(0));
        direct_handle_tagged::<Tagged<ObjectTemplateInfo>, ObjectTemplateInfo>(obj, Self::isolate(this))
    }

    pub unsafe fn new_dictionary_template_info(
        this: *mut Self,
        property_names: DirectHandle<FixedArray>,
    ) -> DirectHandle<DictionaryTemplateInfo> {
        let map = DirectHandle::<Map>::from_handle(FactoryBase::<Self>::dictionary_template_info_map::<Isolate>(
            this as *mut FactoryBase<Self>,
        ));
        let obj = cast::<TaggedHeapObject, Tagged<DictionaryTemplateInfo>, DictionaryTemplateInfo, HeapObject>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                size_of::<DictionaryTemplateInfo>() as i32,
                AllocationType::Old,
                map.deref(),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        initialize_template(<Tagged<TemplateInfo>>::from_tagged::<DictionaryTemplateInfo>(obj), true);
        DictionaryTemplateInfo::set_property_names(
            obj.arrow(),
            property_names.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        direct_handle_tagged::<Tagged<DictionaryTemplateInfo>, DictionaryTemplateInfo>(obj, Self::isolate(this))
    }

    pub unsafe fn new_trusted_foreign(this: *mut Self, addr: usize) -> Handle<TrustedForeign> {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        const { assert!(size_of::<TrustedForeign>() <= MAX_REGULAR_HEAP_OBJECT_SIZE as usize) };
        let map = FactoryBase::<Self>::trusted_foreign_map::<Isolate>(this as *mut FactoryBase<Self>).deref();
        let foreign = trusted_cast::<TaggedHeapObject, Tagged<TrustedForeign>, TrustedForeign, HeapObject>(
            FactoryBase::<Self>::allocate_raw_with_immortal_map(
                this as *mut FactoryBase<Self>,
                Map::instance_size(map.arrow()),
                AllocationType::Trusted,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        TrustedForeign::set_foreign_address(foreign.arrow(), addr);
        handle::<Tagged<TrustedForeign>, TrustedForeign>(foreign, Self::isolate(this))
    }
}

impl JSFunctionBuilder {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        sfi: DirectHandle<SharedFunctionInfo>,
        context: DirectHandle<Context>,
    ) {
        (*this).isolate = isolate;
        (*this).sfi = sfi;
        (*this).context = context;
        (*this).maybe_map = MaybeDirectHandle::<Map>::new();
        (*this).maybe_feedback_cell = MaybeDirectHandle::<FeedbackCell>::new();
        (*this).maybe_code = MaybeDirectHandle::<Code>::new();
        (*this).allocation_type = AllocationType::Old;
    }

    pub unsafe fn build(this: *mut Self) -> Handle<JSFunction> {
        let mut code = DirectHandle::<Code>::new();
        if !(*this).maybe_code.to_handle(&raw mut code) {
            code = direct_handle_tagged::<Tagged<Code>, Code>(
                SharedFunctionInfo::get_code((*this).sfi.arrow().arrow().arrow(), (*this).isolate),
                (*this).isolate,
            );
        }
        // Retain the code across the call to build_raw, because it allocates and can
        // trigger code to be flushed. Otherwise the SFI's compiled state and the
        // function's compiled state can diverge, and the call to post_instantiation
        // below can fail to initialize the feedback vector.
        let mut is_compiled_scope =
            SharedFunctionInfo::is_compiled_scope_isolate((*this).sfi.arrow().arrow().arrow(), (*this).isolate);
        let result = Self::build_raw(this, code);
        if matches!(Code::kind(code.arrow().arrow().arrow()), CodeKind::BASELINE) {
            JSFunction::ensure_feedback_vector(
                (*this).isolate,
                DirectHandle::<JSFunction>::from_handle(result),
                &raw mut is_compiled_scope,
            );
        }
        Compiler::post_instantiation(
            (*this).isolate,
            DirectHandle::<JSFunction>::from_handle(result),
            &raw mut is_compiled_scope,
        );
        result
    }

    pub unsafe fn build_raw(this: *mut Self, code: DirectHandle<Code>) -> Handle<JSFunction> {
        let isolate = (*this).isolate;
        let factory = Isolate::factory((*this).isolate);
        let mut map = DirectHandle::<Map>::new();
        if !(*this).maybe_map.to_handle(&raw mut map) {
            // No specific map requested, use the default.
            map = direct_handle_tagged::<Tagged<Map>, Map>(
                cast::<TaggedObject, Tagged<Map>, Map, Object>(Context::get_no_cell(
                    Context::native_context((*this).context.arrow().arrow().arrow()).arrow() as *mut Context,
                    SharedFunctionInfo::function_map_index((*this).sfi.arrow().arrow().arrow()),
                )),
                (*this).isolate,
            );
        }
        let mut many_closures_cell = false;
        // Allocation.
        let function = cast::<TaggedHeapObject, Tagged<JSFunction>, JSFunction, HeapObject>(Factory::make(
            factory,
            map,
            (*this).allocation_type,
        ));
        // Transition the feedback cell after allocating the JSFunction. This is so
        // that the leap-tiering-relevant one-to-many feedback cell mutation below
        // happens atomically with the closure count increase here, without the
        // object verifier potentially observing a many-closures cell with context
        // specialised code.
        let mut feedback_cell = DirectHandle::<FeedbackCell>::new();
        let mut cell_transition = ClosureCountTransition::NoneToOne;
        if (*this).maybe_feedback_cell.to_handle(&raw mut feedback_cell) {
            // Track the newly-created closure.
            cell_transition =
                FeedbackCell::increment_closure_count(feedback_cell.arrow().arrow().arrow(), (*this).isolate);
        } else {
            // Fall back to the many_closures_cell.
            feedback_cell =
                DirectHandle::<FeedbackCell>::from_handle(FactoryBase::<Factory>::many_closures_cell::<Isolate>(
                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                ));
            cell_transition = ClosureCountTransition::Many;
            many_closures_cell = true;
        }
        let mode: WriteBarrierMode = if matches!((*this).allocation_type, AllocationType::Young) {
            WriteBarrierMode::SKIP_WRITE_BARRIER
        } else {
            WriteBarrierMode::UPDATE_WRITE_BARRIER
        };
        // Header initialization.
        JSReceiver::initialize_properties(function.arrow() as *mut JSReceiver, isolate);
        JSObject::initialize_elements(function.arrow() as *mut JSObject);
        JSFunction::set_shared(function.arrow(), (*this).sfi.deref(), mode);
        JSFunction::set_context_release_store_tag(function.arrow(), (*this).context.deref(), RELEASE_STORE, mode);
        JSFunction::set_raw_feedback_cell(function.arrow(), feedback_cell.deref(), mode);
        if !many_closures_cell {
            // TODO(olivf, 42204201): Here we are explicitly not updating (only
            // potentially initializing) the code. Worst case the dispatch handle
            // still contains bytecode or compile_lazy and we'll tier on the next call.
            // Otoh, if we would update_code we would risk tiering down already
            // existing closures with optimized code installed.
            let dispatch_handle = FeedbackCell::dispatch_handle(feedback_cell.arrow().arrow().arrow());
            let jdt = Isolate::js_dispatch_table((*this).isolate);
            let old_code = JSDispatchTable::get_code(jdt, dispatch_handle);
            // TODO(olivf): We should go through the cases where this is still
            // needed and maybe find some alternative to initialize it correctly
            // from the beginning.
            if Code::is_builtin(old_code.arrow()) {
                JSDispatchTable::set_code_keep_tiering_request(
                    jdt,
                    dispatch_handle,
                    code.deref(),
                    function.base,
                    isolate,
                    mode,
                );
                JSFunction::set_dispatch_handle(function.arrow(), dispatch_handle, mode);
            } else {
                // On a transition of a feedback cell from one closure to many, make
                // sure that the code on the feedback cell isn't native context
                // specialized, and if it was, eagerly re-optimize.
                if matches!(cell_transition, ClosureCountTransition::OneToMany)
                    && Code::is_context_specialized(old_code.arrow())
                {
                    JSDispatchTable::set_code_keep_tiering_request(
                        jdt,
                        dispatch_handle,
                        code.deref(),
                        function.base,
                        isolate,
                        mode,
                    );
                    JSFunction::set_dispatch_handle(function.arrow(), dispatch_handle, mode);
                    if !Code::marked_for_deoptimization(old_code.arrow()) {
                        JSFunction::request_optimization(
                            function.arrow(),
                            isolate,
                            Code::kind(old_code.arrow()),
                            ConcurrencyMode::Concurrent,
                        );
                    }
                } else {
                    JSFunction::set_dispatch_handle(function.arrow(), dispatch_handle, mode);
                }
            }
        }
        let header_size: i32;
        if JSFunction::has_prototype_slot(function.arrow()) {
            header_size = JSFunctionWithPrototype::HEADER_SIZE;
            JSFunction::set_prototype_or_initial_map(
                function.arrow(),
                <TaggedUnion<UnionMapTheHole>>::from_tagged_read_only::<TheHole>(
                    ReadOnlyRoots::from_isolate(isolate).the_hole_value(),
                ),
                RELEASE_STORE,
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        } else {
            header_size = JSFunctionWithoutPrototype::HEADER_SIZE;
        }
        // Potentially body initialization.
        Factory::initialize_js_object_body(
            factory,
            <Tagged<JSObject>>::from_tagged::<JSFunction>(function),
            map.deref(),
            header_size,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        let function_handle = handle::<Tagged<JSFunction>, JSFunction>(function, (*this).isolate);
        // If the FeedbackCell doesn't have a dispatch handle, we need to allocate a
        // dispatch entry now. This should only be the case for functions using the
        // generic many_closures_cell (for example builtin functions), and only for
        // functions using certain kinds of code.
        if many_closures_cell {
            // We currently only expect to see these kinds of Code here. For BASELINE
            // code, we will allocate a FeedbackCell after building the JSFunction. See
            // JSFunctionBuilder::Build.
            // TODO(saelo): in the future, we probably want to use
            // code->parameter_count() here instead, but not all Code objects know
            // their parameter count yet.
            JSFunction::clear_dispatch_handle(function_handle.arrow().arrow());
            JSFunction::allocate_dispatch_handle(
                DirectHandle::<JSFunction>::from_handle(function_handle),
                isolate,
                SharedFunctionInfo::internal_formal_parameter_count_with_receiver((*this).sfi.arrow().arrow().arrow()),
                code,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        function_handle
    }
}

impl Factory {
    pub unsafe fn new_hash_seed_wrapper(this: *mut Self) -> Handle<HashSeedWrapper> {
        const { assert!(size_of::<HashSeedWrapper>() <= MAX_REGULAR_HEAP_OBJECT_SIZE as usize) };
        let map = <Tagged<Map>>::from_tagged_read_only(Self::read_only_roots(this).hash_seed_wrapper_map());
        let data_offset: usize = offset_of!(HashSeedWrapper, data);
        const { assert!(offset_of!(HashSeedWrapper, data) == 4 || offset_of!(HashSeedWrapper, data) == 8) };
        let alignment: AllocationAlignment =
            if data_offset == 4 { AllocationAlignment::DoubleUnaligned } else { AllocationAlignment::DoubleAligned };
        let result = FactoryBase::<Self>::allocate_raw_with_immortal_map(
            this as *mut FactoryBase<Self>,
            size_of::<HashSeedWrapper>() as i32,
            AllocationType::ReadOnly,
            map,
            alignment,
            AllocationHint::new(),
        );
        handle::<Tagged<HashSeedWrapper>, HashSeedWrapper>(
            cast::<TaggedHeapObject, Tagged<HashSeedWrapper>, HashSeedWrapper, HeapObject>(result),
            Self::isolate(this),
        )
    }

    pub unsafe fn new_js_dispatch_handle(
        this: *mut Self,
        parameter_count: u16,
        code: DirectHandle<Code>,
        space: *mut ExternalEntityTableSpace<JSDispatchEntry, 536870912>,
    ) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        let gc_interval = Heap::dispatch_table_gc_interval(Isolate::heap(Self::isolate(this)));
        if gc_interval > 0 {
            if Heap::increment_dispatch_table_allocations(Isolate::heap(Self::isolate(this))) % gc_interval == 0 {
                Heap::collect_all_garbage(
                    Isolate::heap(Self::isolate(this)),
                    <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::NoFlags),
                    GarbageCollectionReason::Testing,
                    NO_GC_CALLBACK_FLAGS,
                    StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
                );
            }
        }
        FactoryBase::<Self>::new_js_dispatch_handle(this as *mut FactoryBase<Self>, parameter_count, code, space)
    }
}
