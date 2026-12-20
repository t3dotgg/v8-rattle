// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/factory-base-inl.h, src/heap/factory-base.cc, src/heap/factory-base.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_maybe::NULL_MAYBE;
use crate::lib::math::isnan_f64;
use crate::lib::optional::{OptionalJSDispatchHandle, OptionalMoveBaseSharedObjectConditionalSafePublishGuard, optional_2};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::opaque::{AdaptArgumentsTag, JSDispatchHandleAliasTag};
use crate::src::api::api::Call;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::ast_source_ranges::SourceRange;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{fatal_no_security_impact, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::strings::UC16_SIZE;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::base::vector::{ConstVector, Vector, one_byte_vector, one_byte_vector_with_length};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationAlignment, AllocationHint, AllocationType, DONT_ADAPT, GarbageCollectionReason,
    MAX_REGULAR_HEAP_OBJECT_SIZE, NULL_JS_DISPATCH_HANDLE, PREALLOCATED_NUMBER_STRING_TABLE_SIZE, PtrComprCageBase,
    RELAXED_STORE, RELEASE_STORE, ScriptEventType, WasmCodePointer, js_parameter_count,
};
use crate::src::common::ptr_compr::{MainCage, New};
use crate::src::copies::base::logging::cmp_ge_impl_u32_i32;
use crate::src::execution::isolate;
use crate::src::execution::isolate::{
    ForSandbox, GetAndIncNextUniqueSfiId, StringTable, throw_new_error_3, throw_new_error_4,
};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleHeapNumber, DirectHandleJSFunction, DirectHandleUndefinedString,
    DirectHandleWasmImportData, DirectHandle_2, DirectHandle_3, Handle, HandleHeapNumber, Handle_2, Handle_3,
    IndirectHandle, direct_handle_ptr, direct_handle_tagged, handle, handle_local_isolate, handle_ptr,
    handle_ptr_local_isolate, indirect_handle_with_isolate, indirect_handle_with_isolate_local_isolate,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeHandleBytecodeArray};
