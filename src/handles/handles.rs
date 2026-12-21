// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles-inl.h, src/handles/handles.cc, src/handles/handles.h

use crate::include::v8_maybe;
use crate::include::v8_handle_base::{StackAllocated, no_checking_tag};
use crate::include::v8_internal::{HandleScopeData, WrappedIterator};
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_wasm::WasmStreaming;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::ostream::ostream;
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
use crate::lib::third_party::icu::source::i18n::unicode::dtitvfmt::DateIntervalFormat;
use crate::lib::utility::{pair, swap_mut};
use crate::lib::vector::{VectorAccessorPairDirectHandleUnchecked, VectorConstructTransaction, vector};
use crate::src::api::api::Utils;
use crate::src::base::small_vector;
use crate::src::base::hashing::hash;
use crate::src::base::small_vector::{NewWithOther, SmallVector};
use crate::src::base::string_format::OpShl;
use crate::src::builtins::builtins_utils;
use crate::src::codegen::source_position::InliningPosition;
use crate::src::compiler::js_heap_broker;
use crate::src::compiler::js_heap_broker::NewWithHandle;
use crate::src::compiler::turboshaft::copying_phase::Construct_2;
use crate::src::debug::debug_wasm_objects::WasmValueObject;
use crate::src::execution::futex_emulation::FutexManagedObjectWaitList;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handle_scope_implementer::HANDLE_BLOCK_SIZE;
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::heap::factory_base;
use crate::src::heap::factory_base::{DirectHandleAbstractCode, HandleCoverageInfo, IndirectHandle};
use crate::src::heap::heap_layout::AllowFrom;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::ic::handler_configuration::{LoadHandler, StoreHandler};
use crate::src::objects::{casting, oddball};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessCheckInfo, AccessorInfo, InterceptorInfo};
use crate::src::objects::arguments::{AliasedArgumentsEntry, SloppyArgumentsElements};
use crate::src::objects::bigint::{BigInt, BigIntBase};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::call_site_info::CallSiteInfo;
use crate::src::objects::casting::{AllowFromModule, CastTraitsImpl, is_2, is_union_tagged};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::compilation_cache_table::CompilationCacheTable;
use crate::src::objects::contexts::{Context, ContextCell, NativeContext, ScriptContextTable};
use crate::src::objects::debug_objects::{
    BreakPoint, BreakPointInfo, DebugInfo, DebugScriptScopeInfo, ErrorStackData, StackFrameInfo, StackTraceInfo,
};
use crate::src::objects::deoptimization_data::{DeoptimizationFrameTranslation, DeoptimizationLiteralArray};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    GlobalDictionary, NameDictionary, NumberDictionary, SimpleNameDictionary, SimpleNumberDictionary,
};
use crate::src::objects::embedder_data_array::EmbedderDataArray;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata, FeedbackVector};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TrustedFixedArray, WeakArrayList,
    WeakFixedArray, WeakHomomorphicFixedArray,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{
    ByteArray, FixedDoubleArray, FixedInt32Array, FixedUInt16Array, FixedUInt32Array, TrustedByteArray,
    TrustedFixedAddressArray,
};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::hash_table::{
    EphemeronHashTable, NameToIndexHashTable, ObjectHashSet, ObjectHashTable, ObjectTwoHashTable, RegisteredSymbolTable,
};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{
    ArgumentsMarker, Hole, PropertyCellHole, TdzHole, TerminationException, TheHole, UninitializedHole,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array::{JSArray, JSArrayIterator, TemplateLiteralObject};
use crate::src::objects::js_array_buffer::{
    JSArrayBuffer, JSArrayBufferView, JSDataView, JSDataViewOrRabGsabDataView, JSRabGsabDataView, JSTypedArray,
};
use crate::src::objects::js_break_iterator::JSV8BreakIterator;
use crate::src::objects::js_collator::JSCollator;
use crate::src::objects::js_collection::{JSMap, JSMapIterator, JSSet, JSSetIterator, JSWeakCollection, JSWeakMap};
use crate::src::objects::js_date_time_format::JSDateTimeFormat;
use crate::src::objects::js_display_names::JSDisplayNames;
use crate::src::objects::js_disposable_stack::{JSAsyncDisposableStack, JSDisposableStackBase, JSSyncDisposableStack};
use crate::src::objects::js_duration_format::JSDurationFormat;
use crate::src::objects::js_function::{
    JSBoundFunction, JSFunction, JSFunctionOrBoundFunctionOrWrappedFunction, JSWrappedFunction,
};
use crate::src::objects::js_generator::{AsyncGeneratorRequest, JSAsyncFunctionObject, JSGeneratorObject};
use crate::src::objects::js_interceptor_map::JSInterceptorMap;
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::js_locale::JSLocale;
use crate::src::objects::js_number_format::JSNumberFormat;
use crate::src::objects::js_objects::{
    JSDate, JSGlobalObject, JSGlobalProxy, JSIteratorResult, JSMessageObject, JSObject, JSPrimitiveWrapper, JSReceiver,
};
use crate::src::objects::js_plural_rules::JSPluralRules;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_raw_json::JSRawJson;
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, JSRegExp, JSRegExpResultIndices, RegExpData, RegExpDataWrapper,
};
use crate::src::objects::js_relative_time_format::JSRelativeTimeFormat;
use crate::src::objects::js_segment_iterator::{JSSegmentDataObject, JSSegmentIterator};
use crate::src::objects::js_segmenter::JSSegmenter;
use crate::src::objects::js_segments::JSSegments;
use crate::src::objects::js_shadow_realm::JSShadowRealm;
use crate::src::objects::js_temporal_objects::{
    JSTemporalDuration, JSTemporalInstant, JSTemporalPlainDate, JSTemporalPlainDateTime, JSTemporalPlainMonthDay,
    JSTemporalPlainTime, JSTemporalPlainYearMonth, JSTemporalZonedDateTime,
};
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSWeakRef, WeakCell};
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ClassBoilerplate, ObjectBoilerplateDescription, PrototypeSharedClosureInfo,
};
use crate::src::objects::managed::{CppGCManaged, Managed};
use crate::src::objects::map::{ExtendedMap, Map, NormalizedMapCache};
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::module::{
    CastTraitsInState, InState, InState2, InState3, InStateLinked, InState_2, JSDeferredModuleNamespace,
    JSModuleNamespace, Module, ModuleStatus, ScriptOrModule,
};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::objects::{Brief, Object, print_brief};
use crate::src::objects::oddball::{Boolean, False, Oddball, True, Undefined};
use crate::src::objects::ordered_hash_table::{
    OrderedHashMap, OrderedHashSet, OrderedNameDictionary, SmallOrderedHashMap, SmallOrderedHashSet,
    SmallOrderedNameDictionary,
};
use crate::src::objects::pod_array::{PodArray, TrustedPodArray};
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::promise::{
    PromiseCapability, PromiseFulfillReactionJobTask, PromiseReaction, PromiseReactionJobTask,
    PromiseRejectReactionJobTask, PromiseResolveThenableJobTask,
};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_descriptor_object::PropertyDescriptorObject;
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{
    InterpreterData, OnHeapBasicBlockProfilerData, SharedFunctionInfo, UncompiledData, UncompiledDataWithPreparseData,
    UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseData, UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{
    ModuleRequest, SourceTextModule, SourceTextModuleInfo, SourceTextModuleInfoEntry,
};
use crate::src::objects::string::{
    ConsString, ExternalOneByteString, ExternalString, ExternalTwoByteString, InternalizedString, SeqOneByteString,
    SeqString, SeqTwoByteString, SlicedString, String, ThinString,
};
use crate::src::objects::string_set::StringSet;
use crate::src::objects::struct_::{AccessorPair, ClassPositions, Tuple2};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedReadOnly, TaggedSmi, TaggedUnion,
};
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::objects::templates::{
    DictionaryTemplateInfo, FunctionTemplateInfo, ObjectTemplateInfo, TemplateInfo, TemplateInfoWithProperties,
};
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::union::{
    JSAny, JSCallable, JSPrototype, Number, Numeric, Union, Union3, Union4, UnionContextCell, UnionJSFunction,
    UnionJSProxyJSGeneratorObject, UnionStringFunctionTemplateInfo, UnionStringSourceTextModule,
};
use crate::src::runtime::runtime_test::CodeCacheForTesting;
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCapiFunction, WasmCapiFunctionData, WasmContinuationObject, WasmCustomMap, WasmCustomMapWrapper,
    WasmDispatchTable, WasmExceptionPackage, WasmExceptionTag, WasmExportedFunction, WasmExportedFunctionData,
    WasmFuncRef, WasmGlobalObject, WasmImportData, WasmInstanceObject, WasmInternalFunction, WasmMemoryObject,
    WasmModuleObject, WasmNull, WasmObject, WasmStackObject, WasmStruct, WasmSuspenderObject, WasmSuspendingObject,
    WasmTableObject, WasmTagObject, WasmTrustedInstanceData,
};
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "shell")]
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
#[cfg(feature = "shell")]
use crate::src::d8::d8::{ModuleEmbedderData, Worker};
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::managed_unittest::{DeleteCounter, WithSharedManagedTag};
#[cfg(feature = "wasm_api")]
use crate::src::wasm::c_api::FuncData;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::managed::TrustedManaged;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::union::JSAnyNotSmi;

/// ----------------------------------------------------------------------------
/// Base class for Handle instantiations. Don't use directly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleBase {
    /// This uses type Address* as opposed to a pointer type to a typed
    /// wrapper class, because it doesn't point to instances of such a
    /// wrapper class. Design overview:
    /// https://docs.google.com/document/d/1_w49sakC1XM1OptjTurBDqO86NE16FH8LwbeUAtrbCo
    pub location: Ptr<usize>,
}

impl HandleBase {
    #[inline(always)]
    pub unsafe fn is_identical_to<T: Copy>(self, that: DirectHandle<T>) -> bool {
        self.is_identical_to_handle_base(that.handle.base)
    }

    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.location.is_null() }

    /// Returns the raw address where this handle is stored. This should only be
    /// used for hashing handles; do not ever try to dereference it.
    #[inline(always)]
    pub unsafe fn address(self) -> usize { self.location.raw() as usize }

    /// Returns the address to where the raw pointer is stored.
    /// TODO(leszeks): This should probably be a const Address*, to encourage using
    /// patch_value for modifying the handle's value.
    #[inline(always)]
    pub unsafe fn location(self) -> Ptr<usize> { self.location }

    #[inline(always)]
    pub unsafe fn repr(self) -> Ptr<usize> { self.location }

    #[inline(always)]
    pub unsafe fn new(location: Ptr<usize>) -> Self { Self { location } }
}

/// ----------------------------------------------------------------------------
/// A Handle provides a reference to an object that survives relocation by
/// the garbage collector.
///
/// Handles are only valid within a HandleScope. When a handle is created
/// for an object a cell is allocated in the current HandleScope.
///
/// Also note that Handles do not provide default equality comparison or hashing
/// operators on purpose. Such operators would be misleading, because intended
/// semantics is ambiguous between Handle location and object identity. Instead
/// use either {is_identical_to} or {location} explicitly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Handle_2<T> {
    pub base: HandleBase,
    pub _of: PhantomData<T>,
}

pub type HandleLinked = Handle_2<
    InState3<
        Module,
        { ModuleStatus::Linked as i32 },
        { ModuleStatus::Evaluated as i32 },
        { ModuleStatus::EvaluatedError as i32 },
    >,
>;

pub type HandleEvaluatingAsync = Handle_2<
    InState3<
        SourceTextModule,
        { ModuleStatus::EvaluatingAsync as i32 },
        { ModuleStatus::Evaluating as i32 },
        { ModuleStatus::Evaluated as i32 },
    >,
>;

pub type HandleLinking = Handle_2<
    InState_2<
        SourceTextModule,
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
        { ModuleStatus::Evaluating as i32 },
    >,
>;

pub type HandlePreLinkingSourceTextModule = Handle_2<
    InState_2<
        SourceTextModule,
        { ModuleStatus::PreLinking as i32 },
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
    >,
>;

pub type HandlePreLinkingSyntheticModule = Handle_2<
    InState_2<
        SyntheticModule,
        { ModuleStatus::PreLinking as i32 },
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
    >,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Handle<T> {
    pub base: HandleBase,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] Handle<T>, base: HandleBase);

pub type HandleMap = Handle<Union4<JSReceiver, Map, Tuple2, TheHole>>;

pub type HandleSwissNameDictionary = Handle<Union4<Smi, SwissNameDictionary, FixedArrayBase, PropertyArray>>;

pub type HandleUndefined = Handle<Union4<Smi, Undefined, HeapNumber, BigInt>>;

/// Provide function object for location equality comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleEqualTo<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> HandleEqualTo<T> {
    #[inline(always)]
    pub unsafe fn call(self, lhs: Handle_2<T>, rhs: Handle_2<T>) -> bool { lhs.equals(rhs) }
}

/// Provide function object for location hashing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleHash<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> HandleHash<T> {
    #[inline(always)]
    pub unsafe fn call(self, handle: Handle_2<T>) -> usize { rt::zeroed!(hash<usize>).call(handle.base.address()) }
}

impl<T: Copy> Handle_2<T> {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(Ptr::null()), _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn with_location(location: Ptr<usize>) -> Self {
        Self { base: HandleBase::new(location), _of: PhantomData }
    }