use crate::src::heap::heap;
use crate::src::heap::factory::{
    AllocateRaw, AllocationTypeForInPlaceInternalizableString, CanAllocateInReadOnlySpace, Factory, ProcessNewScript,
};
use crate::src::heap::heap::{
    ApiPrivateSymbolTable, ApiSymbolTable, ArgumentsIteratorAccessor, ArrayBufferDetachingProtector,
    ArrayBufferMutableProtector, ArrayFromAsyncArrayLikeOnFulfilledSharedFun,
    ArrayFromAsyncArrayLikeOnRejectedSharedFun, ArrayFromAsyncIterableOnFulfilledSharedFun,
    ArrayFromAsyncIterableOnRejectedSharedFun, ArrayIteratorProtector, ArrayLengthAccessor, ArraySpeciesProtector,
    AsyncDisposableStackOnFulfilledSharedFun, AsyncDisposableStackOnRejectedSharedFun,
    AsyncDisposeFromSyncDisposeSharedFun, AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun,
    AsyncFunctionAwaitRejectClosureSharedFun, AsyncFunctionAwaitResolveClosureSharedFun,
    AsyncGeneratorAwaitRejectClosureSharedFun, AsyncGeneratorAwaitResolveClosureSharedFun,
    AsyncGeneratorReturnClosedRejectClosureSharedFun, AsyncGeneratorReturnClosedResolveClosureSharedFun,
    AsyncGeneratorReturnResolveClosureSharedFun, AsyncGeneratorYieldWithAwaitResolveClosureSharedFun,
    AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun, AsyncIteratorValueUnwrapSharedFun,
    BasicBlockProfilingData, BoundFunctionLengthAccessor, BoundFunctionNameAccessor, BuiltinsConstantsTable,
    CachedBigintDivisor, ConstructStubCreateDeoptPcOffset, ConstructStubInvokeDeoptPcOffset, CurrentMicrotask,
    DeoptPcOffsetAfterAdaptShadowStack, DetachedContexts, EmptyProtectedFixedArray, EmptyProtectedWeakFixedArray,
    EmptyScript, EmptyTrustedByteArray, EmptyTrustedFixedArray, EmptyTrustedWeakFixedArray, EmptyWasmDispatchTable,
    ErrorStackGetterFunTemplate, ErrorStackSetterFunTemplate, FeedbackVectorsForProfilingTools, FunctionLengthAccessor,
    FunctionNameAccessor, FunctionPrototypeAccessor, FunctionsMarkedForDisabledEagerInlining,
    FunctionsMarkedForManualOptimization, Heap, InterpreterEntryReturnPcOffset, IsConcatSpreadableProtector,
    JsToWasmWrappers, LastDebuggingId, LastScriptId, LastStackTraceId, LazyClosureAccessor, LocalsBlockListCache,
    MapIteratorProtector, MaterializedObjects, MegaDomProtector, MessageListeners, ModuleNamespacePropertyAccessor,
    NextCachedBigintDivisor, NextTemplateSerialNumber, NoDateTimeConfigurationChangeProtector, NoElementsProtector,
    NoProfilingProtector, NoUndetectableObjectsProtector, NumberStringNotRegexpLikeProtector,
    PromiseAllResolveElementClosureSharedFun, PromiseAllSettledRejectElementClosureSharedFun,
    PromiseAllSettledResolveElementClosureSharedFun, PromiseAnyRejectElementClosureSharedFun,
    PromiseCapabilityDefaultRejectSharedFun, PromiseCapabilityDefaultResolveSharedFun, PromiseCatchFinallySharedFun,
    PromiseGetCapabilitiesExecutorSharedFun, PromiseHookProtector, PromiseResolveProtector, PromiseSpeciesProtector,
    PromiseThenFinallySharedFun, PromiseThenProtector, PromiseThrowerFinallySharedFun,
    PromiseValueThunkFinallySharedFun, ProxyRevokeSharedFun, PublicSymbolTable, RegexpMatchGlobalAtomCache,
    RegexpMultipleCache, RegexpSpeciesProtector, RegexpSplitCache, ScriptList, SerializedGlobalProxySizes,
    SerializedObjects, SetIteratorProtector, ShadowRealmImportValueFulfilledSharedFun, SharedWasmMemories,
    SourceTextModuleExecuteAsyncModuleFulfilledSfi, SourceTextModuleExecuteAsyncModuleRejectedSfi,
    StringIteratorProtector, StringLengthAccessor, StringLengthProtector, StringSplitCache,
    StringWrapperToPrimitiveProtector, TypedArraySpeciesProtector, ValueUnavailableAccessor, WasmCanonicalRtts,
    WasmSharedCanonicalRtts, WeakRefsKeepDuringJob, WrappedFunctionLengthAccessor, WrappedFunctionNameAccessor,
};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::marking_progress_tracker::MarkingProgressTracker;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::numbers::conversions::{
    double_to_smi_integer, double_to_string_view, fast_i2_d, fast_ui2_d, int_to_string_view,
};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::{arguments, debug_objects, fixed_array, literal_objects, script, string_table};
use crate::src::objects::api_callbacks::{AccessorInfo, Construct, InterceptorInfo};
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::bigint::{BigInt, BigIntBase, FreshlyAllocatedBigInt};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::call_site_info::CallSiteInfo;
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::code_kind::{
    CodeKind, code_kind_may_lack_source_position_table, code_kind_uses_bytecode_offset_table,
    code_kind_uses_bytecode_or_interpreter_data, code_kind_uses_deoptimization_data,
};
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::contexts::{Context, ContextCell};
use crate::src::objects::debug_objects::{Construct_2, Construct_3, CoverageInfo, ErrorStackData, StackTraceInfo};
use crate::src::objects::deoptimization_data::{
    DeoptimizationData, DeoptimizationFrameTranslation, DeoptimizationLiteralArray,
};
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{NameDictionary, NumberDictionary};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata};
use crate::src::objects::fixed_array::{
    Allocate, ArrayList, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase,
    TaggedArrayBaseProtectedFixedArray, TaggedArrayBaseProtectedWeakFixedArray, TaggedArrayBaseSloppyArgumentsElements,
    TaggedArrayBaseTrustedWeakFixedArray, TrustedFixedArray, TrustedWeakFixedArray, WeakArrayList, WeakFixedArray,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray, TrustedByteArray};
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::RegisteredSymbolTable;
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, is_exposed_trusted_object, is_thin_string_heap_object_with_acquire_load_tag,
};
use crate::src::objects::hole::{
    ArgumentsMarker, BasicBlockCountersMarker, ExceptionHole, HashTableHole, OptimizedOut, PromiseHole,
    PropertyCellHole, SelfReferenceMarker, StaleRegister, TdzHole, TerminationException, TheHole, UninitializedHole,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_regexp::{RegExpData, RegExpDataWrapper};
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ClassBoilerplate, ObjectBoilerplateDescription, RegExpBoilerplateDescription,
};
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, SharedObjectConditionalSafePublishGuard, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::promise::{PromiseCapability, PromiseResolveThenableJobTask};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{
    CreateAndSetUncompiledData, PreparseData, SharedFunctionInfo, SharedFunctionInfoWrapper, UncompiledData,
    UncompiledDataWithPreparseData, UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseData,
    UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{SourceTextModuleInfo, SourceTextModuleInfoEntry};
use crate::src::objects::string::{
    ClearPaddingDestructively, ConsString, EqualityType, ExternalOneByteString, InternalizedString, IsEqualTo,
    SeqOneByteString, SeqTwoByteString, SequentialStringKeyVtable, SharedStringAccessGuardIfNeeded, SizeFor, String,
    ThinString,
};
use crate::src::objects::string_table::LookupKey;
use crate::src::objects::struct_::{AccessorPair, ClassPositions, ForInEnumeratorHolder};
use crate::src::objects::swiss_name_dictionary::{Initialize, SwissNameDictionary};
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedFixedArrayUnionNumberDictionary, TaggedHeapObject, TaggedJSFunctionSmi, TaggedJSReceiver,
    TaggedMaybeObject, TaggedObject, TaggedSmi, TaggedStringUnion, TaggedUnion,
};
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::objects::templates::{FunctionTemplateInfo, FunctionTemplateRareData};
use crate::src::objects::trusted_object::{ExposedTrustedObject, InitAndPublish, InitDontPublish};
use crate::src::objects::union::{
    Union, UnionBytecodeArray, UnionFixedArraySmiHeapNumber, UnionHeapNumberBigInt, UnionHeapNumberFixedArray,
    UnionHeapObject, UnionStringSmi,
};
use crate::src::roots::roots;
use crate::src::roots::roots::RootsTable;
use crate::src::sandbox::external_entity_table::ExternalEntityTableSpace;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::{JSDispatchEntry, JSDispatchTable};
use crate::src::strings::string_hasher::StringHasher;
use crate::src::strings::unicode::Latin1;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::memcopy::{copy_bytes, copy_chars_u16_u8, copy_chars_u8_u8, mem_copy};
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_objects::{
    WasmDispatchTable, WasmImportData, WasmInternalFunction, WasmNull, WasmTrustedInstanceData,
};
use crate::src::zone::zone_containers::ZoneVector;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NumberCacheMode {
    Ignore,
    SetOnly,
    Both,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewCodeOptions {
    pub kind: CodeKind,
    pub builtin: Builtin,
    pub is_context_specialized: bool,
    pub is_turbofanned: bool,
    pub parameter_count: u16,
    pub instruction_size: i32,
    pub metadata_size: i32,
    pub inlined_bytecode_size: u32,
    pub osr_offset: BytecodeOffset,
    pub handler_table_offset: i32,
    pub constant_pool_offset: i32,
    pub code_comments_offset: i32,
    pub jump_table_info_offset: i32,
    pub unwinding_info_offset: i32,
    pub bytecode_or_interpreter_data: MaybeHandleBytecodeArray,
    pub deoptimization_data: MaybeHandle<DeoptimizationData>,
    pub bytecode_offset_table: MaybeHandle<TrustedByteArray>,
    pub source_position_table: MaybeHandle<TrustedByteArray>,
    /// Either instruction_stream is set and instruction_start is NULL_ADDRESS, or
    /// instruction_stream is empty and instruction_start a valid target.
    pub instruction_stream: MaybeHandle<InstructionStream>,
    pub instruction_start: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryBase<Impl> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Impl>,
}

impl FactoryBase<Factory> {
    #[inline]
    pub unsafe fn internalize_string(
        this: *mut Self,
        str_: basic_string_view<i8, CharTraitsI8>,
    ) -> Handle<InternalizedString> {
        Self::internalize_string_u8::<isolate::Isolate>(this, one_byte_vector_with_length(str_.data(), str_.size()))
    }

    #[inline]
    pub unsafe fn new_cons_string_string(
        this: *mut Self,
        left: Handle<String>,
        right: Handle<InternalizedString>,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        Self::new_cons_string_left_handle(
            this,
            left,
            Handle::<String>::from_handle::<InternalizedString>(right),
            allocation,
        )
    }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut isolate::Isolate { Factory::isolate(Self::impl_(this)) }

    #[inline]
    pub unsafe fn read_only_roots(this: *mut Self) -> roots::ReadOnlyRoots {
        Factory::read_only_roots(Self::impl_(this))
    }

    #[inline]
    pub unsafe fn calendar_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::calendar_string(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn call_site_info_symbol(this: *mut Self) -> Handle<Symbol> {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::call_site_info_symbol(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn case_first_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::case_first_string(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn collation_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::collation_string(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn constructor_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::constructor_string(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_enum_cache(this: *mut Self) -> Handle<EnumCache> {
        Handle::<EnumCache>::from_handle::<ReadOnly<EnumCache>>(RootsTable::empty_enum_cache(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_fixed_array(this: *mut Self) -> Handle<FixedArray> {
        Handle::<FixedArray>::from_handle::<ReadOnly<FixedArray>>(RootsTable::empty_fixed_array(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::empty_string(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn false_value(this: *mut Self) -> Handle<False> {
        Handle::<False>::from_handle::<ReadOnly<False>>(RootsTable::false_value(isolate::Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn first_day_of_week_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::first_day_of_week_string(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn fixed_array_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::fixed_array_map(isolate::Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn get_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::get_string(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn heap_number_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::heap_number_map(isolate::Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn hour_cycle_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::hour_cycle_string(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn iterator_symbol(this: *mut Self) -> Handle<Symbol> {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::iterator_symbol(isolate::Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn length_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::length_string(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn name_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::name_string(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn nan_value(this: *mut Self) -> Handle<HeapNumber> {
        Handle::<HeapNumber>::from_handle::<ReadOnly<HeapNumber>>(RootsTable::nan_value(isolate::Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn null_value(this: *mut Self) -> Handle<Null> {
        Handle::<Null>::from_handle::<ReadOnly<Null>>(RootsTable::null_value(isolate::Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn numbering_system_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::numbering_system_string(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn numeric_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::numeric_string(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn prototype_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::prototype_string(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn set_string_2(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::set_string_2(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn smallest_unit_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::smallest_unit_string(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn the_hole_value(this: *mut Self) -> Handle<TheHole> {
        Handle::<TheHole>::from_handle::<ReadOnly<TheHole>>(RootsTable::the_hole_value(isolate::Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn to_string_tag_symbol(this: *mut Self) -> Handle<Symbol> {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::to_string_tag_symbol(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn true_value(this: *mut Self) -> Handle<True> {
        Handle::<True>::from_handle::<ReadOnly<True>>(RootsTable::true_value(isolate::Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn undefined_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::undefined_string(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn undefined_value(this: *mut Self) -> Handle<Undefined> {
        Handle::<Undefined>::from_handle::<ReadOnly<Undefined>>(RootsTable::undefined_value(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uninitialized_value(this: *mut Self) -> Handle<UninitializedHole> {
        Handle::<UninitializedHole>::from_handle::<ReadOnly<UninitializedHole>>(RootsTable::uninitialized_value(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn unit_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::unit_string(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn value_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::value_string(
            isolate::Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_null(this: *mut Self) -> Handle<WasmNull> {
        Handle::<WasmNull>::from_handle::<ReadOnly<WasmNull>>(RootsTable::wasm_null(isolate::Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    /// Converts the given boolean condition to JavaScript boolean value.
    #[inline]
    pub unsafe fn to_boolean(this: *mut Self, value: bool) -> Handle<Boolean> {
        if value {
            cast::<Handle<True>, Handle<Boolean>, Boolean, True>(Self::true_value(Self::impl_(this) as *mut Self))
        } else {
            cast::<Handle<False>, Handle<Boolean>, Boolean, False>(Self::false_value(Self::impl_(this) as *mut Self))
        }
    }

    #[inline]
    pub unsafe fn make_with_allocation_code(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle<UnionHeapNumberBigInt>,
        args_3: *mut DirectHandleJSFunction,
        args_4: *mut DirectHandle<UnionBytecodeArray>,
        args_5: *mut i32,
        args_6: *mut i32,
    ) -> DirectHandle<CallSiteInfo> {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<CallSiteInfo>() as i32,
            allocation,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result = HeapObject::operator_new(size_of::<CallSiteInfo>(), &raw const witness) as *mut CallSiteInfo;
        CallSiteInfo::construct(
            result,
            &raw const witness,
            unwrap_allocation_arg_direct_handle_ref_2::<UnionHeapNumberBigInt>(*args),
            TaggedJSFunctionSmi::from_tagged_union_2::<Union<Smi, JSFunction>>(
                unwrap_allocation_arg_direct_handle_ref_2::<Union<Smi, JSFunction>>(*args_3),
            ),
            unwrap_allocation_arg_2::<UnionBytecodeArray>(*args_4),
            *unwrap_allocation_arg::<i32>(args_5),
            *unwrap_allocation_arg::<i32>(args_6),
        );
        direct_handle_ptr::<CallSiteInfo>(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn make_with_allocation_factory(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle<UnionHeapNumberFixedArray>,
        args_3: *mut DirectHandle<StackTraceInfo>,
    ) -> DirectHandle<ErrorStackData> {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<ErrorStackData>() as i32,
            allocation,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result = HeapObject::operator_new(size_of::<ErrorStackData>(), &raw const witness) as *mut ErrorStackData;
        ErrorStackData::construct(
            result,
            &raw const witness,
            TaggedUnion::<UnionFixedArraySmiHeapNumber, TaggedObject>::from_tagged_union_2::<UnionHeapNumberFixedArray>(
                unwrap_allocation_arg_direct_handle_ref_2::<UnionHeapNumberFixedArray>(*args),
            ),
            unwrap_allocation_arg_direct_handle_ref::<StackTraceInfo>(*args_3),
        );
        direct_handle_ptr::<ErrorStackData>(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn make_with_allocation_smi(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle<Map>,
        args_3: *mut DirectHandle<FixedArray>,
        args_4: *mut TaggedSmi,
        args_5: *mut TaggedSmi,
    ) -> DirectHandle<ForInEnumeratorHolder> {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<ForInEnumeratorHolder>() as i32,
            allocation,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result = HeapObject::operator_new(size_of::<ForInEnumeratorHolder>(), &raw const witness)
            as *mut ForInEnumeratorHolder;
        ForInEnumeratorHolder::construct(
            result,
            &raw const witness,
            unwrap_allocation_arg_direct_handle_ref::<Map>(*args),
            unwrap_allocation_arg_direct_handle_ref::<FixedArray>(*args_3),
            *unwrap_allocation_arg::<TaggedSmi>(args_4),
            *unwrap_allocation_arg::<TaggedSmi>(args_5),
        );
        direct_handle_ptr::<ForInEnumeratorHolder>(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn make_with_allocation_js_function(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle<JSPromise>,
        args_3: *mut DirectHandle<JSFunction>,
        args_4: *mut DirectHandle<JSFunction>,
    ) -> DirectHandle<PromiseCapability> {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<PromiseCapability>() as i32,
            allocation,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result =
            HeapObject::operator_new(size_of::<PromiseCapability>(), &raw const witness) as *mut PromiseCapability;
        PromiseCapability::construct(
            result,
            &raw const witness,
            TaggedJSReceiver::from_tagged::<JSPromise>(unwrap_allocation_arg_direct_handle_ref::<JSPromise>(*args)),
            TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged::<JSFunction>(
                unwrap_allocation_arg_direct_handle_ref::<JSFunction>(*args_3),
            ),
            TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged::<JSFunction>(
                unwrap_allocation_arg_direct_handle_ref::<JSFunction>(*args_4),
            ),
        );
        direct_handle_ptr::<PromiseCapability>(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn make_with_allocation_js_receiver(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle<JSPromise>,
        args_3: *mut DirectHandle<JSReceiver>,
        args_4: *mut DirectHandle<JSReceiver>,
        args_5: *mut DirectHandle<Context>,
        args_6: *mut Handle<Object>,
    ) -> DirectHandle<PromiseResolveThenableJobTask> {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<PromiseResolveThenableJobTask>() as i32,
            allocation,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result = HeapObject::operator_new(size_of::<PromiseResolveThenableJobTask>(), &raw const witness)
            as *mut PromiseResolveThenableJobTask;
        PromiseResolveThenableJobTask::construct(
            result,
            &raw const witness,
            unwrap_allocation_arg_direct_handle_ref::<JSPromise>(*args),
            unwrap_allocation_arg_direct_handle_ref::<JSReceiver>(*args_3),
            unwrap_allocation_arg_direct_handle_ref::<JSReceiver>(*args_4),
            unwrap_allocation_arg_direct_handle_ref::<Context>(*args_5),
            unwrap_allocation_arg_object_handle(*args_6),
        );
        direct_handle_ptr::<PromiseResolveThenableJobTask>(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn make_with_allocation_i32(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut *mut isolate::Isolate,
        args_3: *mut DirectHandleWasmImportData,
        args_4: *mut i32,
        args_5: *mut WasmCodePointer,
        args_6: *mut *const CanonicalSig,
    ) -> DirectHandle<WasmInternalFunction> {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<WasmInternalFunction>() as i32,
            allocation,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result = HeapObject::operator_new(size_of::<WasmInternalFunction>(), &raw const witness)
            as *mut WasmInternalFunction;
        WasmInternalFunction::construct(
            result,
            &raw const witness,
            *unwrap_allocation_arg::<*mut isolate::Isolate>(args),
            unwrap_allocation_arg_2::<Union<WasmTrustedInstanceData, WasmImportData>>(*args_3),
            *unwrap_allocation_arg::<i32>(args_4),
            *unwrap_allocation_arg::<WasmCodePointer>(args_5),
            *unwrap_allocation_arg::<*const CanonicalSig>(args_6),
        );
        direct_handle_ptr::<WasmInternalFunction>(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn make_stack_trace_info(
        this: *mut Self,
        args: *mut DirectHandle<UnionHeapNumberFixedArray>,
        args_2: *mut DirectHandle<StackTraceInfo>,
    ) -> DirectHandle<ErrorStackData> {
        Self::make_with_allocation_factory(this, AllocationType::Young, args, args_2)
    }

    #[inline]
    pub unsafe fn make_js_function(
        this: *mut Self,
        args: *mut DirectHandle<JSPromise>,
        args_2: *mut DirectHandle<JSFunction>,
        args_3: *mut DirectHandle<JSFunction>,
    ) -> DirectHandle<PromiseCapability> {
        Self::make_with_allocation_js_function(this, AllocationType::Young, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn make_string_direct_handle_ref(
        this: *mut Self,
        args: *mut DirectHandle<Script>,
        args_2: *mut DirectHandle<String>,
        args_3: *mut i32,
    ) -> DirectHandle<Script> {
        Self::make_with_allocation_ref::<Script, String, i32, Script, Tagged<Script>, Tagged<String>>(
            this,
            AllocationType::Old,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new_uninitialized_heap_number(this: *mut Self) -> Handle<UninitializedHeapNumber> {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<UninitializedHeapNumber>() as i32,
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let p = HeapObject::operator_new(size_of::<UninitializedHeapNumber>(), &raw const witness)
            as *mut UninitializedHeapNumber;
        UninitializedHeapNumber::construct(p, &raw const witness);
        handle_ptr::<UninitializedHeapNumber>(p, Self::isolate(this))
    }

    /// Numbers (e.g. literals) are allocated in old space by the parser.
    /// The return value may be a smi or a heap number.
    #[inline]
    pub unsafe fn new_number_old(this: *mut Self, value: f64) -> HandleHeapNumber {
        // Materialize as a SMI if possible.
        let mut int_value: i32 = 0;
        if double_to_smi_integer(value, &raw mut int_value) {
            return HandleHeapNumber::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                Smi::from_int(int_value),
                Self::isolate(this),
            ));
        }
        HandleHeapNumber::from_handle::<HeapNumber>(Self::new_heap_number_old(this, value))
    }

    #[inline]
    pub unsafe fn new_number_young(this: *mut Self, value: f64) -> HandleHeapNumber {
        // Materialize as a SMI if possible.
        let mut int_value: i32 = 0;
        if double_to_smi_integer(value, &raw mut int_value) {
            return HandleHeapNumber::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                Smi::from_int(int_value),
                Self::isolate(this),
            ));
        }
        HandleHeapNumber::from_handle::<HeapNumber>(Self::new_heap_number_young(this, value))
    }

    #[inline]
    pub unsafe fn new_number_from_int(this: *mut Self, value: i32) -> HandleHeapNumber {
        if Smi::is_valid::<i32>(value) {
            return HandleHeapNumber::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                Smi::from_int(value),
                Self::isolate(this),
            ));
        }
        // Bypass NewNumber to avoid various redundant checks.
        HandleHeapNumber::from_handle::<HeapNumber>(Self::new_heap_number_young(this, fast_i2_d(value)))
    }

    #[inline]
    pub unsafe fn new_number_from_size(this: *mut Self, value: usize) -> DirectHandleHeapNumber {
        // We can't use Smi::is_valid() here because that operates on a signed
        // intptr_t, and casting from size_t could create a bogus sign bit.
        if value <= Smi::MAX_VALUE as usize {
            return DirectHandleHeapNumber::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                Smi::from_intptr(value as isize),
                Self::isolate(this),
            ));
        }
        DirectHandleHeapNumber::from_handle_heap_number(Self::new_heap_number_young(this, value as f64))
    }

    #[inline]
    pub unsafe fn new_heap_number_old(this: *mut Self, value: f64) -> Handle<HeapNumber> {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<HeapNumber>() as i32,
            AllocationType::Old,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        rt::scoped!(optional_2<SharedObjectConditionalSafePublishGuard, OptionalMoveBaseSharedObjectConditionalSafePublishGuard>, publish_guard = optional_2::<SharedObjectConditionalSafePublishGuard, OptionalMoveBaseSharedObjectConditionalSafePublishGuard>::new());
        let p = HeapObject::operator_new(size_of::<HeapNumber>(), &raw const witness) as *mut HeapNumber;
        HeapNumber::construct(p, &raw const witness, value);
        handle_ptr::<HeapNumber>(p, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn new_heap_number_shared_old(this: *mut Self, value: f64) -> Handle<HeapNumber> {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<HeapNumber>() as i32,
            AllocationType::SharedOld,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        rt::scoped!(optional_2<SharedObjectConditionalSafePublishGuard, OptionalMoveBaseSharedObjectConditionalSafePublishGuard>, publish_guard = optional_2::<SharedObjectConditionalSafePublishGuard, OptionalMoveBaseSharedObjectConditionalSafePublishGuard>::new());
        optional_2::<SharedObjectConditionalSafePublishGuard, OptionalMoveBaseSharedObjectConditionalSafePublishGuard>::emplace_0_2::<*mut HeapObject, AllocationType, *mut HeapObject, AllocationType>(&raw mut publish_guard, &mut AllocationWitness::object(&raw const witness), &mut AllocationType::SharedOld);
        let p = HeapObject::operator_new(size_of::<HeapNumber>(), &raw const witness) as *mut HeapNumber;
        HeapNumber::construct(p, &raw const witness, value);
        handle_ptr::<HeapNumber>(p, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn new_heap_number_young(this: *mut Self, value: f64) -> Handle<HeapNumber> {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<HeapNumber>() as i32,
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        rt::scoped!(optional_2<SharedObjectConditionalSafePublishGuard, OptionalMoveBaseSharedObjectConditionalSafePublishGuard>, publish_guard = optional_2::<SharedObjectConditionalSafePublishGuard, OptionalMoveBaseSharedObjectConditionalSafePublishGuard>::new());
        let p = HeapObject::operator_new(size_of::<HeapNumber>(), &raw const witness) as *mut HeapNumber;
        HeapNumber::construct(p, &raw const witness, value);
        handle_ptr::<HeapNumber>(p, Self::isolate(this))
    }

    /// Create an empty AccessorPair in old space.
    pub unsafe fn new_accessor_pair(this: *mut Self) -> Handle<AccessorPair> {
        indirect_handle_with_isolate::<AccessorPair>(
            Self::make::<AccessorPair, isolate::Isolate, { AllocationType::Old as u8 }>(this),
            Self::isolate(this),
        )
    }

    pub unsafe fn new_code(this: *mut Self, options: *const NewCodeOptions) -> Handle<Code> {
        let wrapper = Self::new_code_wrapper::<isolate::Isolate>(this);
        let map = <Tagged<Map>>::from_tagged_read_only(Self::read_only_roots(this).code_map());
        let size = Map::instance_size(map.arrow());
        let code =
            trusted_cast::<TaggedHeapObject, Tagged<Code>, Code, HeapObject>(Self::allocate_raw_with_immortal_map(
                this,
                size,
                AllocationType::Trusted,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ));
        // Allocates the Code object's self-indirect pointer in the Trusted Pointer
        // Table (TPT) in an unpublished state. Due to the split initialization of
        // Code and InstructionStream, publication is deferred to
        // InstructionStream::finalize() (if a stream exists) once cross-object
        // invariants (such as instruction_start) are established.
        ExposedTrustedObject::init_dont_publish(code.arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        Code::initialize_flags(
            code.arrow(),
            (*options).kind,
            (*options).is_context_specialized,
            (*options).is_turbofanned,
        );
        Code::set_builtin_id(code.arrow(), (*options).builtin);
        Code::set_instruction_size(code.arrow(), (*options).instruction_size);
        Code::set_metadata_size(code.arrow(), (*options).metadata_size);
        Code::set_inlined_bytecode_size(code.arrow(), (*options).inlined_bytecode_size);
        Code::set_osr_offset(code.arrow(), (*options).osr_offset);
        rt::check!(
            !(*options).deoptimization_data.base.is_null() || (*options).osr_offset.is_none(),
            v8_fatal,
            c"options.deoptimization_data.is_null() implies options.osr_offset.IsNone()"
        );
        Code::set_handler_table_offset(code.arrow(), (*options).handler_table_offset);
        Code::set_constant_pool_offset(code.arrow(), (*options).constant_pool_offset);
        Code::set_code_comments_offset(code.arrow(), (*options).code_comments_offset);
        Code::set_jump_table_info_offset(code.arrow(), (*options).jump_table_info_offset);
        Code::set_unwinding_info_offset(code.arrow(), (*options).unwinding_info_offset);
        Code::set_parameter_count(code.arrow(), (*options).parameter_count);
        Code::set_js_dispatch_handle(code.arrow(), NULL_JS_DISPATCH_HANDLE);
        // Set bytecode/interpreter data or deoptimization data.
        if code_kind_uses_bytecode_or_interpreter_data((*options).kind) {
            let data = (*options).bytecode_or_interpreter_data.to_handle_checked().deref_2();
            Code::set_bytecode_or_interpreter_data(code.arrow(), data, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else if code_kind_uses_deoptimization_data((*options).kind) {
            Code::set_deoptimization_data(
                code.arrow(),
                (*options).deoptimization_data.to_handle_checked().deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            Code::clear_deoptimization_data_and_interpreter_data(code.arrow());
        }
        // Set bytecode offset table or source position table.
        if code_kind_uses_bytecode_offset_table((*options).kind) {
            Code::set_bytecode_offset_table(
                code.arrow(),
                (*options).bytecode_offset_table.to_handle_checked().deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else if code_kind_may_lack_source_position_table((*options).kind) {
            let mut table = Handle::<TrustedByteArray>::new();
            if (*options).source_position_table.to_handle(&raw mut table) {
                Code::set_source_position_table(code.arrow(), table.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            } else {
                Code::clear_source_position_table_and_bytecode_offset_table(code.arrow());
            }
        } else {
            Code::set_source_position_table(
                code.arrow(),
                (*options).source_position_table.to_handle_checked().deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        // Set instruction stream and entrypoint.
        let mut istream = Handle::<InstructionStream>::new();
        if (*options).instruction_stream.to_handle(&raw mut istream) {
            // This avoids setting the instruction stream start which would publish the
            // object. See `InstructionStream::finalize()` for the actual finalization
            // sequence.
            Code::set_raw_instruction_stream(
                code.arrow(),
                TaggedObject::from_tagged_impl(istream.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            Code::set_instruction_start(
                code.arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(Self::isolate(this)),
                NULL_ADDRESS,
            );
        } else {
            Code::set_raw_instruction_stream(
                code.arrow(),
                TaggedObject::from_tagged_impl(Smi::zero().base),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
            Code::set_instruction_start_for_off_heap_builtin(
                code.arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(Self::isolate(this)),
                (*options).instruction_start,
            );
            ExposedTrustedObject::publish(code.arrow() as *mut ExposedTrustedObject, Self::isolate(this));
            CodeWrapper::set_code(wrapper.arrow().arrow().arrow(), code, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        Code::set_wrapper(code.arrow(), wrapper.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Code::clear_padding(code.arrow());
        handle::<Tagged<Code>, Code>(code, Self::isolate(this))
    }

    /// Allocates a fixed array initialized with undefined values.
    pub unsafe fn new_fixed_array(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<FixedArray> {
        FixedArray::make_isolate(Self::isolate(this), length, allocation, hint)
    }

    /// Allocates a trusted fixed array in trusted space, initialized with zeros.
    pub unsafe fn new_trusted_fixed_array(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<TrustedFixedArray> {
        // TODO(saelo): Move this check to TrustedFixedArray::New once we have a RO
        // trusted space.
        if length == 0 {
            return Self::empty_trusted_fixed_array::<isolate::Isolate, Heap>(this);
        }
        TrustedFixedArray::make::<isolate::Isolate>(Self::isolate(this), length, allocation)
    }

    /// Allocate a new uninitialized fixed double array.
    /// The function returns a pre-allocated empty fixed array for length = 0,
    /// so the return type must be the general fixed array class.
    pub unsafe fn new_fixed_double_array(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<FixedArrayBase> {
        FixedDoubleArray::make::<isolate::Isolate, Factory>(Self::isolate(this), length, allocation)
    }

    /// Allocates a fixed array which may contain in-place weak references. The
    /// array is initialized with undefined values
    /// The function returns a pre-allocated empty weak fixed array for length = 0.
    pub unsafe fn new_weak_fixed_array(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<WeakFixedArray> {
        WeakFixedArray::make_isolate(Self::isolate(this), length, allocation, MaybeDirectHandle::<Object>::new())
    }

    /// The function returns a pre-allocated empty byte array for length = 0.
    pub unsafe fn new_byte_array(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle<ByteArray> {
        ByteArray::make::<isolate::Isolate, Factory>(Self::isolate(this), length, allocation, alignment)
    }

    /// Allocates a trusted byte array in trusted space, initialized with zeros.
    pub unsafe fn new_trusted_byte_array(
        this: *mut Self,
        length: u32,
        allocation_type: AllocationType,
    ) -> Handle<TrustedByteArray> {
        if length == 0 {
            return Self::empty_trusted_byte_array::<isolate::Isolate, Heap>(this);
        }
        TrustedByteArray::make::<isolate::Isolate>(Self::isolate(this), length, allocation_type)
    }

    pub unsafe fn new_script(
        this: *mut Self,
        source: DirectHandleUndefinedString,
        script_event_type: ScriptEventType,
    ) -> Handle<Script> {
        Self::new_script_with_id::<isolate::Isolate>(
            this,
            source,
            isolate::Isolate::get_next_script_id(Self::isolate(this)),
            script_event_type,
        )
    }

    /// Create a new cons string object which consists of a pair of strings.
    pub unsafe fn new_cons_string_left_direct_handle(
        this: *mut Self,
        mut left: DirectHandle<String>,
        mut right: DirectHandle<String>,
        allocation: AllocationType,
    ) -> MaybeDirectHandle<String> {
        // We check if the string is thin using an acquire load. This guarantees that
        // if it is thin, reading actual() is safe. The string might still
        // concurrently turn thin right after we've checked, but that's fine - we'll
        // just put ThinStrings into a ConsString, which is slightly inefficient, but
        // nothing will go wrong.
        if is_thin_string_heap_object_with_acquire_load_tag(left.deref().base, ACQUIRE_LOAD) {
            left = DirectHandle::<String>::with_object(
                <Tagged<String>>::from_tagged::<InternalizedString>(ThinString::actual(
                    cast::<Tagged<String>, Tagged<ThinString>, ThinString, String>(left.deref()).arrow(),
                )),
                Self::isolate(this),
            );
        }
        if is_thin_string_heap_object_with_acquire_load_tag(right.deref().base, ACQUIRE_LOAD) {
            right = DirectHandle::<String>::with_object(
                <Tagged<String>>::from_tagged::<InternalizedString>(ThinString::actual(
                    cast::<Tagged<String>, Tagged<ThinString>, ThinString, String>(right.deref()).arrow(),
                )),
                Self::isolate(this),
            );
        }
        let left_length = String::length(left.arrow().arrow().arrow());
        if left_length == 0 {
            return MaybeDirectHandle::from_direct_handle(right);
        }
        let right_length = String::length(right.arrow().arrow().arrow());
        if right_length == 0 {
            return MaybeDirectHandle::from_direct_handle(left);
        }
        let length = left_length.wrapping_add(right_length);
        if length == 2 {
            let c1 = String::get_with_isolate(left.arrow().arrow().arrow(), 0, Self::isolate(this));
            let c2 = String::get_with_isolate(right.arrow().arrow().arrow(), 0, Self::isolate(this));
            return MaybeDirectHandle::from_handle::<String>(
                Self::make_or_find_two_character_string::<isolate::Isolate>(this, c1, c2),
            );
        }
        // Make sure that an out of memory exception is thrown if the length
        // of the new cons string is too large.
        if length > String::MAX_LENGTH || length < 0 {
            throw_new_error_3!(Self::isolate(this));
        }
        let left_is_one_byte = String::is_one_byte_representation(left.arrow().arrow().arrow());
        let right_is_one_byte = String::is_one_byte_representation(right.arrow().arrow().arrow());
        let is_one_byte = left_is_one_byte && right_is_one_byte;
        // If the resulting string is small make a flat string.
        if length < ConsString::MIN_LENGTH {
            // Note that neither of the two inputs can be a slice because:
            // This branch doesn't handle ThinStrings correctly. But Maglev or Turbofan
            // background compilation will never end up here, because they only call
            // into this function with sufficiently long strings (see static_assert in
            // concatenate_strings).
            if is_one_byte {
                let result = DirectHandle::<SeqOneByteString>::from_handle(
                    Self::new_raw_one_byte_string(this, length, allocation, AllocationHint::new()).to_handle_checked(),
                );
                let no_gc = PerThreadAssertScopeEmpty::<false>::new();
                rt::scoped!(
                    SharedStringAccessGuardIfNeeded,
                    access_guard = SharedStringAccessGuardIfNeeded::with_isolate(Self::isolate(this))
                );
                let dest = SeqOneByteString::get_chars_with_access_guard(
                    result.arrow().arrow().arrow(),
                    no_gc,
                    &raw const access_guard,
                );
                // Copy left part.
                let src = String::get_direct_string_chars::<u8, ExternalOneByteString, SeqOneByteString>(
                    left.arrow().arrow().arrow(),
                    &raw const no_gc,
                    &raw const access_guard,
                );
                copy_chars_u8_u8(dest, src, left_length as usize);
                // Copy right part.
                let src = String::get_direct_string_chars::<u8, ExternalOneByteString, SeqOneByteString>(
                    right.arrow().arrow().arrow(),
                    &raw const no_gc,
                    &raw const access_guard,
                );
                copy_chars_u8_u8(dest.offset(left_length as isize), src, right_length as usize);
                return MaybeDirectHandle::from_direct_handle_seq_one_byte_string(result);
            }
            let result = DirectHandle::<SeqTwoByteString>::from_handle(
                Self::new_raw_two_byte_string(this, length, allocation, AllocationHint::new()).to_handle_checked(),
            );
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            rt::scoped!(
                SharedStringAccessGuardIfNeeded,
                access_guard = SharedStringAccessGuardIfNeeded::with_isolate(Self::isolate(this))
            );
            let sink = SeqTwoByteString::get_chars_with_access_guard(
                result.arrow().arrow().arrow(),
                no_gc,
                &raw const access_guard,
            );
            String::write_to_flat_with_access_guard::<u16>(
                left.deref(),
                sink,
                0,
                String::length(left.arrow().arrow().arrow()),
                &raw const access_guard,
            );
            String::write_to_flat_with_access_guard::<u16>(
                right.deref(),
                sink.offset(String::length(left.arrow().arrow().arrow()) as isize),
                0,
                String::length(right.arrow().arrow().arrow()),
                &raw const access_guard,
            );
            return MaybeDirectHandle::from_direct_handle_seq_two_byte_string(result);
        }
        MaybeDirectHandle::from_handle::<String>(Self::new_cons_string_string_2::<isolate::Isolate>(
            this,
            left,
            right,
            length as i32,
            is_one_byte,
            allocation,
        ))
    }

    pub unsafe fn new_cons_string_left_handle(
        this: *mut Self,
        mut left: Handle<String>,
        mut right: Handle<String>,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        // We check if the string is thin using an acquire load. This guarantees that
        // if it is thin, reading actual() is safe. The string might still
        // concurrently turn thin right after we've checked, but that's fine - we'll
        // just put ThinStrings into a ConsString, which is slightly inefficient, but
        // nothing will go wrong.
        if is_thin_string_heap_object_with_acquire_load_tag(left.deref().base, ACQUIRE_LOAD) {
            left = Handle::<String>::with_object(
                <Tagged<String>>::from_tagged::<InternalizedString>(ThinString::actual(
                    cast::<Tagged<String>, Tagged<ThinString>, ThinString, String>(left.deref()).arrow(),
                )),
                Self::isolate(this),
            );
        }
        if is_thin_string_heap_object_with_acquire_load_tag(right.deref().base, ACQUIRE_LOAD) {
            right = Handle::<String>::with_object(
                <Tagged<String>>::from_tagged::<InternalizedString>(ThinString::actual(
                    cast::<Tagged<String>, Tagged<ThinString>, ThinString, String>(right.deref()).arrow(),
                )),
                Self::isolate(this),
            );
        }
        let left_length = String::length(left.arrow().arrow());
        if left_length == 0 {
            return MaybeHandle::from_handle::<String>(right);
        }
        let right_length = String::length(right.arrow().arrow());
        if right_length == 0 {
            return MaybeHandle::from_handle::<String>(left);
        }
        let length = left_length.wrapping_add(right_length);
        if length == 2 {
            let c1 = String::get_with_isolate(left.arrow().arrow(), 0, Self::isolate(this));
            let c2 = String::get_with_isolate(right.arrow().arrow(), 0, Self::isolate(this));
            return MaybeHandle::from_handle::<String>(Self::make_or_find_two_character_string::<isolate::Isolate>(
                this, c1, c2,
            ));
        }
        // Make sure that an out of memory exception is thrown if the length
        // of the new cons string is too large.
        if length > String::MAX_LENGTH || length < 0 {
            throw_new_error_4!(Self::isolate(this));
        }
        let left_is_one_byte = String::is_one_byte_representation(left.arrow().arrow());
        let right_is_one_byte = String::is_one_byte_representation(right.arrow().arrow());
        let is_one_byte = left_is_one_byte && right_is_one_byte;
        // If the resulting string is small make a flat string.
        if length < ConsString::MIN_LENGTH {
            // Note that neither of the two inputs can be a slice because:
            // This branch doesn't handle ThinStrings correctly. But Maglev or Turbofan
            // background compilation will never end up here, because they only call
            // into this function with sufficiently long strings (see static_assert in
            // concatenate_strings).
            if is_one_byte {
                let result =
                    Self::new_raw_one_byte_string(this, length, allocation, AllocationHint::new()).to_handle_checked();
                let no_gc = PerThreadAssertScopeEmpty::<false>::new();
                rt::scoped!(
                    SharedStringAccessGuardIfNeeded,
                    access_guard = SharedStringAccessGuardIfNeeded::with_isolate(Self::isolate(this))
                );
                let dest = SeqOneByteString::get_chars_with_access_guard(
                    result.arrow().arrow(),
                    no_gc,
                    &raw const access_guard,
                );
                // Copy left part.
                let src = String::get_direct_string_chars::<u8, ExternalOneByteString, SeqOneByteString>(
                    left.arrow().arrow(),
                    &raw const no_gc,
                    &raw const access_guard,
                );
                copy_chars_u8_u8(dest, src, left_length as usize);
                // Copy right part.
                let src = String::get_direct_string_chars::<u8, ExternalOneByteString, SeqOneByteString>(
                    right.arrow().arrow(),
                    &raw const no_gc,
                    &raw const access_guard,
                );
                copy_chars_u8_u8(dest.offset(left_length as isize), src, right_length as usize);
                return MaybeHandle::from_handle::<SeqOneByteString>(result);
            }
            let result =
                Self::new_raw_two_byte_string(this, length, allocation, AllocationHint::new()).to_handle_checked();
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            rt::scoped!(
                SharedStringAccessGuardIfNeeded,
                access_guard = SharedStringAccessGuardIfNeeded::with_isolate(Self::isolate(this))
            );
            let sink =
                SeqTwoByteString::get_chars_with_access_guard(result.arrow().arrow(), no_gc, &raw const access_guard);
            String::write_to_flat_with_access_guard::<u16>(
                left.deref(),
                sink,
                0,
                String::length(left.arrow().arrow()),
                &raw const access_guard,
            );
            String::write_to_flat_with_access_guard::<u16>(
                right.deref(),
                sink.offset(String::length(left.arrow().arrow()) as isize),
                0,
                String::length(right.arrow().arrow()),
                &raw const access_guard,
            );
            return MaybeHandle::from_handle::<SeqTwoByteString>(result);
        }
        MaybeHandle::from_handle::<String>(Self::new_cons_string_string_2::<isolate::Isolate>(
            this,
            DirectHandle::<String>::from_handle(left),
            DirectHandle::<String>::from_handle(right),
            length as i32,
            is_one_byte,
            allocation,
        ))
    }

    /// Creates a single character string where the character has given code.
    /// A cache is used for Latin1 codes.
    pub unsafe fn lookup_single_character_string_from_code(this: *mut Self, code: u16) -> Handle<String> {
        if code as i32 <= String::MAX_ONE_BYTE_CHAR_CODE {
            return cast::<Handle<Object>, Handle<String>, String, Object>(isolate::Isolate::root_handle(
                Self::isolate(this),
                RootsTable::single_character_string_index(code as i32),
            ));
        }
        let mut buffer: [u16; 1] = [code];
        Handle::from_handle::<InternalizedString>(Self::internalize_string_u16::<isolate::Isolate>(
            this,
            ConstVector::<u16>::with_data(&raw mut buffer as *const u16, 1),
        ))
    }

    pub unsafe fn new_string_from_one_byte(
        this: *mut Self,
        string: ConstVector<u8>,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        let length = string.size();
        if length == 0 {
            return MaybeHandle::from_handle::<InternalizedString>(Self::empty_string(this));
        }
        if length == 1 {
            return MaybeHandle::from_handle::<String>(Self::lookup_single_character_string_from_code(
                this,
                *string.index(0) as u16,
            ));
        }
        if length > String::MAX_LENGTH as usize {
            throw_new_error_4!(Self::isolate(this));
        }
        let length_uint32 = length as u32;
        let mut result = Handle::<SeqOneByteString>::new();
        if !Self::new_raw_one_byte_string(this, length_uint32, allocation, AllocationHint::new()).to(&raw mut result) {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        // Copy the characters into the new object.
        // SharedStringAccessGuardIfNeeded is not_needed because {result} is freshly
        // allocated and hasn't escaped the factory yet, so it can't be concurrently
        // accessed.
        {
            rt::temp!(t, SharedStringAccessGuardIfNeeded);
            let object =
                cast::<Tagged<SeqOneByteString>, Tagged<SeqOneByteString>, SeqOneByteString, SeqOneByteString>(
                    result.deref(),
                )
                .arrow();
            SharedStringAccessGuardIfNeeded::not_needed(t.p());
            copy_chars_u8_u8(
                SeqOneByteString::get_chars_with_access_guard(object, no_gc, t.live()),
                string.begin(),
                length,
            );
        }
        MaybeHandle::from_handle::<SeqOneByteString>(result)
    }

    pub unsafe fn double_to_string(
        this: *mut Self,
        value: f64,
        canonicalize: bool,
        mode: NumberCacheMode,
    ) -> Handle<String> {
        if canonicalize {
            // Try to canonicalize doubles.
            let mut smi_value: i32 = 0;
            if double_to_smi_integer(value, &raw mut smi_value) {
                return Self::smi_to_string(this, Smi::from_int(smi_value), mode);
            }
        }
        // LocalFactory does not have access to number string cache, only
        // main thread Factory does (since it's a mutable root).
        let mut entry = InternalIndex::not_found();
        let mut value_bits: usize = 0;
        if !matches!(mode, NumberCacheMode::Ignore) {
            value_bits = bit_cast::<f64, usize>(&raw const value);
            entry = DoubleStringCache::get_entry_for_isolate(Self::isolate(this), value_bits);
        }
        if matches!(mode, NumberCacheMode::Both) {
            let cached = DoubleStringCache::get(Self::isolate(this), entry, value_bits);
            if !is_undefined_object(cached.deref_object()) {
                return cast::<Handle<Object>, Handle<String>, String, Object>(cached);
            }
        }
        let result: Handle<String> = if value == 0.0 {
            Handle::<String>::from_handle::<InternalizedString>(Self::zero_string::<isolate::Isolate>(this))
        } else if isnan_f64(value) {
            Handle::<String>::from_handle::<InternalizedString>(Self::nan_string::<isolate::Isolate>(this))
        } else {
            rt::local!(arr, [i8; NUMBER_TO_STRING_BUFFER_SIZE as usize]);
            let buffer = Vector::<i8>::with_data(arr as *mut i8, rt::len(arr));
            let string = double_to_string_view(value, buffer);
            string_view_to_string::<Factory>(this, string, mode)
        };
        if !matches!(mode, NumberCacheMode::Ignore) {
            DoubleStringCache::set(Self::isolate(this), entry, value_bits, DirectHandle::<String>::from_handle(result));
        }
        result
    }

    #[inline]
    pub unsafe fn smi_to_string(this: *mut Self, number: TaggedSmi, mode: NumberCacheMode) -> Handle<String> {
        // LINT.IfChange(CheckPreallocatedNumberStrings)
        let index = number.value();
        if (index as u32) < PREALLOCATED_NUMBER_STRING_TABLE_SIZE {
            return handle::<Tagged<String>, String>(
                cast::<TaggedObject, Tagged<String>, String, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                    Self::preallocated_number_string_table::<isolate::Isolate>(this).arrow().arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    index as u32,
                )),
                Self::isolate(this),
            );
        }
        // LINT.ThenChange(/src/codegen/code-stub-assembler.cc:CheckPreallocatedNumberStrings)

        // LocalFactory does not have access to the number_string_cache, only
        // main thread Factory does (since it's a mutable root).
        let mut entry = InternalIndex::not_found();
        if !matches!(mode, NumberCacheMode::Ignore) {
            entry = SmiStringCache::get_entry_for_isolate(Self::isolate(this), number);
        }
        if matches!(mode, NumberCacheMode::Both) {
            let cached = SmiStringCache::get(Self::isolate(this), entry, number);
            if !is_undefined_object(cached.deref_object()) {
                return cast::<Handle<Object>, Handle<String>, String, Object>(cached);
            }
        }
        let result: Handle<String> = {
            rt::local!(arr, [i8; NUMBER_TO_STRING_BUFFER_SIZE as usize]);
            let buffer = Vector::<i8>::with_data(arr as *mut i8, rt::len(arr));
            let string = int_to_string_view(number.value(), buffer);
            string_view_to_string::<Factory>(this, string, mode)
        };
        if !matches!(mode, NumberCacheMode::Ignore) {
            SmiStringCache::set(Self::isolate(this), entry, number, DirectHandle::<String>::from_handle(result));
        }
        // Compute the hash here (rather than letting the caller take care of it) so
        // that the "cache hit" case above doesn't have to bother with it.
        let raw = result.deref();
        if Name::raw_hash_field(raw.arrow() as *const Name) == Name::EMPTY_HASH_FIELD as u32 && number.value() >= 0 {
            let raw_hash_field = StringHasher::make_array_index_hash_with_seed(
                number.value() as u32,
                String::length(raw.arrow()),
                HashSeed::from_read_only_roots(Self::read_only_roots(this)),
            );
            Name::set_raw_hash_field(raw.arrow() as *mut Name, raw_hash_field);
        }
        result
    }

    /// Allocate memory for an uninitialized array (e.g., a FixedArray or similar).
    pub unsafe fn allocate_raw_array(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        hint: AllocationHint,
        alignment: AllocationAlignment,
    ) -> TaggedHeapObject {
        let result = Self::allocate_raw(this, size, allocation, alignment, hint);
        if size
            > Heap::max_regular_heap_object_size(Heap::as_heap(isolate::Isolate::heap(Self::isolate(this))), allocation)
            && (*V8_FLAGS.p()).use_marking_progress_bar.to_bool()
        {
            MarkingProgressTracker::enable(
                MutablePage::marking_progress_tracker(LargePage::from_heap_object(
                    isolate::Isolate::get_main_thread_isolate_unsafe(Self::isolate(this)),
                    result,
                ) as *mut MutablePage),
                size as usize,
            );
        }
        result
    }

    pub unsafe fn allocate_raw_with_immortal_map(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        map: Tagged<Map>,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        // TODO(delphick): Potentially you could also pass an immortal immovable Map
        // from OLD_SPACE here, like external_map or message_object_map, but currently
        // no one does so this check is sufficient.
        let result = Self::allocate_raw(this, size, allocation, alignment, hint);
        HeapObject::set_map_after_allocation::<isolate::Isolate>(
            result.arrow(),
            Self::isolate(this),
            map,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        result
    }

    pub unsafe fn new_js_dispatch_handle(
        this: *mut Self,
        mut parameter_count: u16,
        mut code: DirectHandle<Code>,
        mut space: *mut ExternalEntityTableSpace<JSDispatchEntry, 536870912>,
    ) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        let jdt = isolate::Isolate::js_dispatch_table(Self::isolate(this));
        let mut result = JSDispatchTable::try_allocate_and_initialize_entry(jdt, space, parameter_count, code.deref());
        if result.to_bool() {
            return *OptionalJSDispatchHandle::deref_mut(&raw mut result);
        }
        let allocate_callback = NewJSDispatchHandleClosure::<Factory> {
            result: &raw mut result,
            jdt,
            space: &raw mut space,
            parameter_count: &raw mut parameter_count,
            code: &raw mut code,
            _of: std::marker::PhantomData,
        };
        // Dispatch entries are only freed on major GCs.
        let type_ = AllocationType::Old;
        let allocator = Heap::allocator(isolate::Isolate::heap(Self::isolate(this)));
        HeapAllocator::retry_custom_allocate_or_fail(
            allocator,
            FunctionRef::<unsafe fn(usize) -> bool>::new::<NewJSDispatchHandleClosure<Factory>>(
                &raw const allocate_callback,
            ),
            type_,
            GarbageCollectionReason::AllocationFailure,
        );
        *OptionalJSDispatchHandle::deref_mut(&raw mut result)
    }
}

impl FactoryBase<LocalFactory> {
    #[inline]
    pub unsafe fn internalize_string(
        this: *mut Self,
        str_: basic_string_view<i8, CharTraitsI8>,
    ) -> Handle<InternalizedString> {
        Self::internalize_string_u8::<LocalIsolate>(this, one_byte_vector_with_length(str_.data(), str_.size()))
    }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut LocalIsolate { LocalFactory::isolate(Self::impl_(this)) }

    #[inline]
    pub unsafe fn read_only_roots(this: *mut Self) -> roots::ReadOnlyRoots { (*Self::impl_(this)).read_only_roots() }

    #[inline]
    pub unsafe fn calendar_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::calendar_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn call_site_info_symbol(this: *mut Self) -> Handle<Symbol> {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::call_site_info_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn case_first_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::case_first_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn collation_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::collation_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn constructor_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::constructor_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_enum_cache(this: *mut Self) -> Handle<EnumCache> {
        Handle::<EnumCache>::from_handle::<ReadOnly<EnumCache>>(RootsTable::empty_enum_cache(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_fixed_array(this: *mut Self) -> Handle<FixedArray> {
        Handle::<FixedArray>::from_handle::<ReadOnly<FixedArray>>(RootsTable::empty_fixed_array(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::empty_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn false_value(this: *mut Self) -> Handle<False> {
        Handle::<False>::from_handle::<ReadOnly<False>>(RootsTable::false_value(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn first_day_of_week_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::first_day_of_week_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn fixed_array_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::fixed_array_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn get_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::get_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn heap_number_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::heap_number_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn hour_cycle_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::hour_cycle_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn iterator_symbol(this: *mut Self) -> Handle<Symbol> {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::iterator_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn length_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::length_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn name_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::name_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn nan_value(this: *mut Self) -> Handle<HeapNumber> {
        Handle::<HeapNumber>::from_handle::<ReadOnly<HeapNumber>>(RootsTable::nan_value(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn null_value(this: *mut Self) -> Handle<Null> {
        Handle::<Null>::from_handle::<ReadOnly<Null>>(RootsTable::null_value(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn numbering_system_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::numbering_system_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn numeric_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::numeric_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn prototype_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::prototype_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn set_string_2(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::set_string_2(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn smallest_unit_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::smallest_unit_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn the_hole_value(this: *mut Self) -> Handle<TheHole> {
        Handle::<TheHole>::from_handle::<ReadOnly<TheHole>>(RootsTable::the_hole_value(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn to_string_tag_symbol(this: *mut Self) -> Handle<Symbol> {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::to_string_tag_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn true_value(this: *mut Self) -> Handle<True> {
        Handle::<True>::from_handle::<ReadOnly<True>>(RootsTable::true_value(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn undefined_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::undefined_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn undefined_value(this: *mut Self) -> Handle<Undefined> {
        Handle::<Undefined>::from_handle::<ReadOnly<Undefined>>(RootsTable::undefined_value(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn uninitialized_value(this: *mut Self) -> Handle<UninitializedHole> {
        Handle::<UninitializedHole>::from_handle::<ReadOnly<UninitializedHole>>(RootsTable::uninitialized_value(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn unit_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::unit_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn value_string(this: *mut Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::value_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_null(this: *mut Self) -> Handle<WasmNull> {
        Handle::<WasmNull>::from_handle::<ReadOnly<WasmNull>>(RootsTable::wasm_null(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn to_boolean(this: *mut Self, value: bool) -> Handle<Boolean> {
        if value {
            cast::<Handle<True>, Handle<Boolean>, Boolean, True>(Self::true_value(Self::impl_(this) as *mut Self))
        } else {
            cast::<Handle<False>, Handle<Boolean>, Boolean, False>(Self::false_value(Self::impl_(this) as *mut Self))
        }
    }

    #[inline]
    pub unsafe fn new_number_old(this: *mut Self, value: f64) -> HandleHeapNumber {
        // Materialize as a SMI if possible.
        let mut int_value: i32 = 0;
        if double_to_smi_integer(value, &raw mut int_value) {
            return HandleHeapNumber::from_handle::<Smi>(handle_local_isolate::<TaggedSmi, Smi>(
                Smi::from_int(int_value),
                Self::isolate(this),
            ));
        }
        HandleHeapNumber::from_handle::<HeapNumber>(Self::new_heap_number_old(this, value))
    }

    #[inline]
    pub unsafe fn new_number_from_int(this: *mut Self, value: i32) -> HandleHeapNumber {
        if Smi::is_valid::<i32>(value) {
            return HandleHeapNumber::from_handle::<Smi>(handle_local_isolate::<TaggedSmi, Smi>(
                Smi::from_int(value),
                Self::isolate(this),
            ));
        }
        // Bypass NewNumber to avoid various redundant checks.
        HandleHeapNumber::from_handle::<HeapNumber>(Self::new_heap_number_old(this, fast_i2_d(value)))
    }

    #[inline]
    pub unsafe fn new_heap_number_old(this: *mut Self, value: f64) -> Handle<HeapNumber> {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<HeapNumber>() as i32,
            AllocationType::Old,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        rt::scoped!(optional_2<SharedObjectConditionalSafePublishGuard, OptionalMoveBaseSharedObjectConditionalSafePublishGuard>, publish_guard = optional_2::<SharedObjectConditionalSafePublishGuard, OptionalMoveBaseSharedObjectConditionalSafePublishGuard>::new());
        let p = HeapObject::operator_new(size_of::<HeapNumber>(), &raw const witness) as *mut HeapNumber;
        HeapNumber::construct(p, &raw const witness, value);
        handle_ptr_local_isolate::<HeapNumber>(p, Self::isolate(this))
    }

    pub unsafe fn new_accessor_pair(this: *mut Self) -> Handle<AccessorPair> {
        indirect_handle_with_isolate_local_isolate::<AccessorPair>(
            Self::make::<AccessorPair, LocalIsolate, { AllocationType::Old as u8 }>(this),
            Self::isolate(this),
        )
    }

    pub unsafe fn new_code(this: *mut Self, options: *const NewCodeOptions) -> Handle<Code> {
        let wrapper = Self::new_code_wrapper::<LocalIsolate>(this);
        let map = <Tagged<Map>>::from_tagged_read_only(Self::read_only_roots(this).code_map());
        let size = Map::instance_size(map.arrow());
        let code =
            trusted_cast::<TaggedHeapObject, Tagged<Code>, Code, HeapObject>(Self::allocate_raw_with_immortal_map(
                this,
                size,
                AllocationType::Trusted,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ));
        // Allocates the Code object's self-indirect pointer in the Trusted Pointer
        // Table (TPT) in an unpublished state. Due to the split initialization of
        // Code and InstructionStream, publication is deferred to
        // InstructionStream::finalize() (if a stream exists) once cross-object
        // invariants (such as instruction_start) are established.
        ExposedTrustedObject::init_dont_publish_local_isolate(
            code.arrow() as *mut ExposedTrustedObject,
            Self::isolate(this),
        );
        Code::initialize_flags(
            code.arrow(),
            (*options).kind,
            (*options).is_context_specialized,
            (*options).is_turbofanned,
        );
        Code::set_builtin_id(code.arrow(), (*options).builtin);
        Code::set_instruction_size(code.arrow(), (*options).instruction_size);
        Code::set_metadata_size(code.arrow(), (*options).metadata_size);
        Code::set_inlined_bytecode_size(code.arrow(), (*options).inlined_bytecode_size);
        Code::set_osr_offset(code.arrow(), (*options).osr_offset);
        rt::check!(
            !(*options).deoptimization_data.base.is_null() || (*options).osr_offset.is_none(),
            v8_fatal,
            c"options.deoptimization_data.is_null() implies options.osr_offset.IsNone()"
        );
        Code::set_handler_table_offset(code.arrow(), (*options).handler_table_offset);
        Code::set_constant_pool_offset(code.arrow(), (*options).constant_pool_offset);
        Code::set_code_comments_offset(code.arrow(), (*options).code_comments_offset);
        Code::set_jump_table_info_offset(code.arrow(), (*options).jump_table_info_offset);
        Code::set_unwinding_info_offset(code.arrow(), (*options).unwinding_info_offset);
        Code::set_parameter_count(code.arrow(), (*options).parameter_count);
        Code::set_js_dispatch_handle(code.arrow(), NULL_JS_DISPATCH_HANDLE);
        // Set bytecode/interpreter data or deoptimization data.
        if code_kind_uses_bytecode_or_interpreter_data((*options).kind) {
            let data = (*options).bytecode_or_interpreter_data.to_handle_checked().deref_2();
            Code::set_bytecode_or_interpreter_data(code.arrow(), data, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else if code_kind_uses_deoptimization_data((*options).kind) {
            Code::set_deoptimization_data(
                code.arrow(),
                (*options).deoptimization_data.to_handle_checked().deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            Code::clear_deoptimization_data_and_interpreter_data(code.arrow());
        }
        // Set bytecode offset table or source position table.
        if code_kind_uses_bytecode_offset_table((*options).kind) {
            Code::set_bytecode_offset_table(
                code.arrow(),
                (*options).bytecode_offset_table.to_handle_checked().deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else if code_kind_may_lack_source_position_table((*options).kind) {
            let mut table = Handle::<TrustedByteArray>::new();
            if (*options).source_position_table.to_handle(&raw mut table) {
                Code::set_source_position_table(code.arrow(), table.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            } else {
                Code::clear_source_position_table_and_bytecode_offset_table(code.arrow());
            }
        } else {
            Code::set_source_position_table(
                code.arrow(),
                (*options).source_position_table.to_handle_checked().deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        // Set instruction stream and entrypoint.
        let mut istream = Handle::<InstructionStream>::new();
        if (*options).instruction_stream.to_handle(&raw mut istream) {
            // This avoids setting the instruction stream start which would publish the
            // object. See `InstructionStream::finalize()` for the actual finalization
            // sequence.
            Code::set_raw_instruction_stream(
                code.arrow(),
                TaggedObject::from_tagged_impl(istream.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            Code::set_instruction_start(
                code.arrow(),
                IsolateForSandbox::new::<LocalIsolate>(Self::isolate(this)),
                NULL_ADDRESS,
            );
        } else {
            Code::set_raw_instruction_stream(
                code.arrow(),
                TaggedObject::from_tagged_impl(Smi::zero().base),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
            Code::set_instruction_start_for_off_heap_builtin(
                code.arrow(),
                IsolateForSandbox::new::<LocalIsolate>(Self::isolate(this)),
                (*options).instruction_start,
            );
            ExposedTrustedObject::publish_isolate_for_sandbox(
                code.arrow() as *mut ExposedTrustedObject,
                IsolateForSandbox::new::<LocalIsolate>(Self::isolate(this)),
            );
            CodeWrapper::set_code(wrapper.arrow().arrow().arrow(), code, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        Code::set_wrapper(code.arrow(), wrapper.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Code::clear_padding(code.arrow());
        handle_local_isolate::<Tagged<Code>, Code>(code, Self::isolate(this))
    }

    pub unsafe fn new_fixed_array(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<FixedArray> {
        FixedArray::make_local_isolate(Self::isolate(this), length, allocation, hint)
    }

    pub unsafe fn new_trusted_fixed_array(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<TrustedFixedArray> {
        // TODO(saelo): Move this check to TrustedFixedArray::New once we have a RO
        // trusted space.
        if length == 0 {
            return Self::empty_trusted_fixed_array::<LocalIsolate, LocalHeap>(this);
        }
        TrustedFixedArray::make::<LocalIsolate>(Self::isolate(this), length, allocation)
    }

    pub unsafe fn new_fixed_double_array(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<FixedArrayBase> {
        FixedDoubleArray::make::<LocalIsolate, LocalFactory>(Self::isolate(this), length, allocation)
    }

    pub unsafe fn new_weak_fixed_array(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<WeakFixedArray> {
        WeakFixedArray::make_local_isolate(Self::isolate(this), length, allocation, MaybeDirectHandle::<Object>::new())
    }

    pub unsafe fn new_byte_array(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle<ByteArray> {
        ByteArray::make::<LocalIsolate, LocalFactory>(Self::isolate(this), length, allocation, alignment)
    }

    pub unsafe fn new_trusted_byte_array(
        this: *mut Self,
        length: u32,
        allocation_type: AllocationType,
    ) -> Handle<TrustedByteArray> {
        if length == 0 {
            return Self::empty_trusted_byte_array::<LocalIsolate, LocalHeap>(this);
        }
        TrustedByteArray::make::<LocalIsolate>(Self::isolate(this), length, allocation_type)
    }

    pub unsafe fn new_script(
        this: *mut Self,
        source: DirectHandleUndefinedString,
        script_event_type: ScriptEventType,
    ) -> Handle<Script> {
        Self::new_script_with_id::<LocalIsolate>(
            this,
            source,
            LocalIsolate::get_next_script_id(Self::isolate(this)),
            script_event_type,
        )
    }

    pub unsafe fn new_cons_string_left_direct_handle(
        this: *mut Self,
        mut left: DirectHandle<String>,
        mut right: DirectHandle<String>,
        allocation: AllocationType,
    ) -> MaybeDirectHandle<String> {
        // We check if the string is thin using an acquire load. This guarantees that
        // if it is thin, reading actual() is safe. The string might still
        // concurrently turn thin right after we've checked, but that's fine - we'll
        // just put ThinStrings into a ConsString, which is slightly inefficient, but
        // nothing will go wrong.
        if is_thin_string_heap_object_with_acquire_load_tag(left.deref().base, ACQUIRE_LOAD) {
            left = DirectHandle::<String>::with_object_local_isolate::<Tagged<String>>(
                <Tagged<String>>::from_tagged::<InternalizedString>(ThinString::actual(
                    cast::<Tagged<String>, Tagged<ThinString>, ThinString, String>(left.deref()).arrow(),
                )),
                Self::isolate(this),
            );
        }
        if is_thin_string_heap_object_with_acquire_load_tag(right.deref().base, ACQUIRE_LOAD) {
            right = DirectHandle::<String>::with_object_local_isolate::<Tagged<String>>(
                <Tagged<String>>::from_tagged::<InternalizedString>(ThinString::actual(
                    cast::<Tagged<String>, Tagged<ThinString>, ThinString, String>(right.deref()).arrow(),
                )),
                Self::isolate(this),
            );
        }
        let left_length = String::length(left.arrow().arrow().arrow());
        if left_length == 0 {
            return MaybeDirectHandle::from_direct_handle(right);
        }
        let right_length = String::length(right.arrow().arrow().arrow());
        if right_length == 0 {
            return MaybeDirectHandle::from_direct_handle(left);
        }
        let length = left_length.wrapping_add(right_length);
        if length == 2 {
            let c1 = String::get_with_local_isolate(left.arrow().arrow().arrow(), 0, Self::isolate(this));
            let c2 = String::get_with_local_isolate(right.arrow().arrow().arrow(), 0, Self::isolate(this));
            return MaybeDirectHandle::from_handle::<String>(Self::make_or_find_two_character_string::<LocalIsolate>(
                this, c1, c2,
            ));
        }
        // Make sure that an out of memory exception is thrown if the length
        // of the new cons string is too large.
        if length > String::MAX_LENGTH || length < 0 {
            let isolate = Self::isolate(this);
            LocalIsolate::throw(
                isolate,
                LocalFactory::new_invalid_string_length_error(LocalIsolate::factory(isolate)).deref_object(),
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let left_is_one_byte = String::is_one_byte_representation(left.arrow().arrow().arrow());
        let right_is_one_byte = String::is_one_byte_representation(right.arrow().arrow().arrow());
        let is_one_byte = left_is_one_byte && right_is_one_byte;
        // If the resulting string is small make a flat string.
        if length < ConsString::MIN_LENGTH {
            // Note that neither of the two inputs can be a slice because:
            // This branch doesn't handle ThinStrings correctly. But Maglev or Turbofan
            // background compilation will never end up here, because they only call
            // into this function with sufficiently long strings (see static_assert in
            // concatenate_strings).
            if is_one_byte {
                let result = DirectHandle::<SeqOneByteString>::from_handle(
                    Self::new_raw_one_byte_string(this, length, allocation, AllocationHint::new()).to_handle_checked(),
                );
                let no_gc = PerThreadAssertScopeEmpty::<false>::new();
                rt::object!(access_guard = SharedStringAccessGuardIfNeeded::construct(Self::isolate(this)));
                let dest =
                    SeqOneByteString::get_chars_with_access_guard(result.arrow().arrow().arrow(), no_gc, access_guard);
                // Copy left part.
                let src = String::get_direct_string_chars::<u8, ExternalOneByteString, SeqOneByteString>(
                    left.arrow().arrow().arrow(),
                    &raw const no_gc,
                    access_guard,
                );
                copy_chars_u8_u8(dest, src, left_length as usize);
                // Copy right part.
                let src = String::get_direct_string_chars::<u8, ExternalOneByteString, SeqOneByteString>(
                    right.arrow().arrow().arrow(),
                    &raw const no_gc,
                    access_guard,
                );
                copy_chars_u8_u8(dest.offset(left_length as isize), src, right_length as usize);
                return MaybeDirectHandle::from_direct_handle_seq_one_byte_string(result);
            }
            let result = DirectHandle::<SeqTwoByteString>::from_handle(
                Self::new_raw_two_byte_string(this, length, allocation, AllocationHint::new()).to_handle_checked(),
            );
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            rt::object!(access_guard = SharedStringAccessGuardIfNeeded::construct(Self::isolate(this)));
            let sink =
                SeqTwoByteString::get_chars_with_access_guard(result.arrow().arrow().arrow(), no_gc, access_guard);
            String::write_to_flat_with_access_guard::<u16>(
                left.deref(),
                sink,
                0,
                String::length(left.arrow().arrow().arrow()),
                access_guard,
            );
            String::write_to_flat_with_access_guard::<u16>(
                right.deref(),
                sink.offset(String::length(left.arrow().arrow().arrow()) as isize),
                0,
                String::length(right.arrow().arrow().arrow()),
                access_guard,
            );
            return MaybeDirectHandle::from_direct_handle_seq_two_byte_string(result);
        }
        MaybeDirectHandle::from_handle::<String>(Self::new_cons_string_string_2::<LocalIsolate>(
            this,
            left,
            right,
            length as i32,
            is_one_byte,
            allocation,
        ))
    }

    pub unsafe fn new_cons_string_left_handle(
        this: *mut Self,
        mut left: Handle<String>,
        mut right: Handle<String>,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        // We check if the string is thin using an acquire load. This guarantees that
        // if it is thin, reading actual() is safe. The string might still
        // concurrently turn thin right after we've checked, but that's fine - we'll
        // just put ThinStrings into a ConsString, which is slightly inefficient, but
        // nothing will go wrong.
        if is_thin_string_heap_object_with_acquire_load_tag(left.deref().base, ACQUIRE_LOAD) {
            left = Handle::<String>::with_object_local_isolate(
                <Tagged<String>>::from_tagged::<InternalizedString>(ThinString::actual(
                    cast::<Tagged<String>, Tagged<ThinString>, ThinString, String>(left.deref()).arrow(),
                )),
                Self::isolate(this),
            );
        }
        if is_thin_string_heap_object_with_acquire_load_tag(right.deref().base, ACQUIRE_LOAD) {
            right = Handle::<String>::with_object_local_isolate(
                <Tagged<String>>::from_tagged::<InternalizedString>(ThinString::actual(
                    cast::<Tagged<String>, Tagged<ThinString>, ThinString, String>(right.deref()).arrow(),
                )),
                Self::isolate(this),
            );
        }
        let left_length = String::length(left.arrow().arrow());
        if left_length == 0 {
            return MaybeHandle::from_handle::<String>(right);
        }
        let right_length = String::length(right.arrow().arrow());
        if right_length == 0 {
            return MaybeHandle::from_handle::<String>(left);
        }
        let length = left_length.wrapping_add(right_length);
        if length == 2 {
            let c1 = String::get_with_local_isolate(left.arrow().arrow(), 0, Self::isolate(this));
            let c2 = String::get_with_local_isolate(right.arrow().arrow(), 0, Self::isolate(this));
            return MaybeHandle::from_handle::<String>(Self::make_or_find_two_character_string::<LocalIsolate>(
                this, c1, c2,
            ));
        }
        // Make sure that an out of memory exception is thrown if the length
        // of the new cons string is too large.
        if length > String::MAX_LENGTH || length < 0 {
            let isolate = Self::isolate(this);
            LocalIsolate::throw(
                isolate,
                LocalFactory::new_invalid_string_length_error(LocalIsolate::factory(isolate)).deref_object(),
            );
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let left_is_one_byte = String::is_one_byte_representation(left.arrow().arrow());
        let right_is_one_byte = String::is_one_byte_representation(right.arrow().arrow());
        let is_one_byte = left_is_one_byte && right_is_one_byte;
        // If the resulting string is small make a flat string.
        if length < ConsString::MIN_LENGTH {
            // Note that neither of the two inputs can be a slice because:
            // This branch doesn't handle ThinStrings correctly. But Maglev or Turbofan
            // background compilation will never end up here, because they only call
            // into this function with sufficiently long strings (see static_assert in
            // concatenate_strings).
            if is_one_byte {
                let result =
                    Self::new_raw_one_byte_string(this, length, allocation, AllocationHint::new()).to_handle_checked();
                let no_gc = PerThreadAssertScopeEmpty::<false>::new();
                rt::object!(access_guard = SharedStringAccessGuardIfNeeded::construct(Self::isolate(this)));
                let dest = SeqOneByteString::get_chars_with_access_guard(result.arrow().arrow(), no_gc, access_guard);
                // Copy left part.
                let src = String::get_direct_string_chars::<u8, ExternalOneByteString, SeqOneByteString>(
                    left.arrow().arrow(),
                    &raw const no_gc,
                    access_guard,
                );
                copy_chars_u8_u8(dest, src, left_length as usize);
                // Copy right part.
                let src = String::get_direct_string_chars::<u8, ExternalOneByteString, SeqOneByteString>(
                    right.arrow().arrow(),
                    &raw const no_gc,
                    access_guard,
                );
                copy_chars_u8_u8(dest.offset(left_length as isize), src, right_length as usize);
                return MaybeHandle::from_handle::<SeqOneByteString>(result);
            }
            let result =
                Self::new_raw_two_byte_string(this, length, allocation, AllocationHint::new()).to_handle_checked();
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            rt::object!(access_guard = SharedStringAccessGuardIfNeeded::construct(Self::isolate(this)));
            let sink = SeqTwoByteString::get_chars_with_access_guard(result.arrow().arrow(), no_gc, access_guard);
            String::write_to_flat_with_access_guard::<u16>(
                left.deref(),
                sink,
                0,
                String::length(left.arrow().arrow()),
                access_guard,
            );
            String::write_to_flat_with_access_guard::<u16>(
                right.deref(),
                sink.offset(String::length(left.arrow().arrow()) as isize),
                0,
                String::length(right.arrow().arrow()),
                access_guard,
            );
            return MaybeHandle::from_handle::<SeqTwoByteString>(result);
        }
        MaybeHandle::from_handle::<String>(Self::new_cons_string_string_2::<LocalIsolate>(
            this,
            DirectHandle::<String>::from_handle(left),
            DirectHandle::<String>::from_handle(right),
            length as i32,
            is_one_byte,
            allocation,
        ))
    }

    pub unsafe fn lookup_single_character_string_from_code(this: *mut Self, code: u16) -> Handle<String> {
        if code as i32 <= String::MAX_ONE_BYTE_CHAR_CODE {
            return cast::<Handle<Object>, Handle<String>, String, Object>(LocalIsolate::root_handle(
                Self::isolate(this),
                RootsTable::single_character_string_index(code as i32),
            ));
        }
        let mut buffer: [u16; 1] = [code];
        Handle::from_handle::<InternalizedString>(Self::internalize_string_u16::<LocalIsolate>(
            this,
            ConstVector::<u16>::with_data(&raw mut buffer as *const u16, 1),
        ))
    }

    pub unsafe fn new_string_from_one_byte(
        this: *mut Self,
        string: ConstVector<u8>,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        let length = string.size();
        if length == 0 {
            return MaybeHandle::from_handle::<InternalizedString>(Self::empty_string(this));
        }
        if length == 1 {
            return MaybeHandle::from_handle::<String>(Self::lookup_single_character_string_from_code(
                this,
                *string.index(0) as u16,
            ));
        }
        if length > String::MAX_LENGTH as usize {
            let isolate = Self::isolate(this);
            LocalIsolate::throw(
                isolate,
                LocalFactory::new_invalid_string_length_error(LocalIsolate::factory(isolate)).deref_object(),
            );
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let length_uint32 = length as u32;
        let mut result = Handle::<SeqOneByteString>::new();
        if !Self::new_raw_one_byte_string(this, length_uint32, allocation, AllocationHint::new()).to(&raw mut result) {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        // Copy the characters into the new object.
        // SharedStringAccessGuardIfNeeded is not_needed because {result} is freshly
        // allocated and hasn't escaped the factory yet, so it can't be concurrently
        // accessed.
        {
            rt::temp!(t, SharedStringAccessGuardIfNeeded);
            let object =
                cast::<Tagged<SeqOneByteString>, Tagged<SeqOneByteString>, SeqOneByteString, SeqOneByteString>(
                    result.deref(),
                )
                .arrow();
            SharedStringAccessGuardIfNeeded::not_needed(t.p());
            copy_chars_u8_u8(
                SeqOneByteString::get_chars_with_access_guard(object, no_gc, t.live()),
                string.begin(),
                length,
            );
        }
        MaybeHandle::from_handle::<SeqOneByteString>(result)
    }

    pub unsafe fn double_to_string(
        this: *mut Self,
        value: f64,
        canonicalize: bool,
        mode: NumberCacheMode,
    ) -> Handle<String> {
        if canonicalize {
            // Try to canonicalize doubles.
            let mut smi_value: i32 = 0;
            if double_to_smi_integer(value, &raw mut smi_value) {
                return Self::smi_to_string(this, Smi::from_int(smi_value), mode);
            }
        }
        // LocalFactory does not have access to number string cache, only
        // main thread Factory does (since it's a mutable root).
        let result: Handle<String> = if value == 0.0 {
            Handle::<String>::from_handle::<InternalizedString>(Self::zero_string::<LocalIsolate>(this))
        } else if isnan_f64(value) {
            Handle::<String>::from_handle::<InternalizedString>(Self::nan_string::<LocalIsolate>(this))
        } else {
            rt::local!(arr, [i8; NUMBER_TO_STRING_BUFFER_SIZE as usize]);
            let buffer = Vector::<i8>::with_data(arr as *mut i8, rt::len(arr));
            let string = double_to_string_view(value, buffer);
            string_view_to_string::<LocalFactory>(this, string, mode)
        };
        result
    }

    #[inline]
    pub unsafe fn smi_to_string(this: *mut Self, number: TaggedSmi, mode: NumberCacheMode) -> Handle<String> {
        // LINT.IfChange(CheckPreallocatedNumberStrings)
        let index = number.value();
        if (index as u32) < PREALLOCATED_NUMBER_STRING_TABLE_SIZE {
            return handle_local_isolate::<Tagged<String>, String>(
                cast::<TaggedObject, Tagged<String>, String, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                    Self::preallocated_number_string_table::<LocalIsolate>(this).arrow().arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    index as u32,
                )),
                Self::isolate(this),
            );
        }
        // LINT.ThenChange(/src/codegen/code-stub-assembler.cc:CheckPreallocatedNumberStrings)

        // LocalFactory does not have access to the number_string_cache, only
        // main thread Factory does (since it's a mutable root).
        let result: Handle<String> = {
            rt::local!(arr, [i8; NUMBER_TO_STRING_BUFFER_SIZE as usize]);
            let buffer = Vector::<i8>::with_data(arr as *mut i8, rt::len(arr));
            let string = int_to_string_view(number.value(), buffer);
            string_view_to_string::<LocalFactory>(this, string, mode)
        };
        // Compute the hash here (rather than letting the caller take care of it) so
        // that the "cache hit" case above doesn't have to bother with it.
        let raw = result.deref();
        if Name::raw_hash_field(raw.arrow() as *const Name) == Name::EMPTY_HASH_FIELD as u32 && number.value() >= 0 {
            let raw_hash_field = StringHasher::make_array_index_hash_with_seed(
                number.value() as u32,
                String::length(raw.arrow()),
                HashSeed::from_read_only_roots(Self::read_only_roots(this)),
            );
            Name::set_raw_hash_field(raw.arrow() as *mut Name, raw_hash_field);
        }
        result
    }

    pub unsafe fn allocate_raw_array(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        hint: AllocationHint,
        alignment: AllocationAlignment,
    ) -> TaggedHeapObject {
        let result = Self::allocate_raw(this, size, allocation, alignment, hint);
        if size
            > Heap::max_regular_heap_object_size(
                LocalHeap::as_heap(LocalIsolate::heap(Self::isolate(this))),
                allocation,
            )
            && (*V8_FLAGS.p()).use_marking_progress_bar.to_bool()
        {
            MarkingProgressTracker::enable(
                MutablePage::marking_progress_tracker(LargePage::from_heap_object(
                    LocalIsolate::get_main_thread_isolate_unsafe(Self::isolate(this)),
                    result,
                ) as *mut MutablePage),
                size as usize,
            );
        }
        result
    }

    pub unsafe fn allocate_raw_with_immortal_map(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        map: Tagged<Map>,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        // TODO(delphick): Potentially you could also pass an immortal immovable Map
        // from OLD_SPACE here, like external_map or message_object_map, but currently
        // no one does so this check is sufficient.
        let result = Self::allocate_raw(this, size, allocation, alignment, hint);
        HeapObject::set_map_after_allocation::<LocalIsolate>(
            result.arrow(),
            Self::isolate(this),
            map,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        result
    }

    pub unsafe fn new_js_dispatch_handle(
        this: *mut Self,
        mut parameter_count: u16,
        mut code: DirectHandle<Code>,
        mut space: *mut ExternalEntityTableSpace<JSDispatchEntry, 536870912>,
    ) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        let jdt = LocalIsolate::js_dispatch_table(Self::isolate(this));
        let mut result = JSDispatchTable::try_allocate_and_initialize_entry(jdt, space, parameter_count, code.deref());
        if result.to_bool() {
            return *OptionalJSDispatchHandle::deref_mut(&raw mut result);
        }
        let allocate_callback = NewJSDispatchHandleClosure::<LocalFactory> {
            result: &raw mut result,
            jdt,
            space: &raw mut space,
            parameter_count: &raw mut parameter_count,
            code: &raw mut code,
            _of: std::marker::PhantomData,
        };
        // Dispatch entries are only freed on major GCs.
        let type_ = AllocationType::Old;
        let allocator = LocalHeap::allocator(LocalIsolate::heap(Self::isolate(this)));
        HeapAllocator::retry_custom_allocate_or_fail(
            allocator,
            FunctionRef::<unsafe fn(usize) -> bool>::new::<NewJSDispatchHandleClosure<LocalFactory>>(
                &raw const allocate_callback,
            ),
            type_,
            GarbageCollectionReason::AllocationFailure,
        );
        *OptionalJSDispatchHandle::deref_mut(&raw mut result)
    }
}

impl<Impl: Copy> FactoryBase<Impl> {
    #[inline]
    pub unsafe fn new_string_from_ascii_checked(
        this: *mut Self,
        str_: *const i8,
        allocation: AllocationType,
    ) -> Handle<String>
    where
        Self: NewStringFromOneByte,
    {
        <Self as NewStringFromOneByte>::new_string_from_one_byte(this, one_byte_vector(str_), allocation)
            .to_handle_checked()
    }

    #[inline]
    pub unsafe fn new_string_from_ascii_checked_string_view(
        this: *mut Self,
        str_: basic_string_view<i8, CharTraitsI8>,
        allocation: AllocationType,
    ) -> Handle<String>
    where
        Self: NewStringFromOneByte,
    {
        <Self as NewStringFromOneByte>::new_string_from_one_byte(
            this,
            one_byte_vector_with_length(str_.data(), str_.length()),
            allocation,
        )
        .to_handle_checked()
    }

    #[inline]
    pub unsafe fn new_cons_string(
        this: *mut Self,
        left: Handle<InternalizedString>,
        right: Handle<String>,
        allocation: AllocationType,
    ) -> MaybeHandle<String>
    where
        Self: NewConsString,
    {
        <Self as NewConsString>::new_cons_string(
            this,
            Handle::<String>::from_handle::<InternalizedString>(left),
            right,
            allocation,
        )
    }

    #[inline]
    pub unsafe fn impl_(this: *mut Self) -> *mut Impl { this as *mut Impl }

    #[inline]
    pub unsafe fn a_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::a_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn aggregate_error_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::aggregate_error_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn arguments_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::arguments_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn array_buffer_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::array_buffer_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn array_iterator_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::array_iterator_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn array_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::array_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn b_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::b_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn bigint64_array_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::bigint64_array_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn bigint_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::bigint_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn big_uint64_array_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::big_uint64_array_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn boolean_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::boolean_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn c_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::c_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn compile_error_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::compile_error_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn d_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::d_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn date_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::date_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn deferred_module_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::deferred_module_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn e_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::e_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn error_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::error_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn eval_error_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::eval_error_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn f_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::f_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn finalization_registry_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::finalization_registry_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn float16_array_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::float16_array_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn float32_array_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::float32_array_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn float64_array_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::float64_array_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn function_prototype_apply_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::function_prototype_apply_string(<T as isolate::RootsTable>::roots_table(<Self as Isolate<
                T,
            >>::isolate(
                this
            ))),
        )
    }

    #[inline]
    pub unsafe fn function_prototype_call_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::function_prototype_call_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn function_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::function_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn g_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::g_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn generator_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::generator_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn h_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::h_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn i_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::i_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn infinity_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::infinity_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn int16_array_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::int16_array_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn int32_array_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::int32_array_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn int8_array_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::int8_array_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn invalid_date_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::invalid_date_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn iterator_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::iterator_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn j_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::j_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn k_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::k_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn l_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::l_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn link_error_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::link_error_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn m_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::m_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn map_iterator_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::map_iterator_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn map_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::map_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn module_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::module_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn nfc_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::nfc_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn nfd_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::nfd_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn nfkc_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::nfkc_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn nfkd_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::nfkd_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn n_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::n_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn nan_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::nan_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn number_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::number_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn o_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::o_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn object_prototype_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::object_prototype_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn object_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::object_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn p_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::p_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn promise_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::promise_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn proxy_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::proxy_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn q_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::q_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn r_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::r_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn range_error_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::range_error_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn reference_error_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::reference_error_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn reflect_get_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::reflect_get_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn reflect_has_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::reflect_has_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn regexp_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::regexp_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn resizable_array_buffer_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::resizable_array_buffer_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn runtime_error_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::runtime_error_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn s_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::s_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn script_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::script_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn segment_iterator_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::segment_iterator_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn segments_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::segments_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn set_iterator_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::set_iterator_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn set_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::set_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn shadow_realm_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::shadow_realm_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn shared_array_buffer_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::shared_array_buffer_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn string_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::string_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn suppressed_error_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::suppressed_error_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn suspend_error_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::suspend_error_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn symbol_iterator_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::symbol_iterator_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn symbol_match_all_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::symbol_match_all_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn symbol_replace_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::symbol_replace_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn symbol_species_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::symbol_species_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn symbol_split_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::symbol_split_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn symbol_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::symbol_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn syntax_error_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::syntax_error_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn t_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::t_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn type_error_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::type_error_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn typed_array_length_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::typed_array_length_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn uri_error_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::uri_error_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn utc_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::utc_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn u_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::u_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uint16_array_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::uint16_array_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uint32_array_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::uint32_array_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uint8_array_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::uint8_array_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uint8_clamped_array_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::uint8_clamped_array_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn v_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::v_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn w_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::w_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn weak_map_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::weak_map_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn weak_ref_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::weak_ref_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn weak_set_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::weak_set_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn web_assembly_exception_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::web_assembly_exception_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn web_assembly_module_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::web_assembly_module_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn x_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::x_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn y_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::y_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn z_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::z_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn a_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::a_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn access_check_info_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::access_check_info_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn accessor_info_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::accessor_info_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn accessor_pair_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::accessor_pair_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn accounting_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::accounting_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn add_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::add_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn adopt_text_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::adopt_text_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn aliased_arguments_entry_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::aliased_arguments_entry_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn allocation_site_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::allocation_site_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn alphabet_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::alphabet_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn always_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::always_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ampersand_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ampersand_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn anonymous_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::anonymous_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn apply_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::apply_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn approximately_sign_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::approximately_sign_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn arguments_marker<T: Copy>(this: *mut Self) -> Handle<ArgumentsMarker>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<ArgumentsMarker>::from_handle::<ReadOnly<ArgumentsMarker>>(RootsTable::arguments_marker(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn arguments_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::arguments_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn arguments_to_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::arguments_to_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn array_boilerplate_description_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::array_boilerplate_description_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn array_buffer_wasm_memory_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::array_buffer_wasm_memory_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn array_list_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::array_list_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn array_to_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::array_to_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn as_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::as_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_ack_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_ack_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_bel_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_bel_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_bs_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_bs_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_can_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_can_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_cr_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_cr_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_dc1_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_dc1_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_dc2_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_dc2_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_dc3_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_dc3_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_dc4_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_dc4_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_del_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_del_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_dle_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_dle_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_em_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_em_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_enq_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_enq_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_eot_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_eot_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_esc_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_esc_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_etb_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_etb_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_etx_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_etx_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_ff_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_ff_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_fs_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_fs_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_gs_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_gs_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_ht_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_ht_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_lf_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_lf_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_nak_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_nak_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_nul_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_nul_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_rs_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_rs_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_si_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_si_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_so_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_so_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_soh_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_soh_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_stx_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_stx_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_sub_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_sub_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_syn_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_syn_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_us_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_us_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_vt_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ascii_vt_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn assert_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::assert_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn asterisk_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::asterisk_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn async_dispose_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::async_dispose_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn async_generator_request_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::async_generator_request_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn async_iterator_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::async_iterator_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn async_resume_task_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::async_resume_task_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn async_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::async_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn at_sign_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::at_sign_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn atom_regexp_data_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::atom_regexp_data_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn auto_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::auto_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn b_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::b_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn backslash_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::backslash_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn backtick_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::backtick_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn base_name_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::base_name_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn basic_block_counters_marker<T: Copy>(this: *mut Self) -> Handle<BasicBlockCountersMarker>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<BasicBlockCountersMarker>::from_handle::<ReadOnly<BasicBlockCountersMarker>>(
            RootsTable::basic_block_counters_marker(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn bigint_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::bigint_map(<T as isolate::RootsTable>::roots_table(
            <Self as Isolate<T>>::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn bigint_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::bigint_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn bind_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::bind_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn blank_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::blank_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn boolean_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::boolean_map(<T as isolate::RootsTable>::roots_table(
            <Self as Isolate<T>>::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn boolean_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::boolean_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn boolean_to_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::boolean_to_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn bound__string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::bound__string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn break_type_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::break_type_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn break_point_info_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::break_point_info_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn break_point_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::break_point_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn buffer_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::buffer_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn byte_array_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::byte_array_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn byte_length_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::byte_length_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn byte_offset_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::byte_offset_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn bytecode_array_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::bytecode_array_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn bytecode_wrapper_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::bytecode_wrapper_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn c_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::c_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn calendar_id_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::calendar_id_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn calendar_name_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::calendar_name_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn calendars_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::calendars_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn call_site_info_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::call_site_info_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn callable_task_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::callable_task_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn callback_task_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::callback_task_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn callee_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::callee_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn caller_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::caller_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn cardinal_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::cardinal_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn caret_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::caret_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn cause_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::cause_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ceil_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ceil_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn cell_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::cell_map(<T as isolate::RootsTable>::roots_table(
            <Self as Isolate<T>>::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn character_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::character_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn class_boilerplate_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::class_boilerplate_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn class_fields_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::class_fields_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn class_positions_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::class_positions_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn class_positions_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::class_positions_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn close_brace_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::close_brace_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn close_bracket_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::close_bracket_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn close_parenthesis_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::close_parenthesis_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn closure_feedback_cell_array_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::closure_feedback_cell_array_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn code_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::code_map(<T as isolate::RootsTable>::roots_table(
            <Self as Isolate<T>>::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn code_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::code_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn code_wrapper_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::code_wrapper_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn collations_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::collations_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn colon_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::colon_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn column_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::column_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn comma_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::comma_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn compact_display_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::compact_display_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn compact_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::compact_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn compare_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::compare_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn computed_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::computed_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn configurable_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::configurable_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn conjunction_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::conjunction_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn cons_one_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::cons_one_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn cons_two_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::cons_two_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn console_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::console_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn constrain_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::constrain_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn construct_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::construct_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn context_cell_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::context_cell_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn coverage_info_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::coverage_info_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn cpp_gc_managed_base_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::cpp_gc_managed_base_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn cpp_heap_external_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::cpp_heap_external_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn currency_display_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::currency_display_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn currency_sign_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::currency_sign_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn currency_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::currency_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn current_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::current_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn d_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::d_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn date_add_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::date_add_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn date_from_fields_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::date_from_fields_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn date_style_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::date_style_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn date_time_field_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::date_time_field_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn date_until_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::date_until_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn date_to_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::date_to_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn day_of_week_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::day_of_week_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn day_of_year_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::day_of_year_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn day_period_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::day_period_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn day_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::day_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn days_display_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::days_display_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn days_in_month_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::days_in_month_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn days_in_week_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::days_in_week_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn days_in_year_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::days_in_year_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn days_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::days_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn debug_info_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::debug_info_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn debug_script_scope_info_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::debug_script_scope_info_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn decimal_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::decimal_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn default_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::default_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn defer_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::defer_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn define_property_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::define_property_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn delete_property_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::delete_property_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn descriptor_array_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::descriptor_array_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn detached_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::detached_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn detached_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::detached_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dialect_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::dialect_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dictionary_template_info_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::dictionary_template_info_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn digital_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::digital_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn direction_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::direction_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn disambiguation_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::disambiguation_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn disjunction_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::disjunction_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dispose_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::dispose_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn disposed_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::disposed_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dollar_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::dollar_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn done_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::done_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_all_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::dot_all_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_brand_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::dot_brand_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_catch_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::dot_catch_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_default_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::dot_default_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_for_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::dot_for_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_generator_object_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::dot_generator_object_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn dot_home_object_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::dot_home_object_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_new_target_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::dot_new_target_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_repl_result_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::dot_repl_result_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_result_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::dot_result_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_static_home_object_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::dot_static_home_object_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn dot_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::dot_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_switch_tag_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::dot_switch_tag_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_this_function_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::dot_this_function_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn double_quotes_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::double_quotes_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn double_string_cache_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::double_string_cache_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn e_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::e_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn eight_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::eight_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn element_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::element_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn elements_transition_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::elements_transition_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn embedder_data_array_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::embedder_data_array_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_array_boilerplate_description<T: Copy>(this: *mut Self) -> Handle<ArrayBoilerplateDescription>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<ArrayBoilerplateDescription>::from_handle::<ReadOnly<ArrayBoilerplateDescription>>(
            RootsTable::empty_array_boilerplate_description(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn empty_array_list<T: Copy>(this: *mut Self) -> Handle<ArrayList>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<ArrayList>::from_handle::<ReadOnly<ArrayList>>(RootsTable::empty_array_list(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_byte_array<T: Copy>(this: *mut Self) -> Handle<ByteArray>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<ByteArray>::from_handle::<ReadOnly<ByteArray>>(RootsTable::empty_byte_array(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_closure_feedback_cell_array<T: Copy>(this: *mut Self) -> Handle<ClosureFeedbackCellArray>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<ClosureFeedbackCellArray>::from_handle::<ReadOnly<ClosureFeedbackCellArray>>(
            RootsTable::empty_closure_feedback_cell_array(<T as isolate::RootsTable>::roots_table(<Self as Isolate<
                T,
            >>::isolate(
                this
            ))),
        )
    }

    #[inline]
    pub unsafe fn empty_descriptor_array<T: Copy>(this: *mut Self) -> Handle<DescriptorArray>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<DescriptorArray>::from_handle::<ReadOnly<DescriptorArray>>(RootsTable::empty_descriptor_array(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_feedback_metadata<T: Copy>(this: *mut Self) -> Handle<FeedbackMetadata>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<FeedbackMetadata>::from_handle::<ReadOnly<FeedbackMetadata>>(RootsTable::empty_feedback_metadata(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_function_scope_info<T: Copy>(this: *mut Self) -> Handle<ScopeInfo>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<ScopeInfo>::from_handle::<ReadOnly<ScopeInfo>>(RootsTable::empty_function_scope_info(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_object_boilerplate_description<T: Copy>(this: *mut Self) -> Handle<ObjectBoilerplateDescription>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<ObjectBoilerplateDescription>::from_handle::<ReadOnly<ObjectBoilerplateDescription>>(
            RootsTable::empty_object_boilerplate_description(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn empty_ordered_hash_map<T: Copy>(this: *mut Self) -> Handle<OrderedHashMap>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<OrderedHashMap>::from_handle::<ReadOnly<OrderedHashMap>>(RootsTable::empty_ordered_hash_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_ordered_hash_set<T: Copy>(this: *mut Self) -> Handle<OrderedHashSet>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<OrderedHashSet>::from_handle::<ReadOnly<OrderedHashSet>>(RootsTable::empty_ordered_hash_set(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_ordered_property_dictionary<T: Copy>(this: *mut Self) -> Handle<OrderedNameDictionary>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<OrderedNameDictionary>::from_handle::<ReadOnly<OrderedNameDictionary>>(
            RootsTable::empty_ordered_property_dictionary(<T as isolate::RootsTable>::roots_table(<Self as Isolate<
                T,
            >>::isolate(
                this
            ))),
        )
    }

    #[inline]
    pub unsafe fn empty_property_array<T: Copy>(this: *mut Self) -> Handle<PropertyArray>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<PropertyArray>::from_handle::<ReadOnly<PropertyArray>>(RootsTable::empty_property_array(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_property_dictionary<T: Copy>(this: *mut Self) -> Handle<NameDictionary>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<NameDictionary>::from_handle::<ReadOnly<NameDictionary>>(RootsTable::empty_property_dictionary(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_scope_info<T: Copy>(this: *mut Self) -> Handle<ScopeInfo>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<ScopeInfo>::from_handle::<ReadOnly<ScopeInfo>>(RootsTable::empty_scope_info(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_slow_element_dictionary<T: Copy>(this: *mut Self) -> Handle<NumberDictionary>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<NumberDictionary>::from_handle::<ReadOnly<NumberDictionary>>(
            RootsTable::empty_slow_element_dictionary(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn empty_swiss_property_dictionary<T: Copy>(this: *mut Self) -> Handle<SwissNameDictionary>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<SwissNameDictionary>::from_handle::<ReadOnly<SwissNameDictionary>>(
            RootsTable::empty_swiss_property_dictionary(<T as isolate::RootsTable>::roots_table(<Self as Isolate<
                T,
            >>::isolate(
                this
            ))),
        )
    }

    #[inline]
    pub unsafe fn empty_symbol_table<T: Copy>(this: *mut Self) -> Handle<RegisteredSymbolTable>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<RegisteredSymbolTable>::from_handle::<ReadOnly<RegisteredSymbolTable>>(RootsTable::empty_symbol_table(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_weak_array_list<T: Copy>(this: *mut Self) -> Handle<WeakArrayList>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<WeakArrayList>::from_handle::<ReadOnly<WeakArrayList>>(RootsTable::empty_weak_array_list(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_weak_fixed_array<T: Copy>(this: *mut Self) -> Handle<WeakFixedArray>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<WeakFixedArray>::from_handle::<ReadOnly<WeakFixedArray>>(RootsTable::empty_weak_fixed_array(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn end_range_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::end_range_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn engineering_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::engineering_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn enum_cache_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::enum_cache_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn enumerable_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::enumerable_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ephemeron_hash_table_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::ephemeron_hash_table_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn epoch_milliseconds_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::epoch_milliseconds_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn epoch_nanoseconds_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::epoch_nanoseconds_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn equals_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::equals_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn era_year_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::era_year_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn era_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::era_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn error_end_pos_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::error_end_pos_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn error_message_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::error_message_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn error_script_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::error_script_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn error_stack_data_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::error_stack_data_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn error_stack_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::error_stack_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn error_start_pos_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::error_start_pos_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn error_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::error_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn error_to_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::error_to_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn errors_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::errors_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn eval_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::eval_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn except_zero_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::except_zero_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn exception<T: Copy>(this: *mut Self) -> Handle<ExceptionHole>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<ExceptionHole>::from_handle::<ReadOnly<ExceptionHole>>(RootsTable::exception(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn exception_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::exception_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn exclamation_mark_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::exclamation_mark_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn exec_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::exec_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn expand_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::expand_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn exponent_integer_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::exponent_integer_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn exponent_minus_sign_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::exponent_minus_sign_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn exponent_separator_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::exponent_separator_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn external_internalized_one_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::external_internalized_one_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn external_internalized_two_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::external_internalized_two_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn external_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::external_map(<T as isolate::RootsTable>::roots_table(
            <Self as Isolate<T>>::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn external_one_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::external_one_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn external_two_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::external_two_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn f_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::f_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn fallback_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::fallback_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn false_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::false_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn feedback_metadata_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::feedback_metadata_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn feedback_vector_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::feedback_vector_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn fields_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::fields_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn first_day_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::first_day_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn first_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::first_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn five_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::five_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn fixed_cow_array_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::fixed_cow_array_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn fixed_double_array_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::fixed_double_array_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn flags_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::flags_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn floor_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::floor_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn for_in_enumerator_holder_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::for_in_enumerator_holder_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn foreign_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::foreign_map(<T as isolate::RootsTable>::roots_table(
            <Self as Isolate<T>>::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn format_matcher_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::format_matcher_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn format_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::format_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn four_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::four_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn fraction_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::fraction_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn fractional_digits_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::fractional_digits_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn fractional_second_digits_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::fractional_second_digits_string(<T as isolate::RootsTable>::roots_table(<Self as Isolate<
                T,
            >>::isolate(
                this
            ))),
        )
    }

    #[inline]
    pub unsafe fn fractional_second_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::fractional_second_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn free_space_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::free_space_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn from_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::from_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn frozen_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::frozen_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn full_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::full_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn function_native_code_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::function_native_code_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn function_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::function_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn function_template_info_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::function_template_info_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn function_template_rare_data_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::function_template_rare_data_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn function_to_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::function_to_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn g_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::g_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn get_offset_nanoseconds_for_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::get_offset_nanoseconds_for_string(<T as isolate::RootsTable>::roots_table(<Self as Isolate<
                T,
            >>::isolate(
                this
            ))),
        )
    }

    #[inline]
    pub unsafe fn get_own_property_descriptor_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::get_own_property_descriptor_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn get_possible_instants_for_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::get_possible_instants_for_string(<T as isolate::RootsTable>::roots_table(<Self as Isolate<
                T,
            >>::isolate(
                this
            ))),
        )
    }

    #[inline]
    pub unsafe fn get_prototype_of_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::get_prototype_of_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn get_time_zone_transition_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::get_time_zone_transition_string(<T as isolate::RootsTable>::roots_table(<Self as Isolate<
                T,
            >>::isolate(
                this
            ))),
        )
    }

    #[inline]
    pub unsafe fn get_space_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::get_space_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn global_this_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::global_this_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn global_dictionary_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::global_dictionary_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn global_property_cell_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::global_property_cell_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn global_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::global_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn global_this_binding_scope_info<T: Copy>(this: *mut Self) -> Handle<ScopeInfo>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<ScopeInfo>::from_handle::<ReadOnly<ScopeInfo>>(RootsTable::global_this_binding_scope_info(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn granularity_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::granularity_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn grapheme_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::grapheme_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn greater_than_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::greater_than_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn group_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::group_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn groups_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::groups_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn growable_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::growable_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn h11_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::h11_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn h12_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::h12_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn h23_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::h23_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn h24_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::h24_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn h_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::h_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn half_ceil_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::half_ceil_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn half_even_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::half_even_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn half_expand_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::half_expand_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn half_floor_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::half_floor_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn half_trunc_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::half_trunc_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn has_indices_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::has_indices_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn has_instance_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::has_instance_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn has_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::has_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn hash_seed<T: Copy>(this: *mut Self) -> Handle<HashSeedWrapper>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<HashSeedWrapper>::from_handle::<ReadOnly<HashSeedWrapper>>(RootsTable::hash_seed(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn hash_seed_wrapper_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::hash_seed_wrapper_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn hash_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::hash_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn hash_table_hole_value<T: Copy>(this: *mut Self) -> Handle<HashTableHole>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<HashTableHole>::from_handle::<ReadOnly<HashTableHole>>(RootsTable::hash_table_hole_value(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn hash_table_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::hash_table_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn hole_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::hole_map(<T as isolate::RootsTable>::roots_table(
            <Self as Isolate<T>>::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn hole_nan_value<T: Copy>(this: *mut Self) -> Handle<HeapNumber>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<HeapNumber>::from_handle::<ReadOnly<HeapNumber>>(RootsTable::hole_nan_value(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn hour12_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::hour12_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn hour_cycles_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::hour_cycles_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn hour_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::hour_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn hours_display_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::hours_display_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn hours_in_day_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::hours_in_day_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn hours_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::hours_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn i_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::i_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn id_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::id_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ideo_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ideo_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ignore_case_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ignore_case_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ignore_punctuation_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::ignore_punctuation_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn illegal_access_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::illegal_access_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn illegal_argument_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::illegal_argument_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn immutable_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::immutable_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn in_leap_year_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::in_leap_year_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn index_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::index_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn indices_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::indices_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn infinity_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::infinity_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn infinity_value<T: Copy>(this: *mut Self) -> Handle<HeapNumber>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<HeapNumber>::from_handle::<ReadOnly<HeapNumber>>(RootsTable::infinity_value(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn input_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::input_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn instance_members_initializer_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::instance_members_initializer_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn instruction_stream_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::instruction_stream_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn integer_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::integer_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn interceptor_info_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::interceptor_info_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn internalized_one_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::internalized_one_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn internalized_two_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::internalized_two_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn interpreter_data_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::interpreter_data_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn interpreter_trampoline_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::interpreter_trampoline_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn intl_fallback_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::intl_fallback_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn invalid_prototype_validity_cell<T: Copy>(this: *mut Self) -> Handle<Cell>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Cell>::from_handle::<ReadOnly<Cell>>(RootsTable::invalid_prototype_validity_cell(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ir_regexp_data_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::ir_regexp_data_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn is_extensible_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::is_extensible_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn is_word_like_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::is_word_like_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn is_concat_spreadable_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::is_concat_spreadable_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn iso8601_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::iso8601_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn iso_day_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::iso_day_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn iso_hour_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::iso_hour_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn iso_microsecond_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::iso_microsecond_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn iso_millisecond_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::iso_millisecond_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn iso_minute_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::iso_minute_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn iso_month_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::iso_month_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn iso_nanosecond_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::iso_nanosecond_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn iso_second_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::iso_second_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn iso_year_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::iso_year_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn j_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::j_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn js_memory_estimate_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::js_memory_estimate_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn js_memory_range_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::js_memory_range_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn k_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::k_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn kana_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::kana_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn keys_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::keys_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn l_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::l_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn language_display_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::language_display_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn language_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::language_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn largest_unit_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::largest_unit_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn last_index_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::last_index_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn last_chunk_handling_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::last_chunk_handling_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn latin1_80_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_80_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_81_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_81_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_82_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_82_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_83_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_83_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_84_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_84_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_85_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_85_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_86_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_86_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_87_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_87_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_88_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_88_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_89_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_89_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_8a_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_8a_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_8b_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_8b_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_8c_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_8c_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_8d_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_8d_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_8e_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_8e_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_8f_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_8f_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_90_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_90_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_91_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_91_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_92_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_92_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_93_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_93_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_94_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_94_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_95_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_95_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_96_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_96_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_97_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_97_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_98_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_98_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_99_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_99_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_9a_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_9a_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_9b_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_9b_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_9c_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_9c_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_9d_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_9d_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_9e_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_9e_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_9f_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_9f_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_a0_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_a0_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_a1_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_a1_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_a2_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_a2_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_a3_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_a3_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_a4_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_a4_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_a5_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_a5_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_a6_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_a6_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_a7_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_a7_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_a8_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_a8_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_a9_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_a9_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_aa_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_aa_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ab_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_ab_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ac_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_ac_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ad_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_ad_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ae_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_ae_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_af_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_af_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_b0_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_b0_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_b1_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_b1_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_b2_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_b2_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_b3_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_b3_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_b4_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_b4_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_b5_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_b5_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_b6_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_b6_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_b7_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_b7_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_b8_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_b8_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_b9_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_b9_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ba_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_ba_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_bb_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_bb_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_bc_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_bc_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_bd_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_bd_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_be_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_be_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_bf_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_bf_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_c0_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_c0_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_c1_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_c1_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_c2_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_c2_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_c3_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_c3_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_c4_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_c4_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_c5_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_c5_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_c6_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_c6_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_c7_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_c7_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_c8_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_c8_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_c9_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_c9_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ca_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_ca_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_cb_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_cb_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_cc_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_cc_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_cd_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_cd_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ce_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_ce_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_cf_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_cf_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_d0_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_d0_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_d1_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_d1_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_d2_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_d2_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_d3_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_d3_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_d4_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_d4_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_d5_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_d5_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_d6_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_d6_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_d7_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_d7_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_d8_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_d8_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_d9_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_d9_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_da_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_da_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_db_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_db_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_dc_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_dc_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_dd_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_dd_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_de_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_de_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_df_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_df_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_e0_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_e0_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_e1_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_e1_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_e2_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_e2_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_e3_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_e3_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_e4_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_e4_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_e5_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_e5_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_e6_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_e6_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_e7_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_e7_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_e8_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_e8_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_e9_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_e9_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ea_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_ea_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_eb_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_eb_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ec_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_ec_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ed_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_ed_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ee_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_ee_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ef_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_ef_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_f0_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_f0_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_f1_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_f1_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_f2_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_f2_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_f3_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_f3_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_f4_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_f4_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_f5_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_f5_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_f6_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_f6_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_f7_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_f7_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_f8_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_f8_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_f9_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_f9_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_fa_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_fa_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_fb_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_fb_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_fc_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_fc_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_fd_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_fd_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_fe_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_fe_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ff_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::latin1_ff_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn less_precision_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::less_precision_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn less_than_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::less_than_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn let_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::let_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn letter_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::letter_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn line_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::line_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn linear_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::linear_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn list_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::list_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn literal_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::literal_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn load_handler1_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::load_handler1_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn load_handler2_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::load_handler2_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn load_handler3_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::load_handler3_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn load_handler4_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::load_handler4_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn load_handler5_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::load_handler5_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn locale_matcher_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::locale_matcher_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn locale_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::locale_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn long_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::long_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn loose_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::loose_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn lower_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::lower_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ltr_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ltr_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn m_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::m_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn many_closures_cell<T: Copy>(this: *mut Self) -> Handle<FeedbackCell>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<FeedbackCell>::from_handle::<ReadOnly<FeedbackCell>>(RootsTable::many_closures_cell(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn many_closures_cell_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::many_closures_cell_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn match_all_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::match_all_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn match_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::match_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn max_byte_length_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::max_byte_length_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn max_safe_integer<T: Copy>(this: *mut Self) -> Handle<HeapNumber>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<HeapNumber>::from_handle::<ReadOnly<HeapNumber>>(RootsTable::max_safe_integer(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn max_uint_32<T: Copy>(this: *mut Self) -> Handle<HeapNumber>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<HeapNumber>::from_handle::<ReadOnly<HeapNumber>>(RootsTable::max_uint_32(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn maximum_fraction_digits_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::maximum_fraction_digits_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn maximum_significant_digits_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::maximum_significant_digits_string(<T as isolate::RootsTable>::roots_table(<Self as Isolate<
                T,
            >>::isolate(
                this
            ))),
        )
    }

    #[inline]
    pub unsafe fn medium_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::medium_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn mega_dom_handler_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::mega_dom_handler_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn mega_dom_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::mega_dom_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn megamorphic_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::megamorphic_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn merge_fields_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::merge_fields_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn message_object_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::message_object_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn message_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::message_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn meta_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::meta_map(<T as isolate::RootsTable>::roots_table(
            <Self as Isolate<T>>::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn meta_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::meta_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn microsecond_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::microsecond_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn microseconds_display_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::microseconds_display_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn microseconds_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::microseconds_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn millisecond_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::millisecond_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn milliseconds_display_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::milliseconds_display_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn milliseconds_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::milliseconds_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn min2_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::min2_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minimal_days_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::minimal_days_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minimum_fraction_digits_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::minimum_fraction_digits_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn minimum_integer_digits_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::minimum_integer_digits_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn minimum_significant_digits_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::minimum_significant_digits_string(<T as isolate::RootsTable>::roots_table(<Self as Isolate<
                T,
            >>::isolate(
                this
            ))),
        )
    }

    #[inline]
    pub unsafe fn minus_sign_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::minus_sign_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minus_0<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::minus_0(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minus_infinity_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::minus_infinity_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minus_infinity_value<T: Copy>(this: *mut Self) -> Handle<HeapNumber>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<HeapNumber>::from_handle::<ReadOnly<HeapNumber>>(RootsTable::minus_infinity_value(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minus_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::minus_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minus_zero_value<T: Copy>(this: *mut Self) -> Handle<HeapNumber>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<HeapNumber>::from_handle::<ReadOnly<HeapNumber>>(RootsTable::minus_zero_value(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minute_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::minute_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minutes_display_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::minutes_display_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minutes_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::minutes_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn module_info_entry_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::module_info_entry_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn module_info_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::module_info_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn module_request_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::module_request_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn month_code_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::month_code_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn month_day_from_fields_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::month_day_from_fields_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn month_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::month_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn months_display_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::months_display_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn months_in_year_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::months_in_year_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn months_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::months_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn more_precision_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::more_precision_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn multiline_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::multiline_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn n_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::n_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn name_dictionary_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::name_dictionary_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn name_to_index_hash_table_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::name_to_index_hash_table_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn nan_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::nan_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn nanosecond_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::nanosecond_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn nanoseconds_display_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::nanoseconds_display_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn nanoseconds_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::nanoseconds_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn narrow_symbol_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::narrow_symbol_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn narrow_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::narrow_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn native_context_index_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::native_context_index_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn native_scope_info<T: Copy>(this: *mut Self) -> Handle<ScopeInfo>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<ScopeInfo>::from_handle::<ReadOnly<ScopeInfo>>(RootsTable::native_scope_info(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn native_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::native_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn negative_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::negative_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn never_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::never_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn next_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::next_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn nine_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::nine_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn no_closures_cell_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::no_closures_cell_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn none_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::none_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn nonextensible_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::nonextensible_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn noop_indexed_interceptor_info<T: Copy>(this: *mut Self) -> Handle<InterceptorInfo>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InterceptorInfo>::from_handle::<ReadOnly<InterceptorInfo>>(RootsTable::noop_indexed_interceptor_info(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn noop_named_interceptor_info<T: Copy>(this: *mut Self) -> Handle<InterceptorInfo>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InterceptorInfo>::from_handle::<ReadOnly<InterceptorInfo>>(RootsTable::noop_named_interceptor_info(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn normal_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::normal_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn not_equal_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::not_equal_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn not_mapped_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::not_mapped_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn notation_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::notation_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn null_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::null_map(<T as isolate::RootsTable>::roots_table(
            <Self as Isolate<T>>::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn null_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::null_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn null_to_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::null_to_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn number_dictionary_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::number_dictionary_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn number_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::number_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn number_to_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::number_to_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn numbering_systems_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::numbering_systems_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn o_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::o_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn object_boilerplate_description_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::object_boilerplate_description_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn object_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::object_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn object_template_info_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::object_template_info_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn object_to_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::object_to_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn offset_nanoseconds_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::offset_nanoseconds_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn offset_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::offset_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ok_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ok_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn on_heap_basic_block_profiler_data_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::on_heap_basic_block_profiler_data_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn one_closure_cell_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::one_closure_cell_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn one_pointer_filler_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::one_pointer_filler_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn one_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::one_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn open_brace_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::open_brace_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn open_bracket_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::open_bracket_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn open_parenthesis_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::open_parenthesis_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn optimized_out<T: Copy>(this: *mut Self) -> Handle<OptimizedOut>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<OptimizedOut>::from_handle::<ReadOnly<OptimizedOut>>(RootsTable::optimized_out(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ordered_hash_map_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::ordered_hash_map_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ordered_hash_set_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::ordered_hash_set_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ordered_name_dictionary_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::ordered_name_dictionary_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ordinal_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::ordinal_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn other_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::other_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn overflow_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::overflow_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn own_keys_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::own_keys_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn p_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::p_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn percent_sign_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::percent_sign_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn percent_sign_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::percent_sign_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn percent_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::percent_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn pipe_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::pipe_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn plain_date_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::plain_date_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn plain_time_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::plain_time_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn plus_sign_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::plus_sign_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn plus_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::plus_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn position_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::position_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn preallocated_number_string_table<T: Copy>(this: *mut Self) -> Handle<FixedArray>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<FixedArray>::from_handle::<ReadOnly<FixedArray>>(RootsTable::preallocated_number_string_table(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn preparse_data_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::preparse_data_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn prevent_extensions_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::prevent_extensions_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn private_constructor_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::private_constructor_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn promise_awaited_by_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::promise_awaited_by_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn promise_capability_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::promise_capability_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn promise_debug_message_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::promise_debug_message_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn promise_forwarding_handler_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::promise_forwarding_handler_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn promise_fulfill_reaction_job_task_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::promise_fulfill_reaction_job_task_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn promise_handled_by_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::promise_handled_by_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn promise_hole_value<T: Copy>(this: *mut Self) -> Handle<PromiseHole>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<PromiseHole>::from_handle::<ReadOnly<PromiseHole>>(RootsTable::promise_hole_value(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn promise_reaction_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::promise_reaction_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn promise_reject_reaction_job_task_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::promise_reject_reaction_job_task_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn promise_resolve_thenable_job_task_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::promise_resolve_thenable_job_task_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn promise_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::promise_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn property_array_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::property_array_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn property_cell_hole_value<T: Copy>(this: *mut Self) -> Handle<PropertyCellHole>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<PropertyCellHole>::from_handle::<ReadOnly<PropertyCellHole>>(RootsTable::property_cell_hole_value(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn property_descriptor_object_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::property_descriptor_object_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn protected_fixed_array_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::protected_fixed_array_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn protected_weak_fixed_array_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::protected_weak_fixed_array_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn proto_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::proto_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn prototype_info_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::prototype_info_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn prototype_shared_closure_info_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::prototype_shared_closure_info_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn proxy_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::proxy_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn q_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::q_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn quarter_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::quarter_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn query_colon_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::query_colon_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn question_mark_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::question_mark_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn r_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::r_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn raw_json_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::raw_json_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn raw_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::raw_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn read_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::read_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn regexp_boilerplate_description_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::regexp_boilerplate_description_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn regexp_data_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::regexp_data_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn regexp_data_wrapper_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::regexp_data_wrapper_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn regexp_match_info_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::regexp_match_info_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn regexp_result_regexp_input_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::regexp_result_regexp_input_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn regexp_result_regexp_last_index_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::regexp_result_regexp_last_index_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn regexp_to_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::regexp_to_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn region_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::region_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn registered_symbol_table_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::registered_symbol_table_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn reject_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::reject_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn related_year_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::related_year_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn relative_to_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::relative_to_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn replace_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::replace_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn resizable_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::resizable_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn resolve_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::resolve_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn return_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::return_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn revoke_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::revoke_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn rounding_increment_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::rounding_increment_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn rounding_mode_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::rounding_mode_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn rounding_priority_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::rounding_priority_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn rtl_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::rtl_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn s_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::s_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn scientific_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::scientific_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn scope_info_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::scope_info_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn script_context_table_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::script_context_table_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn script_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::script_map(<T as isolate::RootsTable>::roots_table(
            <Self as Isolate<T>>::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn script_or_module_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::script_or_module_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn script_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::script_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn sealed_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::sealed_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn search_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::search_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn second_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::second_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn seconds_display_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::seconds_display_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn seconds_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::seconds_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn segment_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::segment_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn self_reference_marker<T: Copy>(this: *mut Self) -> Handle<SelfReferenceMarker>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<SelfReferenceMarker>::from_handle::<ReadOnly<SelfReferenceMarker>>(RootsTable::self_reference_marker(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn semicolon_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::semicolon_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn sensitivity_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::sensitivity_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn sentence_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::sentence_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn sep_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::sep_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn seq_one_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::seq_one_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn seq_two_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::seq_two_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn set_prototype_of_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::set_prototype_of_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn set_space_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::set_space_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn seven_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::seven_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn shadow_realm_scope_info<T: Copy>(this: *mut Self) -> Handle<ScopeInfo>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<ScopeInfo>::from_handle::<ReadOnly<ScopeInfo>>(RootsTable::shadow_realm_scope_info(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn shared_external_one_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::shared_external_one_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn shared_external_two_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::shared_external_two_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn shared_function_info_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::shared_function_info_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn shared_function_info_wrapper_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::shared_function_info_wrapper_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn shared_seq_one_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::shared_seq_one_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn shared_seq_two_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::shared_seq_two_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn shared_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::shared_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn shared_uncached_external_one_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::shared_uncached_external_one_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn shared_uncached_external_two_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::shared_uncached_external_two_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn short_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::short_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn sign_display_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::sign_display_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn sign_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::sign_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn simple_name_dictionary_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::simple_name_dictionary_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn simple_number_dictionary_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::simple_number_dictionary_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn single_quote_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::single_quote_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn six_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::six_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn size_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::size_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn slash_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::slash_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn sliced_one_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::sliced_one_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn sliced_two_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::sliced_two_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn sloppy_arguments_elements_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::sloppy_arguments_elements_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn small_ordered_hash_map_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::small_ordered_hash_map_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn small_ordered_hash_set_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::small_ordered_hash_set_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn small_ordered_name_dictionary_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::small_ordered_name_dictionary_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn smi_max_value_plus_one<T: Copy>(this: *mut Self) -> Handle<HeapNumber>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<HeapNumber>::from_handle::<ReadOnly<HeapNumber>>(RootsTable::smi_max_value_plus_one(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn smi_min_value<T: Copy>(this: *mut Self) -> Handle<HeapNumber>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<HeapNumber>::from_handle::<ReadOnly<HeapNumber>>(RootsTable::smi_min_value(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn sort_state_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::sort_state_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn source_text_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::source_text_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn source_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::source_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn source_text_module_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::source_text_module_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn space_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::space_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn species_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::species_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn split_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::split_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn stack_trace_limit_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::stack_trace_limit_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn stack_frame_info_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::stack_frame_info_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn stack_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::stack_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn stack_trace_info_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::stack_trace_info_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn stale_register<T: Copy>(this: *mut Self) -> Handle<StaleRegister>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<StaleRegister>::from_handle::<ReadOnly<StaleRegister>>(RootsTable::stale_register(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn standard_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::standard_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn start_range_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::start_range_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn static_initializer_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::static_initializer_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn sticky_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::sticky_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn store_handler0_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::store_handler0_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn store_handler1_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::store_handler1_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn store_handler2_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::store_handler2_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn store_handler3_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::store_handler3_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn strict_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::strict_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn string_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::string_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn string_to_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::string_to_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn strip_if_integer_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::strip_if_integer_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn style_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::style_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn suppressed_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::suppressed_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn swiss_name_dictionary_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::swiss_name_dictionary_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn symbol_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::symbol_map(<T as isolate::RootsTable>::roots_table(
            <Self as Isolate<T>>::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn symbol_species_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::symbol_species_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn symbol_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::symbol_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn synthetic_module_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::synthetic_module_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn t_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::t_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn target_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::target_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn tdz_hole_value<T: Copy>(this: *mut Self) -> Handle<TdzHole>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<TdzHole>::from_handle::<ReadOnly<TdzHole>>(RootsTable::tdz_hole_value(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn template_literal_function_literal_id_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::template_literal_function_literal_id_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn template_literal_slot_id_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::template_literal_slot_id_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn template_object_description_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::template_object_description_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn term_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::term_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn termination_exception<T: Copy>(this: *mut Self) -> Handle<TerminationException>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<TerminationException>::from_handle::<ReadOnly<TerminationException>>(
            RootsTable::termination_exception(<T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(
                this,
            ))),
        )
    }

    #[inline]
    pub unsafe fn text_info_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::text_info_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn then_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::then_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn thin_one_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::thin_one_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn thin_two_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::thin_two_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn this_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::this_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn three_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::three_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn throw_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::throw_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn tilde_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::tilde_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn time_style_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::time_style_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn time_zone_id_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::time_zone_id_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn time_zone_name_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::time_zone_name_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn time_zone_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::time_zone_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn time_zones_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::time_zones_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn timed_out_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::timed_out_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn to_json_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::to_json_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn to_string_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::to_string_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn to_primitive_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::to_primitive_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn total_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::total_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn trailing_zero_display_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::trailing_zero_display_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn transition_array_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::transition_array_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn true_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::true_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn trunc_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::trunc_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn trusted_byte_array_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::trusted_byte_array_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn trusted_fixed_array_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::trusted_fixed_array_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn trusted_foreign_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::trusted_foreign_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn trusted_weak_fixed_array_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::trusted_weak_fixed_array_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn tuple2_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::tuple2_map(<T as isolate::RootsTable>::roots_table(
            <Self as Isolate<T>>::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn turbofan_bitset_type_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::turbofan_bitset_type_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn turbofan_heap_constant_type_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::turbofan_heap_constant_type_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn turbofan_other_number_constant_type_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::turbofan_other_number_constant_type_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn turbofan_range_type_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::turbofan_range_type_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn turbofan_union_type_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::turbofan_union_type_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_float64range_type_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::turboshaft_float64range_type_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_float64set_type_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::turboshaft_float64set_type_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_word32range_type_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::turboshaft_word32range_type_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_word32set_type_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::turboshaft_word32set_type_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_word64range_type_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::turboshaft_word64range_type_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_word64set_type_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::turboshaft_word64set_type_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn two_digit_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::two_digit_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn two_pointer_filler_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::two_pointer_filler_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn two_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::two_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn type_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::type_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn u_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::u_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uncached_external_internalized_one_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::uncached_external_internalized_one_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uncached_external_internalized_two_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::uncached_external_internalized_two_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uncached_external_one_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::uncached_external_one_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uncached_external_two_byte_string_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::uncached_external_two_byte_string_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uncompiled_data_with_preparse_data_and_job_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::uncompiled_data_with_preparse_data_and_job_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uncompiled_data_with_preparse_data_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::uncompiled_data_with_preparse_data_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uncompiled_data_without_preparse_data_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::uncompiled_data_without_preparse_data_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uncompiled_data_without_preparse_data_with_job_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::uncompiled_data_without_preparse_data_with_job_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn undefined_context_cell<T: Copy>(this: *mut Self) -> Handle<ContextCell>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<ContextCell>::from_handle::<ReadOnly<ContextCell>>(RootsTable::undefined_context_cell(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn undefined_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::undefined_map(<T as isolate::RootsTable>::roots_table(
            <Self as Isolate<T>>::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn undefined_nan_value<T: Copy>(this: *mut Self) -> Handle<HeapNumber>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<HeapNumber>::from_handle::<ReadOnly<HeapNumber>>(RootsTable::undefined_nan_value(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn undefined_to_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::undefined_to_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn underscore_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::underscore_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn unicode_sets_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::unicode_sets_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn unicode_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::unicode_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uninitialized_heap_number_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::uninitialized_heap_number_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uninitialized_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::uninitialized_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn unit_display_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::unit_display_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn unknown_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::unknown_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn unscopables_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::unscopables_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn upper_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::upper_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn usage_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::usage_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn use_grouping_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::use_grouping_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn v_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::v_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn value_of_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::value_of_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn variants_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::variants_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn w_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::w_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_capi_function_data_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::wasm_capi_function_data_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_continuation_object_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::wasm_continuation_object_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_cross_instance_call_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::wasm_cross_instance_call_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_debug_proxy_cache_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::wasm_debug_proxy_cache_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_debug_proxy_names_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::wasm_debug_proxy_names_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_dispatch_table_for_imports_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::wasm_dispatch_table_for_imports_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_dispatch_table_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::wasm_dispatch_table_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_exception_tag_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::wasm_exception_tag_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_exception_tag_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::wasm_exception_tag_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_exception_values_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::wasm_exception_values_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_exported_function_data_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::wasm_exported_function_data_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_fast_api_call_data_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::wasm_fast_api_call_data_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_func_ref_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::wasm_func_ref_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_import_data_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::wasm_import_data_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_internal_function_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::wasm_internal_function_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_null_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::wasm_null_map(<T as isolate::RootsTable>::roots_table(
            <Self as Isolate<T>>::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn wasm_resume_data_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::wasm_resume_data_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_stack_object_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::wasm_stack_object_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_string_view_iter_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::wasm_string_view_iter_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_suspender_object_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::wasm_suspender_object_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_trusted_instance_data_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::wasm_trusted_instance_data_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_type_info_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::wasm_type_info_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn wasm_uncatchable_symbol<T: Copy>(this: *mut Self) -> Handle<Symbol>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Symbol>::from_handle::<ReadOnly<Symbol>>(RootsTable::wasm_uncatchable_symbol(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn weak_array_list_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::weak_array_list_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn weak_cell_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::weak_cell_map(<T as isolate::RootsTable>::roots_table(
            <Self as Isolate<T>>::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn weak_fixed_array_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::weak_fixed_array_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn weak_homomorphic_fixed_array_map<T: Copy>(this: *mut Self) -> Handle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::weak_homomorphic_fixed_array_map(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn week_info_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::week_info_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn week_of_year_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::week_of_year_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn week_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::week_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn weekday_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::weekday_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn weekend_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::weekend_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn weeks_display_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::weeks_display_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn weeks_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::weeks_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn with_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::with_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn word_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::word_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn writable_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::writable_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn written_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::written_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn x_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::x_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn y_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::y_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn year_month_from_fields_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(
            RootsTable::year_month_from_fields_string(<T as isolate::RootsTable>::roots_table(
                <Self as Isolate<T>>::isolate(this),
            )),
        )
    }

    #[inline]
    pub unsafe fn year_name_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::year_name_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn year_of_week_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::year_of_week_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn year_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::year_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn years_display_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::years_display_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn years_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::years_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn z_string_2<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::z_string_2(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn zero_string<T: Copy>(this: *mut Self) -> Handle<InternalizedString>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        Handle::<InternalizedString>::from_handle::<ReadOnly<InternalizedString>>(RootsTable::zero_string(
            <T as isolate::RootsTable>::roots_table(<Self as Isolate<T>>::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn api_private_symbol_table<T: Copy, U: Copy>(this: *mut Self) -> Handle<RegisteredSymbolTable>
    where
        Tagged<RegisteredSymbolTable>: Handle_2<T, RegisteredSymbolTable>,
        U: ApiPrivateSymbolTable,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<RegisteredSymbolTable> as Handle_2<T, RegisteredSymbolTable>>::handle(
            <U as ApiPrivateSymbolTable>::api_private_symbol_table(<T as isolate::Heap<U>>::heap(<Self as Isolate<
                T,
            >>::isolate(
                this
            ))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn api_symbol_table<T: Copy, U: Copy>(this: *mut Self) -> Handle<RegisteredSymbolTable>
    where
        Tagged<RegisteredSymbolTable>: Handle_2<T, RegisteredSymbolTable>,
        U: ApiSymbolTable,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<RegisteredSymbolTable> as Handle_2<T, RegisteredSymbolTable>>::handle(
            <U as ApiSymbolTable>::api_symbol_table(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn arguments_iterator_accessor<T: Copy, U: Copy>(this: *mut Self) -> Handle<AccessorInfo>
    where
        Tagged<AccessorInfo>: Handle_2<T, AccessorInfo>,
        U: ArgumentsIteratorAccessor,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<AccessorInfo> as Handle_2<T, AccessorInfo>>::handle(
            <U as ArgumentsIteratorAccessor>::arguments_iterator_accessor(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_buffer_detaching_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: ArrayBufferDetachingProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as ArrayBufferDetachingProtector>::array_buffer_detaching_protector(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_buffer_mutable_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: ArrayBufferMutableProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as ArrayBufferMutableProtector>::array_buffer_mutable_protector(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_fulfilled_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: ArrayFromAsyncArrayLikeOnFulfilledSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as ArrayFromAsyncArrayLikeOnFulfilledSharedFun>::array_from_async_array_like_on_fulfilled_shared_fun(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_rejected_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: ArrayFromAsyncArrayLikeOnRejectedSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as ArrayFromAsyncArrayLikeOnRejectedSharedFun>::array_from_async_array_like_on_rejected_shared_fun(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_fulfilled_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: ArrayFromAsyncIterableOnFulfilledSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as ArrayFromAsyncIterableOnFulfilledSharedFun>::array_from_async_iterable_on_fulfilled_shared_fun(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_rejected_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: ArrayFromAsyncIterableOnRejectedSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as ArrayFromAsyncIterableOnRejectedSharedFun>::array_from_async_iterable_on_rejected_shared_fun(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_iterator_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: ArrayIteratorProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as ArrayIteratorProtector>::array_iterator_protector(<T as isolate::Heap<U>>::heap(<Self as Isolate<
                T,
            >>::isolate(
                this
            ))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_length_accessor<T: Copy, U: Copy>(this: *mut Self) -> Handle<AccessorInfo>
    where
        Tagged<AccessorInfo>: Handle_2<T, AccessorInfo>,
        U: ArrayLengthAccessor,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<AccessorInfo> as Handle_2<T, AccessorInfo>>::handle(
            <U as ArrayLengthAccessor>::array_length_accessor(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_species_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: ArraySpeciesProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as ArraySpeciesProtector>::array_species_protector(<T as isolate::Heap<U>>::heap(<Self as Isolate<
                T,
            >>::isolate(
                this
            ))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_fulfilled_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: AsyncDisposableStackOnFulfilledSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as AsyncDisposableStackOnFulfilledSharedFun>::async_disposable_stack_on_fulfilled_shared_fun(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_rejected_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: AsyncDisposableStackOnRejectedSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as AsyncDisposableStackOnRejectedSharedFun>::async_disposable_stack_on_rejected_shared_fun(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_dispose_from_sync_dispose_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: AsyncDisposeFromSyncDisposeSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as AsyncDisposeFromSyncDisposeSharedFun>::async_dispose_from_sync_dispose_shared_fun(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_from_sync_iterator_close_sync_and_rethrow_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(<U as AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun>::async_from_sync_iterator_close_sync_and_rethrow_shared_fun(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this))), <Self as Isolate<T>>::isolate(this))
    }

    #[inline]
    pub unsafe fn async_function_await_reject_closure_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: AsyncFunctionAwaitRejectClosureSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as AsyncFunctionAwaitRejectClosureSharedFun>::async_function_await_reject_closure_shared_fun(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_function_await_resolve_closure_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: AsyncFunctionAwaitResolveClosureSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as AsyncFunctionAwaitResolveClosureSharedFun>::async_function_await_resolve_closure_shared_fun(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_generator_await_reject_closure_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: AsyncGeneratorAwaitRejectClosureSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as AsyncGeneratorAwaitRejectClosureSharedFun>::async_generator_await_reject_closure_shared_fun(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_generator_await_resolve_closure_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: AsyncGeneratorAwaitResolveClosureSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as AsyncGeneratorAwaitResolveClosureSharedFun>::async_generator_await_resolve_closure_shared_fun(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_reject_closure_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: AsyncGeneratorReturnClosedRejectClosureSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(<U as AsyncGeneratorReturnClosedRejectClosureSharedFun>::async_generator_return_closed_reject_closure_shared_fun(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this))), <Self as Isolate<T>>::isolate(this))
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_resolve_closure_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: AsyncGeneratorReturnClosedResolveClosureSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(<U as AsyncGeneratorReturnClosedResolveClosureSharedFun>::async_generator_return_closed_resolve_closure_shared_fun(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this))), <Self as Isolate<T>>::isolate(this))
    }

    #[inline]
    pub unsafe fn async_generator_return_resolve_closure_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: AsyncGeneratorReturnResolveClosureSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as AsyncGeneratorReturnResolveClosureSharedFun>::async_generator_return_resolve_closure_shared_fun(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_generator_yield_with_await_resolve_closure_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: AsyncGeneratorYieldWithAwaitResolveClosureSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(<U as AsyncGeneratorYieldWithAwaitResolveClosureSharedFun>::async_generator_yield_with_await_resolve_closure_shared_fun(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this))), <Self as Isolate<T>>::isolate(this))
    }

    #[inline]
    pub unsafe fn async_iterator_prototype_async_dispose_resolve_closure_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(<U as AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun>::async_iterator_prototype_async_dispose_resolve_closure_shared_fun(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this))), <Self as Isolate<T>>::isolate(this))
    }

    #[inline]
    pub unsafe fn async_iterator_value_unwrap_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: AsyncIteratorValueUnwrapSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as AsyncIteratorValueUnwrapSharedFun>::async_iterator_value_unwrap_shared_fun(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn basic_block_profiling_data<T: Copy, U: Copy>(this: *mut Self) -> Handle<ArrayList>
    where
        Tagged<ArrayList>: Handle_2<T, ArrayList>,
        U: BasicBlockProfilingData,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<ArrayList> as Handle_2<T, ArrayList>>::handle(
            <U as BasicBlockProfilingData>::basic_block_profiling_data(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn bound_function_length_accessor<T: Copy, U: Copy>(this: *mut Self) -> Handle<AccessorInfo>
    where
        Tagged<AccessorInfo>: Handle_2<T, AccessorInfo>,
        U: BoundFunctionLengthAccessor,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<AccessorInfo> as Handle_2<T, AccessorInfo>>::handle(
            <U as BoundFunctionLengthAccessor>::bound_function_length_accessor(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn bound_function_name_accessor<T: Copy, U: Copy>(this: *mut Self) -> Handle<AccessorInfo>
    where
        Tagged<AccessorInfo>: Handle_2<T, AccessorInfo>,
        U: BoundFunctionNameAccessor,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<AccessorInfo> as Handle_2<T, AccessorInfo>>::handle(
            <U as BoundFunctionNameAccessor>::bound_function_name_accessor(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn builtins_constants_table<T: Copy, U: Copy>(this: *mut Self) -> Handle<FixedArray>
    where
        Tagged<FixedArray>: Handle_2<T, FixedArray>,
        U: BuiltinsConstantsTable,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<FixedArray> as Handle_2<T, FixedArray>>::handle(
            <U as BuiltinsConstantsTable>::builtins_constants_table(<T as isolate::Heap<U>>::heap(<Self as Isolate<
                T,
            >>::isolate(
                this
            ))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn cached_bigint_divisor<T: Copy, U: Copy>(this: *mut Self) -> Handle<Object>
    where
        TaggedObject: Handle_2<T, Object>,
        U: CachedBigintDivisor,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <TaggedObject as Handle_2<T, Object>>::handle(
            <U as CachedBigintDivisor>::cached_bigint_divisor(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn construct_stub_create_deopt_pc_offset<T: Copy, U: Copy>(this: *mut Self) -> Handle<Smi>
    where
        TaggedSmi: Handle_2<T, Smi>,
        U: ConstructStubCreateDeoptPcOffset,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <TaggedSmi as Handle_2<T, Smi>>::handle(
            <U as ConstructStubCreateDeoptPcOffset>::construct_stub_create_deopt_pc_offset(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn construct_stub_invoke_deopt_pc_offset<T: Copy, U: Copy>(this: *mut Self) -> Handle<Smi>
    where
        TaggedSmi: Handle_2<T, Smi>,
        U: ConstructStubInvokeDeoptPcOffset,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <TaggedSmi as Handle_2<T, Smi>>::handle(
            <U as ConstructStubInvokeDeoptPcOffset>::construct_stub_invoke_deopt_pc_offset(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn current_microtask<T: Copy, U: Copy>(this: *mut Self) -> Handle<HeapObject>
    where
        TaggedHeapObject: Handle_2<T, HeapObject>,
        U: CurrentMicrotask,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <TaggedHeapObject as Handle_2<T, HeapObject>>::handle(
            <U as CurrentMicrotask>::current_microtask(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(
                this,
            ))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn deopt_pc_offset_after_adapt_shadow_stack<T: Copy, U: Copy>(this: *mut Self) -> Handle<Smi>
    where
        TaggedSmi: Handle_2<T, Smi>,
        U: DeoptPcOffsetAfterAdaptShadowStack,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <TaggedSmi as Handle_2<T, Smi>>::handle(
            <U as DeoptPcOffsetAfterAdaptShadowStack>::deopt_pc_offset_after_adapt_shadow_stack(<T as isolate::Heap<
                U,
            >>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn detached_contexts<T: Copy, U: Copy>(this: *mut Self) -> Handle<WeakArrayList>
    where
        Tagged<WeakArrayList>: Handle_2<T, WeakArrayList>,
        U: DetachedContexts,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<WeakArrayList> as Handle_2<T, WeakArrayList>>::handle(
            <U as DetachedContexts>::detached_contexts(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(
                this,
            ))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn double_string_cache<T: Copy, U: Copy>(this: *mut Self) -> Handle<DoubleStringCache>
    where
        Tagged<DoubleStringCache>: Handle_2<T, DoubleStringCache>,
        U: heap::DoubleStringCache,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<DoubleStringCache> as Handle_2<T, DoubleStringCache>>::handle(
            <U as heap::DoubleStringCache>::double_string_cache(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn empty_protected_fixed_array<T: Copy, U: Copy>(this: *mut Self) -> Handle<ProtectedFixedArray>
    where
        Tagged<ProtectedFixedArray>: Handle_2<T, ProtectedFixedArray>,
        U: EmptyProtectedFixedArray,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<ProtectedFixedArray> as Handle_2<T, ProtectedFixedArray>>::handle(
            <U as EmptyProtectedFixedArray>::empty_protected_fixed_array(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn empty_protected_weak_fixed_array<T: Copy, U: Copy>(this: *mut Self) -> Handle<ProtectedWeakFixedArray>
    where
        Tagged<ProtectedWeakFixedArray>: Handle_2<T, ProtectedWeakFixedArray>,
        U: EmptyProtectedWeakFixedArray,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<ProtectedWeakFixedArray> as Handle_2<T, ProtectedWeakFixedArray>>::handle(
            <U as EmptyProtectedWeakFixedArray>::empty_protected_weak_fixed_array(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn empty_script<T: Copy, U: Copy>(this: *mut Self) -> Handle<Script>
    where
        Tagged<Script>: Handle_2<T, Script>,
        U: EmptyScript,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<Script> as Handle_2<T, Script>>::handle(
            <U as EmptyScript>::empty_script(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn empty_trusted_byte_array<T: Copy, U: Copy>(this: *mut Self) -> Handle<TrustedByteArray>
    where
        Tagged<TrustedByteArray>: Handle_2<T, TrustedByteArray>,
        U: EmptyTrustedByteArray,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<TrustedByteArray> as Handle_2<T, TrustedByteArray>>::handle(
            <U as EmptyTrustedByteArray>::empty_trusted_byte_array(<T as isolate::Heap<U>>::heap(<Self as Isolate<
                T,
            >>::isolate(
                this
            ))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn empty_trusted_fixed_array<T: Copy, U: Copy>(this: *mut Self) -> Handle<TrustedFixedArray>
    where
        Tagged<TrustedFixedArray>: Handle_2<T, TrustedFixedArray>,
        U: EmptyTrustedFixedArray,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<TrustedFixedArray> as Handle_2<T, TrustedFixedArray>>::handle(
            <U as EmptyTrustedFixedArray>::empty_trusted_fixed_array(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn empty_trusted_weak_fixed_array<T: Copy, U: Copy>(this: *mut Self) -> Handle<TrustedWeakFixedArray>
    where
        Tagged<TrustedWeakFixedArray>: Handle_2<T, TrustedWeakFixedArray>,
        U: EmptyTrustedWeakFixedArray,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<TrustedWeakFixedArray> as Handle_2<T, TrustedWeakFixedArray>>::handle(
            <U as EmptyTrustedWeakFixedArray>::empty_trusted_weak_fixed_array(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn empty_wasm_dispatch_table<T: Copy, U: Copy>(this: *mut Self) -> Handle<WasmDispatchTable>
    where
        Tagged<WasmDispatchTable>: Handle_2<T, WasmDispatchTable>,
        U: EmptyWasmDispatchTable,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<WasmDispatchTable> as Handle_2<T, WasmDispatchTable>>::handle(
            <U as EmptyWasmDispatchTable>::empty_wasm_dispatch_table(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn error_stack_getter_fun_template<T: Copy, U: Copy>(this: *mut Self) -> Handle<FunctionTemplateInfo>
    where
        Tagged<FunctionTemplateInfo>: Handle_2<T, FunctionTemplateInfo>,
        U: ErrorStackGetterFunTemplate,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<FunctionTemplateInfo> as Handle_2<T, FunctionTemplateInfo>>::handle(
            <U as ErrorStackGetterFunTemplate>::error_stack_getter_fun_template(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn error_stack_setter_fun_template<T: Copy, U: Copy>(this: *mut Self) -> Handle<FunctionTemplateInfo>
    where
        Tagged<FunctionTemplateInfo>: Handle_2<T, FunctionTemplateInfo>,
        U: ErrorStackSetterFunTemplate,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<FunctionTemplateInfo> as Handle_2<T, FunctionTemplateInfo>>::handle(
            <U as ErrorStackSetterFunTemplate>::error_stack_setter_fun_template(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn feedback_vectors_for_profiling_tools<T: Copy, U: Copy>(this: *mut Self) -> Handle<Object>
    where
        TaggedObject: Handle_2<T, Object>,
        U: FeedbackVectorsForProfilingTools,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <TaggedObject as Handle_2<T, Object>>::handle(
            <U as FeedbackVectorsForProfilingTools>::feedback_vectors_for_profiling_tools(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn function_length_accessor<T: Copy, U: Copy>(this: *mut Self) -> Handle<AccessorInfo>
    where
        Tagged<AccessorInfo>: Handle_2<T, AccessorInfo>,
        U: FunctionLengthAccessor,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<AccessorInfo> as Handle_2<T, AccessorInfo>>::handle(
            <U as FunctionLengthAccessor>::function_length_accessor(<T as isolate::Heap<U>>::heap(<Self as Isolate<
                T,
            >>::isolate(
                this
            ))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn function_name_accessor<T: Copy, U: Copy>(this: *mut Self) -> Handle<AccessorInfo>
    where
        Tagged<AccessorInfo>: Handle_2<T, AccessorInfo>,
        U: FunctionNameAccessor,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<AccessorInfo> as Handle_2<T, AccessorInfo>>::handle(
            <U as FunctionNameAccessor>::function_name_accessor(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn function_prototype_accessor<T: Copy, U: Copy>(this: *mut Self) -> Handle<AccessorInfo>
    where
        Tagged<AccessorInfo>: Handle_2<T, AccessorInfo>,
        U: FunctionPrototypeAccessor,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<AccessorInfo> as Handle_2<T, AccessorInfo>>::handle(
            <U as FunctionPrototypeAccessor>::function_prototype_accessor(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn functions_marked_for_disabled_eager_inlining<T: Copy, U: Copy>(this: *mut Self) -> Handle<Object>
    where
        TaggedObject: Handle_2<T, Object>,
        U: FunctionsMarkedForDisabledEagerInlining,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <TaggedObject as Handle_2<T, Object>>::handle(
            <U as FunctionsMarkedForDisabledEagerInlining>::functions_marked_for_disabled_eager_inlining(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn functions_marked_for_manual_optimization<T: Copy, U: Copy>(this: *mut Self) -> Handle<Object>
    where
        TaggedObject: Handle_2<T, Object>,
        U: FunctionsMarkedForManualOptimization,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <TaggedObject as Handle_2<T, Object>>::handle(
            <U as FunctionsMarkedForManualOptimization>::functions_marked_for_manual_optimization(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn interpreter_entry_return_pc_offset<T: Copy, U: Copy>(this: *mut Self) -> Handle<Smi>
    where
        TaggedSmi: Handle_2<T, Smi>,
        U: InterpreterEntryReturnPcOffset,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <TaggedSmi as Handle_2<T, Smi>>::handle(
            <U as InterpreterEntryReturnPcOffset>::interpreter_entry_return_pc_offset(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn is_concat_spreadable_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: IsConcatSpreadableProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as IsConcatSpreadableProtector>::is_concat_spreadable_protector(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn js_to_wasm_wrappers<T: Copy, U: Copy>(this: *mut Self) -> Handle<ProtectedWeakFixedArray>
    where
        Tagged<ProtectedWeakFixedArray>: Handle_2<T, ProtectedWeakFixedArray>,
        U: JsToWasmWrappers,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<ProtectedWeakFixedArray> as Handle_2<T, ProtectedWeakFixedArray>>::handle(
            <U as JsToWasmWrappers>::js_to_wasm_wrappers(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(
                this,
            ))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn last_debugging_id<T: Copy, U: Copy>(this: *mut Self) -> Handle<Smi>
    where
        TaggedSmi: Handle_2<T, Smi>,
        U: LastDebuggingId,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <TaggedSmi as Handle_2<T, Smi>>::handle(
            <U as LastDebuggingId>::last_debugging_id(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(
                this,
            ))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn last_script_id<T: Copy, U: Copy>(this: *mut Self) -> Handle<Smi>
    where
        TaggedSmi: Handle_2<T, Smi>,
        U: LastScriptId,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <TaggedSmi as Handle_2<T, Smi>>::handle(
            <U as LastScriptId>::last_script_id(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn last_stack_trace_id<T: Copy, U: Copy>(this: *mut Self) -> Handle<Smi>
    where
        TaggedSmi: Handle_2<T, Smi>,
        U: LastStackTraceId,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <TaggedSmi as Handle_2<T, Smi>>::handle(
            <U as LastStackTraceId>::last_stack_trace_id(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(
                this,
            ))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn lazy_closure_accessor<T: Copy, U: Copy>(this: *mut Self) -> Handle<AccessorInfo>
    where
        Tagged<AccessorInfo>: Handle_2<T, AccessorInfo>,
        U: LazyClosureAccessor,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<AccessorInfo> as Handle_2<T, AccessorInfo>>::handle(
            <U as LazyClosureAccessor>::lazy_closure_accessor(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn locals_block_list_cache<T: Copy, U: Copy>(this: *mut Self) -> Handle<HeapObject>
    where
        TaggedHeapObject: Handle_2<T, HeapObject>,
        U: LocalsBlockListCache,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <TaggedHeapObject as Handle_2<T, HeapObject>>::handle(
            <U as LocalsBlockListCache>::locals_block_list_cache(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn map_iterator_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: MapIteratorProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as MapIteratorProtector>::map_iterator_protector(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn materialized_objects<T: Copy, U: Copy>(this: *mut Self) -> Handle<FixedArray>
    where
        Tagged<FixedArray>: Handle_2<T, FixedArray>,
        U: MaterializedObjects,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<FixedArray> as Handle_2<T, FixedArray>>::handle(
            <U as MaterializedObjects>::materialized_objects(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn mega_dom_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: MegaDomProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as MegaDomProtector>::mega_dom_protector(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(
                this,
            ))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn message_listeners<T: Copy, U: Copy>(this: *mut Self) -> Handle<ArrayList>
    where
        Tagged<ArrayList>: Handle_2<T, ArrayList>,
        U: MessageListeners,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<ArrayList> as Handle_2<T, ArrayList>>::handle(
            <U as MessageListeners>::message_listeners(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(
                this,
            ))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn module_namespace_property_accessor<T: Copy, U: Copy>(this: *mut Self) -> Handle<AccessorInfo>
    where
        Tagged<AccessorInfo>: Handle_2<T, AccessorInfo>,
        U: ModuleNamespacePropertyAccessor,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<AccessorInfo> as Handle_2<T, AccessorInfo>>::handle(
            <U as ModuleNamespacePropertyAccessor>::module_namespace_property_accessor(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn next_cached_bigint_divisor<T: Copy, U: Copy>(this: *mut Self) -> Handle<Object>
    where
        TaggedObject: Handle_2<T, Object>,
        U: NextCachedBigintDivisor,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <TaggedObject as Handle_2<T, Object>>::handle(
            <U as NextCachedBigintDivisor>::next_cached_bigint_divisor(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn next_template_serial_number<T: Copy, U: Copy>(this: *mut Self) -> Handle<Smi>
    where
        TaggedSmi: Handle_2<T, Smi>,
        U: NextTemplateSerialNumber,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <TaggedSmi as Handle_2<T, Smi>>::handle(
            <U as NextTemplateSerialNumber>::next_template_serial_number(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn no_date_time_configuration_change_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: NoDateTimeConfigurationChangeProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as NoDateTimeConfigurationChangeProtector>::no_date_time_configuration_change_protector(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn no_elements_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: NoElementsProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as NoElementsProtector>::no_elements_protector(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn no_profiling_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: NoProfilingProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as NoProfilingProtector>::no_profiling_protector(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn no_undetectable_objects_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: NoUndetectableObjectsProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as NoUndetectableObjectsProtector>::no_undetectable_objects_protector(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn number_string_not_regexp_like_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: NumberStringNotRegexpLikeProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as NumberStringNotRegexpLikeProtector>::number_string_not_regexp_like_protector(<T as isolate::Heap<
                U,
            >>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_all_resolve_element_closure_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: PromiseAllResolveElementClosureSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as PromiseAllResolveElementClosureSharedFun>::promise_all_resolve_element_closure_shared_fun(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_all_settled_reject_element_closure_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: PromiseAllSettledRejectElementClosureSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(<U as PromiseAllSettledRejectElementClosureSharedFun>::promise_all_settled_reject_element_closure_shared_fun(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this))), <Self as Isolate<T>>::isolate(this))
    }

    #[inline]
    pub unsafe fn promise_all_settled_resolve_element_closure_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: PromiseAllSettledResolveElementClosureSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(<U as PromiseAllSettledResolveElementClosureSharedFun>::promise_all_settled_resolve_element_closure_shared_fun(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this))), <Self as Isolate<T>>::isolate(this))
    }

    #[inline]
    pub unsafe fn promise_any_reject_element_closure_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: PromiseAnyRejectElementClosureSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as PromiseAnyRejectElementClosureSharedFun>::promise_any_reject_element_closure_shared_fun(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_capability_default_reject_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: PromiseCapabilityDefaultRejectSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as PromiseCapabilityDefaultRejectSharedFun>::promise_capability_default_reject_shared_fun(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_capability_default_resolve_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: PromiseCapabilityDefaultResolveSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as PromiseCapabilityDefaultResolveSharedFun>::promise_capability_default_resolve_shared_fun(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_catch_finally_shared_fun<T: Copy, U: Copy>(this: *mut Self) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: PromiseCatchFinallySharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as PromiseCatchFinallySharedFun>::promise_catch_finally_shared_fun(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_get_capabilities_executor_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: PromiseGetCapabilitiesExecutorSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as PromiseGetCapabilitiesExecutorSharedFun>::promise_get_capabilities_executor_shared_fun(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_hook_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: PromiseHookProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as PromiseHookProtector>::promise_hook_protector(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_resolve_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: PromiseResolveProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as PromiseResolveProtector>::promise_resolve_protector(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_species_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: PromiseSpeciesProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as PromiseSpeciesProtector>::promise_species_protector(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_then_finally_shared_fun<T: Copy, U: Copy>(this: *mut Self) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: PromiseThenFinallySharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as PromiseThenFinallySharedFun>::promise_then_finally_shared_fun(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_then_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: PromiseThenProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as PromiseThenProtector>::promise_then_protector(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_thrower_finally_shared_fun<T: Copy, U: Copy>(this: *mut Self) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: PromiseThrowerFinallySharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as PromiseThrowerFinallySharedFun>::promise_thrower_finally_shared_fun(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_value_thunk_finally_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: PromiseValueThunkFinallySharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as PromiseValueThunkFinallySharedFun>::promise_value_thunk_finally_shared_fun(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn proxy_revoke_shared_fun<T: Copy, U: Copy>(this: *mut Self) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: ProxyRevokeSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as ProxyRevokeSharedFun>::proxy_revoke_shared_fun(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn public_symbol_table<T: Copy, U: Copy>(this: *mut Self) -> Handle<RegisteredSymbolTable>
    where
        Tagged<RegisteredSymbolTable>: Handle_2<T, RegisteredSymbolTable>,
        U: PublicSymbolTable,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<RegisteredSymbolTable> as Handle_2<T, RegisteredSymbolTable>>::handle(
            <U as PublicSymbolTable>::public_symbol_table(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn regexp_match_global_atom_cache<T: Copy, U: Copy>(this: *mut Self) -> Handle<FixedArray>
    where
        Tagged<FixedArray>: Handle_2<T, FixedArray>,
        U: RegexpMatchGlobalAtomCache,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<FixedArray> as Handle_2<T, FixedArray>>::handle(
            <U as RegexpMatchGlobalAtomCache>::regexp_match_global_atom_cache(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn regexp_multiple_cache<T: Copy, U: Copy>(this: *mut Self) -> Handle<FixedArray>
    where
        Tagged<FixedArray>: Handle_2<T, FixedArray>,
        U: RegexpMultipleCache,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<FixedArray> as Handle_2<T, FixedArray>>::handle(
            <U as RegexpMultipleCache>::regexp_multiple_cache(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn regexp_species_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: RegexpSpeciesProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as RegexpSpeciesProtector>::regexp_species_protector(<T as isolate::Heap<U>>::heap(<Self as Isolate<
                T,
            >>::isolate(
                this
            ))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn regexp_split_cache<T: Copy, U: Copy>(this: *mut Self) -> Handle<FixedArray>
    where
        Tagged<FixedArray>: Handle_2<T, FixedArray>,
        U: RegexpSplitCache,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<FixedArray> as Handle_2<T, FixedArray>>::handle(
            <U as RegexpSplitCache>::regexp_split_cache(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(
                this,
            ))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn script_list<T: Copy, U: Copy>(this: *mut Self) -> Handle<WeakArrayList>
    where
        Tagged<WeakArrayList>: Handle_2<T, WeakArrayList>,
        U: ScriptList,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<WeakArrayList> as Handle_2<T, WeakArrayList>>::handle(
            <U as ScriptList>::script_list(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn serialized_global_proxy_sizes<T: Copy, U: Copy>(this: *mut Self) -> Handle<FixedArray>
    where
        Tagged<FixedArray>: Handle_2<T, FixedArray>,
        U: SerializedGlobalProxySizes,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<FixedArray> as Handle_2<T, FixedArray>>::handle(
            <U as SerializedGlobalProxySizes>::serialized_global_proxy_sizes(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn serialized_objects<T: Copy, U: Copy>(this: *mut Self) -> Handle<HeapObject>
    where
        TaggedHeapObject: Handle_2<T, HeapObject>,
        U: SerializedObjects,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <TaggedHeapObject as Handle_2<T, HeapObject>>::handle(
            <U as SerializedObjects>::serialized_objects(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(
                this,
            ))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn set_iterator_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: SetIteratorProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as SetIteratorProtector>::set_iterator_protector(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn shadow_realm_import_value_fulfilled_shared_fun<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: ShadowRealmImportValueFulfilledSharedFun,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as ShadowRealmImportValueFulfilledSharedFun>::shadow_realm_import_value_fulfilled_shared_fun(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn shared_wasm_memories<T: Copy, U: Copy>(this: *mut Self) -> Handle<WeakArrayList>
    where
        Tagged<WeakArrayList>: Handle_2<T, WeakArrayList>,
        U: SharedWasmMemories,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<WeakArrayList> as Handle_2<T, WeakArrayList>>::handle(
            <U as SharedWasmMemories>::shared_wasm_memories(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn smi_string_cache<T: Copy, U: Copy>(this: *mut Self) -> Handle<SmiStringCache>
    where
        Tagged<SmiStringCache>: Handle_2<T, SmiStringCache>,
        U: heap::SmiStringCache,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SmiStringCache> as Handle_2<T, SmiStringCache>>::handle(
            <U as heap::SmiStringCache>::smi_string_cache(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_fulfilled_sfi<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: SourceTextModuleExecuteAsyncModuleFulfilledSfi,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(<U as SourceTextModuleExecuteAsyncModuleFulfilledSfi>::source_text_module_execute_async_module_fulfilled_sfi(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this))), <Self as Isolate<T>>::isolate(this))
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_rejected_sfi<T: Copy, U: Copy>(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo>
    where
        Tagged<SharedFunctionInfo>: Handle_2<T, SharedFunctionInfo>,
        U: SourceTextModuleExecuteAsyncModuleRejectedSfi,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<SharedFunctionInfo> as Handle_2<T, SharedFunctionInfo>>::handle(
            <U as SourceTextModuleExecuteAsyncModuleRejectedSfi>::source_text_module_execute_async_module_rejected_sfi(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn string_iterator_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: StringIteratorProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as StringIteratorProtector>::string_iterator_protector(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn string_length_accessor<T: Copy, U: Copy>(this: *mut Self) -> Handle<AccessorInfo>
    where
        Tagged<AccessorInfo>: Handle_2<T, AccessorInfo>,
        U: StringLengthAccessor,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<AccessorInfo> as Handle_2<T, AccessorInfo>>::handle(
            <U as StringLengthAccessor>::string_length_accessor(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn string_length_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: StringLengthProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as StringLengthProtector>::string_length_protector(<T as isolate::Heap<U>>::heap(<Self as Isolate<
                T,
            >>::isolate(
                this
            ))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn string_split_cache<T: Copy, U: Copy>(this: *mut Self) -> Handle<FixedArray>
    where
        Tagged<FixedArray>: Handle_2<T, FixedArray>,
        U: StringSplitCache,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<FixedArray> as Handle_2<T, FixedArray>>::handle(
            <U as StringSplitCache>::string_split_cache(<T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(
                this,
            ))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn string_wrapper_to_primitive_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: StringWrapperToPrimitiveProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as StringWrapperToPrimitiveProtector>::string_wrapper_to_primitive_protector(
                <T as isolate::Heap<U>>::heap(<Self as Isolate<T>>::isolate(this)),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn typed_array_species_protector<T: Copy, U: Copy>(this: *mut Self) -> Handle<PropertyCell>
    where
        Tagged<PropertyCell>: Handle_2<T, PropertyCell>,
        U: TypedArraySpeciesProtector,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<PropertyCell> as Handle_2<T, PropertyCell>>::handle(
            <U as TypedArraySpeciesProtector>::typed_array_species_protector(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn value_unavailable_accessor<T: Copy, U: Copy>(this: *mut Self) -> Handle<AccessorInfo>
    where
        Tagged<AccessorInfo>: Handle_2<T, AccessorInfo>,
        U: ValueUnavailableAccessor,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<AccessorInfo> as Handle_2<T, AccessorInfo>>::handle(
            <U as ValueUnavailableAccessor>::value_unavailable_accessor(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn wasm_canonical_rtts<T: Copy, U: Copy>(this: *mut Self) -> Handle<WeakFixedArray>
    where
        Tagged<WeakFixedArray>: Handle_2<T, WeakFixedArray>,
        U: WasmCanonicalRtts,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<WeakFixedArray> as Handle_2<T, WeakFixedArray>>::handle(
            <U as WasmCanonicalRtts>::wasm_canonical_rtts(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn wasm_shared_canonical_rtts<T: Copy, U: Copy>(this: *mut Self) -> Handle<WeakFixedArray>
    where
        Tagged<WeakFixedArray>: Handle_2<T, WeakFixedArray>,
        U: WasmSharedCanonicalRtts,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<WeakFixedArray> as Handle_2<T, WeakFixedArray>>::handle(
            <U as WasmSharedCanonicalRtts>::wasm_shared_canonical_rtts(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn weak_refs_keep_during_job<T: Copy, U: Copy>(this: *mut Self) -> Handle<HeapObject>
    where
        TaggedHeapObject: Handle_2<T, HeapObject>,
        U: WeakRefsKeepDuringJob,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <TaggedHeapObject as Handle_2<T, HeapObject>>::handle(
            <U as WeakRefsKeepDuringJob>::weak_refs_keep_during_job(<T as isolate::Heap<U>>::heap(<Self as Isolate<
                T,
            >>::isolate(
                this
            ))),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn wrapped_function_length_accessor<T: Copy, U: Copy>(this: *mut Self) -> Handle<AccessorInfo>
    where
        Tagged<AccessorInfo>: Handle_2<T, AccessorInfo>,
        U: WrappedFunctionLengthAccessor,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<AccessorInfo> as Handle_2<T, AccessorInfo>>::handle(
            <U as WrappedFunctionLengthAccessor>::wrapped_function_length_accessor(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn wrapped_function_name_accessor<T: Copy, U: Copy>(this: *mut Self) -> Handle<AccessorInfo>
    where
        Tagged<AccessorInfo>: Handle_2<T, AccessorInfo>,
        U: WrappedFunctionNameAccessor,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
    {
        <Tagged<AccessorInfo> as Handle_2<T, AccessorInfo>>::handle(
            <U as WrappedFunctionNameAccessor>::wrapped_function_name_accessor(<T as isolate::Heap<U>>::heap(
                <Self as Isolate<T>>::isolate(this),
            )),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn make_with_allocation<T: Copy, U: Copy>(this: *mut Self, allocation: AllocationType) -> DirectHandle<T>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<U>,
        T: Construct,
        *const T: DirectHandle_3<U, T>,
    {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<T>() as i32,
            allocation,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result = HeapObject::operator_new(size_of::<T>(), &raw const witness) as *mut T;
        <T as Construct>::construct(result, &raw const witness);
        <*const T as DirectHandle_3<U, T>>::direct_handle(result, <Self as Isolate<U>>::isolate(this))
    }

    #[inline]
    pub unsafe fn make_with_allocation_allocation_type<T: Copy, U: Copy, T_2: Copy, V: Copy>(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut T,
        args_3: *mut DirectHandle<U>,
    ) -> DirectHandle<T_2>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<V>,
        T_2: Construct_2<T, U>,
        *const T_2: DirectHandle_3<V, T_2>,
    {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<T_2>() as i32,
            allocation,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result = HeapObject::operator_new(size_of::<T_2>(), &raw const witness) as *mut T_2;
        <T_2 as Construct_2<T, U>>::construct(
            result,
            &raw const witness,
            *unwrap_allocation_arg::<T>(args),
            unwrap_allocation_arg_direct_handle_ref::<U>(*args_3),
        );
        <*const T_2 as DirectHandle_3<V, T_2>>::direct_handle(result, <Self as Isolate<V>>::isolate(this))
    }

    #[inline]
    pub unsafe fn make_with_allocation_number_dictionary<T: Copy>(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut i32,
        args_3: *mut Handle<Object>,
        args_4: *mut Handle<NumberDictionary>,
        args_5: *mut Handle<FixedArray>,
        args_6: *mut Handle<Object>,
        args_7: *mut Handle<NumberDictionary>,
        args_8: *mut Handle<FixedArray>,
    ) -> DirectHandle<ClassBoilerplate>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        *const ClassBoilerplate: DirectHandle_3<T, ClassBoilerplate>,
    {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<ClassBoilerplate>() as i32,
            allocation,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result =
            HeapObject::operator_new(size_of::<ClassBoilerplate>(), &raw const witness) as *mut ClassBoilerplate;
        ClassBoilerplate::construct(
            result,
            &raw const witness,
            *unwrap_allocation_arg::<i32>(args),
            unwrap_allocation_arg_object_handle(*args_3),
            TaggedObject::from_tagged_impl(unwrap_allocation_arg_handle::<NumberDictionary>(*args_4).base.base),
            unwrap_allocation_arg_handle::<FixedArray>(*args_5),
            unwrap_allocation_arg_object_handle(*args_6),
            TaggedObject::from_tagged_impl(unwrap_allocation_arg_handle::<NumberDictionary>(*args_7).base.base),
            unwrap_allocation_arg_handle::<FixedArray>(*args_8),
        );
        <*const ClassBoilerplate as DirectHandle_3<T, ClassBoilerplate>>::direct_handle(
            result,
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn make_with_allocation_allocation_type_i32<T: Copy>(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut i32,
        args_3: *mut i32,
    ) -> DirectHandle<ClassPositions>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        *const ClassPositions: DirectHandle_3<T, ClassPositions>,
    {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<ClassPositions>() as i32,
            allocation,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result = HeapObject::operator_new(size_of::<ClassPositions>(), &raw const witness) as *mut ClassPositions;
        ClassPositions::construct(
            result,
            &raw const witness,
            *unwrap_allocation_arg::<i32>(args),
            *unwrap_allocation_arg::<i32>(args_3),
        );
        <*const ClassPositions as DirectHandle_3<T, ClassPositions>>::direct_handle(
            result,
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn make_with_allocation_allocation_type_direct_handle_ref_direct_handle_ref<
        T: Copy,
        U: Copy,
        T_2: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
    >(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle<T>,
        args_3: *mut DirectHandle<U>,
    ) -> DirectHandle<T_2>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<X>,
        T_2: debug_objects::Construct<V, W>,
        DirectHandle<T>: UnwrapAllocationArg<V, *mut DirectHandle<T>>,
        DirectHandle<U>: UnwrapAllocationArg<W, *mut DirectHandle<U>>,
        *const T_2: DirectHandle_3<X, T_2>,
    {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<T_2>() as i32,
            allocation,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result = HeapObject::operator_new(size_of::<T_2>(), &raw const witness) as *mut T_2;
        <T_2 as debug_objects::Construct<V, W>>::construct(
            result,
            &raw const witness,
            <DirectHandle<T> as UnwrapAllocationArg<V, *mut DirectHandle<T>>>::unwrap_allocation_arg(*args),
            <DirectHandle<U> as UnwrapAllocationArg<W, *mut DirectHandle<U>>>::unwrap_allocation_arg(*args_3),
        );
        <*const T_2 as DirectHandle_3<X, T_2>>::direct_handle(result, <Self as Isolate<X>>::isolate(this))
    }

    #[inline]
    pub unsafe fn make_with_allocation_direct_handle_ref<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        T_2: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle<T>,
        args_3: *mut U,
        args_4: *mut DirectHandle<V>,
        args_5: *mut W,
    ) -> DirectHandle<T_2>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<Y>,
        T_2: Construct_3<X, U, V, W>,
        DirectHandle<T>: UnwrapAllocationArg<X, *mut DirectHandle<T>>,
        *const T_2: DirectHandle_3<Y, T_2>,
    {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<T_2>() as i32,
            allocation,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result = HeapObject::operator_new(size_of::<T_2>(), &raw const witness) as *mut T_2;
        <T_2 as Construct_3<X, U, V, W>>::construct(
            result,
            &raw const witness,
            <DirectHandle<T> as UnwrapAllocationArg<X, *mut DirectHandle<T>>>::unwrap_allocation_arg(*args),
            *unwrap_allocation_arg::<U>(args_3),
            unwrap_allocation_arg_direct_handle_ref::<V>(*args_4),
            *unwrap_allocation_arg::<W>(args_5),
        );
        <*const T_2 as DirectHandle_3<Y, T_2>>::direct_handle(result, <Self as Isolate<Y>>::isolate(this))
    }

    #[inline]
    pub unsafe fn make_with_allocation_allocation_type_direct_handle_ref_ref<
        T: Copy,
        U: Copy,
        T_2: Copy,
        V: Copy,
        W: Copy,
    >(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle<T>,
        args_3: *mut U,
    ) -> DirectHandle<T_2>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<W>,
        T_2: literal_objects::Construct_2<V, U>,
        DirectHandle<T>: UnwrapAllocationArg<V, *mut DirectHandle<T>>,
        *const T_2: DirectHandle_3<W, T_2>,
    {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<T_2>() as i32,
            allocation,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result = HeapObject::operator_new(size_of::<T_2>(), &raw const witness) as *mut T_2;
        <T_2 as literal_objects::Construct_2<V, U>>::construct(
            result,
            &raw const witness,
            <DirectHandle<T> as UnwrapAllocationArg<V, *mut DirectHandle<T>>>::unwrap_allocation_arg(*args),
            *unwrap_allocation_arg::<U>(args_3),
        );
        <*const T_2 as DirectHandle_3<W, T_2>>::direct_handle(result, <Self as Isolate<W>>::isolate(this))
    }

    #[inline]
    pub unsafe fn make_with_allocation_u32<T: Copy>(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut u32,
    ) -> DirectHandle<SharedFunctionInfo>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        *const SharedFunctionInfo: DirectHandle_3<T, SharedFunctionInfo>,
    {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<SharedFunctionInfo>() as i32,
            allocation,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result =
            HeapObject::operator_new(size_of::<SharedFunctionInfo>(), &raw const witness) as *mut SharedFunctionInfo;
        SharedFunctionInfo::construct(result, &raw const witness, *unwrap_allocation_arg::<u32>(args) as i32);
        <*const SharedFunctionInfo as DirectHandle_3<T, SharedFunctionInfo>>::direct_handle(
            result,
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn make_with_allocation_allocation_type_shared_function_info<T: Copy>(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle<SharedFunctionInfo>,
        args_3: *mut *mut T,
    ) -> DirectHandle<SharedFunctionInfo>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        T: ForSandbox,
        *const SharedFunctionInfo: DirectHandle_3<T, SharedFunctionInfo>,
    {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<SharedFunctionInfo>() as i32,
            allocation,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result =
            HeapObject::operator_new(size_of::<SharedFunctionInfo>(), &raw const witness) as *mut SharedFunctionInfo;
        SharedFunctionInfo::construct_with_other(
            result,
            &raw const witness,
            unwrap_allocation_arg_direct_handle_ref::<SharedFunctionInfo>(*args),
            IsolateForSandbox::new::<T>(*unwrap_allocation_arg::<*mut T>(args_3)),
        );
        <*const SharedFunctionInfo as DirectHandle_3<T, SharedFunctionInfo>>::direct_handle(
            result,
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn make_with_allocation_string<T: Copy>(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandleUndefinedString,
        args_3: *mut DirectHandleUndefinedString,
        args_4: *mut DirectHandleUndefinedString,
        args_5: *mut i32,
        args_6: *mut i32,
        args_7: *mut i32,
        args_8: *mut i32,
    ) -> DirectHandle<SourceTextModuleInfoEntry>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        *const SourceTextModuleInfoEntry: DirectHandle_3<T, SourceTextModuleInfoEntry>,
    {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<SourceTextModuleInfoEntry>() as i32,
            allocation,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result = HeapObject::operator_new(size_of::<SourceTextModuleInfoEntry>(), &raw const witness)
            as *mut SourceTextModuleInfoEntry;
        SourceTextModuleInfoEntry::construct(
            result,
            &raw const witness,
            unwrap_allocation_arg_2::<Union<String, Undefined>>(*args),
            unwrap_allocation_arg_2::<Union<String, Undefined>>(*args_3),
            unwrap_allocation_arg_2::<Union<String, Undefined>>(*args_4),
            *unwrap_allocation_arg::<i32>(args_5),
            *unwrap_allocation_arg::<i32>(args_6),
            *unwrap_allocation_arg::<i32>(args_7),
            *unwrap_allocation_arg::<i32>(args_8),
        );
        <*const SourceTextModuleInfoEntry as DirectHandle_3<T, SourceTextModuleInfoEntry>>::direct_handle(
            result,
            <Self as Isolate<T>>::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn make<T: Copy, U: Copy, const ALLOCATION: u8>(this: *mut Self) -> DirectHandle<T>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<U>,
        T: Construct,
        *const T: DirectHandle_3<U, T>,
    {
        Self::make_with_allocation::<T, U>(this, AllocationType::allocation_type(ALLOCATION))
    }

    #[inline]
    pub unsafe fn make_direct_handle_ref<T: Copy, U: Copy, T_2: Copy, V: Copy, const ALLOCATION: u8>(
        this: *mut Self,
        args: *mut T,
        args_2: *mut DirectHandle<U>,
    ) -> DirectHandle<T_2>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<V>,
        T_2: Construct_2<T, U>,
        *const T_2: DirectHandle_3<V, T_2>,
    {
        Self::make_with_allocation_allocation_type::<T, U, T_2, V>(
            this,
            AllocationType::allocation_type(ALLOCATION),
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn make_old<T: Copy, U: Copy, T_2: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: *mut T,
        args_2: *mut U,
    ) -> DirectHandle<T_2>
    where
        Self: Make_2<T, U, T_2, *mut T, *mut V, W, X, Y>,
    {
        <Self as Make_2<T, U, T_2, *mut T, *mut V, W, X, Y>>::make(this, AllocationType::Old, args, args_2)
    }

    #[inline]
    pub unsafe fn make_ref<T: Copy, U: Copy, V: Copy, W: Copy, T_2: Copy, X: Copy, Y: Copy, const ALLOCATION: u8>(
        this: *mut Self,
        args: *mut DirectHandle<T>,
        args_2: *mut U,
        args_3: *mut DirectHandle<V>,
        args_4: *mut W,
    ) -> DirectHandle<T_2>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<Y>,
        T_2: Construct_3<X, U, V, W>,
        DirectHandle<T>: UnwrapAllocationArg<X, *mut DirectHandle<T>>,
        *const T_2: DirectHandle_3<Y, T_2>,
    {
        Self::make_with_allocation_direct_handle_ref::<T, U, V, W, T_2, X, Y>(
            this,
            AllocationType::allocation_type(ALLOCATION),
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn make_ref_old<T: Copy, U: Copy, T_2: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: *mut DirectHandle<T>,
        args_2: *mut U,
    ) -> DirectHandle<T_2>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<W>,
        T_2: literal_objects::Construct_2<V, U>,
        DirectHandle<T>: UnwrapAllocationArg<V, *mut DirectHandle<T>>,
        *const T_2: DirectHandle_3<W, T_2>,
    {
        Self::make_with_allocation_allocation_type_direct_handle_ref_ref::<T, U, T_2, V, W>(
            this,
            AllocationType::Old,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn make_string_union_direct_handle_ref<T: Copy>(
        this: *mut Self,
        args: *mut DirectHandleUndefinedString,
        args_2: *mut DirectHandleUndefinedString,
        args_3: *mut DirectHandleUndefinedString,
        args_4: *mut i32,
        args_5: *mut i32,
        args_6: *mut i32,
        args_7: *mut i32,
    ) -> DirectHandle<SourceTextModuleInfoEntry>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        *const SourceTextModuleInfoEntry: DirectHandle_3<T, SourceTextModuleInfoEntry>,
    {
        Self::make_with_allocation_string::<T>(
            this,
            AllocationType::Old,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
    }

    #[inline]
    pub unsafe fn new_number_from_uint<T: Copy, const ALLOCATION: u8>(this: *mut Self, value: u32) -> HandleHeapNumber
    where
        TaggedSmi: Handle_2<T, Smi>,
        Self: Isolate<T> + NewHeapNumber<ALLOCATION>,
    {
        let int32v = value as i32;
        if int32v >= 0 && Smi::is_valid::<i32>(int32v) {
            return HandleHeapNumber::from_handle::<Smi>(<TaggedSmi as Handle_2<T, Smi>>::handle(
                Smi::from_int(int32v),
                <Self as Isolate<T>>::isolate(this),
            ));
        }
        HandleHeapNumber::from_handle::<HeapNumber>(<Self as NewHeapNumber<ALLOCATION>>::new_heap_number(
            this,
            fast_ui2_d(value),
        ))
    }

    #[inline]
    pub unsafe fn new_number_from_int64<T: Copy, const ALLOCATION: u8>(
        this: *mut Self,
        value: isize,
    ) -> DirectHandleHeapNumber
    where
        TaggedSmi: DirectHandle_2<T, Smi>,
        Self: Isolate<T> + NewHeapNumber<ALLOCATION>,
    {
        if value <= i32::MAX as isize && value >= i32::MIN as isize && Smi::is_valid::<i32>(value as i32) {
            return DirectHandleHeapNumber::from_direct_handle_smi(
                <TaggedSmi as DirectHandle_2<T, Smi>>::direct_handle(
                    Smi::from_int(value as i32),
                    <Self as Isolate<T>>::isolate(this),
                ),
            );
        }
        DirectHandleHeapNumber::from_handle_heap_number(<Self as NewHeapNumber<ALLOCATION>>::new_heap_number(
            this,
            value as f64,
        ))
    }

    #[inline]
    pub unsafe fn new_heap_number_from_bits<const ALLOCATION: u8, T: Copy>(
        this: *mut Self,
        bits: usize,
    ) -> Handle<HeapNumber>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        *const HeapNumber: Handle_3<T, HeapNumber>,
    {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<HeapNumber>() as i32,
            AllocationType::allocation_type(ALLOCATION),
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let p = HeapObject::operator_new(size_of::<HeapNumber>(), &raw const witness) as *mut HeapNumber;
        HeapNumber::construct_float64(p, &raw const witness, Float64::from_bits(bits));
        <*const HeapNumber as Handle_3<T, HeapNumber>>::handle(p, <Self as Isolate<T>>::isolate(this))
    }

    pub unsafe fn new_code_wrapper<T: Copy>(this: *mut Self) -> DirectHandle<CodeWrapper>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        *const CodeWrapper: DirectHandle_3<T, CodeWrapper>,
    {
        Self::make::<CodeWrapper, T, { AllocationType::Old as u8 }>(this)
    }

    /// Allocates a protected fixed array in trusted space, initialized with zeros.
    pub unsafe fn new_protected_fixed_array<T: Copy, U: Copy>(
        this: *mut Self,
        length: u32,
    ) -> Handle<ProtectedFixedArray>
    where
        Tagged<ProtectedFixedArray>: Handle_2<T, ProtectedFixedArray>,
        U: EmptyProtectedFixedArray,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
        TaggedArrayBaseProtectedFixedArray:
            Allocate<T, ProtectedFixedArray, { ProtectedFixedArray::MAP_ROOT_INDEX as u16 }>,
    {
        if length == 0 {
            return Self::empty_protected_fixed_array::<T, U>(this);
        }
        ProtectedFixedArray::make::<T>(<Self as Isolate<T>>::isolate(this), length)
    }

    /// Allocates a fixed array-like object with given map and initialized with
    /// undefined values.
    pub unsafe fn new_fixed_array_with_map<T: Copy>(
        this: *mut Self,
        map: DirectHandle<Map>,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<FixedArray>
    where
        Self: AllocateRawArray + Isolate<T> + UndefinedValue,
        Tagged<FixedArray>: Handle_2<T, FixedArray>,
    {
        // Zero-length case must be handled outside, where the knowledge about
        // the map is.
        Self::new_fixed_array_with_filler::<T>(
            this,
            map,
            length,
            DirectHandle::<HeapObject>::from_handle_undefined(<Self as UndefinedValue>::undefined_value(this)),
            allocation,
        )
    }

    /// Allocate a new fixed array with non-existing entries (the hole).
    pub unsafe fn new_fixed_array_with_holes<T: Copy>(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<FixedArray>
    where
        Self: EmptyFixedArray + AllocateRawArray + Isolate<T> + FixedArrayMap + TheHoleValue,
        Tagged<FixedArray>: Handle_2<T, FixedArray>,
    {
        if length == 0 {
            return <Self as EmptyFixedArray>::empty_fixed_array(Self::impl_(this) as *mut Self);
        }
        Self::new_fixed_array_with_filler::<T>(
            this,
            DirectHandle::<Map>::from_handle(<Self as FixedArrayMap>::fixed_array_map(this)),
            length,
            DirectHandle::<HeapObject>::from_handle_the_hole(<Self as TheHoleValue>::the_hole_value(this)),
            allocation,
        )
    }

    pub unsafe fn new_fixed_array_with_filler<T: Copy>(
        this: *mut Self,
        map: DirectHandle<Map>,
        length: u32,
        filler: DirectHandle<HeapObject>,
        allocation: AllocationType,
    ) -> Handle<FixedArray>
    where
        Self: AllocateRawArray + Isolate<T>,
        Tagged<FixedArray>: Handle_2<T, FixedArray>,
    {
        let result = Self::allocate_raw_fixed_array(this, length, allocation);
        HeapObject::set_map_after_allocation::<T>(
            result.arrow(),
            <Self as Isolate<T>>::isolate(this),
            map.deref(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let array = cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(result);
        FixedArrayBase::set_length(array.arrow() as *mut FixedArrayBase, length);
        memset_tagged_slot_base::<CompressedObjectSlot>(
            <TaggedArrayBase<FixedArray, Object>>::raw_field_of_first_element::<CompressedObjectSlot, MainCage>(
                array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            )
            .base,
            TaggedMaybeObject::from_tagged_heap_object(filler.deref_heap_object()),
            length as usize,
        );
        <Tagged<FixedArray> as Handle_2<T, FixedArray>>::handle(array, <Self as Isolate<T>>::isolate(this))
    }

    /// Allocate a new fixed array with Tagged<Smi>(0) entries.
    pub unsafe fn new_fixed_array_with_zeroes<T: Copy>(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> DirectHandle<FixedArray>
    where
        Self: EmptyFixedArray + AllocateRawArray + Isolate<T> + ReadOnlyRoots,
        Tagged<FixedArray>: DirectHandle_2<T, FixedArray>,
    {
        if length == 0 {
            return DirectHandle::from_handle(<Self as EmptyFixedArray>::empty_fixed_array(
                Self::impl_(this) as *mut Self
            ));
        }
        if length > FixedArray::MAX_LENGTH {
            fatal_no_security_impact(c"Invalid FixedArray size %d".as_ptr(), rt::va!(length));
        }
        let result = Self::allocate_raw_fixed_array(this, length, allocation);
        HeapObject::set_map_after_allocation::<T>(
            result.arrow(),
            <Self as Isolate<T>>::isolate(this),
            <Tagged<Map>>::from_tagged_read_only(<Self as ReadOnlyRoots>::read_only_roots(this).fixed_array_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let array = cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(result);
        FixedArrayBase::set_length(array.arrow() as *mut FixedArrayBase, length);
        memset_tagged_slot_base::<CompressedObjectSlot>(
            <TaggedArrayBase<FixedArray, Object>>::raw_field_of_first_element::<CompressedObjectSlot, MainCage>(
                array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            )
            .base,
            TaggedMaybeObject::from_tagged_smi(Smi::zero()),
            length as usize,
        );
        <Tagged<FixedArray> as DirectHandle_2<T, FixedArray>>::direct_handle(array, <Self as Isolate<T>>::isolate(this))
    }

    /// Allocates a weak fixed array-like object with given map and initialized
    /// with undefined values. Length must be > 0.
    pub unsafe fn new_weak_fixed_array_with_map<T: Copy>(
        this: *mut Self,
        map: Tagged<Map>,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<WeakFixedArray>
    where
        Self: AllocateRawArray + Isolate<T> + ReadOnlyRoots,
        Tagged<WeakFixedArray>: Handle_2<T, WeakFixedArray>,
    {
        // Zero-length case must be handled outside.
        let result = <Self as AllocateRawArray>::allocate_raw_array(
            this,
            <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::size_for(length as i32),
            allocation,
            AllocationHint::new(),
            AllocationAlignment::TaggedAligned,
        );
        HeapObject::set_map_after_allocation::<T>(
            result.arrow(),
            <Self as Isolate<T>>::isolate(this),
            map,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let array = cast::<TaggedHeapObject, Tagged<WeakFixedArray>, WeakFixedArray, HeapObject>(result);
        FixedArrayBase::set_length(array.arrow() as *mut FixedArrayBase, length);
        memset_tagged_slot_base::<CompressedObjectSlot>(
            CompressedObjectSlot::from_slot_base::<CompressedMaybeObjectSlot>(
                <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::raw_field_of_first_element::<
                    CompressedMaybeObjectSlot,
                    MainCage,
                >(array.arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>)
                .base,
            )
            .base,
            TaggedMaybeObject::from_tagged_read_only::<Undefined>(
                <Self as ReadOnlyRoots>::read_only_roots(this).undefined_value(),
            ),
            length as usize,
        );
        <Tagged<WeakFixedArray> as Handle_2<T, WeakFixedArray>>::handle(array, <Self as Isolate<T>>::isolate(this))
    }

    /// Allocates a trusted weak fixed array in trusted space, initialized with
    /// zeros.
    pub unsafe fn new_trusted_weak_fixed_array<T: Copy, U: Copy>(
        this: *mut Self,
        length: u32,
    ) -> Handle<TrustedWeakFixedArray>
    where
        Tagged<TrustedWeakFixedArray>: Handle_2<T, TrustedWeakFixedArray>,
        U: EmptyTrustedWeakFixedArray,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
        TaggedArrayBaseTrustedWeakFixedArray:
            Allocate<T, TrustedWeakFixedArray, { TrustedWeakFixedArray::MAP_ROOT_INDEX as u16 }>,
    {
        // TODO(saelo): Move this check to TrustedWeakFixedArray::New once we have a
        // RO trusted space.
        if length == 0 {
            return Self::empty_trusted_weak_fixed_array::<T, U>(this);
        }
        TrustedWeakFixedArray::make::<T>(<Self as Isolate<T>>::isolate(this), length)
    }

    /// Allocates a protected weak fixed array in trusted space, initialized with
    /// zeros.
    pub unsafe fn new_protected_weak_fixed_array<T: Copy, U: Copy>(
        this: *mut Self,
        length: u32,
    ) -> Handle<ProtectedWeakFixedArray>
    where
        Tagged<ProtectedWeakFixedArray>: Handle_2<T, ProtectedWeakFixedArray>,
        U: EmptyProtectedWeakFixedArray,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
        TaggedArrayBaseProtectedWeakFixedArray:
            Allocate<T, ProtectedWeakFixedArray, { ProtectedWeakFixedArray::MAP_ROOT_INDEX as u16 }>,
    {
        // TODO(saelo): Move this check to ProtectedWeakFixedArray::New once we have
        // a RO trusted space.
        if length == 0 {
            return Self::empty_protected_weak_fixed_array::<T, U>(this);
        }
        ProtectedWeakFixedArray::make::<T>(<Self as Isolate<T>>::isolate(this), length)
    }

    pub unsafe fn new_deoptimization_literal_array<T: Copy, U: Copy>(
        this: *mut Self,
        length: u32,
    ) -> DirectHandle<DeoptimizationLiteralArray>
    where
        Tagged<TrustedWeakFixedArray>: Handle_2<T, TrustedWeakFixedArray>,
        U: EmptyTrustedWeakFixedArray,
        T: isolate::Heap<U>,
        Self: Isolate<T>,
        TaggedArrayBaseTrustedWeakFixedArray:
            Allocate<T, TrustedWeakFixedArray, { TrustedWeakFixedArray::MAP_ROOT_INDEX as u16 }>,
    {
        DirectHandle::<DeoptimizationLiteralArray>::from_handle(trusted_cast::<
            Handle<TrustedWeakFixedArray>,
            Handle<DeoptimizationLiteralArray>,
            DeoptimizationLiteralArray,
            TrustedWeakFixedArray,
        >(Self::new_trusted_weak_fixed_array::<T, U>(
            this, length,
        )))
    }

    pub unsafe fn new_deoptimization_frame_translation(
        this: *mut Self,
        length: u32,
    ) -> DirectHandle<DeoptimizationFrameTranslation>
    where
        Self: NewTrustedByteArray,
    {
        DirectHandle::from_handle(trusted_cast::<
            Handle<TrustedByteArray>,
            Handle<DeoptimizationFrameTranslation>,
            DeoptimizationFrameTranslation,
            TrustedByteArray,
        >(<Self as NewTrustedByteArray>::new_trusted_byte_array(
            this,
            length,
            AllocationType::Trusted,
        )))
    }

    /// Allocates a BytecodeArray object.
    /// The returned object will not yet be "published" (accessible from within
    /// the sandbox) as it must first be verified by the sandbox's
    /// BytecodeVerifier. Only afterwards will the object be usable.
    pub unsafe fn new_bytecode_array<T: Copy>(
        this: *mut Self,
        length: i32,
        raw_bytecodes: *const u8,
        frame_size: i32,
        parameter_count: u16,
        max_arguments: u16,
        constant_pool: DirectHandle<TrustedFixedArray>,
        handler_table: DirectHandle<TrustedByteArray>,
    ) -> Handle<BytecodeArray>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T> + AllocateRawWithImmortalMap,
        *const BytecodeWrapper: DirectHandle_3<T, BytecodeWrapper>,
        ExposedTrustedObject: InitDontPublish<T>,
        Tagged<BytecodeArray>: Handle_2<T, BytecodeArray>,
    {
        if length < 0 || length > BytecodeArray::MAX_LENGTH {
            fatal_no_security_impact(c"Fatal JavaScript invalid size error %d".as_ptr(), rt::va!(length));
        }
        let wrapper = Self::new_bytecode_wrapper::<T>(this, AllocationType::Old);
        let size = BytecodeArray::size_for(length);
        let result = <Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
            this,
            size,
            AllocationType::Trusted,
            <Tagged<Map>>::from_tagged_read_only(<Self as ReadOnlyRoots>::read_only_roots(this).bytecode_array_map()),
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let instance = trusted_cast::<TaggedHeapObject, Tagged<BytecodeArray>, BytecodeArray, HeapObject>(result);
        // BytecodeArrays are initially unpublished and are only published to the
        // sandbox after bytecode verification.
        <ExposedTrustedObject as InitDontPublish<T>>::init_dont_publish(
            instance.arrow() as *mut ExposedTrustedObject,
            <Self as Isolate<T>>::isolate(this),
        );
        BytecodeArray::set_length(instance.arrow(), length);
        BytecodeArray::set_frame_size(instance.arrow(), frame_size);
        BytecodeArray::set_parameter_count(instance.arrow(), parameter_count);
        BytecodeArray::set_max_arguments(instance.arrow(), max_arguments);
        BytecodeArray::set_incoming_new_target_or_generator_register(instance.arrow(), Register::invalid_value());
        BytecodeArray::set_constant_pool(
            instance.arrow(),
            constant_pool.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        BytecodeArray::set_handler_table(
            instance.arrow(),
            handler_table.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        BytecodeArray::clear_source_position_table(instance.arrow(), RELEASE_STORE);
        BytecodeArray::set_wrapper(instance.arrow(), wrapper.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        copy_bytes::<u8>(
            BytecodeArray::get_first_bytecode_address(instance.arrow()) as *mut u8,
            raw_bytecodes,
            length as usize,
        );
        BytecodeArray::clear_padding(instance.arrow());
        <Tagged<BytecodeArray> as Handle_2<T, BytecodeArray>>::handle(instance, <Self as Isolate<T>>::isolate(this))
    }

    pub unsafe fn new_bytecode_wrapper<T: Copy>(
        this: *mut Self,
        allocation: AllocationType,
    ) -> DirectHandle<BytecodeWrapper>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        *const BytecodeWrapper: DirectHandle_3<T, BytecodeWrapper>,
    {
        Self::make_with_allocation::<BytecodeWrapper, T>(this, allocation)
    }

    pub unsafe fn new_script_with_id<T: Copy>(
        this: *mut Self,
        mut source: DirectHandleUndefinedString,
        mut script_id: i32,
        script_event_type: ScriptEventType,
    ) -> Handle<Script>
    where
        DirectHandle<Script>: IndirectHandle<T, Script>,
        Impl: AllocateRaw + ProcessNewScript,
        Self: ReadOnlyRoots + Isolate<T>,
        *const Script: DirectHandle_3<T, Script>,
    {
        // Create and initialize script object.
        let script = <DirectHandle<Script> as IndirectHandle<T, Script>>::indirect_handle(
            Self::make_ref_old::<Union<String, Undefined>, i32, Script, TaggedStringUnion, T>(
                this,
                &raw mut source,
                &raw mut script_id,
            ),
            <Self as Isolate<T>>::isolate(this),
        );
        <Impl as ProcessNewScript>::process_new_script(
            Self::impl_(this),
            DirectHandle::<Script>::from_handle(script),
            script_event_type,
        );
        script
    }

    pub unsafe fn new_sloppy_arguments_elements<T: Copy>(
        this: *mut Self,
        length: u32,
        context: DirectHandle<Context>,
        arguments: DirectHandle<FixedArray>,
        allocation: AllocationType,
    ) -> DirectHandle<SloppyArgumentsElements>
    where
        Self: AllocateRawWithImmortalMap + ReadOnlyRoots + Isolate<T>,
        Tagged<SloppyArgumentsElements>: DirectHandle_2<T, SloppyArgumentsElements>,
    {
        let result = cast::<TaggedHeapObject, Tagged<SloppyArgumentsElements>, SloppyArgumentsElements, HeapObject>(
            <Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
                this,
                TaggedArrayBaseSloppyArgumentsElements::size_for(length as i32),
                allocation,
                <Tagged<Map>>::from_tagged_read_only(
                    <Self as ReadOnlyRoots>::read_only_roots(this).sloppy_arguments_elements_map(),
                ),
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        let write_barrier_mode: WriteBarrierMode = if matches!(allocation, AllocationType::Young) {
            WriteBarrierMode::SKIP_WRITE_BARRIER
        } else {
            WriteBarrierMode::UPDATE_WRITE_BARRIER
        };
        FixedArrayBase::set_length(result.arrow() as *mut FixedArrayBase, length);
        SloppyArgumentsElements::set_context(result.arrow(), context.deref(), write_barrier_mode);
        SloppyArgumentsElements::set_arguments(
            result.arrow(),
            TaggedFixedArrayUnionNumberDictionary::from_tagged::<FixedArray>(arguments.deref()),
            write_barrier_mode,
        );
        <Tagged<SloppyArgumentsElements> as DirectHandle_2<T, SloppyArgumentsElements>>::direct_handle(
            result,
            <Self as Isolate<T>>::isolate(this),
        )
    }

    pub unsafe fn new_array_list<T: Copy>(
        this: *mut Self,
        size: u32,
        allocation: AllocationType,
    ) -> DirectHandle<ArrayList>
    where
        ArrayList: fixed_array::Make<T>,
        Self: Isolate<T>,
    {
        <ArrayList as fixed_array::Make<T>>::make(<Self as Isolate<T>>::isolate(this), size, allocation)
    }

    pub unsafe fn new_shared_function_info_for_literal<T: Copy>(
        this: *mut Self,
        literal: *mut FunctionLiteral,
        script: DirectHandle<Script>,
        is_toplevel: bool,
    ) -> Handle<SharedFunctionInfo>
    where
        DirectHandle<SharedFunctionInfo>: IndirectHandle<T, SharedFunctionInfo>,
        Impl: AllocateRaw + AllocationTypeForInPlaceInternalizableString,
        Self: ReadOnlyRoots
            + Isolate<T>
            + EmptyString
            + NewRawStringWithMap<SeqOneByteString>
            + NewRawStringWithMap<SeqTwoByteString>,
        *const SharedFunctionInfo: DirectHandle_3<T, SharedFunctionInfo>,
        T: GetAndIncNextUniqueSfiId + isolate::Factory<Impl> + ForSandbox,
        SharedFunctionInfo: CreateAndSetUncompiledData<T>,
    {
        let kind = FunctionLiteral::kind(literal);
        let shared = Self::new_shared_function_info_string::<T>(
            this,
            MaybeDirectHandle::<String>::from_maybe_handle(FunctionLiteral::get_name::<T, Impl>(
                literal,
                <Self as Isolate<T>>::isolate(this),
            )),
            MaybeDirectHandle::<HeapObject>::new(),
            builtin::CompileLazy,
            0,
            DONT_ADAPT,
            kind,
        );
        SharedFunctionInfo::set_function_literal_id(
            shared.arrow().arrow(),
            FunctionLiteral::function_literal_id(literal),
            RELAXED_STORE,
        );
        FunctionLiteral::set_shared_function_info(literal, shared);
        SharedFunctionInfo::init_from_function_literal::<T>(<Self as Isolate<T>>::isolate(this), literal, is_toplevel);
        SharedFunctionInfo::set_script_isolate_for_sandbox(
            shared.arrow().arrow(),
            IsolateForSandbox::new::<T>(<Self as Isolate<T>>::isolate(this)),
            <Self as ReadOnlyRoots>::read_only_roots(this),
            script.deref().base,
            FunctionLiteral::function_literal_id(literal),
            false,
        );
        shared
    }

    /// Create a copy of a given SharedFunctionInfo for use as a placeholder in
    /// off-thread compilation
    pub unsafe fn clone_shared_function_info<T: Copy>(
        this: *mut Self,
        mut other: DirectHandle<SharedFunctionInfo>,
    ) -> Handle<SharedFunctionInfo>
    where
        DirectHandle<SharedFunctionInfo>: IndirectHandle<T, SharedFunctionInfo>,
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        T: ForSandbox,
        *const SharedFunctionInfo: DirectHandle_3<T, SharedFunctionInfo>,
    {
        <DirectHandle<SharedFunctionInfo> as IndirectHandle<T, SharedFunctionInfo>>::indirect_handle(
            Self::make_old::<DirectHandle<SharedFunctionInfo>, *mut T, SharedFunctionInfo, T, (), (), ()>(
                this,
                &raw mut other,
                &mut <Self as Isolate<T>>::isolate(this),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    pub unsafe fn new_shared_function_info_wrapper<T: Copy>(
        this: *mut Self,
        sfi: DirectHandle<SharedFunctionInfo>,
    ) -> DirectHandle<SharedFunctionInfoWrapper>
    where
        Self: ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        Tagged<SharedFunctionInfoWrapper>: DirectHandle_2<T, SharedFunctionInfoWrapper>,
    {
        let map = <Tagged<Map>>::from_tagged_read_only(
            <Self as ReadOnlyRoots>::read_only_roots(this).shared_function_info_wrapper_map(),
        );
        let wrapper =
            trusted_cast::<TaggedHeapObject, Tagged<SharedFunctionInfoWrapper>, SharedFunctionInfoWrapper, HeapObject>(
                Self::new_with_immortal_map(this, map, AllocationType::Trusted),
            );
        SharedFunctionInfoWrapper::set_shared_info(
            wrapper.arrow(),
            sfi.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        <Tagged<SharedFunctionInfoWrapper> as DirectHandle_2<T, SharedFunctionInfoWrapper>>::direct_handle(
            wrapper,
            <Self as Isolate<T>>::isolate(this),
        )
    }

    pub unsafe fn new_preparse_data<T: Copy>(
        this: *mut Self,
        data_length: i32,
        children_length: i32,
    ) -> Handle<PreparseData>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        *const PreparseData: Handle_3<T, PreparseData>,
    {
        let size = PreparseData::size_for(data_length, children_length);
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size,
            AllocationType::Old,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let p = HeapObject::operator_new(size_of::<PreparseData>(), &raw const witness) as *mut PreparseData;
        PreparseData::construct(p, &raw const witness, data_length, children_length);
        <*const PreparseData as Handle_3<T, PreparseData>>::handle(p, <Self as Isolate<T>>::isolate(this))
    }

    pub unsafe fn new_uncompiled_data_without_preparse_data<T: Copy>(
        this: *mut Self,
        inferred_name: DirectHandle<String>,
        start_position: i32,
        end_position: i32,
    ) -> DirectHandle<UncompiledDataWithoutPreparseData>
    where
        Self: ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        ExposedTrustedObject: InitAndPublish<T>,
        Tagged<UncompiledDataWithoutPreparseData>: DirectHandle_2<T, UncompiledDataWithoutPreparseData>,
    {
        let size = size_of::<UncompiledDataWithoutPreparseData>() as i32;
        let map = <Tagged<Map>>::from_tagged_read_only(
            <Self as ReadOnlyRoots>::read_only_roots(this).uncompiled_data_without_preparse_data_map(),
        );
        let result = trusted_cast::<
            TaggedHeapObject,
            Tagged<UncompiledDataWithoutPreparseData>,
            UncompiledDataWithoutPreparseData,
            HeapObject,
        >(<Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
            this,
            size,
            AllocationType::Trusted,
            map,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        ));
        UncompiledData::set_inferred_name(
            result.arrow() as *mut UncompiledData,
            inferred_name.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        UncompiledData::set_start_position(result.arrow() as *mut UncompiledData, start_position);
        UncompiledData::set_end_position(result.arrow() as *mut UncompiledData, end_position);
        <ExposedTrustedObject as InitAndPublish<T>>::init_and_publish(
            result.arrow() as *mut ExposedTrustedObject,
            <Self as Isolate<T>>::isolate(this),
        );
        <Tagged<UncompiledDataWithoutPreparseData> as DirectHandle_2<T, UncompiledDataWithoutPreparseData>>::direct_handle(result, <Self as Isolate<T>>::isolate(this))
    }

    pub unsafe fn new_uncompiled_data_with_preparse_data<T: Copy>(
        this: *mut Self,
        inferred_name: DirectHandle<String>,
        start_position: i32,
        end_position: i32,
        preparse_data: DirectHandle<PreparseData>,
    ) -> DirectHandle<UncompiledDataWithPreparseData>
    where
        Self: ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        ExposedTrustedObject: InitAndPublish<T>,
        Tagged<UncompiledDataWithPreparseData>: DirectHandle_2<T, UncompiledDataWithPreparseData>,
    {
        let size = size_of::<UncompiledDataWithPreparseData>() as i32;
        let map = <Tagged<Map>>::from_tagged_read_only(
            <Self as ReadOnlyRoots>::read_only_roots(this).uncompiled_data_with_preparse_data_map(),
        );
        let result = trusted_cast::<
            TaggedHeapObject,
            Tagged<UncompiledDataWithPreparseData>,
            UncompiledDataWithPreparseData,
            HeapObject,
        >(<Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
            this,
            size,
            AllocationType::Trusted,
            map,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        ));
        UncompiledData::set_inferred_name(
            result.arrow() as *mut UncompiledData,
            inferred_name.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        UncompiledData::set_start_position(result.arrow() as *mut UncompiledData, start_position);
        UncompiledData::set_end_position(result.arrow() as *mut UncompiledData, end_position);
        UncompiledDataWithPreparseData::set_preparse_data(
            result.arrow(),
            preparse_data.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        <ExposedTrustedObject as InitAndPublish<T>>::init_and_publish(
            result.arrow() as *mut ExposedTrustedObject,
            <Self as Isolate<T>>::isolate(this),
        );
        <Tagged<UncompiledDataWithPreparseData> as DirectHandle_2<T, UncompiledDataWithPreparseData>>::direct_handle(
            result,
            <Self as Isolate<T>>::isolate(this),
        )
    }

    pub unsafe fn new_uncompiled_data_without_preparse_data_with_job<T: Copy>(
        this: *mut Self,
        inferred_name: DirectHandle<String>,
        start_position: i32,
        end_position: i32,
    ) -> DirectHandle<UncompiledDataWithoutPreparseDataWithJob>
    where
        Self: ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        ExposedTrustedObject: InitAndPublish<T>,
        Tagged<UncompiledDataWithoutPreparseDataWithJob>: DirectHandle_2<T, UncompiledDataWithoutPreparseDataWithJob>,
    {
        let size = size_of::<UncompiledDataWithoutPreparseDataWithJob>() as i32;
        let map = <Tagged<Map>>::from_tagged_read_only(
            <Self as ReadOnlyRoots>::read_only_roots(this).uncompiled_data_without_preparse_data_with_job_map(),
        );
        let result = trusted_cast::<
            TaggedHeapObject,
            Tagged<UncompiledDataWithoutPreparseDataWithJob>,
            UncompiledDataWithoutPreparseDataWithJob,
            HeapObject,
        >(<Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
            this,
            size,
            AllocationType::Trusted,
            map,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        ));
        UncompiledData::set_inferred_name(
            result.arrow() as *mut UncompiledData,
            inferred_name.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        UncompiledData::set_start_position(result.arrow() as *mut UncompiledData, start_position);
        UncompiledData::set_end_position(result.arrow() as *mut UncompiledData, end_position);
        UncompiledDataWithoutPreparseDataWithJob::set_job(result.arrow(), NULL_ADDRESS);
        <ExposedTrustedObject as InitAndPublish<T>>::init_and_publish(
            result.arrow() as *mut ExposedTrustedObject,
            <Self as Isolate<T>>::isolate(this),
        );
        <Tagged<UncompiledDataWithoutPreparseDataWithJob> as DirectHandle_2<
            T,
            UncompiledDataWithoutPreparseDataWithJob,
        >>::direct_handle(result, <Self as Isolate<T>>::isolate(this))
    }

    pub unsafe fn new_uncompiled_data_with_preparse_data_and_job<T: Copy>(
        this: *mut Self,
        inferred_name: DirectHandle<String>,
        start_position: i32,
        end_position: i32,
        preparse_data: DirectHandle<PreparseData>,
    ) -> DirectHandle<UncompiledDataWithPreparseDataAndJob>
    where
        Self: ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        ExposedTrustedObject: InitAndPublish<T>,
        Tagged<UncompiledDataWithPreparseDataAndJob>: DirectHandle_2<T, UncompiledDataWithPreparseDataAndJob>,
    {
        let size = size_of::<UncompiledDataWithPreparseDataAndJob>() as i32;
        let map = <Tagged<Map>>::from_tagged_read_only(
            <Self as ReadOnlyRoots>::read_only_roots(this).uncompiled_data_with_preparse_data_and_job_map(),
        );
        let result = trusted_cast::<
            TaggedHeapObject,
            Tagged<UncompiledDataWithPreparseDataAndJob>,
            UncompiledDataWithPreparseDataAndJob,
            HeapObject,
        >(<Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
            this,
            size,
            AllocationType::Trusted,
            map,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        ));
        UncompiledData::set_inferred_name(
            result.arrow() as *mut UncompiledData,
            inferred_name.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        UncompiledData::set_start_position(result.arrow() as *mut UncompiledData, start_position);
        UncompiledData::set_end_position(result.arrow() as *mut UncompiledData, end_position);
        UncompiledDataWithPreparseData::set_preparse_data(
            result.arrow() as *mut UncompiledDataWithPreparseData,
            preparse_data.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        UncompiledDataWithPreparseDataAndJob::set_job(result.arrow(), NULL_ADDRESS);
        <ExposedTrustedObject as InitAndPublish<T>>::init_and_publish(
            result.arrow() as *mut ExposedTrustedObject,
            <Self as Isolate<T>>::isolate(this),
        );
        <Tagged<UncompiledDataWithPreparseDataAndJob> as DirectHandle_2<T, UncompiledDataWithPreparseDataAndJob>>::direct_handle(result, <Self as Isolate<T>>::isolate(this))
    }

    pub unsafe fn new_shared_function_info_string<T: Copy>(
        this: *mut Self,
        maybe_name: MaybeDirectHandle<String>,
        maybe_function_data: MaybeDirectHandle<HeapObject>,
        builtin: Builtin,
        len: i32,
        adapt: StrongAlias<AdaptArgumentsTag, bool>,
        kind: FunctionKind,
    ) -> Handle<SharedFunctionInfo>
    where
        DirectHandle<SharedFunctionInfo>: IndirectHandle<T, SharedFunctionInfo>,
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        *const SharedFunctionInfo: DirectHandle_3<T, SharedFunctionInfo>,
        T: GetAndIncNextUniqueSfiId,
    {
        let shared = Self::new_shared_function_info::<T>(this, AllocationType::Old);
        let raw = shared.deref();
        // Function names are assumed to be flat elsewhere.
        let mut shared_name = DirectHandle::<String>::new();
        let has_shared_name = maybe_name.to_handle(&raw mut shared_name);
        if has_shared_name {
            SharedFunctionInfo::set_name_or_scope_info(
                raw.arrow(),
                TaggedUnion::<UnionStringSmi, TaggedObject>::from_tagged::<String>(shared_name.deref()),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        let mut function_data = DirectHandle::<HeapObject>::new();
        if maybe_function_data.to_handle(&raw mut function_data) {
            // If we pass function_data then we shouldn't pass a builtin index, and
            // the function_data should not be code with a builtin.
            if is_exposed_trusted_object(function_data.deref_heap_object()) {
                SharedFunctionInfo::set_trusted_data(
                    raw.arrow(),
                    trusted_cast::<TaggedHeapObject, Tagged<ExposedTrustedObject>, ExposedTrustedObject, HeapObject>(
                        function_data.deref_heap_object(),
                    ),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            } else {
                SharedFunctionInfo::set_untrusted_data(
                    raw.arrow(),
                    TaggedObject::from_tagged_impl(function_data.deref_heap_object().base),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        } else if Builtins::IsBuiltinId(builtin) {
            SharedFunctionInfo::set_builtin_id(raw.arrow(), builtin);
        }
        SharedFunctionInfo::calculate_construct_as_builtin(raw.arrow());
        SharedFunctionInfo::set_kind(raw.arrow(), kind);
        if *StrongAlias::<AdaptArgumentsTag, bool>::to_bool(&raw const adapt) {
            SharedFunctionInfo::set_formal_parameter_count(raw.arrow(), js_parameter_count(len) as u16);
        } else {
            SharedFunctionInfo::dont_adapt_arguments(raw.arrow());
        }
        SharedFunctionInfo::set_length(raw.arrow(), len as u16);
        shared
    }

    /// Allocates a fixed array for name-value pairs of boilerplate properties and
    /// records the number of properties we need to store in the backing store.
    pub unsafe fn new_object_boilerplate_description<T: Copy>(
        this: *mut Self,
        boilerplate: u32,
        backing_store_size: u32,
    ) -> Handle<ObjectBoilerplateDescription>
    where
        ObjectBoilerplateDescription: literal_objects::Make<T>,
        Self: Isolate<T>,
    {
        <ObjectBoilerplateDescription as literal_objects::Make<T>>::make(
            <Self as Isolate<T>>::isolate(this),
            boilerplate,
            backing_store_size,
            AllocationType::Old,
        )
    }

    /// Create a new ArrayBoilerplateDescription struct.
    pub unsafe fn new_array_boilerplate_description<T: Copy>(
        this: *mut Self,
        mut elements_kind: ElementsKind,
        mut constant_values: DirectHandle<FixedArrayBase>,
    ) -> Handle<ArrayBoilerplateDescription>
    where
        DirectHandle<ArrayBoilerplateDescription>: IndirectHandle<T, ArrayBoilerplateDescription>,
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        *const ArrayBoilerplateDescription: DirectHandle_3<T, ArrayBoilerplateDescription>,
    {
        <DirectHandle<ArrayBoilerplateDescription> as IndirectHandle<T, ArrayBoilerplateDescription>>::indirect_handle(
            Self::make_direct_handle_ref::<
                ElementsKind,
                FixedArrayBase,
                ArrayBoilerplateDescription,
                T,
                { AllocationType::Old as u8 },
            >(this, &raw mut elements_kind, &raw mut constant_values),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    pub unsafe fn new_regexp_data_wrapper<T: Copy>(this: *mut Self) -> DirectHandle<RegExpDataWrapper>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        *const RegExpDataWrapper: DirectHandle_3<T, RegExpDataWrapper>,
    {
        Self::make::<RegExpDataWrapper, T, { AllocationType::Old as u8 }>(this)
    }

    pub unsafe fn new_regexp_boilerplate_description<T: Copy>(
        this: *mut Self,
        mut data: DirectHandle<RegExpData>,
        mut flags: TaggedSmi,
    ) -> DirectHandle<RegExpBoilerplateDescription>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        *const RegExpBoilerplateDescription: DirectHandle_3<T, RegExpBoilerplateDescription>,
    {
        Self::make_ref_old::<RegExpData, TaggedSmi, RegExpBoilerplateDescription, Tagged<RegExpData>, T>(
            this,
            &raw mut data,
            &raw mut flags,
        )
    }

    /// Create a new TemplateObjectDescription struct.
    pub unsafe fn new_template_object_description<T: Copy>(
        this: *mut Self,
        mut raw_strings: DirectHandle<FixedArray>,
        mut cooked_strings: DirectHandle<FixedArray>,
    ) -> Handle<TemplateObjectDescription>
    where
        DirectHandle<TemplateObjectDescription>: IndirectHandle<T, TemplateObjectDescription>,
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        *const TemplateObjectDescription: DirectHandle_3<T, TemplateObjectDescription>,
    {
        <DirectHandle<TemplateObjectDescription> as IndirectHandle<T, TemplateObjectDescription>>::indirect_handle(
            Self::make_old::<
                DirectHandle<FixedArray>,
                DirectHandle<FixedArray>,
                TemplateObjectDescription,
                DirectHandle<FixedArray>,
                Tagged<FixedArray>,
                Tagged<FixedArray>,
                T,
            >(this, &raw mut raw_strings, &raw mut cooked_strings),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    /// Allocates a FeedbackMetadata object and zeroes the data section.
    pub unsafe fn new_feedback_metadata<T: Copy>(
        this: *mut Self,
        slot_count: i32,
        create_closure_slot_count: i32,
        allocation: AllocationType,
    ) -> Handle<FeedbackMetadata>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        *const FeedbackMetadata: Handle_3<T, FeedbackMetadata>,
    {
        let size = FeedbackMetadata::size_for(slot_count, create_closure_slot_count);
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size,
            allocation,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        // Fields have been zeroed out but not initialized, so this object will not
        // pass object verification at this point.
        let p = HeapObject::operator_new(size_of::<FeedbackMetadata>(), &raw const witness) as *mut FeedbackMetadata;
        FeedbackMetadata::construct(p, &raw const witness, slot_count, create_closure_slot_count);
        <*const FeedbackMetadata as Handle_3<T, FeedbackMetadata>>::handle(p, <Self as Isolate<T>>::isolate(this))
    }

    pub unsafe fn new_coverage_info<T: Copy>(
        this: *mut Self,
        slots: *const ZoneVector<SourceRange>,
    ) -> Handle<CoverageInfo>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        *const CoverageInfo: Handle_3<T, CoverageInfo>,
    {
        let slot_count = ZoneVector::<SourceRange>::size(slots) as i32;
        let size = CoverageInfo::size_for(slot_count);
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size,
            AllocationType::Old,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let p = HeapObject::operator_new(size_of::<CoverageInfo>(), &raw const witness) as *mut CoverageInfo;
        CoverageInfo::construct(p, &raw const witness, slots);
        <*const CoverageInfo as Handle_3<T, CoverageInfo>>::handle(p, <Self as Isolate<T>>::isolate(this))
    }

    pub unsafe fn make_or_find_two_character_string<T: Copy>(this: *mut Self, c1: u16, c2: u16) -> Handle<String>
    where
        Self: ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        DirectHandle<InternalizedString>: IndirectHandle<T, InternalizedString>,
        PtrComprCageBase: New<T>,
        String: IsEqualTo<u8, T, { EqualityType::NoLengthCheck as i32 }>
            + IsEqualTo<u16, T, { EqualityType::NoLengthCheck as i32 }>,
        Tagged<InternalizedString>: DirectHandle_2<T, InternalizedString>,
        Impl: CanAllocateInReadOnlySpace + AllocationTypeForInPlaceInternalizableString,
        Tagged<SeqOneByteString>: Handle_2<T, SeqOneByteString>,
        T: isolate::Factory<Impl> + StringTable,
        Tagged<SeqTwoByteString>: Handle_2<T, SeqTwoByteString>,
    {
        if (c1 | c2) <= Latin1::MAX_CHAR {
            let mut buffer: [u8; 2] = [c1 as u8, c2 as u8];
            return Handle::from_handle::<InternalizedString>(Self::internalize_string_u8::<T>(
                this,
                ConstVector::<u8>::with_data(&raw mut buffer as *const u8, 2),
            ));
        }
        let mut buffer: [u16; 2] = [c1, c2];
        Handle::from_handle::<InternalizedString>(Self::internalize_string_u16::<T>(
            this,
            ConstVector::<u16>::with_data(&raw mut buffer as *const u16, 2),
        ))
    }

    pub unsafe fn internalize_string_with_key<StringTableKey: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        key: *mut StringTableKey,
    ) -> Handle<InternalizedString>
    where
        DirectHandle<InternalizedString>: IndirectHandle<T, InternalizedString>,
        string_table::StringTable: LookupKey<T, StringTableKey, U>,
        T: StringTable,
        Self: Isolate<T>,
    {
        <DirectHandle<InternalizedString> as IndirectHandle<T, InternalizedString>>::indirect_handle(
            <string_table::StringTable as LookupKey<T, StringTableKey, U>>::lookup_key(
                <T as StringTable>::string_table(<Self as Isolate<T>>::isolate(this)),
                <Self as Isolate<T>>::isolate(this),
                key,
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    pub unsafe fn internalize_string_u8<T: Copy>(this: *mut Self, string: ConstVector<u8>) -> Handle<InternalizedString>
    where
        Self: ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        DirectHandle<InternalizedString>: IndirectHandle<T, InternalizedString>,
        PtrComprCageBase: New<T>,
        String: IsEqualTo<u8, T, { EqualityType::NoLengthCheck as i32 }>,
        Tagged<InternalizedString>: DirectHandle_2<T, InternalizedString>,
        Impl: CanAllocateInReadOnlySpace + AllocationTypeForInPlaceInternalizableString,
        Tagged<SeqOneByteString>: Handle_2<T, SeqOneByteString>,
        T: isolate::Factory<Impl> + StringTable,
    {
        rt::local!(
            key = SequentialStringKeyVtable::<u8>::construct(
                string,
                HashSeed::from_read_only_roots(<Self as ReadOnlyRoots>::read_only_roots(this))
            )
        );
        Self::internalize_string_with_key::<SequentialStringKeyVtable<u8>, T, Impl>(this, key)
    }

    pub unsafe fn internalize_string_u16<T: Copy>(
        this: *mut Self,
        string: ConstVector<u16>,
    ) -> Handle<InternalizedString>
    where
        Self: ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        DirectHandle<InternalizedString>: IndirectHandle<T, InternalizedString>,
        PtrComprCageBase: New<T>,
        String: IsEqualTo<u16, T, { EqualityType::NoLengthCheck as i32 }>,
        Tagged<InternalizedString>: DirectHandle_2<T, InternalizedString>,
        Impl: CanAllocateInReadOnlySpace + AllocationTypeForInPlaceInternalizableString,
        Tagged<SeqOneByteString>: Handle_2<T, SeqOneByteString>,
        T: isolate::Factory<Impl> + StringTable,
        Tagged<SeqTwoByteString>: Handle_2<T, SeqTwoByteString>,
    {
        rt::local!(
            key = SequentialStringKeyVtable::<u16>::construct(
                string,
                HashSeed::from_read_only_roots(<Self as ReadOnlyRoots>::read_only_roots(this))
            )
        );
        Self::internalize_string_with_key::<SequentialStringKeyVtable<u16>, T, Impl>(this, key)
    }

    pub unsafe fn new_one_byte_internalized_string<T: Copy>(
        this: *mut Self,
        str_: ConstVector<u8>,
        raw_hash_field: u32,
    ) -> Handle<InternalizedString>
    where
        Self: ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        Impl: CanAllocateInReadOnlySpace + AllocationTypeForInPlaceInternalizableString,
        Tagged<SeqOneByteString>: Handle_2<T, SeqOneByteString>,
    {
        let result = Self::allocate_raw_one_byte_internalized_string::<T>(this, str_.length(), raw_hash_field);
        // No synchronization is needed since the shared string hasn't yet escaped to
        // script.
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        {
            rt::temp!(t, SharedStringAccessGuardIfNeeded);
            let object = result.arrow().arrow();
            SharedStringAccessGuardIfNeeded::not_needed(t.p());
            mem_copy(
                SeqOneByteString::get_chars_with_access_guard(object, no_gc, t.live()) as *mut rt::c_void,
                str_.begin() as *const rt::c_void,
                str_.length() as usize,
            );
        }
        cast::<Handle<SeqOneByteString>, Handle<InternalizedString>, InternalizedString, SeqOneByteString>(result)
    }

    pub unsafe fn new_two_byte_internalized_string<T: Copy>(
        this: *mut Self,
        str_: ConstVector<u16>,
        raw_hash_field: u32,
    ) -> Handle<InternalizedString>
    where
        Self: ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        Impl: CanAllocateInReadOnlySpace + AllocationTypeForInPlaceInternalizableString,
        Tagged<SeqTwoByteString>: Handle_2<T, SeqTwoByteString>,
    {
        let result = Self::allocate_raw_two_byte_internalized_string::<T>(this, str_.length(), raw_hash_field);
        // No synchronization is needed since the shared string hasn't yet escaped to
        // script.
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        {
            rt::temp!(t, SharedStringAccessGuardIfNeeded);
            let object = result.arrow().arrow();
            SharedStringAccessGuardIfNeeded::not_needed(t.p());
            mem_copy(
                SeqTwoByteString::get_chars_with_access_guard(object, no_gc, t.live()) as *mut rt::c_void,
                str_.begin() as *const rt::c_void,
                str_.length().wrapping_mul(UC16_SIZE) as usize,
            );
        }
        cast::<Handle<SeqTwoByteString>, Handle<InternalizedString>, InternalizedString, SeqTwoByteString>(result)
    }

    pub unsafe fn new_one_byte_internalized_string_from_two_byte<T: Copy>(
        this: *mut Self,
        str_: ConstVector<u16>,
        raw_hash_field: u32,
    ) -> DirectHandle<InternalizedString>
    where
        Self: ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        Impl: CanAllocateInReadOnlySpace + AllocationTypeForInPlaceInternalizableString,
        Tagged<SeqOneByteString>: Handle_2<T, SeqOneByteString>,
    {
        let result = DirectHandle::<SeqOneByteString>::from_handle(
            Self::allocate_raw_one_byte_internalized_string::<T>(this, str_.length(), raw_hash_field),
        );
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        {
            rt::temp!(t, SharedStringAccessGuardIfNeeded);
            let object = result.arrow().arrow().arrow();
            SharedStringAccessGuardIfNeeded::not_needed(t.p());
            copy_chars_u16_u8(
                SeqOneByteString::get_chars_with_access_guard(object, no_gc, t.live()),
                str_.begin(),
                str_.length() as usize,
            );
        }
        cast::<DirectHandle<SeqOneByteString>, DirectHandle<InternalizedString>, InternalizedString, SeqOneByteString>(
            result,
        )
    }

    /// Allocates and partially initializes an one-byte or two-byte String. The
    /// characters of the string are uninitialized. Currently used in regexp code
    /// only, where they are allocated in old space.
    pub unsafe fn new_raw_one_byte_string(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle<SeqOneByteString>
    where
        Self: ReadOnlyRoots + NewRawStringWithMap<SeqOneByteString>,
        Impl: AllocationTypeForInPlaceInternalizableString,
    {
        // TODO(manoskouk): This sometimes uses a shared allocation type. We might
        // have to find its usages and add publish guards.
        let map = <Tagged<Map>>::from_tagged_read_only(
            <Self as ReadOnlyRoots>::read_only_roots(this).seq_one_byte_string_map(),
        );
        <Self as NewRawStringWithMap<SeqOneByteString>>::new_raw_string_with_map(
            this,
            length,
            map,
            Self::refine_allocation_type_for_in_place_internalizable_string(this, allocation, map),
            hint,
        )
    }

    pub unsafe fn new_raw_two_byte_string(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle<SeqTwoByteString>
    where
        Self: ReadOnlyRoots + NewRawStringWithMap<SeqTwoByteString>,
        Impl: AllocationTypeForInPlaceInternalizableString,
    {
        // TODO(manoskouk): This sometimes uses a shared allocation type. We might
        // have to find its usages and add publish guards.
        let map = <Tagged<Map>>::from_tagged_read_only(
            <Self as ReadOnlyRoots>::read_only_roots(this).seq_two_byte_string_map(),
        );
        <Self as NewRawStringWithMap<SeqTwoByteString>>::new_raw_string_with_map(
            this,
            length,
            map,
            Self::refine_allocation_type_for_in_place_internalizable_string(this, allocation, map),
            hint,
        )
    }

    pub unsafe fn new_raw_shared_one_byte_string(this: *mut Self, length: u32) -> MaybeHandle<SeqOneByteString>
    where
        Self: NewRawStringWithMap<SeqOneByteString> + ReadOnlyRoots,
    {
        <Self as NewRawStringWithMap<SeqOneByteString>>::new_raw_string_with_map(
            this,
            length,
            <Tagged<Map>>::from_tagged_read_only(
                <Self as ReadOnlyRoots>::read_only_roots(this).shared_seq_one_byte_string_map(),
            ),
            AllocationType::SharedOld,
            AllocationHint::new(),
        )
    }

    pub unsafe fn new_raw_shared_two_byte_string(this: *mut Self, length: u32) -> MaybeHandle<SeqTwoByteString>
    where
        Self: NewRawStringWithMap<SeqTwoByteString> + ReadOnlyRoots,
    {
        <Self as NewRawStringWithMap<SeqTwoByteString>>::new_raw_string_with_map(
            this,
            length,
            <Tagged<Map>>::from_tagged_read_only(
                <Self as ReadOnlyRoots>::read_only_roots(this).shared_seq_two_byte_string_map(),
            ),
            AllocationType::SharedOld,
            AllocationHint::new(),
        )
    }

    pub unsafe fn new_cons_string_string_2<T: Copy>(
        this: *mut Self,
        left: DirectHandle<String>,
        right: DirectHandle<String>,
        length: i32,
        one_byte: bool,
        allocation: AllocationType,
    ) -> Handle<String>
    where
        Self: AllocateRawWithImmortalMap + ReadOnlyRoots + Isolate<T>,
        Tagged<ConsString>: Handle_2<T, ConsString>,
    {
        synchronization_point!(basic_string_view::<i8, CharTraitsI8> {
            __data: c"NewConsString".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData
        });
        // If either of the inputs is thin, it means this is a background compilation
        // thread and the main thread made it thin after our check.
        let result = cast::<TaggedHeapObject, Tagged<ConsString>, ConsString, HeapObject>(if one_byte {
            Self::new_with_immortal_map(
                this,
                <Tagged<Map>>::from_tagged_read_only(
                    <Self as ReadOnlyRoots>::read_only_roots(this).cons_one_byte_string_map(),
                ),
                allocation,
            )
        } else {
            Self::new_with_immortal_map(
                this,
                <Tagged<Map>>::from_tagged_read_only(
                    <Self as ReadOnlyRoots>::read_only_roots(this).cons_two_byte_string_map(),
                ),
                allocation,
            )
        });
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::get_write_barrier_mode(&raw mut mode, result.arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        Name::set_raw_hash_field(result.arrow() as *mut Name, Name::EMPTY_HASH_FIELD as u32);
        String::set_length(result.arrow() as *mut String, length as u32);
        ConsString::set_first(result.arrow(), left.deref(), WriteBarrierModeScope::deref(&raw mut mode));
        ConsString::set_second(result.arrow(), right.deref(), WriteBarrierModeScope::deref(&raw mut mode));
        Handle::from_handle::<ConsString>(<Tagged<ConsString> as Handle_2<T, ConsString>>::handle(
            result,
            <Self as Isolate<T>>::isolate(this),
        ))
    }

    pub unsafe fn number_to_string_with_number(
        this: *mut Self,
        number: DirectHandle<Object>,
        mode: NumberCacheMode,
    ) -> Handle<String>
    where
        Self: SmiToString + DoubleToString,
    {
        if is_smi_object(number.deref_object()) {
            return <Self as SmiToString>::smi_to_string(
                this,
                cast::<TaggedObject, TaggedSmi, Smi, Object>(number.deref_object()),
                mode,
            );
        }
        let double_value = HeapNumber::value(
            cast::<DirectHandle<Object>, DirectHandle<HeapNumber>, HeapNumber, Object>(number).arrow().arrow().arrow(),
        );
        // Try to canonicalize doubles.
        <Self as DoubleToString>::double_to_string(this, double_value, true, mode)
    }

    /// Allocates a new BigInt with {length} digits. Only to be used by
    /// MutableBigInt::New*.
    pub unsafe fn new_bigint<T: Copy>(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<FreshlyAllocatedBigInt>
    where
        Self: AllocateRawWithImmortalMap + ReadOnlyRoots + Isolate<T>,
        Tagged<FreshlyAllocatedBigInt>: Handle_2<T, FreshlyAllocatedBigInt>,
    {
        if length > BigIntBase::MAX_LENGTH {
            fatal_no_security_impact(c"Fatal JavaScript invalid size error %d".as_ptr(), rt::va!(length));
        }
        let result = <Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
            this,
            BigInt::size_for(length) as i32,
            allocation,
            <Tagged<Map>>::from_tagged_read_only(<Self as ReadOnlyRoots>::read_only_roots(this).bigint_map()),
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let bigint =
            cast::<TaggedHeapObject, Tagged<FreshlyAllocatedBigInt>, FreshlyAllocatedBigInt, HeapObject>(result);
        <Tagged<FreshlyAllocatedBigInt> as Handle_2<T, FreshlyAllocatedBigInt>>::handle(
            bigint,
            <Self as Isolate<T>>::isolate(this),
        )
    }

    /// Create a serialized scope info.
    pub unsafe fn new_scope_info<T: Copy>(this: *mut Self, length: i32, type_: AllocationType) -> Handle<ScopeInfo>
    where
        Self: AllocateRawWithImmortalMap + ReadOnlyRoots + Isolate<T>,
        Tagged<ScopeInfo>: Handle_2<T, ScopeInfo>,
    {
        let size = ScopeInfo::size_for(length);
        let obj = <Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
            this,
            size,
            type_,
            <Tagged<Map>>::from_tagged_read_only(<Self as ReadOnlyRoots>::read_only_roots(this).scope_info_map()),
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let scope_info = cast::<TaggedHeapObject, Tagged<ScopeInfo>, ScopeInfo, HeapObject>(obj);
        ScopeInfo::initialize_tagged_members(
            scope_info.arrow(),
            TaggedObject::from_tagged_impl(
                <Self as ReadOnlyRoots>::read_only_roots(this).undefined_value().base.base.base,
            ),
            length,
        );
        <Tagged<ScopeInfo> as Handle_2<T, ScopeInfo>>::handle(scope_info, <Self as Isolate<T>>::isolate(this))
    }

    pub unsafe fn new_source_text_module_info<T: Copy>(this: *mut Self) -> DirectHandle<SourceTextModuleInfo>
    where
        Self: AllocateRawArray + Isolate<T> + UndefinedValue,
        Tagged<FixedArray>: Handle_2<T, FixedArray>,
        T: isolate::RootsTable,
    {
        DirectHandle::from_handle(cast::<
            Handle<FixedArray>,
            Handle<SourceTextModuleInfo>,
            SourceTextModuleInfo,
            FixedArray,
        >(Self::new_fixed_array_with_map::<T>(
            this,
            DirectHandle::<Map>::from_handle(Self::module_info_map::<T>(this)),
            SourceTextModuleInfo::LENGTH,
            AllocationType::Old,
        )))
    }

    pub unsafe fn new_shared_function_info<T: Copy>(
        this: *mut Self,
        allocation: AllocationType,
    ) -> Handle<SharedFunctionInfo>
    where
        DirectHandle<SharedFunctionInfo>: IndirectHandle<T, SharedFunctionInfo>,
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        *const SharedFunctionInfo: DirectHandle_3<T, SharedFunctionInfo>,
        T: GetAndIncNextUniqueSfiId,
    {
        <DirectHandle<SharedFunctionInfo> as IndirectHandle<T, SharedFunctionInfo>>::indirect_handle(
            Self::make_with_allocation_u32::<T>(
                this,
                allocation,
                &mut <T as GetAndIncNextUniqueSfiId>::get_and_inc_next_unique_sfi_id(<Self as Isolate<T>>::isolate(
                    this,
                )),
            ),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    pub unsafe fn new_descriptor_array<T: Copy>(
        this: *mut Self,
        number_of_descriptors: i32,
        slack: i32,
        allocation: AllocationType,
    ) -> Handle<DescriptorArray>
    where
        Self: AllocateRawWithImmortalMap + ReadOnlyRoots + Isolate<T>,
        Tagged<DescriptorArray>: Handle_2<T, DescriptorArray>,
    {
        let number_of_all_descriptors = number_of_descriptors.wrapping_add(slack);
        // Zero-length case must be handled outside.
        let size = DescriptorArray::size_for(number_of_all_descriptors);
        let obj = <Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
            this,
            size,
            allocation,
            <Tagged<Map>>::from_tagged_read_only(<Self as ReadOnlyRoots>::read_only_roots(this).descriptor_array_map()),
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let array = cast::<TaggedHeapObject, Tagged<DescriptorArray>, DescriptorArray, HeapObject>(obj);
        DescriptorArray::initialize(
            array.arrow(),
            <Tagged<EnumCache>>::from_tagged_read_only(
                <Self as ReadOnlyRoots>::read_only_roots(this).empty_enum_cache(),
            ),
            <Self as ReadOnlyRoots>::read_only_roots(this).undefined_value().base.base,
            number_of_descriptors,
            slack,
        );
        <Tagged<DescriptorArray> as Handle_2<T, DescriptorArray>>::handle(array, <Self as Isolate<T>>::isolate(this))
    }

    pub unsafe fn new_class_positions<T: Copy>(this: *mut Self, mut start: i32, mut end: i32) -> Handle<ClassPositions>
    where
        DirectHandle<ClassPositions>: IndirectHandle<T, ClassPositions>,
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        *const ClassPositions: DirectHandle_3<T, ClassPositions>,
    {
        <DirectHandle<ClassPositions> as IndirectHandle<T, ClassPositions>>::indirect_handle(
            Self::make_old::<i32, i32, ClassPositions, i32, T, (), ()>(this, &raw mut start, &raw mut end),
            <Self as Isolate<T>>::isolate(this),
        )
    }

    pub unsafe fn allocate_raw_one_byte_internalized_string<T: Copy>(
        this: *mut Self,
        length: i32,
        raw_hash_field: u32,
    ) -> Handle<SeqOneByteString>
    where
        Self: ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        Impl: CanAllocateInReadOnlySpace + AllocationTypeForInPlaceInternalizableString,
        Tagged<SeqOneByteString>: Handle_2<T, SeqOneByteString>,
    {
        let _cmp = cmp_ge_impl_u32_i32(String::MAX_LENGTH, length);
        rt::check!(_cmp, v8_fatal, c"String::kMaxLength >= length");
        // The canonical empty_string is the only zero-length string we allow.
        let map = <Tagged<Map>>::from_tagged_read_only(
            <Self as ReadOnlyRoots>::read_only_roots(this).internalized_one_byte_string_map(),
        );
        let size = SeqOneByteString::size_for(length);
        // TODO(jgruber): Can we promote these in ReadOnlyPromotion instead? There
        // must've been a reason we didn't do so initially, but it may no longer
        // apply.
        let can_alloc_in_ro_space =
            <Impl as CanAllocateInReadOnlySpace>::can_allocate_in_read_only_space(Self::impl_(this))
                && size <= MAX_REGULAR_HEAP_OBJECT_SIZE;
        let allocation = Self::refine_allocation_type_for_in_place_internalizable_string(
            this,
            if can_alloc_in_ro_space { AllocationType::ReadOnly } else { AllocationType::Old },
            map,
        );
        let result = <Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
            this,
            size,
            allocation,
            map,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let answer = cast::<TaggedHeapObject, Tagged<SeqOneByteString>, SeqOneByteString, HeapObject>(result);
        SeqOneByteString::clear_padding_destructively(answer.arrow(), length as u32);
        String::set_length(answer.arrow() as *mut String, length as u32);
        Name::set_raw_hash_field(answer.arrow() as *mut Name, raw_hash_field);
        <Tagged<SeqOneByteString> as Handle_2<T, SeqOneByteString>>::handle(answer, <Self as Isolate<T>>::isolate(this))
    }

    pub unsafe fn allocate_raw_two_byte_internalized_string<T: Copy>(
        this: *mut Self,
        length: i32,
        raw_hash_field: u32,
    ) -> Handle<SeqTwoByteString>
    where
        Self: ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        Impl: CanAllocateInReadOnlySpace + AllocationTypeForInPlaceInternalizableString,
        Tagged<SeqTwoByteString>: Handle_2<T, SeqTwoByteString>,
    {
        let _cmp = cmp_ge_impl_u32_i32(String::MAX_LENGTH, length);
        rt::check!(_cmp, v8_fatal, c"String::kMaxLength >= length");
        let map = <Tagged<Map>>::from_tagged_read_only(
            <Self as ReadOnlyRoots>::read_only_roots(this).internalized_two_byte_string_map(),
        );
        let size = SeqTwoByteString::size_for(length);
        // TODO(jgruber): Can we promote these in ReadOnlyPromotion instead? There
        // must've been a reason we didn't do so initially, but it may no longer
        // apply.
        let can_alloc_in_ro_space =
            <Impl as CanAllocateInReadOnlySpace>::can_allocate_in_read_only_space(Self::impl_(this))
                && size <= MAX_REGULAR_HEAP_OBJECT_SIZE;
        let answer = cast::<TaggedHeapObject, Tagged<SeqTwoByteString>, SeqTwoByteString, HeapObject>(
            <Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
                this,
                size,
                Self::refine_allocation_type_for_in_place_internalizable_string(
                    this,
                    if can_alloc_in_ro_space { AllocationType::ReadOnly } else { AllocationType::Old },
                    map,
                ),
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        SeqTwoByteString::clear_padding_destructively(answer.arrow(), length as u32);
        String::set_length(answer.arrow() as *mut String, length as u32);
        Name::set_raw_hash_field(answer.arrow() as *mut Name, raw_hash_field);
        <Tagged<SeqTwoByteString> as Handle_2<T, SeqTwoByteString>>::handle(answer, <Self as Isolate<T>>::isolate(this))
    }

    pub unsafe fn allocate_raw_fixed_array(this: *mut Self, length: u32, allocation: AllocationType) -> TaggedHeapObject
    where
        Self: AllocateRawArray,
    {
        if length > FixedArray::MAX_LENGTH {
            fatal_no_security_impact(c"Fatal JavaScript invalid size error %u".as_ptr(), rt::va!(length));
        }
        <Self as AllocateRawArray>::allocate_raw_array(
            this,
            <TaggedArrayBase<FixedArray, Object>>::size_for(length as i32),
            allocation,
            AllocationHint::new(),
            AllocationAlignment::TaggedAligned,
        )
    }

    pub unsafe fn allocate_raw_weak_array_list(
        this: *mut Self,
        capacity: u32,
        allocation: AllocationType,
    ) -> TaggedHeapObject
    where
        Self: AllocateRawArray,
    {
        if capacity > WeakArrayList::MAX_CAPACITY {
            fatal_no_security_impact(c"Fatal JavaScript invalid size error %d".as_ptr(), rt::va!(capacity));
        }
        <Self as AllocateRawArray>::allocate_raw_array(
            this,
            WeakArrayList::size_for_capacity(capacity),
            allocation,
            AllocationHint::new(),
            AllocationAlignment::TaggedAligned,
        )
    }

    pub unsafe fn new_with_immortal_map(
        this: *mut Self,
        map: Tagged<Map>,
        allocation: AllocationType,
    ) -> TaggedHeapObject
    where
        Self: AllocateRawWithImmortalMap,
    {
        <Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
            this,
            Map::instance_size(map.arrow()),
            allocation,
            map,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        )
    }

    pub unsafe fn allocate_with_witness(
        ret: *mut AllocationWitness,
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots,
    {
        *ret = AllocationWitness::new(
            Self::allocate_raw(this, size, allocation, alignment, hint),
            <Self as ReadOnlyRoots>::read_only_roots(this),
            allocation,
        );
    }

    pub unsafe fn allocate_raw(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject
    where
        Impl: AllocateRaw,
    {
        <Impl as AllocateRaw>::allocate_raw(Self::impl_(this), size, allocation, alignment, hint)
    }

    pub unsafe fn new_swiss_name_dictionary_with_capacity<T: Copy>(
        this: *mut Self,
        capacity: u32,
        allocation: AllocationType,
    ) -> Handle<SwissNameDictionary>
    where
        T: isolate::RootsTable,
        Self: Isolate<T> + NewByteArray + ReadOnlyRoots + AllocateRawWithImmortalMap,
        SwissNameDictionary: Initialize<T>,
        Tagged<SwissNameDictionary>: Handle_2<T, SwissNameDictionary>,
    {
        if capacity > SwissNameDictionary::max_capacity() {
            fatal_no_security_impact(c"Fatal JavaScript invalid size error %u".as_ptr(), rt::va!(capacity));
        }
        if capacity == 0 {
            return Self::empty_swiss_property_dictionary::<T>(this);
        }
        let meta_table_length = SwissNameDictionary::meta_table_size_for(capacity);
        let meta_table = DirectHandle::<ByteArray>::from_handle(<Self as NewByteArray>::new_byte_array(
            Self::impl_(this) as *mut Self,
            meta_table_length,
            allocation,
            AllocationAlignment::TaggedAligned,
        ));
        let map = <Tagged<Map>>::from_tagged_read_only(
            <Self as ReadOnlyRoots>::read_only_roots(this).swiss_name_dictionary_map(),
        );
        let size = SwissNameDictionary::size_for(capacity) as i32;
        let table = cast::<TaggedHeapObject, Tagged<SwissNameDictionary>, SwissNameDictionary, HeapObject>(
            <Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
                this,
                size,
                allocation,
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        <SwissNameDictionary as Initialize<T>>::initialize(
            table.arrow(),
            <Self as Isolate<T>>::isolate(this),
            meta_table.deref(),
            capacity,
        );
        <Tagged<SwissNameDictionary> as Handle_2<T, SwissNameDictionary>>::handle(
            table,
            <Self as Isolate<T>>::isolate(this),
        )
    }

    pub unsafe fn new_swiss_name_dictionary<T: Copy>(
        this: *mut Self,
        at_least_space_for: u32,
        allocation: AllocationType,
    ) -> Handle<SwissNameDictionary>
    where
        T: isolate::RootsTable,
        Self: Isolate<T> + NewByteArray + ReadOnlyRoots + AllocateRawWithImmortalMap,
        SwissNameDictionary: Initialize<T>,
        Tagged<SwissNameDictionary>: Handle_2<T, SwissNameDictionary>,
    {
        Self::new_swiss_name_dictionary_with_capacity::<T>(
            this,
            SwissNameDictionary::capacity_for(at_least_space_for),
            allocation,
        )
    }

    pub unsafe fn new_function_template_rare_data<T: Copy>(this: *mut Self) -> DirectHandle<FunctionTemplateRareData>
    where
        Impl: AllocateRaw,
        Self: ReadOnlyRoots + Isolate<T>,
        *const FunctionTemplateRareData: DirectHandle_3<T, FunctionTemplateRareData>,
    {
        Self::make::<FunctionTemplateRareData, T, { AllocationType::Old as u8 }>(this)
    }

    pub unsafe fn get_in_place_internalized_string_map<T: Copy>(
        this: *mut Self,
        from_string_map: Tagged<Map>,
    ) -> MaybeDirectHandle<Map>
    where
        T: isolate::RootsTable,
        Self: Isolate<T>,
    {
        let instance_type = Map::instance_type(from_string_map.arrow());
        let mut map = MaybeDirectHandle::<Map>::new();
        match instance_type {
            instance_types::SEQ_TWO_BYTE_STRING_TYPE | instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE => {
                map = MaybeDirectHandle::<Map>::from_handle::<Map>(Self::internalized_two_byte_string_map::<T>(this));
            }
            instance_types::SEQ_ONE_BYTE_STRING_TYPE | instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE => {
                map = MaybeDirectHandle::<Map>::from_handle::<Map>(Self::internalized_one_byte_string_map::<T>(this));
            }
            instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE | instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE => {
                map = MaybeDirectHandle::<Map>::from_handle::<Map>(
                    Self::external_internalized_two_byte_string_map::<T>(this),
                );
            }
            instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE | instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE => {
                map = MaybeDirectHandle::<Map>::from_handle::<Map>(
                    Self::external_internalized_one_byte_string_map::<T>(this),
                );
            }
            _ => {}
        }
        map
    }

    pub unsafe fn refine_allocation_type_for_in_place_internalizable_string(
        this: *mut Self,
        mut allocation: AllocationType,
        string_map: Tagged<Map>,
    ) -> AllocationType
    where
        Impl: AllocationTypeForInPlaceInternalizableString,
    {
        if FlagValues::SINGLE_GENERATION.to_bool() && matches!(allocation, AllocationType::Young) {
            allocation = AllocationType::Old;
        }
        if !matches!(allocation, AllocationType::Old) {
            return allocation;
        }
        <Impl as AllocationTypeForInPlaceInternalizableString>::allocation_type_for_in_place_internalizable_string(
            Self::impl_(this),
        )
    }
}

/// Must be large enough to fit any double, int, or size_t.
pub const NUMBER_TO_STRING_BUFFER_SIZE: i32 = 32;

pub trait Isolate<T>: Sized {
    unsafe fn isolate(this: *mut Self) -> *mut T;
}

impl Isolate<isolate::Isolate> for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn isolate(this: *mut Self) -> *mut isolate::Isolate { FactoryBase::<Factory>::isolate(this) }
}

impl Isolate<LocalIsolate> for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn isolate(this: *mut Self) -> *mut LocalIsolate { FactoryBase::<LocalFactory>::isolate(this) }
}

pub trait ReadOnlyRoots: Sized {
    unsafe fn read_only_roots(this: *mut Self) -> roots::ReadOnlyRoots;
}

impl ReadOnlyRoots for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn read_only_roots(this: *mut Self) -> roots::ReadOnlyRoots { FactoryBase::<Factory>::read_only_roots(this) }
}

impl ReadOnlyRoots for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn read_only_roots(this: *mut Self) -> roots::ReadOnlyRoots {
        FactoryBase::<LocalFactory>::read_only_roots(this)
    }
}

pub trait EmptyFixedArray: Sized {
    unsafe fn empty_fixed_array(this: *mut Self) -> Handle<FixedArray>;
}

pub trait EmptyString: Sized {
    unsafe fn empty_string(this: *mut Self) -> Handle<InternalizedString>;
}

pub trait FixedArrayMap: Sized {
    unsafe fn fixed_array_map(this: *mut Self) -> Handle<Map>;
}

pub trait IteratorSymbol: Sized {
    unsafe fn iterator_symbol(this: *mut Self) -> Handle<Symbol>;
}

pub trait NanValue: Sized {
    unsafe fn nan_value(this: *mut Self) -> Handle<HeapNumber>;
}

pub trait NullValue: Sized {
    unsafe fn null_value(this: *mut Self) -> Handle<Null>;
}

pub trait TheHoleValue: Sized {
    unsafe fn the_hole_value(this: *mut Self) -> Handle<TheHole>;
}

pub trait UndefinedValue: Sized {
    unsafe fn undefined_value(this: *mut Self) -> Handle<Undefined>;
}

pub trait UninitializedValue: Sized {
    unsafe fn uninitialized_value(this: *mut Self) -> Handle<UninitializedHole>;
}

impl EmptyFixedArray for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn empty_fixed_array(this: *mut Self) -> Handle<FixedArray> {
        FactoryBase::<Factory>::empty_fixed_array(this)
    }
}

impl EmptyString for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn empty_string(this: *mut Self) -> Handle<InternalizedString> { FactoryBase::<Factory>::empty_string(this) }
}

impl FixedArrayMap for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn fixed_array_map(this: *mut Self) -> Handle<Map> { FactoryBase::<Factory>::fixed_array_map(this) }
}

impl IteratorSymbol for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn iterator_symbol(this: *mut Self) -> Handle<Symbol> { FactoryBase::<Factory>::iterator_symbol(this) }
}

impl NanValue for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn nan_value(this: *mut Self) -> Handle<HeapNumber> { FactoryBase::<Factory>::nan_value(this) }
}

impl NullValue for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn null_value(this: *mut Self) -> Handle<Null> { FactoryBase::<Factory>::null_value(this) }
}

impl TheHoleValue for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn the_hole_value(this: *mut Self) -> Handle<TheHole> { FactoryBase::<Factory>::the_hole_value(this) }
}

impl UndefinedValue for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn undefined_value(this: *mut Self) -> Handle<Undefined> { FactoryBase::<Factory>::undefined_value(this) }
}

impl UninitializedValue for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn uninitialized_value(this: *mut Self) -> Handle<UninitializedHole> {
        FactoryBase::<Factory>::uninitialized_value(this)
    }
}

impl EmptyFixedArray for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn empty_fixed_array(this: *mut Self) -> Handle<FixedArray> {
        FactoryBase::<LocalFactory>::empty_fixed_array(this)
    }
}

impl EmptyString for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn empty_string(this: *mut Self) -> Handle<InternalizedString> {
        FactoryBase::<LocalFactory>::empty_string(this)
    }
}

impl FixedArrayMap for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn fixed_array_map(this: *mut Self) -> Handle<Map> { FactoryBase::<LocalFactory>::fixed_array_map(this) }
}

impl IteratorSymbol for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn iterator_symbol(this: *mut Self) -> Handle<Symbol> { FactoryBase::<LocalFactory>::iterator_symbol(this) }
}

impl NanValue for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn nan_value(this: *mut Self) -> Handle<HeapNumber> { FactoryBase::<LocalFactory>::nan_value(this) }
}

impl NullValue for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn null_value(this: *mut Self) -> Handle<Null> { FactoryBase::<LocalFactory>::null_value(this) }
}

impl TheHoleValue for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn the_hole_value(this: *mut Self) -> Handle<TheHole> { FactoryBase::<LocalFactory>::the_hole_value(this) }
}

impl UndefinedValue for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn undefined_value(this: *mut Self) -> Handle<Undefined> {
        FactoryBase::<LocalFactory>::undefined_value(this)
    }
}

impl UninitializedValue for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn uninitialized_value(this: *mut Self) -> Handle<UninitializedHole> {
        FactoryBase::<LocalFactory>::uninitialized_value(this)
    }
}

pub trait ToBoolean: Sized {
    unsafe fn to_boolean(this: *mut Self, value: bool) -> Handle<Boolean>;
}

impl ToBoolean for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn to_boolean(this: *mut Self, value: bool) -> Handle<Boolean> {
        FactoryBase::<Factory>::to_boolean(this, value)
    }
}

impl ToBoolean for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn to_boolean(this: *mut Self, value: bool) -> Handle<Boolean> {
        FactoryBase::<LocalFactory>::to_boolean(this, value)
    }
}

pub unsafe fn unwrap_allocation_arg<T: Copy>(arg: *mut T) -> *mut T { arg }

pub unsafe fn unwrap_allocation_arg_direct_handle_ref<T: Copy>(arg: DirectHandle<T>) -> Tagged<T> { arg.deref() }

pub trait UnwrapAllocationArg<T, Arg>: Sized {
    unsafe fn unwrap_allocation_arg(arg: Self) -> T;
}

pub unsafe fn unwrap_allocation_arg_object_direct_handle_ref(arg: DirectHandle<Object>) -> TaggedObject {
    arg.deref_object()
}

pub unsafe fn unwrap_allocation_arg_2<T: Copy>(arg: DirectHandle<T>) -> TaggedUnion<T> { arg.deref_2() }

pub unsafe fn unwrap_allocation_arg_direct_handle_ref_2<T: Copy>(arg: DirectHandle<T>) -> TaggedUnion<T, TaggedObject> {
    arg.deref_3()
}

pub unsafe fn unwrap_allocation_arg_handle<T: Copy>(arg: Handle<T>) -> Tagged<T> { arg.deref() }

pub unsafe fn unwrap_allocation_arg_object_handle(arg: Handle<Object>) -> TaggedObject { arg.deref_object() }

impl<T: Copy> UnwrapAllocationArg<Tagged<T>, *mut DirectHandle<T>> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn unwrap_allocation_arg(arg: Self) -> Tagged<T> { unwrap_allocation_arg_direct_handle_ref::<T>(arg) }
}

impl UnwrapAllocationArg<TaggedObject, *mut DirectHandle<Object>> for DirectHandle<Object> {
    #[inline(always)]
    unsafe fn unwrap_allocation_arg(arg: Self) -> TaggedObject { unwrap_allocation_arg_object_direct_handle_ref(arg) }
}

impl<T: Copy, U: Copy> UnwrapAllocationArg<TaggedUnion<T>, U> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn unwrap_allocation_arg(arg: Self) -> TaggedUnion<T> { unwrap_allocation_arg_2::<T>(arg) }
}

impl UnwrapAllocationArg<TaggedObject, Handle<Object>> for Handle<Object> {
    #[inline(always)]
    unsafe fn unwrap_allocation_arg(arg: Self) -> TaggedObject { unwrap_allocation_arg_object_handle(arg) }
}

impl FactoryBase<Factory> {
    #[inline]
    pub unsafe fn make_with_allocation_3<T: Copy, T_2: Copy>(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut T,
    ) -> DirectHandle<T_2>
    where
        T_2: arguments::Construct<T>,
    {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<T_2>() as i32,
            allocation,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result = HeapObject::operator_new(size_of::<T_2>(), &raw const witness) as *mut T_2;
        <T_2 as arguments::Construct<T>>::construct(result, &raw const witness, *unwrap_allocation_arg::<T>(args));
        direct_handle_ptr::<T_2>(result, FactoryBase::<Factory>::isolate(this))
    }

    #[inline]
    pub unsafe fn make_with_allocation_2<T: Copy, U: Copy, V: Copy, T_2: Copy, W: Copy, X: Copy, Args2: Copy>(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle<T>,
        args_3: *mut DirectHandle<U>,
        args_4: *mut V,
    ) -> DirectHandle<T_2>
    where
        T_2: literal_objects::Construct<T, W, X>,
        DirectHandle<U>: UnwrapAllocationArg<W, *mut DirectHandle<U>>,
        V: UnwrapAllocationArg<X, Args2>,
    {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<T_2>() as i32,
            allocation,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result = HeapObject::operator_new(size_of::<T_2>(), &raw const witness) as *mut T_2;
        <T_2 as literal_objects::Construct<T, W, X>>::construct(
            result,
            &raw const witness,
            unwrap_allocation_arg_direct_handle_ref::<T>(*args),
            <DirectHandle<U> as UnwrapAllocationArg<W, *mut DirectHandle<U>>>::unwrap_allocation_arg(*args_3),
            <V as UnwrapAllocationArg<X, Args2>>::unwrap_allocation_arg(*args_4),
        );
        direct_handle_ptr::<T_2>(result, FactoryBase::<Factory>::isolate(this))
    }

    #[inline]
    pub unsafe fn make_with_allocation_ref<T: Copy, U: Copy, V: Copy, T_2: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle<T>,
        args_3: *mut DirectHandle<U>,
        args_4: *mut V,
    ) -> DirectHandle<T_2>
    where
        T_2: script::Construct<W, X, V>,
        DirectHandle<T>: UnwrapAllocationArg<W, *mut DirectHandle<T>>,
        DirectHandle<U>: UnwrapAllocationArg<X, *mut DirectHandle<U>>,
    {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<T_2>() as i32,
            allocation,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let result = HeapObject::operator_new(size_of::<T_2>(), &raw const witness) as *mut T_2;
        <T_2 as script::Construct<W, X, V>>::construct(
            result,
            &raw const witness,
            <DirectHandle<T> as UnwrapAllocationArg<W, *mut DirectHandle<T>>>::unwrap_allocation_arg(*args),
            <DirectHandle<U> as UnwrapAllocationArg<X, *mut DirectHandle<U>>>::unwrap_allocation_arg(*args_3),
            *unwrap_allocation_arg::<V>(args_4),
        );
        direct_handle_ptr::<T_2>(result, FactoryBase::<Factory>::isolate(this))
    }

    #[inline]
    pub unsafe fn make_3<T: Copy, T_2: Copy, const ALLOCATION: u8>(this: *mut Self, args: *mut T) -> DirectHandle<T_2>
    where
        T_2: arguments::Construct<T>,
    {
        Self::make_with_allocation_3::<T, T_2>(this, AllocationType::allocation_type(ALLOCATION), args)
    }

    #[inline]
    pub unsafe fn make_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        T_2: Copy,
        Y: Copy,
        Args1: Copy,
        Args4: Copy,
        const ALLOCATION: u8,
    >(
        this: *mut Self,
        args: *mut T,
        args_2: *mut DirectHandle<U>,
        args_3: *mut V,
        args_4: *mut W,
        args_5: *mut X,
    ) -> DirectHandle<T_2>
    where
        Self: Make<T, U, V, W, X, T_2, *mut Y, Args1, *mut V, *mut W, Args4>,
    {
        <Self as Make<T, U, V, W, X, T_2, *mut Y, Args1, *mut V, *mut W, Args4>>::make(
            this,
            AllocationType::allocation_type(ALLOCATION),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn make_direct_handle_ref_direct_handle_ref<
        T: Copy,
        U: Copy,
        V: Copy,
        T_2: Copy,
        W: Copy,
        X: Copy,
        Args2: Copy,
        const ALLOCATION: u8,
    >(
        this: *mut Self,
        args: *mut DirectHandle<T>,
        args_2: *mut DirectHandle<U>,
        args_3: *mut V,
    ) -> DirectHandle<T_2>
    where
        T_2: literal_objects::Construct<T, W, X>,
        DirectHandle<U>: UnwrapAllocationArg<W, *mut DirectHandle<U>>,
        V: UnwrapAllocationArg<X, Args2>,
    {
        Self::make_with_allocation_2::<T, U, V, T_2, W, X, Args2>(
            this,
            AllocationType::allocation_type(ALLOCATION),
            args,
            args_2,
            args_3,
        )
    }

    pub unsafe fn new_raw_string_with_map<SeqStringT: Copy>(
        this: *mut Self,
        length: u32,
        map: Tagged<Map>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle<SeqStringT>
    where
        SeqStringT: SizeFor + ClearPaddingDestructively,
    {
        if length > String::MAX_LENGTH {
            let isolate = FactoryBase::<Factory>::isolate(this);
            isolate::Isolate::throw(
                isolate,
                Factory::new_invalid_string_length_error(isolate::Isolate::factory(isolate)).deref_object(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let size = <SeqStringT as SizeFor>::size_for(length as i32);
        let string = cast::<TaggedHeapObject, Tagged<SeqStringT>, SeqStringT, HeapObject>(
            FactoryBase::<Factory>::allocate_raw_with_immortal_map(
                this,
                size,
                allocation,
                map,
                AllocationAlignment::TaggedAligned,
                hint,
            ),
        );
        <SeqStringT as ClearPaddingDestructively>::clear_padding_destructively(string.arrow(), length);
        String::set_length(string.arrow() as *mut String, length);
        Name::set_raw_hash_field(string.arrow() as *mut Name, Name::EMPTY_HASH_FIELD as u32);
        MaybeHandle::from_handle::<SeqStringT>(handle::<Tagged<SeqStringT>, SeqStringT>(
            string,
            FactoryBase::<Factory>::isolate(this),
        ))
    }
}

pub trait Make<T, U, V, W, X, T_2, Args0, Args1, Args2, Args3, Args4>: Sized {
    unsafe fn make(
        this: *mut FactoryBase<Factory>,
        allocation: AllocationType,
        args: *mut T,
        args_3: *mut DirectHandle<U>,
        args_4: Args2,
        args_5: Args3,
        args_6: *mut X,
    ) -> DirectHandle<T_2>;
}

pub trait Make_2<T, U, T_2, Args0, Args1, V, W, X>: Sized {
    unsafe fn make(this: *mut Self, allocation: AllocationType, args: Args0, args_3: *mut U) -> DirectHandle<T_2>;
}

impl
    Make<
        DirectHandle<UnionHeapNumberBigInt>,
        Union<Smi, JSFunction>,
        DirectHandle<UnionBytecodeArray>,
        i32,
        i32,
        CallSiteInfo,
        *mut DirectHandle<UnionHeapNumberBigInt>,
        *mut DirectHandleJSFunction,
        *mut DirectHandle<UnionBytecodeArray>,
        *mut i32,
        *mut i32,
    > for FactoryBase<Factory>
{
    #[inline(always)]
    unsafe fn make(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle<UnionHeapNumberBigInt>,
        args_3: *mut DirectHandleJSFunction,
        args_4: *mut DirectHandle<UnionBytecodeArray>,
        args_5: *mut i32,
        args_6: *mut i32,
    ) -> DirectHandle<CallSiteInfo> {
        FactoryBase::<Factory>::make_with_allocation_code(this, allocation, args, args_3, args_4, args_5, args_6)
    }
}

impl<Impl: Copy, T: Copy> Make_2<i32, i32, ClassPositions, *mut i32, *mut i32, T, (), ()> for FactoryBase<Impl>
where
    Impl: AllocateRaw,
    Self: ReadOnlyRoots + Isolate<T>,
    *const ClassPositions: DirectHandle_3<T, ClassPositions>,
{
    #[inline(always)]
    unsafe fn make(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut i32,
        args_3: *mut i32,
    ) -> DirectHandle<ClassPositions> {
        FactoryBase::<Impl>::make_with_allocation_allocation_type_i32::<T>(this, allocation, args, args_3)
    }
}

impl<T: Copy, U: Copy, T_2: Copy, Impl: Copy, V: Copy, W: Copy, X: Copy>
    Make_2<DirectHandle<T>, DirectHandle<U>, T_2, *mut DirectHandle<T>, *mut DirectHandle<U>, V, W, X>
    for FactoryBase<Impl>
where
    Impl: AllocateRaw,
    Self: ReadOnlyRoots + Isolate<X>,
    T_2: debug_objects::Construct<V, W>,
    DirectHandle<T>: UnwrapAllocationArg<V, *mut DirectHandle<T>>,
    DirectHandle<U>: UnwrapAllocationArg<W, *mut DirectHandle<U>>,
    *const T_2: DirectHandle_3<X, T_2>,
{
    #[inline(always)]
    unsafe fn make(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle<T>,
        args_3: *mut DirectHandle<U>,
    ) -> DirectHandle<T_2> {
        FactoryBase::<Impl>::make_with_allocation_allocation_type_direct_handle_ref_direct_handle_ref::<
            T,
            U,
            T_2,
            V,
            W,
            X,
        >(this, allocation, args, args_3)
    }
}

impl
    Make<
        DirectHandle<JSPromise>,
        JSReceiver,
        DirectHandle<JSReceiver>,
        DirectHandle<Context>,
        Handle<Object>,
        PromiseResolveThenableJobTask,
        *mut DirectHandle<JSPromise>,
        *mut DirectHandle<JSReceiver>,
        *mut DirectHandle<JSReceiver>,
        *mut DirectHandle<Context>,
        Handle<Object>,
    > for FactoryBase<Factory>
{
    #[inline(always)]
    unsafe fn make(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle<JSPromise>,
        args_3: *mut DirectHandle<JSReceiver>,
        args_4: *mut DirectHandle<JSReceiver>,
        args_5: *mut DirectHandle<Context>,
        args_6: *mut Handle<Object>,
    ) -> DirectHandle<PromiseResolveThenableJobTask> {
        FactoryBase::<Factory>::make_with_allocation_js_receiver(this, allocation, args, args_3, args_4, args_5, args_6)
    }
}

impl<T: Copy, Impl: Copy>
    Make_2<
        DirectHandle<SharedFunctionInfo>,
        *mut T,
        SharedFunctionInfo,
        *mut DirectHandle<SharedFunctionInfo>,
        *mut T,
        (),
        (),
        (),
    > for FactoryBase<Impl>
where
    Impl: AllocateRaw,
    Self: ReadOnlyRoots + Isolate<T>,
    T: ForSandbox,
    *const SharedFunctionInfo: DirectHandle_3<T, SharedFunctionInfo>,
{
    #[inline(always)]
    unsafe fn make(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle<SharedFunctionInfo>,
        args_3: *mut *mut T,
    ) -> DirectHandle<SharedFunctionInfo> {
        FactoryBase::<Impl>::make_with_allocation_allocation_type_shared_function_info::<T>(
            this, allocation, args, args_3,
        )
    }
}

impl
    Make<
        *mut isolate::Isolate,
        Union<WasmTrustedInstanceData, WasmImportData>,
        i32,
        WasmCodePointer,
        *const CanonicalSig,
        WasmInternalFunction,
        *mut isolate::Isolate,
        DirectHandleWasmImportData,
        *mut i32,
        *mut WasmCodePointer,
        *mut *const CanonicalSig,
    > for FactoryBase<Factory>
{
    #[inline(always)]
    unsafe fn make(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut *mut isolate::Isolate,
        args_3: *mut DirectHandleWasmImportData,
        args_4: *mut i32,
        args_5: *mut WasmCodePointer,
        args_6: *mut *const CanonicalSig,
    ) -> DirectHandle<WasmInternalFunction> {
        FactoryBase::<Factory>::make_with_allocation_i32(this, allocation, args, args_3, args_4, args_5, args_6)
    }
}

pub trait NewNumber: Sized {
    unsafe fn new_number(this: *mut Self, value: f64) -> HandleHeapNumber;
}

impl NewNumber for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn new_number(this: *mut Self, value: f64) -> HandleHeapNumber {
        FactoryBase::<Factory>::new_number_old(this, value)
    }
}

impl NewNumber for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn new_number(this: *mut Self, value: f64) -> HandleHeapNumber {
        FactoryBase::<LocalFactory>::new_number_old(this, value)
    }
}

pub trait NewHeapNumber<const ALLOCATION: u8>: Sized {
    unsafe fn new_heap_number(this: *mut Self, value: f64) -> Handle<HeapNumber>;
}

impl NewHeapNumber<{ AllocationType::Old as u8 }> for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn new_heap_number(this: *mut Self, value: f64) -> Handle<HeapNumber> {
        FactoryBase::<Factory>::new_heap_number_old(this, value)
    }
}

impl NewHeapNumber<{ AllocationType::Young as u8 }> for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn new_heap_number(this: *mut Self, value: f64) -> Handle<HeapNumber> {
        FactoryBase::<Factory>::new_heap_number_young(this, value)
    }
}

impl NewHeapNumber<{ AllocationType::Old as u8 }> for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn new_heap_number(this: *mut Self, value: f64) -> Handle<HeapNumber> {
        FactoryBase::<LocalFactory>::new_heap_number_old(this, value)
    }
}

pub trait NewAccessorPair: Sized {
    unsafe fn new_accessor_pair(this: *mut Self) -> Handle<AccessorPair>;
}

impl NewAccessorPair for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn new_accessor_pair(this: *mut Self) -> Handle<AccessorPair> {
        FactoryBase::<Factory>::new_accessor_pair(this)
    }
}

impl NewAccessorPair for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn new_accessor_pair(this: *mut Self) -> Handle<AccessorPair> {
        FactoryBase::<LocalFactory>::new_accessor_pair(this)
    }
}

pub trait NewFixedArray: Sized {
    unsafe fn new_fixed_array(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<FixedArray>;
}

impl NewFixedArray for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn new_fixed_array(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<FixedArray> {
        FactoryBase::<Factory>::new_fixed_array(this, length, allocation, hint)
    }
}

impl NewFixedArray for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn new_fixed_array(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle<FixedArray> {
        FactoryBase::<LocalFactory>::new_fixed_array(this, length, allocation, hint)
    }
}

pub trait NewTrustedFixedArray: Sized {
    unsafe fn new_trusted_fixed_array(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<TrustedFixedArray>;
}

impl NewTrustedFixedArray for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn new_trusted_fixed_array(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<TrustedFixedArray> {
        FactoryBase::<Factory>::new_trusted_fixed_array(this, length, allocation)
    }
}

impl NewTrustedFixedArray for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn new_trusted_fixed_array(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<TrustedFixedArray> {
        FactoryBase::<LocalFactory>::new_trusted_fixed_array(this, length, allocation)
    }
}

pub trait NewWeakFixedArray: Sized {
    unsafe fn new_weak_fixed_array(this: *mut Self, length: u32, allocation: AllocationType) -> Handle<WeakFixedArray>;
}

impl NewWeakFixedArray for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn new_weak_fixed_array(this: *mut Self, length: u32, allocation: AllocationType) -> Handle<WeakFixedArray> {
        FactoryBase::<Factory>::new_weak_fixed_array(this, length, allocation)
    }
}

impl NewWeakFixedArray for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn new_weak_fixed_array(this: *mut Self, length: u32, allocation: AllocationType) -> Handle<WeakFixedArray> {
        FactoryBase::<LocalFactory>::new_weak_fixed_array(this, length, allocation)
    }
}

pub trait NewByteArray: Sized {
    unsafe fn new_byte_array(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle<ByteArray>;
}

impl NewByteArray for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn new_byte_array(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle<ByteArray> {
        FactoryBase::<Factory>::new_byte_array(this, length, allocation, alignment)
    }
}

impl NewByteArray for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn new_byte_array(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle<ByteArray> {
        FactoryBase::<LocalFactory>::new_byte_array(this, length, allocation, alignment)
    }
}

pub trait NewTrustedByteArray: Sized {
    unsafe fn new_trusted_byte_array(
        this: *mut Self,
        length: u32,
        allocation_type: AllocationType,
    ) -> Handle<TrustedByteArray>;
}

impl NewTrustedByteArray for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn new_trusted_byte_array(
        this: *mut Self,
        length: u32,
        allocation_type: AllocationType,
    ) -> Handle<TrustedByteArray> {
        FactoryBase::<Factory>::new_trusted_byte_array(this, length, allocation_type)
    }
}

impl NewTrustedByteArray for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn new_trusted_byte_array(
        this: *mut Self,
        length: u32,
        allocation_type: AllocationType,
    ) -> Handle<TrustedByteArray> {
        FactoryBase::<LocalFactory>::new_trusted_byte_array(this, length, allocation_type)
    }
}

pub trait NewRawStringWithMap<SeqStringT>: Sized {
    unsafe fn new_raw_string_with_map(
        this: *mut Self,
        length: u32,
        map: Tagged<Map>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle<SeqStringT>;
}

impl FactoryBase<LocalFactory> {
    pub unsafe fn new_raw_string_with_map<SeqStringT: Copy>(
        this: *mut Self,
        length: u32,
        map: Tagged<Map>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle<SeqStringT>
    where
        SeqStringT: SizeFor + ClearPaddingDestructively,
    {
        if length > String::MAX_LENGTH {
            let isolate = FactoryBase::<LocalFactory>::isolate(this);
            LocalIsolate::throw(
                isolate,
                LocalFactory::new_invalid_string_length_error(LocalIsolate::factory(isolate)).deref_object(),
            );
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let size = <SeqStringT as SizeFor>::size_for(length as i32);
        let string = cast::<TaggedHeapObject, Tagged<SeqStringT>, SeqStringT, HeapObject>(
            FactoryBase::<LocalFactory>::allocate_raw_with_immortal_map(
                this,
                size,
                allocation,
                map,
                AllocationAlignment::TaggedAligned,
                hint,
            ),
        );
        <SeqStringT as ClearPaddingDestructively>::clear_padding_destructively(string.arrow(), length);
        String::set_length(string.arrow() as *mut String, length);
        Name::set_raw_hash_field(string.arrow() as *mut Name, Name::EMPTY_HASH_FIELD as u32);
        MaybeHandle::from_handle::<SeqStringT>(handle_local_isolate::<Tagged<SeqStringT>, SeqStringT>(
            string,
            FactoryBase::<LocalFactory>::isolate(this),
        ))
    }
}

impl<SeqStringT: Copy> NewRawStringWithMap<SeqStringT> for FactoryBase<Factory>
where
    SeqStringT: SizeFor + ClearPaddingDestructively,
{
    #[inline(always)]
    unsafe fn new_raw_string_with_map(
        this: *mut Self,
        length: u32,
        map: Tagged<Map>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle<SeqStringT> {
        FactoryBase::<Factory>::new_raw_string_with_map::<SeqStringT>(this, length, map, allocation, hint)
    }
}

impl<SeqStringT: Copy> NewRawStringWithMap<SeqStringT> for FactoryBase<LocalFactory>
where
    SeqStringT: SizeFor + ClearPaddingDestructively,
{
    #[inline(always)]
    unsafe fn new_raw_string_with_map(
        this: *mut Self,
        length: u32,
        map: Tagged<Map>,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle<SeqStringT> {
        FactoryBase::<LocalFactory>::new_raw_string_with_map::<SeqStringT>(this, length, map, allocation, hint)
    }
}

pub trait NewConsString: Sized {
    unsafe fn new_cons_string(
        this: *mut Self,
        left: Handle<String>,
        right: Handle<String>,
        allocation: AllocationType,
    ) -> MaybeHandle<String>;
}

impl NewConsString for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn new_cons_string(
        this: *mut Self,
        left: Handle<String>,
        right: Handle<String>,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        FactoryBase::<Factory>::new_cons_string_left_handle(this, left, right, allocation)
    }
}

impl NewConsString for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn new_cons_string(
        this: *mut Self,
        left: Handle<String>,
        right: Handle<String>,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        FactoryBase::<LocalFactory>::new_cons_string_left_handle(this, left, right, allocation)
    }
}

pub trait NewStringFromOneByte: Sized {
    unsafe fn new_string_from_one_byte(
        this: *mut Self,
        string: ConstVector<u8>,
        allocation: AllocationType,
    ) -> MaybeHandle<String>;
}

impl NewStringFromOneByte for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn new_string_from_one_byte(
        this: *mut Self,
        string: ConstVector<u8>,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        FactoryBase::<Factory>::new_string_from_one_byte(this, string, allocation)
    }
}

impl NewStringFromOneByte for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn new_string_from_one_byte(
        this: *mut Self,
        string: ConstVector<u8>,
        allocation: AllocationType,
    ) -> MaybeHandle<String> {
        FactoryBase::<LocalFactory>::new_string_from_one_byte(this, string, allocation)
    }
}

#[inline(always)]
pub unsafe fn string_view_to_string<Impl: Copy>(
    factory: *mut FactoryBase<Impl>,
    string: basic_string_view<i8, CharTraitsI8>,
    mode: NumberCacheMode,
) -> Handle<String>
where
    FactoryBase<Impl>: NewStringFromOneByte,
{
    // We tenure the allocated string since it is referenced from the
    // number-string cache which lives in the old space.
    let type_: AllocationType =
        if matches!(mode, NumberCacheMode::Ignore) { AllocationType::Young } else { AllocationType::Old };
    FactoryBase::<Impl>::new_string_from_ascii_checked_string_view(factory, string, type_)
}

pub trait DoubleToString: Sized {
    unsafe fn double_to_string(
        this: *mut Self,
        value: f64,
        canonicalize: bool,
        mode: NumberCacheMode,
    ) -> Handle<String>;
}

impl DoubleToString for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn double_to_string(
        this: *mut Self,
        value: f64,
        canonicalize: bool,
        mode: NumberCacheMode,
    ) -> Handle<String> {
        FactoryBase::<Factory>::double_to_string(this, value, canonicalize, mode)
    }
}

impl DoubleToString for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn double_to_string(
        this: *mut Self,
        value: f64,
        canonicalize: bool,
        mode: NumberCacheMode,
    ) -> Handle<String> {
        FactoryBase::<LocalFactory>::double_to_string(this, value, canonicalize, mode)
    }
}

pub trait SmiToString: Sized {
    unsafe fn smi_to_string(this: *mut Self, number: TaggedSmi, mode: NumberCacheMode) -> Handle<String>;
}

impl SmiToString for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn smi_to_string(this: *mut Self, number: TaggedSmi, mode: NumberCacheMode) -> Handle<String> {
        FactoryBase::<Factory>::smi_to_string(this, number, mode)
    }
}

impl SmiToString for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn smi_to_string(this: *mut Self, number: TaggedSmi, mode: NumberCacheMode) -> Handle<String> {
        FactoryBase::<LocalFactory>::smi_to_string(this, number, mode)
    }
}

pub trait AllocateRawArray: Sized {
    unsafe fn allocate_raw_array(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        hint: AllocationHint,
        alignment: AllocationAlignment,
    ) -> TaggedHeapObject;
}

impl AllocateRawArray for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn allocate_raw_array(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        hint: AllocationHint,
        alignment: AllocationAlignment,
    ) -> TaggedHeapObject {
        FactoryBase::<Factory>::allocate_raw_array(this, size, allocation, hint, alignment)
    }
}

impl AllocateRawArray for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn allocate_raw_array(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        hint: AllocationHint,
        alignment: AllocationAlignment,
    ) -> TaggedHeapObject {
        FactoryBase::<LocalFactory>::allocate_raw_array(this, size, allocation, hint, alignment)
    }
}

pub trait AllocateRawWithImmortalMap: Sized {
    unsafe fn allocate_raw_with_immortal_map(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        map: Tagged<Map>,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject;
}

impl AllocateRawWithImmortalMap for FactoryBase<Factory> {
    #[inline(always)]
    unsafe fn allocate_raw_with_immortal_map(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        map: Tagged<Map>,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        FactoryBase::<Factory>::allocate_raw_with_immortal_map(this, size, allocation, map, alignment, hint)
    }
}

impl AllocateRawWithImmortalMap for FactoryBase<LocalFactory> {
    #[inline(always)]
    unsafe fn allocate_raw_with_immortal_map(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        map: Tagged<Map>,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        FactoryBase::<LocalFactory>::allocate_raw_with_immortal_map(this, size, allocation, map, alignment, hint)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewJSDispatchHandleClosure<Impl> {
    pub result: *mut OptionalJSDispatchHandle,
    pub jdt: *mut JSDispatchTable,
    pub space: *mut *mut ExternalEntityTableSpace<JSDispatchEntry, 536870912>,
    pub parameter_count: *mut u16,
    pub code: *mut DirectHandle<Code>,
    pub _of: std::marker::PhantomData<Impl>,
}

impl<Impl: Copy> NewJSDispatchHandleClosure<Impl> {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        *(*this).result = JSDispatchTable::try_allocate_and_initialize_entry(
            (*this).jdt,
            *(*this).space,
            *(*this).parameter_count,
            (*(*this).code).deref(),
        );
        (*(*this).result).base.base.base.base.base.has_value()
    }
}

impl<Impl: Copy> Call<*const NewJSDispatchHandleClosure<Impl>, bool> for NewJSDispatchHandleClosure<Impl> {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> bool { NewJSDispatchHandleClosure::<Impl>::call(this) }
}