    /// Constructor for handling automatic up casting.
    /// Ex. Handle<JSFunction> can be passed when Handle<Object> is expected.
    #[inline(always)]
    pub unsafe fn from_handle_read_only(handle: Handle<ReadOnly<T>>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle<S: Copy>(handle: Handle_2<S>) -> Self { Self { base: handle.base, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_handle_wasm_trusted_instance_data(
        handle: Handle<Union<WasmTrustedInstanceData, WasmImportData>>,
    ) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    /// Access a member of the T object referenced by this handle.
    ///
    /// This is actually a double dereference -- first it dereferences the Handle
    /// pointing to a Tagged<T>, and then continues through Tagged<T>::operator->.
    /// This means that this is only permitted for Tagged<T> with an operator->,
    /// i.e. for on-heap object T.
    #[inline(always)]
    pub unsafe fn arrow(self) -> Tagged<T> {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.deref()
    }

    #[inline(always)]
    pub unsafe fn deref(self) -> Tagged<T> {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        Tagged::with_ptr(*self.base.location())
    }

    /// Consider declaring values that contain empty handles as
    /// MaybeHandle to force validation before being used as handles.
    #[inline]
    pub unsafe fn null() -> Self { Self::new() }

    /// Location equality.
    #[inline]
    pub unsafe fn equals(self, other: Self) -> bool { self.base.address() == other.base.address() }

    /// Patches this Handle's value, in-place, with a new value. All indirect
    /// handles with the same location will see this update.
    #[inline]
    pub unsafe fn patch_value(&self, new_value: Tagged<T>) { *self.base.location.m() = new_value.base.base.ptr(); }

    /// Allocate a new handle for the object.
    /// Allocate a new handle for the object, do not canonicalize.
    #[inline(always)]
    pub unsafe fn make(object: Tagged<T>, isolate: Ptr<Isolate>) -> Self {
        Self::with_location(HandleScope::create_handle(isolate, object.base.base.ptr()))
    }

    #[inline(always)]
    pub unsafe fn with_object(object: Tagged<T>, isolate: Ptr<Isolate>) -> Self {
        Self { base: HandleBase::with_object(object.base.base.ptr(), isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_local_isolate(object: Tagged<T>, isolate: Ptr<LocalIsolate>) -> Self {
        Self { base: HandleBase::with_object_local_isolate(object.base.base.ptr(), isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_and_local_heap(object: Tagged<T>, local_heap: Ptr<LocalHeap>) -> Self {
        Self { base: HandleBase::with_object_and_local_heap(object.base.base.ptr(), local_heap), _of: PhantomData }
    }
}

impl<T: Copy> Handle<T> {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(Ptr::null()), _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn with_location(location: Ptr<usize>) -> Self {
        Self { base: HandleBase::new(location), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle<S: Copy>(handle: Handle_2<S>) -> Self { Self { base: handle.base, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_handle_smi(handle: Handle<Smi>) -> Self { Self { base: handle.base, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_handle_js_callable(handle: Handle<JSCallable>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_prototype(handle: Handle<JSPrototype>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_any(handle: Handle<JSAny>) -> Self { Self { base: handle.base, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_handle_number(handle: Handle<Number>) -> Self { Self { base: handle.base, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_handle_undefined_union_undefined(handle: Handle<Union<Undefined, FixedArray>>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn arrow(self) -> TaggedUnion<T> {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.deref_2()
    }

    #[inline(always)]
    pub unsafe fn deref_2(self) -> TaggedUnion<T> {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        TaggedUnion::with_ptr_2(*self.location())
    }

    #[inline(always)]
    pub unsafe fn deref(self) -> TaggedUnion<T, TaggedObject> {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        TaggedUnion::with_ptr_2(*self.location())
    }

    #[inline]
    pub unsafe fn null() -> Self { Self::new() }

    #[inline(always)]
    pub unsafe fn with_object_tagged(object: TaggedUnion<T>, isolate: Ptr<Isolate>) -> Self {
        Self { base: HandleBase::with_object(object.base.base.ptr(), isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object(object: TaggedUnion<T, TaggedObject>, isolate: Ptr<Isolate>) -> Self {
        Self { base: HandleBase::with_object(object.ptr(), isolate), _of: PhantomData }
    }
}

impl Handle_2<HeapObject> {
    #[inline(always)]
    pub unsafe fn from_handle_bytecode_array(handle: Handle<Union<BytecodeArray, InterpreterData>>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_prototype(handle: Handle<JSPrototype>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_receiver(handle: Handle<Union<JSReceiver, Undefined>>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn arrow_heap_object(self) -> TaggedHeapObject {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.deref_heap_object()
    }

    #[inline(always)]
    pub unsafe fn deref_heap_object(self) -> TaggedHeapObject {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        TaggedHeapObject::with_ptr(*self.base.location())
    }

    #[inline]
    pub unsafe fn patch_value_heap_object(&self, new_value: TaggedHeapObject) {
        *self.base.location.m() = new_value.base.ptr();
    }

    #[inline(always)]
    pub unsafe fn make_heap_object(object: TaggedHeapObject, isolate: Ptr<Isolate>) -> Self {
        Self::with_location(HandleScope::create_handle(isolate, object.base.ptr()))
    }

    #[inline(always)]
    pub unsafe fn with_object_heap_object(object: TaggedHeapObject, isolate: Ptr<Isolate>) -> Self {
        Self { base: HandleBase::with_object(object.base.ptr(), isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_local_isolate_heap_object(object: TaggedHeapObject, isolate: Ptr<LocalIsolate>) -> Self {
        Self { base: HandleBase::with_object_local_isolate(object.base.ptr(), isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_and_local_heap_heap_object(object: TaggedHeapObject, local_heap: Ptr<LocalHeap>) -> Self {
        Self { base: HandleBase::with_object_and_local_heap(object.base.ptr(), local_heap), _of: PhantomData }
    }
}

impl Handle_2<JSReceiver> {
    #[inline(always)]
    pub unsafe fn from_handle_js_callable(handle: Handle<JSCallable>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_object(handle: Handle<Union<JSObject, JSProxy>>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }
}

impl Handle<Object> {
    #[inline(always)]
    pub unsafe fn from_handle_null(handle: Handle<ReadOnly<oddball::Null>>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_undefined_read_only(handle: Handle<ReadOnly<Undefined>>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_receiver(handle: HandleMap) -> Self { Self { base: handle.base, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_handle_smi_union(handle: Handle<Union<Smi, AllocationSite>>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_smi_union_2(handle: Handle<Union<Smi, Cell>>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_smi_union_3(handle: Handle<Union<Smi, Foreign>>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_smi_union_4(handle: Handle<UnionStringFunctionTemplateInfo>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_smi_union_6(handle: Handle<UnionStringSourceTextModule>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_numeric(handle: Handle<Numeric>) -> Self { Self { base: handle.base, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_handle_smi_union_7(handle: Handle<Union<Smi, PromiseReaction>>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_smi_union_8(
        handle: Handle<Union3<Smi, PrototypeInfo, PrototypeSharedClosureInfo>>,
    ) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_smi_union_9(handle: HandleSwissNameDictionary) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_string(handle: Handle<Union<String, Undefined>>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_symbol(handle: Handle<Union3<Symbol, JSReceiver, Undefined>>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_the_hole(handle: Handle<Union<TheHole, JSObject>>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_undefined_union_object(
        handle: Handle<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>,
    ) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn deref_object(self) -> TaggedObject {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        TaggedObject::with_usize(*self.location())
    }

    #[inline]
    pub unsafe fn equals(self, other: Self) -> bool { self.address() == other.address() }

    #[inline]
    pub unsafe fn patch_value(&self, new_value: TaggedObject) { *self.location.m() = new_value.ptr(); }

    #[inline(always)]
    pub unsafe fn with_object_object(object: TaggedObject, isolate: Ptr<Isolate>) -> Self {
        Self { base: HandleBase::with_object(object.ptr(), isolate), _of: PhantomData }
    }

    pub unsafe fn new_raw(p0: TaggedObject, p1: *mut Isolate) -> Self { Self::with_object_object(p0, Ptr::new(p1)) }

    #[inline(always)]
    pub unsafe fn with_object_local_isolate(object: TaggedObject, isolate: Ptr<LocalIsolate>) -> Self {
        Self { base: HandleBase::with_object_local_isolate(object.ptr(), isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_and_local_heap(object: TaggedObject, local_heap: Ptr<LocalHeap>) -> Self {
        Self { base: HandleBase::with_object_and_local_heap(object.ptr(), local_heap), _of: PhantomData }
    }
}

impl Handle<Union3<Code, BytecodeArray, Undefined>> {
    #[inline(always)]
    pub unsafe fn from_handle_code(handle: Handle<Union<Code, BytecodeArray>>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }
}

impl Handle<JSAny> {
    #[inline(always)]
    pub unsafe fn from_handle_undefined_union_js_any(handle: Handle<Union<Undefined, String>>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }
}

impl Handle<Union<UncompiledDataWithoutPreparseDataWithJob, UncompiledDataWithPreparseData>> {
    #[inline(always)]
    pub unsafe fn from_handle_uncompiled_data_with_preparse_data_and_job(
        handle: Handle<Union<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>>,
    ) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }
}

impl Handle<UnionJSFunction> {
    #[inline(always)]
    pub unsafe fn from_handle_js_bound_function(handle: Handle<UnionJSProxyJSGeneratorObject>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }
}

impl Handle_2<FieldType> {
    #[inline(always)]
    pub unsafe fn deref_field_type(self) -> Tagged<FieldType, TaggedObject> {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        Tagged::with_ptr(*self.base.location())
    }

    #[inline(always)]
    pub unsafe fn with_object_field_type(object: Tagged<FieldType, TaggedObject>, isolate: Ptr<Isolate>) -> Self {
        Self { base: HandleBase::with_object(object.base.ptr(), isolate), _of: PhantomData }
    }
}

impl Handle<Smi> {
    #[inline(always)]
    pub unsafe fn deref_smi(self) -> TaggedSmi {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        // Direct construction of Tagged from address, without a type check, because
        // we rather trust Handle<T> to contain a T than include all the respective
        // -inl.h headers for SLOW_DCHECKs.
        TaggedSmi::with_ptr(*self.location())
    }

    #[inline(always)]
    pub unsafe fn with_object_smi(object: TaggedSmi, isolate: Ptr<Isolate>) -> Self {
        Self { base: HandleBase::with_object(object.ptr(), isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object_local_isolate(object: TaggedSmi, isolate: Ptr<LocalIsolate>) -> Self {
        Self { base: HandleBase::with_object_local_isolate(object.ptr(), isolate), _of: PhantomData }
    }
}

rt::leads!([T: Copy] Handle_2<T> => T, |this| this.arrow().arrow());

impl<T: Copy> v8_maybe::New for Handle_2<T> {
    #[inline(always)]
    unsafe fn new() -> Self { Handle_2::<T>::new() }
}

impl<T: Copy> v8_maybe::New for Handle<T> {
    #[inline(always)]
    unsafe fn new() -> Self { Handle::<T>::new() }
}

impl<T: Copy> builtins_utils::New for Handle_2<T> {
    #[inline(always)]
    unsafe fn new(location: Ptr<usize>) -> Self { Handle_2::<T>::with_location(location) }
}

impl<T: Copy> builtins_utils::New for Handle<T> {
    #[inline(always)]
    unsafe fn new(location: Ptr<usize>) -> Self { Handle::<T>::with_location(location) }
}

impl<S: Copy, T: Copy> small_vector::New<Handle_2<S>, S> for Handle_2<T> {
    #[inline(always)]
    unsafe fn new(handle: Handle_2<S>) -> Self { Handle_2::<T>::from_handle::<S>(handle) }
}

#[cfg(feature = "unittests")]
rt::forward!(Handle_2<HeapObject> as New: new(handle: Handle<ReadOnly<Undefined>>) -> Self = Self::from_handle_undefined);
#[cfg(feature = "cctest")]
rt::forward!(Handle_2<HeapObject> as small_vector::New<Handle<JSAnyNotSmi>, JSAnyNotSmi>: new(handle: Handle<JSAnyNotSmi>) -> Self = Self::from_handle_js_any_not_smi);
rt::forward!(Handle_2<HeapObject> as NewWithHandle<JSPrototype>: new(handle: Handle<JSPrototype>) -> Self = Self::from_handle_js_prototype);

impl<T: Copy>
    small_vector::New<
        Handle<Union<WasmTrustedInstanceData, WasmImportData>>,
        Union<WasmTrustedInstanceData, WasmImportData>,
    > for Handle_2<T>
{
    #[inline(always)]
    unsafe fn new(handle: Handle<Union<WasmTrustedInstanceData, WasmImportData>>) -> Self {
        Handle_2::<T>::from_handle_wasm_trusted_instance_data(handle)
    }
}

rt::forward!(Handle_2<JSReceiver> as NewWithHandle<JSCallable>: new(handle: Handle<JSCallable>) -> Self = Self::from_handle_js_callable);

impl<S: Copy, T: Copy> small_vector::New<Handle_2<S>, S> for Handle<T> {
    #[inline(always)]
    unsafe fn new(handle: Handle_2<S>) -> Self { Handle::<T>::from_handle::<S>(handle) }
}

rt::forward!(Handle<Object> as New: new(handle: Handle<ReadOnly<Undefined>>) -> Self = Self::from_handle_undefined_read_only);

impl<T: Copy> small_vector::New<Handle<Smi>, Smi> for Handle<T> {
    #[inline(always)]
    unsafe fn new(handle: Handle<Smi>) -> Self { Handle::<T>::from_handle_smi(handle) }
}

impl<T: Copy> NewWithHandle<JSCallable> for Handle<T> {
    #[inline(always)]
    unsafe fn new(handle: Handle<JSCallable>) -> Self { Handle::<T>::from_handle_js_callable(handle) }
}

rt::forward!(Handle<Object> as NewWithHandle<Union4<JSReceiver, Map, Tuple2, TheHole>>: new(handle: HandleMap) -> Self = Self::from_handle_js_receiver);

impl<T: Copy> NewWithHandle<JSPrototype> for Handle<T> {
    #[inline(always)]
    unsafe fn new(handle: Handle<JSPrototype>) -> Self { Handle::<T>::from_handle_js_prototype(handle) }
}

rt::forward!(Handle<Object> as small_vector::New<Handle<Union<Smi, AllocationSite>>, Union<Smi, AllocationSite>>: new(handle: Handle<Union<Smi, AllocationSite>>) -> Self = Self::from_handle_smi_union);
rt::forward!(Handle<Object> as small_vector::New<Handle<UnionStringSourceTextModule>, UnionStringSourceTextModule>: new(handle: Handle<UnionStringSourceTextModule>) -> Self = Self::from_handle_smi_union_6);

impl<T: Copy> small_vector::New<Handle<JSAny>, JSAny> for Handle<T> {
    #[inline(always)]
    unsafe fn new(handle: Handle<JSAny>) -> Self { Handle::<T>::from_handle_js_any(handle) }
}

impl<T: Copy> small_vector::New<Handle<Number>, Number> for Handle<T> {
    #[inline(always)]
    unsafe fn new(handle: Handle<Number>) -> Self { Handle::<T>::from_handle_number(handle) }
}

rt::forward!(Handle<Object> as small_vector::New<HandleSwissNameDictionary, Union4<Smi, SwissNameDictionary, FixedArrayBase, PropertyArray>>: new(handle: HandleSwissNameDictionary) -> Self = Self::from_handle_smi_union_9);
rt::forward!(Handle<Object> as NewWithHandle<Union<TheHole, JSObject>>: new(handle: Handle<Union<TheHole, JSObject>>) -> Self = Self::from_handle_the_hole);
rt::forward!(Handle<Object> as NewWithHandle<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>: new(handle: Handle<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>) -> Self = Self::from_handle_undefined_union_object);
rt::forward!(Handle<Union<UncompiledDataWithoutPreparseDataWithJob, UncompiledDataWithPreparseData>> as small_vector::New<Handle<Union<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>>, Union<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>>: new(handle: Handle<Union<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>>) -> Self = Self::from_handle_uncompiled_data_with_preparse_data_and_job);

impl<T: Copy> js_heap_broker::Deref<Tagged<T>> for Handle_2<T> {
    #[inline(always)]
    unsafe fn deref(&self) -> Tagged<T> { Handle_2::<T>::deref(*self) }
}

rt::forward!(Handle_2<HeapObject> as js_heap_broker::Deref<TaggedHeapObject>: deref(self) -> TaggedHeapObject = Self::deref_heap_object);
rt::forward!(Handle<Object> as Deref_2<TaggedObject>: deref(self) -> TaggedObject = Self::deref_object);

impl<T: Copy> Deref_2<TaggedUnion<T, TaggedObject>> for Handle<T> {
    #[inline(always)]
    unsafe fn deref(&self) -> TaggedUnion<T, TaggedObject> { Handle::<T>::deref(*self) }
}

impl<T: Copy> Null for Handle_2<T> {
    #[inline(always)]
    unsafe fn null() -> Self { Handle_2::<T>::null() }
}

impl<T: Copy> Null for Handle<T> {
    #[inline(always)]
    unsafe fn null() -> Self { Handle::<T>::null() }
}

/// ----------------------------------------------------------------------------
/// A stack-allocated class that governs a number of local handles.
/// After a handle scope has been created, all local handles will be
/// allocated within that handle scope until either the handle scope is
/// deleted or another handle scope is created.  If there is already a
/// handle scope and a new one is created, all allocations will take
/// place in the new handle scope until it is deleted.  After that,
/// new handles will again be allocated in the original handle scope.
///
/// After the handle scope of a local handle has been deleted the
/// garbage collector will no longer track the object stored in the
/// handle and may deallocate it.  The behavior of accessing a handle
/// for which the handle scope has been deleted is undefined.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleScope {
    pub isolate: Ptr<Isolate>,
    pub prev_next: Ptr<usize>,
    pub prev_limit: Ptr<usize>,
}

impl HandleScope {
    pub unsafe fn delete_extensions_plain(p0: *mut Isolate) { Self::delete_extensions(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    /// Limit for number of handles with --check-handle-count. This is
    /// large enough to compile natives and pass unit tests with some
    /// slack for future changes to natives.
    pub const CHECK_HANDLE_THRESHOLD: i32 = 48 * 1024;
}

impl rt::Destroy for HandleScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut HandleScope) { HandleScope::destroy(&*this) }
}

/// ----------------------------------------------------------------------------
/// When conservative stack scanning is disabled, DirectHandle is a wrapper
/// around IndirectHandle (i.e. Handle). To preserve conservative stack scanning
/// semantics, DirectHandle be implicitly created from an IndirectHandle, but
/// does not implicitly convert to an IndirectHandle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandle<T, U = Handle_2<T>> {
    pub handle: U,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "shell")]
pub type DirectHandleModuleEmbedderData =
    DirectHandle<CppGCManaged<ModuleEmbedderData>, Handle_2<CppGCManaged<ModuleEmbedderData>>>;

#[cfg(feature = "shell")]
pub type DirectHandleAsyncHooksWrap =
    DirectHandle<CppGCManaged<AsyncHooksWrap>, Handle_2<CppGCManaged<AsyncHooksWrap>>>;

#[cfg(feature = "shell")]
pub type DirectHandleWorker = DirectHandle<CppGCManaged<Worker>, Handle_2<CppGCManaged<Worker>>>;

#[cfg(feature = "wasm_api")]
pub type DirectHandleFuncData = DirectHandle<CppGCManaged<FuncData>, Handle_2<CppGCManaged<FuncData>>>;

#[cfg(feature = "unittests")]
pub type DirectHandleWithSharedManagedTag =
    DirectHandle<Managed<WithSharedManagedTag>, Handle_2<Managed<WithSharedManagedTag>>>;

pub type DirectHandleModule = DirectHandle<
    InState3<
        Module,
        { ModuleStatus::Linked as i32 },
        { ModuleStatus::Evaluated as i32 },
        { ModuleStatus::EvaluatedError as i32 },
    >,
>;

pub type DirectHandleSourceTextModuleEvaluatingAsync = DirectHandle<
    InState3<
        SourceTextModule,
        { ModuleStatus::EvaluatingAsync as i32 },
        { ModuleStatus::Evaluating as i32 },
        { ModuleStatus::Evaluated as i32 },
    >,
>;

pub type DirectHandleSourceTextModulePreLinking = DirectHandle<
    InState_2<
        SourceTextModule,
        { ModuleStatus::PreLinking as i32 },
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
    >,
>;

pub type DirectHandleSyntheticModule = DirectHandle<
    InState_2<
        SyntheticModule,
        { ModuleStatus::PreLinking as i32 },
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
    >,
>;

pub type DirectHandleFixedArray = DirectHandle<ReadOnly<FixedArray>, Handle<ReadOnly<FixedArray>>>;

pub type DirectHandleInternalizedString =
    DirectHandle<ReadOnly<InternalizedString>, Handle<ReadOnly<InternalizedString>>>;

pub type DirectHandleNull = DirectHandle<ReadOnly<oddball::Null>, Handle<ReadOnly<oddball::Null>>>;

pub type DirectHandleUndefinedReadOnly = DirectHandle<ReadOnly<Undefined>, Handle<ReadOnly<Undefined>>>;

#[cfg(feature = "unittests")]
pub type DirectHandleDeleteCounter =
    DirectHandle<TrustedManaged<DeleteCounter>, Handle_2<TrustedManaged<DeleteCounter>>>;

pub type DirectHandleByteArray = DirectHandle<Union<ByteArray, FixedArray>, Handle<Union<ByteArray, FixedArray>>>;

pub type DirectHandleCode =
    DirectHandle<Union3<Code, BytecodeArray, Undefined>, Handle<Union3<Code, BytecodeArray, Undefined>>>;

pub type DirectHandleFunctionTemplateInfo =
    DirectHandle<Union<FunctionTemplateInfo, oddball::Null>, Handle<Union<FunctionTemplateInfo, oddball::Null>>>;

pub type DirectHandleJSArrayBuffer =
    DirectHandle<Union<JSArrayBuffer, Undefined>, Handle<Union<JSArrayBuffer, Undefined>>>;

pub type DirectHandleJSObject = DirectHandle<Union<JSObject, JSProxy>, Handle<Union<JSObject, JSProxy>>>;

pub type DirectHandleJSReceiverFixedArray = DirectHandle<
    Union3<JSReceiver, FixedArray, NumberDictionary>,
    Handle<Union3<JSReceiver, FixedArray, NumberDictionary>>,
>;

pub type DirectHandleJSReceiverNull =
    DirectHandle<Union3<JSReceiver, oddball::Null, Hole>, Handle<Union3<JSReceiver, oddball::Null, Hole>>>;

pub type DirectHandleJSReceiverUndefined =
    DirectHandle<Union<JSReceiver, Undefined>, Handle<Union<JSReceiver, Undefined>>>;

pub type DirectHandleJSTemporalZonedDateTime =
    DirectHandle<Union<JSTemporalZonedDateTime, oddball::Null>, Handle<Union<JSTemporalZonedDateTime, oddball::Null>>>;

pub type DirectHandleMap = DirectHandle<Union<Map, PropertyCell>, Handle<Union<Map, PropertyCell>>>;

pub type DirectHandleSharedFunctionInfo =
    DirectHandle<Union<SharedFunctionInfo, Script>, Handle<Union<SharedFunctionInfo, Script>>>;

pub type DirectHandleSmiCell = DirectHandle<Union<Smi, Cell>, Handle<Union<Smi, Cell>>>;

pub type DirectHandleSmiFixedArray = DirectHandle<Union<Smi, FixedArray>, Handle<Union<Smi, FixedArray>>>;

pub type DirectHandleSmiForeign = DirectHandle<Union<Smi, Foreign>, Handle<Union<Smi, Foreign>>>;

pub type DirectHandleSmiInternalizedString =
    DirectHandle<Union3<Smi, InternalizedString, HeapNumber>, Handle<Union3<Smi, InternalizedString, HeapNumber>>>;

pub type DirectHandleSmiJSFunction = DirectHandle<Union<Smi, JSFunction>, Handle<Union<Smi, JSFunction>>>;

pub type DirectHandleSmiPromiseReaction =
    DirectHandle<Union<Smi, PromiseReaction>, Handle<Union<Smi, PromiseReaction>>>;

pub type DirectHandleSmiUndefined = DirectHandle<Union4<Smi, Undefined, HeapNumber, BigInt>, HandleUndefined>;

pub type DirectHandleString = DirectHandle<Union<String, Undefined>, Handle<Union<String, Undefined>>>;

pub type DirectHandleSymbol =
    DirectHandle<Union3<Symbol, JSReceiver, Undefined>, Handle<Union3<Symbol, JSReceiver, Undefined>>>;

pub type DirectHandleUndefinedUnionAccessCheckInfo =
    DirectHandle<Union<Undefined, AccessCheckInfo>, Handle<Union<Undefined, AccessCheckInfo>>>;

pub type DirectHandleUndefinedUnionFunctionTemplateInfo =
    DirectHandle<Union<Undefined, FunctionTemplateInfo>, Handle<Union<Undefined, FunctionTemplateInfo>>>;

pub type DirectHandleUndefinedUnionInterceptorInfo =
    DirectHandle<Union<Undefined, InterceptorInfo>, Handle<Union<Undefined, InterceptorInfo>>>;

pub type DirectHandleUndefinedUnionObjectTemplateInfo =
    DirectHandle<Union<Undefined, ObjectTemplateInfo>, Handle<Union<Undefined, ObjectTemplateInfo>>>;

pub type DirectHandleUndefinedUnionString = DirectHandle<Union<Undefined, String>, Handle<Union<Undefined, String>>>;

pub type DirectHandleWasmTrustedInstanceData = DirectHandle<
    Union<WasmTrustedInstanceData, WasmImportData>,
    Handle<Union<WasmTrustedInstanceData, WasmImportData>>,
>;

impl<T: Copy, U: Copy> DirectHandle<T, U> {
    #[inline(always)]
    pub unsafe fn null() -> Self
    where
        U: Null,
    {
        Self::from_handle(<U as Null>::null())
    }

    #[inline(always)]
    pub unsafe fn new() -> Self
    where
        U: v8_maybe::New,
    {
        Self { handle: <U as v8_maybe::New>::new(), _of: PhantomData }
    }

    pub unsafe fn new_raw<V: Copy>(p0: V, p1: *mut Isolate) -> Self
    where
        Self: NewWithObject<V, Isolate>,
    {
        <Self as NewWithObject<V, Isolate>>::new(p0, Ptr::new(p1))
    }

    #[inline(always)]
    pub unsafe fn with_object_local_isolate<V: Copy>(object: V, isolate: Ptr<LocalIsolate>) -> Self
    where
        U: small_vector::NewWithObject<V, Ptr<LocalIsolate>>,
    {
        Self {
            handle: <U as small_vector::NewWithObject<V, Ptr<LocalIsolate>>>::new(object, isolate),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_bigint(handle: DirectHandle<BigInt>) -> Self
    where
        U: small_vector::New<Handle_2<BigInt>, BigInt>,
    {
        Self { handle: <U as small_vector::New<Handle_2<BigInt>, BigInt>>::new(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_native_context(handle: DirectHandle<NativeContext>) -> Self
    where
        U: small_vector::New<Handle_2<NativeContext>, NativeContext>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<NativeContext>, NativeContext>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_number_dictionary(handle: DirectHandle<NumberDictionary>) -> Self
    where
        U: small_vector::New<Handle_2<NumberDictionary>, NumberDictionary>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<NumberDictionary>, NumberDictionary>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_fixed_array(handle: DirectHandle<FixedArray>) -> Self
    where
        U: small_vector::New<Handle_2<FixedArray>, FixedArray>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<FixedArray>, FixedArray>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_code(handle: DirectHandle<Code>) -> Self
    where
        U: small_vector::New<Handle_2<Code>, Code>,
    {
        Self { handle: <U as small_vector::New<Handle_2<Code>, Code>>::new(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_interceptor_info(handle: DirectHandle<InterceptorInfo>) -> Self
    where
        U: small_vector::New<Handle_2<InterceptorInfo>, InterceptorInfo>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<InterceptorInfo>, InterceptorInfo>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_function(handle: DirectHandle<JSFunction>) -> Self
    where
        U: small_vector::New<Handle_2<JSFunction>, JSFunction>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<JSFunction>, JSFunction>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_global_proxy(handle: DirectHandle<JSGlobalProxy>) -> Self
    where
        U: small_vector::New<Handle_2<JSGlobalProxy>, JSGlobalProxy>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<JSGlobalProxy>, JSGlobalProxy>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_object(handle: DirectHandle<JSObject>) -> Self
    where
        U: small_vector::New<Handle_2<JSObject>, JSObject>,
    {
        Self { handle: <U as small_vector::New<Handle_2<JSObject>, JSObject>>::new(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_receiver(handle: DirectHandle<JSReceiver>) -> Self
    where
        U: small_vector::New<Handle_2<JSReceiver>, JSReceiver>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<JSReceiver>, JSReceiver>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_map(handle: DirectHandle<Map>) -> Self
    where
        U: small_vector::New<Handle_2<Map>, Map>,
    {
        Self { handle: <U as small_vector::New<Handle_2<Map>, Map>>::new(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_name(handle: DirectHandle<Name>) -> Self
    where
        U: small_vector::New<Handle_2<Name>, Name>,
    {
        Self { handle: <U as small_vector::New<Handle_2<Name>, Name>>::new(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_undefined_read_only(handle: DirectHandleUndefinedReadOnly) -> Self
    where
        U: New,
    {
        Self { handle: <U as New>::new(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle(handle: DirectHandle<String>) -> Self
    where
        U: small_vector::New<Handle_2<String>, String>,
    {
        Self { handle: <U as small_vector::New<Handle_2<String>, String>>::new(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_swiss_name_dictionary(handle: DirectHandle<SwissNameDictionary>) -> Self
    where
        U: small_vector::New<Handle_2<SwissNameDictionary>, SwissNameDictionary>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<SwissNameDictionary>, SwissNameDictionary>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_prototype(handle: DirectHandle<JSPrototype, Handle<JSPrototype>>) -> Self
    where
        U: NewWithHandle<JSPrototype>,
    {
        Self { handle: <U as NewWithHandle<JSPrototype>>::new(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_array(handle: DirectHandle<WasmArray>) -> Self
    where
        U: small_vector::New<Handle_2<WasmArray>, WasmArray>,
    {
        Self { handle: <U as small_vector::New<Handle_2<WasmArray>, WasmArray>>::new(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_exported_function(handle: DirectHandle<WasmExportedFunction>) -> Self
    where
        U: small_vector::New<Handle_2<WasmExportedFunction>, WasmExportedFunction>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<WasmExportedFunction>, WasmExportedFunction>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_array(handle: DirectHandle<JSArray>) -> Self
    where
        U: small_vector::New<Handle_2<JSArray>, JSArray>,
    {
        Self { handle: <U as small_vector::New<Handle_2<JSArray>, JSArray>>::new(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_array_buffer_view(handle: DirectHandle<JSArrayBufferView>) -> Self
    where
        U: small_vector::New<Handle_2<JSArrayBufferView>, JSArrayBufferView>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<JSArrayBufferView>, JSArrayBufferView>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_date_time_format(handle: DirectHandle<JSDateTimeFormat>) -> Self
    where
        U: small_vector::New<Handle_2<JSDateTimeFormat>, JSDateTimeFormat>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<JSDateTimeFormat>, JSDateTimeFormat>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_global_object(handle: DirectHandle<JSGlobalObject>) -> Self
    where
        U: small_vector::New<Handle_2<JSGlobalObject>, JSGlobalObject>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<JSGlobalObject>, JSGlobalObject>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_module_namespace(handle: DirectHandle<JSModuleNamespace>) -> Self
    where
        U: small_vector::New<Handle_2<JSModuleNamespace>, JSModuleNamespace>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<JSModuleNamespace>, JSModuleNamespace>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_number_format(handle: DirectHandle<JSNumberFormat>) -> Self
    where
        U: small_vector::New<Handle_2<JSNumberFormat>, JSNumberFormat>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<JSNumberFormat>, JSNumberFormat>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_primitive_wrapper(handle: DirectHandle<JSPrimitiveWrapper>) -> Self
    where
        U: small_vector::New<Handle_2<JSPrimitiveWrapper>, JSPrimitiveWrapper>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<JSPrimitiveWrapper>, JSPrimitiveWrapper>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_typed_array(handle: DirectHandle<JSTypedArray>) -> Self
    where
        U: small_vector::New<Handle_2<JSTypedArray>, JSTypedArray>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<JSTypedArray>, JSTypedArray>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_tag_object(handle: DirectHandle<WasmTagObject>) -> Self
    where
        U: small_vector::New<Handle_2<WasmTagObject>, WasmTagObject>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<WasmTagObject>, WasmTagObject>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_array_buffer(handle: DirectHandle<JSArrayBuffer>) -> Self
    where
        U: small_vector::New<Handle_2<JSArrayBuffer>, JSArrayBuffer>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<JSArrayBuffer>, JSArrayBuffer>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_map(handle: DirectHandle<JSMap>) -> Self
    where
        U: small_vector::New<Handle_2<JSMap>, JSMap>,
    {
        Self { handle: <U as small_vector::New<Handle_2<JSMap>, JSMap>>::new(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_promise(handle: DirectHandle<JSPromise>) -> Self
    where
        U: small_vector::New<Handle_2<JSPromise>, JSPromise>,
    {
        Self { handle: <U as small_vector::New<Handle_2<JSPromise>, JSPromise>>::new(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_proxy(handle: DirectHandle<JSProxy>) -> Self
    where
        U: small_vector::New<Handle_2<JSProxy>, JSProxy>,
    {
        Self { handle: <U as small_vector::New<Handle_2<JSProxy>, JSProxy>>::new(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_regexp(handle: DirectHandle<JSRegExp>) -> Self
    where
        U: small_vector::New<Handle_2<JSRegExp>, JSRegExp>,
    {
        Self { handle: <U as small_vector::New<Handle_2<JSRegExp>, JSRegExp>>::new(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_set(handle: DirectHandle<JSSet>) -> Self
    where
        U: small_vector::New<Handle_2<JSSet>, JSSet>,
    {
        Self { handle: <U as small_vector::New<Handle_2<JSSet>, JSSet>>::new(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_instant(handle: DirectHandle<JSTemporalInstant>) -> Self
    where
        U: small_vector::New<Handle_2<JSTemporalInstant>, JSTemporalInstant>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<JSTemporalInstant>, JSTemporalInstant>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_plain_date(handle: DirectHandle<JSTemporalPlainDate>) -> Self
    where
        U: small_vector::New<Handle_2<JSTemporalPlainDate>, JSTemporalPlainDate>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<JSTemporalPlainDate>, JSTemporalPlainDate>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_plain_month_day(handle: DirectHandle<JSTemporalPlainMonthDay>) -> Self
    where
        U: small_vector::New<Handle_2<JSTemporalPlainMonthDay>, JSTemporalPlainMonthDay>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<JSTemporalPlainMonthDay>, JSTemporalPlainMonthDay>>::new(
                handle.handle,
            ),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_plain_time(handle: DirectHandle<JSTemporalPlainTime>) -> Self
    where
        U: small_vector::New<Handle_2<JSTemporalPlainTime>, JSTemporalPlainTime>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<JSTemporalPlainTime>, JSTemporalPlainTime>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_plain_year_month(
        handle: DirectHandle<JSTemporalPlainYearMonth>,
    ) -> Self
    where
        U: small_vector::New<Handle_2<JSTemporalPlainYearMonth>, JSTemporalPlainYearMonth>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<JSTemporalPlainYearMonth>, JSTemporalPlainYearMonth>>::new(
                handle.handle,
            ),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_callable(handle: DirectHandle<JSCallable, Handle<JSCallable>>) -> Self
    where
        U: NewWithHandle<JSCallable>,
    {
        Self { handle: <U as NewWithHandle<JSCallable>>::new(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_instance_object(handle: DirectHandle<WasmInstanceObject>) -> Self
    where
        U: small_vector::New<Handle_2<WasmInstanceObject>, WasmInstanceObject>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<WasmInstanceObject>, WasmInstanceObject>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_memory_object(handle: DirectHandle<WasmMemoryObject>) -> Self
    where
        U: small_vector::New<Handle_2<WasmMemoryObject>, WasmMemoryObject>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<WasmMemoryObject>, WasmMemoryObject>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_in_state_source_text_module_direct_handle(
        handle: DirectHandle<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>,
    ) -> Self
    where
        U: small_vector::New<
                Handle_2<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>,
                InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>,
            >,
    {
        Self {
            handle: <U as small_vector::New<
                Handle_2<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>,
                InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>,
            >>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_internalized_string(handle: DirectHandle<InternalizedString>) -> Self
    where
        U: small_vector::New<Handle_2<InternalizedString>, InternalizedString>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<InternalizedString>, InternalizedString>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_symbol(handle: DirectHandle<Symbol>) -> Self
    where
        U: small_vector::New<Handle_2<Symbol>, Symbol>,
    {
        Self { handle: <U as small_vector::New<Handle_2<Symbol>, Symbol>>::new(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_function_template_info(handle: DirectHandle<FunctionTemplateInfo>) -> Self
    where
        U: small_vector::New<Handle_2<FunctionTemplateInfo>, FunctionTemplateInfo>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<FunctionTemplateInfo>, FunctionTemplateInfo>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_object_template_info(handle: DirectHandle<ObjectTemplateInfo>) -> Self
    where
        U: small_vector::New<Handle_2<ObjectTemplateInfo>, ObjectTemplateInfo>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<ObjectTemplateInfo>, ObjectTemplateInfo>>::new(handle.handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle(handle: U) -> Self { Self { handle, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn from_handle_true(handle: Handle_2<True>) -> Self
    where
        U: small_vector::New<Handle_2<True>, True>,
    {
        Self { handle: <U as small_vector::New<Handle_2<True>, True>>::new(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_byte_array(handle: Handle_2<ByteArray>) -> Self
    where
        U: small_vector::New<Handle_2<ByteArray>, ByteArray>,
    {
        Self { handle: <U as small_vector::New<Handle_2<ByteArray>, ByteArray>>::new(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_fixed_array(handle: Handle_2<FixedArray>) -> Self
    where
        U: small_vector::New<Handle_2<FixedArray>, FixedArray>,
    {
        Self { handle: <U as small_vector::New<Handle_2<FixedArray>, FixedArray>>::new(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_internalized_string(handle: Handle_2<InternalizedString>) -> Self
    where
        U: small_vector::New<Handle_2<InternalizedString>, InternalizedString>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<InternalizedString>, InternalizedString>>::new(handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle_name_dictionary(handle: Handle_2<NameDictionary>) -> Self
    where
        U: small_vector::New<Handle_2<NameDictionary>, NameDictionary>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<NameDictionary>, NameDictionary>>::new(handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle_null(handle: Handle_2<oddball::Null>) -> Self
    where
        U: small_vector::New<Handle_2<oddball::Null>, oddball::Null>,
    {
        Self { handle: <U as small_vector::New<Handle_2<oddball::Null>, oddball::Null>>::new(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_string(handle: Handle_2<String>) -> Self
    where
        U: small_vector::New<Handle_2<String>, String>,
    {
        Self { handle: <U as small_vector::New<Handle_2<String>, String>>::new(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_the_hole(handle: Handle_2<TheHole>) -> Self
    where
        U: small_vector::New<Handle_2<TheHole>, TheHole>,
    {
        Self { handle: <U as small_vector::New<Handle_2<TheHole>, TheHole>>::new(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_undefined(handle: Handle_2<Undefined>) -> Self
    where
        U: small_vector::New<Handle_2<Undefined>, Undefined>,
    {
        Self { handle: <U as small_vector::New<Handle_2<Undefined>, Undefined>>::new(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_wasm_null(handle: Handle_2<WasmNull>) -> Self
    where
        U: small_vector::New<Handle_2<WasmNull>, WasmNull>,
    {
        Self { handle: <U as small_vector::New<Handle_2<WasmNull>, WasmNull>>::new(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_array(handle: Handle_2<JSArray>) -> Self
    where
        U: small_vector::New<Handle_2<JSArray>, JSArray>,
    {
        Self { handle: <U as small_vector::New<Handle_2<JSArray>, JSArray>>::new(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_function(handle: Handle_2<JSFunction>) -> Self
    where
        U: small_vector::New<Handle_2<JSFunction>, JSFunction>,
    {
        Self { handle: <U as small_vector::New<Handle_2<JSFunction>, JSFunction>>::new(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_global_object(handle: Handle_2<JSGlobalObject>) -> Self
    where
        U: small_vector::New<Handle_2<JSGlobalObject>, JSGlobalObject>,
    {
        Self {
            handle: <U as small_vector::New<Handle_2<JSGlobalObject>, JSGlobalObject>>::new(handle),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_object(handle: Handle_2<JSObject>) -> Self
    where
        U: small_vector::New<Handle_2<JSObject>, JSObject>,
    {
        Self { handle: <U as small_vector::New<Handle_2<JSObject>, JSObject>>::new(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_proxy(handle: Handle_2<JSProxy>) -> Self
    where
        U: small_vector::New<Handle_2<JSProxy>, JSProxy>,
    {
        Self { handle: <U as small_vector::New<Handle_2<JSProxy>, JSProxy>>::new(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_typed_array(handle: Handle_2<JSTypedArray>) -> Self
    where
        U: small_vector::New<Handle_2<JSTypedArray>, JSTypedArray>,
    {
        Self { handle: <U as small_vector::New<Handle_2<JSTypedArray>, JSTypedArray>>::new(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_symbol(handle: Handle_2<Symbol>) -> Self
    where
        U: small_vector::New<Handle_2<Symbol>, Symbol>,
    {
        Self { handle: <U as small_vector::New<Handle_2<Symbol>, Symbol>>::new(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_slot(slot: Ptr<usize>) -> Self
    where
        U: builtins_utils::New,
    {
        Self::from_handle(<U as builtins_utils::New>::new(slot))
    }

    #[inline(always)]
    pub unsafe fn arrow(self) -> U { self.handle }

    #[inline]
    pub unsafe fn with_do_not_check(do_not_check: no_checking_tag) -> Self
    where
        U: v8_maybe::New,
    {
        _ = StackAllocated::new(do_not_check);
        Self { handle: <U as v8_maybe::New>::new(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_other(other: Self, do_not_check: no_checking_tag) -> Self {
        _ = StackAllocated::new(do_not_check);
        Self { handle: other.handle, _of: PhantomData }
    }
}

impl<T: Copy> DirectHandle<T> {
    #[inline(always)]
    pub unsafe fn make(object: Tagged<T>, isolate: Ptr<Isolate>) -> Self {
        Self::from_handle(Handle_2::make(object, isolate))
    }

    #[inline(always)]
    pub unsafe fn with_object_and_local_heap<U: Copy>(object: U, local_heap: Ptr<LocalHeap>) -> Self
    where
        Handle_2<T>: small_vector::NewWithObject<U, Ptr<LocalHeap>>,
    {
        Self {
            handle: <Handle_2<T> as small_vector::NewWithObject<U, Ptr<LocalHeap>>>::new(object, local_heap),
            _of: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_name_dictionary(handle: DirectHandle<NameDictionary>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_custom_map(handle: DirectHandle<WasmCustomMap>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_bound_function(handle: DirectHandle<JSBoundFunction>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_exception_package(handle: DirectHandle<WasmExceptionPackage>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_seq_one_byte_string(handle: DirectHandle<SeqOneByteString>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_seq_two_byte_string(handle: DirectHandle<SeqTwoByteString>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_read_only(handle: Handle<ReadOnly<T>>) -> Self {
        Self { handle: Handle_2::from_handle_read_only(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_number_dictionary(handle: Handle_2<NumberDictionary>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_module(handle: Handle_2<InState<Module, { ModuleStatus::Evaluated as i32 }>>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_module_2(
        handle: Handle_2<InState<Module, { ModuleStatus::EvaluatedError as i32 }>>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_module_3(handle: Handle_2<InState<Module, { ModuleStatus::Linked as i32 }>>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_module_5(handle: Handle_2<InState<Module, { ModuleStatus::Linking as i32 }>>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_module_6(handle: Handle_2<InState<Module, { ModuleStatus::PreLinking as i32 }>>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_handle_3(
        handle: Handle_2<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_handle(
        handle: Handle_2<InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_handle_2(
        handle: Handle_2<InState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle.base.is_null() }

    /// Sets this Handle's value, in place, with a new value. Notice that, for
    /// efficiency reasons, this is implemented by calling method patch_value of the
    /// underlying indirect handle. However, it should be considered as equivalent
    /// to a simple handle assignment, i.e., as if affecting only the specific
    /// handle and not all other indirect handles with the same location.
    /// TODO(42203211): Calls to this method will eventually be replaced by direct
    /// handle assignments, when the migration to direct handles is complete.
    #[inline(always)]
    pub unsafe fn set_value_(&self, new_value: Tagged<T>) { self.handle.patch_value(new_value); }

    #[inline(always)]
    pub unsafe fn is_identical_to<S: Copy>(self, other: Handle_2<S>) -> bool {
        self.handle.base.is_identical_to_handle_base(other.base)
    }

    #[inline(always)]
    pub unsafe fn is_identical_to_direct_handle<S: Copy>(self, other: DirectHandle<S>) -> bool {
        self.handle.base.is_identical_to_handle_base(other.handle.base)
    }

    #[inline(always)]
    pub unsafe fn is_identical_to_direct_handle_2<S: Copy>(self, other: DirectHandle<S, Handle<S>>) -> bool {
        self.handle.base.is_identical_to_handle_base(other.handle.base)
    }
}

impl<T: Copy> DirectHandle<T, Handle_2<T>> {
    #[inline(always)]
    pub unsafe fn with_object(object: Tagged<T>, isolate: Ptr<Isolate>) -> Self {
        Self { handle: Handle_2::with_object(object, isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn deref(self) -> Tagged<T> { self.handle.deref() }
}

impl DirectHandle<FieldType> {
    #[inline(always)]
    pub unsafe fn with_object_field_type(object: Tagged<FieldType, TaggedObject>, isolate: Ptr<Isolate>) -> Self {
        Self { handle: Handle_2::<FieldType>::with_object_field_type(object, isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn deref_field_type(self) -> Tagged<FieldType, TaggedObject> { self.handle.deref_field_type() }
}

impl DirectHandle<HeapObject> {
    #[inline(always)]
    pub unsafe fn with_object_heap_object(object: TaggedHeapObject, isolate: Ptr<Isolate>) -> Self {
        Self { handle: Handle_2::<HeapObject>::with_object_heap_object(object, isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_trusted_byte_array(handle: DirectHandle<TrustedByteArray>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_receiver_union(handle: DirectHandleJSReceiverUndefined) -> Self {
        Self { handle: Handle_2::<HeapObject>::from_handle_js_receiver(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_exception_tag(handle: DirectHandle<WasmExceptionTag>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_struct(handle: DirectHandle<WasmStruct>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_ordered_name_dictionary(handle: Handle_2<OrderedNameDictionary>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_small_ordered_name_dictionary(handle: Handle_2<SmallOrderedNameDictionary>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_wasm_struct(handle: Handle_2<WasmStruct>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn deref_heap_object(self) -> TaggedHeapObject { self.handle.deref_heap_object() }
}

impl DirectHandle<Object, Handle<Object>> {
    #[inline(always)]
    pub unsafe fn with_object_object(object: TaggedObject, isolate: Ptr<Isolate>) -> Self {
        Self { handle: Handle::<Object>::with_object_object(object, isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_accessor_info(handle: DirectHandle<AccessorInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_accessor_pair(handle: DirectHandle<AccessorPair>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_aliased_arguments_entry(handle: DirectHandle<AliasedArgumentsEntry>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_array_boilerplate_description(
        handle: DirectHandle<ArrayBoilerplateDescription>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_array_list(handle: DirectHandle<ArrayList>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_break_point_info(handle: DirectHandle<BreakPointInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_bytecode_wrapper(handle: DirectHandle<BytecodeWrapper>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_call_site_info(handle: DirectHandle<CallSiteInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_cell(handle: DirectHandle<Cell>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_class_positions(handle: DirectHandle<ClassPositions>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_context(handle: DirectHandle<Context>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_code_cache_for_testing(
        handle: DirectHandle<CppGCManaged<CodeCacheForTesting>>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_debug_script_scope_info(handle: DirectHandle<DebugScriptScopeInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_ephemeron_hash_table(handle: DirectHandle<EphemeronHashTable>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_error_stack_data(handle: DirectHandle<ErrorStackData>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_feedback_vector(handle: DirectHandle<FeedbackVector>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_field_type(handle: DirectHandle<FieldType>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_heap_object(handle: DirectHandle<HeapObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_async_function_object(handle: DirectHandle<JSAsyncFunctionObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_generator_object(handle: DirectHandle<JSGeneratorObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_message_object(handle: DirectHandle<JSMessageObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_segment_data_object(handle: DirectHandle<JSSegmentDataObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_futex_managed_object_wait_list(
        handle: DirectHandle<Managed<FutexManagedObjectWaitList>>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_mega_dom_handler(handle: DirectHandle<MegaDomHandler>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_object_boilerplate_description(
        handle: DirectHandle<ObjectBoilerplateDescription>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_on_heap_basic_block_profiler_data(
        handle: DirectHandle<OnHeapBasicBlockProfilerData>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_primitive_heap_object(handle: DirectHandle<PrimitiveHeapObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_property_cell(handle: DirectHandle<PropertyCell>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_null_read_only(handle: DirectHandleNull) -> Self {
        Self { handle: Handle::<Object>::from_handle_null(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_regexp_data_wrapper(handle: DirectHandle<RegExpDataWrapper>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_scope_info(handle: DirectHandle<ScopeInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module(handle: DirectHandle<SourceTextModule>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_info_entry(
        handle: DirectHandle<SourceTextModuleInfoEntry>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_stack_frame_info(handle: DirectHandle<StackFrameInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_string_set(handle: DirectHandle<StringSet>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_template_info(handle: DirectHandle<TemplateInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_tuple2(handle: DirectHandle<Tuple2>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_smi_union(handle: DirectHandleSmiForeign) -> Self {
        Self { handle: Handle::<Object>::from_handle_smi_union_3(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_smi_union_2(
        handle: DirectHandle<UnionStringFunctionTemplateInfo, Handle<UnionStringFunctionTemplateInfo>>,
    ) -> Self {
        Self { handle: Handle::<Object>::from_handle_smi_union_4(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_smi_union_3(
        handle: DirectHandle<UnionStringSourceTextModule, Handle<UnionStringSourceTextModule>>,
    ) -> Self {
        Self { handle: Handle::<Object>::from_handle_smi_union_6(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_numeric(handle: DirectHandle<Numeric, Handle<Numeric>>) -> Self {
        Self { handle: Handle::<Object>::from_handle_numeric(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_number(handle: DirectHandle<Number, Handle<Number>>) -> Self {
        Self { handle: Handle::from_handle_number(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_smi_union_4(handle: DirectHandleSmiPromiseReaction) -> Self {
        Self { handle: Handle::<Object>::from_handle_smi_union_7(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_string(handle: DirectHandleString) -> Self {
        Self { handle: Handle::<Object>::from_handle_string(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_symbol_union(handle: DirectHandleSymbol) -> Self {
        Self { handle: Handle::<Object>::from_handle_symbol(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_custom_map_wrapper(handle: DirectHandle<WasmCustomMapWrapper>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_func_ref(handle: DirectHandle<WasmFuncRef>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_module_object(handle: DirectHandle<WasmModuleObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_value_object(handle: DirectHandle<WasmValueObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_weak_array_list(handle: DirectHandle<WeakArrayList>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_weak_cell(handle: DirectHandle<WeakCell>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_weak_fixed_array(handle: DirectHandle<WeakFixedArray>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_accessor_info(handle: Handle_2<AccessorInfo>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_arguments_marker(handle: Handle_2<ArgumentsMarker>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_boolean(handle: Handle_2<Boolean>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_cell(handle: Handle_2<Cell>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_false(handle: Handle_2<False>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_heap_object(handle: Handle_2<HeapObject>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_instruction_stream(handle: Handle_2<InstructionStream>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_date(handle: Handle_2<JSDate>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_global_proxy(handle: Handle_2<JSGlobalProxy>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_promise(handle: Handle_2<JSPromise>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_name(handle: Handle_2<Name>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_property_cell_hole(handle: Handle_2<PropertyCellHole>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_shared_function_info(handle: Handle_2<SharedFunctionInfo>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_tdz_hole(handle: Handle_2<TdzHole>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_termination_exception(handle: Handle_2<TerminationException>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_uninitialized_heap_number(handle: Handle_2<UninitializedHeapNumber>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_uninitialized_hole(handle: Handle_2<UninitializedHole>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_smi_union(handle: Handle<Union<Smi, Cell>>) -> Self {
        Self { handle: Handle::<Object>::from_handle_smi_union_2(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_smi_union_2(handle: Handle<UnionStringFunctionTemplateInfo>) -> Self {
        Self { handle: Handle::<Object>::from_handle_smi_union_4(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_smi_union_4(
        handle: Handle<Union3<Smi, PrototypeInfo, PrototypeSharedClosureInfo>>,
    ) -> Self {
        Self { handle: Handle::<Object>::from_handle_smi_union_8(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn deref_object(self) -> TaggedObject { self.handle.deref_object() }

    #[inline(always)]
    pub unsafe fn address(self) -> usize { self.handle.address() }

    #[inline(always)]
    pub unsafe fn set_value_(&self, new_value: TaggedObject) { self.handle.patch_value(new_value); }
}

impl DirectHandleNull {
    #[inline(always)]
    pub unsafe fn with_object_null(
        object: TaggedReadOnly<ReadOnly<oddball::Null>, Tagged<oddball::Null>>,
        isolate: Ptr<Isolate>,
    ) -> Self {
        Self { handle: Handle::with_object_read_only(object, isolate), _of: PhantomData }
    }
}

impl DirectHandleUndefinedReadOnly {
    #[inline(always)]
    pub unsafe fn with_object_undefined(
        object: TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>,
        isolate: Ptr<Isolate>,
    ) -> Self {
        Self { handle: Handle::with_object_read_only(object, isolate), _of: PhantomData }
    }
}

impl DirectHandle<Smi, Handle<Smi>> {
    #[inline(always)]
    pub unsafe fn with_object_smi(object: TaggedSmi, isolate: Ptr<Isolate>) -> Self {
        Self { handle: Handle::<Smi>::with_object_smi(object, isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn deref_smi(self) -> TaggedSmi { self.handle.deref_smi() }
}

impl<T: Copy> DirectHandle<T, Handle<T>> {
    #[inline(always)]
    pub unsafe fn with_object_tagged(object: TaggedUnion<T>, isolate: Ptr<Isolate>) -> Self {
        Self { handle: Handle::with_object_tagged(object, isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn with_object(object: TaggedUnion<T, TaggedObject>, isolate: Ptr<Isolate>) -> Self {
        Self { handle: Handle::with_object(object, isolate), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_finalization_registry(handle: DirectHandle<JSFinalizationRegistry>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_null(handle: DirectHandle<oddball::Null>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_script(handle: DirectHandle<Script>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_shared_function_info(handle: DirectHandle<SharedFunctionInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_smi(handle: DirectHandle<Smi, Handle<Smi>>) -> Self {
        Self { handle: Handle::from_handle_smi(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_undefined(handle: DirectHandle<Undefined>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_any(handle: DirectHandle<JSAny, Handle<JSAny>>) -> Self {
        Self { handle: Handle::from_handle_js_any(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_bigint(handle: Handle_2<BigInt>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_code(handle: Handle_2<Code>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_foreign(handle: Handle_2<Foreign>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_heap_number(handle: Handle_2<HeapNumber>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_array_buffer(handle: Handle_2<JSArrayBuffer>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_receiver(handle: Handle_2<JSReceiver>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_property_cell(handle: Handle_2<PropertyCell>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_script(handle: Handle_2<Script>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_smi(handle: Handle<Smi>) -> Self {
        Self { handle: Handle::from_handle_smi(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_any(handle: Handle<JSAny>) -> Self {
        Self { handle: Handle::from_handle_js_any(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_number(handle: Handle<Number>) -> Self {
        Self { handle: Handle::from_handle_number(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_undefined_union(handle: Handle<Union<Undefined, FixedArray>>) -> Self {
        Self { handle: Handle::from_handle_undefined_union_undefined(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn deref_2(self) -> TaggedUnion<T> { self.handle.deref_2() }

    #[inline(always)]
    pub unsafe fn deref(self) -> TaggedUnion<T, TaggedObject> { self.handle.deref() }

    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle.is_null() }

    #[inline(always)]
    pub unsafe fn is_identical_to(self, other: Handle<T>) -> bool {
        self.handle.is_identical_to_handle_base(other.base)
    }

    #[inline(always)]
    pub unsafe fn is_identical_to_direct_handle_2<S: Copy>(self, other: DirectHandle<S>) -> bool {
        self.handle.is_identical_to_handle_base(other.handle.base)
    }

    #[inline(always)]
    pub unsafe fn is_identical_to_direct_handle<S: Copy>(self, other: DirectHandle<S, Handle<S>>) -> bool {
        self.handle.is_identical_to_handle_base(other.handle.base)
    }
}

impl DirectHandle<FixedArray> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_global_dictionary(handle: DirectHandle<GlobalDictionary>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_simple_name_dictionary(handle: DirectHandle<SimpleNameDictionary>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_simple_number_dictionary(handle: DirectHandle<SimpleNumberDictionary>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<JSArray> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_regexp_result_indices(handle: DirectHandle<JSRegExpResultIndices>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_template_literal_object(handle: Handle_2<TemplateLiteralObject>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<JSDisposableStackBase> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_async_disposable_stack(handle: DirectHandle<JSAsyncDisposableStack>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_sync_disposable_stack(handle: DirectHandle<JSSyncDisposableStack>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_async_disposable_stack(handle: Handle_2<JSAsyncDisposableStack>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_sync_disposable_stack(handle: Handle_2<JSSyncDisposableStack>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<JSFunctionOrBoundFunctionOrWrappedFunction> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_wrapped_function(handle: DirectHandle<JSWrappedFunction>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<JSModuleNamespace> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_deferred_module_namespace(
        handle: DirectHandle<JSDeferredModuleNamespace>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<JSReceiver> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_array_iterator(handle: DirectHandle<JSArrayIterator>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_data_view_or_rab_gsab_data_view(
        handle: DirectHandle<JSDataViewOrRabGsabDataView>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_date(handle: DirectHandle<JSDate>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_raw_json(handle: DirectHandle<JSRawJson>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_duration(handle: DirectHandle<JSTemporalDuration>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_plain_date_time(
        handle: DirectHandle<JSTemporalPlainDateTime>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_temporal_zoned_date_time(
        handle: DirectHandle<JSTemporalZonedDateTime>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_js_object_union(handle: DirectHandleJSObject) -> Self {
        Self { handle: Handle_2::<JSReceiver>::from_handle_js_object(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_js_regexp(handle: Handle_2<JSRegExp>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<Map> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_interceptor_map(handle: DirectHandle<JSInterceptorMap>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }
}

impl<const N: i32, const M: i32> DirectHandle<InState2<SourceTextModule, N, M>> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_in_state_source_text_module_direct_handle_2(
        handle: DirectHandle<InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }
}

impl
    DirectHandle<
        InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
    >
{
    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_in_state_source_text_module_in_state_evaluating_async(
        handle: DirectHandle<InState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<InState2<SourceTextModule, { ModuleStatus::Linked as i32 }, { ModuleStatus::Evaluating as i32 }>> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_in_state_source_text_module_in_state_linked(
        handle: DirectHandle<InState<SourceTextModule, { ModuleStatus::Linked as i32 }>>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<Module> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_in_state_module(
        handle: DirectHandle<InState<SourceTextModule, { ModuleStatus::PreLinking as i32 }>>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_synthetic_module(
        handle: DirectHandle<InState<SyntheticModule, { ModuleStatus::Evaluating as i32 }>>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_synthetic_module(handle: Handle_2<SyntheticModule>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<RegExpData> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_atom_regexp_data(handle: DirectHandle<AtomRegExpData>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_ir_regexp_data(handle: DirectHandle<IrRegExpData>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<SourceTextModule> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_source_text_module_in_state_source_text_module(
        handle: DirectHandle<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_source_text_module(
        handle: Handle_2<InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<String> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_seq_string(handle: DirectHandle<SeqString>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_seq_one_byte_string(handle: Handle_2<SeqOneByteString>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_seq_two_byte_string(handle: Handle_2<SeqTwoByteString>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<TemplateInfo> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_dictionary_template_info(handle: DirectHandle<DictionaryTemplateInfo>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<TrustedObject> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_import_data(handle: DirectHandle<WasmImportData>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_trusted_instance_data(handle: DirectHandle<WasmTrustedInstanceData>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<UncompiledData> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_uncompiled_data_with_preparse_data(
        handle: DirectHandle<UncompiledDataWithPreparseData>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_uncompiled_data_with_preparse_data_and_job(
        handle: DirectHandle<UncompiledDataWithPreparseDataAndJob>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_uncompiled_data_without_preparse_data(
        handle: DirectHandle<UncompiledDataWithoutPreparseData>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_uncompiled_data_without_preparse_data_with_job(
        handle: DirectHandle<UncompiledDataWithoutPreparseDataWithJob>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandleByteArray {
    #[inline(always)]
    pub unsafe fn from_direct_handle_byte_array(handle: DirectHandle<ByteArray>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandleCode {
    #[inline(always)]
    pub unsafe fn from_direct_handle_bytecode_array(handle: DirectHandle<BytecodeArray>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_bytecode_array(handle: Handle_2<BytecodeArray>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_code_union(handle: Handle<Union<Code, BytecodeArray>>) -> Self {
        Self { handle: Handle::<Union3<Code, BytecodeArray, Undefined>>::from_handle_code(handle), _of: PhantomData }
    }
}

impl DirectHandle<JSAny, Handle<JSAny>> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_function_or_bound_function_or_wrapped_function(
        handle: DirectHandle<JSFunctionOrBoundFunctionOrWrappedFunction>,
    ) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_undefined_union(handle: DirectHandleUndefinedUnionString) -> Self {
        Self { handle: Handle::<JSAny>::from_handle_undefined_union_js_any(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_global_object(handle: DirectHandle<WasmGlobalObject>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandleUndefinedUnionAccessCheckInfo {
    #[inline(always)]
    pub unsafe fn from_direct_handle_access_check_info(handle: DirectHandle<AccessCheckInfo>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<UnionJSFunction, Handle<UnionJSFunction>> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_js_bound_function_union(
        handle: DirectHandle<UnionJSProxyJSGeneratorObject, Handle<UnionJSProxyJSGeneratorObject>>,
    ) -> Self {
        Self { handle: Handle::<UnionJSFunction>::from_handle_js_bound_function(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<Context> {
    #[inline(always)]
    pub unsafe fn from_handle_native_context(handle: Handle_2<NativeContext>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<JSObject> {
    #[inline(always)]
    pub unsafe fn from_handle_js_collator(handle: Handle_2<JSCollator>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_jsv8_break_iterator(handle: Handle_2<JSV8BreakIterator>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<JSWeakCollection> {
    #[inline(always)]
    pub unsafe fn from_handle_js_weak_map(handle: Handle_2<JSWeakMap>) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }
}

impl<const N: i32> DirectHandle<InStateLinked<N>> {
    #[inline(always)]
    pub unsafe fn from_handle_module_4(
        handle: Handle_2<InState<Module, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<InState2<SourceTextModule, { ModuleStatus::Linked as i32 }, { ModuleStatus::Evaluated as i32 }>> {
    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_in_state_linked(
        handle: Handle_2<InState<SourceTextModule, { ModuleStatus::Linked as i32 }>>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandleSourceTextModulePreLinking {
    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_in_state_pre_linking(
        handle: Handle_2<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>,
    ) -> Self {
        Self { handle: HandlePreLinkingSourceTextModule::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_source_text_module_in_state_pre_linking_2(
        handle: Handle_2<
            InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>,
        >,
    ) -> Self {
        Self { handle: HandlePreLinkingSourceTextModule::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<UnionStringFunctionTemplateInfo, Handle<UnionStringFunctionTemplateInfo>> {
    #[inline(always)]
    pub unsafe fn from_handle_function_template_info(handle: Handle_2<FunctionTemplateInfo>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandle<Object, Handle<Object>> {
    #[inline(always)]
    pub unsafe fn is_identical_to_2<S: Copy>(self, other: Handle_2<S>) -> bool {
        self.handle.is_identical_to_handle_base(other.base)
    }
}

rt::leads!(DirectHandle<AbstractCode> => AbstractCode, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<AccessCheckInfo> => AccessCheckInfo, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<AccessorInfo> => AccessorInfo, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<AccessorPair> => AccessorPair, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<AllocationSite> => AllocationSite, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ArrayBoilerplateDescription> => ArrayBoilerplateDescription, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ArrayList> => ArrayList, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<AsyncGeneratorRequest> => AsyncGeneratorRequest, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<AtomRegExpData> => AtomRegExpData, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<BigInt> => BigInt, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<BigIntBase> => BigIntBase, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<BreakPoint> => BreakPoint, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<BreakPointInfo> => BreakPointInfo, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ByteArray> => ByteArray, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<BytecodeArray> => BytecodeArray, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<BytecodeWrapper> => BytecodeWrapper, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<CallSiteInfo> => CallSiteInfo, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<Cell> => Cell, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ClassBoilerplate> => ClassBoilerplate, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ClosureFeedbackCellArray> => ClosureFeedbackCellArray, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<Code> => Code, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<CodeWrapper> => CodeWrapper, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<CompilationCacheTable> => CompilationCacheTable, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ConsString> => ConsString, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<Context> => Context, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ContextCell> => ContextCell, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<CppGCManaged<WasmStreaming>> => CppGCManaged<WasmStreaming>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<DebugInfo> => DebugInfo, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<DebugScriptScopeInfo> => DebugScriptScopeInfo, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<DeoptimizationFrameTranslation> => DeoptimizationFrameTranslation, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<DeoptimizationLiteralArray> => DeoptimizationLiteralArray, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<DescriptorArray> => DescriptorArray, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<DictionaryTemplateInfo> => DictionaryTemplateInfo, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<DoubleStringCache> => DoubleStringCache, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<EmbedderDataArray> => EmbedderDataArray, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<EphemeronHashTable> => EphemeronHashTable, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ExposedTrustedObject> => ExposedTrustedObject, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ExtendedMap> => ExtendedMap, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ExternalOneByteString> => ExternalOneByteString, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ExternalString> => ExternalString, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ExternalTwoByteString> => ExternalTwoByteString, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<FeedbackCell> => FeedbackCell, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<FeedbackMetadata> => FeedbackMetadata, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<FeedbackVector> => FeedbackVector, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<FixedArray> => FixedArray, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<FixedArrayBase> => FixedArrayBase, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<FixedDoubleArray> => FixedDoubleArray, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<FixedInt32Array> => FixedInt32Array, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<FixedUInt32Array> => FixedUInt32Array, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<FixedUInt16Array> => FixedUInt16Array, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<FunctionTemplateInfo> => FunctionTemplateInfo, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<GlobalDictionary> => GlobalDictionary, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<HeapNumber> => HeapNumber, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<HeapObject> => HeapObject, |this| this.arrow().arrow_heap_object().arrow());

rt::leads!(DirectHandle<InstructionStream> => InstructionStream, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<InterceptorInfo> => InterceptorInfo, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<InternalizedString> => InternalizedString, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<IrRegExpData> => IrRegExpData, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSArray> => JSArray, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSArrayBuffer> => JSArrayBuffer, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSArrayBufferView> => JSArrayBufferView, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSArrayIterator> => JSArrayIterator, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSAsyncDisposableStack> => JSAsyncDisposableStack, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSAsyncFunctionObject> => JSAsyncFunctionObject, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSBoundFunction> => JSBoundFunction, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSCollator> => JSCollator, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSDataView> => JSDataView, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSDataViewOrRabGsabDataView> => JSDataViewOrRabGsabDataView, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSDate> => JSDate, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSDateTimeFormat> => JSDateTimeFormat, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSDeferredModuleNamespace> => JSDeferredModuleNamespace, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSDisplayNames> => JSDisplayNames, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSDisposableStackBase> => JSDisposableStackBase, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSDurationFormat> => JSDurationFormat, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSFinalizationRegistry> => JSFinalizationRegistry, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSFunction> => JSFunction, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSGeneratorObject> => JSGeneratorObject, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSGlobalObject> => JSGlobalObject, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSGlobalProxy> => JSGlobalProxy, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSInterceptorMap> => JSInterceptorMap, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSIteratorResult> => JSIteratorResult, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSListFormat> => JSListFormat, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSLocale> => JSLocale, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSMap> => JSMap, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSMapIterator> => JSMapIterator, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSMessageObject> => JSMessageObject, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSModuleNamespace> => JSModuleNamespace, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSNumberFormat> => JSNumberFormat, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSObject> => JSObject, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSPluralRules> => JSPluralRules, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSPrimitiveWrapper> => JSPrimitiveWrapper, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSPromise> => JSPromise, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSProxy> => JSProxy, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSRabGsabDataView> => JSRabGsabDataView, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSRawJson> => JSRawJson, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSReceiver> => JSReceiver, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSRegExp> => JSRegExp, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSRegExpResultIndices> => JSRegExpResultIndices, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSRelativeTimeFormat> => JSRelativeTimeFormat, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSSegmentIterator> => JSSegmentIterator, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSSegmenter> => JSSegmenter, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSSegments> => JSSegments, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSSet> => JSSet, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSSetIterator> => JSSetIterator, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSShadowRealm> => JSShadowRealm, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSSyncDisposableStack> => JSSyncDisposableStack, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSTemporalDuration> => JSTemporalDuration, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSTemporalInstant> => JSTemporalInstant, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSTemporalPlainDate> => JSTemporalPlainDate, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSTemporalPlainDateTime> => JSTemporalPlainDateTime, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSTemporalPlainMonthDay> => JSTemporalPlainMonthDay, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSTemporalPlainTime> => JSTemporalPlainTime, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSTemporalPlainYearMonth> => JSTemporalPlainYearMonth, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSTemporalZonedDateTime> => JSTemporalZonedDateTime, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSTypedArray> => JSTypedArray, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSV8BreakIterator> => JSV8BreakIterator, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSWeakCollection> => JSWeakCollection, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSWeakRef> => JSWeakRef, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<JSWrappedFunction> => JSWrappedFunction, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<LoadHandler> => LoadHandler, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<Managed<DateIntervalFormat>> => Managed<DateIntervalFormat>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<Map> => Map, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<MegaDomHandler> => MegaDomHandler, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<InState<Module, { ModuleStatus::Evaluated as i32 }>> => InState<Module, { ModuleStatus::Evaluated as i32 }>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<InState<Module, { ModuleStatus::EvaluatedError as i32 }>> => InState<Module, { ModuleStatus::EvaluatedError as i32 }>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<InState<Module, { ModuleStatus::EvaluatingAsync as i32 }>> => InState<Module, { ModuleStatus::EvaluatingAsync as i32 }>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<InState2<Module, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>> => InState2<Module, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<InState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>> => InState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<InState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>> => InState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<InState2<SourceTextModule, { ModuleStatus::Evaluating as i32 }, { ModuleStatus::EvaluatingAsync as i32 }>> => InState2<SourceTextModule, { ModuleStatus::Evaluating as i32 }, { ModuleStatus::EvaluatingAsync as i32 }>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>> => InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>> => InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>> => InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<InState2<SourceTextModule, { ModuleStatus::Linked as i32 }, { ModuleStatus::Evaluated as i32 }>> => InState2<SourceTextModule, { ModuleStatus::Linked as i32 }, { ModuleStatus::Evaluated as i32 }>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>> => InState<SourceTextModule, { ModuleStatus::Linking as i32 }>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandleSourceTextModulePreLinking => InState_2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }, { ModuleStatus::Linked as i32 }>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>> => InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<InState<SourceTextModule, { ModuleStatus::PreLinking as i32 }>> => InState<SourceTextModule, { ModuleStatus::PreLinking as i32 }>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<InState<SyntheticModule, { ModuleStatus::Evaluated as i32 }>> => InState<SyntheticModule, { ModuleStatus::Evaluated as i32 }>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<InState<SyntheticModule, { ModuleStatus::Evaluating as i32 }>> => InState<SyntheticModule, { ModuleStatus::Evaluating as i32 }>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<InState<SyntheticModule, { ModuleStatus::Linked as i32 }>> => InState<SyntheticModule, { ModuleStatus::Linked as i32 }>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandleSyntheticModule => InState_2<SyntheticModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }, { ModuleStatus::Linked as i32 }>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<InState<SyntheticModule, { ModuleStatus::PreLinking as i32 }>> => InState<SyntheticModule, { ModuleStatus::PreLinking as i32 }>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<Module> => Module, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ModuleRequest> => ModuleRequest, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<Name> => Name, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<NameDictionary> => NameDictionary, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<NameToIndexHashTable> => NameToIndexHashTable, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<NativeContext> => NativeContext, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<NormalizedMapCache> => NormalizedMapCache, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<NumberDictionary> => NumberDictionary, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ObjectBoilerplateDescription> => ObjectBoilerplateDescription, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ObjectHashSet> => ObjectHashSet, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ObjectHashTable> => ObjectHashTable, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ObjectTemplateInfo> => ObjectTemplateInfo, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ObjectTwoHashTable> => ObjectTwoHashTable, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<Oddball> => Oddball, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<OnHeapBasicBlockProfilerData> => OnHeapBasicBlockProfilerData, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<OrderedHashMap> => OrderedHashMap, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<OrderedHashSet> => OrderedHashSet, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<OrderedNameDictionary> => OrderedNameDictionary, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<PodArray<pair<i32, i32>>> => PodArray<pair<i32, i32>>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<PromiseCapability> => PromiseCapability, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<PromiseFulfillReactionJobTask> => PromiseFulfillReactionJobTask, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<PromiseReaction> => PromiseReaction, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<PromiseReactionJobTask> => PromiseReactionJobTask, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<PromiseRejectReactionJobTask> => PromiseRejectReactionJobTask, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<PromiseResolveThenableJobTask> => PromiseResolveThenableJobTask, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<PropertyArray> => PropertyArray, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<PropertyCell> => PropertyCell, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<PropertyDescriptorObject> => PropertyDescriptorObject, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ProtectedFixedArray> => ProtectedFixedArray, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ProtectedWeakFixedArray> => ProtectedWeakFixedArray, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<PrototypeInfo> => PrototypeInfo, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<RegExpData> => RegExpData, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<RegExpDataWrapper> => RegExpDataWrapper, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<RegExpMatchInfo> => RegExpMatchInfo, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<RegisteredSymbolTable> => RegisteredSymbolTable, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ScopeInfo> => ScopeInfo, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<Script> => Script, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ScriptContextTable> => ScriptContextTable, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ScriptOrModule> => ScriptOrModule, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<SeqOneByteString> => SeqOneByteString, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<SeqTwoByteString> => SeqTwoByteString, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<SharedFunctionInfo> => SharedFunctionInfo, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<SimpleNameDictionary> => SimpleNameDictionary, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<SimpleNumberDictionary> => SimpleNumberDictionary, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<SlicedString> => SlicedString, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<SloppyArgumentsElements> => SloppyArgumentsElements, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<SmallOrderedHashMap> => SmallOrderedHashMap, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<SmallOrderedHashSet> => SmallOrderedHashSet, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<SmallOrderedNameDictionary> => SmallOrderedNameDictionary, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<SmiStringCache> => SmiStringCache, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<SourceTextModule> => SourceTextModule, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<SourceTextModuleInfo> => SourceTextModuleInfo, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<SourceTextModuleInfoEntry> => SourceTextModuleInfoEntry, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<StackFrameInfo> => StackFrameInfo, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<StackTraceInfo> => StackTraceInfo, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<StoreHandler> => StoreHandler, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<String> => String, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<StringSet> => StringSet, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<SwissNameDictionary> => SwissNameDictionary, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<Symbol> => Symbol, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<SyntheticModule> => SyntheticModule, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<TemplateInfo> => TemplateInfo, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<TemplateInfoWithProperties> => TemplateInfoWithProperties, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<TemplateObjectDescription> => TemplateObjectDescription, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<ThinString> => ThinString, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<TransitionArray> => TransitionArray, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<TrustedByteArray> => TrustedByteArray, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<TrustedFixedAddressArray> => TrustedFixedAddressArray, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<TrustedFixedArray> => TrustedFixedArray, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<TrustedPodArray<InliningPosition>> => TrustedPodArray<InliningPosition>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<Tuple2> => Tuple2, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<UncompiledData> => UncompiledData, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<UncompiledDataWithPreparseDataAndJob> => UncompiledDataWithPreparseDataAndJob, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<UncompiledDataWithoutPreparseDataWithJob> => UncompiledDataWithoutPreparseDataWithJob, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmArray> => WasmArray, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmCapiFunction> => WasmCapiFunction, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmCapiFunctionData> => WasmCapiFunctionData, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmContinuationObject> => WasmContinuationObject, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmCustomMap> => WasmCustomMap, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmCustomMapWrapper> => WasmCustomMapWrapper, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmDispatchTable> => WasmDispatchTable, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmExportedFunction> => WasmExportedFunction, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmExportedFunctionData> => WasmExportedFunctionData, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmFuncRef> => WasmFuncRef, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmGlobalObject> => WasmGlobalObject, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmImportData> => WasmImportData, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmInstanceObject> => WasmInstanceObject, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmInternalFunction> => WasmInternalFunction, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmMemoryObject> => WasmMemoryObject, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmModuleObject> => WasmModuleObject, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmObject> => WasmObject, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmStackObject> => WasmStackObject, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmStruct> => WasmStruct, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmSuspenderObject> => WasmSuspenderObject, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmSuspendingObject> => WasmSuspendingObject, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmTableObject> => WasmTableObject, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmTagObject> => WasmTagObject, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmTrustedInstanceData> => WasmTrustedInstanceData, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WasmValueObject> => WasmValueObject, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WeakArrayList> => WeakArrayList, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WeakCell> => WeakCell, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WeakFixedArray> => WeakFixedArray, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandle<WeakHomomorphicFixedArray> => WeakHomomorphicFixedArray, |this| this.arrow().arrow().arrow());

pub trait Null: Sized {
    unsafe fn null() -> Self;
}

impl<T: Copy, U: Copy> v8_maybe::New for DirectHandle<T, U>
where
    U: v8_maybe::New,
{
    #[inline(always)]
    unsafe fn new() -> Self { DirectHandle::<T, U>::new() }
}

impl<T: Copy> NewWithObject<Tagged<T>, Isolate> for DirectHandle<T, Handle_2<T>> {
    #[inline(always)]
    unsafe fn new(object: Tagged<T>, isolate: Ptr<Isolate>) -> Self {
        DirectHandle::<T, Handle_2<T>>::with_object(object, isolate)
    }
}

rt::forward!(DirectHandle<FieldType> as NewWithObject<Tagged<FieldType, TaggedObject>, Isolate>: new(object: Tagged<FieldType, TaggedObject>, isolate: Ptr<Isolate>) -> Self = Self::with_object_field_type);
rt::forward!(DirectHandle<HeapObject> as NewWithObject<TaggedHeapObject, Isolate>: new(object: TaggedHeapObject, isolate: Ptr<Isolate>) -> Self = Self::with_object_heap_object);
rt::forward!(DirectHandle<Object, Handle<Object>> as NewWithObject<TaggedObject, Isolate>: new(object: TaggedObject, isolate: Ptr<Isolate>) -> Self = Self::with_object_object);
#[cfg(feature = "unittests")]
rt::forward!(DirectHandleFixedArray as NewWithObject<TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>>, Isolate>: new(object: TaggedReadOnly<ReadOnly<FixedArray>, Tagged<FixedArray>>, isolate: Ptr<Isolate>) -> Self = Self::with_object_fixed_array);
#[cfg(feature = "unittests")]
rt::forward!(DirectHandleInternalizedString as NewWithObject<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>, Isolate>: new(object: TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>, isolate: Ptr<Isolate>) -> Self = Self::with_object_internalized_string);
rt::forward!(DirectHandleNull as NewWithObject<TaggedReadOnly<ReadOnly<oddball::Null>, Tagged<oddball::Null>>, Isolate>: new(object: TaggedReadOnly<ReadOnly<oddball::Null>, Tagged<oddball::Null>>, isolate: Ptr<Isolate>) -> Self = Self::with_object_null);
rt::forward!(DirectHandleUndefinedReadOnly as NewWithObject<TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>, Isolate>: new(object: TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>, isolate: Ptr<Isolate>) -> Self = Self::with_object_undefined);
rt::forward!(DirectHandle<Smi, Handle<Smi>> as NewWithObject<TaggedSmi, Isolate>: new(object: TaggedSmi, isolate: Ptr<Isolate>) -> Self = Self::with_object_smi);

impl<T: Copy> NewWithObject<TaggedUnion<T>, Isolate> for DirectHandle<T, Handle<T>> {
    #[inline(always)]
    unsafe fn new(object: TaggedUnion<T>, isolate: Ptr<Isolate>) -> Self {
        DirectHandle::<T, Handle<T>>::with_object_tagged(object, isolate)
    }
}

impl<T: Copy> NewWithObject<TaggedUnion<T, TaggedObject>, Isolate> for DirectHandle<T, Handle<T>> {
    #[inline(always)]
    unsafe fn new(object: TaggedUnion<T, TaggedObject>, isolate: Ptr<Isolate>) -> Self {
        DirectHandle::<T, Handle<T>>::with_object(object, isolate)
    }
}

impl<V: Copy, T: Copy, U: Copy> NewWithObject<V, LocalIsolate> for DirectHandle<T, U>
where
    U: small_vector::NewWithObject<V, Ptr<LocalIsolate>>,
{
    #[inline(always)]
    unsafe fn new(object: V, isolate: Ptr<LocalIsolate>) -> Self {
        DirectHandle::<T, U>::with_object_local_isolate::<V>(object, isolate)
    }
}

pub trait New: Sized {
    unsafe fn new(handle: Handle<ReadOnly<Undefined>>) -> Self;
}

impl<U: Copy, T: Copy> small_vector::New<U, T> for DirectHandle<T, U> {
    #[inline(always)]
    unsafe fn new(handle: U) -> Self { DirectHandle::<T, U>::from_handle(handle) }
}

impl<T: Copy> Deref<Tagged<T>> for DirectHandle<T, Handle_2<T>> {
    #[inline(always)]
    unsafe fn deref(&self) -> Tagged<T> { DirectHandle::<T, Handle_2<T>>::deref(*self) }
}

rt::forward!(DirectHandle<HeapObject> as Deref<TaggedHeapObject>: deref(self) -> TaggedHeapObject = Self::deref_heap_object);
rt::forward!(DirectHandle<Object, Handle<Object>> as Deref<TaggedObject>: deref(self) -> TaggedObject = Self::deref_object);

impl<T: Copy> Deref<TaggedUnion<T>> for DirectHandle<T, Handle<T>> {
    #[inline(always)]
    unsafe fn deref(&self) -> TaggedUnion<T> { DirectHandle::<T, Handle<T>>::deref_2(*self) }
}

impl<T: Copy> Deref<TaggedUnion<T, TaggedObject>> for DirectHandle<T, Handle<T>> {
    #[inline(always)]
    unsafe fn deref(&self) -> TaggedUnion<T, TaggedObject> { DirectHandle::<T, Handle<T>>::deref(*self) }
}

#[inline(always)]
pub unsafe fn indirect_handle<T: Copy, U: Copy>(handle: DirectHandle<T, U>) -> U { handle.handle }

#[inline(always)]
pub unsafe fn indirect_handle_with_isolate<T: Copy, U: Copy>(handle: DirectHandle<T, U>, isolate: Ptr<Isolate>) -> U {
    handle.handle
}

impl<U: Copy, T: Copy> IndirectHandle<Isolate, U> for DirectHandle<T, U> {
    #[inline(always)]
    unsafe fn indirect_handle(handle: Self, isolate: Ptr<Isolate>) -> U {
        indirect_handle_with_isolate::<T, U>(handle, isolate)
    }
}

#[inline(always)]
pub unsafe fn indirect_handle_with_isolate_local_isolate<T: Copy>(
    handle: DirectHandle<T>,
    isolate: Ptr<LocalIsolate>,
) -> Handle_2<T> {
    handle.handle
}

impl<T: Copy> IndirectHandle<LocalIsolate, Handle_2<T>> for DirectHandle<T> {
    #[inline(always)]
    unsafe fn indirect_handle(handle: Self, isolate: Ptr<LocalIsolate>) -> Handle_2<T> {
        indirect_handle_with_isolate_local_isolate::<T>(handle, isolate)
    }
}

/// A variant of DirectHandle that is suitable for off-stack allocation.
/// Used internally by DirectHandleVector<T>. Not to be used directly!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleUnchecked<T, U = Handle_2<T>> {
    pub base: DirectHandle<T, U>,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy, U: Copy] DirectHandleUnchecked<T, U>, base: DirectHandle<T, U>);

impl<T: Copy, U: Copy> DirectHandleUnchecked<T, U> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        U: v8_maybe::New,
    {
        Self { base: DirectHandle::<T, U>::with_do_not_check(StackAllocated::DO_NOT_CHECK), _of: PhantomData }
    }

    /// Implicit conversion from handles.
    /// NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn from_direct_handle(other: DirectHandle<T, U>) -> Self {
        Self { base: DirectHandle::with_other(other, StackAllocated::DO_NOT_CHECK), _of: PhantomData }
    }
}

impl<T: Copy, U: Copy> v8_maybe::New for DirectHandleUnchecked<T, U>
where
    U: v8_maybe::New,
{
    #[inline(always)]
    unsafe fn new() -> Self { DirectHandleUnchecked::<T, U>::new() }
}

impl<T: Copy, U: Copy> NewWithOther<DirectHandle<T, U>> for DirectHandleUnchecked<T, U> {
    #[inline(always)]
    unsafe fn new(other: DirectHandle<T, U>) -> Self { DirectHandleUnchecked::<T, U>::from_direct_handle(other) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleVector<T, U = Handle_2<T>> {
    pub backing: vector<DirectHandleUnchecked<T, U>, allocator<DirectHandleUnchecked<T, U>>>,
    pub _of: PhantomData<T>,
}

impl<T: Copy, U: Copy> DirectHandleVector<T, U> {
    #[inline]
    pub unsafe fn destroy(&self) { self.backing.destroy(); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self { backing: vector::new(), _of: PhantomData } }

    #[inline]
    pub unsafe fn new_isolate(isolate: Ptr<Isolate>, n: usize) -> Self
    where
        VectorConstructTransaction<
            DirectHandleUnchecked<T, U>,
            allocator<DirectHandleUnchecked<T, U>>,
            vector<DirectHandleUnchecked<T, U>, allocator<DirectHandleUnchecked<T, U>>>,
        >: rt::Destroy,
        U: v8_maybe::New,
    {
        Self {
            backing: vector::<DirectHandleUnchecked<T, U>, allocator<DirectHandleUnchecked<T, U>>>::with_n(n),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn begin(&self) -> WrappedIterator<__wrap_iter<Ptr<DirectHandleUnchecked<T, U>>>, DirectHandle<T, U>> {
        WrappedIterator::new(self.backing.begin_mut())
    }

    #[inline]
    pub unsafe fn end(&self) -> WrappedIterator<__wrap_iter<Ptr<DirectHandleUnchecked<T, U>>>, DirectHandle<T, U>> {
        WrappedIterator::new(self.backing.end_mut())
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.backing.size() }

    #[inline]
    pub unsafe fn reserve(&self, n: usize)
    where
        __split_buffer<DirectHandleUnchecked<T, U>>: rt::Destroy,
    {
        self.backing.reserve(n);
    }

    #[inline]
    pub unsafe fn index_mut(&self, n: usize) -> Ptr<DirectHandle<T, U>> { self.backing.index_mut(n).cast() }

    #[inline]
    pub unsafe fn data_mut(&self) -> Ptr<DirectHandle<T, U>> { self.backing.data_mut().cast() }

    #[inline]
    pub unsafe fn push_back(&self, x: DirectHandle<T, U>)
    where
        __split_buffer<DirectHandleUnchecked<T, U>>: rt::Destroy,
    {
        self.backing.push_back_move(DirectHandleUnchecked::from_direct_handle(x));
    }

    #[inline]
    pub unsafe fn emplace_back<V: Copy>(&self, args: V, args_2: Ptr<Isolate>)
    where
        __split_buffer<DirectHandleUnchecked<T, U>>: rt::Destroy,
        DirectHandle<T, U>: NewWithObject<V, Isolate>,
    {
        self.backing.push_back_move(DirectHandleUnchecked::from_direct_handle(<DirectHandle<T, U> as NewWithObject<
            V,
            Isolate,
        >>::new(args, args_2)));
    }

    #[inline]
    pub unsafe fn resize(&self, n: usize)
    where
        VectorConstructTransaction<
            DirectHandleUnchecked<T, U>,
            allocator<DirectHandleUnchecked<T, U>>,
            vector<DirectHandleUnchecked<T, U>, allocator<DirectHandleUnchecked<T, U>>>,
        >: rt::Destroy,
        SplitBufferConstructTransaction<
            DirectHandleUnchecked<T, U>,
            allocator<DirectHandleUnchecked<T, U>>,
            __split_buffer<DirectHandleUnchecked<T, U>>,
        >: rt::Destroy,
        __split_buffer<DirectHandleUnchecked<T, U>>: rt::Destroy,
        U: v8_maybe::New,
    {
        self.backing.resize(n);
    }
}

impl DirectHandleVector<AccessorPair> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { backing: VectorAccessorPairDirectHandleUnchecked::new_move(other.backing.p()), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.backing.assign_move(other.backing.p());
        self.p()
    }
}

impl<T: Copy> DirectHandleVector<T> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self
    where
        VectorConstructTransaction<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
            vector<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
        >: rt::Destroy,
    {
        Self { backing: vector::new_copy(other.backing.p()), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_local_isolate(isolate: Ptr<LocalIsolate>) -> Self {
        Self { backing: vector::new(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<DirectHandle<T>> { self.backing.data().cast() }
}

impl<T: Copy> NewWithZone<Ptr<DirectHandleVector<T>>, false, (), (), (), false> for DirectHandleVector<T>
where
    VectorConstructTransaction<
        DirectHandleUnchecked<T>,
        allocator<DirectHandleUnchecked<T>>,
        vector<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn new(other: Ptr<DirectHandleVector<T>>) -> Self { <DirectHandleVector<T>>::new_copy(other) }
}

impl DirectHandleVector<JSPromise> {
    #[inline]
    pub unsafe fn index(&self, n: usize) -> Ptr<DirectHandle<JSPromise>> { self.backing.index(n).cast() }
}

impl DirectHandleVector<InternalizedString> {
    #[inline]
    pub unsafe fn emplace_back_internalized_string(&self, args: DirectHandle<InternalizedString>) {
        self.backing.push_back_move(DirectHandleUnchecked::from_direct_handle(args));
    }
}

impl<T: Copy, U: Copy> rt::Destroy for DirectHandleVector<T, U> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DirectHandleVector<T, U>) { DirectHandleVector::<T, U>::destroy(&*this) }
}

impl<T: Copy, U: Copy> small_vector::New<Ptr<Isolate>, Isolate> for DirectHandleVector<T, U> {
    #[inline(always)]
    unsafe fn new(isolate: Ptr<Isolate>) -> Self { DirectHandleVector::<T, U>::new(isolate) }
}

impl<T: Copy> small_vector::New<Ptr<LocalIsolate>, LocalIsolate> for DirectHandleVector<T> {
    #[inline(always)]
    unsafe fn new(isolate: Ptr<LocalIsolate>) -> Self { <DirectHandleVector<T>>::from_local_isolate(isolate) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleSmallVector<T, const SIZE: usize, U = Handle_2<T>> {
    pub backing: SmallVector<DirectHandleUnchecked<T, U>, SIZE>,
    pub _of: PhantomData<T>,
}

impl<T: Copy, const SIZE: usize, U: Copy> DirectHandleSmallVector<T, SIZE, U> {
    #[inline]
    pub unsafe fn destroy(&self) { self.backing.destroy(); }

    #[inline]
    pub unsafe fn construct<IsolateT: Copy>(&self, isolate: Ptr<IsolateT>)
    where
        SmallVector<DirectHandleUnchecked<T, U>, SIZE>: Construct_2,
    {
        self.m().backing = rt::zeroed::<SmallVector<DirectHandleUnchecked<T, U>, SIZE>>();
        <SmallVector<DirectHandleUnchecked<T, U>, SIZE> as Construct_2>::construct(&self.backing);
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<DirectHandle<T, U>> { self.backing.data_mut().cast() }

    #[inline]
    pub unsafe fn begin(&self) -> WrappedIterator<Ptr<DirectHandleUnchecked<T, U>>, DirectHandle<T, U>> {
        WrappedIterator::new(self.backing.begin_mut())
    }

    #[inline]
    pub unsafe fn end(&self) -> WrappedIterator<Ptr<DirectHandleUnchecked<T, U>>, DirectHandle<T, U>> {
        WrappedIterator::new(self.backing.end_mut())
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.backing.size() }

    #[inline]
    pub unsafe fn index_mut(&self, n: usize) -> Ptr<DirectHandle<T, U>> { self.backing.index_mut(n).cast() }

    #[inline]
    pub unsafe fn push_back(&self, x: DirectHandle<T, U>) {
        self.backing.push_back(DirectHandleUnchecked::from_direct_handle(x));
    }

    #[inline]
    pub unsafe fn reserve(&self, n: usize) { self.backing.reserve(n); }
}

pub type MapHandles = DirectHandleSmallVector<Map, 4>;

impl MapHandles {
    #[inline]
    pub unsafe fn empty(&self) -> bool { self.backing.empty() }
}

impl<T: Copy, U: Copy> DirectHandleSmallVector<T, 4, U> {
    #[inline]
    pub unsafe fn index(&self, n: usize) -> Ptr<DirectHandle<T, U>> { self.backing.index(n).cast() }
}

impl<T: Copy, U: Copy> DirectHandleSmallVector<T, 8, U> {
    #[inline]
    pub unsafe fn emplace_back<Args0: Copy>(&self, args: Ptr<DirectHandle<T, U>>) {
        self.backing.emplace_back_4::<Args0, _>(args);
    }
}

impl DirectHandleSmallVector<Object, 8, Handle<Object>> {
    #[inline]
    pub unsafe fn emplace_back_string(&self, args: Ptr<DirectHandle<String>>) {
        self.backing.emplace_back_object(args);
    }
}

impl<T: Copy, const SIZE: usize, U: Copy> rt::Destroy for DirectHandleSmallVector<T, SIZE, U> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DirectHandleSmallVector<T, SIZE, U>) {
        DirectHandleSmallVector::<T, SIZE, U>::destroy(&*this)
    }
}

#[inline(always)]
pub unsafe fn direct_handle<T_2: Copy, T: Copy>(handle: T) -> DirectHandle<T_2, T> { DirectHandle::from_handle(handle) }

impl HandleBase {
    #[inline(always)]
    pub unsafe fn with_object(object: usize, isolate: Ptr<Isolate>) -> Self {
        Self { location: HandleScope::create_handle(isolate, object) }
    }

    #[inline(always)]
    pub unsafe fn with_object_local_isolate(object: usize, isolate: Ptr<LocalIsolate>) -> Self {
        Self { location: LocalHandleScope::get_handle(isolate.heap_mut(), object) }
    }

    #[inline(always)]
    pub unsafe fn with_object_and_local_heap(object: usize, local_heap: Ptr<LocalHeap>) -> Self {
        Self { location: LocalHandleScope::get_handle(local_heap, object) }
    }

    /// Check if this handle refers to the exact same object as the other handle.
    #[inline(always)]
    pub unsafe fn is_identical_to_handle_base(self, that: Self) -> bool {
        if self.location == that.location {
            return true;
        }
        if self.location.is_null() || that.location.is_null() {
            return false;
        }
        TaggedObject::with_usize(*self.location).eq(TaggedObject::with_usize(*that.location).base)
    }
}

#[inline]
pub unsafe fn is_heap_object<T: Copy, U: Copy>(value: Handle_2<HeapObject>) -> bool
where
    U: AllowFrom<TaggedHeapObject, ()>,
{
    casting::is::<HeapObject, _, CastTraitsImpl<T>, U, (), _, U, (), _, _, _, _>(value.deref_heap_object())
}

#[inline]
pub unsafe fn is<T: Copy, U: Copy, V: Copy>(value: Handle_2<U>) -> bool
where
    V: AllowFrom<TaggedHeapObject, ()>,
{
    is_2::<T, _, _, V, ()>(value.deref())
}

#[inline]
pub unsafe fn is_object<T: Copy, U: Copy>(value: Handle<Object>) -> bool
where
    T: casting::AllowFrom<TaggedObject, Object, U, (), false, (), (), (), ()>,
{
    casting::is::<Object, _, T, U, (), false, U, (), (), (), (), ()>(value.deref_object())
}

#[inline]
pub unsafe fn is_js_any<T: Copy, U: Copy>(value: Handle<JSAny>) -> bool
where
    U: AllowFrom<TaggedObject, ()>,
{
    is_union_tagged::<T, _, _, U, ()>(value.deref())
}

#[inline]
pub unsafe fn is_in_state<T: Copy, U: Copy>(value: Handle_2<U>) -> bool
where
    CastTraitsInState<T>: AllowFromModule<U>,
{
    casting::is_in_state::<T, _>(value.deref())
}

#[inline]
pub unsafe fn unchecked_cast<From: Copy, T: Copy>(value: Handle_2<From>) -> T
where
    T: builtins_utils::New,
{
    <T as builtins_utils::New>::new(value.base.location())
}

#[inline]
pub unsafe fn unchecked_cast_2<From: Copy, T: Copy>(value: Handle<From>) -> T
where
    T: builtins_utils::New,
{
    <T as builtins_utils::New>::new(value.location())
}

impl<T: Copy, U: Copy, From: Copy> UncheckedCast<T, U, From> for Handle_2<From>
where
    T: builtins_utils::New,
{
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> T { unchecked_cast::<From, T>(value) }
}

impl<T: Copy, U: Copy, From: Copy> UncheckedCast<T, U, From> for Handle<From>
where
    T: builtins_utils::New,
{
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> T { unchecked_cast_2::<From, T>(value) }
}

impl<T: Copy> Handle<ReadOnly<T>> {
    #[inline(always)]
    pub unsafe fn with_object_read_only(object: TaggedReadOnly<ReadOnly<T>, Tagged<T>>, isolate: Ptr<Isolate>) -> Self {
        Self { base: HandleBase::with_object(object.base.base.base.ptr(), isolate), _of: PhantomData }
    }
}

impl<T: Copy> small_vector::NewWithObject<Tagged<T>, Ptr<Isolate>> for Handle_2<T> {
    #[inline(always)]
    unsafe fn new(object: Tagged<T>, isolate: Ptr<Isolate>) -> Self { Handle_2::<T>::with_object(object, isolate) }
}

rt::forward!(Handle_2<HeapObject> as small_vector::NewWithObject<TaggedHeapObject, Ptr<Isolate>>: new(object: TaggedHeapObject, isolate: Ptr<Isolate>) -> Self = Self::with_object_heap_object);
rt::forward!(Handle<Object> as small_vector::NewWithObject<TaggedObject, Ptr<Isolate>>: new(object: TaggedObject, isolate: Ptr<Isolate>) -> Self = Self::with_object_object);

impl<T: Copy> small_vector::NewWithObject<TaggedReadOnly<ReadOnly<T>, Tagged<T>>, Ptr<Isolate>>
    for Handle<ReadOnly<T>>
{
    #[inline(always)]
    unsafe fn new(object: TaggedReadOnly<ReadOnly<T>, Tagged<T>>, isolate: Ptr<Isolate>) -> Self {
        Handle::<ReadOnly<T>>::with_object_read_only(object, isolate)
    }
}

rt::forward!(Handle<Smi> as small_vector::NewWithObject<TaggedSmi, Ptr<Isolate>>: new(object: TaggedSmi, isolate: Ptr<Isolate>) -> Self = Self::with_object_smi);

impl<T: Copy> small_vector::NewWithObject<TaggedUnion<T>, Ptr<Isolate>> for Handle<T> {
    #[inline(always)]
    unsafe fn new(object: TaggedUnion<T>, isolate: Ptr<Isolate>) -> Self {
        Handle::<T>::with_object_tagged(object, isolate)
    }
}

impl<T: Copy> small_vector::NewWithObject<TaggedUnion<T, TaggedObject>, Ptr<Isolate>> for Handle<T> {
    #[inline(always)]
    unsafe fn new(object: TaggedUnion<T, TaggedObject>, isolate: Ptr<Isolate>) -> Self {
        Handle::<T>::with_object(object, isolate)
    }
}

impl Handle<ReadOnly<Undefined>> {
    #[inline(always)]
    pub unsafe fn with_object_local_isolate(
        object: TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>,
        isolate: Ptr<LocalIsolate>,
    ) -> Self {
        Self { base: HandleBase::with_object_local_isolate(object.base.base.base.ptr(), isolate), _of: PhantomData }
    }
}

impl<T: Copy> small_vector::NewWithObject<Tagged<T>, Ptr<LocalIsolate>> for Handle_2<T> {
    #[inline(always)]
    unsafe fn new(object: Tagged<T>, isolate: Ptr<LocalIsolate>) -> Self {
        Handle_2::<T>::with_object_local_isolate(object, isolate)
    }
}

rt::forward!(Handle_2<HeapObject> as small_vector::NewWithObject<TaggedHeapObject, Ptr<LocalIsolate>>: new(object: TaggedHeapObject, isolate: Ptr<LocalIsolate>) -> Self = Self::with_object_local_isolate_heap_object);
rt::forward!(Handle<Object> as small_vector::NewWithObject<TaggedObject, Ptr<LocalIsolate>>: new(object: TaggedObject, isolate: Ptr<LocalIsolate>) -> Self = Self::with_object_local_isolate);
rt::forward!(Handle<ReadOnly<Undefined>> as small_vector::NewWithObject<TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>, Ptr<LocalIsolate>>: new(object: TaggedReadOnly<ReadOnly<Undefined>, Tagged<Undefined>>, isolate: Ptr<LocalIsolate>) -> Self = Self::with_object_local_isolate);
rt::forward!(Handle<Smi> as small_vector::NewWithObject<TaggedSmi, Ptr<LocalIsolate>>: new(object: TaggedSmi, isolate: Ptr<LocalIsolate>) -> Self = Self::with_object_local_isolate);

impl<T: Copy> small_vector::NewWithObject<Tagged<T>, Ptr<LocalHeap>> for Handle_2<T> {
    #[inline(always)]
    unsafe fn new(object: Tagged<T>, local_heap: Ptr<LocalHeap>) -> Self {
        Handle_2::<T>::with_object_and_local_heap(object, local_heap)
    }
}

rt::forward!(Handle_2<HeapObject> as small_vector::NewWithObject<TaggedHeapObject, Ptr<LocalHeap>>: new(object: TaggedHeapObject, local_heap: Ptr<LocalHeap>) -> Self = Self::with_object_and_local_heap_heap_object);
rt::forward!(Handle<Object> as small_vector::NewWithObject<TaggedObject, Ptr<LocalHeap>>: new(object: TaggedObject, local_heap: Ptr<LocalHeap>) -> Self = Self::with_object_and_local_heap);
#[cfg(feature = "unittests")]
rt::forward!(Handle<Smi> as small_vector::NewWithObject<TaggedSmi, Ptr<LocalHeap>>: new(object: TaggedSmi, local_heap: Ptr<LocalHeap>) -> Self = Self::with_object_and_local_heap);

#[inline(always)]
pub unsafe fn handle<T: Copy, U: Copy>(object: T, isolate: Ptr<Isolate>) -> U
where
    U: small_vector::NewWithObject<T, Ptr<Isolate>>,
{
    <U as small_vector::NewWithObject<T, Ptr<Isolate>>>::new(object, isolate)
}

impl<U: Copy, T: Copy, T_2: Copy> factory_base::Handle<Isolate, U, T> for T_2
where
    U: small_vector::NewWithObject<Self, Ptr<Isolate>>,
{
    #[inline(always)]
    unsafe fn handle(object: Self, isolate: Ptr<Isolate>) -> U { handle::<T_2, U>(object, isolate) }
}

#[inline(always)]
pub unsafe fn handle_local_isolate<T: Copy, U: Copy>(object: T, isolate: Ptr<LocalIsolate>) -> U
where
    U: small_vector::NewWithObject<T, Ptr<LocalIsolate>>,
{
    <U as small_vector::NewWithObject<T, Ptr<LocalIsolate>>>::new(object, isolate)
}

impl<U: Copy, T: Copy, T_2: Copy> factory_base::Handle<LocalIsolate, U, T> for T_2
where
    U: small_vector::NewWithObject<Self, Ptr<LocalIsolate>>,
{
    #[inline(always)]
    unsafe fn handle(object: Self, isolate: Ptr<LocalIsolate>) -> U { handle_local_isolate::<T_2, U>(object, isolate) }
}

#[inline(always)]
pub unsafe fn handle_local_heap<T: Copy, U: Copy>(object: T, local_heap: Ptr<LocalHeap>) -> U
where
    U: small_vector::NewWithObject<T, Ptr<LocalHeap>>,
{
    <U as small_vector::NewWithObject<T, Ptr<LocalHeap>>>::new(object, local_heap)
}

#[inline(always)]
pub unsafe fn handle_ptr<T: Copy>(object: Ptr<T>, isolate: Ptr<Isolate>) -> Handle_2<T> {
    handle(Tagged::from_ptr(object), isolate)
}

impl<T: Copy> HandleCoverageInfo<Isolate, T> for Ptr<T> {
    #[inline(always)]
    unsafe fn handle(object: Self, isolate: Ptr<Isolate>) -> Handle_2<T> { handle_ptr::<T>(object, isolate) }
}

#[inline(always)]
pub unsafe fn handle_ptr_local_isolate<T: Copy>(object: Ptr<T>, isolate: Ptr<LocalIsolate>) -> Handle_2<T> {
    handle_local_isolate(Tagged::from_ptr(object), isolate)
}

impl<T: Copy> HandleCoverageInfo<LocalIsolate, T> for Ptr<T> {
    #[inline(always)]
    unsafe fn handle(object: Self, isolate: Ptr<LocalIsolate>) -> Handle_2<T> {
        handle_ptr_local_isolate::<T>(object, isolate)
    }
}

#[inline]
pub unsafe fn print_code(os: Ptr<ostream>, handle: Handle_2<Code>) -> Ptr<ostream> {
    print_brief(os, Ptr::to(&mut Brief::new(handle.deref().base.base)))
}

#[inline]
pub unsafe fn print_feedback_cell(os: Ptr<ostream>, handle: Handle_2<FeedbackCell>) -> Ptr<ostream> {
    print_brief(os, Ptr::to(&mut Brief::new(handle.deref().base.base)))
}

#[inline]
pub unsafe fn print_function_template_info(os: Ptr<ostream>, handle: Handle_2<FunctionTemplateInfo>) -> Ptr<ostream> {
    print_brief(os, Ptr::to(&mut Brief::new(handle.deref().base.base)))
}

#[inline]
pub unsafe fn print_heap_object(os: Ptr<ostream>, handle: Handle_2<HeapObject>) -> Ptr<ostream> {
    print_brief(os, Ptr::to(&mut Brief::new(handle.deref_heap_object().base)))
}

#[inline]
pub unsafe fn print_js_object(os: Ptr<ostream>, handle: Handle_2<JSObject>) -> Ptr<ostream> {
    print_brief(os, Ptr::to(&mut Brief::new(handle.deref().base.base)))
}

#[inline]
pub unsafe fn print_map(os: Ptr<ostream>, handle: Handle_2<Map>) -> Ptr<ostream> {
    print_brief(os, Ptr::to(&mut Brief::new(handle.deref().base.base)))
}

#[inline]
pub unsafe fn print_name(os: Ptr<ostream>, handle: Handle_2<Name>) -> Ptr<ostream> {
    print_brief(os, Ptr::to(&mut Brief::new(handle.deref().base.base)))
}

#[inline]
pub unsafe fn print_object(os: Ptr<ostream>, handle: Handle<Object>) -> Ptr<ostream> {
    print_brief(os, Ptr::to(&mut Brief::new(handle.deref_object().base)))
}

#[inline]
pub unsafe fn print_shared_function_info(os: Ptr<ostream>, handle: Handle_2<SharedFunctionInfo>) -> Ptr<ostream> {
    print_brief(os, Ptr::to(&mut Brief::new(handle.deref().base.base)))
}

#[inline]
pub unsafe fn print_map_union(os: Ptr<ostream>, handle: Handle<UnionContextCell>) -> Ptr<ostream> {
    print_brief(os, Ptr::to(&mut Brief::new(handle.deref_2().base.base)))
}

rt::forward!(Ptr<ostream> as OpShl<Handle_2<Code>, Code>: op_shl(os: Self, handle: Handle_2<Code>) -> Self = print_code);
rt::forward!(Ptr<ostream> as OpShl<Handle_2<FeedbackCell>, FeedbackCell>: op_shl(os: Self, handle: Handle_2<FeedbackCell>) -> Self = print_feedback_cell);
rt::forward!(Ptr<ostream> as OpShl<Handle_2<HeapObject>, HeapObject>: op_shl(os: Self, handle: Handle_2<HeapObject>) -> Self = print_heap_object);
rt::forward!(Ptr<ostream> as OpShl<Handle_2<JSObject>, JSObject>: op_shl(os: Self, handle: Handle_2<JSObject>) -> Self = print_js_object);
rt::forward!(Ptr<ostream> as OpShl<Handle_2<Map>, Map>: op_shl(os: Self, handle: Handle_2<Map>) -> Self = print_map);
rt::forward!(Ptr<ostream> as OpShl<Handle_2<SharedFunctionInfo>, SharedFunctionInfo>: op_shl(os: Self, handle: Handle_2<SharedFunctionInfo>) -> Self = print_shared_function_info);
rt::forward!(Ptr<ostream> as OpShl<Handle<UnionContextCell>, UnionContextCell>: op_shl(os: Self, handle: Handle<UnionContextCell>) -> Self = print_map_union);

#[inline]
pub unsafe fn is_direct_handle<U: Copy, T: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
    value: DirectHandle<U, T>,
) -> bool
where
    W: casting::AllowFrom<V, U, Y, Z, false, (), T2, T2_2, ()>,
    DirectHandle<U, T>: Deref<V>,
{
    casting::is::<U, _, W, X, (), false, Y, Z, (), T2, T2_2, ()>(<DirectHandle<U, T> as Deref<V>>::deref(&value))
}

#[inline]
pub unsafe fn is_direct_handle_union<T_2: Copy, U: Copy, T: Copy, V: Copy>(value: DirectHandle<U, Handle<U>>) -> bool
where
    V: AllowFrom<T, ()>,
    DirectHandle<U, Handle<U>>: Deref<TaggedUnion<U, T>>,
{
    is_union_tagged::<T_2, _, _, V, ()>(<DirectHandle<U, Handle<U>> as Deref<TaggedUnion<U, T>>>::deref(&value))
}

#[inline]
pub unsafe fn is_direct_handle_2<T: Copy, U: Copy, V: Copy>(value: DirectHandle<U>) -> bool
where
    V: AllowFrom<TaggedHeapObject, ()>,
{
    is_2::<T, _, _, V, ()>(value.deref())
}

#[inline]
pub unsafe fn is_direct_handle_in_state<U: Copy>(value: DirectHandle<U>) -> bool
where
    CastTraitsInState<
        InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>,
    >: AllowFromModule<U>,
{
    casting::is_in_state::<
        InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>,
        _,
    >(value.deref())
}

pub trait Deref<T>: Sized {
    unsafe fn deref(&self) -> T;
}

pub trait UncheckedCast<T, To, From>: Sized {
    unsafe fn unchecked_cast(value: Self) -> T;
}

#[inline]
pub unsafe fn unchecked_cast_direct_handle<To: Copy, From: Copy, T: Copy, U: Copy>(
    value: DirectHandle<From, T>,
) -> DirectHandle<To, U>
where
    T: UncheckedCast<U, To, From>,
{
    DirectHandle::from_handle(<T as UncheckedCast<U, To, From>>::unchecked_cast(value.handle))
}

impl<To: Copy, U: Copy, From: Copy, T: Copy> UncheckedCast<DirectHandle<To, U>, To, From> for DirectHandle<From, T>
where
    T: UncheckedCast<U, To, From>,
{
    #[inline(always)]
    unsafe fn unchecked_cast(value: Self) -> DirectHandle<To, U> {
        unchecked_cast_direct_handle::<To, From, T, U>(value)
    }
}

#[inline]
pub unsafe fn print_property_cell(os: Ptr<ostream>, handle: DirectHandle<PropertyCell>) -> Ptr<ostream> {
    print_brief(os, Ptr::to(&mut Brief::new(handle.deref().base.base)))
}

#[inline]
pub unsafe fn print_shared_function_info_direct_handle(
    os: Ptr<ostream>,
    handle: DirectHandle<SharedFunctionInfo>,
) -> Ptr<ostream> {
    print_brief(os, Ptr::to(&mut Brief::new(handle.deref().base.base)))
}

#[inline]
pub unsafe fn print_string(os: Ptr<ostream>, handle: DirectHandle<String>) -> Ptr<ostream> {
    print_brief(os, Ptr::to(&mut Brief::new(handle.deref().base.base)))
}

rt::forward!(Ptr<ostream> as OpShl<DirectHandle<PropertyCell>, PropertyCell>: op_shl(os: Self, handle: DirectHandle<PropertyCell>) -> Self = print_property_cell);
rt::forward!(Ptr<ostream> as OpShl<DirectHandle<String>, String>: op_shl(os: Self, handle: DirectHandle<String>) -> Self = print_string);

#[inline(always)]
pub unsafe fn direct_handle_tagged<T_2: Copy, T: Copy, U: Copy>(
    object: T,
    isolate: Ptr<Isolate>,
) -> DirectHandle<T_2, U>
where
    DirectHandle<T_2, U>: NewWithObject<T, Isolate>,
{
    <DirectHandle<T_2, U> as NewWithObject<T, Isolate>>::new(object, isolate)
}

pub trait NewWithObject<T, U>: Sized {
    unsafe fn new(object: T, isolate: Ptr<U>) -> Self;
}

impl<T_2: Copy, U: Copy, T: Copy> DirectHandleAbstractCode<Isolate, T_2, U> for T
where
    DirectHandle<T_2, U>: NewWithObject<Self, Isolate>,
{
    #[inline(always)]
    unsafe fn direct_handle(object: Self, isolate: Ptr<Isolate>) -> DirectHandle<T_2, U> {
        direct_handle_tagged::<T_2, T, U>(object, isolate)
    }
}

#[inline(always)]
pub unsafe fn direct_handle_tagged_local_isolate<T_2: Copy, T: Copy, U: Copy>(
    object: T,
    isolate: Ptr<LocalIsolate>,
) -> DirectHandle<T_2, U>
where
    U: small_vector::NewWithObject<T, Ptr<LocalIsolate>>,
{
    DirectHandle::<T_2, U>::with_object_local_isolate::<T>(object, isolate)
}

impl<T_2: Copy, U: Copy, T: Copy> DirectHandleAbstractCode<LocalIsolate, T_2, U> for T
where
    U: small_vector::NewWithObject<Self, Ptr<LocalIsolate>>,
{
    #[inline(always)]
    unsafe fn direct_handle(object: Self, isolate: Ptr<LocalIsolate>) -> DirectHandle<T_2, U> {
        direct_handle_tagged_local_isolate::<T_2, T, U>(object, isolate)
    }
}

#[inline(always)]
pub unsafe fn direct_handle_tagged_local_heap<T: Copy>(
    object: Tagged<T>,
    local_heap: Ptr<LocalHeap>,
) -> DirectHandle<T> {
    DirectHandle::with_object_and_local_heap(object, local_heap)
}

#[inline(always)]
pub unsafe fn direct_handle_ptr<T: Copy>(object: Ptr<T>, isolate: Ptr<Isolate>) -> DirectHandle<T> {
    direct_handle_tagged(Tagged::from_ptr(object), isolate)
}

impl<T: Copy> factory_base::DirectHandle<Isolate, T> for Ptr<T> {
    #[inline(always)]
    unsafe fn direct_handle(object: Self, isolate: Ptr<Isolate>) -> DirectHandle<T> {
        direct_handle_ptr::<T>(object, isolate)
    }
}

#[inline(always)]
pub unsafe fn direct_handle_ptr_local_isolate<T: Copy>(object: Ptr<T>, isolate: Ptr<LocalIsolate>) -> DirectHandle<T> {
    direct_handle_tagged_local_isolate(Tagged::from_ptr(object), isolate)
}

impl<T: Copy> factory_base::DirectHandle<LocalIsolate, T> for Ptr<T> {
    #[inline(always)]
    unsafe fn direct_handle(object: Self, isolate: Ptr<LocalIsolate>) -> DirectHandle<T> {
        direct_handle_ptr_local_isolate::<T>(object, isolate)
    }
}

impl HandleScope {
    #[inline(always)]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        rt::dcheck!(LocalHeap::current().is_main_thread());
        let data = isolate.handle_scope_data();
        let this = Self { isolate, prev_next: data.next, prev_limit: data.limit };
        data.m().level_ = data.level_.wrapping_add(1);
        this
    }
}

rt::forward!(HandleScope as NewWithZone<Ptr<Isolate>, false, (), (), (), false>: new(isolate: Ptr<Isolate>) -> Self = Self::new);

impl HandleScope {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let this = Self { isolate: other.isolate, prev_next: other.prev_next, prev_limit: other.prev_limit };
        other.m().isolate = Ptr::null();
        this
    }

    #[inline(always)]
    pub unsafe fn destroy(&self) {
        if self.isolate.is_null() {
            return;
        }
        Self::close_scope(self.isolate, self.prev_next, self.prev_limit);
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.isolate.is_null() {
            self.m().isolate = other.isolate;
        } else {
            rt::dcheck!(self.isolate == other.isolate);
            Self::close_scope(self.isolate, self.prev_next, self.prev_limit);
        }
        self.m().prev_next = other.prev_next;
        self.m().prev_limit = other.prev_limit;
        other.m().isolate = Ptr::null();
        self.p()
    }

    /// Close the handle scope resetting limits to a previous state.
    #[inline(always)]
    pub unsafe fn close_scope(isolate: Ptr<Isolate>, mut prev_next: Ptr<usize>, prev_limit: Ptr<usize>) {
        rt::dcheck!(!isolate.is_null());
        let current = isolate.handle_scope_data();
        swap_mut(current.next.p(), prev_next.p());
        current.m().level_ = current.level_.wrapping_sub(1);
        let mut limit = prev_next;
        if current.limit != prev_limit {
            current.m().limit = prev_limit;
            limit = prev_limit;
            Self::delete_extensions(isolate);
        }
    }

    /// Closes the HandleScope (invalidating all handles
    /// created in the scope of the HandleScope) and returns
    /// a Handle backed by the parent scope holding the
    /// value of the argument handle.
    ///
    /// TODO(42203211): When direct handles are enabled, the version with
    /// HandleType = DirectHandle does not need to be called, as it simply
    /// closes the scope (which is done by the scope's destructor anyway)
    /// and returns its parameter. This will be cleaned up after direct
    /// handles ship.
    pub unsafe fn close_and_escape<T: Copy>(&self, handle_value: Handle_2<T>) -> Handle_2<T> {
        let current = self.isolate.handle_scope_data();
        let value = handle_value.deref();
        // Throw away all handles in the current scope.
        Self::close_scope(self.isolate, self.prev_next, self.prev_limit);
        // Allocate one handle in the parent scope.
        // DCHECK(current->level > current->sealed_level);
        let result = Handle_2::with_object(value, self.isolate);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        self.m().prev_next = current.next;
        self.m().prev_limit = current.limit;
        current.m().level_ = current.level_.wrapping_add(1);
        result
    }

    pub unsafe fn close_and_escape_direct_handle<T: Copy, U: Copy, V: Copy>(
        &self,
        handle_value: DirectHandle<T, U>,
    ) -> DirectHandle<T, U>
    where
        DirectHandle<T, U>: Deref<V> + NewWithObject<V, Isolate>,
    {
        let current = self.isolate.handle_scope_data();
        let value = <DirectHandle<T, U> as Deref<V>>::deref(&handle_value);
        // Throw away all handles in the current scope.
        Self::close_scope(self.isolate, self.prev_next, self.prev_limit);
        // Allocate one handle in the parent scope.
        // DCHECK(current->level > current->sealed_level);
        let result = <DirectHandle<T, U> as NewWithObject<V, Isolate>>::new(value, self.isolate);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        self.m().prev_next = current.next;
        self.m().prev_limit = current.limit;
        current.m().level_ = current.level_.wrapping_add(1);
        result
    }

    pub unsafe fn close_and_escape_handle<T: Copy, U: Copy>(&self, handle_value: Handle<T>) -> Handle<T>
    where
        Handle<T>: Deref_2<U> + small_vector::NewWithObject<U, Ptr<Isolate>>,
    {
        let current = self.isolate.handle_scope_data();
        let value = <Handle<T> as Deref_2<U>>::deref(&handle_value);
        // Throw away all handles in the current scope.
        Self::close_scope(self.isolate, self.prev_next, self.prev_limit);
        // Allocate one handle in the parent scope.
        // DCHECK(current->level > current->sealed_level);
        let result = <Handle<T> as small_vector::NewWithObject<U, Ptr<Isolate>>>::new(value, self.isolate);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        self.m().prev_next = current.next;
        self.m().prev_limit = current.limit;
        current.m().level_ = current.level_.wrapping_add(1);
        result
    }
}

pub trait Deref_2<T>: Sized {
    unsafe fn deref(&self) -> T;
}

impl HandleScope {
    /// Creates a new handle with the given value.
    #[inline(always)]
    pub unsafe fn create_handle(isolate: Ptr<Isolate>, value: usize) -> Ptr<usize> {
        // DCHECK(AllowHandleAllocation::is_allowed());
        rt::dcheck!(isolate == Isolate::try_get_current());
        let data = isolate.handle_scope_data();
        let result = data.next;
        if result == data.limit {
            return Self::extend_and_create_handle(isolate, value);
        }
        Self::create_handle_unchecked(data, result, value)
    }

    #[inline(always)]
    pub unsafe fn create_handle_unchecked(data: Ptr<HandleScopeData>, result: Ptr<usize>, value: usize) -> Ptr<usize> {
        rt::dcheck!((result.raw() as usize) < data.limit.raw() as usize);
        data.m().next = Ptr::new((result.raw() as usize).wrapping_add(size_of::<usize>()) as *mut usize);
        *result.m() = value;
        result
    }

    pub unsafe fn number_of_handles(isolate: Ptr<Isolate>) -> i32 {
        let impl_ = isolate.handle_scope_implementer();
        let n = impl_.blocks().size() as i32;
        if n == 0 {
            return 0;
        }
        n.wrapping_sub(1)
            .wrapping_mul(HANDLE_BLOCK_SIZE)
            .wrapping_add(rt::ptr_diff(isolate.handle_scope_data().next, *impl_.blocks().back()) as i32)
    }

    #[inline(never)]
    pub unsafe fn extend(isolate: Ptr<Isolate>) -> Ptr<usize> {
        let current = isolate.handle_scope_data();
        let mut result = current.next;
        rt::dcheck!(result == current.limit);
        // Make sure there's at least one scope on the stack and that the
        // top of the scope stack isn't a barrier.
        if !Utils::api_check(
            current.level_ != current.sealed_level,
            c"v8::HandleScope::CreateHandle()".p(),
            c"Cannot create a handle without a HandleScope".p(),
        ) {
            return Ptr::null();
        }
        let impl_ = isolate.handle_scope_implementer();
        // If there's more room in the last block, we use that. This is used
        // for fast creation of scopes after scope barriers.
        if !impl_.blocks().empty() {
            let limit = (*impl_.blocks().back()).offset(HANDLE_BLOCK_SIZE as isize);
            if current.limit != limit {
                current.m().limit = limit;
                rt::dcheck!(rt::ptr_diff(limit, current.next) < HANDLE_BLOCK_SIZE as isize);
            }
        }
        // If we still haven't found a slot for the handle, we extend the
        // current handle scope by allocating a new handle block.
        if result == current.limit {
            // If there's a spare block, use it for growing the current scope.
            result = impl_.get_spare_or_new_block();
            // Add the extension to the global list of blocks, but count the
            // extension as part of the current scope.
            impl_.blocks().push_back(result.p());
            current.m().limit = result.offset(HANDLE_BLOCK_SIZE as isize);
        }
        result
    }

    #[inline(never)]
    pub unsafe fn extend_and_create_handle(isolate: Ptr<Isolate>, value: usize) -> Ptr<usize> {
        let result = Self::extend(isolate);
        let data = isolate.handle_scope_data();
        Self::create_handle_unchecked(data, result, value)
    }

    pub unsafe fn delete_extensions(isolate: Ptr<Isolate>) {
        let current = isolate.handle_scope_data();
        isolate.handle_scope_implementer().delete_extensions(current.limit);
    }

    pub unsafe fn current_level_address(isolate: Ptr<Isolate>) -> usize {
        isolate.handle_scope_data().level_.p().raw() as usize
    }

    pub unsafe fn current_next_address(isolate: Ptr<Isolate>) -> usize {
        isolate.handle_scope_data().next.p().raw() as usize
    }

    pub unsafe fn current_limit_address(isolate: Ptr<Isolate>) -> usize {
        isolate.handle_scope_data().limit.p().raw() as usize
    }
}
