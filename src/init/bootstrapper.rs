// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/bootstrapper.cc, src/init/bootstrapper.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::imports::strcmp;
use crate::include::{v8_object, v8_primitive};
use crate::include::v8_context::{ContextScope, ExtensionConfiguration};
use crate::include::v8_extension::Extension;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{PropertyCallbackInfo, ReturnValue};
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{Maybe, just_move};
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_primitive::ExternalOneByteStringResource;
use crate::include::v8_promise::Promise;
use crate::include::v8_script::{CompilationDetails, ScriptCompiler};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::array::{ArrayName2, ArrayName3, array};
use crate::lib::memory::{
    UniquePtrCpuTraceMarkExtension, UniquePtrExtension, UniquePtrExternalizeStringExtension, UniquePtrGCExtension,
    UniquePtrStatisticsExtension, UniquePtrTriggerFailureExtension, make_unique_2, make_unique_str,
};
use crate::lib::optional::optional;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::PairJSObjectDirectHandle;
use crate::opaque::{AdaptArgumentsTag, HeapObjectSizeTag};
use crate::src::api::api::{RegisteredExtension, Utils, register_extension};
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::hashmap::{
    DefaultAllocationPolicy, PointerTemplateHashMapImpl,
    TemplateHashMapImplImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
    TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
};
use crate::src::base::ieee754::{exp, log, log10, log2};
use crate::src::base::logging::{check, check_eq, cmp_eq_impl_i32_usize, cmp_ne_impl_usize, unreachable, v8_fatal};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::one_byte_vector_with_length;
use crate::src::builtins::accessors::Accessors;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::compiler::Compiler;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::globals::{
    ACQUIRE_LOAD, ADAPT, AllocationHint, AllocationType, ConcurrencyMode, DONT_ADAPT, EMBEDDER_DATA_SLOT_SIZE,
    LanguageMode, MAX_SAFE_INTEGER, MIN_SAFE_INTEGER, MinimumCapacity, MutableMode, NativesFlag, NewJSObjectType,
    RELEASE_STORE, ReleaseStoreTag, ScriptEventType, ShouldThrow, TAGGED_SIZE, WhereToStart,
};
use crate::src::copies::base::logging::cmp_ne_impl_lookup_iterator_state;
use crate::src::debug::debug::Debug;
use crate::src::execution::microtask_queue;
use crate::src::execution::execution::Execution;
use crate::src::execution::interrupts_scope::PostponeInterruptsScope;
use crate::src::execution::isolate::{EnableRoAllocationForSnapshotScope, Isolate, SaveAndSwitchContext, SaveContext};
use crate::src::execution::messages::{ErrorUtils, ToStringMessageSource};
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::extensions::cputracemark_extension::CpuTraceMarkExtension;
use crate::src::extensions::externalize_string_extension::ExternalizeStringExtension;
use crate::src::extensions::gc_extension::GCExtension;
use crate::src::extensions::statistics_extension::StatisticsExtension;
use crate::src::extensions::trigger_failure_extension::TriggerFailureExtension;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleNullFunctionTemplateInfo, DirectHandleNullJSPrototype, DirectHandleUndefinedString,
    Handle, HandleCell, HandleScope, direct_handle_tagged,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::{Factory, FunctionMode, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::tracing_flags::TracingFlags;
use crate::src::numbers::math_random::MathRandom;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::arguments::{JSSloppyArgumentsObject, JSStrictArgumentsObject};
use crate::src::objects::casting::cast;
use crate::src::objects::cell::Cell;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::{Context, ContextField, NativeContext, ScriptContextTable};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    BaseNameDictionary, Dictionary, GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape,
};
use crate::src::objects::elements_kind::{
    ElementsKind, FAST_ELEMENTS_KIND_COUNT, elements_kind_to_shift_size, get_corresponding_rab_gsab_elements_kind,
    get_fast_elements_kind_from_sequence_index, get_sequence_index_from_fast_elements_kind,
};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::{FunctionKind, is_resumable_function};
use crate::src::objects::hash_table::{BaseShape, EphemeronHashTable, EphemeronHashTableShape, HashTable};
use crate::src::objects::heap_object::{HeapObject, is_js_global_object_heap_object, is_js_object_heap_object};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array::{JSArray, JSArrayIterator, TemplateLiteralObject};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSDataViewOrRabGsabDataView, JSTypedArray};
use crate::src::objects::js_break_iterator::JSV8BreakIterator;
use crate::src::objects::js_collator::JSCollator;
use crate::src::objects::js_collection::{JSMap, JSSet, JSWeakMap, JSWeakSet};
use crate::src::objects::js_collection_iterator::JSCollectionIterator;
use crate::src::objects::js_date_time_format::JSDateTimeFormat;
use crate::src::objects::js_display_names::JSDisplayNames;
use crate::src::objects::js_disposable_stack::{JSAsyncDisposableStack, JSDisposableStackBase, JSSyncDisposableStack};
use crate::src::objects::js_duration_format::JSDurationFormat;
use crate::src::objects::js_function::{
    JSBoundFunction, JSFunction, JSFunctionOrBoundFunctionOrWrappedFunction, JSFunctionWithPrototype, JSWrappedFunction,
};
use crate::src::objects::js_generator::JSAsyncFunctionObject;
use crate::src::objects::js_iterator_helpers::{
    JSIteratorConcatHelper, JSIteratorDropHelper, JSIteratorFilterHelper, JSIteratorFlatMapHelper, JSIteratorMapHelper,
    JSIteratorTakeHelper, JSIteratorZipHelper, JSIteratorZipKeyedHelper,
};
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::js_locale::JSLocale;
use crate::src::objects::js_number_format::JSNumberFormat;
use crate::src::objects::js_objects::{
    JSAccessorPropertyDescriptor, JSAsyncFromSyncIterator, JSDataPropertyDescriptor, JSDate, JSGlobalObject,
    JSGlobalProxy, JSObject, JSPrimitiveWrapper, JSReceiver, JSStringIterator, JSValidIteratorWrapper,
};
use crate::src::objects::js_plural_rules::JSPluralRules;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::{JSProxy, JSProxyRevocableResult};
use crate::src::objects::js_raw_json::JSRawJson;
use crate::src::objects::js_regexp::{JSRegExp, JSRegExpResult, JSRegExpResultIndices, JSRegExpResultWithIndices};
use crate::src::objects::js_regexp_string_iterator::JSRegExpStringIterator;
use crate::src::objects::js_relative_time_format::JSRelativeTimeFormat;
use crate::src::objects::js_segment_iterator::JSSegmentIterator;
use crate::src::objects::js_segmenter::JSSegmenter;
use crate::src::objects::js_segments::JSSegments;
use crate::src::objects::js_shadow_realm::JSShadowRealm;
use crate::src::objects::js_temporal_objects::{
    JSTemporalDuration, JSTemporalInstant, JSTemporalPlainDate, JSTemporalPlainDateTime, JSTemporalPlainMonthDay,
    JSTemporalPlainTime, JSTemporalPlainYearMonth, JSTemporalZonedDateTime,
};
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSWeakRef};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState};
use crate::src::objects::map::{Map, NormalizedMapCache};
use crate::src::objects::maybe_object::CLEARED_WEAK_VALUE;
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{
    Object, PropertyNormalizationMode, TransitionFlag, TransitionKindFlag, VARIABLE_SIZE_SENTINEL, WriteBarrierMode,
};
use crate::src::objects::oddball::{False, Null, Undefined};
use crate::src::objects::oddball_predicates::{is_the_hole_object, is_the_hole_tagged, is_undefined, is_undefined_object};
use crate::src::objects::ordered_hash_table::OrderedHashSet;
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, FROZEN, NONE, PropertyAttributes, PropertyCellType, PropertyConstness, PropertyDetails,
    PropertyKind, PropertyLocation, READ_ONLY, Representation,
};
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::{Script, ScriptType};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqOneByteString, String};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    Tagged, TaggedFunctionTemplateInfoUndefined, TaggedHeapObject, TaggedJSPrototype, TaggedMaybeObject, TaggedObject,
    TaggedSmi, TaggedUndefinedUnionObjectTemplateInfo, TaggedUnion, make_weak,
};
use crate::src::objects::templates::{FunctionTemplateInfo, ObjectTemplateInfo, TemplateInfo};
use crate::src::objects::union::{Union, UnionHeapNumberBigInt, UnionHeapObject, UnionMapTheHole, UnionNullJSReceiver};
use crate::src::objects::visitors::{Root, RootVisitor, RootVisitorVtable, SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::snapshot::serializer_deserializer::DeserializeEmbedderFieldsCallback;
use crate::src::snapshot::snapshot::{Snapshot, SnapshotCreatorImpl};
use crate::src::utils::utils::{compute_pointer_hash, print_f};
use crate::src::wasm::wasm_js::WasmJs;
use rt::offset_of;

/// A SourceCodeCache uses a FixedArray to store pairs of (OneByteString,
/// SharedFunctionInfo), mapping names of native extensions code files to
/// precompiled functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceCodeCache {
    pub type_: ScriptType,
    pub cache: Tagged<FixedArray>,
}

impl SourceCodeCache {
    #[inline]
    pub unsafe fn new(type_: ScriptType) -> Self { Self { type_, cache: <Tagged<FixedArray>>::new() } }
}

/// The Boostrapper is the public interface for creating a JavaScript global
/// context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bootstrapper {
    pub isolate: *mut Isolate,
    pub nesting: i32,
    pub extensions_cache: SourceCodeCache,
}

impl Bootstrapper {
    /// Used for testing context deserialization. No code runs in the generated
    /// context. It only needs to pass heap verification.
    #[inline]
    pub unsafe fn create_environment_for_testing(this: *mut Self) -> DirectHandle<NativeContext> {
        let no_global_proxy = MaybeDirectHandle::<JSGlobalProxy>::new();
        let no_global_object_template = Local::<ObjectTemplate>::new();
        let mut no_extensions = ExtensionConfiguration::new();
        let no_callback = DeserializeEmbedderFieldsCallback::new(
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let no_microtask_queue: *mut MicrotaskQueue = std::ptr::null_mut::<MicrotaskQueue>();
        Self::create_environment(
            this,
            no_global_proxy,
            no_global_object_template,
            &raw mut no_extensions,
            DEFAULT_CONTEXT_INDEX as usize,
            no_callback,
            no_microtask_queue,
        )
    }
}

pub const DEFAULT_CONTEXT_INDEX: i32 = 0;

impl Bootstrapper {
    /// Tells whether bootstrapping is active.
    #[inline]
    pub unsafe fn is_active(this: *const Self) -> bool { (*this).nesting != 0 }

    #[inline]
    pub unsafe fn extensions_cache(this: *mut Self) -> *mut SourceCodeCache { &raw mut (*this).extensions_cache }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BootstrapperActive {
    pub bootstrapper: *mut Bootstrapper,
}

impl BootstrapperActive {
    #[inline]
    pub unsafe fn new(bootstrapper: *mut Bootstrapper) -> Self {
        let this = Self { bootstrapper };
        (*this.bootstrapper).nesting = (*this.bootstrapper).nesting.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).bootstrapper).nesting = (*(*this).bootstrapper).nesting.wrapping_sub(1);
    }
}

impl rt::Destroy for BootstrapperActive {
    #[inline(always)]
    unsafe fn destroy(this: *mut BootstrapperActive) { BootstrapperActive::destroy(this) }
}

impl SourceCodeCache {
    pub unsafe fn initialize(this: *mut Self, isolate: *mut Isolate, create_heap_objects: bool) {
        (*this).cache = if create_heap_objects {
            <Tagged<FixedArray>>::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).empty_fixed_array())
        } else {
            <Tagged<FixedArray>>::new()
        };
    }

    pub unsafe fn iterate(this: *mut Self, v: *mut RootVisitor) {
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
            v,
            Root::Extensions as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::with_object(&raw mut (*this).cache.base.base)),
        );
    }

    pub unsafe fn lookup(
        this: *mut Self,
        isolate: *mut Isolate,
        name: basic_string_view<i8, CharTraitsI8>,
        handle: *mut DirectHandle<SharedFunctionInfo>,
    ) -> bool {
        let cache_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            (*this).cache.arrow() as *const FixedArrayBase,
        ));
        let mut i: u32 = 0;
        while i < cache_len {
            let str_ = cast::<TaggedObject, Tagged<SeqOneByteString>, SeqOneByteString, Object>(<TaggedArrayBase<
                FixedArray,
                Object,
            >>::get(
                (*this).cache.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ));
            if String::is_one_byte_equal_to(str_.arrow() as *mut String, name) {
                *handle = direct_handle_tagged::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
                    cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(<TaggedArrayBase<
                        FixedArray,
                        Object,
                    >>::get(
                        (*this).cache.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i + 1,
                    )),
                    isolate,
                );
                return true;
            }
            i = i.wrapping_add(2);
        }
        false
    }

    pub unsafe fn add(
        this: *mut Self,
        isolate: *mut Isolate,
        name: basic_string_view<i8, CharTraitsI8>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            (*this).cache.arrow() as *const FixedArrayBase,
        ));
        let new_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            factory as *mut FactoryBase<Factory>,
            length.wrapping_add(2),
            AllocationType::Old,
            AllocationHint::new(),
        ));
        <TaggedArrayBase<FixedArray, Object>>::copy_elements::<CompressedObjectSlot>(
            isolate,
            new_array.deref(),
            0,
            (*this).cache,
            0,
            length,
            DEFAULT_MODE,
        );
        (*this).cache = new_array.deref();
        let str_ = DirectHandle::<String>::from_handle(
            FactoryBase::<Factory>::new_string_from_one_byte(
                factory as *mut FactoryBase<Factory>,
                one_byte_vector_with_length(name.data(), name.size()),
                AllocationType::Old,
            )
            .to_handle_checked(),
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            (*this).cache.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            length,
            TaggedObject::from_tagged_impl(str_.deref().base.base),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            (*this).cache.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            length.wrapping_add(1),
            TaggedObject::from_tagged_impl(shared.deref().base.base),
            DEFAULT_MODE,
        );
        Script::set_type(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                shared.arrow().arrow().arrow(),
            ))
            .arrow(),
            (*this).type_,
        );
    }
}

impl Bootstrapper {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).nesting = 0;
        (*this).extensions_cache = SourceCodeCache::new(ScriptType::Extension);
    }

    /// Requires: Heap::set_up has been called.
    pub unsafe fn initialize(this: *mut Self, create_heap_objects: bool) {
        SourceCodeCache::initialize(&raw mut (*this).extensions_cache, (*this).isolate, create_heap_objects);
    }
}

pub unsafe fn gc_function_name() -> *const i8 {
    let flag_given =
        !(*V8_FLAGS.p()).expose_gc_as.to_str().is_null() && rt::strlen((*V8_FLAGS.p()).expose_gc_as.to_str()) != 0;
    if flag_given { (*V8_FLAGS.p()).expose_gc_as.to_str() } else { c"gc".as_ptr() }
}

pub unsafe fn is_valid_cpu_trace_mark_function_name() -> bool {
    !(*V8_FLAGS.p()).expose_cputracemark_as.to_str().is_null()
        && rt::strlen((*V8_FLAGS.p()).expose_cputracemark_as.to_str()) != 0
}

impl Bootstrapper {
    pub unsafe fn initialize_once_per_process() {
        register_extension(UniquePtrExtension::from_unique_ptr::<UniquePtrGCExtension, GCExtension>(
            &mut rt::scoped(make_unique_str::<GCExtension>(gc_function_name())).0,
        ));
        register_extension(UniquePtrExtension::from_unique_ptr::<
            UniquePtrExternalizeStringExtension,
            ExternalizeStringExtension,
        >(&mut rt::scoped(make_unique_2::<ExternalizeStringExtension>()).0));
        register_extension(UniquePtrExtension::from_unique_ptr::<UniquePtrStatisticsExtension, StatisticsExtension>(
            &mut rt::scoped(make_unique_2::<StatisticsExtension>()).0,
        ));
        register_extension(UniquePtrExtension::from_unique_ptr::<
            UniquePtrTriggerFailureExtension,
            TriggerFailureExtension,
        >(&mut rt::scoped(make_unique_2::<TriggerFailureExtension>()).0));
        if is_valid_cpu_trace_mark_function_name() {
            register_extension(UniquePtrExtension::from_unique_ptr::<
                UniquePtrCpuTraceMarkExtension,
                CpuTraceMarkExtension,
            >(
                &mut rt::scoped(make_unique_str::<CpuTraceMarkExtension>(
                    (*V8_FLAGS.p()).expose_cputracemark_as.to_str(),
                ))
                .0,
            ));
        }
    }

    pub unsafe fn tear_down(this: *mut Self) {
        SourceCodeCache::initialize(&raw mut (*this).extensions_cache, (*this).isolate, false); // Yes, symmetrical
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Genesis {
    pub isolate: *mut Isolate,
    pub result: DirectHandle<NativeContext>,
    pub native_context: DirectHandle<NativeContext>,
    pub global_proxy: DirectHandle<JSGlobalProxy>,
    /// %ThrowTypeError%. See https://tc39.es/ecma262/#sec-%throwtypeerror% for
    /// details.
    pub restricted_properties_thrower: DirectHandle<JSFunction>,
    pub active: BootstrapperActive,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArrayBufferKind {
    ARRAY_BUFFER,
    SHARED_ARRAY_BUFFER,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExtensionTraversalState {
    UNVISITED,
    VISITED,
    INSTALLED,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtensionStates {
    pub map: PointerTemplateHashMapImpl<
        DefaultAllocationPolicy,
        TemplateHashMapImplImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
    >,
}

impl rt::Destroy for ExtensionStates {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExtensionStates) { ExtensionStates::destroy(this) }
}

impl Genesis {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BootstrapperActive::destroy(&raw mut (*this).active); }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn factory(this: *const Self) -> *mut Factory { Isolate::factory((*this).isolate) }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { Isolate::heap((*this).isolate) }

    #[inline]
    pub unsafe fn result(this: *mut Self) -> DirectHandle<NativeContext> { (*this).result }

    #[inline]
    pub unsafe fn global_proxy(this: *mut Self) -> DirectHandle<JSGlobalProxy> { (*this).global_proxy }

    #[inline]
    pub unsafe fn native_context(this: *mut Self) -> DirectHandle<NativeContext> { (*this).native_context }
}

impl ExtensionTraversalState {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn extension_traversal_state(number: u32) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ExtensionStates {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PointerTemplateHashMapImpl::<
            DefaultAllocationPolicy,
            TemplateHashMapImplImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
        >::destroy(&raw mut (*this).map);
    }
}

impl rt::Destroy for Genesis {
    #[inline(always)]
    unsafe fn destroy(this: *mut Genesis) { Genesis::destroy(this) }
}

impl Bootstrapper {
    /// Traverses the pointers for memory management.
    pub unsafe fn iterate(this: *mut Self, v: *mut RootVisitor) {
        SourceCodeCache::iterate(&raw mut (*this).extensions_cache, v);
        ((**(v as *const *const RootVisitorVtable)).synchronize)(v, SyncTag::Extensions as u32);
    }

    /// Creates a JavaScript Global Context with initial object graph.
    /// The returned value is a global handle casted to V8Environment*.
    pub unsafe fn create_environment(
        this: *mut Self,
        maybe_global_proxy: MaybeDirectHandle<JSGlobalProxy>,
        global_proxy_template: Local<ObjectTemplate>,
        extensions: *mut ExtensionConfiguration,
        context_snapshot_index: usize,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
        microtask_queue: *mut MicrotaskQueue,
    ) -> DirectHandle<NativeContext> {
        rt::scoped!(HandleScope, scope = HandleScope::new((*this).isolate));
        let env: DirectHandle<NativeContext>;
        {
            rt::object!(
                genesis = Genesis::construct_with_context_snapshot_index(
                    (*this).isolate,
                    maybe_global_proxy,
                    global_proxy_template,
                    context_snapshot_index,
                    embedder_fields_deserializer,
                    microtask_queue
                )
            );
            env = Genesis::result(genesis);
            if env.is_null() || !Self::install_extensions(this, env, extensions) {
                return DirectHandle::new();
            }
        }
        Self::log_all_maps(this);
        Heap::notify_bootstrap_complete(Isolate::heap((*this).isolate));
        HandleScope::close_and_escape_direct_handle::<NativeContext>(&raw mut scope, env)
    }

    pub unsafe fn new_remote_context(
        this: *mut Self,
        maybe_global_proxy: MaybeDirectHandle<JSGlobalProxy>,
        global_proxy_template: Local<ObjectTemplate>,
    ) -> DirectHandle<JSGlobalProxy> {
        rt::scoped!(HandleScope, scope = HandleScope::new((*this).isolate));
        let global_proxy: DirectHandle<JSGlobalProxy>;
        {
            rt::object!(genesis = Genesis::construct((*this).isolate, maybe_global_proxy, global_proxy_template));
            global_proxy = Genesis::global_proxy(genesis);
            if global_proxy.is_null() {
                return DirectHandle::new();
            }
        }
        Self::log_all_maps(this);
        HandleScope::close_and_escape_direct_handle::<JSGlobalProxy>(&raw mut scope, global_proxy)
    }

    /// Log newly created Map objects if no snapshot was used.
    pub unsafe fn log_all_maps(this: *mut Self) {
        if !(*V8_FLAGS.p()).log_maps.to_bool() || Isolate::initialized_from_snapshot((*this).isolate) {
            return;
        }
        // Log all created Map objects that are on the heap. For snapshots the Map
        // logging happens during deserialization in order to avoid printing Maps
        // multiple times during partial deserialization.
        if (*V8_FLAGS.p()).log.to_bool() {
            V8FileLogger::log_all_maps(Isolate::v8_file_logger((*this).isolate));
        }
    }
}

pub unsafe fn create_shared_function_info_for_builtin(
    isolate: *mut Isolate,
    name: DirectHandle<String>,
    builtin: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> DirectHandle<SharedFunctionInfo> {
    let info = DirectHandle::<SharedFunctionInfo>::from_handle(Factory::new_shared_function_info_for_builtin(
        Isolate::factory(isolate),
        MaybeDirectHandle::<String>::from_direct_handle(name),
        builtin,
        len,
        adapt,
        FunctionKind::NormalFunction,
    ));
    SharedFunctionInfo::set_language_mode(info.arrow().arrow().arrow(), LanguageMode::Strict);
    info
}

#[inline(never)]
pub unsafe fn create_function_for_builtin(
    isolate: *mut Isolate,
    name: DirectHandle<String>,
    map: DirectHandle<Map>,
    builtin: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> DirectHandle<JSFunction> {
    let context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
    let info = create_shared_function_info_for_builtin(isolate, name, builtin, len, adapt);
    {
        rt::local!(
            t = JSFunctionBuilder::construct(
                isolate,
                info,
                DirectHandle::<Context>::from_direct_handle_native_context(context)
            )
        );
        DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(JSFunctionBuilder::set_map(t, map)))
    }
}

#[inline(never)]
pub unsafe fn create_function_for_builtin_with_prototype(
    isolate: *mut Isolate,
    name: DirectHandle<String>,
    builtin: Builtin,
    mut prototype: DirectHandle<UnionNullJSReceiver>,
    type_: InstanceType,
    instance_size: i32,
    inobject_properties: i32,
    prototype_mutability: MutableMode,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> DirectHandle<JSFunction> {
    let factory = Isolate::factory(isolate);
    let context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
    let map = DirectHandle::<Map>::from_handle(if matches!(prototype_mutability, MutableMode::MUTABLE) {
        Isolate::function_map(isolate)
    } else {
        Isolate::function_with_readonly_prototype_map(isolate)
    });
    let info = create_shared_function_info_for_builtin(isolate, name, builtin, len, adapt);
    SharedFunctionInfo::set_expected_nof_properties(info.arrow().arrow().arrow(), inobject_properties as u8);
    let result: DirectHandle<JSFunction> = {
        rt::local!(
            t = JSFunctionBuilder::construct(
                isolate,
                info,
                DirectHandle::<Context>::from_direct_handle_native_context(context)
            )
        );
        DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(JSFunctionBuilder::set_map(t, map)))
    };
    let mut elements_kind = ElementsKind::PACKED_SMI_ELEMENTS;
    match type_ {
        instance_types::JS_ARRAY_TYPE => {
            elements_kind = ElementsKind::PACKED_SMI_ELEMENTS;
        }
        instance_types::JS_ARGUMENTS_OBJECT_TYPE => {
            elements_kind = ElementsKind::PACKED_ELEMENTS;
        }
        _ => {
            elements_kind = ElementsKind::TERMINAL_FAST_ELEMENTS_KIND;
        }
    }
    let initial_map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
        factory,
        type_,
        instance_size,
        elements_kind,
        inobject_properties,
        AllocationType::Map,
    ));
    Map::set_constructor(
        initial_map.arrow().arrow().arrow(),
        TaggedObject::from_tagged_impl(result.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // TODO(littledan): Why do we have this is_generator test when
    // new_function_prototype already handles finding an appropriately
    // shared prototype?
    if !is_resumable_function(SharedFunctionInfo::kind(info.arrow().arrow().arrow()))
        && is_the_hole_tagged(prototype.deref_2().base)
    {
        prototype = DirectHandle::<UnionNullJSReceiver>::from_direct_handle_js_object(Factory::new_function_prototype(
            factory, result,
        ));
    }
    JSFunction::set_initial_map(
        isolate,
        result,
        initial_map,
        cast::<
            DirectHandle<UnionNullJSReceiver>,
            DirectHandleNullJSPrototype,
            Union<JSReceiver, Null>,
            UnionNullJSReceiver,
        >(prototype),
    );
    result
}

#[inline(never)]
pub unsafe fn create_function_for_builtin_without_prototype(
    isolate: *mut Isolate,
    name: DirectHandle<String>,
    builtin: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> Handle<JSFunction> {
    let context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
    let map = DirectHandle::<Map>::from_handle(Isolate::function_without_prototype_map(isolate));
    let info = create_shared_function_info_for_builtin(isolate, name, builtin, len, adapt);
    {
        rt::local!(
            t = JSFunctionBuilder::construct(
                isolate,
                info,
                DirectHandle::<Context>::from_direct_handle_native_context(context)
            )
        );
        JSFunctionBuilder::build(JSFunctionBuilder::set_map(t, map))
    }
}

#[inline(never)]
pub unsafe fn create_function(
    isolate: *mut Isolate,
    name: DirectHandle<String>,
    type_: InstanceType,
    instance_size: i32,
    inobject_properties: i32,
    prototype: DirectHandle<UnionNullJSReceiver>,
    builtin: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> DirectHandle<JSFunction> {
    let result = create_function_for_builtin_with_prototype(
        isolate,
        name,
        builtin,
        prototype,
        type_,
        instance_size,
        inobject_properties,
        MutableMode::IMMUTABLE,
        len,
        adapt,
    );
    // Make the JSFunction's prototype object fast.
    JSObject::make_prototypes_fast(
        DirectHandle::<Object>::from_direct_handle_js_any(direct_handle_tagged::<
            TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
            UnionHeapNumberBigInt,
        >(
            JSFunction::prototype(result.arrow().arrow().arrow()),
            isolate,
        )),
        WhereToStart::StartAtReceiver,
        isolate,
    );
    // Make the resulting JSFunction object fast.
    JSObject::make_prototypes_fast(
        DirectHandle::<Object>::from_direct_handle_js_function(result),
        WhereToStart::StartAtReceiver,
        isolate,
    );
    SharedFunctionInfo::set_native(JSFunction::shared(result.arrow().arrow().arrow()).arrow(), true);
    result
}

#[inline(never)]
pub unsafe fn create_function_str(
    isolate: *mut Isolate,
    name: *const i8,
    type_: InstanceType,
    instance_size: i32,
    inobject_properties: i32,
    prototype: DirectHandle<UnionNullJSReceiver>,
    builtin: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> DirectHandle<JSFunction> {
    create_function(
        isolate,
        DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8>::from_s(name),
        )),
        type_,
        instance_size,
        inobject_properties,
        prototype,
        builtin,
        len,
        adapt,
    )
}

#[inline(never)]
pub unsafe fn install_function(
    isolate: *mut Isolate,
    target: DirectHandle<JSObject>,
    name: DirectHandle<String>,
    type_: InstanceType,
    instance_size: i32,
    inobject_properties: i32,
    prototype: DirectHandle<UnionNullJSReceiver>,
    call: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> DirectHandle<JSFunction> {
    let function =
        create_function(isolate, name, type_, instance_size, inobject_properties, prototype, call, len, adapt);
    JSObject::add_property(
        isolate,
        target,
        DirectHandle::<Name>::from_direct_handle(name),
        DirectHandle::<Object>::from_direct_handle_js_function(function),
        DONT_ENUM,
    );
    function
}

#[inline(never)]
pub unsafe fn install_function_str(
    isolate: *mut Isolate,
    target: DirectHandle<JSObject>,
    name: *const i8,
    type_: InstanceType,
    instance_size: i32,
    inobject_properties: i32,
    prototype: DirectHandle<UnionNullJSReceiver>,
    call: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> DirectHandle<JSFunction> {
    install_function(
        isolate,
        target,
        DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8>::from_s(name),
        )),
        type_,
        instance_size,
        inobject_properties,
        prototype,
        call,
        len,
        adapt,
    )
}

/// This sets a constructor instance type on the constructor map which will be
/// used in IsXxxConstructor() predicates. Having such predicates helps figuring
/// out if a protector cell should be invalidated. If there are no protector
/// cell checks required for constructor, this function must not be used.
/// Note, this function doesn't create a copy of the constructor's map. So it's
/// better to set constructor instance type after all the properties are added
/// to the constructor and thus the map is already guaranteed to be unique.
#[inline(never)]
pub unsafe fn set_constructor_instance_type(
    isolate: *mut Isolate,
    constructor: DirectHandle<JSFunction>,
    constructor_type: InstanceType,
) {
    let map = HeapObject::map(constructor.arrow().arrow().arrow() as *const HeapObject);
    // Check we don't accidentally change one of the existing maps.
    // Constructor function map is always a root map, and thus we don't have to
    // deal with updating the whole transition tree.
    Map::set_instance_type(map.arrow(), constructor_type);
}

#[inline(never)]
pub unsafe fn simple_create_function(
    isolate: *mut Isolate,
    mut name: DirectHandle<String>,
    call: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> Handle<JSFunction> {
    name = String::flatten_isolate_string_direct_handle(isolate, name, AllocationType::Old);
    let fun = create_function_for_builtin_without_prototype(isolate, name, call, len, adapt);
    // Make the resulting JSFunction object fast.
    JSObject::make_prototypes_fast(
        DirectHandle::<Object>::from_handle_js_function(fun),
        WhereToStart::StartAtReceiver,
        isolate,
    );
    SharedFunctionInfo::set_native(JSFunction::shared(fun.arrow().arrow()).arrow(), true);
    fun
}

#[inline(never)]
pub unsafe fn install_function_with_builtin_id(
    isolate: *mut Isolate,
    base: DirectHandle<JSObject>,
    name: *const i8,
    call: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> Handle<JSFunction> {
    let internalized_name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8>::from_s(name),
    ));
    let fun = simple_create_function(isolate, internalized_name, call, len, adapt);
    JSObject::add_property(
        isolate,
        base,
        DirectHandle::<Name>::from_direct_handle(internalized_name),
        DirectHandle::<Object>::from_handle_js_function(fun),
        DONT_ENUM,
    );
    fun
}

#[inline(never)]
pub unsafe fn install_function_at_symbol(
    isolate: *mut Isolate,
    base: DirectHandle<JSObject>,
    symbol: DirectHandle<Symbol>,
    symbol_string: *const i8,
    call: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
    attrs: PropertyAttributes,
) -> Handle<JSFunction> {
    let internalized_symbol = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8>::from_s(symbol_string),
    ));
    let fun = simple_create_function(isolate, internalized_symbol, call, len, adapt);
    JSObject::add_property(
        isolate,
        base,
        DirectHandle::<Name>::from_direct_handle_symbol(symbol),
        DirectHandle::<Object>::from_handle_js_function(fun),
        attrs,
    );
    fun
}

#[inline(never)]
pub unsafe fn simple_install_getter_setter(
    isolate: *mut Isolate,
    base: DirectHandle<JSObject>,
    name: DirectHandle<Name>,
    call_getter: Builtin,
    call_setter: Builtin,
) {
    let getter_name = Name::to_function_name_with_prefix(
        isolate,
        name,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::get_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>)),
    )
    .to_handle_checked();
    let getter =
        DirectHandle::<JSFunction>::from_handle(simple_create_function(isolate, getter_name, call_getter, 0, ADAPT));
    let setter_name = Name::to_function_name_with_prefix(
        isolate,
        name,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::set_string_2(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
    )
    .to_handle_checked();
    let setter =
        DirectHandle::<JSFunction>::from_handle(simple_create_function(isolate, setter_name, call_setter, 1, ADAPT));
    JSObject::define_own_accessor_ignore_attributes_js_object(
        base,
        name,
        DirectHandle::<Object>::from_direct_handle_js_function(getter),
        DirectHandle::<Object>::from_direct_handle_js_function(setter),
        DONT_ENUM,
    )
    .check();
}

pub unsafe fn simple_install_getter_setter_str(
    isolate: *mut Isolate,
    base: DirectHandle<JSObject>,
    name: *const i8,
    call_getter: Builtin,
    call_setter: Builtin,
) {
    simple_install_getter_setter(
        isolate,
        base,
        DirectHandle::<Name>::from_handle_string(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8>::from_s(name),
        )),
        call_getter,
        call_setter,
    );
}

#[inline(never)]
pub unsafe fn simple_install_getter_name(
    isolate: *mut Isolate,
    base: DirectHandle<JSObject>,
    name: DirectHandle<Name>,
    property_name: DirectHandle<Name>,
    call: Builtin,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> Handle<JSFunction> {
    let getter_name = Name::to_function_name_with_prefix(
        isolate,
        name,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::get_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>)),
    )
    .to_handle_checked();
    let getter = simple_create_function(isolate, getter_name, call, 0, adapt);
    let setter = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
    ));
    JSObject::define_own_accessor_ignore_attributes_js_object(
        base,
        property_name,
        DirectHandle::<Object>::from_handle_js_function(getter),
        setter,
        DONT_ENUM,
    )
    .check();
    getter
}

#[inline(never)]
pub unsafe fn simple_install_getter(
    isolate: *mut Isolate,
    base: DirectHandle<JSObject>,
    name: DirectHandle<Name>,
    call: Builtin,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> Handle<JSFunction> {
    simple_install_getter_name(isolate, base, name, name, call, adapt)
}

#[inline(never)]
pub unsafe fn install_constant(
    isolate: *mut Isolate,
    holder: DirectHandle<JSObject>,
    name: *const i8,
    value: DirectHandle<Object>,
) {
    JSObject::add_property(
        isolate,
        holder,
        DirectHandle::<Name>::from_handle_string(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8>::from_s(name),
        )),
        value,
        DONT_DELETE | DONT_ENUM | READ_ONLY,
    );
}

#[inline(never)]
pub unsafe fn install_true_valued_property(isolate: *mut Isolate, holder: DirectHandle<JSObject>, name: *const i8) {
    JSObject::add_property(
        isolate,
        holder,
        DirectHandle::<Name>::from_handle_string(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8>::from_s(name),
        )),
        DirectHandle::<Object>::from_handle_true(FactoryBase::<Factory>::true_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
        NONE,
    );
}

#[inline(never)]
pub unsafe fn install_species_getter(isolate: *mut Isolate, constructor: DirectHandle<JSFunction>) {
    let factory = Isolate::factory(isolate);
    // TODO(adamk): We should be able to share a SharedFunctionInfo
    // between all these JSFunctions.
    simple_install_getter_name(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_function(constructor),
        DirectHandle::<Name>::from_handle_internalized_string(
            FactoryBase::<Factory>::symbol_species_string_2::<Isolate>(factory as *mut FactoryBase<Factory>),
        ),
        DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::species_symbol::<Isolate>(
            factory as *mut FactoryBase<Factory>,
        )),
        builtin::ReturnReceiver,
        ADAPT,
    );
}

#[inline(never)]
pub unsafe fn install_to_string_tag(
    isolate: *mut Isolate,
    holder: DirectHandle<JSObject>,
    value: DirectHandle<String>,
) {
    JSObject::add_property(
        isolate,
        holder,
        DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::to_string_tag_symbol(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        DirectHandle::<Object>::from_direct_handle(value),
        DONT_ENUM | READ_ONLY,
    );
}

pub unsafe fn install_to_string_tag_str(isolate: *mut Isolate, holder: DirectHandle<JSObject>, value: *const i8) {
    install_to_string_tag(
        isolate,
        holder,
        DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8>::from_s(value),
        )),
    );
}

/// Create a map for result objects returned from builtins in such a way that
/// it's exactly the same map as the one produced by object literals. E.g.,
/// iterator result objects have the same map as literals in the form `{value,
/// done}`.
///
/// This way we have better sharing of maps (i.e. less polymorphism) and also
/// make it possible to hit the fast-paths in various builtins (i.e. promises and
/// collections) with user defined iterators.
pub unsafe fn create_literal_object_map_from_cache<const N: usize, const M: i32>(
    isolate: *mut Isolate,
    properties: *const array<DirectHandle<Name>, N>,
) -> DirectHandle<Map> {
    let factory = Isolate::factory(isolate);
    let native_context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
    let mut map = DirectHandle::<Map>::from_handle(Factory::object_literal_map_from_cache(factory, native_context, M));
    for name in rt::values(
        array::<DirectHandle<Name>, N>::begin_const(properties).__i,
        array::<DirectHandle<Name>, N>::end_const(properties).__i,
    ) {
        map = DirectHandle::<Map>::from_handle(
            Map::copy_with_field(
                isolate,
                map,
                name,
                FieldType::any_with_isolate(isolate),
                NONE,
                PropertyConstness::Const,
                Representation::tagged(),
                TransitionFlag::INSERT_TRANSITION,
            )
            .to_handle_checked(),
        );
    }
    map
}

impl Genesis {
    /// Creates the empty function.  Used for creating a context from scratch.
    pub unsafe fn create_empty_function(this: *mut Self) -> DirectHandle<JSFunction> {
        // Allocate the function map first and then patch the prototype later.
        let empty_function_map = Factory::create_function_map(
            Self::factory(this),
            FunctionMode::FUNCTION_WITHOUT_PROTOTYPE,
            MaybeDirectHandle::<JSFunction>::new(),
        );
        Map::set_is_prototype_map(empty_function_map.arrow().arrow().arrow(), true);
        // Allocate the empty function as the prototype for function according to
        // https://tc39.es/ecma262/#sec-properties-of-the-function-prototype-object
        let empty_function = create_function_for_builtin(
            Self::isolate(this),
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            empty_function_map,
            builtin::EmptyFunction,
            0,
            DONT_ADAPT,
        );
        Map::set_constructor(
            empty_function_map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(empty_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_empty_function(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            empty_function.deref(),
        );
        // --- E m p t y ---
        let source =
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::internalize_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"() {}".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
            ));
        let script = DirectHandle::<Script>::from_handle(FactoryBase::<Factory>::new_script(
            Self::factory(this) as *mut FactoryBase<Factory>,
            DirectHandleUndefinedString::from_direct_handle(source),
            ScriptEventType::Create,
        ));
        Script::set_type(script.arrow().arrow().arrow(), ScriptType::Native);
        let infos = DirectHandle::<WeakFixedArray>::from_handle(FactoryBase::<Factory>::new_weak_fixed_array(
            Self::factory(this) as *mut FactoryBase<Factory>,
            2,
            AllocationType::Young,
        ));
        Script::set_infos(script.arrow().arrow().arrow(), infos.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let roots = ReadOnlyRoots::from_isolate(Self::isolate(this));
        let sfi = JSFunction::shared(empty_function.arrow().arrow().arrow());
        SharedFunctionInfo::set_raw_scope_info(
            sfi.arrow(),
            <Tagged<ScopeInfo>>::from_tagged_read_only(roots.empty_function_scope_info()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        SharedFunctionInfo::set_script_isolate_for_sandbox(
            sfi.arrow(),
            IsolateForSandbox::new::<Isolate>(Self::isolate(this)),
            roots,
            script.deref().base,
            1,
            true,
        );
        SharedFunctionInfo::update_function_map_index(sfi.arrow());
        empty_function
    }

    /// Returns the %ThrowTypeError% intrinsic function.
    /// See https://tc39.es/ecma262/#sec-%throwtypeerror% for details.
    pub unsafe fn get_throw_type_error_intrinsic(this: *mut Self) -> DirectHandle<JSFunction> {
        if !(*this).restricted_properties_thrower.is_null() {
            return (*this).restricted_properties_thrower;
        }
        let name = DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            Self::factory(this) as *mut FactoryBase<Factory>,
        ));
        let function = DirectHandle::<JSFunction>::from_handle(create_function_for_builtin_without_prototype(
            Self::isolate(this),
            name,
            builtin::StrictPoisonPillThrower,
            0,
            ADAPT,
        ));
        // %ThrowTypeError% must have a name property with an empty string value. Per
        // spec, ThrowTypeError's name is non-configurable, unlike ordinary functions'
        // name property. To redefine it to be non-configurable, use
        // set_own_property_ignore_attributes.
        JSObject::set_own_property_ignore_attributes(
            DirectHandle::<JSObject>::from_direct_handle_js_function(function),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::name_string(Self::factory(
                this,
            )
                as *mut FactoryBase<Factory>)),
            DirectHandle::<Object>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            DONT_ENUM | DONT_DELETE | READ_ONLY,
        )
        .assert();
        // length needs to be non configurable.
        let value = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_uint(JSFunction::length(function.arrow().arrow().arrow())).base),
            Self::isolate(this),
        );
        JSObject::set_own_property_ignore_attributes(
            DirectHandle::<JSObject>::from_direct_handle_js_function(function),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            value,
            DONT_ENUM | DONT_DELETE | READ_ONLY,
        )
        .assert();
        JSObject::prevent_extensions(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(function),
            ShouldThrow::ThrowOnError,
        )
        .is_nothing();
        JSObject::migrate_slow_to_fast(
            DirectHandle::<JSObject>::from_direct_handle_js_function(function),
            0,
            c"Bootstrapping".as_ptr(),
        );
        (*this).restricted_properties_thrower = function;
        function
    }

    pub unsafe fn create_function_maps(this: *mut Self, empty: DirectHandle<JSFunction>) {
        let factory = Isolate::factory((*this).isolate);
        //
        // Allocate maps for functions without prototype.
        //
        let mut map = Factory::create_function_map(
            factory,
            FunctionMode::FUNCTION_WITHOUT_PROTOTYPE,
            MaybeDirectHandle::<JSFunction>::from_direct_handle(empty),
        );
        Context::set_function_without_prototype_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        map = Factory::create_function_map(
            factory,
            FunctionMode::METHOD_WITH_NAME,
            MaybeDirectHandle::<JSFunction>::from_direct_handle(empty),
        );
        Context::set_method_with_name_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        //
        // Allocate maps for functions with writable prototype.
        //
        map = Factory::create_function_map(
            factory,
            FunctionMode::FUNCTION_WITH_WRITEABLE_PROTOTYPE,
            MaybeDirectHandle::<JSFunction>::from_direct_handle(empty),
        );
        Context::set_function_map(Self::native_context(this).arrow().arrow().arrow() as *mut Context, map.deref());
        map = Factory::create_function_map(
            factory,
            FunctionMode::FUNCTION_WITH_NAME_AND_WRITEABLE_PROTOTYPE,
            MaybeDirectHandle::<JSFunction>::from_direct_handle(empty),
        );
        Context::set_function_with_name_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        //
        // Allocate maps for functions with readonly prototype.
        //
        map = Factory::create_function_map(
            factory,
            FunctionMode::FUNCTION_WITH_READONLY_PROTOTYPE,
            MaybeDirectHandle::<JSFunction>::from_direct_handle(empty),
        );
        Context::set_function_with_readonly_prototype_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        //
        // Allocate map for class functions.
        //
        map = Factory::create_class_function_map(factory, empty);
        Context::set_class_function_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
    }

    pub unsafe fn create_object_function(this: *mut Self, empty_function: DirectHandle<JSFunction>) {
        let factory = Isolate::factory((*this).isolate);
        // --- O b j e c t ---
        let inobject_properties = JSObject::INITIAL_GLOBAL_OBJECT_UNUSED_PROPERTIES_COUNT;
        let instance_size = JSObject::HEADER_SIZE + TAGGED_SIZE * inobject_properties;
        let object_fun = create_function(
            (*this).isolate,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::object_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            instance_types::JS_OBJECT_TYPE,
            instance_size,
            inobject_properties,
            DirectHandle::<UnionNullJSReceiver>::from_handle_null(FactoryBase::<Factory>::null_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::ObjectConstructor,
            1,
            DONT_ADAPT,
        );
        Context::set_object_function(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            object_fun.deref(),
        );
        // Finish setting up Object function's initial map.
        let initial_map = JSFunction::initial_map(object_fun.arrow().arrow().arrow());
        Map::set_elements_kind(initial_map.arrow(), ElementsKind::HOLEY_ELEMENTS);
        // Allocate a new prototype for the object function.
        let object_function_prototype = Factory::new_function_prototype(factory, object_fun);
        let mut map = DirectHandle::<Map>::from_handle(Map::copy(
            Self::isolate(this),
            direct_handle_tagged::<Tagged<Map>, Map>(
                HeapObject::map(object_function_prototype.arrow().arrow().arrow() as *const HeapObject),
                Self::isolate(this),
            ),
            c"EmptyObjectPrototype".as_ptr(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        Map::set_is_prototype_map(map.arrow().arrow().arrow(), true);
        // Ban re-setting Object.prototype.__proto__ to prevent Proxy security bug
        Map::set_is_immutable_proto(map.arrow().arrow().arrow(), true);
        HeapObject::set_map(
            object_function_prototype.arrow().arrow().arrow() as *mut HeapObject,
            Self::isolate(this),
            map.deref(),
        );
        // Complete setting up empty function.
        let empty_function_map = DirectHandle::<Map>::with_object(
            HeapObject::map(empty_function.arrow().arrow().arrow() as *const HeapObject),
            (*this).isolate,
        );
        Map::set_prototype_isolate(
            Self::isolate(this),
            empty_function_map,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(object_function_prototype),
            true,
        );
        Context::set_initial_object_prototype(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            object_function_prototype.deref(),
        );
        JSFunction::set_prototype(
            (*this).isolate,
            object_fun,
            DirectHandle::<Object>::from_direct_handle_js_object(object_function_prototype),
        );
        Map::set_instance_type(
            HeapObject::map(object_function_prototype.arrow().arrow().arrow() as *const HeapObject).arrow(),
            instance_types::JS_OBJECT_PROTOTYPE_TYPE,
        );
        // Set up slow map for Object.create(null) instances without in-object
        // properties.
        let mut map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(object_fun.arrow().arrow().arrow()),
            (*this).isolate,
        );
        map = Map::copy_initial_map_normalized(
            Self::isolate(this),
            map,
            PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
        );
        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_handle_null(FactoryBase::<Factory>::null_value(
                factory as *mut FactoryBase<Factory>,
            )),
            true,
        );
        Context::set_slow_object_with_null_prototype_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        // Set up slow map for literals with too many properties.
        map = DirectHandle::<Map>::from_handle(Map::copy(
            Self::isolate(this),
            map,
            c"slow_object_with_object_prototype_map".as_ptr(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(object_function_prototype),
            true,
        );
        Context::set_slow_object_with_object_prototype_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
    }
}

pub unsafe fn create_non_constructor_map(
    isolate: *mut Isolate,
    function_mode: FunctionMode,
    empty: DirectHandle<JSFunction>,
    prototype: DirectHandle<JSObject>,
) -> DirectHandle<Map> {
    // Ensure the resulting map has prototype slot (it is necessary for storing
    // initial map even when the prototype property is not required).
    // Create a fresh function map instead of calling Map::Copy on an existing
    // function map, as Map::Copy would call notify_leaf_map_layout_change and mark
    // the source map as unstable.
    let map = Factory::create_function_map(
        Isolate::factory(isolate),
        function_mode,
        MaybeDirectHandle::<JSFunction>::from_direct_handle(empty),
    );
    Map::set_is_constructor(map.arrow().arrow().arrow(), false);
    Map::set_prototype_isolate(
        isolate,
        map,
        DirectHandleNullJSPrototype::from_direct_handle_js_object(prototype),
        true,
    );
    map
}

/// Exposed for Wasm bootstrapping.
#[inline(never)]
pub unsafe fn simple_install_function(
    isolate: *mut Isolate,
    base: DirectHandle<JSObject>,
    name: *const i8,
    call: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
    attrs: PropertyAttributes,
) -> Handle<JSFunction> {
    // Although function name does not have to be internalized the property name
    // will be internalized during property addition anyway, so do it here now.
    let internalized_name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8>::from_s(name),
    ));
    let fun = simple_create_function(isolate, internalized_name, call, len, adapt);
    JSObject::add_property(
        isolate,
        base,
        DirectHandle::<Name>::from_direct_handle(internalized_name),
        DirectHandle::<Object>::from_handle_js_function(fun),
        attrs,
    );
    fun
}

impl Genesis {
    pub unsafe fn create_iterator_maps(this: *mut Self, empty: DirectHandle<JSFunction>) {
        // Create iterator-related meta-objects.
        let iterator_prototype = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Self::factory(this),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(Self::isolate(this))),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        install_function_at_symbol(
            Self::isolate(this),
            iterator_prototype,
            DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::iterator_symbol(
                Self::factory(this) as *mut FactoryBase<Factory>
            )),
            c"[Symbol.iterator]".as_ptr(),
            builtin::ReturnReceiver,
            0,
            ADAPT,
            DONT_ENUM,
        );
        Context::set_initial_iterator_prototype(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            iterator_prototype.deref(),
        );
        let _cmp = cmp_ne_impl_usize(
            HeapObject::map(iterator_prototype.arrow().arrow().arrow() as *const HeapObject).base.base.ptr(),
            HeapObject::map(Isolate::initial_object_prototype((*this).isolate).arrow().arrow() as *const HeapObject)
                .base
                .base
                .ptr(),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"iterator_prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()"
        );
        Map::set_instance_type(
            HeapObject::map(iterator_prototype.arrow().arrow().arrow() as *const HeapObject).arrow(),
            instance_types::JS_ITERATOR_PROTOTYPE_TYPE,
        );
        let generator_object_prototype = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Self::factory(this),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(Self::isolate(this))),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        Context::set_initial_generator_prototype(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            generator_object_prototype.deref(),
        );
        JSObject::force_set_prototype(
            Self::isolate(this),
            generator_object_prototype,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(iterator_prototype),
        );
        let generator_function_prototype = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Self::factory(this),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(Self::isolate(this))),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::force_set_prototype(
            Self::isolate(this),
            generator_function_prototype,
            DirectHandleNullJSPrototype::from_direct_handle_js_function(empty),
        );
        install_to_string_tag_str(Self::isolate(this), generator_function_prototype, c"GeneratorFunction".as_ptr());
        JSObject::add_property(
            Self::isolate(this),
            generator_function_prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::prototype_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_object(generator_object_prototype),
            DONT_ENUM | READ_ONLY,
        );
        JSObject::add_property(
            Self::isolate(this),
            generator_object_prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::constructor_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_object(generator_function_prototype),
            DONT_ENUM | READ_ONLY,
        );
        install_to_string_tag_str(Self::isolate(this), generator_object_prototype, c"Generator".as_ptr());
        simple_install_function(
            Self::isolate(this),
            generator_object_prototype,
            c"next".as_ptr(),
            builtin::GeneratorPrototypeNext,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            generator_object_prototype,
            c"return".as_ptr(),
            builtin::GeneratorPrototypeReturn,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            generator_object_prototype,
            c"throw".as_ptr(),
            builtin::GeneratorPrototypeThrow,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Internal version of generator_prototype_next, flagged as non-native such
        // that it doesn't show up in Error traces.
        let generator_next_internal = DirectHandle::<JSFunction>::from_handle(simple_create_function(
            Self::isolate(this),
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::next_string::<Isolate>(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            builtin::GeneratorPrototypeNext,
            1,
            DONT_ADAPT,
        ));
        SharedFunctionInfo::set_native(
            JSFunction::shared(generator_next_internal.arrow().arrow().arrow()).arrow(),
            false,
        );
        Context::set_generator_next_internal(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            generator_next_internal.deref(),
        );
        // Internal version of async module functions, flagged as non-native such
        // that they don't show up in Error traces.
        let async_module_evaluate_internal = DirectHandle::<JSFunction>::from_handle(simple_create_function(
            Self::isolate(this),
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::next_string::<Isolate>(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            builtin::AsyncModuleEvaluate,
            1,
            DONT_ADAPT,
        ));
        SharedFunctionInfo::set_native(
            JSFunction::shared(async_module_evaluate_internal.arrow().arrow().arrow()).arrow(),
            false,
        );
        Context::set_async_module_evaluate_internal(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            async_module_evaluate_internal.deref(),
        );
        // Create maps for generator functions and their prototypes.  Store those
        // maps in the native context. The "prototype" property descriptor is
        // writable, non-enumerable, and non-configurable (as per ES6 draft
        // 04-14-15, section 25.2.4.3).
        // Generator functions do not have "caller" or "arguments" accessors.
        let mut map = create_non_constructor_map(
            Self::isolate(this),
            FunctionMode::FUNCTION_WITH_WRITEABLE_PROTOTYPE,
            empty,
            generator_function_prototype,
        );
        Context::set_generator_function_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        map = create_non_constructor_map(
            Self::isolate(this),
            FunctionMode::FUNCTION_WITH_NAME_AND_WRITEABLE_PROTOTYPE,
            empty,
            generator_function_prototype,
        );
        Context::set_generator_function_with_name_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        DirectHandle::<JSFunction>::with_object(
            Context::object_function(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let generator_object_prototype_map = DirectHandle::<Map>::from_handle(Map::create(Self::isolate(this), 0));
        Map::set_prototype_isolate(
            Self::isolate(this),
            generator_object_prototype_map,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(generator_object_prototype),
            true,
        );
        Context::set_generator_object_prototype_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            generator_object_prototype_map.deref(),
        );
    }

    pub unsafe fn create_async_iterator_maps(this: *mut Self, empty: DirectHandle<JSFunction>) {
        // %AsyncIteratorPrototype%
        // https://tc39.es/proposal-async-iteration/#sec-asynciteratorprototype
        let async_iterator_prototype = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Self::factory(this),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(Self::isolate(this))),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        install_function_at_symbol(
            Self::isolate(this),
            async_iterator_prototype,
            DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::async_iterator_symbol::<Isolate>(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.asyncIterator]".as_ptr(),
            builtin::ReturnReceiver,
            0,
            ADAPT,
            DONT_ENUM,
        );
        Context::set_initial_async_iterator_prototype(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            async_iterator_prototype.deref(),
        );
        // %AsyncFromSyncIteratorPrototype%
        // https://tc39.es/proposal-async-iteration/#sec-%asyncfromsynciteratorprototype%-object
        let async_from_sync_iterator_prototype = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Self::factory(this),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(Self::isolate(this))),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        simple_install_function(
            Self::isolate(this),
            async_from_sync_iterator_prototype,
            c"next".as_ptr(),
            builtin::AsyncFromSyncIteratorPrototypeNext,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            async_from_sync_iterator_prototype,
            c"return".as_ptr(),
            builtin::AsyncFromSyncIteratorPrototypeReturn,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            async_from_sync_iterator_prototype,
            c"throw".as_ptr(),
            builtin::AsyncFromSyncIteratorPrototypeThrow,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        install_to_string_tag_str(
            Self::isolate(this),
            async_from_sync_iterator_prototype,
            c"Async-from-Sync Iterator".as_ptr(),
        );
        JSObject::force_set_prototype(
            Self::isolate(this),
            async_from_sync_iterator_prototype,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(async_iterator_prototype),
        );
        let async_from_sync_iterator_map =
            DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
                Self::factory(this),
                instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE,
                size_of::<JSAsyncFromSyncIterator>() as i32,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                AllocationType::Map,
            ));
        Map::set_prototype_isolate(
            Self::isolate(this),
            async_from_sync_iterator_map,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(async_from_sync_iterator_prototype),
            true,
        );
        Context::set_async_from_sync_iterator_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            async_from_sync_iterator_map.deref(),
        );
        // Async Generators
        let async_generator_object_prototype = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Self::factory(this),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(Self::isolate(this))),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let async_generator_function_prototype = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Self::factory(this),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(Self::isolate(this))),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        // %async_generator% / %AsyncGeneratorFunction%.prototype
        JSObject::force_set_prototype(
            Self::isolate(this),
            async_generator_function_prototype,
            DirectHandleNullJSPrototype::from_direct_handle_js_function(empty),
        );
        // The value of AsyncGeneratorFunction.prototype.prototype is the
        //     %AsyncGeneratorPrototype% intrinsic object.
        // This property has the attributes
        //     { [[Writable]]: false, [[Enumerable]]: false, [[Configurable]]: true }.
        JSObject::add_property(
            Self::isolate(this),
            async_generator_function_prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::prototype_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_object(async_generator_object_prototype),
            DONT_ENUM | READ_ONLY,
        );
        JSObject::add_property(
            Self::isolate(this),
            async_generator_object_prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::constructor_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_object(async_generator_function_prototype),
            DONT_ENUM | READ_ONLY,
        );
        install_to_string_tag_str(
            Self::isolate(this),
            async_generator_function_prototype,
            c"AsyncGeneratorFunction".as_ptr(),
        );
        // %AsyncGeneratorPrototype%
        JSObject::force_set_prototype(
            Self::isolate(this),
            async_generator_object_prototype,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(async_iterator_prototype),
        );
        Context::set_initial_async_generator_prototype(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            async_generator_object_prototype.deref(),
        );
        install_to_string_tag_str(Self::isolate(this), async_generator_object_prototype, c"AsyncGenerator".as_ptr());
        simple_install_function(
            Self::isolate(this),
            async_generator_object_prototype,
            c"next".as_ptr(),
            builtin::AsyncGeneratorPrototypeNext,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            async_generator_object_prototype,
            c"return".as_ptr(),
            builtin::AsyncGeneratorPrototypeReturn,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            async_generator_object_prototype,
            c"throw".as_ptr(),
            builtin::AsyncGeneratorPrototypeThrow,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Create maps for generator functions and their prototypes.  Store those
        // maps in the native context. The "prototype" property descriptor is
        // writable, non-enumerable, and non-configurable (as per ES6 draft
        // 04-14-15, section 25.2.4.3).
        // Async Generator functions do not have "caller" or "arguments" accessors.
        let mut map = create_non_constructor_map(
            Self::isolate(this),
            FunctionMode::FUNCTION_WITH_WRITEABLE_PROTOTYPE,
            empty,
            async_generator_function_prototype,
        );
        Context::set_async_generator_function_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        map = create_non_constructor_map(
            Self::isolate(this),
            FunctionMode::FUNCTION_WITH_NAME_AND_WRITEABLE_PROTOTYPE,
            empty,
            async_generator_function_prototype,
        );
        Context::set_async_generator_function_with_name_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        DirectHandle::<JSFunction>::with_object(
            Context::object_function(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let async_generator_object_prototype_map =
            DirectHandle::<Map>::from_handle(Map::create(Self::isolate(this), 0));
        Map::set_prototype_isolate(
            Self::isolate(this),
            async_generator_object_prototype_map,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(async_generator_object_prototype),
            true,
        );
        Context::set_async_generator_object_prototype_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            async_generator_object_prototype_map.deref(),
        );
    }

    pub unsafe fn create_async_function_maps(this: *mut Self, empty: DirectHandle<JSFunction>) {
        // %AsyncFunctionPrototype% intrinsic
        let async_function_prototype = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Self::factory(this),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(Self::isolate(this))),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::force_set_prototype(
            Self::isolate(this),
            async_function_prototype,
            DirectHandleNullJSPrototype::from_direct_handle_js_function(empty),
        );
        install_to_string_tag_str(Self::isolate(this), async_function_prototype, c"AsyncFunction".as_ptr());
        let mut map = Factory::create_function_map(
            Self::factory(this),
            FunctionMode::FUNCTION_WITHOUT_PROTOTYPE,
            MaybeDirectHandle::<JSFunction>::from_direct_handle(empty),
        );
        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(async_function_prototype),
            true,
        );
        Context::set_async_function_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        map = Factory::create_function_map(
            Self::factory(this),
            FunctionMode::METHOD_WITH_NAME,
            MaybeDirectHandle::<JSFunction>::from_direct_handle(empty),
        );
        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(async_function_prototype),
            true,
        );
        Context::set_async_function_with_name_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
    }

    pub unsafe fn create_js_proxy_maps(this: *mut Self) {
        // Allocate maps for all Proxy types.
        // Next to the default proxy, we need maps indicating callable and
        // constructable proxies.
        let proxy_map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            Self::factory(this),
            instance_types::JS_PROXY_TYPE,
            JSProxy::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_is_dictionary_map(proxy_map.arrow().arrow().arrow(), true);
        Map::set_may_have_interesting_properties(proxy_map.arrow().arrow().arrow(), true);
        Context::set_proxy_map(Self::native_context(this).arrow().arrow().arrow() as *mut Context, proxy_map.deref());
        Map::set_constructor(
            proxy_map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(
                Context::object_function(Self::native_context(this).arrow().arrow().arrow() as *const Context)
                    .base
                    .base,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let proxy_callable_map = DirectHandle::<Map>::from_handle(Map::copy(
            (*this).isolate,
            proxy_map,
            c"callable Proxy".as_ptr(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        Map::set_is_callable(proxy_callable_map.arrow().arrow().arrow(), true);
        Context::set_proxy_callable_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            proxy_callable_map.deref(),
        );
        Map::set_constructor(
            proxy_callable_map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(
                Context::function_function(Self::native_context(this).arrow().arrow().arrow() as *const Context)
                    .base
                    .base,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let proxy_constructor_map = DirectHandle::<Map>::from_handle(Map::copy(
            (*this).isolate,
            proxy_callable_map,
            c"constructor Proxy".as_ptr(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        Map::set_is_constructor(proxy_constructor_map.arrow().arrow().arrow(), true);
        Context::set_proxy_constructor_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            proxy_constructor_map.deref(),
        );
        let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            Self::factory(this),
            instance_types::JS_OBJECT_TYPE,
            JSProxyRevocableResult::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            2,
            AllocationType::Map,
        ));
        Map::ensure_descriptor_slack((*this).isolate, map, 2);
        // proxy
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::proxy_string_2::<Isolate>(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            JSProxyRevocableResult::PROXY_OFFSET,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // revoke
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::revoke_string::<Isolate>(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            JSProxyRevocableResult::REVOKE_OFFSET,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_handle_js_object(Isolate::initial_object_prototype(Self::isolate(this))),
            true,
        );
        Map::set_constructor(
            map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(
                Context::object_function(Self::native_context(this).arrow().arrow().arrow() as *const Context)
                    .base
                    .base,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_proxy_revocable_result_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
    }
}

pub unsafe fn initialize_js_array_maps(
    isolate: *mut Isolate,
    native_context: DirectHandle<Context>,
    initial_map: DirectHandle<Map>,
) {
    // Replace all of the cached initial array maps in the native context with
    // the appropriate transitioned elements kind maps.
    let mut current_map = initial_map;
    let kind = Map::elements_kind(current_map.arrow().arrow().arrow());
    Context::set_no_cell_tag::<ReleaseStoreTag>(
        native_context.arrow().arrow().arrow(),
        Context::array_map_index(kind),
        TaggedObject::from_tagged_impl(current_map.deref().base.base),
        RELEASE_STORE,
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    let mut i = get_sequence_index_from_fast_elements_kind(kind).wrapping_add(1);
    while i < FAST_ELEMENTS_KIND_COUNT {
        let next_kind = get_fast_elements_kind_from_sequence_index(i);
        let maybe_elements_transition =
            Map::elements_transition_map(current_map.arrow().arrow().arrow(), isolate, ConcurrencyMode::Synchronous);
        let new_map: DirectHandle<Map> = if !maybe_elements_transition.base.is_null() {
            direct_handle_tagged::<Tagged<Map>, Map>(maybe_elements_transition, isolate)
        } else {
            DirectHandle::<Map>::from_handle(Map::copy_as_elements_kind(
                isolate,
                current_map,
                next_kind,
                TransitionFlag::INSERT_TRANSITION,
            ))
        };
        Context::set_no_cell_tag::<ReleaseStoreTag>(
            native_context.arrow().arrow().arrow(),
            Context::array_map_index(next_kind),
            TaggedObject::from_tagged_impl(new_map.deref().base.base),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        current_map = new_map;
        i += 1;
    }
}

impl Genesis {
    /// Creates some basic objects. Used for creating a context from scratch.
    pub unsafe fn create_roots(this: *mut Self) {
        // Allocate the native context FixedArray first and then patch the
        // closure and extension object later (we need the empty function
        // and the global object, but in order to create those, we need the
        // native context).
        (*this).native_context =
            DirectHandle::<NativeContext>::from_handle(Factory::new_native_context(Self::factory(this)));
        Heap::add_to_weak_native_context_list(
            Isolate::heap(Self::isolate(this)),
            <Tagged<Context>>::from_tagged::<NativeContext>(Self::native_context(this).deref()),
        );
        Isolate::set_context(
            Self::isolate(this),
            <Tagged<Context>>::from_tagged::<NativeContext>(Self::native_context(this).deref()),
        );
    }

    /// The native context has a ScriptContextTable that store declarative bindings
    /// made in script scopes.  Add a "this" binding to that table pointing to the
    /// global proxy.
    pub unsafe fn install_global_this_binding(this: *mut Self) {
        let scope_info =
            DirectHandle::<ScopeInfo>::from_handle(FactoryBase::<Factory>::global_this_binding_scope_info::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            ));
        let context = Factory::new_script_context(Self::factory(this), Self::native_context(this), scope_info);
        // Go ahead and hook it up while we're at it.
        let slot = ScopeInfo::receiver_context_slot_index(scope_info.arrow().arrow().arrow());
        Context::set_no_cell(
            context.arrow().arrow().arrow(),
            slot,
            TaggedObject::from_tagged_impl(
                NativeContext::global_proxy(Self::native_context(this).arrow().arrow().arrow()).base.base,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let script_contexts = Handle::<ScriptContextTable>::with_object(
            Context::script_context_table(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let new_script_contexts = DirectHandle::<ScriptContextTable>::from_handle(ScriptContextTable::add(
            Self::isolate(this),
            script_contexts,
            context,
            false,
        ));
        Context::set_script_context_table(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            new_script_contexts.deref(),
        );
    }

    /// Creates the global objects using the global proxy and the template passed
    /// in through the API.  We call this regardless of whether we are building a
    /// context from scratch or using a deserialized one from the context snapshot
    /// but in the latter case we don't use the objects it produces directly, as
    /// we have to use the deserialized ones that are linked together with the
    /// rest of the context snapshot. At the end we link the global proxy and the
    /// context to each other.
    pub unsafe fn create_new_globals(
        this: *mut Self,
        global_proxy_template: Local<ObjectTemplate>,
        global_proxy: DirectHandle<JSGlobalProxy>,
    ) -> DirectHandle<JSGlobalObject> {
        // The argument global_proxy_template aka data is an ObjectTemplateInfo.
        // It has a constructor pointer that points at global_constructor which is a
        // FunctionTemplateInfo.
        // The global_proxy_constructor is used to (re)initialize the
        // global_proxy. The global_proxy_constructor also has a prototype_template
        // pointer that points at js_global_object_template which is an
        // ObjectTemplateInfo.
        // That in turn has a constructor pointer that points at
        // js_global_object_constructor which is a FunctionTemplateInfo.
        // js_global_object_constructor is used to make js_global_object_function
        // js_global_object_function is used to make the new global_object.
        //
        // --- G l o b a l ---
        // Step 1: Create a fresh JSGlobalObject.
        let mut js_global_object_template = DirectHandle::<ObjectTemplateInfo>::new();
        if !global_proxy_template.base.base.is_empty() {
            // Get prototype template of the global_proxy_template.
            let data = Utils::open_direct_handle_object_template(Local::<ObjectTemplate>::deref(
                &raw const global_proxy_template,
            ));
            let global_constructor = DirectHandle::<FunctionTemplateInfo>::with_object(
                cast::<
                    TaggedFunctionTemplateInfoUndefined,
                    Tagged<FunctionTemplateInfo>,
                    FunctionTemplateInfo,
                    Union<FunctionTemplateInfo, Undefined>,
                >(ObjectTemplateInfo::constructor(data.arrow().arrow().arrow())),
                Self::isolate(this),
            );
            let proto_template = DirectHandle::<Object>::with_object_object(
                TaggedObject::from_tagged_impl(
                    FunctionTemplateInfo::get_prototype_template(global_constructor.arrow().arrow().arrow()).base.base,
                ),
                Self::isolate(this),
            );
            if !is_undefined_object(proto_template.deref_object()) {
                js_global_object_template =
                    cast::<DirectHandle<Object>, DirectHandle<ObjectTemplateInfo>, ObjectTemplateInfo, Object>(
                        proto_template,
                    );
            }
        }
        let js_global_object_function: DirectHandle<JSFunction> = if js_global_object_template.is_null() {
            let name = DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ));
            let prototype = Factory::new_function_prototype(
                Self::factory(this),
                DirectHandle::<JSFunction>::from_handle(Isolate::object_function(Self::isolate(this))),
            );
            create_function_for_builtin_with_prototype(
                Self::isolate(this),
                name,
                builtin::Illegal,
                DirectHandle::<UnionNullJSReceiver>::from_direct_handle_js_object(prototype),
                instance_types::JS_GLOBAL_OBJECT_TYPE,
                JSGlobalObject::HEADER_SIZE,
                0,
                MutableMode::MUTABLE,
                0,
                DONT_ADAPT,
            )
        } else {
            let js_global_object_constructor = DirectHandle::<FunctionTemplateInfo>::with_object(
                cast::<
                    TaggedFunctionTemplateInfoUndefined,
                    Tagged<FunctionTemplateInfo>,
                    FunctionTemplateInfo,
                    Union<FunctionTemplateInfo, Undefined>,
                >(ObjectTemplateInfo::constructor(js_global_object_template.arrow().arrow().arrow())),
                Self::isolate(this),
            );
            DirectHandle::<JSFunction>::from_handle(ApiNatives::create_api_function(
                Self::isolate(this),
                DirectHandle::<NativeContext>::from_handle(Isolate::native_context(Self::isolate(this))),
                js_global_object_constructor,
                DirectHandle::<Object>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
                instance_types::JS_GLOBAL_OBJECT_TYPE,
                MaybeDirectHandle::<Name>::new(),
            ))
        };
        Map::set_is_prototype_map(
            JSFunction::initial_map(js_global_object_function.arrow().arrow().arrow()).arrow(),
            true,
        );
        Map::set_is_dictionary_map(
            JSFunction::initial_map(js_global_object_function.arrow().arrow().arrow()).arrow(),
            true,
        );
        Map::set_may_have_interesting_properties(
            JSFunction::initial_map(js_global_object_function.arrow().arrow().arrow()).arrow(),
            true,
        );
        let global_object = DirectHandle::<JSGlobalObject>::from_handle(Factory::new_js_global_object(
            Self::factory(this),
            js_global_object_function,
        ));
        // Step 2: (re)initialize the global proxy object.
        let global_proxy_function: DirectHandle<JSFunction> = if global_proxy_template.base.base.is_empty() {
            let name = DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ));
            create_function_for_builtin_with_prototype(
                Self::isolate(this),
                name,
                builtin::Illegal,
                DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
                instance_types::JS_GLOBAL_PROXY_TYPE,
                JSGlobalProxy::size_with_embedder_fields(0),
                0,
                MutableMode::MUTABLE,
                0,
                DONT_ADAPT,
            )
        } else {
            let data = Utils::open_direct_handle_object_template(Local::<ObjectTemplate>::deref(
                &raw const global_proxy_template,
            ));
            let global_constructor = DirectHandle::<FunctionTemplateInfo>::with_object(
                cast::<
                    TaggedFunctionTemplateInfoUndefined,
                    Tagged<FunctionTemplateInfo>,
                    FunctionTemplateInfo,
                    Union<FunctionTemplateInfo, Undefined>,
                >(ObjectTemplateInfo::constructor(data.arrow().arrow().arrow())),
                Self::isolate(this),
            );
            DirectHandle::<JSFunction>::from_handle(ApiNatives::create_api_function(
                Self::isolate(this),
                DirectHandle::<NativeContext>::from_handle(Isolate::native_context(Self::isolate(this))),
                global_constructor,
                DirectHandle::<Object>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
                instance_types::JS_GLOBAL_PROXY_TYPE,
                MaybeDirectHandle::<Name>::new(),
            ))
        };
        Map::set_is_access_check_needed(
            JSFunction::initial_map(global_proxy_function.arrow().arrow().arrow()).arrow(),
            true,
        );
        Map::set_may_have_interesting_properties(
            JSFunction::initial_map(global_proxy_function.arrow().arrow().arrow()).arrow(),
            true,
        );
        Context::set_global_proxy_function(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            global_proxy_function.deref(),
        );
        // Set the global object as the (hidden) __proto__ of the global proxy after
        // configure_global_object
        Factory::reinitialize_js_global_proxy(Self::factory(this), global_proxy, global_proxy_function);
        // Set up the pointer back from the global object to the global proxy.
        JSGlobalObject::set_global_proxy(
            global_object.arrow().arrow().arrow(),
            global_proxy.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        JSGlobalObject::set_global_proxy_for_api(
            global_object.arrow().arrow().arrow(),
            global_proxy.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Set the native context of the global proxy.
        HeapObject::set_map(
            HeapObject::map(global_proxy.arrow().arrow().arrow() as *const HeapObject).arrow() as *mut HeapObject,
            Self::isolate(this),
            Context::meta_map(Self::native_context(this).arrow().arrow().arrow() as *const Context),
        );
        // Set the global proxy of the native context. If the native context has been
        // deserialized, the global proxy is already correctly set up by the
        // deserializer. Otherwise it's undefined.
        Context::set_global_proxy_object(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            global_proxy.deref(),
        );
        global_object
    }

    /// Hooks the given global proxy into the context in the case we do not
    /// replace the global object from the deserialized native context.
    pub unsafe fn hook_up_global_proxy(this: *mut Self, global_proxy: DirectHandle<JSGlobalProxy>) {
        // Re-initialize the global proxy with the global proxy function from the
        // snapshot, and then set up the link to the native context.
        let global_proxy_function = DirectHandle::<JSFunction>::with_object(
            Context::global_proxy_function(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        Factory::reinitialize_js_global_proxy(Self::factory(this), global_proxy, global_proxy_function);
        let global_object = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSGlobalObject>, Tagged<JSObject>, JSObject, JSGlobalObject>(NativeContext::global_object(
                Self::native_context(this).arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        JSObject::force_set_prototype(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_global_proxy(global_proxy),
            DirectHandleNullJSPrototype::from_direct_handle_js_object(global_object),
        );
        HeapObject::set_map(
            HeapObject::map(global_proxy.arrow().arrow().arrow() as *const HeapObject).arrow() as *mut HeapObject,
            Self::isolate(this),
            Context::meta_map(Self::native_context(this).arrow().arrow().arrow() as *const Context),
        );
    }

    /// Similarly, we want to use the global that has been created by the templates
    /// passed through the API.  The global from the snapshot is detached from the
    /// other objects in the snapshot.
    pub unsafe fn hook_up_global_object(this: *mut Self, global_object: DirectHandle<JSGlobalObject>) {
        let global_object_from_snapshot = DirectHandle::<JSGlobalObject>::with_object(
            cast::<TaggedHeapObject, Tagged<JSGlobalObject>, JSGlobalObject, HeapObject>(Context::extension(
                Self::native_context(this).arrow().arrow().arrow() as *const Context,
            )),
            Self::isolate(this),
        );
        Context::set_extension(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            global_object.deref().base,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_security_token(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            TaggedObject::from_tagged_impl(global_object.deref().base.base),
        );
        Self::transfer_named_properties(
            this,
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global_object_from_snapshot),
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global_object),
        );
        if JSObject::has_dictionary_elements(
            cast::<DirectHandle<JSGlobalObject>, DirectHandle<JSObject>, JSObject, JSGlobalObject>(
                global_object_from_snapshot,
            )
            .arrow()
            .arrow()
            .arrow(),
        ) {
            JSObject::normalize_elements(
                Self::isolate(this),
                DirectHandle::<JSObject>::from_direct_handle_js_global_object(global_object),
            );
        }
        Self::transfer_indexed_properties(
            this,
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global_object_from_snapshot),
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global_object),
        );
    }
}

/// See https://tc39.es/ecma262/#sec-ordinarycreatefromconstructor for details
/// about intrinsicDefaultProto concept. In short it's about using proper
/// prototype object from constructor's realm when the constructor has
/// non-instance prototype.
pub unsafe fn install_with_intrinsic_default_proto(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    context_index: i32,
) {
    let index = DirectHandle::<Smi>::with_object_smi(Smi::from_int(context_index), isolate);
    JSObject::add_property(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_function(function),
        DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::native_context_index_symbol::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        DirectHandle::<Object>::from_direct_handle_smi(index),
        NONE,
    );
    NativeContext::set(
        Isolate::native_context(isolate).arrow().arrow(),
        context_index,
        TaggedObject::from_tagged_impl(function.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
        RELEASE_STORE,
    );
}

/// Exposed for Wasm bootstrapping.
#[inline(never)]
pub unsafe fn install_error(
    isolate: *mut Isolate,
    global: DirectHandle<JSObject>,
    name: DirectHandle<String>,
    context_index: i32,
    error_constructor: Builtin,
    error_function_length: i32,
) {
    let factory = Isolate::factory(isolate);
    // Most Error objects consist of a message, a stack trace, and possibly a
    // cause. Reserve three in-object properties for these.
    let in_object_properties: i32 = 3;
    let error_object_size = JSObject::HEADER_SIZE + in_object_properties * TAGGED_SIZE;
    let error_fun = install_function(
        isolate,
        global,
        name,
        instance_types::JS_ERROR_TYPE,
        error_object_size,
        in_object_properties,
        DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
            factory as *mut FactoryBase<Factory>,
        )),
        error_constructor,
        error_function_length,
        DONT_ADAPT,
    );
    if context_index == ContextField::ERROR_FUNCTION_INDEX as i32 {
        simple_install_function(
            isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(error_fun),
            c"captureStackTrace".as_ptr(),
            builtin::ErrorCaptureStackTrace,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(error_fun),
            c"isError".as_ptr(),
            builtin::ErrorIsError,
            1,
            ADAPT,
            DONT_ENUM,
        );
    }
    install_with_intrinsic_default_proto(isolate, error_fun, context_index);
    // Setup %XXXErrorPrototype%.
    let prototype = DirectHandle::<JSObject>::with_object(
        cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
            error_fun.arrow().arrow().arrow(),
        )),
        isolate,
    );
    JSObject::add_property(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::name_string(
            factory as *mut FactoryBase<Factory>,
        )),
        DirectHandle::<Object>::from_direct_handle(name),
        DONT_ENUM,
    );
    JSObject::add_property(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::message_string::<Isolate>(
            factory as *mut FactoryBase<Factory>,
        )),
        DirectHandle::<Object>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            factory as *mut FactoryBase<Factory>,
        )),
        DONT_ENUM,
    );
    if context_index == ContextField::ERROR_FUNCTION_INDEX as i32 {
        let to_string_fun = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            isolate,
            prototype,
            c"toString".as_ptr(),
            builtin::ErrorPrototypeToString,
            0,
            ADAPT,
            DONT_ENUM,
        ));
        Context::set_error_to_string(
            Isolate::native_context(isolate).arrow().arrow() as *mut Context,
            to_string_fun.deref(),
        );
        Context::set_initial_error_prototype(
            Isolate::native_context(isolate).arrow().arrow() as *mut Context,
            prototype.deref(),
        );
    } else {
        let global_error = DirectHandle::<JSFunction>::from_handle(Isolate::error_function(isolate));
        check!(
            JSReceiver::set_prototype(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_function(error_fun),
                DirectHandle::<Object>::from_direct_handle_js_function(global_error),
                false,
                ShouldThrow::ThrowOnError
            )
            .from_maybe(&false),
            c"JSReceiver::SetPrototype(isolate, error_fun, global_error, false, kThrowOnError) .FromMaybe(false)"
        );
        check!(JSReceiver::set_prototype(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(prototype), DirectHandle::<Object>::from_direct_handle_js_any(direct_handle_tagged::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt>(JSFunction::prototype(global_error.arrow().arrow().arrow()), isolate)), false, ShouldThrow::ThrowOnError).from_maybe(&false), c"JSReceiver::SetPrototype( isolate, prototype, direct_handle(global_error->prototype(), isolate), false, kThrowOnError) .FromMaybe(false)");
    }
    let initial_map =
        DirectHandle::<Map>::with_object(JSFunction::initial_map(error_fun.arrow().arrow().arrow()), isolate);
    Map::ensure_descriptor_slack(isolate, initial_map, 3);
    let js_error_error_stack_symbol_offset = Map::get_in_object_property_offset(initial_map.arrow().arrow().arrow(), 0);
    let js_error_error_message_symbol_offset =
        Map::get_in_object_property_offset(initial_map.arrow().arrow().arrow(), 1);
    // error_stack_symbol
    let mut d = Descriptor::data_field_isolate(
        isolate,
        DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::error_stack_symbol::<Isolate>(
            factory as *mut FactoryBase<Factory>,
        )),
        js_error_error_stack_symbol_offset,
        DONT_ENUM,
        Representation::tagged(),
        true,
    );
    Map::append_descriptor(initial_map.arrow().arrow().arrow(), isolate, &raw mut d);
    // error_message_symbol
    let mut d = Descriptor::data_field_isolate(
        isolate,
        DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::error_message_symbol::<Isolate>(
            factory as *mut FactoryBase<Factory>,
        )),
        js_error_error_message_symbol_offset,
        DONT_ENUM,
        Representation::tagged(),
        true,
    );
    Map::append_descriptor(initial_map.arrow().arrow().arrow(), isolate, &raw mut d);
    // stack
    let new_pair = DirectHandle::<AccessorPair>::from_handle(FactoryBase::<Factory>::new_accessor_pair(
        factory as *mut FactoryBase<Factory>,
    ));
    AccessorPair::set_getter(
        new_pair.arrow().arrow().arrow(),
        TaggedObject::from_tagged_impl(Factory::error_stack_getter_fun_template(factory).deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    AccessorPair::set_setter(
        new_pair.arrow().arrow().arrow(),
        TaggedObject::from_tagged_impl(Factory::error_stack_setter_fun_template(factory).deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    let mut d = Descriptor::accessor_constant(
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::stack_string::<Isolate>(
            factory as *mut FactoryBase<Factory>,
        )),
        DirectHandle::<Object>::from_direct_handle_accessor_pair(new_pair),
        DONT_ENUM,
    );
    Map::append_descriptor(initial_map.arrow().arrow().arrow(), isolate, &raw mut d);
}

pub unsafe fn initialize_temporal(isolate: *mut Isolate) -> Handle<JSObject> {
    let native_context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
    // Already initialized?
    let maybe_temporal = Handle::<HeapObject>::with_object_heap_object(
        Context::temporal_object(native_context.arrow().arrow().arrow() as *const Context),
        isolate,
    );
    if is_js_object_heap_object(maybe_temporal.deref_heap_object()) {
        return cast::<Handle<HeapObject>, Handle<JSObject>, JSObject, HeapObject>(maybe_temporal);
    }
    Isolate::count_usage(isolate, UseCounterFeature::TemporalObject);
    // -- T e m p o r a l
    // https://tc39.es/ecma262/#sec-temporal-objects
    let temporal = Factory::new_js_object(
        Isolate::factory(isolate),
        DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
        AllocationType::Old,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    // The initial value of the @@toStringTag property is the string value
    // *"Temporal"*.
    // https://github.com/tc39/proposal-temporal/issues/1539
    install_to_string_tag_str(isolate, DirectHandle::<JSObject>::from_handle(temporal), c"Temporal".as_ptr());
    // -- N o w
    // https://tc39.es/ecma262/#sec-temporal-now-object
    let now = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
        Isolate::factory(isolate),
        DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
        AllocationType::Old,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    JSObject::add_property_str(
        isolate,
        DirectHandle::<JSObject>::from_handle(temporal),
        c"Now".as_ptr(),
        DirectHandle::<Object>::from_direct_handle_js_object(now),
        DONT_ENUM,
    );
    install_to_string_tag_str(isolate, now, c"Temporal.Now".as_ptr());
    simple_install_function(isolate, now, c"instant".as_ptr(), builtin::TemporalNowInstant, 0, DONT_ADAPT, DONT_ENUM);
    simple_install_function(
        isolate,
        now,
        c"timeZoneId".as_ptr(),
        builtin::TemporalNowTimeZoneId,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        now,
        c"plainDateTimeISO".as_ptr(),
        builtin::TemporalNowPlainDateTimeISO,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        now,
        c"zonedDateTimeISO".as_ptr(),
        builtin::TemporalNowZonedDateTimeISO,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        now,
        c"plainDateISO".as_ptr(),
        builtin::TemporalNowPlainDateISO,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        now,
        c"plainTimeISO".as_ptr(),
        builtin::TemporalNowPlainTimeISO,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    // -- P l a i n D a t e
    // https://tc39.es/ecma262/#sec-temporal-plaindate-objects
    // https://tc39.es/ecma262/#sec-temporal.plaindate
    let obj_func = install_function_str(
        isolate,
        DirectHandle::<JSObject>::from_handle(temporal),
        c"PlainDate".as_ptr(),
        instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE,
        size_of::<JSTemporalPlainDate>() as i32,
        0,
        DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateConstructor,
        3,
        DONT_ADAPT,
    );
    install_with_intrinsic_default_proto(isolate, obj_func, ContextField::JS_TEMPORAL_PLAIN_DATE_FUNCTION_INDEX as i32);
    let prototype = DirectHandle::<JSObject>::with_object(
        cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
            obj_func.arrow().arrow().arrow(),
        )),
        isolate,
    );
    install_to_string_tag_str(isolate, prototype, c"Temporal.PlainDate".as_ptr());
    simple_install_function(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_function(obj_func),
        c"from".as_ptr(),
        builtin::TemporalPlainDateFrom,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_function(obj_func),
        c"compare".as_ptr(),
        builtin::TemporalPlainDateCompare,
        2,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::era_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDatePrototypeEra,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::era_year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDatePrototypeEraYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::calendar_id_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDatePrototypeCalendarId,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDatePrototypeYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::month_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDatePrototypeMonth,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::month_code_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDatePrototypeMonthCode,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::day_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDatePrototypeDay,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::day_of_week_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDatePrototypeDayOfWeek,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::day_of_year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDatePrototypeDayOfYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::week_of_year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDatePrototypeWeekOfYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::year_of_week_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDatePrototypeYearOfWeek,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::days_in_week_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDatePrototypeDaysInWeek,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::days_in_month_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDatePrototypeDaysInMonth,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::days_in_year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDatePrototypeDaysInYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(
            FactoryBase::<Factory>::months_in_year_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDatePrototypeMonthsInYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::in_leap_year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDatePrototypeInLeapYear,
        ADAPT,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toPlainYearMonth".as_ptr(),
        builtin::TemporalPlainDatePrototypeToPlainYearMonth,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toPlainMonthDay".as_ptr(),
        builtin::TemporalPlainDatePrototypeToPlainMonthDay,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"add".as_ptr(),
        builtin::TemporalPlainDatePrototypeAdd,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"subtract".as_ptr(),
        builtin::TemporalPlainDatePrototypeSubtract,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"with".as_ptr(),
        builtin::TemporalPlainDatePrototypeWith,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"withCalendar".as_ptr(),
        builtin::TemporalPlainDatePrototypeWithCalendar,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"until".as_ptr(),
        builtin::TemporalPlainDatePrototypeUntil,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"since".as_ptr(),
        builtin::TemporalPlainDatePrototypeSince,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"equals".as_ptr(),
        builtin::TemporalPlainDatePrototypeEquals,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toPlainDateTime".as_ptr(),
        builtin::TemporalPlainDatePrototypeToPlainDateTime,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toZonedDateTime".as_ptr(),
        builtin::TemporalPlainDatePrototypeToZonedDateTime,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toString".as_ptr(),
        builtin::TemporalPlainDatePrototypeToString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toLocaleString".as_ptr(),
        builtin::TemporalPlainDatePrototypeToLocaleString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toJSON".as_ptr(),
        builtin::TemporalPlainDatePrototypeToJSON,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"valueOf".as_ptr(),
        builtin::TemporalPlainDatePrototypeValueOf,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    // -- P l a i n T i m e
    // https://tc39.es/ecma262/#sec-temporal-plaintime-objects
    // https://tc39.es/ecma262/#sec-temporal.plaintime
    let obj_func = install_function_str(
        isolate,
        DirectHandle::<JSObject>::from_handle(temporal),
        c"PlainTime".as_ptr(),
        instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE,
        size_of::<JSTemporalPlainTime>() as i32,
        0,
        DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainTimeConstructor,
        0,
        DONT_ADAPT,
    );
    install_with_intrinsic_default_proto(isolate, obj_func, ContextField::JS_TEMPORAL_PLAIN_TIME_FUNCTION_INDEX as i32);
    let prototype = DirectHandle::<JSObject>::with_object(
        cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
            obj_func.arrow().arrow().arrow(),
        )),
        isolate,
    );
    install_to_string_tag_str(isolate, prototype, c"Temporal.PlainTime".as_ptr());
    simple_install_function(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_function(obj_func),
        c"from".as_ptr(),
        builtin::TemporalPlainTimeFrom,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_function(obj_func),
        c"compare".as_ptr(),
        builtin::TemporalPlainTimeCompare,
        2,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::hour_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainTimePrototypeHour,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::minute_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainTimePrototypeMinute,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::second_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainTimePrototypeSecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::millisecond_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainTimePrototypeMillisecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::microsecond_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainTimePrototypeMicrosecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::nanosecond_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainTimePrototypeNanosecond,
        ADAPT,
    );
    simple_install_function(
        isolate,
        prototype,
        c"add".as_ptr(),
        builtin::TemporalPlainTimePrototypeAdd,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"subtract".as_ptr(),
        builtin::TemporalPlainTimePrototypeSubtract,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"with".as_ptr(),
        builtin::TemporalPlainTimePrototypeWith,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"until".as_ptr(),
        builtin::TemporalPlainTimePrototypeUntil,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"since".as_ptr(),
        builtin::TemporalPlainTimePrototypeSince,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"round".as_ptr(),
        builtin::TemporalPlainTimePrototypeRound,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"equals".as_ptr(),
        builtin::TemporalPlainTimePrototypeEquals,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toLocaleString".as_ptr(),
        builtin::TemporalPlainTimePrototypeToLocaleString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toString".as_ptr(),
        builtin::TemporalPlainTimePrototypeToString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toJSON".as_ptr(),
        builtin::TemporalPlainTimePrototypeToJSON,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"valueOf".as_ptr(),
        builtin::TemporalPlainTimePrototypeValueOf,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    // -- P l a i n D a t e T i m e
    // https://tc39.es/ecma262/#sec-temporal-plaindatetime-objects
    // https://tc39.es/ecma262/#sec-temporal.plaindatetime
    let obj_func = install_function_str(
        isolate,
        DirectHandle::<JSObject>::from_handle(temporal),
        c"PlainDateTime".as_ptr(),
        instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE,
        size_of::<JSTemporalPlainDateTime>() as i32,
        0,
        DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimeConstructor,
        3,
        DONT_ADAPT,
    );
    install_with_intrinsic_default_proto(
        isolate,
        obj_func,
        ContextField::JS_TEMPORAL_PLAIN_DATE_TIME_FUNCTION_INDEX as i32,
    );
    let prototype = DirectHandle::<JSObject>::with_object(
        cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
            obj_func.arrow().arrow().arrow(),
        )),
        isolate,
    );
    install_to_string_tag_str(isolate, prototype, c"Temporal.PlainDateTime".as_ptr());
    simple_install_function(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_function(obj_func),
        c"from".as_ptr(),
        builtin::TemporalPlainDateTimeFrom,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_function(obj_func),
        c"compare".as_ptr(),
        builtin::TemporalPlainDateTimeCompare,
        2,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::calendar_id_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeCalendarId,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::era_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeEra,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::era_year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeEraYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::month_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeMonth,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::month_code_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeMonthCode,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::day_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeDay,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::hour_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeHour,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::minute_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeMinute,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::second_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeSecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::millisecond_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeMillisecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::microsecond_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeMicrosecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::nanosecond_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeNanosecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::day_of_week_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeDayOfWeek,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::day_of_year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeDayOfYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::week_of_year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeWeekOfYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::year_of_week_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeYearOfWeek,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::days_in_week_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeDaysInWeek,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::days_in_month_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeDaysInMonth,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::days_in_year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeDaysInYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(
            FactoryBase::<Factory>::months_in_year_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDateTimePrototypeMonthsInYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::in_leap_year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainDateTimePrototypeInLeapYear,
        ADAPT,
    );
    simple_install_function(
        isolate,
        prototype,
        c"with".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeWith,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"withCalendar".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeWithCalendar,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"withPlainTime".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeWithPlainTime,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"add".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeAdd,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"subtract".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeSubtract,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"until".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeUntil,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"since".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeSince,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"round".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeRound,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"equals".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeEquals,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toLocaleString".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeToLocaleString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toJSON".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeToJSON,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toString".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeToString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"valueOf".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeValueOf,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toZonedDateTime".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeToZonedDateTime,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toPlainDate".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeToPlainDate,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toPlainTime".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeToPlainTime,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    // -- Z o n e d D a t e T i m e
    // https://tc39.es/ecma262/#sec-temporal-zoneddatetime-objects
    // https://tc39.es/ecma262/#sec-temporal.zoneddatetime
    let obj_func = install_function_str(
        isolate,
        DirectHandle::<JSObject>::from_handle(temporal),
        c"ZonedDateTime".as_ptr(),
        instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE,
        size_of::<JSTemporalZonedDateTime>() as i32,
        0,
        DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimeConstructor,
        2,
        DONT_ADAPT,
    );
    install_with_intrinsic_default_proto(
        isolate,
        obj_func,
        ContextField::JS_TEMPORAL_ZONED_DATE_TIME_FUNCTION_INDEX as i32,
    );
    let prototype = DirectHandle::<JSObject>::with_object(
        cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
            obj_func.arrow().arrow().arrow(),
        )),
        isolate,
    );
    install_to_string_tag_str(isolate, prototype, c"Temporal.ZonedDateTime".as_ptr());
    simple_install_function(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_function(obj_func),
        c"from".as_ptr(),
        builtin::TemporalZonedDateTimeFrom,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_function(obj_func),
        c"compare".as_ptr(),
        builtin::TemporalZonedDateTimeCompare,
        2,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::time_zone_id_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeTimeZoneId,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::calendar_id_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeCalendarId,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::era_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeEra,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::era_year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeEraYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::month_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeMonth,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::month_code_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeMonthCode,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::day_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeDay,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::hour_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeHour,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::minute_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeMinute,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::second_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeSecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::millisecond_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeMillisecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::microsecond_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeMicrosecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::nanosecond_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeNanosecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::epoch_milliseconds_string::<
            Isolate,
        >(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
        builtin::TemporalZonedDateTimePrototypeEpochMilliseconds,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::epoch_nanoseconds_string::<
            Isolate,
        >(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
        builtin::TemporalZonedDateTimePrototypeEpochNanoseconds,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::day_of_week_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeDayOfWeek,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::day_of_year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeDayOfYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::week_of_year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeWeekOfYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::year_of_week_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeYearOfWeek,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::hours_in_day_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeHoursInDay,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::days_in_week_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeDaysInWeek,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::days_in_month_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeDaysInMonth,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::days_in_year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeDaysInYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(
            FactoryBase::<Factory>::months_in_year_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeMonthsInYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::in_leap_year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeInLeapYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::offset_nanoseconds_string::<
            Isolate,
        >(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
        builtin::TemporalZonedDateTimePrototypeOffsetNanoseconds,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::offset_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalZonedDateTimePrototypeOffset,
        ADAPT,
    );
    simple_install_function(
        isolate,
        prototype,
        c"with".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeWith,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"withCalendar".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeWithCalendar,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"withPlainTime".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeWithPlainTime,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"withTimeZone".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeWithTimeZone,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"add".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeAdd,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"subtract".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeSubtract,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"until".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeUntil,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"since".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeSince,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"round".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeRound,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"equals".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeEquals,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toLocaleString".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeToLocaleString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toString".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeToString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toJSON".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeToJSON,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"valueOf".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeValueOf,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"startOfDay".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeStartOfDay,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"getTimeZoneTransition".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeGetTimeZoneTransition,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toInstant".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeToInstant,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toPlainDate".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeToPlainDate,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toPlainTime".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeToPlainTime,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toPlainDateTime".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeToPlainDateTime,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    // -- D u r a t i o n
    // https://tc39.es/ecma262/#sec-temporal-duration-objects
    // https://tc39.es/ecma262/#sec-temporal.duration
    let obj_func = install_function_str(
        isolate,
        DirectHandle::<JSObject>::from_handle(temporal),
        c"Duration".as_ptr(),
        instance_types::JS_TEMPORAL_DURATION_TYPE,
        size_of::<JSTemporalDuration>() as i32,
        0,
        DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalDurationConstructor,
        0,
        DONT_ADAPT,
    );
    install_with_intrinsic_default_proto(isolate, obj_func, ContextField::JS_TEMPORAL_DURATION_FUNCTION_INDEX as i32);
    let prototype = DirectHandle::<JSObject>::with_object(
        cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
            obj_func.arrow().arrow().arrow(),
        )),
        isolate,
    );
    install_to_string_tag_str(isolate, prototype, c"Temporal.Duration".as_ptr());
    simple_install_function(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_function(obj_func),
        c"from".as_ptr(),
        builtin::TemporalDurationFrom,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_function(obj_func),
        c"compare".as_ptr(),
        builtin::TemporalDurationCompare,
        2,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::years_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalDurationPrototypeYears,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::months_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalDurationPrototypeMonths,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::weeks_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalDurationPrototypeWeeks,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::days_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalDurationPrototypeDays,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::hours_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalDurationPrototypeHours,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::minutes_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalDurationPrototypeMinutes,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::seconds_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalDurationPrototypeSeconds,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::milliseconds_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalDurationPrototypeMilliseconds,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::microseconds_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalDurationPrototypeMicroseconds,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::nanoseconds_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalDurationPrototypeNanoseconds,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::sign_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalDurationPrototypeSign,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::blank_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalDurationPrototypeBlank,
        ADAPT,
    );
    simple_install_function(
        isolate,
        prototype,
        c"with".as_ptr(),
        builtin::TemporalDurationPrototypeWith,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"negated".as_ptr(),
        builtin::TemporalDurationPrototypeNegated,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"abs".as_ptr(),
        builtin::TemporalDurationPrototypeAbs,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"add".as_ptr(),
        builtin::TemporalDurationPrototypeAdd,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"subtract".as_ptr(),
        builtin::TemporalDurationPrototypeSubtract,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"round".as_ptr(),
        builtin::TemporalDurationPrototypeRound,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"total".as_ptr(),
        builtin::TemporalDurationPrototypeTotal,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toLocaleString".as_ptr(),
        builtin::TemporalDurationPrototypeToLocaleString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toString".as_ptr(),
        builtin::TemporalDurationPrototypeToString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toJSON".as_ptr(),
        builtin::TemporalDurationPrototypeToJSON,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"valueOf".as_ptr(),
        builtin::TemporalDurationPrototypeValueOf,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    // -- I n s t a n t
    // https://tc39.es/ecma262/#sec-temporal-instant-objects
    // https://tc39.es/ecma262/#sec-temporal.instant
    let obj_func = install_function_str(
        isolate,
        DirectHandle::<JSObject>::from_handle(temporal),
        c"Instant".as_ptr(),
        instance_types::JS_TEMPORAL_INSTANT_TYPE,
        size_of::<JSTemporalInstant>() as i32,
        0,
        DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalInstantConstructor,
        1,
        DONT_ADAPT,
    );
    install_with_intrinsic_default_proto(isolate, obj_func, ContextField::JS_TEMPORAL_INSTANT_FUNCTION_INDEX as i32);
    let prototype = DirectHandle::<JSObject>::with_object(
        cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
            obj_func.arrow().arrow().arrow(),
        )),
        isolate,
    );
    install_to_string_tag_str(isolate, prototype, c"Temporal.Instant".as_ptr());
    simple_install_function(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_function(obj_func),
        c"from".as_ptr(),
        builtin::TemporalInstantFrom,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_function(obj_func),
        c"fromEpochMilliseconds".as_ptr(),
        builtin::TemporalInstantFromEpochMilliseconds,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_function(obj_func),
        c"fromEpochNanoseconds".as_ptr(),
        builtin::TemporalInstantFromEpochNanoseconds,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_function(obj_func),
        c"compare".as_ptr(),
        builtin::TemporalInstantCompare,
        2,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::epoch_milliseconds_string::<
            Isolate,
        >(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
        builtin::TemporalInstantPrototypeEpochMilliseconds,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::epoch_nanoseconds_string::<
            Isolate,
        >(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
        builtin::TemporalInstantPrototypeEpochNanoseconds,
        ADAPT,
    );
    simple_install_function(
        isolate,
        prototype,
        c"add".as_ptr(),
        builtin::TemporalInstantPrototypeAdd,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"subtract".as_ptr(),
        builtin::TemporalInstantPrototypeSubtract,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"until".as_ptr(),
        builtin::TemporalInstantPrototypeUntil,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"since".as_ptr(),
        builtin::TemporalInstantPrototypeSince,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"round".as_ptr(),
        builtin::TemporalInstantPrototypeRound,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"equals".as_ptr(),
        builtin::TemporalInstantPrototypeEquals,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toLocaleString".as_ptr(),
        builtin::TemporalInstantPrototypeToLocaleString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toString".as_ptr(),
        builtin::TemporalInstantPrototypeToString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toJSON".as_ptr(),
        builtin::TemporalInstantPrototypeToJSON,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"valueOf".as_ptr(),
        builtin::TemporalInstantPrototypeValueOf,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toZonedDateTimeISO".as_ptr(),
        builtin::TemporalInstantPrototypeToZonedDateTimeISO,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    // -- P l a i n Y e a r M o n t h
    // https://tc39.es/ecma262/#sec-temporal-plainyearmonth-objects
    // https://tc39.es/ecma262/#sec-temporal.plainyearmonth
    let obj_func = install_function_str(
        isolate,
        DirectHandle::<JSObject>::from_handle(temporal),
        c"PlainYearMonth".as_ptr(),
        instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE,
        size_of::<JSTemporalPlainYearMonth>() as i32,
        0,
        DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainYearMonthConstructor,
        2,
        DONT_ADAPT,
    );
    install_with_intrinsic_default_proto(
        isolate,
        obj_func,
        ContextField::JS_TEMPORAL_PLAIN_YEAR_MONTH_FUNCTION_INDEX as i32,
    );
    let prototype = DirectHandle::<JSObject>::with_object(
        cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
            obj_func.arrow().arrow().arrow(),
        )),
        isolate,
    );
    install_to_string_tag_str(isolate, prototype, c"Temporal.PlainYearMonth".as_ptr());
    simple_install_function(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_function(obj_func),
        c"from".as_ptr(),
        builtin::TemporalPlainYearMonthFrom,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_function(obj_func),
        c"compare".as_ptr(),
        builtin::TemporalPlainYearMonthCompare,
        2,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::calendar_id_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainYearMonthPrototypeCalendarId,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::era_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainYearMonthPrototypeEra,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::era_year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainYearMonthPrototypeEraYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainYearMonthPrototypeYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::month_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainYearMonthPrototypeMonth,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::month_code_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainYearMonthPrototypeMonthCode,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::days_in_year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainYearMonthPrototypeDaysInYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::days_in_month_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainYearMonthPrototypeDaysInMonth,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(
            FactoryBase::<Factory>::months_in_year_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainYearMonthPrototypeMonthsInYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::in_leap_year_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainYearMonthPrototypeInLeapYear,
        ADAPT,
    );
    simple_install_function(
        isolate,
        prototype,
        c"with".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeWith,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"add".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeAdd,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"subtract".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeSubtract,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"until".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeUntil,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"since".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeSince,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"equals".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeEquals,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toLocaleString".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeToLocaleString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toString".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeToString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toJSON".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeToJSON,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"valueOf".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeValueOf,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toPlainDate".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeToPlainDate,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    // -- P l a i n M o n t h D a y
    // https://tc39.es/ecma262/#sec-temporal-plainmonthday-objects
    // https://tc39.es/ecma262/#sec-temporal.plainmonthday
    let obj_func = install_function_str(
        isolate,
        DirectHandle::<JSObject>::from_handle(temporal),
        c"PlainMonthDay".as_ptr(),
        instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE,
        size_of::<JSTemporalPlainMonthDay>() as i32,
        0,
        DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainMonthDayConstructor,
        2,
        DONT_ADAPT,
    );
    install_with_intrinsic_default_proto(
        isolate,
        obj_func,
        ContextField::JS_TEMPORAL_PLAIN_MONTH_DAY_FUNCTION_INDEX as i32,
    );
    let prototype = DirectHandle::<JSObject>::with_object(
        cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
            obj_func.arrow().arrow().arrow(),
        )),
        isolate,
    );
    install_to_string_tag_str(isolate, prototype, c"Temporal.PlainMonthDay".as_ptr());
    simple_install_function(
        isolate,
        DirectHandle::<JSObject>::from_direct_handle_js_function(obj_func),
        c"from".as_ptr(),
        builtin::TemporalPlainMonthDayFrom,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::calendar_id_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainMonthDayPrototypeCalendarId,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::month_code_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainMonthDayPrototypeMonthCode,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::day_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        builtin::TemporalPlainMonthDayPrototypeDay,
        ADAPT,
    );
    simple_install_function(
        isolate,
        prototype,
        c"with".as_ptr(),
        builtin::TemporalPlainMonthDayPrototypeWith,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"equals".as_ptr(),
        builtin::TemporalPlainMonthDayPrototypeEquals,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toLocaleString".as_ptr(),
        builtin::TemporalPlainMonthDayPrototypeToLocaleString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toString".as_ptr(),
        builtin::TemporalPlainMonthDayPrototypeToString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toJSON".as_ptr(),
        builtin::TemporalPlainMonthDayPrototypeToJSON,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"valueOf".as_ptr(),
        builtin::TemporalPlainMonthDayPrototypeValueOf,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toPlainDate".as_ptr(),
        builtin::TemporalPlainMonthDayPrototypeToPlainDate,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    Context::set_temporal_object(native_context.arrow().arrow().arrow() as *mut Context, temporal.deref().base);
    temporal
}

/// The lazy Temporal accessors may be reached cross-realm, in which case the
/// current context is the caller's. Initialize Temporal in the holder's realm,
/// since the result is installed on the holder.
pub unsafe fn get_holder_native_context(info: *const PropertyCallbackInfo<Value>) -> Tagged<NativeContext> {
    let holder = Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(
        &PropertyCallbackInfo::<Value>::holder(info),
    ));
    *optional::<Tagged<NativeContext>>::value_mut_3(&mut JSReceiver::get_creation_context(
        holder.arrow().arrow().arrow(),
    ))
}

pub unsafe fn lazy_initialize_date_to_temporal_instant(
    name: Local<v8_primitive::Name>,
    info: *const PropertyCallbackInfo<Value>,
) {
    let isolate = PropertyCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
    rt::object!(
        save = SaveAndSwitchContext::construct(
            isolate,
            <Tagged<Context>>::from_tagged::<NativeContext>(get_holder_native_context(info))
        )
    );
    initialize_temporal(isolate);
    let function = DirectHandle::<JSFunction>::from_handle(simple_create_function(
        isolate,
        DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"toTemporalInstant".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
        )),
        builtin::DatePrototypeToTemporalInstant,
        0,
        DONT_ADAPT,
    ));
    ReturnValue::<Value>::set_local::<Function>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        Utils::to_local_js_function(function),
    );
}

pub unsafe fn lazy_initialize_date_to_temporal_instant_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    lazy_initialize_date_to_temporal_instant(rt::same_bytes(p0), p1)
}

pub unsafe fn lazy_initialize_global_this_temporal(
    name: Local<v8_primitive::Name>,
    info: *const PropertyCallbackInfo<Value>,
) {
    let isolate = PropertyCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
    rt::object!(
        save = SaveAndSwitchContext::construct(
            isolate,
            <Tagged<Context>>::from_tagged::<NativeContext>(get_holder_native_context(info))
        )
    );
    let temporal = DirectHandle::<JSObject>::from_handle(initialize_temporal(isolate));
    ReturnValue::<Value>::set_local::<v8_object::Object>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        Utils::to_local_js_object(temporal),
    );
}

pub unsafe fn lazy_initialize_global_this_temporal_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    lazy_initialize_global_this_temporal(rt::same_bytes(p0), p1)
}

impl Bootstrapper {
    /// Triggers initialization of a lazily initialized part of the context,
    /// e.g. the Temporal object.
    pub unsafe fn initialize_lazy_part_of_context(
        this: *mut Self,
        native_context: DirectHandle<NativeContext>,
        index: ContextField,
    ) {
        match index {
            ContextField::JS_TEMPORAL_DURATION_FUNCTION_INDEX
            | ContextField::JS_TEMPORAL_INSTANT_FUNCTION_INDEX
            | ContextField::JS_TEMPORAL_PLAIN_DATE_FUNCTION_INDEX
            | ContextField::JS_TEMPORAL_PLAIN_DATE_TIME_FUNCTION_INDEX
            | ContextField::JS_TEMPORAL_PLAIN_MONTH_DAY_FUNCTION_INDEX
            | ContextField::JS_TEMPORAL_PLAIN_TIME_FUNCTION_INDEX
            | ContextField::JS_TEMPORAL_PLAIN_YEAR_MONTH_FUNCTION_INDEX
            | ContextField::JS_TEMPORAL_TIME_ZONE_FUNCTION_INDEX
            | ContextField::JS_TEMPORAL_ZONED_DATE_TIME_FUNCTION_INDEX
            | ContextField::TEMPORAL_OBJECT_INDEX => {
                if !(*V8_FLAGS.p()).harmony_temporal.to_bool() {
                    return;
                }
                // Switch context since bootstrapper functions install constructors
                // into current context.
                rt::object!(
                    save = SaveAndSwitchContext::construct(
                        (*this).isolate,
                        <Tagged<Context>>::from_tagged::<NativeContext>(native_context.deref())
                    )
                );
                // Initialize Temporal-related part of the native context. The value
                // of globalThis.Temporal remains unchanged (the user code might have
                // already replaced it with something else).
                initialize_temporal((*this).isolate);
            }
            _ => {
                // The index does not belong to any of the lazily initialized parts
                // of the context.
            }
        }
    }
}

impl Genesis {
    /// New context initialization.  Used for creating a context from scratch.
    /// This is only called if we are not using snapshots.  The equivalent
    /// work in the snapshot case is done in hook_up_global_object.
    pub unsafe fn initialize_global(
        this: *mut Self,
        global_object: DirectHandle<JSGlobalObject>,
        empty_function: DirectHandle<JSFunction>,
    ) {
        // --- N a t i v e   C o n t e x t ---
        // Set extension and global object.
        Context::set_extension(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            global_object.deref().base,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Security setup: Set the security token of the native context to the global
        // object. This makes the security check between two different contexts fail
        // by default even in case of global object reinitialization.
        Context::set_security_token(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            TaggedObject::from_tagged_impl(global_object.deref().base.base),
        );
        let factory = Isolate::factory((*this).isolate);
        // -- C o n t e x t
        let meta_map = DirectHandle::<Map>::with_object(
            Context::meta_map(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let mut map = Factory::new_map_with_meta_map(
            factory,
            meta_map,
            instance_types::FUNCTION_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        Map::set_native_context(
            map.arrow().arrow().arrow(),
            Self::native_context(this).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_function_context_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        map = Factory::new_map_with_meta_map(
            factory,
            meta_map,
            instance_types::CATCH_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        Map::set_native_context(
            map.arrow().arrow().arrow(),
            Self::native_context(this).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_catch_context_map(Self::native_context(this).arrow().arrow().arrow() as *mut Context, map.deref());
        map = Factory::new_map_with_meta_map(
            factory,
            meta_map,
            instance_types::WITH_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        Map::set_native_context(
            map.arrow().arrow().arrow(),
            Self::native_context(this).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_with_context_map(Self::native_context(this).arrow().arrow().arrow() as *mut Context, map.deref());
        map = Factory::new_map_with_meta_map(
            factory,
            meta_map,
            instance_types::DEBUG_EVALUATE_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        Map::set_native_context(
            map.arrow().arrow().arrow(),
            Self::native_context(this).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_debug_evaluate_context_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        map = Factory::new_map_with_meta_map(
            factory,
            meta_map,
            instance_types::BLOCK_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        Map::set_native_context(
            map.arrow().arrow().arrow(),
            Self::native_context(this).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_block_context_map(Self::native_context(this).arrow().arrow().arrow() as *mut Context, map.deref());
        map = Factory::new_map_with_meta_map(
            factory,
            meta_map,
            instance_types::MODULE_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        Map::set_native_context(
            map.arrow().arrow().arrow(),
            Self::native_context(this).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_module_context_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        map = Factory::new_map_with_meta_map(
            factory,
            meta_map,
            instance_types::AWAIT_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        Map::set_native_context(
            map.arrow().arrow().arrow(),
            Self::native_context(this).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_await_context_map(Self::native_context(this).arrow().arrow().arrow() as *mut Context, map.deref());
        map = Factory::new_map_with_meta_map(
            factory,
            meta_map,
            instance_types::SCRIPT_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        Map::set_native_context(
            map.arrow().arrow().arrow(),
            Self::native_context(this).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_script_context_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        map = Factory::new_map_with_meta_map(
            factory,
            meta_map,
            instance_types::EVAL_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        Map::set_native_context(
            map.arrow().arrow().arrow(),
            Self::native_context(this).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_eval_context_map(Self::native_context(this).arrow().arrow().arrow() as *mut Context, map.deref());
        let script_context_table =
            DirectHandle::<ScriptContextTable>::from_handle(Factory::new_script_context_table(factory));
        Context::set_script_context_table(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            script_context_table.deref(),
        );
        Self::install_global_this_binding(this);
        // --- O b j e c t ---
        let object_name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::object_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        );
        let object_function = DirectHandle::<JSFunction>::from_handle(Isolate::object_function((*this).isolate));
        JSObject::add_property(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global_object),
            DirectHandle::<Name>::from_direct_handle(object_name),
            DirectHandle::<Object>::from_direct_handle_js_function(object_function),
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"assign".as_ptr(),
            builtin::ObjectAssign,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"getOwnPropertyDescriptor".as_ptr(),
            builtin::ObjectGetOwnPropertyDescriptor,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"getOwnPropertyDescriptors".as_ptr(),
            builtin::ObjectGetOwnPropertyDescriptors,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"getOwnPropertyNames".as_ptr(),
            builtin::ObjectGetOwnPropertyNames,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"getOwnPropertySymbols".as_ptr(),
            builtin::ObjectGetOwnPropertySymbols,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"hasOwn".as_ptr(),
            builtin::ObjectHasOwn,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"is".as_ptr(),
            builtin::ObjectIs,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"preventExtensions".as_ptr(),
            builtin::ObjectPreventExtensions,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"seal".as_ptr(),
            builtin::ObjectSeal,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"create".as_ptr(),
            builtin::ObjectCreate,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"defineProperties".as_ptr(),
            builtin::ObjectDefineProperties,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"defineProperty".as_ptr(),
            builtin::ObjectDefineProperty,
            3,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"freeze".as_ptr(),
            builtin::ObjectFreeze,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"getPrototypeOf".as_ptr(),
            builtin::ObjectGetPrototypeOf,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"setPrototypeOf".as_ptr(),
            builtin::ObjectSetPrototypeOf,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"isExtensible".as_ptr(),
            builtin::ObjectIsExtensible,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"isFrozen".as_ptr(),
            builtin::ObjectIsFrozen,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"isSealed".as_ptr(),
            builtin::ObjectIsSealed,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"keys".as_ptr(),
            builtin::ObjectKeys,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"entries".as_ptr(),
            builtin::ObjectEntries,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"fromEntries".as_ptr(),
            builtin::ObjectFromEntries,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"values".as_ptr(),
            builtin::ObjectValues,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(object_function),
            c"groupBy".as_ptr(),
            builtin::ObjectGroupBy,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_handle(Isolate::initial_object_prototype((*this).isolate)),
            c"__defineGetter__".as_ptr(),
            builtin::ObjectDefineGetter,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_handle(Isolate::initial_object_prototype((*this).isolate)),
            c"__defineSetter__".as_ptr(),
            builtin::ObjectDefineSetter,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_handle(Isolate::initial_object_prototype((*this).isolate)),
            c"hasOwnProperty".as_ptr(),
            builtin::ObjectPrototypeHasOwnProperty,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_handle(Isolate::initial_object_prototype((*this).isolate)),
            c"__lookupGetter__".as_ptr(),
            builtin::ObjectLookupGetter,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_handle(Isolate::initial_object_prototype((*this).isolate)),
            c"__lookupSetter__".as_ptr(),
            builtin::ObjectLookupSetter,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_handle(Isolate::initial_object_prototype((*this).isolate)),
            c"isPrototypeOf".as_ptr(),
            builtin::ObjectPrototypeIsPrototypeOf,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_handle(Isolate::initial_object_prototype((*this).isolate)),
            c"propertyIsEnumerable".as_ptr(),
            builtin::ObjectPrototypePropertyIsEnumerable,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let object_to_string = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_handle(Isolate::initial_object_prototype((*this).isolate)),
            c"toString".as_ptr(),
            builtin::ObjectPrototypeToString,
            0,
            ADAPT,
            DONT_ENUM,
        ));
        Context::set_object_to_string(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            object_to_string.deref(),
        );
        let object_value_of = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_handle(Isolate::initial_object_prototype((*this).isolate)),
            c"valueOf".as_ptr(),
            builtin::ObjectPrototypeValueOf,
            0,
            ADAPT,
            DONT_ENUM,
        ));
        Context::set_object_value_of_function(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            object_value_of.deref(),
        );
        simple_install_getter_setter(
            (*this).isolate,
            DirectHandle::<JSObject>::from_handle(Isolate::initial_object_prototype((*this).isolate)),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::proto_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::ObjectPrototypeGetProto,
            builtin::ObjectPrototypeSetProto,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_handle(Isolate::initial_object_prototype((*this).isolate)),
            c"toLocaleString".as_ptr(),
            builtin::ObjectPrototypeToLocaleString,
            0,
            ADAPT,
            DONT_ENUM,
        );
        let global = DirectHandle::<JSObject>::with_object(
            <Tagged<JSObject>>::from_tagged::<JSGlobalObject>(NativeContext::global_object(
                Self::native_context(this).arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        // --- F u n c t i o n ---
        let prototype = empty_function;
        let function_fun = install_function_str(
            (*this).isolate,
            global,
            c"Function".as_ptr(),
            instance_types::JS_FUNCTION_TYPE,
            JSFunctionWithPrototype::MIN_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_direct_handle_js_function(prototype),
            builtin::FunctionConstructor,
            1,
            DONT_ADAPT,
        );
        JSFunction::set_prototype_or_initial_map(
            function_fun.arrow().arrow().arrow(),
            <TaggedUnion<UnionMapTheHole>>::from_tagged::<Map>(Isolate::function_map((*this).isolate).deref()),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        install_with_intrinsic_default_proto(
            (*this).isolate,
            function_fun,
            ContextField::FUNCTION_FUNCTION_INDEX as i32,
        );
        Context::set_function_prototype(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            <Tagged<JSObject>>::from_tagged::<JSFunction>(prototype.deref()),
        );
        // Setup the methods on the %FunctionPrototype%.
        JSObject::add_property(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(prototype),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::constructor_string(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_function(function_fun),
            DONT_ENUM,
        );
        let function_prototype_apply = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(prototype),
            c"apply".as_ptr(),
            builtin::FunctionPrototypeApply,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        Context::set_function_prototype_apply(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            function_prototype_apply.deref(),
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(prototype),
            c"bind".as_ptr(),
            builtin::FastFunctionPrototypeBind,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(prototype),
            c"call".as_ptr(),
            builtin::FunctionPrototypeCall,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let function_to_string = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(prototype),
            c"toString".as_ptr(),
            builtin::FunctionPrototypeToString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        Context::set_function_to_string(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            function_to_string.deref(),
        );
        // Install the @@hasInstance function.
        let has_instance = DirectHandle::<JSFunction>::from_handle(install_function_at_symbol(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(prototype),
            DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::has_instance_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.hasInstance]".as_ptr(),
            builtin::FunctionPrototypeHasInstance,
            1,
            ADAPT,
            DONT_ENUM | DONT_DELETE | READ_ONLY,
        ));
        Context::set_function_has_instance(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            has_instance.deref(),
        );
        // The .arguments and .caller getters are non-standard.
        simple_install_getter_setter(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(prototype),
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::arguments_string_2::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            builtin::FunctionPrototypeLegacyArgumentsGetter,
            builtin::FunctionPrototypeLegacyArgumentsSetter,
        );
        simple_install_getter_setter(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(prototype),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::caller_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::FunctionPrototypeLegacyCallerGetter,
            builtin::FunctionPrototypeLegacyCallerSetter,
        );
        // Complete setting up function maps.
        Map::set_constructor(
            Isolate::function_map((*this).isolate).arrow().arrow(),
            TaggedObject::from_tagged_impl(function_fun.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_constructor(
            Isolate::function_with_name_map((*this).isolate).arrow().arrow(),
            TaggedObject::from_tagged_impl(function_fun.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_constructor(
            Isolate::function_with_readonly_prototype_map((*this).isolate).arrow().arrow(),
            TaggedObject::from_tagged_impl(function_fun.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_constructor(
            Isolate::function_without_prototype_map((*this).isolate).arrow().arrow(),
            TaggedObject::from_tagged_impl(function_fun.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_constructor(
            Isolate::class_function_map((*this).isolate).arrow().arrow(),
            TaggedObject::from_tagged_impl(function_fun.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // --- A r r a y ---
        // This seems a bit hackish, but we need to make sure Array.length is 1.
        let length: i32 = 1;
        let array_function = install_function_str(
            (*this).isolate,
            global,
            c"Array".as_ptr(),
            instance_types::JS_ARRAY_TYPE,
            JSArray::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_js_object(Isolate::initial_object_prototype(
                (*this).isolate,
            )),
            builtin::ArrayConstructor,
            length,
            DONT_ADAPT,
        );
        let initial_map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(array_function.arrow().arrow().arrow()),
            Self::isolate(this),
        );
        // This assert protects an optimization in
        // HGraphBuilder::JSArrayBuilder::EmitMapCode()
        Map::ensure_descriptor_slack((*this).isolate, initial_map, 1);
        let attribs = DONT_ENUM | DONT_DELETE;
        const { assert!(JSArray::LENGTH_DESCRIPTOR_INDEX == 0) };
        // Add length.
        let mut d = Descriptor::accessor_constant(
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_handle_accessor_info(Factory::array_length_accessor(factory)),
            attribs,
        );
        Map::append_descriptor(initial_map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        install_with_intrinsic_default_proto(
            (*this).isolate,
            array_function,
            ContextField::ARRAY_FUNCTION_INDEX as i32,
        );
        install_species_getter((*this).isolate, array_function);
        // Create the initial array map for Array.prototype which is required by
        // the used ArrayConstructorStub.
        // This is repeated after properly instantiating the Array.prototype.
        initialize_js_array_maps(
            (*this).isolate,
            DirectHandle::<Context>::from_direct_handle_native_context(Self::native_context(this)),
            initial_map,
        );
        // Set up %ArrayPrototype%.
        // The %ArrayPrototype% has TERMINAL_FAST_ELEMENTS_KIND in order to ensure
        // that constant functions stay constant after turning prototype to setup
        // mode and back.
        let proto = DirectHandle::<JSArray>::from_handle(Factory::new_js_array(
            factory,
            0,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Old,
        ));
        JSFunction::set_prototype(
            (*this).isolate,
            array_function,
            DirectHandle::<Object>::from_direct_handle_js_array(proto),
        );
        Context::set_initial_array_prototype(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            <Tagged<JSObject>>::from_tagged::<JSArray>(proto.deref()),
        );
        initialize_js_array_maps(
            (*this).isolate,
            DirectHandle::<Context>::from_direct_handle_native_context(Self::native_context(this)),
            direct_handle_tagged::<Tagged<Map>, Map>(
                JSFunction::initial_map(array_function.arrow().arrow().arrow()),
                (*this).isolate,
            ),
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(array_function),
            c"isArray".as_ptr(),
            builtin::ArrayIsArray,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(array_function),
            c"from".as_ptr(),
            builtin::ArrayFrom,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_function(array_function),
            c"fromAsync".as_ptr(),
            builtin::ArrayFromAsync,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(array_function),
            c"of".as_ptr(),
            builtin::ArrayOf,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        set_constructor_instance_type((*this).isolate, array_function, instance_types::JS_ARRAY_CONSTRUCTOR_TYPE);
        JSObject::add_property(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::constructor_string(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_function(array_function),
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"at".as_ptr(),
            builtin::ArrayPrototypeAt,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"concat".as_ptr(),
            builtin::ArrayPrototypeConcat,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"copyWithin".as_ptr(),
            builtin::ArrayPrototypeCopyWithin,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"fill".as_ptr(),
            builtin::ArrayPrototypeFill,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"find".as_ptr(),
            builtin::ArrayPrototypeFind,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"findIndex".as_ptr(),
            builtin::ArrayPrototypeFindIndex,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"findLast".as_ptr(),
            builtin::ArrayPrototypeFindLast,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"findLastIndex".as_ptr(),
            builtin::ArrayPrototypeFindLastIndex,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"lastIndexOf".as_ptr(),
            builtin::ArrayPrototypeLastIndexOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"pop".as_ptr(),
            builtin::ArrayPrototypePop,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"push".as_ptr(),
            builtin::ArrayPrototypePush,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"reverse".as_ptr(),
            builtin::ArrayPrototypeReverse,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"shift".as_ptr(),
            builtin::ArrayPrototypeShift,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"unshift".as_ptr(),
            builtin::ArrayPrototypeUnshift,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"slice".as_ptr(),
            builtin::ArrayPrototypeSlice,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"sort".as_ptr(),
            builtin::ArrayPrototypeSort,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"splice".as_ptr(),
            builtin::ArrayPrototypeSplice,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"includes".as_ptr(),
            builtin::ArrayIncludes,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"indexOf".as_ptr(),
            builtin::ArrayIndexOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"join".as_ptr(),
            builtin::ArrayPrototypeJoin,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Set up iterator-related properties.
        let keys = DirectHandle::<JSFunction>::from_handle(install_function_with_builtin_id(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"keys".as_ptr(),
            builtin::ArrayPrototypeKeys,
            0,
            ADAPT,
        ));
        Context::set_array_keys_iterator(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            keys.deref(),
        );
        let entries = DirectHandle::<JSFunction>::from_handle(install_function_with_builtin_id(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"entries".as_ptr(),
            builtin::ArrayPrototypeEntries,
            0,
            ADAPT,
        ));
        Context::set_array_entries_iterator(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            entries.deref(),
        );
        let values = DirectHandle::<JSFunction>::from_handle(install_function_with_builtin_id(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"values".as_ptr(),
            builtin::ArrayPrototypeValues,
            0,
            ADAPT,
        ));
        JSObject::add_property(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::iterator_symbol(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_function(values),
            DONT_ENUM,
        );
        Context::set_array_values_iterator(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            values.deref(),
        );
        let for_each_fun = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"forEach".as_ptr(),
            builtin::ArrayForEach,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        Context::set_array_for_each_iterator(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            for_each_fun.deref(),
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"filter".as_ptr(),
            builtin::ArrayFilter,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"flat".as_ptr(),
            builtin::ArrayPrototypeFlat,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"flatMap".as_ptr(),
            builtin::ArrayPrototypeFlatMap,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"map".as_ptr(),
            builtin::ArrayMap,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"every".as_ptr(),
            builtin::ArrayEvery,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"some".as_ptr(),
            builtin::ArraySome,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"reduce".as_ptr(),
            builtin::ArrayReduce,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"reduceRight".as_ptr(),
            builtin::ArrayReduceRight,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"toReversed".as_ptr(),
            builtin::ArrayPrototypeToReversed,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"toSorted".as_ptr(),
            builtin::ArrayPrototypeToSorted,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"toSpliced".as_ptr(),
            builtin::ArrayPrototypeToSpliced,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"with".as_ptr(),
            builtin::ArrayPrototypeWith,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"toLocaleString".as_ptr(),
            builtin::ArrayPrototypeToLocaleString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let array_prototype_to_string_fun = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            c"toString".as_ptr(),
            builtin::ArrayPrototypeToString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        let unscopables = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(factory));
        install_true_valued_property((*this).isolate, unscopables, c"at".as_ptr());
        install_true_valued_property((*this).isolate, unscopables, c"copyWithin".as_ptr());
        install_true_valued_property((*this).isolate, unscopables, c"entries".as_ptr());
        install_true_valued_property((*this).isolate, unscopables, c"fill".as_ptr());
        install_true_valued_property((*this).isolate, unscopables, c"find".as_ptr());
        install_true_valued_property((*this).isolate, unscopables, c"findIndex".as_ptr());
        install_true_valued_property((*this).isolate, unscopables, c"findLast".as_ptr());
        install_true_valued_property((*this).isolate, unscopables, c"findLastIndex".as_ptr());
        install_true_valued_property((*this).isolate, unscopables, c"flat".as_ptr());
        install_true_valued_property((*this).isolate, unscopables, c"flatMap".as_ptr());
        install_true_valued_property((*this).isolate, unscopables, c"includes".as_ptr());
        install_true_valued_property((*this).isolate, unscopables, c"keys".as_ptr());
        install_true_valued_property((*this).isolate, unscopables, c"toReversed".as_ptr());
        install_true_valued_property((*this).isolate, unscopables, c"toSorted".as_ptr());
        install_true_valued_property((*this).isolate, unscopables, c"toSpliced".as_ptr());
        install_true_valued_property((*this).isolate, unscopables, c"values".as_ptr());
        JSObject::migrate_slow_to_fast(unscopables, 0, c"Bootstrapping".as_ptr());
        JSObject::add_property(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_array(proto),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::unscopables_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_object(unscopables),
            DONT_ENUM | READ_ONLY,
        );
        let mut map = DirectHandle::<Map>::with_object(
            HeapObject::map(proto.arrow().arrow().arrow() as *const HeapObject),
            (*this).isolate,
        );
        Map::set_should_be_fast_prototype_map(map, true, (*this).isolate);
        let validity_cell =
            cast::<HandleCell, Handle<Cell>, Cell, Union<Smi, Cell>>(Map::get_or_create_prototype_chain_validity_cell(
                map,
                Self::isolate(this),
                std::ptr::null_mut::<DirectHandle<PrototypeInfo>>(),
            ));
        Context::set_initial_array_prototype_validity_cell(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            validity_cell.deref(),
        );
        // --- A r r a y I t e r a t o r ---
        let iterator_prototype = DirectHandle::<JSObject>::with_object(
            Context::initial_iterator_prototype(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let array_iterator_prototype = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function((*this).isolate)),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::force_set_prototype(
            Self::isolate(this),
            array_iterator_prototype,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(iterator_prototype),
        );
        let _cmp = cmp_ne_impl_usize(
            HeapObject::map(array_iterator_prototype.arrow().arrow().arrow() as *const HeapObject).base.base.ptr(),
            HeapObject::map(Isolate::initial_object_prototype((*this).isolate).arrow().arrow() as *const HeapObject)
                .base
                .base
                .ptr(),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"array_iterator_prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()"
        );
        Map::set_instance_type(
            HeapObject::map(array_iterator_prototype.arrow().arrow().arrow() as *const HeapObject).arrow(),
            instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE,
        );
        install_to_string_tag(
            (*this).isolate,
            array_iterator_prototype,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::array_iterator_string::<
                Isolate,
            >(factory as *mut FactoryBase<Factory>)),
        );
        install_function_with_builtin_id(
            (*this).isolate,
            array_iterator_prototype,
            c"next".as_ptr(),
            builtin::ArrayIteratorPrototypeNext,
            0,
            ADAPT,
        );
        let array_iterator_function = create_function(
            (*this).isolate,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::array_iterator_string::<
                Isolate,
            >(factory as *mut FactoryBase<Factory>)),
            instance_types::JS_ARRAY_ITERATOR_TYPE,
            size_of::<JSArrayIterator>() as i32,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_direct_handle_js_object(array_iterator_prototype),
            builtin::Illegal,
            0,
            DONT_ADAPT,
        );
        SharedFunctionInfo::set_native(
            JSFunction::shared(array_iterator_function.arrow().arrow().arrow()).arrow(),
            false,
        );
        Context::set_initial_array_iterator_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            JSFunction::initial_map(array_iterator_function.arrow().arrow().arrow()),
        );
        Context::set_initial_array_iterator_prototype(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            array_iterator_prototype.deref(),
        );
        // --- N u m b e r ---
        let number_fun = install_function_str(
            (*this).isolate,
            global,
            c"Number".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            size_of::<JSPrimitiveWrapper>() as i32,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_js_object(Isolate::initial_object_prototype(
                (*this).isolate,
            )),
            builtin::NumberConstructor,
            1,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto((*this).isolate, number_fun, ContextField::NUMBER_FUNCTION_INDEX as i32);
        // Create the %NumberPrototype%
        let prototype = DirectHandle::<JSPrimitiveWrapper>::from_handle(cast::<
            Handle<JSObject>,
            Handle<JSPrimitiveWrapper>,
            JSPrimitiveWrapper,
            JSObject,
        >(Factory::new_js_object(
            factory,
            number_fun,
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )));
        JSPrimitiveWrapper::set_value(
            prototype.arrow().arrow().arrow(),
            TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged_smi(Smi::zero()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        JSFunction::set_prototype(
            (*this).isolate,
            number_fun,
            DirectHandle::<Object>::from_direct_handle_js_primitive_wrapper(prototype),
        );
        // Install the "constructor" property on the {prototype}.
        JSObject::add_property(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::constructor_string(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_function(number_fun),
            DONT_ENUM,
        );
        // Install the Number.prototype methods.
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"toExponential".as_ptr(),
            builtin::NumberPrototypeToExponential,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"toFixed".as_ptr(),
            builtin::NumberPrototypeToFixed,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"toPrecision".as_ptr(),
            builtin::NumberPrototypeToPrecision,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"toString".as_ptr(),
            builtin::NumberPrototypeToString,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"valueOf".as_ptr(),
            builtin::NumberPrototypeValueOf,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"toLocaleString".as_ptr(),
            builtin::NumberPrototypeToLocaleString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Install the Number functions.
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(number_fun),
            c"isFinite".as_ptr(),
            builtin::NumberIsFinite,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(number_fun),
            c"isInteger".as_ptr(),
            builtin::NumberIsInteger,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(number_fun),
            c"isNaN".as_ptr(),
            builtin::NumberIsNaN,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(number_fun),
            c"isSafeInteger".as_ptr(),
            builtin::NumberIsSafeInteger,
            1,
            ADAPT,
            DONT_ENUM,
        );
        // Install Number.parseFloat and Global.parseFloat.
        let parse_float_fun = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(number_fun),
            c"parseFloat".as_ptr(),
            builtin::NumberParseFloat,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        JSObject::add_property_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global_object),
            c"parseFloat".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_js_function(parse_float_fun),
            DONT_ENUM,
        );
        Context::set_global_parse_float_fun(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            parse_float_fun.deref(),
        );
        // Install Number.parseInt and Global.parseInt.
        let parse_int_fun = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(number_fun),
            c"parseInt".as_ptr(),
            builtin::NumberParseInt,
            2,
            ADAPT,
            DONT_ENUM,
        ));
        JSObject::add_property_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global_object),
            c"parseInt".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_js_function(parse_int_fun),
            DONT_ENUM,
        );
        Context::set_global_parse_int_fun(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            parse_int_fun.deref(),
        );
        // Install Number constants
        let max_value: f64 = f64::MAX;
        let min_value: f64 = 5e-324;
        let eps: f64 = 2.220446049250313e-16;
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(number_fun),
            c"MAX_VALUE".as_ptr(),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                max_value,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(number_fun),
            c"MIN_VALUE".as_ptr(),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                min_value,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(number_fun),
            c"NaN".as_ptr(),
            DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::nan_value(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(number_fun),
            c"NEGATIVE_INFINITY".as_ptr(),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                -f64::INFINITY,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(number_fun),
            c"POSITIVE_INFINITY".as_ptr(),
            DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::infinity_value::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(number_fun),
            c"MAX_SAFE_INTEGER".as_ptr(),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                MAX_SAFE_INTEGER,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(number_fun),
            c"MIN_SAFE_INTEGER".as_ptr(),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                MIN_SAFE_INTEGER,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(number_fun),
            c"EPSILON".as_ptr(),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                eps,
            )),
        );
        install_constant(
            (*this).isolate,
            global,
            c"Infinity".as_ptr(),
            DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::infinity_value::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        install_constant(
            (*this).isolate,
            global,
            c"NaN".as_ptr(),
            DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::nan_value(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        install_constant(
            (*this).isolate,
            global,
            c"undefined".as_ptr(),
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        // --- B o o l e a n ---
        let boolean_fun = install_function_str(
            (*this).isolate,
            global,
            c"Boolean".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            size_of::<JSPrimitiveWrapper>() as i32,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_js_object(Isolate::initial_object_prototype(
                (*this).isolate,
            )),
            builtin::BooleanConstructor,
            1,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto((*this).isolate, boolean_fun, ContextField::BOOLEAN_FUNCTION_INDEX as i32);
        // Create the %BooleanPrototype%
        let prototype = DirectHandle::<JSPrimitiveWrapper>::from_handle(cast::<
            Handle<JSObject>,
            Handle<JSPrimitiveWrapper>,
            JSPrimitiveWrapper,
            JSObject,
        >(Factory::new_js_object(
            factory,
            boolean_fun,
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )));
        JSPrimitiveWrapper::set_value(
            prototype.arrow().arrow().arrow(),
            TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged_read_only::<False>(
                ReadOnlyRoots::from_isolate((*this).isolate).false_value(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        JSFunction::set_prototype(
            (*this).isolate,
            boolean_fun,
            DirectHandle::<Object>::from_direct_handle_js_primitive_wrapper(prototype),
        );
        // Install the "constructor" property on the {prototype}.
        JSObject::add_property(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::constructor_string(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_function(boolean_fun),
            DONT_ENUM,
        );
        // Install the Boolean.prototype methods.
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"toString".as_ptr(),
            builtin::BooleanPrototypeToString,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"valueOf".as_ptr(),
            builtin::BooleanPrototypeValueOf,
            0,
            ADAPT,
            DONT_ENUM,
        );
        // --- S t r i n g ---
        let string_fun = install_function_str(
            (*this).isolate,
            global,
            c"String".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            size_of::<JSPrimitiveWrapper>() as i32,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_js_object(Isolate::initial_object_prototype(
                (*this).isolate,
            )),
            builtin::StringConstructor,
            1,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto((*this).isolate, string_fun, ContextField::STRING_FUNCTION_INDEX as i32);
        let string_map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(
                Context::string_function(Self::native_context(this).arrow().arrow().arrow() as *const Context).arrow(),
            ),
            Self::isolate(this),
        );
        Map::set_elements_kind(string_map.arrow().arrow().arrow(), ElementsKind::FAST_STRING_WRAPPER_ELEMENTS);
        Map::ensure_descriptor_slack((*this).isolate, string_map, 1);
        let attribs = DONT_ENUM | DONT_DELETE | READ_ONLY;
        // Add length.
        let mut d = Descriptor::accessor_constant(
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_handle_accessor_info(Factory::string_length_accessor(factory)),
            attribs,
        );
        Map::append_descriptor(string_map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // Install the String.fromCharCode function.
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(string_fun),
            c"fromCharCode".as_ptr(),
            builtin::StringFromCharCode,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Install the String.fromCodePoint function.
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(string_fun),
            c"fromCodePoint".as_ptr(),
            builtin::StringFromCodePoint,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Install the String.raw function.
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(string_fun),
            c"raw".as_ptr(),
            builtin::StringRaw,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Create the %StringPrototype%
        let prototype = DirectHandle::<JSPrimitiveWrapper>::from_handle(cast::<
            Handle<JSObject>,
            Handle<JSPrimitiveWrapper>,
            JSPrimitiveWrapper,
            JSObject,
        >(Factory::new_js_object(
            factory,
            string_fun,
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )));
        JSPrimitiveWrapper::set_value(
            prototype.arrow().arrow().arrow(),
            TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged_read_only::<InternalizedString>(
                ReadOnlyRoots::from_isolate((*this).isolate).empty_string(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        JSFunction::set_prototype(
            (*this).isolate,
            string_fun,
            DirectHandle::<Object>::from_direct_handle_js_primitive_wrapper(prototype),
        );
        Context::set_initial_string_prototype(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            <Tagged<JSObject>>::from_tagged::<JSPrimitiveWrapper>(prototype.deref()),
        );
        // Install the "constructor" property on the {prototype}.
        JSObject::add_property(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::constructor_string(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_function(string_fun),
            DONT_ENUM,
        );
        // Install the String.prototype methods.
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"anchor".as_ptr(),
            builtin::StringPrototypeAnchor,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"at".as_ptr(),
            builtin::StringPrototypeAt,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"big".as_ptr(),
            builtin::StringPrototypeBig,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"blink".as_ptr(),
            builtin::StringPrototypeBlink,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"bold".as_ptr(),
            builtin::StringPrototypeBold,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"charAt".as_ptr(),
            builtin::StringPrototypeCharAt,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"charCodeAt".as_ptr(),
            builtin::StringPrototypeCharCodeAt,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"codePointAt".as_ptr(),
            builtin::StringPrototypeCodePointAt,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"concat".as_ptr(),
            builtin::StringPrototypeConcat,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"endsWith".as_ptr(),
            builtin::StringPrototypeEndsWith,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"fontcolor".as_ptr(),
            builtin::StringPrototypeFontcolor,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"fontsize".as_ptr(),
            builtin::StringPrototypeFontsize,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"fixed".as_ptr(),
            builtin::StringPrototypeFixed,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"includes".as_ptr(),
            builtin::StringPrototypeIncludes,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"indexOf".as_ptr(),
            builtin::StringPrototypeIndexOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"isWellFormed".as_ptr(),
            builtin::StringPrototypeIsWellFormed,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"italics".as_ptr(),
            builtin::StringPrototypeItalics,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"lastIndexOf".as_ptr(),
            builtin::StringPrototypeLastIndexOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"link".as_ptr(),
            builtin::StringPrototypeLink,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"localeCompare".as_ptr(),
            builtin::StringPrototypeLocaleCompareIntl,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"match".as_ptr(),
            builtin::StringPrototypeMatch,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"matchAll".as_ptr(),
            builtin::StringPrototypeMatchAll,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"normalize".as_ptr(),
            builtin::StringPrototypeNormalizeIntl,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"padEnd".as_ptr(),
            builtin::StringPrototypePadEnd,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"padStart".as_ptr(),
            builtin::StringPrototypePadStart,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"repeat".as_ptr(),
            builtin::StringPrototypeRepeat,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"replace".as_ptr(),
            builtin::StringPrototypeReplace,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"replaceAll".as_ptr(),
            builtin::StringPrototypeReplaceAll,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"search".as_ptr(),
            builtin::StringPrototypeSearch,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"slice".as_ptr(),
            builtin::StringPrototypeSlice,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"small".as_ptr(),
            builtin::StringPrototypeSmall,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"split".as_ptr(),
            builtin::StringPrototypeSplit,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"strike".as_ptr(),
            builtin::StringPrototypeStrike,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"sub".as_ptr(),
            builtin::StringPrototypeSub,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"substr".as_ptr(),
            builtin::StringPrototypeSubstr,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"substring".as_ptr(),
            builtin::StringPrototypeSubstring,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"sup".as_ptr(),
            builtin::StringPrototypeSup,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"startsWith".as_ptr(),
            builtin::StringPrototypeStartsWith,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"toString".as_ptr(),
            builtin::StringPrototypeToString,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"toWellFormed".as_ptr(),
            builtin::StringPrototypeToWellFormed,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"trim".as_ptr(),
            builtin::StringPrototypeTrim,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Install `String.prototype.trimStart` with `trimLeft` alias.
        let trim_start_fun = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"trimStart".as_ptr(),
            builtin::StringPrototypeTrimStart,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        JSObject::add_property_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"trimLeft".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_js_function(trim_start_fun),
            DONT_ENUM,
        );
        // Install `String.prototype.trimEnd` with `trimRight` alias.
        let trim_end_fun = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"trimEnd".as_ptr(),
            builtin::StringPrototypeTrimEnd,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        JSObject::add_property_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"trimRight".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_js_function(trim_end_fun),
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"toLocaleLowerCase".as_ptr(),
            builtin::StringPrototypeToLocaleLowerCase,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"toLocaleUpperCase".as_ptr(),
            builtin::StringPrototypeToLocaleUpperCase,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"toLowerCase".as_ptr(),
            builtin::StringPrototypeToLowerCaseIntl,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"toUpperCase".as_ptr(),
            builtin::StringPrototypeToUpperCaseIntl,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            c"valueOf".as_ptr(),
            builtin::StringPrototypeValueOf,
            0,
            ADAPT,
            DONT_ENUM,
        );
        install_function_at_symbol(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_primitive_wrapper(prototype),
            DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::iterator_symbol(
                factory as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.iterator]".as_ptr(),
            builtin::StringPrototypeIterator,
            0,
            ADAPT,
            DONT_ENUM,
        );
        // --- S t r i n g I t e r a t o r ---
        let iterator_prototype = DirectHandle::<JSObject>::with_object(
            Context::initial_iterator_prototype(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let string_iterator_prototype = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function((*this).isolate)),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::force_set_prototype(
            Self::isolate(this),
            string_iterator_prototype,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(iterator_prototype),
        );
        let _cmp = cmp_ne_impl_usize(
            HeapObject::map(string_iterator_prototype.arrow().arrow().arrow() as *const HeapObject).base.base.ptr(),
            HeapObject::map(Isolate::initial_object_prototype((*this).isolate).arrow().arrow() as *const HeapObject)
                .base
                .base
                .ptr(),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"string_iterator_prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()"
        );
        Map::set_instance_type(
            HeapObject::map(string_iterator_prototype.arrow().arrow().arrow() as *const HeapObject).arrow(),
            instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE,
        );
        install_to_string_tag_str((*this).isolate, string_iterator_prototype, c"String Iterator".as_ptr());
        install_function_with_builtin_id(
            (*this).isolate,
            string_iterator_prototype,
            c"next".as_ptr(),
            builtin::StringIteratorPrototypeNext,
            0,
            ADAPT,
        );
        let string_iterator_function = create_function(
            (*this).isolate,
            DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"StringIterator".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
            )),
            instance_types::JS_STRING_ITERATOR_TYPE,
            size_of::<JSStringIterator>() as i32,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_direct_handle_js_object(string_iterator_prototype),
            builtin::Illegal,
            0,
            DONT_ADAPT,
        );
        SharedFunctionInfo::set_native(
            JSFunction::shared(string_iterator_function.arrow().arrow().arrow()).arrow(),
            false,
        );
        Context::set_initial_string_iterator_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            JSFunction::initial_map(string_iterator_function.arrow().arrow().arrow()),
        );
        Context::set_initial_string_iterator_prototype(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            string_iterator_prototype.deref(),
        );
        // --- S y m b o l ---
        let symbol_fun = install_function_str(
            (*this).isolate,
            global,
            c"Symbol".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            size_of::<JSPrimitiveWrapper>() as i32,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::SymbolConstructor,
            0,
            DONT_ADAPT,
        );
        Context::set_symbol_function(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            symbol_fun.deref(),
        );
        // Install the Symbol.for and Symbol.keyFor functions.
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(symbol_fun),
            c"for".as_ptr(),
            builtin::SymbolFor,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(symbol_fun),
            c"keyFor".as_ptr(),
            builtin::SymbolKeyFor,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Install well-known symbols.
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(symbol_fun),
            c"asyncIterator".as_ptr(),
            DirectHandle::<Object>::from_handle_symbol(FactoryBase::<Factory>::async_iterator_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(symbol_fun),
            c"hasInstance".as_ptr(),
            DirectHandle::<Object>::from_handle_symbol(FactoryBase::<Factory>::has_instance_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(symbol_fun),
            c"isConcatSpreadable".as_ptr(),
            DirectHandle::<Object>::from_handle_symbol(FactoryBase::<Factory>::is_concat_spreadable_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(symbol_fun),
            c"iterator".as_ptr(),
            DirectHandle::<Object>::from_handle_symbol(FactoryBase::<Factory>::iterator_symbol(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(symbol_fun),
            c"match".as_ptr(),
            DirectHandle::<Object>::from_handle_symbol(FactoryBase::<Factory>::match_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(symbol_fun),
            c"matchAll".as_ptr(),
            DirectHandle::<Object>::from_handle_symbol(FactoryBase::<Factory>::match_all_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(symbol_fun),
            c"replace".as_ptr(),
            DirectHandle::<Object>::from_handle_symbol(FactoryBase::<Factory>::replace_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(symbol_fun),
            c"search".as_ptr(),
            DirectHandle::<Object>::from_handle_symbol(FactoryBase::<Factory>::search_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(symbol_fun),
            c"species".as_ptr(),
            DirectHandle::<Object>::from_handle_symbol(FactoryBase::<Factory>::species_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(symbol_fun),
            c"split".as_ptr(),
            DirectHandle::<Object>::from_handle_symbol(FactoryBase::<Factory>::split_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(symbol_fun),
            c"toPrimitive".as_ptr(),
            DirectHandle::<Object>::from_handle_symbol(FactoryBase::<Factory>::to_primitive_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(symbol_fun),
            c"toStringTag".as_ptr(),
            DirectHandle::<Object>::from_handle_symbol(FactoryBase::<Factory>::to_string_tag_symbol(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(symbol_fun),
            c"unscopables".as_ptr(),
            DirectHandle::<Object>::from_handle_symbol(FactoryBase::<Factory>::unscopables_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(symbol_fun),
            c"dispose".as_ptr(),
            DirectHandle::<Object>::from_handle_symbol(FactoryBase::<Factory>::dispose_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        install_constant(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(symbol_fun),
            c"asyncDispose".as_ptr(),
            DirectHandle::<Object>::from_handle_symbol(FactoryBase::<Factory>::async_dispose_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        // Setup %SymbolPrototype%.
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                symbol_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        install_to_string_tag_str((*this).isolate, prototype, c"Symbol".as_ptr());
        // Install the Symbol.prototype methods.
        install_function_with_builtin_id(
            (*this).isolate,
            prototype,
            c"toString".as_ptr(),
            builtin::SymbolPrototypeToString,
            0,
            ADAPT,
        );
        install_function_with_builtin_id(
            (*this).isolate,
            prototype,
            c"valueOf".as_ptr(),
            builtin::SymbolPrototypeValueOf,
            0,
            ADAPT,
        );
        // Install the Symbol.prototype.description getter.
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_string(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"description".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
            )),
            builtin::SymbolPrototypeDescriptionGetter,
            ADAPT,
        );
        // Install the @@toPrimitive function.
        install_function_at_symbol(
            (*this).isolate,
            prototype,
            DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::to_primitive_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.toPrimitive]".as_ptr(),
            builtin::SymbolPrototypeToPrimitive,
            1,
            ADAPT,
            DONT_ENUM | READ_ONLY,
        );
        // --- D a t e ---
        let date_fun = install_function_str(
            (*this).isolate,
            global,
            c"Date".as_ptr(),
            instance_types::JS_DATE_TYPE,
            size_of::<JSDate>() as i32,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::DateConstructor,
            7,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto((*this).isolate, date_fun, ContextField::DATE_FUNCTION_INDEX as i32);
        // Install the Date.now, Date.parse and Date.UTC functions.
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(date_fun),
            c"now".as_ptr(),
            builtin::DateNow,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(date_fun),
            c"parse".as_ptr(),
            builtin::DateParse,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(date_fun),
            c"UTC".as_ptr(),
            builtin::DateUTC,
            7,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Setup %DatePrototype%.
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                date_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        // Install the Date.prototype methods.
        simple_install_function(
            (*this).isolate,
            prototype,
            c"toString".as_ptr(),
            builtin::DatePrototypeToString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"toDateString".as_ptr(),
            builtin::DatePrototypeToDateString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"toTimeString".as_ptr(),
            builtin::DatePrototypeToTimeString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"toISOString".as_ptr(),
            builtin::DatePrototypeToISOString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let to_utc_string = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            prototype,
            c"toUTCString".as_ptr(),
            builtin::DatePrototypeToUTCString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        JSObject::add_property_str(
            (*this).isolate,
            prototype,
            c"toGMTString".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_js_function(to_utc_string),
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getDate".as_ptr(),
            builtin::DatePrototypeGetDate,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setDate".as_ptr(),
            builtin::DatePrototypeSetDate,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getDay".as_ptr(),
            builtin::DatePrototypeGetDay,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getFullYear".as_ptr(),
            builtin::DatePrototypeGetFullYear,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setFullYear".as_ptr(),
            builtin::DatePrototypeSetFullYear,
            3,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getHours".as_ptr(),
            builtin::DatePrototypeGetHours,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setHours".as_ptr(),
            builtin::DatePrototypeSetHours,
            4,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getMilliseconds".as_ptr(),
            builtin::DatePrototypeGetMilliseconds,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setMilliseconds".as_ptr(),
            builtin::DatePrototypeSetMilliseconds,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getMinutes".as_ptr(),
            builtin::DatePrototypeGetMinutes,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setMinutes".as_ptr(),
            builtin::DatePrototypeSetMinutes,
            3,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getMonth".as_ptr(),
            builtin::DatePrototypeGetMonth,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setMonth".as_ptr(),
            builtin::DatePrototypeSetMonth,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getSeconds".as_ptr(),
            builtin::DatePrototypeGetSeconds,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setSeconds".as_ptr(),
            builtin::DatePrototypeSetSeconds,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getTime".as_ptr(),
            builtin::DatePrototypeGetTime,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setTime".as_ptr(),
            builtin::DatePrototypeSetTime,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getTimezoneOffset".as_ptr(),
            builtin::DatePrototypeGetTimezoneOffset,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getUTCDate".as_ptr(),
            builtin::DatePrototypeGetUTCDate,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setUTCDate".as_ptr(),
            builtin::DatePrototypeSetUTCDate,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getUTCDay".as_ptr(),
            builtin::DatePrototypeGetUTCDay,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getUTCFullYear".as_ptr(),
            builtin::DatePrototypeGetUTCFullYear,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setUTCFullYear".as_ptr(),
            builtin::DatePrototypeSetUTCFullYear,
            3,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getUTCHours".as_ptr(),
            builtin::DatePrototypeGetUTCHours,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setUTCHours".as_ptr(),
            builtin::DatePrototypeSetUTCHours,
            4,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getUTCMilliseconds".as_ptr(),
            builtin::DatePrototypeGetUTCMilliseconds,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setUTCMilliseconds".as_ptr(),
            builtin::DatePrototypeSetUTCMilliseconds,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getUTCMinutes".as_ptr(),
            builtin::DatePrototypeGetUTCMinutes,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setUTCMinutes".as_ptr(),
            builtin::DatePrototypeSetUTCMinutes,
            3,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getUTCMonth".as_ptr(),
            builtin::DatePrototypeGetUTCMonth,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setUTCMonth".as_ptr(),
            builtin::DatePrototypeSetUTCMonth,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getUTCSeconds".as_ptr(),
            builtin::DatePrototypeGetUTCSeconds,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setUTCSeconds".as_ptr(),
            builtin::DatePrototypeSetUTCSeconds,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"valueOf".as_ptr(),
            builtin::DatePrototypeValueOf,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getYear".as_ptr(),
            builtin::DatePrototypeGetYear,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setYear".as_ptr(),
            builtin::DatePrototypeSetYear,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"toJSON".as_ptr(),
            builtin::DatePrototypeToJson,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"toLocaleString".as_ptr(),
            builtin::DatePrototypeToLocaleString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"toLocaleDateString".as_ptr(),
            builtin::DatePrototypeToLocaleDateString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"toLocaleTimeString".as_ptr(),
            builtin::DatePrototypeToLocaleTimeString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Install the @@toPrimitive function.
        install_function_at_symbol(
            (*this).isolate,
            prototype,
            DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::to_primitive_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.toPrimitive]".as_ptr(),
            builtin::DatePrototypeToPrimitive,
            1,
            ADAPT,
            DONT_ENUM | READ_ONLY,
        );
        // -- P r o m i s e
        let promise_fun = install_function_str(
            (*this).isolate,
            global,
            c"Promise".as_ptr(),
            instance_types::JS_PROMISE_TYPE,
            (size_of::<JSPromise>() as i32).wrapping_add(Promise::EMBEDDER_FIELD_COUNT * EMBEDDER_DATA_SLOT_SIZE),
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::PromiseConstructor,
            1,
            ADAPT,
        );
        install_with_intrinsic_default_proto((*this).isolate, promise_fun, ContextField::PROMISE_FUNCTION_INDEX as i32);
        install_species_getter((*this).isolate, promise_fun);
        let promise_all = DirectHandle::<JSFunction>::from_handle(install_function_with_builtin_id(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(promise_fun),
            c"all".as_ptr(),
            builtin::PromiseAll,
            1,
            ADAPT,
        ));
        Context::set_promise_all(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            promise_all.deref(),
        );
        let promise_all_settled = DirectHandle::<JSFunction>::from_handle(install_function_with_builtin_id(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(promise_fun),
            c"allSettled".as_ptr(),
            builtin::PromiseAllSettled,
            1,
            ADAPT,
        ));
        Context::set_promise_all_settled(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            promise_all_settled.deref(),
        );
        let promise_any = DirectHandle::<JSFunction>::from_handle(install_function_with_builtin_id(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(promise_fun),
            c"any".as_ptr(),
            builtin::PromiseAny,
            1,
            ADAPT,
        ));
        Context::set_promise_any(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            promise_any.deref(),
        );
        install_function_with_builtin_id(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(promise_fun),
            c"race".as_ptr(),
            builtin::PromiseRace,
            1,
            ADAPT,
        );
        let promise_resolve = DirectHandle::<JSFunction>::from_handle(install_function_with_builtin_id(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(promise_fun),
            c"resolve".as_ptr(),
            builtin::PromiseResolveTrampoline,
            1,
            ADAPT,
        ));
        Context::set_promise_resolve(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            promise_resolve.deref(),
        );
        install_function_with_builtin_id(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(promise_fun),
            c"reject".as_ptr(),
            builtin::PromiseReject,
            1,
            ADAPT,
        );
        let fields = ArrayName3 {
            __elems: [
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::promise_string_2::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                )),
                DirectHandle::<Name>::from_handle_internalized_string(
                    FactoryBase::<Factory>::resolve_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Name>::from_handle_internalized_string(
                    FactoryBase::<Factory>::reject_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
            ],
        };
        let result_map = create_literal_object_map_from_cache::<3, 3>((*this).isolate, &raw const fields);
        Context::set_promise_withresolvers_result_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            result_map.deref(),
        );
        install_function_with_builtin_id(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(promise_fun),
            c"withResolvers".as_ptr(),
            builtin::PromiseWithResolvers,
            0,
            ADAPT,
        );
        install_function_with_builtin_id(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(promise_fun),
            c"try".as_ptr(),
            builtin::PromiseTry,
            1,
            DONT_ADAPT,
        );
        set_constructor_instance_type((*this).isolate, promise_fun, instance_types::JS_PROMISE_CONSTRUCTOR_TYPE);
        // Setup %PromisePrototype%.
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                promise_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        Context::set_promise_prototype(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            prototype.deref(),
        );
        install_to_string_tag(
            (*this).isolate,
            prototype,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::promise_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        let promise_then = DirectHandle::<JSFunction>::from_handle(install_function_with_builtin_id(
            (*this).isolate,
            prototype,
            c"then".as_ptr(),
            builtin::PromisePrototypeThen,
            2,
            ADAPT,
        ));
        Context::set_promise_then(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            promise_then.deref(),
        );
        let perform_promise_then = DirectHandle::<JSFunction>::from_handle(simple_create_function(
            (*this).isolate,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::PerformPromiseThenFunction,
            3,
            ADAPT,
        ));
        Context::set_perform_promise_then(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            perform_promise_then.deref(),
        );
        install_function_with_builtin_id(
            (*this).isolate,
            prototype,
            c"catch".as_ptr(),
            builtin::PromisePrototypeCatch,
            1,
            ADAPT,
        );
        install_function_with_builtin_id(
            (*this).isolate,
            prototype,
            c"finally".as_ptr(),
            builtin::PromisePrototypeFinally,
            1,
            ADAPT,
        );
        let prototype_map = DirectHandle::<Map>::with_object(
            HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject),
            Self::isolate(this),
        );
        Map::set_should_be_fast_prototype_map(prototype_map, true, (*this).isolate);
        let _cmp = cmp_ne_impl_usize(
            HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject).base.base.ptr(),
            HeapObject::map(Isolate::initial_object_prototype((*this).isolate).arrow().arrow() as *const HeapObject)
                .base
                .base
                .ptr(),
        );
        rt::check!(_cmp, v8_fatal, c"prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()");
        Map::set_instance_type(
            HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject).arrow(),
            instance_types::JS_PROMISE_PROTOTYPE_TYPE,
        );
        // -- R e g E x p
        // Builtin functions for RegExp.prototype.
        let regexp_fun = install_function_str(
            (*this).isolate,
            global,
            c"RegExp".as_ptr(),
            instance_types::JS_REG_EXP_TYPE,
            JSRegExp::HEADER_SIZE + JSRegExp::IN_OBJECT_FIELD_COUNT * TAGGED_SIZE,
            JSRegExp::IN_OBJECT_FIELD_COUNT,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::RegExpConstructor,
            2,
            ADAPT,
        );
        install_with_intrinsic_default_proto((*this).isolate, regexp_fun, ContextField::REGEXP_FUNCTION_INDEX as i32);
        // Setup %RegExpPrototype%.
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                regexp_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        Context::set_regexp_prototype(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            prototype.deref(),
        );
        let fun = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            prototype,
            c"exec".as_ptr(),
            builtin::RegExpPrototypeExec,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        Context::set_regexp_exec_function(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            fun.deref(),
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::dot_all_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::RegExpPrototypeDotAllGetter,
            ADAPT,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::flags_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::RegExpPrototypeFlagsGetter,
            ADAPT,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::global_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::RegExpPrototypeGlobalGetter,
            ADAPT,
        );
        simple_install_getter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::has_indices_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            builtin::RegExpPrototypeHasIndicesGetter,
            ADAPT,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::ignore_case_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            builtin::RegExpPrototypeIgnoreCaseGetter,
            ADAPT,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::multiline_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::RegExpPrototypeMultilineGetter,
            ADAPT,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::source_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::RegExpPrototypeSourceGetter,
            ADAPT,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::sticky_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::RegExpPrototypeStickyGetter,
            ADAPT,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::unicode_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::RegExpPrototypeUnicodeGetter,
            ADAPT,
        );
        simple_install_getter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::unicode_sets_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            builtin::RegExpPrototypeUnicodeSetsGetter,
            ADAPT,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"compile".as_ptr(),
            builtin::RegExpPrototypeCompile,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"toString".as_ptr(),
            builtin::RegExpPrototypeToString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"test".as_ptr(),
            builtin::RegExpPrototypeTest,
            1,
            ADAPT,
            DONT_ENUM,
        );
        let fun = DirectHandle::<JSFunction>::from_handle(install_function_at_symbol(
            (*this).isolate,
            prototype,
            DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::match_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.match]".as_ptr(),
            builtin::RegExpPrototypeMatch,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        Context::set_regexp_match_function(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            fun.deref(),
        );
        let fun = DirectHandle::<JSFunction>::from_handle(install_function_at_symbol(
            (*this).isolate,
            prototype,
            DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::match_all_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.matchAll]".as_ptr(),
            builtin::RegExpPrototypeMatchAll,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        Context::set_regexp_match_all_function(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            fun.deref(),
        );
        let fun = DirectHandle::<JSFunction>::from_handle(install_function_at_symbol(
            (*this).isolate,
            prototype,
            DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::replace_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.replace]".as_ptr(),
            builtin::RegExpPrototypeReplace,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        Context::set_regexp_replace_function(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            fun.deref(),
        );
        let fun = DirectHandle::<JSFunction>::from_handle(install_function_at_symbol(
            (*this).isolate,
            prototype,
            DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::search_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.search]".as_ptr(),
            builtin::RegExpPrototypeSearch,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        Context::set_regexp_search_function(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            fun.deref(),
        );
        let fun = DirectHandle::<JSFunction>::from_handle(install_function_at_symbol(
            (*this).isolate,
            prototype,
            DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::split_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.split]".as_ptr(),
            builtin::RegExpPrototypeSplit,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        Context::set_regexp_split_function(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            fun.deref(),
        );
        let prototype_map = DirectHandle::<Map>::with_object(
            HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject),
            Self::isolate(this),
        );
        Map::set_should_be_fast_prototype_map(prototype_map, true, (*this).isolate);
        let _cmp = cmp_ne_impl_usize(
            prototype_map.deref().base.base.ptr(),
            HeapObject::map(Isolate::initial_object_prototype((*this).isolate).arrow().arrow() as *const HeapObject)
                .base
                .base
                .ptr(),
        );
        rt::check!(_cmp, v8_fatal, c"(*prototype_map).ptr() != isolate_->initial_object_prototype()->map().ptr()");
        Map::set_instance_type(prototype_map.arrow().arrow().arrow(), instance_types::JS_REG_EXP_PROTOTYPE_TYPE);
        // Store the initial RegExp.prototype map. This is used in fast-path
        // checks. Do not alter the prototype after this point.
        Context::set_regexp_prototype_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            prototype_map.deref(),
        );
        // RegExp getters and setters.

        install_species_getter((*this).isolate, regexp_fun);
        // Static properties set by a successful match.

        simple_install_getter_setter(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(regexp_fun),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::input_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::RegExpInputGetter,
            builtin::RegExpInputSetter,
        );
        simple_install_getter_setter_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(regexp_fun),
            c"$_".as_ptr(),
            builtin::RegExpInputGetter,
            builtin::RegExpInputSetter,
        );
        simple_install_getter_setter_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(regexp_fun),
            c"lastMatch".as_ptr(),
            builtin::RegExpLastMatchGetter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(regexp_fun),
            c"$&".as_ptr(),
            builtin::RegExpLastMatchGetter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(regexp_fun),
            c"lastParen".as_ptr(),
            builtin::RegExpLastParenGetter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(regexp_fun),
            c"$+".as_ptr(),
            builtin::RegExpLastParenGetter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(regexp_fun),
            c"leftContext".as_ptr(),
            builtin::RegExpLeftContextGetter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(regexp_fun),
            c"$`".as_ptr(),
            builtin::RegExpLeftContextGetter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(regexp_fun),
            c"rightContext".as_ptr(),
            builtin::RegExpRightContextGetter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(regexp_fun),
            c"$'".as_ptr(),
            builtin::RegExpRightContextGetter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(regexp_fun),
            c"$1".as_ptr(),
            builtin::RegExpCapture1Getter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(regexp_fun),
            c"$2".as_ptr(),
            builtin::RegExpCapture2Getter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(regexp_fun),
            c"$3".as_ptr(),
            builtin::RegExpCapture3Getter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(regexp_fun),
            c"$4".as_ptr(),
            builtin::RegExpCapture4Getter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(regexp_fun),
            c"$5".as_ptr(),
            builtin::RegExpCapture5Getter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(regexp_fun),
            c"$6".as_ptr(),
            builtin::RegExpCapture6Getter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(regexp_fun),
            c"$7".as_ptr(),
            builtin::RegExpCapture7Getter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(regexp_fun),
            c"$8".as_ptr(),
            builtin::RegExpCapture8Getter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(regexp_fun),
            c"$9".as_ptr(),
            builtin::RegExpCapture9Getter,
            builtin::EmptyFunction1,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(regexp_fun),
            c"escape".as_ptr(),
            builtin::RegExpEscape,
            1,
            ADAPT,
            DONT_ENUM,
        );
        set_constructor_instance_type((*this).isolate, regexp_fun, instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE);
        let initial_map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(regexp_fun.arrow().arrow().arrow()),
            Self::isolate(this),
        );
        Map::ensure_descriptor_slack((*this).isolate, initial_map, 1);
        // ECMA-262, section 15.10.7.5.
        let writable = DONT_ENUM | DONT_DELETE;
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::last_index_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            JSRegExp::LAST_INDEX_OFFSET,
            writable,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(initial_map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // Create the last match info.
        let last_match_info =
            RegExpMatchInfo::make(Self::isolate(this), RegExpMatchInfo::MIN_CAPACITY as i32, AllocationType::Young);
        Context::set_regexp_last_match_info(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            last_match_info.deref(),
        );
        // --- R e g E x p S t r i n g  I t e r a t o r ---
        let iterator_prototype = DirectHandle::<JSObject>::with_object(
            Context::initial_iterator_prototype(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let regexp_string_iterator_prototype = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(Self::isolate(this))),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::force_set_prototype(
            Self::isolate(this),
            regexp_string_iterator_prototype,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(iterator_prototype),
        );
        install_to_string_tag_str(
            Self::isolate(this),
            regexp_string_iterator_prototype,
            c"RegExp String Iterator".as_ptr(),
        );
        simple_install_function(
            Self::isolate(this),
            regexp_string_iterator_prototype,
            c"next".as_ptr(),
            builtin::RegExpStringIteratorPrototypeNext,
            0,
            ADAPT,
            DONT_ENUM,
        );
        let regexp_string_iterator_function = create_function_str(
            Self::isolate(this),
            c"RegExpStringIterator".as_ptr(),
            instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE,
            size_of::<JSRegExpStringIterator>() as i32,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_direct_handle_js_object(regexp_string_iterator_prototype),
            builtin::Illegal,
            0,
            DONT_ADAPT,
        );
        SharedFunctionInfo::set_native(
            JSFunction::shared(regexp_string_iterator_function.arrow().arrow().arrow()).arrow(),
            false,
        );
        Context::set_initial_regexp_string_iterator_prototype_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            JSFunction::initial_map(regexp_string_iterator_function.arrow().arrow().arrow()),
        );
        // -- E r r o r
        install_error(
            (*this).isolate,
            global,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::error_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            ContextField::ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- A g g r e g a t e E r r o r
        install_error(
            (*this).isolate,
            global,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::aggregate_error_string::<
                Isolate,
            >(factory as *mut FactoryBase<Factory>)),
            ContextField::AGGREGATE_ERROR_FUNCTION_INDEX as i32,
            builtin::AggregateErrorConstructor,
            2,
        );
        // -- E v a l E r r o r
        install_error(
            (*this).isolate,
            global,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::eval_error_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            ContextField::EVAL_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- R a n g e E r r o r
        install_error(
            (*this).isolate,
            global,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::range_error_string::<
                Isolate,
            >(factory as *mut FactoryBase<Factory>)),
            ContextField::RANGE_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- R e f e r e n c e E r r o r
        install_error(
            (*this).isolate,
            global,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::reference_error_string::<
                Isolate,
            >(factory as *mut FactoryBase<Factory>)),
            ContextField::REFERENCE_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- S y n t a x E r r o r
        install_error(
            (*this).isolate,
            global,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::syntax_error_string::<
                Isolate,
            >(factory as *mut FactoryBase<Factory>)),
            ContextField::SYNTAX_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- T y p e E r r o r
        install_error(
            (*this).isolate,
            global,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::type_error_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            ContextField::TYPE_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- U R I E r r o r
        install_error(
            (*this).isolate,
            global,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::uri_error_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            ContextField::URI_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- S u p p r e s s e d E r r o r
        install_error(
            (*this).isolate,
            global,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::suppressed_error_string::<
                Isolate,
            >(factory as *mut FactoryBase<Factory>)),
            ContextField::SUPPRESSED_ERROR_FUNCTION_INDEX as i32,
            builtin::SuppressedErrorConstructor,
            3,
        );
        // Initialize the embedder data slot.
        // TODO(ishell): microtask queue pointer will be moved from native context
        // to the embedder data array so we don't need an empty embedder data array.
        let embedder_data = Factory::new_embedder_data_array(factory, 5);
        Context::set_embedder_data(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            embedder_data.deref().base,
        );
        // -- g l o b a l T h i s
        let global_proxy = DirectHandle::<JSGlobalProxy>::with_object(
            NativeContext::global_proxy(Self::native_context(this).arrow().arrow().arrow()),
            (*this).isolate,
        );
        JSObject::add_property(
            (*this).isolate,
            global,
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::global_this_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::from_direct_handle_js_global_proxy(global_proxy),
            DONT_ENUM,
        );
        // -- J S O N
        let raw_json_map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            factory,
            instance_types::JS_RAW_JSON_TYPE,
            (size_of::<JSRawJson>() as i32).wrapping_add(TAGGED_SIZE),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            1,
            AllocationType::Map,
        ));
        Map::ensure_descriptor_slack((*this).isolate, raw_json_map, 1);
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::raw_json_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            size_of::<JSRawJson>() as i32,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(raw_json_map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        Map::set_prototype_isolate(
            Self::isolate(this),
            raw_json_map,
            DirectHandleNullJSPrototype::from_handle_null(FactoryBase::<Factory>::null_value(
                factory as *mut FactoryBase<Factory>,
            )),
            true,
        );
        Map::set_constructor(
            raw_json_map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(
                Context::object_function(Self::native_context(this).arrow().arrow().arrow() as *const Context)
                    .base
                    .base,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_js_raw_json_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            raw_json_map.deref(),
        );
        let json_object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function((*this).isolate)),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::add_property_str(
            (*this).isolate,
            global,
            c"JSON".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_js_object(json_object),
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            json_object,
            c"parse".as_ptr(),
            builtin::JsonParse,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            json_object,
            c"stringify".as_ptr(),
            builtin::JsonStringify,
            3,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            json_object,
            c"rawJSON".as_ptr(),
            builtin::JsonRawJson,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            json_object,
            c"isRawJSON".as_ptr(),
            builtin::JsonIsRawJson,
            1,
            ADAPT,
            DONT_ENUM,
        );
        install_to_string_tag_str((*this).isolate, json_object, c"JSON".as_ptr());
        Context::set_json_object(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            json_object.deref(),
        );
        // -- M a t h
        let math = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function((*this).isolate)),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::add_property_str(
            (*this).isolate,
            global,
            c"Math".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_js_object(math),
            DONT_ENUM,
        );
        simple_install_function((*this).isolate, math, c"abs".as_ptr(), builtin::MathAbs, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"acos".as_ptr(), builtin::MathAcos, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"acosh".as_ptr(), builtin::MathAcosh, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"asin".as_ptr(), builtin::MathAsin, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"asinh".as_ptr(), builtin::MathAsinh, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"atan".as_ptr(), builtin::MathAtan, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"atanh".as_ptr(), builtin::MathAtanh, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"atan2".as_ptr(), builtin::MathAtan2, 2, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"ceil".as_ptr(), builtin::MathCeil, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"cbrt".as_ptr(), builtin::MathCbrt, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"expm1".as_ptr(), builtin::MathExpm1, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"clz32".as_ptr(), builtin::MathClz32, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"cos".as_ptr(), builtin::MathCos, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"cosh".as_ptr(), builtin::MathCosh, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"exp".as_ptr(), builtin::MathExp, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"floor".as_ptr(), builtin::MathFloor, 1, ADAPT, DONT_ENUM);
        simple_install_function(
            (*this).isolate,
            math,
            c"f16round".as_ptr(),
            builtin::MathF16round,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function((*this).isolate, math, c"fround".as_ptr(), builtin::MathFround, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"hypot".as_ptr(), builtin::MathHypot, 2, DONT_ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"imul".as_ptr(), builtin::MathImul, 2, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"log".as_ptr(), builtin::MathLog, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"log1p".as_ptr(), builtin::MathLog1p, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"log2".as_ptr(), builtin::MathLog2, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"log10".as_ptr(), builtin::MathLog10, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"max".as_ptr(), builtin::MathMax, 2, DONT_ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"min".as_ptr(), builtin::MathMin, 2, DONT_ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"pow".as_ptr(), builtin::MathPow, 2, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"random".as_ptr(), builtin::MathRandom, 0, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"round".as_ptr(), builtin::MathRound, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"sign".as_ptr(), builtin::MathSign, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"sin".as_ptr(), builtin::MathSin, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"sinh".as_ptr(), builtin::MathSinh, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"sqrt".as_ptr(), builtin::MathSqrt, 1, ADAPT, DONT_ENUM);
        simple_install_function(
            (*this).isolate,
            math,
            c"sumPrecise".as_ptr(),
            builtin::MathSumPrecise,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function((*this).isolate, math, c"tan".as_ptr(), builtin::MathTan, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"tanh".as_ptr(), builtin::MathTanh, 1, ADAPT, DONT_ENUM);
        simple_install_function((*this).isolate, math, c"trunc".as_ptr(), builtin::MathTrunc, 1, ADAPT, DONT_ENUM);
        // Install math constants.
        let e = exp(1.0);
        let pi: f64 = 3.1415926535897932;
        install_constant(
            (*this).isolate,
            math,
            c"E".as_ptr(),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                e,
            )),
        );
        install_constant(
            (*this).isolate,
            math,
            c"LN10".as_ptr(),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                log(10.0),
            )),
        );
        install_constant(
            (*this).isolate,
            math,
            c"LN2".as_ptr(),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                log(2.0),
            )),
        );
        install_constant(
            (*this).isolate,
            math,
            c"LOG10E".as_ptr(),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                log10(e),
            )),
        );
        install_constant(
            (*this).isolate,
            math,
            c"LOG2E".as_ptr(),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                log2(e),
            )),
        );
        install_constant(
            (*this).isolate,
            math,
            c"PI".as_ptr(),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                pi,
            )),
        );
        install_constant(
            (*this).isolate,
            math,
            c"SQRT1_2".as_ptr(),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                rt::math::sqrt(0.5f64),
            )),
        );
        install_constant(
            (*this).isolate,
            math,
            c"SQRT2".as_ptr(),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                rt::math::sqrt(2.0f64),
            )),
        );
        install_to_string_tag_str((*this).isolate, math, c"Math".as_ptr());
        // -- I n t l
        let intl = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function((*this).isolate)),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::add_property_str(
            (*this).isolate,
            global,
            c"Intl".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_js_object(intl),
            DONT_ENUM,
        );
        // https://tc39.es/ecma402/#sec-Intl-toStringTag
        // The initial value of the @@toStringTag property is the string value
        // *"Intl"*.
        install_to_string_tag_str((*this).isolate, intl, c"Intl".as_ptr());
        simple_install_function(
            Self::isolate(this),
            intl,
            c"getCanonicalLocales".as_ptr(),
            builtin::IntlGetCanonicalLocales,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            intl,
            c"supportedValuesOf".as_ptr(),
            builtin::IntlSupportedValuesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- D a t e T i m e F o r m a t
        let date_time_format_constructor = install_function_str(
            (*this).isolate,
            intl,
            c"DateTimeFormat".as_ptr(),
            instance_types::JS_DATE_TIME_FORMAT_TYPE,
            JSDateTimeFormat::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::DateTimeFormatConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            (*this).isolate,
            date_time_format_constructor,
            ContextField::INTL_DATE_TIME_FORMAT_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_function(date_time_format_constructor),
            c"supportedLocalesOf".as_ptr(),
            builtin::DateTimeFormatSupportedLocalesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, Tagged<JSObject>, JSObject, UnionHeapNumberBigInt>(
                JSFunction::prototype(date_time_format_constructor.arrow().arrow().arrow()),
            ),
            (*this).isolate,
        );
        install_to_string_tag_str((*this).isolate, prototype, c"Intl.DateTimeFormat".as_ptr());
        simple_install_function(
            (*this).isolate,
            prototype,
            c"resolvedOptions".as_ptr(),
            builtin::DateTimeFormatPrototypeResolvedOptions,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"formatToParts".as_ptr(),
            builtin::DateTimeFormatPrototypeFormatToParts,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::format_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::DateTimeFormatPrototypeFormat,
            DONT_ADAPT,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"formatRange".as_ptr(),
            builtin::DateTimeFormatPrototypeFormatRange,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"formatRangeToParts".as_ptr(),
            builtin::DateTimeFormatPrototypeFormatRangeToParts,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- N u m b e r F o r m a t
        let number_format_constructor = install_function_str(
            (*this).isolate,
            intl,
            c"NumberFormat".as_ptr(),
            instance_types::JS_NUMBER_FORMAT_TYPE,
            JSNumberFormat::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::NumberFormatConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            (*this).isolate,
            number_format_constructor,
            ContextField::INTL_NUMBER_FORMAT_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_function(number_format_constructor),
            c"supportedLocalesOf".as_ptr(),
            builtin::NumberFormatSupportedLocalesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, Tagged<JSObject>, JSObject, UnionHeapNumberBigInt>(
                JSFunction::prototype(number_format_constructor.arrow().arrow().arrow()),
            ),
            (*this).isolate,
        );
        install_to_string_tag_str((*this).isolate, prototype, c"Intl.NumberFormat".as_ptr());
        simple_install_function(
            (*this).isolate,
            prototype,
            c"resolvedOptions".as_ptr(),
            builtin::NumberFormatPrototypeResolvedOptions,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"formatToParts".as_ptr(),
            builtin::NumberFormatPrototypeFormatToParts,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::format_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::NumberFormatPrototypeFormatNumber,
            DONT_ADAPT,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"formatRange".as_ptr(),
            builtin::NumberFormatPrototypeFormatRange,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"formatRangeToParts".as_ptr(),
            builtin::NumberFormatPrototypeFormatRangeToParts,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- C o l l a t o r
        let collator_constructor = install_function_str(
            (*this).isolate,
            intl,
            c"Collator".as_ptr(),
            instance_types::JS_COLLATOR_TYPE,
            JSCollator::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::CollatorConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            (*this).isolate,
            collator_constructor,
            ContextField::INTL_COLLATOR_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_function(collator_constructor),
            c"supportedLocalesOf".as_ptr(),
            builtin::CollatorSupportedLocalesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, Tagged<JSObject>, JSObject, UnionHeapNumberBigInt>(
                JSFunction::prototype(collator_constructor.arrow().arrow().arrow()),
            ),
            (*this).isolate,
        );
        install_to_string_tag_str((*this).isolate, prototype, c"Intl.Collator".as_ptr());
        simple_install_function(
            (*this).isolate,
            prototype,
            c"resolvedOptions".as_ptr(),
            builtin::CollatorPrototypeResolvedOptions,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::compare_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::CollatorPrototypeCompare,
            DONT_ADAPT,
        );
        // -- V 8 B r e a k I t e r a t o r
        let v8_break_iterator_constructor = install_function_str(
            (*this).isolate,
            intl,
            c"v8BreakIterator".as_ptr(),
            instance_types::JS_V8_BREAK_ITERATOR_TYPE,
            JSV8BreakIterator::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::V8BreakIteratorConstructor,
            0,
            DONT_ADAPT,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(v8_break_iterator_constructor),
            c"supportedLocalesOf".as_ptr(),
            builtin::V8BreakIteratorSupportedLocalesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, Tagged<JSObject>, JSObject, UnionHeapNumberBigInt>(
                JSFunction::prototype(v8_break_iterator_constructor.arrow().arrow().arrow()),
            ),
            (*this).isolate,
        );
        install_to_string_tag(
            (*this).isolate,
            prototype,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::object_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"resolvedOptions".as_ptr(),
            builtin::V8BreakIteratorPrototypeResolvedOptions,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::adopt_text_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            builtin::V8BreakIteratorPrototypeAdoptText,
            DONT_ADAPT,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::first_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::V8BreakIteratorPrototypeFirst,
            DONT_ADAPT,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::next_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::V8BreakIteratorPrototypeNext,
            DONT_ADAPT,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::current_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::V8BreakIteratorPrototypeCurrent,
            DONT_ADAPT,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::break_type_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            builtin::V8BreakIteratorPrototypeBreakType,
            DONT_ADAPT,
        );
        // -- P l u r a l R u l e s
        let plural_rules_constructor = install_function_str(
            (*this).isolate,
            intl,
            c"PluralRules".as_ptr(),
            instance_types::JS_PLURAL_RULES_TYPE,
            JSPluralRules::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::PluralRulesConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            (*this).isolate,
            plural_rules_constructor,
            ContextField::INTL_PLURAL_RULES_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_function(plural_rules_constructor),
            c"supportedLocalesOf".as_ptr(),
            builtin::PluralRulesSupportedLocalesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, Tagged<JSObject>, JSObject, UnionHeapNumberBigInt>(
                JSFunction::prototype(plural_rules_constructor.arrow().arrow().arrow()),
            ),
            (*this).isolate,
        );
        install_to_string_tag_str((*this).isolate, prototype, c"Intl.PluralRules".as_ptr());
        simple_install_function(
            (*this).isolate,
            prototype,
            c"resolvedOptions".as_ptr(),
            builtin::PluralRulesPrototypeResolvedOptions,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"select".as_ptr(),
            builtin::PluralRulesPrototypeSelect,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"selectRange".as_ptr(),
            builtin::PluralRulesPrototypeSelectRange,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- R e l a t i v e T i m e F o r m a t
        let relative_time_format_fun = install_function_str(
            Self::isolate(this),
            intl,
            c"RelativeTimeFormat".as_ptr(),
            instance_types::JS_RELATIVE_TIME_FORMAT_TYPE,
            JSRelativeTimeFormat::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::RelativeTimeFormatConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            (*this).isolate,
            relative_time_format_fun,
            ContextField::INTL_RELATIVE_TIME_FORMAT_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_function(relative_time_format_fun),
            c"supportedLocalesOf".as_ptr(),
            builtin::RelativeTimeFormatSupportedLocalesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Setup %RelativeTimeFormatPrototype%.
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                relative_time_format_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        install_to_string_tag_str(Self::isolate(this), prototype, c"Intl.RelativeTimeFormat".as_ptr());
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"resolvedOptions".as_ptr(),
            builtin::RelativeTimeFormatPrototypeResolvedOptions,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"format".as_ptr(),
            builtin::RelativeTimeFormatPrototypeFormat,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"formatToParts".as_ptr(),
            builtin::RelativeTimeFormatPrototypeFormatToParts,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- L i s t F o r m a t
        let list_format_fun = install_function_str(
            Self::isolate(this),
            intl,
            c"ListFormat".as_ptr(),
            instance_types::JS_LIST_FORMAT_TYPE,
            JSListFormat::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::ListFormatConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            (*this).isolate,
            list_format_fun,
            ContextField::INTL_LIST_FORMAT_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_function(list_format_fun),
            c"supportedLocalesOf".as_ptr(),
            builtin::ListFormatSupportedLocalesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Setup %ListFormatPrototype%.
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                list_format_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        install_to_string_tag_str(Self::isolate(this), prototype, c"Intl.ListFormat".as_ptr());
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"resolvedOptions".as_ptr(),
            builtin::ListFormatPrototypeResolvedOptions,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"format".as_ptr(),
            builtin::ListFormatPrototypeFormat,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"formatToParts".as_ptr(),
            builtin::ListFormatPrototypeFormatToParts,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- L o c a l e
        let locale_fun = install_function_str(
            Self::isolate(this),
            intl,
            c"Locale".as_ptr(),
            instance_types::JS_LOCALE_TYPE,
            JSLocale::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::LocaleConstructor,
            1,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            Self::isolate(this),
            locale_fun,
            ContextField::INTL_LOCALE_FUNCTION_INDEX as i32,
        );
        // Setup %LocalePrototype%.
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                locale_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        install_to_string_tag_str(Self::isolate(this), prototype, c"Intl.Locale".as_ptr());
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"toString".as_ptr(),
            builtin::LocalePrototypeToString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"maximize".as_ptr(),
            builtin::LocalePrototypeMaximize,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"minimize".as_ptr(),
            builtin::LocalePrototypeMinimize,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Base locale getters.
        simple_install_getter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::language_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::LocalePrototypeLanguage,
            ADAPT,
        );
        simple_install_getter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::script_string_2::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::LocalePrototypeScript,
            ADAPT,
        );
        simple_install_getter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::region_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::LocalePrototypeRegion,
            ADAPT,
        );
        simple_install_getter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::variants_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::LocalePrototypeVariants,
            ADAPT,
        );
        simple_install_getter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::base_name_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::LocalePrototypeBaseName,
            ADAPT,
        );
        // Unicode extension getters.
        simple_install_getter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::calendar_string(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::LocalePrototypeCalendar,
            ADAPT,
        );
        simple_install_getter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::case_first_string(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::LocalePrototypeCaseFirst,
            ADAPT,
        );
        simple_install_getter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::collation_string(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::LocalePrototypeCollation,
            ADAPT,
        );
        simple_install_getter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::first_day_of_week_string(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::LocalePrototypeFirstDayOfWeek,
            ADAPT,
        );
        simple_install_getter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::hour_cycle_string(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::LocalePrototypeHourCycle,
            ADAPT,
        );
        simple_install_getter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::numeric_string(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::LocalePrototypeNumeric,
            ADAPT,
        );
        simple_install_getter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::numbering_system_string(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::LocalePrototypeNumberingSystem,
            ADAPT,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"getCalendars".as_ptr(),
            builtin::LocalePrototypeGetCalendars,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"getCollations".as_ptr(),
            builtin::LocalePrototypeGetCollations,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"getHourCycles".as_ptr(),
            builtin::LocalePrototypeGetHourCycles,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"getNumberingSystems".as_ptr(),
            builtin::LocalePrototypeGetNumberingSystems,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"getTimeZones".as_ptr(),
            builtin::LocalePrototypeGetTimeZones,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"getTextInfo".as_ptr(),
            builtin::LocalePrototypeGetTextInfo,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"getWeekInfo".as_ptr(),
            builtin::LocalePrototypeGetWeekInfo,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- D i s p l a y N a m e s
        let display_names_fun = install_function_str(
            Self::isolate(this),
            intl,
            c"DisplayNames".as_ptr(),
            instance_types::JS_DISPLAY_NAMES_TYPE,
            JSDisplayNames::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::DisplayNamesConstructor,
            2,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            Self::isolate(this),
            display_names_fun,
            ContextField::INTL_DISPLAY_NAMES_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_function(display_names_fun),
            c"supportedLocalesOf".as_ptr(),
            builtin::DisplayNamesSupportedLocalesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Setup %DisplayNamesPrototype%.
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                display_names_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        install_to_string_tag_str(Self::isolate(this), prototype, c"Intl.DisplayNames".as_ptr());
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"resolvedOptions".as_ptr(),
            builtin::DisplayNamesPrototypeResolvedOptions,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"of".as_ptr(),
            builtin::DisplayNamesPrototypeOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- S e g m e n t e r
        let segmenter_fun = install_function_str(
            Self::isolate(this),
            intl,
            c"Segmenter".as_ptr(),
            instance_types::JS_SEGMENTER_TYPE,
            JSSegmenter::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::SegmenterConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            (*this).isolate,
            segmenter_fun,
            ContextField::INTL_SEGMENTER_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_function(segmenter_fun),
            c"supportedLocalesOf".as_ptr(),
            builtin::SegmenterSupportedLocalesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Setup %SegmenterPrototype%.
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                segmenter_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        // https://tc39.es/ecma262/#sec-intl.segmenter.prototype-@@tostringtag
        //
        // Intl.Segmenter.prototype [ @@toStringTag ]
        //
        // The initial value of the @@toStringTag property is the String value
        // "Intl.Segmenter".
        install_to_string_tag_str(Self::isolate(this), prototype, c"Intl.Segmenter".as_ptr());
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"resolvedOptions".as_ptr(),
            builtin::SegmenterPrototypeResolvedOptions,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"segment".as_ptr(),
            builtin::SegmenterPrototypeSegment,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Setup %SegmentsPrototype%.
        let prototype = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(Self::isolate(this))),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let name_string = Name::to_function_name(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::segments_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        )
        .to_handle_checked();
        let segments_fun = create_function(
            Self::isolate(this),
            name_string,
            instance_types::JS_SEGMENTS_TYPE,
            JSSegments::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_direct_handle_js_object(prototype),
            builtin::Illegal,
            0,
            DONT_ADAPT,
        );
        SharedFunctionInfo::set_native(JSFunction::shared(segments_fun.arrow().arrow().arrow()).arrow(), false);
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"containing".as_ptr(),
            builtin::SegmentsPrototypeContaining,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        install_function_at_symbol(
            (*this).isolate,
            prototype,
            DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::iterator_symbol(
                factory as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.iterator]".as_ptr(),
            builtin::SegmentsPrototypeIterator,
            0,
            ADAPT,
            DONT_ENUM,
        );
        let segments_map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(segments_fun.arrow().arrow().arrow()),
            Self::isolate(this),
        );
        Context::set_intl_segments_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            segments_map.deref(),
        );
        // Setup %SegmentIteratorPrototype%.
        let iterator_prototype = DirectHandle::<JSObject>::with_object(
            Context::initial_iterator_prototype(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let prototype = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(Self::isolate(this))),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::force_set_prototype(
            Self::isolate(this),
            prototype,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(iterator_prototype),
        );
        // https://tc39.es/ecma262/#sec-%segmentiteratorprototype%.@@tostringtag
        //
        // %SegmentIteratorPrototype% [ @@toStringTag ]
        //
        // The initial value of the @@toStringTag property is the String value
        // "Segmenter String Iterator".
        install_to_string_tag_str(Self::isolate(this), prototype, c"Segmenter String Iterator".as_ptr());
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"next".as_ptr(),
            builtin::SegmentIteratorPrototypeNext,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Setup SegmentIterator constructor.
        let name_string = Name::to_function_name(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::segment_iterator_string::<
                Isolate,
            >(factory as *mut FactoryBase<Factory>)),
        )
        .to_handle_checked();
        let segment_iterator_fun = create_function(
            Self::isolate(this),
            name_string,
            instance_types::JS_SEGMENT_ITERATOR_TYPE,
            JSSegmentIterator::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_direct_handle_js_object(prototype),
            builtin::Illegal,
            0,
            DONT_ADAPT,
        );
        SharedFunctionInfo::set_native(JSFunction::shared(segment_iterator_fun.arrow().arrow().arrow()).arrow(), false);
        let segment_iterator_map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(segment_iterator_fun.arrow().arrow().arrow()),
            Self::isolate(this),
        );
        Context::set_intl_segment_iterator_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            segment_iterator_map.deref(),
        );
        // Set up the maps for SegmentDataObjects, with and without "isWordLike"
        // property.
        let num_properties: i32 = 3;
        let num_properties_with_wordlike: i32 = 3 + 1;
        let instance_size = JSObject::HEADER_SIZE + 3 * TAGGED_SIZE;
        let instance_size_with_wordlike = JSObject::HEADER_SIZE + (3 + 1) * TAGGED_SIZE;
        let mut map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            factory,
            instance_types::JS_OBJECT_TYPE,
            instance_size,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            num_properties,
            AllocationType::Map,
        ));
        let map_with_wordlike = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            factory,
            instance_types::JS_OBJECT_TYPE,
            instance_size_with_wordlike,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            num_properties_with_wordlike,
            AllocationType::Map,
        ));
        Map::set_constructor(
            map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(
                Context::object_function(Self::native_context(this).arrow().arrow().arrow() as *const Context)
                    .base
                    .base,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_constructor(
            map_with_wordlike.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(
                Context::object_function(Self::native_context(this).arrow().arrow().arrow() as *const Context)
                    .base
                    .base,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_prototype(
            map.arrow().arrow().arrow(),
            TaggedJSPrototype::from_tagged::<JSObject>(Isolate::initial_object_prototype((*this).isolate).deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_prototype(
            map_with_wordlike.arrow().arrow().arrow(),
            TaggedJSPrototype::from_tagged::<JSObject>(Isolate::initial_object_prototype((*this).isolate).deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::ensure_descriptor_slack((*this).isolate, map, num_properties);
        Map::ensure_descriptor_slack((*this).isolate, map_with_wordlike, num_properties_with_wordlike);
        let start_offset = JSObject::HEADER_SIZE;
        let mut offset = start_offset;
        // segment
        let mut d = Descriptor::data_field_isolate(
            (*this).isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::segment_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            offset,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), (*this).isolate, &raw mut d);
        Map::append_descriptor(map_with_wordlike.arrow().arrow().arrow(), (*this).isolate, &raw mut d);
        offset = offset.wrapping_add(TAGGED_SIZE);
        // index
        let mut d = Descriptor::data_field_isolate(
            (*this).isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::index_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            offset,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), (*this).isolate, &raw mut d);
        Map::append_descriptor(map_with_wordlike.arrow().arrow().arrow(), (*this).isolate, &raw mut d);
        offset = offset.wrapping_add(TAGGED_SIZE);
        // input
        let mut d = Descriptor::data_field_isolate(
            (*this).isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::input_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            offset,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), (*this).isolate, &raw mut d);
        Map::append_descriptor(map_with_wordlike.arrow().arrow().arrow(), (*this).isolate, &raw mut d);
        offset = offset.wrapping_add(TAGGED_SIZE);
        // isWordLike
        let mut d = Descriptor::data_field_isolate(
            (*this).isolate,
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::is_word_like_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            offset,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(map_with_wordlike.arrow().arrow().arrow(), (*this).isolate, &raw mut d);
        offset = offset.wrapping_add(TAGGED_SIZE);
        Context::set_intl_segment_data_object_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        Context::set_intl_segment_data_object_wordlike_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map_with_wordlike.deref(),
        );
        // -- D u r a t i o n F o r m a t
        let duration_format_fun = install_function_str(
            Self::isolate(this),
            intl,
            c"DurationFormat".as_ptr(),
            instance_types::JS_DURATION_FORMAT_TYPE,
            JSDurationFormat::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::DurationFormatConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            Self::isolate(this),
            duration_format_fun,
            ContextField::INTL_DURATION_FORMAT_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_function(duration_format_fun),
            c"supportedLocalesOf".as_ptr(),
            builtin::DurationFormatSupportedLocalesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                duration_format_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        install_to_string_tag_str(Self::isolate(this), prototype, c"Intl.DurationFormat".as_ptr());
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"resolvedOptions".as_ptr(),
            builtin::DurationFormatPrototypeResolvedOptions,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"format".as_ptr(),
            builtin::DurationFormatPrototypeFormat,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"formatToParts".as_ptr(),
            builtin::DurationFormatPrototypeFormatToParts,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- A r r a y B u f f e r
        let name =
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::array_buffer_string::<
                Isolate,
            >(factory as *mut FactoryBase<Factory>));
        let array_buffer_fun = Self::create_array_buffer(this, name, ArrayBufferKind::ARRAY_BUFFER);
        JSObject::add_property(
            (*this).isolate,
            global,
            DirectHandle::<Name>::from_direct_handle(name),
            DirectHandle::<Object>::from_direct_handle_js_function(array_buffer_fun),
            DONT_ENUM,
        );
        install_with_intrinsic_default_proto(
            (*this).isolate,
            array_buffer_fun,
            ContextField::ARRAY_BUFFER_FUN_INDEX as i32,
        );
        install_species_getter((*this).isolate, array_buffer_fun);
        let array_buffer_noinit_fun = DirectHandle::<JSFunction>::from_handle(simple_create_function(
            (*this).isolate,
            DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"arrayBufferConstructor_DoNotInitialize".as_ptr(),
                    __size: 38,
                    _of: std::marker::PhantomData,
                },
            )),
            builtin::ArrayBufferConstructor_DoNotInitialize,
            1,
            DONT_ADAPT,
        ));
        Context::set_array_buffer_noinit_fun(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            array_buffer_noinit_fun.deref(),
        );
        let array_buffer_prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                array_buffer_fun.arrow().arrow().arrow(),
            )),
            (*this).isolate,
        );
        simple_install_getter(
            (*this).isolate,
            array_buffer_prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::max_byte_length_string::<
                Isolate,
            >(factory as *mut FactoryBase<Factory>)),
            builtin::ArrayBufferPrototypeGetMaxByteLength,
            ADAPT,
        );
        simple_install_getter(
            (*this).isolate,
            array_buffer_prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::resizable_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::ArrayBufferPrototypeGetResizable,
            ADAPT,
        );
        simple_install_function(
            (*this).isolate,
            array_buffer_prototype,
            c"resize".as_ptr(),
            builtin::ArrayBufferPrototypeResize,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            array_buffer_prototype,
            c"transfer".as_ptr(),
            builtin::ArrayBufferPrototypeTransfer,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            array_buffer_prototype,
            c"transferToFixedLength".as_ptr(),
            builtin::ArrayBufferPrototypeTransferToFixedLength,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_getter(
            (*this).isolate,
            array_buffer_prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::detached_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::ArrayBufferPrototypeGetDetached,
            ADAPT,
        );
        // -- S h a r e d A r r a y B u f f e r
        let name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::shared_array_buffer_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        );
        let shared_array_buffer_fun = Self::create_array_buffer(this, name, ArrayBufferKind::SHARED_ARRAY_BUFFER);
        install_with_intrinsic_default_proto(
            (*this).isolate,
            shared_array_buffer_fun,
            ContextField::SHARED_ARRAY_BUFFER_FUN_INDEX as i32,
        );
        install_species_getter((*this).isolate, shared_array_buffer_fun);
        let shared_array_buffer_prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                shared_array_buffer_fun.arrow().arrow().arrow(),
            )),
            (*this).isolate,
        );
        simple_install_getter(
            (*this).isolate,
            shared_array_buffer_prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::max_byte_length_string::<
                Isolate,
            >(factory as *mut FactoryBase<Factory>)),
            builtin::SharedArrayBufferPrototypeGetMaxByteLength,
            ADAPT,
        );
        simple_install_getter(
            (*this).isolate,
            shared_array_buffer_prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::growable_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::SharedArrayBufferPrototypeGetGrowable,
            ADAPT,
        );
        simple_install_function(
            (*this).isolate,
            shared_array_buffer_prototype,
            c"grow".as_ptr(),
            builtin::SharedArrayBufferPrototypeGrow,
            1,
            ADAPT,
            DONT_ENUM,
        );
        // -- A t o m i c s
        let atomics_object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function((*this).isolate)),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::add_property_str(
            (*this).isolate,
            global,
            c"Atomics".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_js_object(atomics_object),
            DONT_ENUM,
        );
        install_to_string_tag_str((*this).isolate, atomics_object, c"Atomics".as_ptr());
        simple_install_function(
            (*this).isolate,
            atomics_object,
            c"load".as_ptr(),
            builtin::AtomicsLoad,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            atomics_object,
            c"store".as_ptr(),
            builtin::AtomicsStore,
            3,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            atomics_object,
            c"add".as_ptr(),
            builtin::AtomicsAdd,
            3,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            atomics_object,
            c"sub".as_ptr(),
            builtin::AtomicsSub,
            3,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            atomics_object,
            c"and".as_ptr(),
            builtin::AtomicsAnd,
            3,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            atomics_object,
            c"or".as_ptr(),
            builtin::AtomicsOr,
            3,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            atomics_object,
            c"xor".as_ptr(),
            builtin::AtomicsXor,
            3,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            atomics_object,
            c"exchange".as_ptr(),
            builtin::AtomicsExchange,
            3,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            atomics_object,
            c"compareExchange".as_ptr(),
            builtin::AtomicsCompareExchange,
            4,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            atomics_object,
            c"isLockFree".as_ptr(),
            builtin::AtomicsIsLockFree,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            atomics_object,
            c"wait".as_ptr(),
            builtin::AtomicsWait,
            4,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            atomics_object,
            c"waitAsync".as_ptr(),
            builtin::AtomicsWaitAsync,
            4,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            atomics_object,
            c"notify".as_ptr(),
            builtin::AtomicsNotify,
            3,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            atomics_object,
            c"pause".as_ptr(),
            builtin::AtomicsPause,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- T y p e d A r r a y
        let typed_array_fun = create_function(
            (*this).isolate,
            DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TypedArray".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
            )),
            instance_types::JS_TYPED_ARRAY_TYPE,
            JSTypedArray::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::TypedArrayBaseConstructor,
            0,
            ADAPT,
        );
        SharedFunctionInfo::set_native(JSFunction::shared(typed_array_fun.arrow().arrow().arrow()).arrow(), false);
        install_species_getter((*this).isolate, typed_array_fun);
        Context::set_typed_array_function(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            typed_array_fun.deref(),
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(typed_array_fun),
            c"of".as_ptr(),
            builtin::TypedArrayOf,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(typed_array_fun),
            c"from".as_ptr(),
            builtin::TypedArrayFrom,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Setup %TypedArrayPrototype%.
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                typed_array_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        Context::set_typed_array_prototype(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            prototype.deref(),
        );
        // Install the "buffer", "byteOffset", "byteLength", "length"
        // and @@toStringTag getters on the {prototype}.
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::buffer_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::TypedArrayPrototypeBuffer,
            DONT_ADAPT,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::byte_length_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            builtin::TypedArrayPrototypeByteLength,
            ADAPT,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::byte_offset_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            builtin::TypedArrayPrototypeByteOffset,
            ADAPT,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::TypedArrayPrototypeLength,
            ADAPT,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::to_string_tag_symbol(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::TypedArrayPrototypeToStringTag,
            ADAPT,
        );
        // Install "keys", "values" and "entries" methods on the {prototype}.
        install_function_with_builtin_id(
            (*this).isolate,
            prototype,
            c"entries".as_ptr(),
            builtin::TypedArrayPrototypeEntries,
            0,
            DONT_ADAPT,
        );
        install_function_with_builtin_id(
            (*this).isolate,
            prototype,
            c"keys".as_ptr(),
            builtin::TypedArrayPrototypeKeys,
            0,
            DONT_ADAPT,
        );
        let values = DirectHandle::<JSFunction>::from_handle(install_function_with_builtin_id(
            (*this).isolate,
            prototype,
            c"values".as_ptr(),
            builtin::TypedArrayPrototypeValues,
            0,
            DONT_ADAPT,
        ));
        JSObject::add_property(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::iterator_symbol(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_function(values),
            DONT_ENUM,
        );
        // TODO(caitp): alphasort accessors/methods
        simple_install_function(
            (*this).isolate,
            prototype,
            c"at".as_ptr(),
            builtin::TypedArrayPrototypeAt,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"copyWithin".as_ptr(),
            builtin::TypedArrayPrototypeCopyWithin,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"every".as_ptr(),
            builtin::TypedArrayPrototypeEvery,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"fill".as_ptr(),
            builtin::TypedArrayPrototypeFill,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"filter".as_ptr(),
            builtin::TypedArrayPrototypeFilter,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"find".as_ptr(),
            builtin::TypedArrayPrototypeFind,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"findIndex".as_ptr(),
            builtin::TypedArrayPrototypeFindIndex,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"findLast".as_ptr(),
            builtin::TypedArrayPrototypeFindLast,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"findLastIndex".as_ptr(),
            builtin::TypedArrayPrototypeFindLastIndex,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"forEach".as_ptr(),
            builtin::TypedArrayPrototypeForEach,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"includes".as_ptr(),
            builtin::TypedArrayPrototypeIncludes,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"indexOf".as_ptr(),
            builtin::TypedArrayPrototypeIndexOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"join".as_ptr(),
            builtin::TypedArrayPrototypeJoin,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"lastIndexOf".as_ptr(),
            builtin::TypedArrayPrototypeLastIndexOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"map".as_ptr(),
            builtin::TypedArrayPrototypeMap,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"reverse".as_ptr(),
            builtin::TypedArrayPrototypeReverse,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"reduce".as_ptr(),
            builtin::TypedArrayPrototypeReduce,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"reduceRight".as_ptr(),
            builtin::TypedArrayPrototypeReduceRight,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"set".as_ptr(),
            builtin::TypedArrayPrototypeSet,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"slice".as_ptr(),
            builtin::TypedArrayPrototypeSlice,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"some".as_ptr(),
            builtin::TypedArrayPrototypeSome,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"sort".as_ptr(),
            builtin::TypedArrayPrototypeSort,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"subarray".as_ptr(),
            builtin::TypedArrayPrototypeSubArray,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"toReversed".as_ptr(),
            builtin::TypedArrayPrototypeToReversed,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"toSorted".as_ptr(),
            builtin::TypedArrayPrototypeToSorted,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"with".as_ptr(),
            builtin::TypedArrayPrototypeWith,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"toLocaleString".as_ptr(),
            builtin::TypedArrayPrototypeToLocaleString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        JSObject::add_property(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::to_string_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_function(array_prototype_to_string_fun),
            DONT_ENUM,
        );
        // -- T y p e d A r r a y s
        let fun = Self::install_typed_array(
            this,
            c"Uint8Array".as_ptr(),
            ElementsKind::UINT8_ELEMENTS,
            instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_UINT8_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto((*this).isolate, fun, ContextField::UINT8_ARRAY_FUN_INDEX as i32);
        let fun = Self::install_typed_array(
            this,
            c"Int8Array".as_ptr(),
            ElementsKind::INT8_ELEMENTS,
            instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_INT8_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto((*this).isolate, fun, ContextField::INT8_ARRAY_FUN_INDEX as i32);
        let fun = Self::install_typed_array(
            this,
            c"Uint16Array".as_ptr(),
            ElementsKind::UINT16_ELEMENTS,
            instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_UINT16_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto((*this).isolate, fun, ContextField::UINT16_ARRAY_FUN_INDEX as i32);
        let fun = Self::install_typed_array(
            this,
            c"Int16Array".as_ptr(),
            ElementsKind::INT16_ELEMENTS,
            instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_INT16_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto((*this).isolate, fun, ContextField::INT16_ARRAY_FUN_INDEX as i32);
        let fun = Self::install_typed_array(
            this,
            c"Uint32Array".as_ptr(),
            ElementsKind::UINT32_ELEMENTS,
            instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_UINT32_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto((*this).isolate, fun, ContextField::UINT32_ARRAY_FUN_INDEX as i32);
        let fun = Self::install_typed_array(
            this,
            c"Int32Array".as_ptr(),
            ElementsKind::INT32_ELEMENTS,
            instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_INT32_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto((*this).isolate, fun, ContextField::INT32_ARRAY_FUN_INDEX as i32);
        let fun = Self::install_typed_array(
            this,
            c"BigUint64Array".as_ptr(),
            ElementsKind::BIGUINT64_ELEMENTS,
            instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_BIGUINT64_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto((*this).isolate, fun, ContextField::BIGUINT64_ARRAY_FUN_INDEX as i32);
        let fun = Self::install_typed_array(
            this,
            c"BigInt64Array".as_ptr(),
            ElementsKind::BIGINT64_ELEMENTS,
            instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_BIGINT64_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto((*this).isolate, fun, ContextField::BIGINT64_ARRAY_FUN_INDEX as i32);
        let fun = Self::install_typed_array(
            this,
            c"Uint8ClampedArray".as_ptr(),
            ElementsKind::UINT8_CLAMPED_ELEMENTS,
            instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_UINT8_CLAMPED_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto((*this).isolate, fun, ContextField::UINT8_CLAMPED_ARRAY_FUN_INDEX as i32);
        let fun = Self::install_typed_array(
            this,
            c"Float32Array".as_ptr(),
            ElementsKind::FLOAT32_ELEMENTS,
            instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_FLOAT32_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto((*this).isolate, fun, ContextField::FLOAT32_ARRAY_FUN_INDEX as i32);
        let fun = Self::install_typed_array(
            this,
            c"Float64Array".as_ptr(),
            ElementsKind::FLOAT64_ELEMENTS,
            instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_FLOAT64_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto((*this).isolate, fun, ContextField::FLOAT64_ARRAY_FUN_INDEX as i32);
        let fun = Self::install_typed_array(
            this,
            c"Float16Array".as_ptr(),
            ElementsKind::FLOAT16_ELEMENTS,
            instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_FLOAT16_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto((*this).isolate, fun, ContextField::FLOAT16_ARRAY_FUN_INDEX as i32);
        let fields = ArrayName2 {
            __elems: [
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::read_string::<Isolate>(
                    factory as *mut FactoryBase<Factory>,
                )),
                DirectHandle::<Name>::from_handle_internalized_string(
                    FactoryBase::<Factory>::written_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
            ],
        };
        let mut map = create_literal_object_map_from_cache::<2, 2>(Self::isolate(this), &raw const fields);
        Context::set_set_unit8_array_result_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        let uint8_array_function =
            DirectHandle::<JSObject>::from_handle(cast::<Handle<Object>, Handle<JSObject>, JSObject, Object>(
                JSReceiver::get_property_str(
                    Self::isolate(this),
                    DirectHandle::<JSReceiver>::from_direct_handle_js_object(global),
                    c"Uint8Array".as_ptr(),
                )
                .to_handle_checked(),
            ));
        simple_install_function(
            Self::isolate(this),
            uint8_array_function,
            c"fromBase64".as_ptr(),
            builtin::Uint8ArrayFromBase64,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            uint8_array_function,
            c"fromHex".as_ptr(),
            builtin::Uint8ArrayFromHex,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let uint8_array_prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                cast::<DirectHandle<JSObject>, DirectHandle<JSFunction>, JSFunction, JSObject>(uint8_array_function)
                    .arrow()
                    .arrow()
                    .arrow(),
            )),
            Self::isolate(this),
        );
        simple_install_function(
            Self::isolate(this),
            uint8_array_prototype,
            c"toBase64".as_ptr(),
            builtin::Uint8ArrayPrototypeToBase64,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            uint8_array_prototype,
            c"setFromBase64".as_ptr(),
            builtin::Uint8ArrayPrototypeSetFromBase64,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            uint8_array_prototype,
            c"toHex".as_ptr(),
            builtin::Uint8ArrayPrototypeToHex,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            uint8_array_prototype,
            c"setFromHex".as_ptr(),
            builtin::Uint8ArrayPrototypeSetFromHex,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- D a t a V i e w
        let data_view_fun = install_function_str(
            (*this).isolate,
            global,
            c"DataView".as_ptr(),
            instance_types::JS_DATA_VIEW_TYPE,
            JSDataViewOrRabGsabDataView::SIZE_WITH_EMBEDDER_FIELDS,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::DataViewConstructor,
            1,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto((*this).isolate, data_view_fun, ContextField::DATA_VIEW_FUN_INDEX as i32);
        // Setup %DataViewPrototype%.
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                data_view_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        install_to_string_tag_str((*this).isolate, prototype, c"DataView".as_ptr());
        // Setup objects needed for the JSRabGsabDataView.
        let rab_gsab_data_view_map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            factory,
            instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE,
            JSDataViewOrRabGsabDataView::SIZE_WITH_EMBEDDER_FIELDS,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_prototype_isolate(
            Self::isolate(this),
            rab_gsab_data_view_map,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(prototype),
            true,
        );
        Map::set_constructor(
            rab_gsab_data_view_map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(data_view_fun.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_js_rab_gsab_data_view_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            rab_gsab_data_view_map.deref(),
        );
        // Install the "buffer", "byteOffset" and "byteLength" getters
        // on the {prototype}.
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::buffer_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::DataViewPrototypeGetBuffer,
            DONT_ADAPT,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::byte_length_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            builtin::DataViewPrototypeGetByteLength,
            DONT_ADAPT,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::byte_offset_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            builtin::DataViewPrototypeGetByteOffset,
            DONT_ADAPT,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getInt8".as_ptr(),
            builtin::DataViewPrototypeGetInt8,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setInt8".as_ptr(),
            builtin::DataViewPrototypeSetInt8,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getUint8".as_ptr(),
            builtin::DataViewPrototypeGetUint8,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setUint8".as_ptr(),
            builtin::DataViewPrototypeSetUint8,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getInt16".as_ptr(),
            builtin::DataViewPrototypeGetInt16,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setInt16".as_ptr(),
            builtin::DataViewPrototypeSetInt16,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getUint16".as_ptr(),
            builtin::DataViewPrototypeGetUint16,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setUint16".as_ptr(),
            builtin::DataViewPrototypeSetUint16,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getInt32".as_ptr(),
            builtin::DataViewPrototypeGetInt32,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setInt32".as_ptr(),
            builtin::DataViewPrototypeSetInt32,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getUint32".as_ptr(),
            builtin::DataViewPrototypeGetUint32,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setUint32".as_ptr(),
            builtin::DataViewPrototypeSetUint32,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getFloat16".as_ptr(),
            builtin::DataViewPrototypeGetFloat16,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setFloat16".as_ptr(),
            builtin::DataViewPrototypeSetFloat16,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getFloat32".as_ptr(),
            builtin::DataViewPrototypeGetFloat32,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setFloat32".as_ptr(),
            builtin::DataViewPrototypeSetFloat32,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getFloat64".as_ptr(),
            builtin::DataViewPrototypeGetFloat64,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setFloat64".as_ptr(),
            builtin::DataViewPrototypeSetFloat64,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getBigInt64".as_ptr(),
            builtin::DataViewPrototypeGetBigInt64,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setBigInt64".as_ptr(),
            builtin::DataViewPrototypeSetBigInt64,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getBigUint64".as_ptr(),
            builtin::DataViewPrototypeGetBigUint64,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"setBigUint64".as_ptr(),
            builtin::DataViewPrototypeSetBigUint64,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- M a p
        let js_map_fun = install_function_str(
            (*this).isolate,
            global,
            c"Map".as_ptr(),
            instance_types::JS_MAP_TYPE,
            size_of::<JSMap>() as i32,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::MapConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto((*this).isolate, js_map_fun, ContextField::JS_MAP_FUN_INDEX as i32);
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(js_map_fun),
            c"groupBy".as_ptr(),
            builtin::MapGroupBy,
            2,
            ADAPT,
            DONT_ENUM,
        );
        // Setup %MapPrototype%.
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                js_map_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        install_to_string_tag(
            (*this).isolate,
            prototype,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::map_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        let map_get = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            prototype,
            c"get".as_ptr(),
            builtin::MapPrototypeGet,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        Context::set_map_get(Self::native_context(this).arrow().arrow().arrow() as *mut Context, map_get.deref());
        let map_set = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            prototype,
            c"set".as_ptr(),
            builtin::MapPrototypeSet,
            2,
            ADAPT,
            DONT_ENUM,
        ));
        // Check that index of "set" function in JSCollection is correct.
        Context::set_map_set(Self::native_context(this).arrow().arrow().arrow() as *mut Context, map_set.deref());
        let map_has = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            prototype,
            c"has".as_ptr(),
            builtin::MapPrototypeHas,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        Context::set_map_has(Self::native_context(this).arrow().arrow().arrow() as *mut Context, map_has.deref());
        let map_delete = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            prototype,
            c"delete".as_ptr(),
            builtin::MapPrototypeDelete,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        Context::set_map_delete(Self::native_context(this).arrow().arrow().arrow() as *mut Context, map_delete.deref());
        simple_install_function(
            (*this).isolate,
            prototype,
            c"clear".as_ptr(),
            builtin::MapPrototypeClear,
            0,
            ADAPT,
            DONT_ENUM,
        );
        let entries = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            prototype,
            c"entries".as_ptr(),
            builtin::MapPrototypeEntries,
            0,
            ADAPT,
            DONT_ENUM,
        ));
        JSObject::add_property(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::iterator_symbol(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_function(entries),
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"forEach".as_ptr(),
            builtin::MapPrototypeForEach,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"keys".as_ptr(),
            builtin::MapPrototypeKeys,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_string(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"size".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            )),
            builtin::MapPrototypeGetSize,
            ADAPT,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"values".as_ptr(),
            builtin::MapPrototypeValues,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getOrInsert".as_ptr(),
            builtin::MapPrototypeGetOrInsert,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getOrInsertComputed".as_ptr(),
            builtin::MapPrototypeGetOrInsertComputed,
            2,
            ADAPT,
            DONT_ENUM,
        );
        Context::set_initial_map_prototype_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject),
        );
        install_species_getter((*this).isolate, js_map_fun);
        Context::set_js_map_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            JSFunction::initial_map(js_map_fun.arrow().arrow().arrow()),
        );
        // -- B i g I n t
        let bigint_fun = install_function_str(
            (*this).isolate,
            global,
            c"BigInt".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            size_of::<JSPrimitiveWrapper>() as i32,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::BigIntConstructor,
            1,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto((*this).isolate, bigint_fun, ContextField::BIGINT_FUNCTION_INDEX as i32);
        // Install the properties of the BigInt constructor.
        // asUintN(bits, bigint)
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(bigint_fun),
            c"asUintN".as_ptr(),
            builtin::BigIntAsUintN,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // asIntN(bits, bigint)
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(bigint_fun),
            c"asIntN".as_ptr(),
            builtin::BigIntAsIntN,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Set up the %BigIntPrototype%.
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                bigint_fun.arrow().arrow().arrow(),
            )),
            (*this).isolate,
        );
        JSFunction::set_prototype(
            (*this).isolate,
            bigint_fun,
            DirectHandle::<Object>::from_direct_handle_js_object(prototype),
        );
        // Install the properties of the BigInt.prototype.
        // "constructor" is created implicitly by install_function() above.
        // toLocaleString([reserved1 [, reserved2]])
        simple_install_function(
            (*this).isolate,
            prototype,
            c"toLocaleString".as_ptr(),
            builtin::BigIntPrototypeToLocaleString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // toString([radix])
        simple_install_function(
            (*this).isolate,
            prototype,
            c"toString".as_ptr(),
            builtin::BigIntPrototypeToString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // valueOf()
        simple_install_function(
            (*this).isolate,
            prototype,
            c"valueOf".as_ptr(),
            builtin::BigIntPrototypeValueOf,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // @@toStringTag
        install_to_string_tag(
            (*this).isolate,
            prototype,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::bigint_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        // -- S e t
        let js_set_fun = install_function_str(
            (*this).isolate,
            global,
            c"Set".as_ptr(),
            instance_types::JS_SET_TYPE,
            size_of::<JSSet>() as i32,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::SetConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto((*this).isolate, js_set_fun, ContextField::JS_SET_FUN_INDEX as i32);
        // Setup %set_prototype%.
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                js_set_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        install_to_string_tag(
            (*this).isolate,
            prototype,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::set_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        let set_has = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            prototype,
            c"has".as_ptr(),
            builtin::SetPrototypeHas,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        Context::set_set_has(Self::native_context(this).arrow().arrow().arrow() as *mut Context, set_has.deref());
        let set_add = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            prototype,
            c"add".as_ptr(),
            builtin::SetPrototypeAdd,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        // Check that index of "add" function in JSCollection is correct.
        Context::set_set_add(Self::native_context(this).arrow().arrow().arrow() as *mut Context, set_add.deref());
        let set_delete = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            prototype,
            c"delete".as_ptr(),
            builtin::SetPrototypeDelete,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        Context::set_set_delete(Self::native_context(this).arrow().arrow().arrow() as *mut Context, set_delete.deref());
        simple_install_function(
            (*this).isolate,
            prototype,
            c"difference".as_ptr(),
            builtin::SetPrototypeDifference,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"clear".as_ptr(),
            builtin::SetPrototypeClear,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"entries".as_ptr(),
            builtin::SetPrototypeEntries,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"forEach".as_ptr(),
            builtin::SetPrototypeForEach,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"intersection".as_ptr(),
            builtin::SetPrototypeIntersection,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"isSubsetOf".as_ptr(),
            builtin::SetPrototypeIsSubsetOf,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"isSupersetOf".as_ptr(),
            builtin::SetPrototypeIsSupersetOf,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"isDisjointFrom".as_ptr(),
            builtin::SetPrototypeIsDisjointFrom,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_getter(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_string(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"size".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            )),
            builtin::SetPrototypeGetSize,
            ADAPT,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"symmetricDifference".as_ptr(),
            builtin::SetPrototypeSymmetricDifference,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"union".as_ptr(),
            builtin::SetPrototypeUnion,
            1,
            ADAPT,
            DONT_ENUM,
        );
        let values = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            prototype,
            c"values".as_ptr(),
            builtin::SetPrototypeValues,
            0,
            ADAPT,
            DONT_ENUM,
        ));
        JSObject::add_property(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::keys_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_function(values),
            DONT_ENUM,
        );
        JSObject::add_property(
            (*this).isolate,
            prototype,
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::iterator_symbol(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_function(values),
            DONT_ENUM,
        );
        Context::set_initial_set_prototype_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject),
        );
        Context::set_initial_set_prototype(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            prototype.deref(),
        );
        install_species_getter((*this).isolate, js_set_fun);
        Context::set_js_set_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            JSFunction::initial_map(js_set_fun.arrow().arrow().arrow()),
        );
        let _cmp = cmp_ne_impl_usize(
            HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject).base.base.ptr(),
            HeapObject::map(Isolate::initial_object_prototype((*this).isolate).arrow().arrow() as *const HeapObject)
                .base
                .base
                .ptr(),
        );
        rt::check!(_cmp, v8_fatal, c"prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()");
        Map::set_instance_type(
            HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject).arrow(),
            instance_types::JS_SET_PROTOTYPE_TYPE,
        );
        // -- J S M o d u l e N a m e s p a c e
        let mut map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            factory,
            instance_types::JS_MODULE_NAMESPACE_TYPE,
            JSModuleNamespace::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            JSModuleNamespace::IN_OBJECT_FIELD_COUNT as i32,
            AllocationType::Map,
        ));
        Map::set_constructor(
            map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(
                Context::object_function(Self::native_context(this).arrow().arrow().arrow() as *const Context)
                    .base
                    .base,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_handle_null(FactoryBase::<Factory>::null_value(Isolate::factory(
                (*this).isolate,
            )
                as *mut FactoryBase<Factory>)),
            true,
        );
        Map::ensure_descriptor_slack((*this).isolate, map, 1);
        Context::set_js_module_namespace_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        // Install @@toStringTag.
        let attribs = DONT_DELETE | DONT_ENUM | READ_ONLY;
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::to_string_tag_symbol(
                factory as *mut FactoryBase<Factory>,
            )),
            Map::get_in_object_property_offset(
                map.arrow().arrow().arrow(),
                JSModuleNamespace::TO_STRING_TAG_INDEX as i32,
            ),
            attribs,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // -- J S D e f e r r e d M o d u l e N a m e s p a c e
        let mut map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            factory,
            instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE,
            JSDeferredModuleNamespace::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            JSModuleNamespace::IN_OBJECT_FIELD_COUNT as i32,
            AllocationType::Map,
        ));
        Map::set_constructor(
            map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(
                Context::object_function(Self::native_context(this).arrow().arrow().arrow() as *const Context)
                    .base
                    .base,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_handle_null(FactoryBase::<Factory>::null_value(Isolate::factory(
                (*this).isolate,
            )
                as *mut FactoryBase<Factory>)),
            true,
        );
        Map::ensure_descriptor_slack(Self::isolate(this), map, 1);
        Context::set_js_deferred_module_namespace_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        // Install @@toStringTag.
        let attribs = DONT_DELETE | DONT_ENUM | READ_ONLY;
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::to_string_tag_symbol(
                factory as *mut FactoryBase<Factory>,
            )),
            Map::get_in_object_property_offset(
                map.arrow().arrow().arrow(),
                JSModuleNamespace::TO_STRING_TAG_INDEX as i32,
            ),
            attribs,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // -- I t e r a t o r and helpers
        let iterator_prototype = DirectHandle::<JSObject>::with_object(
            Context::initial_iterator_prototype(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let iterator_function = install_function_str(
            Self::isolate(this),
            global,
            c"Iterator".as_ptr(),
            instance_types::JS_OBJECT_TYPE,
            JSObject::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_direct_handle_js_object(iterator_prototype),
            builtin::IteratorConstructor,
            0,
            ADAPT,
        );
        simple_install_function(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_function(iterator_function),
            c"from".as_ptr(),
            builtin::IteratorFrom,
            1,
            ADAPT,
            DONT_ENUM,
        );
        install_with_intrinsic_default_proto(
            Self::isolate(this),
            iterator_function,
            ContextField::ITERATOR_FUNCTION_INDEX as i32,
        );
        // --- %WrapForValidIteratorPrototype%
        let wrap_for_valid_iterator_prototype = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(Self::isolate(this))),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::force_set_prototype(
            Self::isolate(this),
            wrap_for_valid_iterator_prototype,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(iterator_prototype),
        );
        JSObject::add_property(
            Self::isolate(this),
            iterator_prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::constructor_string(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_function(iterator_function),
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            wrap_for_valid_iterator_prototype,
            c"next".as_ptr(),
            builtin::WrapForValidIteratorPrototypeNext,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            wrap_for_valid_iterator_prototype,
            c"return".as_ptr(),
            builtin::WrapForValidIteratorPrototypeReturn,
            0,
            ADAPT,
            DONT_ENUM,
        );
        let valid_iterator_wrapper_map =
            DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
                factory,
                instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE,
                size_of::<JSValidIteratorWrapper>() as i32,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                AllocationType::Map,
            ));
        Map::set_prototype_isolate(
            Self::isolate(this),
            valid_iterator_wrapper_map,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(wrap_for_valid_iterator_prototype),
            true,
        );
        Map::set_constructor(
            valid_iterator_wrapper_map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(iterator_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_valid_iterator_wrapper_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            valid_iterator_wrapper_map.deref(),
        );
        // --- %IteratorHelperPrototype%
        let iterator_helper_prototype = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(Self::isolate(this))),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::force_set_prototype(
            Self::isolate(this),
            iterator_helper_prototype,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(iterator_prototype),
        );
        install_to_string_tag_str(Self::isolate(this), iterator_helper_prototype, c"Iterator Helper".as_ptr());
        simple_install_function(
            Self::isolate(this),
            iterator_helper_prototype,
            c"next".as_ptr(),
            builtin::IteratorHelperPrototypeNext,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            iterator_helper_prototype,
            c"return".as_ptr(),
            builtin::IteratorHelperPrototypeReturn,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            iterator_prototype,
            c"reduce".as_ptr(),
            builtin::IteratorPrototypeReduce,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            iterator_prototype,
            c"toArray".as_ptr(),
            builtin::IteratorPrototypeToArray,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            iterator_prototype,
            c"forEach".as_ptr(),
            builtin::IteratorPrototypeForEach,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            iterator_prototype,
            c"some".as_ptr(),
            builtin::IteratorPrototypeSome,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            iterator_prototype,
            c"every".as_ptr(),
            builtin::IteratorPrototypeEvery,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            iterator_prototype,
            c"find".as_ptr(),
            builtin::IteratorPrototypeFind,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_getter_setter(
            Self::isolate(this),
            iterator_prototype,
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::to_string_tag_symbol(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::IteratorPrototypeGetToStringTag,
            builtin::IteratorPrototypeSetToStringTag,
        );
        simple_install_getter_setter(
            Self::isolate(this),
            iterator_prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::constructor_string(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::IteratorPrototypeGetConstructor,
            builtin::IteratorPrototypeSetConstructor,
        );
        let mut map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            factory,
            instance_types::JS_ITERATOR_MAP_HELPER_TYPE,
            size_of::<JSIteratorMapHelper>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(iterator_helper_prototype),
            true,
        );
        Map::set_constructor(
            map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(iterator_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_iterator_map_helper_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        let PairJSObjectDirectHandle { first: base, second: builtin } =
            PairJSObjectDirectHandle::with_u1(iterator_prototype, builtin::IteratorPrototypeMap);
        simple_install_function(Self::isolate(this), base, c"map".as_ptr(), builtin, 1, ADAPT, DONT_ENUM);
        let mut map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            factory,
            instance_types::JS_ITERATOR_FILTER_HELPER_TYPE,
            size_of::<JSIteratorFilterHelper>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(iterator_helper_prototype),
            true,
        );
        Map::set_constructor(
            map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(iterator_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_iterator_filter_helper_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        let PairJSObjectDirectHandle { first: base, second: builtin } =
            PairJSObjectDirectHandle::with_u1(iterator_prototype, builtin::IteratorPrototypeFilter);
        simple_install_function(Self::isolate(this), base, c"filter".as_ptr(), builtin, 1, ADAPT, DONT_ENUM);
        let mut map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            factory,
            instance_types::JS_ITERATOR_TAKE_HELPER_TYPE,
            size_of::<JSIteratorTakeHelper>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(iterator_helper_prototype),
            true,
        );
        Map::set_constructor(
            map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(iterator_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_iterator_take_helper_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        let PairJSObjectDirectHandle { first: base, second: builtin } =
            PairJSObjectDirectHandle::with_u1(iterator_prototype, builtin::IteratorPrototypeTake);
        simple_install_function(Self::isolate(this), base, c"take".as_ptr(), builtin, 1, ADAPT, DONT_ENUM);
        let mut map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            factory,
            instance_types::JS_ITERATOR_DROP_HELPER_TYPE,
            size_of::<JSIteratorDropHelper>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(iterator_helper_prototype),
            true,
        );
        Map::set_constructor(
            map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(iterator_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_iterator_drop_helper_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        let PairJSObjectDirectHandle { first: base, second: builtin } =
            PairJSObjectDirectHandle::with_u1(iterator_prototype, builtin::IteratorPrototypeDrop);
        simple_install_function(Self::isolate(this), base, c"drop".as_ptr(), builtin, 1, ADAPT, DONT_ENUM);
        let mut map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            factory,
            instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE,
            size_of::<JSIteratorFlatMapHelper>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(iterator_helper_prototype),
            true,
        );
        Map::set_constructor(
            map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(iterator_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_iterator_flat_map_helper_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        let PairJSObjectDirectHandle { first: base, second: builtin } =
            PairJSObjectDirectHandle::with_u1(iterator_prototype, builtin::IteratorPrototypeFlatMap);
        simple_install_function(Self::isolate(this), base, c"flatMap".as_ptr(), builtin, 1, ADAPT, DONT_ENUM);
        // TODO(nikolaos, 434977727): Once the --js-iterator-sequencing flag is
        // removed, remove the three lines below.
        Context::set_initial_iterator_helper_prototype(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            iterator_helper_prototype.deref(),
        );
        Context::set_initial_iterator_function(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            iterator_function.deref(),
        );
        // -- I t e r a t o r R e s u l t
        let fields = ArrayName2 {
            __elems: [
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::value_string(
                    factory as *mut FactoryBase<Factory>,
                )),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::done_string::<Isolate>(
                    factory as *mut FactoryBase<Factory>,
                )),
            ],
        };
        let mut map = create_literal_object_map_from_cache::<2, 2>(Self::isolate(this), &raw const fields);
        Context::set_iterator_result_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        // -- W e a k M a p
        let cons = install_function_str(
            (*this).isolate,
            global,
            c"WeakMap".as_ptr(),
            instance_types::JS_WEAK_MAP_TYPE,
            size_of::<JSWeakMap>() as i32,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::WeakMapConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto((*this).isolate, cons, ContextField::JS_WEAK_MAP_FUN_INDEX as i32);
        // Setup %WeakMapPrototype%.
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                cons.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        let weakmap_delete = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            prototype,
            c"delete".as_ptr(),
            builtin::WeakMapPrototypeDelete,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        Context::set_weakmap_delete(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            weakmap_delete.deref(),
        );
        let weakmap_get = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            prototype,
            c"get".as_ptr(),
            builtin::WeakMapPrototypeGet,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        Context::set_weakmap_get(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            weakmap_get.deref(),
        );
        let weakmap_set = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            prototype,
            c"set".as_ptr(),
            builtin::WeakMapPrototypeSet,
            2,
            ADAPT,
            DONT_ENUM,
        ));
        // Check that index of "set" function in JSWeakCollection is correct.
        Context::set_weakmap_set(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            weakmap_set.deref(),
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"has".as_ptr(),
            builtin::WeakMapPrototypeHas,
            1,
            ADAPT,
            DONT_ENUM,
        );
        install_to_string_tag_str((*this).isolate, prototype, c"WeakMap".as_ptr());
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getOrInsert".as_ptr(),
            builtin::WeakMapPrototypeGetOrInsert,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"getOrInsertComputed".as_ptr(),
            builtin::WeakMapPrototypeGetOrInsertComputed,
            2,
            ADAPT,
            DONT_ENUM,
        );
        Context::set_initial_weakmap_prototype_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject),
        );
        // -- W e a k S e t
        let cons = install_function_str(
            (*this).isolate,
            global,
            c"WeakSet".as_ptr(),
            instance_types::JS_WEAK_SET_TYPE,
            size_of::<JSWeakSet>() as i32,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::WeakSetConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto((*this).isolate, cons, ContextField::JS_WEAK_SET_FUN_INDEX as i32);
        // Setup %WeakSetPrototype%.
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                cons.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"delete".as_ptr(),
            builtin::WeakSetPrototypeDelete,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"has".as_ptr(),
            builtin::WeakSetPrototypeHas,
            1,
            ADAPT,
            DONT_ENUM,
        );
        let weakset_add = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            prototype,
            c"add".as_ptr(),
            builtin::WeakSetPrototypeAdd,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        // Check that index of "add" function in JSWeakCollection is correct.
        Context::set_weakset_add(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            weakset_add.deref(),
        );
        install_to_string_tag(
            (*this).isolate,
            prototype,
            DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"WeakSet".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            )),
        );
        Context::set_initial_weakset_prototype_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject),
        );
        // -- P r o x y
        Self::create_js_proxy_maps(this);
        // Proxy function map has prototype slot for storing initial map but does
        // not have a prototype property.
        let proxy_function_map = Factory::create_function_map(
            factory,
            FunctionMode::FUNCTION_WITHOUT_PROTOTYPE,
            MaybeDirectHandle::<JSFunction>::from_direct_handle(empty_function),
        );
        Map::set_constructor(
            proxy_function_map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(
                Context::function_function(Self::native_context(this).arrow().arrow().arrow() as *const Context)
                    .base
                    .base,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_is_constructor(proxy_function_map.arrow().arrow().arrow(), true);
        let name =
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::proxy_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            ));
        let proxy_function = create_function_for_builtin(
            Self::isolate(this),
            name,
            proxy_function_map,
            builtin::ProxyConstructor,
            2,
            ADAPT,
        );
        Map::set_constructor(
            Isolate::proxy_map((*this).isolate).arrow().arrow(),
            TaggedObject::from_tagged_impl(proxy_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_proxy_function(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            proxy_function.deref(),
        );
        JSObject::add_property(
            (*this).isolate,
            global,
            DirectHandle::<Name>::from_direct_handle(name),
            DirectHandle::<Object>::from_direct_handle_js_function(proxy_function),
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(proxy_function),
            c"revocable".as_ptr(),
            builtin::ProxyRevocable,
            2,
            ADAPT,
            DONT_ENUM,
        );
        // -- R e f l e c t
        let reflect_string = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Reflect".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ));
        let reflect = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function((*this).isolate)),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::add_property(
            (*this).isolate,
            global,
            DirectHandle::<Name>::from_direct_handle(reflect_string),
            DirectHandle::<Object>::from_direct_handle_js_object(reflect),
            DONT_ENUM,
        );
        install_to_string_tag((*this).isolate, reflect, reflect_string);
        simple_install_function(
            (*this).isolate,
            reflect,
            c"defineProperty".as_ptr(),
            builtin::ReflectDefineProperty,
            3,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            reflect,
            c"deleteProperty".as_ptr(),
            builtin::ReflectDeleteProperty,
            2,
            ADAPT,
            DONT_ENUM,
        );
        let apply = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            reflect,
            c"apply".as_ptr(),
            builtin::ReflectApply,
            3,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        Context::set_reflect_apply(Self::native_context(this).arrow().arrow().arrow() as *mut Context, apply.deref());
        let construct = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            (*this).isolate,
            reflect,
            c"construct".as_ptr(),
            builtin::ReflectConstruct,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        Context::set_reflect_construct(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            construct.deref(),
        );
        simple_install_function(
            (*this).isolate,
            reflect,
            c"get".as_ptr(),
            builtin::ReflectGet,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            reflect,
            c"getOwnPropertyDescriptor".as_ptr(),
            builtin::ReflectGetOwnPropertyDescriptor,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            reflect,
            c"getPrototypeOf".as_ptr(),
            builtin::ReflectGetPrototypeOf,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function((*this).isolate, reflect, c"has".as_ptr(), builtin::ReflectHas, 2, ADAPT, DONT_ENUM);
        simple_install_function(
            (*this).isolate,
            reflect,
            c"isExtensible".as_ptr(),
            builtin::ReflectIsExtensible,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            reflect,
            c"ownKeys".as_ptr(),
            builtin::ReflectOwnKeys,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            reflect,
            c"preventExtensions".as_ptr(),
            builtin::ReflectPreventExtensions,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            reflect,
            c"set".as_ptr(),
            builtin::ReflectSet,
            3,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            reflect,
            c"setPrototypeOf".as_ptr(),
            builtin::ReflectSetPrototypeOf,
            2,
            ADAPT,
            DONT_ENUM,
        );
        // --- B o u n d F u n c t i o n
        let mut map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            factory,
            instance_types::JS_BOUND_FUNCTION_TYPE,
            JSBoundFunction::HEADER_SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_constructor(
            map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(
                Context::object_function(Self::native_context(this).arrow().arrow().arrow() as *const Context)
                    .base
                    .base,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_is_callable(map.arrow().arrow().arrow(), true);
        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_direct_handle_js_function(empty_function),
            true,
        );
        let roc_attribs = DONT_ENUM | READ_ONLY;
        Map::ensure_descriptor_slack((*this).isolate, map, 2);
        // length
        const { assert!(JSFunctionOrBoundFunctionOrWrappedFunction::LENGTH_DESCRIPTOR_INDEX == 0) };
        let mut d = Descriptor::accessor_constant(
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_handle_accessor_info(Factory::bound_function_length_accessor(factory)),
            roc_attribs,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // name
        const { assert!(JSFunctionOrBoundFunctionOrWrappedFunction::NAME_DESCRIPTOR_INDEX == 1) };
        let mut d = Descriptor::accessor_constant(
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::name_string(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_handle_accessor_info(Factory::bound_function_name_accessor(factory)),
            roc_attribs,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        Context::set_bound_function_without_constructor_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        map = DirectHandle::<Map>::from_handle(Map::copy(
            (*this).isolate,
            map,
            c"IsConstructor".as_ptr(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        Map::set_is_constructor(map.arrow().arrow().arrow(), true);
        Context::set_bound_function_with_constructor_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        // -- F i n a l i z a t i o n R e g i s t r y
        let finalization_registry_fun = install_function(
            (*this).isolate,
            global,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::finalization_registry_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            instance_types::JS_FINALIZATION_REGISTRY_TYPE,
            JSFinalizationRegistry::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::FinalizationRegistryConstructor,
            1,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            (*this).isolate,
            finalization_registry_fun,
            ContextField::JS_FINALIZATION_REGISTRY_FUNCTION_INDEX as i32,
        );
        let finalization_registry_prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                finalization_registry_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        install_to_string_tag(
            (*this).isolate,
            finalization_registry_prototype,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::finalization_registry_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
        );
        simple_install_function(
            (*this).isolate,
            finalization_registry_prototype,
            c"register".as_ptr(),
            builtin::FinalizationRegistryRegister,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            finalization_registry_prototype,
            c"unregister".as_ptr(),
            builtin::FinalizationRegistryUnregister,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- W e a k R e f
        let weak_ref_fun = install_function_str(
            (*this).isolate,
            global,
            c"WeakRef".as_ptr(),
            instance_types::JS_WEAK_REF_TYPE,
            size_of::<JSWeakRef>() as i32,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::WeakRefConstructor,
            1,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            (*this).isolate,
            weak_ref_fun,
            ContextField::JS_WEAK_REF_FUNCTION_INDEX as i32,
        );
        let weak_ref_prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                weak_ref_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        install_to_string_tag(
            (*this).isolate,
            weak_ref_prototype,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::weak_ref_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
        );
        simple_install_function(
            (*this).isolate,
            weak_ref_prototype,
            c"deref".as_ptr(),
            builtin::WeakRefDeref,
            0,
            ADAPT,
            DONT_ENUM,
        );
        // --- sloppy arguments map
        let arguments_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::arguments_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        );
        let function = create_function_for_builtin_with_prototype(
            Self::isolate(this),
            arguments_string,
            builtin::Illegal,
            DirectHandle::<UnionNullJSReceiver>::from_handle_js_object(Isolate::initial_object_prototype(
                Self::isolate(this),
            )),
            instance_types::JS_ARGUMENTS_OBJECT_TYPE,
            JSSloppyArgumentsObject::SIZE,
            2,
            MutableMode::MUTABLE,
            0,
            DONT_ADAPT,
        );
        let mut map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(function.arrow().arrow().arrow()),
            Self::isolate(this),
        );
        // Create the descriptor array for the arguments object.
        Map::ensure_descriptor_slack((*this).isolate, map, 2);
        // length
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                factory as *mut FactoryBase<Factory>,
            )),
            JSSloppyArgumentsObject::LENGTH_OFFSET,
            DONT_ENUM,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // callee
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::callee_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            JSSloppyArgumentsObject::CALLEE_OFFSET,
            DONT_ENUM,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // @@iterator method is added later.

        Context::set_sloppy_arguments_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        // --- fast and slow aliased arguments map
        let mut map = DirectHandle::<Map>::from_handle(Isolate::sloppy_arguments_map((*this).isolate));
        map = DirectHandle::<Map>::from_handle(Map::copy(
            (*this).isolate,
            map,
            c"FastAliasedArguments".as_ptr(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        Map::set_elements_kind(map.arrow().arrow().arrow(), ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS);
        Context::set_fast_aliased_arguments_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        map = DirectHandle::<Map>::from_handle(Map::copy(
            (*this).isolate,
            map,
            c"SlowAliasedArguments".as_ptr(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        Map::set_elements_kind(map.arrow().arrow().arrow(), ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS);
        Context::set_slow_aliased_arguments_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        // --- strict mode arguments map
        let attributes = DONT_ENUM | DONT_DELETE | READ_ONLY;
        // Create the ThrowTypeError function.
        let callee = DirectHandle::<AccessorPair>::from_handle(FactoryBase::<Factory>::new_accessor_pair(
            factory as *mut FactoryBase<Factory>,
        ));
        let poison = Self::get_throw_type_error_intrinsic(this);
        // Install the ThrowTypeError function.
        AccessorPair::set_getter(
            callee.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(poison.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        AccessorPair::set_setter(
            callee.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(poison.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Create the map. Allocate one in-object field for length.
        let mut map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            factory,
            instance_types::JS_ARGUMENTS_OBJECT_TYPE,
            JSStrictArgumentsObject::SIZE,
            ElementsKind::PACKED_ELEMENTS,
            1,
            AllocationType::Map,
        ));
        // Create the descriptor array for the arguments object.
        Map::ensure_descriptor_slack((*this).isolate, map, 2);
        // length
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                factory as *mut FactoryBase<Factory>,
            )),
            JSStrictArgumentsObject::LENGTH_OFFSET,
            DONT_ENUM,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // callee
        let mut d = Descriptor::accessor_constant(
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::callee_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_accessor_pair(callee),
            attributes,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // @@iterator method is added later.

        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_handle_js_object(Isolate::initial_object_prototype((*this).isolate)),
            true,
        );
        // Copy constructor from the sloppy arguments boilerplate.
        Map::set_constructor(
            map.arrow().arrow().arrow(),
            Map::get_constructor(
                Context::sloppy_arguments_map(Self::native_context(this).arrow().arrow().arrow() as *const Context)
                    .arrow(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_strict_arguments_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        // --- context extension
        // Create a function for the context extension objects.
        let context_extension_fun = create_function(
            (*this).isolate,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                factory as *mut FactoryBase<Factory>,
            )),
            instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE,
            JSObject::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::Illegal,
            0,
            DONT_ADAPT,
        );
        Context::set_context_extension_function(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            context_extension_fun.deref(),
        );
        // Set up the call-as-function delegate.
        let delegate = DirectHandle::<JSFunction>::from_handle(simple_create_function(
            (*this).isolate,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::HandleApiCallAsFunctionDelegate,
            0,
            DONT_ADAPT,
        ));
        Context::set_call_as_function_delegate(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            delegate.deref(),
        );
        // Set up the call-as-constructor delegate.
        let delegate = DirectHandle::<JSFunction>::from_handle(simple_create_function(
            (*this).isolate,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::HandleApiCallAsConstructorDelegate,
            0,
            DONT_ADAPT,
        ));
        Context::set_call_as_constructor_delegate(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            delegate.deref(),
        );
        // -- D i s p o s a b l e S t a c k
        let js_disposable_stack_map =
            DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
                factory,
                instance_types::JS_DISPOSABLE_STACK_BASE_TYPE,
                size_of::<JSDisposableStackBase>() as i32,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                AllocationType::Map,
            ));
        Map::set_constructor(
            js_disposable_stack_map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(
                Context::object_function(Self::native_context(this).arrow().arrow().arrow() as *const Context)
                    .base
                    .base,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_js_disposable_stack_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            js_disposable_stack_map.deref(),
        );
        if (*V8_FLAGS.p()).log.to_bool() {
            V8FileLogger::map_details(Isolate::v8_file_logger(Self::isolate(this)), js_disposable_stack_map.deref());
        }
        // SyncDisposableStack
        let disposable_stack_function = install_function_str(
            Self::isolate(this),
            global,
            c"DisposableStack".as_ptr(),
            instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE,
            size_of::<JSSyncDisposableStack>() as i32,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::DisposableStackConstructor,
            0,
            DONT_ADAPT,
        );
        let sync_disposable_stack_prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                disposable_stack_function.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        install_with_intrinsic_default_proto(
            Self::isolate(this),
            disposable_stack_function,
            ContextField::JS_DISPOSABLE_STACK_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            Self::isolate(this),
            sync_disposable_stack_prototype,
            c"use".as_ptr(),
            builtin::DisposableStackPrototypeUse,
            1,
            ADAPT,
            DONT_ENUM,
        );
        let dispose = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            Self::isolate(this),
            sync_disposable_stack_prototype,
            c"dispose".as_ptr(),
            builtin::DisposableStackPrototypeDispose,
            0,
            ADAPT,
            DONT_ENUM,
        ));
        JSObject::add_property(
            Self::isolate(this),
            sync_disposable_stack_prototype,
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::dispose_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_function(dispose),
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            sync_disposable_stack_prototype,
            c"adopt".as_ptr(),
            builtin::DisposableStackPrototypeAdopt,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            sync_disposable_stack_prototype,
            c"defer".as_ptr(),
            builtin::DisposableStackPrototypeDefer,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            sync_disposable_stack_prototype,
            c"move".as_ptr(),
            builtin::DisposableStackPrototypeMove,
            0,
            ADAPT,
            DONT_ENUM,
        );
        install_to_string_tag_str(Self::isolate(this), sync_disposable_stack_prototype, c"DisposableStack".as_ptr());
        simple_install_getter(
            Self::isolate(this),
            sync_disposable_stack_prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::disposed_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::DisposableStackPrototypeGetDisposed,
            ADAPT,
        );
        // AsyncDisposableStack
        let async_disposable_stack_function = install_function_str(
            Self::isolate(this),
            global,
            c"AsyncDisposableStack".as_ptr(),
            instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE,
            size_of::<JSAsyncDisposableStack>() as i32,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::AsyncDisposableStackConstructor,
            0,
            DONT_ADAPT,
        );
        let async_disposable_stack_prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                async_disposable_stack_function.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        install_with_intrinsic_default_proto(
            Self::isolate(this),
            async_disposable_stack_function,
            ContextField::JS_ASYNC_DISPOSABLE_STACK_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            Self::isolate(this),
            async_disposable_stack_prototype,
            c"use".as_ptr(),
            builtin::AsyncDisposableStackPrototypeUse,
            1,
            ADAPT,
            DONT_ENUM,
        );
        let dispose_async = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            Self::isolate(this),
            async_disposable_stack_prototype,
            c"disposeAsync".as_ptr(),
            builtin::AsyncDisposableStackPrototypeDisposeAsync,
            0,
            ADAPT,
            DONT_ENUM,
        ));
        JSObject::add_property(
            Self::isolate(this),
            async_disposable_stack_prototype,
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::async_dispose_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_function(dispose_async),
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            async_disposable_stack_prototype,
            c"adopt".as_ptr(),
            builtin::AsyncDisposableStackPrototypeAdopt,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            async_disposable_stack_prototype,
            c"defer".as_ptr(),
            builtin::AsyncDisposableStackPrototypeDefer,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            async_disposable_stack_prototype,
            c"move".as_ptr(),
            builtin::AsyncDisposableStackPrototypeMove,
            0,
            ADAPT,
            DONT_ENUM,
        );
        install_to_string_tag_str(
            Self::isolate(this),
            async_disposable_stack_prototype,
            c"AsyncDisposableStack".as_ptr(),
        );
        simple_install_getter(
            Self::isolate(this),
            async_disposable_stack_prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::disposed_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::AsyncDisposableStackPrototypeGetDisposed,
            ADAPT,
        );
        // Add symbols to iterator prototypes
        let iterator_prototype = DirectHandle::<JSObject>::with_object(
            Context::initial_iterator_prototype(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        install_function_at_symbol(
            Self::isolate(this),
            iterator_prototype,
            DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::dispose_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.dispose]".as_ptr(),
            builtin::IteratorPrototypeDispose,
            0,
            ADAPT,
            DONT_ENUM,
        );
        let async_iterator_prototype = DirectHandle::<JSObject>::with_object(
            Context::initial_async_iterator_prototype(
                Self::native_context(this).arrow().arrow().arrow() as *const Context
            ),
            Self::isolate(this),
        );
        install_function_at_symbol(
            Self::isolate(this),
            async_iterator_prototype,
            DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::async_dispose_symbol::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.asyncDispose]".as_ptr(),
            builtin::AsyncIteratorPrototypeAsyncDispose,
            0,
            ADAPT,
            DONT_ENUM,
        );
    }

    pub unsafe fn install_typed_array(
        this: *mut Self,
        name: *const i8,
        elements_kind: ElementsKind,
        constructor_type: InstanceType,
        rab_gsab_initial_map_index: i32,
    ) -> DirectHandle<JSFunction> {
        let global = DirectHandle::<JSObject>::with_object(
            <Tagged<JSObject>>::from_tagged::<JSGlobalObject>(NativeContext::global_object(
                Self::native_context(this).arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        let typed_array_prototype =
            DirectHandle::<JSObject>::from_handle(Isolate::typed_array_prototype(Self::isolate(this)));
        let typed_array_function =
            DirectHandle::<JSFunction>::from_handle(Isolate::typed_array_function(Self::isolate(this)));
        let result = install_function_str(
            Self::isolate(this),
            global,
            name,
            instance_types::JS_TYPED_ARRAY_TYPE,
            JSTypedArray::SIZE_WITH_EMBEDDER_FIELDS,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            builtin::TypedArrayConstructor,
            3,
            DONT_ADAPT,
        );
        Map::set_elements_kind(JSFunction::initial_map(result.arrow().arrow().arrow()).arrow(), elements_kind);
        check!(
            Maybe::<bool>::from_just_mut(&mut JSObject::set_prototype(
                Self::isolate(this),
                DirectHandle::<JSObject>::from_direct_handle_js_function(result),
                DirectHandle::<Object>::from_direct_handle_js_function(typed_array_function),
                false,
                ShouldThrow::DontThrow
            )),
            c"JSObject::SetPrototype(isolate(), result, typed_array_function, false, kDontThrow) .FromJust()"
        );
        let bytes_per_element = DirectHandle::<Smi>::with_object_smi(
            Smi::from_int(1i32.wrapping_shl(elements_kind_to_shift_size(elements_kind) as u32)),
            Self::isolate(this),
        );
        install_constant(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_function(result),
            c"BYTES_PER_ELEMENT".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_smi(bytes_per_element),
        );
        // TODO(v8:11256, ishell): given the granularity of typed array constructor
        // protectors, consider creating only one constructor instance type for all
        // typed array constructors.
        set_constructor_instance_type((*this).isolate, result, constructor_type);
        // Setup prototype object.
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, Tagged<JSObject>, JSObject, UnionHeapNumberBigInt>(
                JSFunction::prototype(result.arrow().arrow().arrow()),
            ),
            Self::isolate(this),
        );
        check!(
            Maybe::<bool>::from_just_mut(&mut JSObject::set_prototype(
                Self::isolate(this),
                prototype,
                DirectHandle::<Object>::from_direct_handle_js_object(typed_array_prototype),
                false,
                ShouldThrow::DontThrow
            )),
            c"JSObject::SetPrototype(isolate(), prototype, typed_array_prototype, false, kDontThrow) .FromJust()"
        );
        let _cmp = cmp_ne_impl_usize(
            HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject).base.base.ptr(),
            HeapObject::map(Isolate::initial_object_prototype((*this).isolate).arrow().arrow() as *const HeapObject)
                .base
                .base
                .ptr(),
        );
        rt::check!(_cmp, v8_fatal, c"prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()");
        Map::set_instance_type(
            HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject).arrow(),
            instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE,
        );
        install_constant(
            Self::isolate(this),
            prototype,
            c"BYTES_PER_ELEMENT".as_ptr(),
            DirectHandle::<Object>::from_direct_handle_smi(bytes_per_element),
        );
        // RAB / GSAB backed TypedArrays don't have separate constructors, but they
        // have their own maps. Create the corresponding map here.
        let rab_gsab_initial_map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            Self::factory(this),
            instance_types::JS_TYPED_ARRAY_TYPE,
            JSTypedArray::SIZE_WITH_EMBEDDER_FIELDS,
            get_corresponding_rab_gsab_elements_kind(elements_kind),
            0,
            AllocationType::Map,
        ));
        Map::set_constructor(
            rab_gsab_initial_map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(result.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        NativeContext::set(
            Self::native_context(this).arrow().arrow().arrow(),
            rab_gsab_initial_map_index,
            TaggedObject::from_tagged_impl(rab_gsab_initial_map.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
        Map::set_prototype_isolate(
            Self::isolate(this),
            rab_gsab_initial_map,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(prototype),
            true,
        );
        result
    }

    pub unsafe fn initialize_experimental_global(this: *mut Self) {
        Self::initialize_global_harmony_import_attributes(this);
        Self::initialize_global_harmony_temporal(this);
        Self::initialize_global_js_esm_ns_reexport(this);
        Self::initialize_global_js_iterator_join(this);
        Self::initialize_global_js_iterator_sequencing(this);
        Self::initialize_global_js_joint_iteration(this);
        Self::initialize_global_js_pr_3883(this);
        Self::initialize_global_js_iterator_includes(this);
        Self::initialize_global_js_import_text(this);
        Self::initialize_global_js_immutable_arraybuffer(this);
        Self::initialize_global_js_import_bytes(this);
        Self::initialize_global_js_defer_import_eval(this);
        Self::initialize_global_js_regexp_buffer_boundaries(this);
        Self::initialize_global_harmony_shadow_realm(this);
        Self::initialize_global_harmony_intl_best_fit_matcher(this);
        Self::initialize_global_js_decorators(this);
        Self::initialize_global_js_source_phase_imports(this);
        Self::initialize_global_regexp_linear_flag(this);
        Self::initialize_global_sharedarraybuffer(this);
        Self::initialize_global_queue_microtask(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCallScope {
    pub top: *mut ThreadLocalTop,
    pub previous_stack_height: usize,
}

impl TryCallScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).top = Isolate::thread_local_top(isolate);
        ThreadLocalTop::increment_call_depth_try_call_scope((*this).top, this);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadLocalTop::decrement_call_depth_try_call_scope((*this).top, this); }
}

impl rt::Destroy for TryCallScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TryCallScope) { TryCallScope::destroy(this) }
}

impl Genesis {
    pub unsafe fn compile_extension(isolate: *mut Isolate, extension: *mut Extension) -> bool {
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut function_info = DirectHandle::<SharedFunctionInfo>::new();
        // TODO(crbug.com/562847435): Make v8::Extension::source() non-const to avoid
        // the const_cast.
        let source = Factory::new_external_string_from_one_byte(
            Isolate::factory(isolate),
            Extension::source(extension) as *mut ExternalOneByteStringResource,
        )
        .to_handle_checked();
        // If we can't find the function in the cache, we compile a new
        // function and insert it into the cache.
        let name = basic_string_view::<i8, CharTraitsI8>::from_s(Extension::name(extension));
        let cache = Bootstrapper::extensions_cache(Isolate::bootstrapper(isolate));
        let context = DirectHandle::<Context>::with_object(Isolate::context(isolate), isolate);
        if !SourceCodeCache::lookup(cache, isolate, name, &raw mut function_info) {
            let script_name = Factory::new_string_from_utf8(factory, name, AllocationType::Young).to_handle_checked();
            let mut compilation_details = CompilationDetails::new();
            let maybe_function_info = Compiler::get_shared_function_info_for_script_with_extension(
                isolate,
                source,
                &ScriptDetails::with_script_name(
                    Handle::<Object>::from_handle::<String>(script_name),
                    ScriptOriginOptions::with_is_shared_cross_origin(false, false, false, false),
                ),
                extension,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NativesFlag::EXTENSION_CODE,
                &raw mut compilation_details,
            );
            if !maybe_function_info.to_handle(&raw mut function_info) {
                return false;
            }
            SourceCodeCache::add(cache, isolate, name, function_info);
        }
        // Set up the function context. Conceptually, we should clone the
        // function before overwriting the context but since we're in a
        // single-threaded environment it is not strictly necessary.
        let fun: DirectHandle<JSFunction> = {
            rt::local!(t = JSFunctionBuilder::construct(isolate, function_info, context));
            DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(t))
        };
        // Call function using either the runtime object or the global
        // object as the receiver. Provide no parameters.
        let receiver = DirectHandle::<Object>::from_handle_js_global_object(Isolate::global_object(isolate));
        let host_defined_options = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::empty_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        rt::object!(try_call_scope = TryCallScope::construct(isolate));
        // Blink generally assumes that context creation (where extension compilation
        // is part) cannot be interrupted.
        rt::object!(postpone = PostponeInterruptsScope::construct(isolate, StackGuard::ALL_INTERRUPTS));
        !Execution::try_call_script(isolate, fun, receiver, host_defined_options).is_null()
    }

    pub unsafe fn initialize_iterator_functions(this: *mut Self) {
        let isolate = (*this).isolate;
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let native_context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
        let iterator_prototype = DirectHandle::<JSObject>::with_object(
            Context::initial_iterator_prototype(native_context.arrow().arrow().arrow() as *const Context),
            isolate,
        );
        // -- G e n e r a t o r
        let iter = PrototypeIterator::new(
            isolate,
            Context::generator_function_map(native_context.arrow().arrow().arrow() as *const Context),
            WhereToEnd::END_AT_NULL,
        );
        let generator_function_prototype = DirectHandle::<JSObject>::with_object(
            PrototypeIterator::get_current::<Tagged<JSObject>, JSObject>(&raw const iter),
            isolate,
        );
        let generator_function_function = create_function_str(
            isolate,
            c"GeneratorFunction".as_ptr(),
            instance_types::JS_FUNCTION_TYPE,
            JSFunctionWithPrototype::MIN_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_direct_handle_js_object(generator_function_prototype),
            builtin::GeneratorFunctionConstructor,
            1,
            DONT_ADAPT,
        );
        JSFunction::set_prototype_or_initial_map(
            generator_function_function.arrow().arrow().arrow(),
            <TaggedUnion<UnionMapTheHole>>::from_tagged::<Map>(Context::generator_function_map(
                native_context.arrow().arrow().arrow() as *const Context,
            )),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        install_with_intrinsic_default_proto(
            isolate,
            generator_function_function,
            ContextField::GENERATOR_FUNCTION_FUNCTION_INDEX as i32,
        );
        JSObject::force_set_prototype(
            isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(generator_function_function),
            DirectHandleNullJSPrototype::from_handle_js_function(Isolate::function_function(isolate)),
        );
        JSObject::add_property(
            isolate,
            generator_function_prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::constructor_string(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_function(generator_function_function),
            DONT_ENUM | READ_ONLY,
        );
        Map::set_constructor(
            Context::generator_function_map(native_context.arrow().arrow().arrow() as *const Context).arrow(),
            TaggedObject::from_tagged_impl(generator_function_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_constructor(
            Context::generator_function_with_name_map(native_context.arrow().arrow().arrow() as *const Context).arrow(),
            TaggedObject::from_tagged_impl(generator_function_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // -- A s y n c G e n e r a t o r
        let iter = PrototypeIterator::new(
            isolate,
            Context::async_generator_function_map(native_context.arrow().arrow().arrow() as *const Context),
            WhereToEnd::END_AT_NULL,
        );
        let async_generator_function_prototype = DirectHandle::<JSObject>::with_object(
            PrototypeIterator::get_current::<Tagged<JSObject>, JSObject>(&raw const iter),
            isolate,
        );
        let async_generator_function_function = create_function_str(
            isolate,
            c"AsyncGeneratorFunction".as_ptr(),
            instance_types::JS_FUNCTION_TYPE,
            JSFunctionWithPrototype::MIN_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_direct_handle_js_object(async_generator_function_prototype),
            builtin::AsyncGeneratorFunctionConstructor,
            1,
            DONT_ADAPT,
        );
        JSFunction::set_prototype_or_initial_map(
            async_generator_function_function.arrow().arrow().arrow(),
            <TaggedUnion<UnionMapTheHole>>::from_tagged::<Map>(Context::async_generator_function_map(
                native_context.arrow().arrow().arrow() as *const Context,
            )),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        install_with_intrinsic_default_proto(
            isolate,
            async_generator_function_function,
            ContextField::ASYNC_GENERATOR_FUNCTION_FUNCTION_INDEX as i32,
        );
        JSObject::force_set_prototype(
            isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(async_generator_function_function),
            DirectHandleNullJSPrototype::from_handle_js_function(Isolate::function_function(isolate)),
        );
        JSObject::add_property(
            isolate,
            async_generator_function_prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::constructor_string(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_function(async_generator_function_function),
            DONT_ENUM | READ_ONLY,
        );
        Map::set_constructor(
            Context::async_generator_function_map(native_context.arrow().arrow().arrow() as *const Context).arrow(),
            TaggedObject::from_tagged_impl(async_generator_function_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_constructor(
            Context::async_generator_function_with_name_map(native_context.arrow().arrow().arrow() as *const Context)
                .arrow(),
            TaggedObject::from_tagged_impl(async_generator_function_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // -- S e t I t e r a t o r
        // Setup %SetIteratorPrototype%.
        let prototype = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::force_set_prototype(
            isolate,
            prototype,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(iterator_prototype),
        );
        install_to_string_tag(
            isolate,
            prototype,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::set_iterator_string::<
                Isolate,
            >(factory as *mut FactoryBase<Factory>)),
        );
        // Install the next function on the {prototype}.
        install_function_with_builtin_id(
            isolate,
            prototype,
            c"next".as_ptr(),
            builtin::SetIteratorPrototypeNext,
            0,
            ADAPT,
        );
        Context::set_initial_set_iterator_prototype(
            native_context.arrow().arrow().arrow() as *mut Context,
            prototype.deref(),
        );
        let _cmp = cmp_ne_impl_usize(
            HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject).base.base.ptr(),
            HeapObject::map(Isolate::initial_object_prototype((*this).isolate).arrow().arrow() as *const HeapObject)
                .base
                .base
                .ptr(),
        );
        rt::check!(_cmp, v8_fatal, c"prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()");
        Map::set_instance_type(
            HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject).arrow(),
            instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE,
        );
        // Setup SetIterator constructor.
        let set_iterator_function = create_function_str(
            isolate,
            c"SetIterator".as_ptr(),
            instance_types::JS_SET_VALUE_ITERATOR_TYPE,
            JSCollectionIterator::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_direct_handle_js_object(prototype),
            builtin::Illegal,
            0,
            DONT_ADAPT,
        );
        SharedFunctionInfo::set_native(
            JSFunction::shared(set_iterator_function.arrow().arrow().arrow()).arrow(),
            false,
        );
        let set_value_iterator_map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(set_iterator_function.arrow().arrow().arrow()),
            isolate,
        );
        Context::set_set_value_iterator_map(
            native_context.arrow().arrow().arrow() as *mut Context,
            set_value_iterator_map.deref(),
        );
        let set_key_value_iterator_map = DirectHandle::<Map>::from_handle(Map::copy(
            isolate,
            set_value_iterator_map,
            c"JS_SET_KEY_VALUE_ITERATOR_TYPE".as_ptr(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        Map::set_instance_type(
            set_key_value_iterator_map.arrow().arrow().arrow(),
            instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE,
        );
        Context::set_set_key_value_iterator_map(
            native_context.arrow().arrow().arrow() as *mut Context,
            set_key_value_iterator_map.deref(),
        );
        // -- M a p I t e r a t o r
        // Setup %MapIteratorPrototype%.
        let prototype = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::force_set_prototype(
            isolate,
            prototype,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(iterator_prototype),
        );
        install_to_string_tag(
            isolate,
            prototype,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::map_iterator_string::<
                Isolate,
            >(factory as *mut FactoryBase<Factory>)),
        );
        // Install the next function on the {prototype}.
        install_function_with_builtin_id(
            isolate,
            prototype,
            c"next".as_ptr(),
            builtin::MapIteratorPrototypeNext,
            0,
            ADAPT,
        );
        Context::set_initial_map_iterator_prototype(
            native_context.arrow().arrow().arrow() as *mut Context,
            prototype.deref(),
        );
        let _cmp = cmp_ne_impl_usize(
            HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject).base.base.ptr(),
            HeapObject::map(Isolate::initial_object_prototype((*this).isolate).arrow().arrow() as *const HeapObject)
                .base
                .base
                .ptr(),
        );
        rt::check!(_cmp, v8_fatal, c"prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()");
        Map::set_instance_type(
            HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject).arrow(),
            instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE,
        );
        // Setup MapIterator constructor.
        let map_iterator_function = create_function_str(
            isolate,
            c"MapIterator".as_ptr(),
            instance_types::JS_MAP_KEY_ITERATOR_TYPE,
            JSCollectionIterator::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_direct_handle_js_object(prototype),
            builtin::Illegal,
            0,
            DONT_ADAPT,
        );
        SharedFunctionInfo::set_native(
            JSFunction::shared(map_iterator_function.arrow().arrow().arrow()).arrow(),
            false,
        );
        let map_key_iterator_map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(map_iterator_function.arrow().arrow().arrow()),
            isolate,
        );
        Context::set_map_key_iterator_map(
            native_context.arrow().arrow().arrow() as *mut Context,
            map_key_iterator_map.deref(),
        );
        let map_key_value_iterator_map = DirectHandle::<Map>::from_handle(Map::copy(
            isolate,
            map_key_iterator_map,
            c"JS_MAP_KEY_VALUE_ITERATOR_TYPE".as_ptr(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        Map::set_instance_type(
            map_key_value_iterator_map.arrow().arrow().arrow(),
            instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE,
        );
        Context::set_map_key_value_iterator_map(
            native_context.arrow().arrow().arrow() as *mut Context,
            map_key_value_iterator_map.deref(),
        );
        let map_value_iterator_map = DirectHandle::<Map>::from_handle(Map::copy(
            isolate,
            map_key_iterator_map,
            c"JS_MAP_VALUE_ITERATOR_TYPE".as_ptr(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        Map::set_instance_type(
            map_value_iterator_map.arrow().arrow().arrow(),
            instance_types::JS_MAP_VALUE_ITERATOR_TYPE,
        );
        Context::set_map_value_iterator_map(
            native_context.arrow().arrow().arrow() as *mut Context,
            map_value_iterator_map.deref(),
        );
        // -- A s y n c F u n c t i o n
        // Builtin functions for AsyncFunction.
        let iter = PrototypeIterator::new(
            isolate,
            Context::async_function_map(native_context.arrow().arrow().arrow() as *const Context),
            WhereToEnd::END_AT_NULL,
        );
        let async_function_prototype = DirectHandle::<JSObject>::with_object(
            PrototypeIterator::get_current::<Tagged<JSObject>, JSObject>(&raw const iter),
            isolate,
        );
        let async_function_constructor = create_function_str(
            isolate,
            c"AsyncFunction".as_ptr(),
            instance_types::JS_FUNCTION_TYPE,
            JSFunctionWithPrototype::MIN_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_direct_handle_js_object(async_function_prototype),
            builtin::AsyncFunctionConstructor,
            1,
            DONT_ADAPT,
        );
        JSFunction::set_prototype_or_initial_map(
            async_function_constructor.arrow().arrow().arrow(),
            <TaggedUnion<UnionMapTheHole>>::from_tagged::<Map>(Context::async_function_map(
                native_context.arrow().arrow().arrow() as *const Context,
            )),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        install_with_intrinsic_default_proto(
            isolate,
            async_function_constructor,
            ContextField::ASYNC_FUNCTION_FUNCTION_INDEX as i32,
        );
        Context::set_async_function_constructor(
            native_context.arrow().arrow().arrow() as *mut Context,
            async_function_constructor.deref(),
        );
        JSObject::force_set_prototype(
            isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(async_function_constructor),
            DirectHandleNullJSPrototype::from_handle_js_function(Isolate::function_function(isolate)),
        );
        JSObject::add_property(
            isolate,
            async_function_prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::constructor_string(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_function(async_function_constructor),
            DONT_ENUM | READ_ONLY,
        );
        // Async functions don't have a prototype, but they use generator objects
        // under the hood to model the suspend/resume (in await). Instead of using
        // the "prototype" / initial_map machinery (like for (async) generators),
        // there's one global (per native context) map here that is used for the
        // async function generator objects. These objects never escape to user
        // JavaScript anyways.
        let async_function_object_map =
            DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
                factory,
                instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE,
                size_of::<JSAsyncFunctionObject>() as i32,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                AllocationType::Map,
            ));
        Context::set_async_function_object_map(
            native_context.arrow().arrow().arrow() as *mut Context,
            async_function_object_map.deref(),
        );
        Map::set_constructor(
            Isolate::async_function_map((*this).isolate).arrow().arrow(),
            TaggedObject::from_tagged_impl(async_function_constructor.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_constructor(
            Isolate::async_function_with_name_map((*this).isolate).arrow().arrow(),
            TaggedObject::from_tagged_impl(async_function_constructor.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn initialize_call_site_builtins(this: *mut Self) {
        let factory = Isolate::factory(Self::isolate(this));
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        // -- C a l l S i t e
        // Builtin functions for CallSite.

        // CallSites are a special case; the constructor is for our private use
        // only, therefore we set it up as a builtin that throws. Internally, we use
        // CallSiteUtils::Construct to create CallSite objects.

        let callsite_fun = create_function_str(
            Self::isolate(this),
            c"CallSite".as_ptr(),
            instance_types::JS_OBJECT_TYPE,
            JSObject::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::UnsupportedThrower,
            0,
            DONT_ADAPT,
        );
        Context::set_callsite_function(
            Isolate::native_context(Self::isolate(this)).arrow().arrow() as *mut Context,
            callsite_fun.deref(),
        );
        // Setup CallSite.prototype.
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                callsite_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        let mut infos: [InitializeCallSiteBuiltinsFunctionInfo; 22] = [
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getColumnNumber".as_ptr(),
                id: builtin::CallSitePrototypeGetColumnNumber,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getEnclosingColumnNumber".as_ptr(),
                id: builtin::CallSitePrototypeGetEnclosingColumnNumber,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getEnclosingLineNumber".as_ptr(),
                id: builtin::CallSitePrototypeGetEnclosingLineNumber,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getEvalOrigin".as_ptr(),
                id: builtin::CallSitePrototypeGetEvalOrigin,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getFileName".as_ptr(),
                id: builtin::CallSitePrototypeGetFileName,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getFunction".as_ptr(),
                id: builtin::CallSitePrototypeGetFunction,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getFunctionName".as_ptr(),
                id: builtin::CallSitePrototypeGetFunctionName,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getLineNumber".as_ptr(),
                id: builtin::CallSitePrototypeGetLineNumber,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getMethodName".as_ptr(),
                id: builtin::CallSitePrototypeGetMethodName,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getPosition".as_ptr(),
                id: builtin::CallSitePrototypeGetPosition,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getPromiseIndex".as_ptr(),
                id: builtin::CallSitePrototypeGetPromiseIndex,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getScriptNameOrSourceURL".as_ptr(),
                id: builtin::CallSitePrototypeGetScriptNameOrSourceURL,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getScriptHash".as_ptr(),
                id: builtin::CallSitePrototypeGetScriptHash,
            },
            InitializeCallSiteBuiltinsFunctionInfo { name: c"getThis".as_ptr(), id: builtin::CallSitePrototypeGetThis },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getTypeName".as_ptr(),
                id: builtin::CallSitePrototypeGetTypeName,
            },
            InitializeCallSiteBuiltinsFunctionInfo { name: c"isAsync".as_ptr(), id: builtin::CallSitePrototypeIsAsync },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"isConstructor".as_ptr(),
                id: builtin::CallSitePrototypeIsConstructor,
            },
            InitializeCallSiteBuiltinsFunctionInfo { name: c"isEval".as_ptr(), id: builtin::CallSitePrototypeIsEval },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"isNative".as_ptr(),
                id: builtin::CallSitePrototypeIsNative,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"isPromiseAll".as_ptr(),
                id: builtin::CallSitePrototypeIsPromiseAll,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"isToplevel".as_ptr(),
                id: builtin::CallSitePrototypeIsToplevel,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"toString".as_ptr(),
                id: builtin::CallSitePrototypeToString,
            },
        ];
        let attrs = DONT_ENUM | DONT_DELETE | READ_ONLY;
        for info in rt::each_in(&raw mut infos) {
            simple_install_function(Self::isolate(this), prototype, (*info).name, (*info).id, 0, ADAPT, attrs);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeCallSiteBuiltinsFunctionInfo {
    pub name: *const i8,
    pub id: Builtin,
}

impl Genesis {
    pub unsafe fn initialize_console(this: *mut Self, extras_binding: DirectHandle<JSObject>) {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let factory = Isolate::factory((*this).isolate);
        // -- C o n s o l e
        let name =
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::console_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            ));
        let context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context((*this).isolate));
        let global = DirectHandle::<JSGlobalObject>::with_object(
            NativeContext::global_object(context.arrow().arrow().arrow()),
            Self::isolate(this),
        );
        let info = DirectHandle::<SharedFunctionInfo>::from_handle(Factory::new_shared_function_info_for_builtin(
            factory,
            MaybeDirectHandle::<String>::from_direct_handle(name),
            builtin::Illegal,
            0,
            DONT_ADAPT,
            FunctionKind::NormalFunction,
        ));
        SharedFunctionInfo::set_language_mode(info.arrow().arrow().arrow(), LanguageMode::Strict);
        let cons: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    Self::isolate(this),
                    info,
                    DirectHandle::<Context>::from_direct_handle_native_context(context)
                )
            );
            DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(t))
        };
        let empty = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function((*this).isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSFunction::set_prototype((*this).isolate, cons, DirectHandle::<Object>::from_direct_handle_js_object(empty));
        let console = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            cons,
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::add_property(
            (*this).isolate,
            extras_binding,
            DirectHandle::<Name>::from_direct_handle(name),
            DirectHandle::<Object>::from_direct_handle_js_object(console),
            DONT_ENUM,
        );
        // TODO(v8:11989): remove this in the next release
        JSObject::add_property(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global),
            DirectHandle::<Name>::from_direct_handle(name),
            DirectHandle::<Object>::from_direct_handle_js_object(console),
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            console,
            c"debug".as_ptr(),
            builtin::ConsoleDebug,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function(
            (*this).isolate,
            console,
            c"error".as_ptr(),
            builtin::ConsoleError,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function((*this).isolate, console, c"info".as_ptr(), builtin::ConsoleInfo, 0, DONT_ADAPT, NONE);
        simple_install_function((*this).isolate, console, c"log".as_ptr(), builtin::ConsoleLog, 0, DONT_ADAPT, NONE);
        simple_install_function((*this).isolate, console, c"warn".as_ptr(), builtin::ConsoleWarn, 0, DONT_ADAPT, NONE);
        simple_install_function((*this).isolate, console, c"dir".as_ptr(), builtin::ConsoleDir, 0, DONT_ADAPT, NONE);
        simple_install_function(
            (*this).isolate,
            console,
            c"dirxml".as_ptr(),
            builtin::ConsoleDirXml,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function(
            (*this).isolate,
            console,
            c"table".as_ptr(),
            builtin::ConsoleTable,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function(
            (*this).isolate,
            console,
            c"trace".as_ptr(),
            builtin::ConsoleTrace,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function(
            (*this).isolate,
            console,
            c"group".as_ptr(),
            builtin::ConsoleGroup,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function(
            (*this).isolate,
            console,
            c"groupCollapsed".as_ptr(),
            builtin::ConsoleGroupCollapsed,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function(
            (*this).isolate,
            console,
            c"groupEnd".as_ptr(),
            builtin::ConsoleGroupEnd,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function(
            (*this).isolate,
            console,
            c"clear".as_ptr(),
            builtin::ConsoleClear,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function(
            (*this).isolate,
            console,
            c"count".as_ptr(),
            builtin::ConsoleCount,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function(
            (*this).isolate,
            console,
            c"countReset".as_ptr(),
            builtin::ConsoleCountReset,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function(
            (*this).isolate,
            console,
            c"assert".as_ptr(),
            builtin::FastConsoleAssert,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function(
            (*this).isolate,
            console,
            c"profile".as_ptr(),
            builtin::ConsoleProfile,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function(
            (*this).isolate,
            console,
            c"profileEnd".as_ptr(),
            builtin::ConsoleProfileEnd,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function((*this).isolate, console, c"time".as_ptr(), builtin::ConsoleTime, 0, DONT_ADAPT, NONE);
        simple_install_function(
            (*this).isolate,
            console,
            c"timeLog".as_ptr(),
            builtin::ConsoleTimeLog,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function(
            (*this).isolate,
            console,
            c"timeEnd".as_ptr(),
            builtin::ConsoleTimeEnd,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function(
            (*this).isolate,
            console,
            c"timeStamp".as_ptr(),
            builtin::ConsoleTimeStamp,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function(
            (*this).isolate,
            console,
            c"context".as_ptr(),
            builtin::ConsoleContext,
            1,
            DONT_ADAPT,
            NONE,
        );
        install_to_string_tag_str((*this).isolate, console, c"console".as_ptr());
    }

    pub unsafe fn initialize_global_harmony_import_attributes(this: *mut Self) {}

    pub unsafe fn initialize_global_js_import_text(this: *mut Self) {}

    pub unsafe fn initialize_global_js_regexp_buffer_boundaries(this: *mut Self) {}

    pub unsafe fn initialize_global_js_decorators(this: *mut Self) {}

    pub unsafe fn initialize_global_js_import_bytes(this: *mut Self) {}

    pub unsafe fn initialize_global_harmony_intl_best_fit_matcher(this: *mut Self) {}

    pub unsafe fn initialize_global_js_esm_ns_reexport(this: *mut Self) {}

    pub unsafe fn initialize_global_js_pr_3883(this: *mut Self) {}

    pub unsafe fn initialize_global_js_immutable_arraybuffer(this: *mut Self) {
        if !(*V8_FLAGS.p()).js_immutable_arraybuffer.to_bool() {
            return;
        }
        let array_buffer_fun = DirectHandle::<JSFunction>::with_object(
            Context::array_buffer_fun(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                array_buffer_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        simple_install_getter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::immutable_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            )),
            builtin::ArrayBufferPrototypeGetImmutable,
            ADAPT,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"transferToImmutable".as_ptr(),
            builtin::ArrayBufferPrototypeTransferToImmutable,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            Self::isolate(this),
            prototype,
            c"sliceToImmutable".as_ptr(),
            builtin::ArrayBufferPrototypeSliceToImmutable,
            2,
            ADAPT,
            DONT_ENUM,
        );
    }

    pub unsafe fn initialize_global_js_iterator_sequencing(this: *mut Self) {
        if !(*V8_FLAGS.p()).js_iterator_sequencing.to_bool() {
            return;
        }
        let iterator_helper_prototype = direct_handle_tagged::<Tagged<JSObject>, JSObject>(
            Context::initial_iterator_helper_prototype(
                Self::native_context(this).arrow().arrow().arrow() as *const Context
            ),
            (*this).isolate,
        );
        let iterator_function = direct_handle_tagged::<Tagged<JSFunction>, JSFunction>(
            Context::initial_iterator_function(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            (*this).isolate,
        );
        let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            Isolate::factory((*this).isolate),
            instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE,
            size_of::<JSIteratorConcatHelper>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(iterator_helper_prototype),
            true,
        );
        Map::set_constructor(
            map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(iterator_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_iterator_concat_helper_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        crate::src::logging::log::log!((*this).isolate, map);
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(iterator_function),
            c"concat".as_ptr(),
            builtin::IteratorConcat,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
    }

    pub unsafe fn initialize_global_js_joint_iteration(this: *mut Self) {
        if !(*V8_FLAGS.p()).js_joint_iteration.to_bool() {
            return;
        }
        let iterator_helper_prototype = direct_handle_tagged::<Tagged<JSObject>, JSObject>(
            Context::initial_iterator_helper_prototype(
                Self::native_context(this).arrow().arrow().arrow() as *const Context
            ),
            (*this).isolate,
        );
        let iterator_function = direct_handle_tagged::<Tagged<JSFunction>, JSFunction>(
            Context::initial_iterator_function(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            (*this).isolate,
        );
        let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            Isolate::factory((*this).isolate),
            instance_types::JS_ITERATOR_ZIP_HELPER_TYPE,
            size_of::<JSIteratorZipHelper>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(iterator_helper_prototype),
            true,
        );
        Map::set_constructor(
            map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(iterator_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_iterator_zip_helper_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        crate::src::logging::log::log!((*this).isolate, map);
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(iterator_function),
            c"zip".as_ptr(),
            builtin::IteratorZip,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            Isolate::factory((*this).isolate),
            instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE,
            size_of::<JSIteratorZipKeyedHelper>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(iterator_helper_prototype),
            true,
        );
        Map::set_constructor(
            map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(iterator_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_iterator_zip_keyed_helper_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        crate::src::logging::log::log!((*this).isolate, map);
        simple_install_function(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_function(iterator_function),
            c"zipKeyed".as_ptr(),
            builtin::IteratorZipKeyed,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
    }

    pub unsafe fn initialize_global_js_iterator_join(this: *mut Self) {
        if !(*V8_FLAGS.p()).js_iterator_join.to_bool() {
            return;
        }
        let iterator_prototype = DirectHandle::<JSObject>::with_object(
            Context::initial_iterator_prototype(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        simple_install_function(
            Self::isolate(this),
            iterator_prototype,
            c"join".as_ptr(),
            builtin::IteratorPrototypeJoin,
            1,
            ADAPT,
            DONT_ENUM,
        );
    }

    pub unsafe fn initialize_global_js_iterator_includes(this: *mut Self) {
        if !(*V8_FLAGS.p()).js_iterator_includes.to_bool() {
            return;
        }
        let iterator_prototype = DirectHandle::<JSObject>::with_object(
            Context::initial_iterator_prototype(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        simple_install_function(
            Self::isolate(this),
            iterator_prototype,
            c"includes".as_ptr(),
            builtin::IteratorPrototypeIncludes,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
    }

    pub unsafe fn initialize_global_harmony_shadow_realm(this: *mut Self) {
        if !(*V8_FLAGS.p()).harmony_shadow_realm.to_bool() {
            return;
        }
        let factory = Isolate::factory(Self::isolate(this));
        // -- S h a d o w R e a l m
        // https://tc39.es/ecma262/#sec-shadowrealm-objects
        let global = DirectHandle::<JSGlobalObject>::with_object(
            NativeContext::global_object(Self::native_context(this).arrow().arrow().arrow()),
            Self::isolate(this),
        );
        let shadow_realm_fun = install_function_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global),
            c"ShadowRealm".as_ptr(),
            instance_types::JS_SHADOW_REALM_TYPE,
            size_of::<JSShadowRealm>() as i32,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::ShadowRealmConstructor,
            0,
            DONT_ADAPT,
        );
        // Setup %ShadowRealmPrototype%.
        let prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                shadow_realm_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        install_to_string_tag(
            (*this).isolate,
            prototype,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::shadow_realm_string::<
                Isolate,
            >(factory as *mut FactoryBase<Factory>)),
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"evaluate".as_ptr(),
            builtin::ShadowRealmPrototypeEvaluate,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            (*this).isolate,
            prototype,
            c"importValue".as_ptr(),
            builtin::ShadowRealmPrototypeImportValue,
            2,
            ADAPT,
            DONT_ENUM,
        );
        // --- W r a p p e d F u n c t i o n
        let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            factory,
            instance_types::JS_WRAPPED_FUNCTION_TYPE,
            JSWrappedFunction::HEADER_SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_constructor(
            map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(
                Context::object_function(Self::native_context(this).arrow().arrow().arrow() as *const Context)
                    .base
                    .base,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_is_callable(map.arrow().arrow().arrow(), true);
        let empty_function = DirectHandle::<JSObject>::with_object(
            Context::function_prototype(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(empty_function),
            true,
        );
        let roc_attribs = DONT_ENUM | READ_ONLY;
        Map::ensure_descriptor_slack((*this).isolate, map, 2);
        // length
        const { assert!(JSFunctionOrBoundFunctionOrWrappedFunction::LENGTH_DESCRIPTOR_INDEX == 0) };
        let mut d = Descriptor::accessor_constant(
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_handle_accessor_info(Factory::wrapped_function_length_accessor(factory)),
            roc_attribs,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // name
        const { assert!(JSFunctionOrBoundFunctionOrWrappedFunction::NAME_DESCRIPTOR_INDEX == 1) };
        let mut d = Descriptor::accessor_constant(
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::name_string(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_handle_accessor_info(Factory::wrapped_function_name_accessor(factory)),
            roc_attribs,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        Context::set_wrapped_function_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        // Internal steps of ShadowRealmImportValue
        let shadow_realm_import_value_rejected = DirectHandle::<JSFunction>::from_handle(simple_create_function(
            Self::isolate(this),
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::ShadowRealmImportValueRejected,
            1,
            ADAPT,
        ));
        SharedFunctionInfo::set_native(
            JSFunction::shared(shadow_realm_import_value_rejected.arrow().arrow().arrow()).arrow(),
            false,
        );
        Context::set_shadow_realm_import_value_rejected(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            shadow_realm_import_value_rejected.deref(),
        );
    }

    pub unsafe fn initialize_global_sharedarraybuffer(this: *mut Self) {
        if (*V8_FLAGS.p()).enable_sharedarraybuffer_per_context.to_bool() {
            return;
        }
        let global = DirectHandle::<JSGlobalObject>::with_object(
            NativeContext::global_object(Self::native_context(this).arrow().arrow().arrow()),
            Self::isolate(this),
        );
        JSObject::add_property_str(
            (*this).isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global),
            c"SharedArrayBuffer".as_ptr(),
            DirectHandle::<Object>::from_handle_js_function(Isolate::shared_array_buffer_fun(Self::isolate(this))),
            DONT_ENUM,
        );
    }

    pub unsafe fn initialize_global_js_defer_import_eval(this: *mut Self) {}

    pub unsafe fn initialize_global_js_source_phase_imports(this: *mut Self) {
        if !(*V8_FLAGS.p()).js_source_phase_imports.to_bool() {
            return;
        }
        let factory = Isolate::factory(Self::isolate(this));
        // -- %AbstractModuleSource%
        // https://tc39.es/ecma262/#sec-%abstractmodulesource%
        // https://tc39.es/proposal-source-phase-imports/#sec-%abstractmodulesource%
        let abstract_module_source_fun = create_function_str(
            (*this).isolate,
            c"AbstractModuleSource".as_ptr(),
            instance_types::JS_OBJECT_TYPE,
            JSObject::HEADER_SIZE,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                factory as *mut FactoryBase<Factory>,
            )),
            builtin::IllegalInvocationThrower,
            0,
            DONT_ADAPT,
        );
        Context::set_abstract_module_source_function(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            abstract_module_source_fun.deref(),
        );
        // Setup %AbstractModuleSourcePrototype%.
        let abstract_module_source_prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                abstract_module_source_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        Context::set_abstract_module_source_prototype(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            abstract_module_source_prototype.deref(),
        );
        simple_install_getter(
            Self::isolate(this),
            abstract_module_source_prototype,
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::to_string_tag_symbol(Isolate::factory(
                Self::isolate(this),
            )
                as *mut FactoryBase<Factory>)),
            builtin::AbstractModuleSourceToStringTag,
            ADAPT,
        );
    }

    pub unsafe fn initialize_global_regexp_linear_flag(this: *mut Self) {
        if !(*V8_FLAGS.p()).enable_experimental_regexp_engine.to_bool() {
            return;
        }
        let regexp_fun = DirectHandle::<JSFunction>::with_object(
            Context::regexp_function(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let regexp_prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                regexp_fun.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        simple_install_getter(
            Self::isolate(this),
            regexp_prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::linear_string::<Isolate>(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            )),
            builtin::RegExpPrototypeLinearGetter,
            ADAPT,
        );
        // Store regexp prototype map again after change.
        Context::set_regexp_prototype_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            HeapObject::map(regexp_prototype.arrow().arrow().arrow() as *const HeapObject),
        );
    }

    pub unsafe fn initialize_global_harmony_temporal(this: *mut Self) {
        if !(*V8_FLAGS.p()).harmony_temporal.to_bool() {
            return;
        }
        // The Temporal object is set up lazily upon first access.
        let global = DirectHandle::<JSGlobalObject>::with_object(
            NativeContext::global_object(Self::native_context(this).arrow().arrow().arrow()),
            Self::isolate(this),
        );
        let name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Self::factory(this),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Temporal".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
        ));
        let accessor = Accessors::make_accessor(
            Self::isolate(this),
            DirectHandle::<Name>::from_direct_handle(name),
            Some(lazy_initialize_global_this_temporal_plain),
            None,
        );
        AccessorInfo::set_replace_on_access(accessor.arrow().arrow().arrow(), true);
        JSObject::set_accessor(
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global),
            DirectHandle::<Name>::from_direct_handle(name),
            accessor,
            DONT_ENUM,
        )
        .check();
        // Likewise Date.toTemporalInstant.
        let date_func = DirectHandle::<JSFunction>::with_object(
            Context::date_function(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let date_prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                date_func.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        let name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Self::factory(this),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"toTemporalInstant".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
        ));
        let accessor = Accessors::make_accessor(
            Self::isolate(this),
            DirectHandle::<Name>::from_direct_handle(name),
            Some(lazy_initialize_date_to_temporal_instant_plain),
            None,
        );
        AccessorInfo::set_replace_on_access(accessor.arrow().arrow().arrow(), true);
        JSObject::set_accessor(date_prototype, DirectHandle::<Name>::from_direct_handle(name), accessor, DONT_ENUM)
            .check();
    }

    pub unsafe fn initialize_global_queue_microtask(this: *mut Self) {
        if !(*V8_FLAGS.p()).enable_queue_microtask.to_bool() {
            return;
        }
        // Install Global.queueMicrotask
        let global_object = DirectHandle::<JSGlobalObject>::with_object(
            NativeContext::global_object(Self::native_context(this).arrow().arrow().arrow()),
            Self::isolate(this),
        );
        install_function_with_builtin_id(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global_object),
            c"queueMicrotask".as_ptr(),
            builtin::GlobalQueueMicrotask,
            1,
            ADAPT,
        );
    }

    pub unsafe fn create_array_buffer(
        this: *mut Self,
        name: DirectHandle<String>,
        array_buffer_kind: ArrayBufferKind,
    ) -> DirectHandle<JSFunction> {
        // Create the %ArrayBufferPrototype%
        // Setup the {prototype} with the given {name} for @@toStringTag.
        let prototype = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Self::factory(this),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(Self::isolate(this))),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        install_to_string_tag(Self::isolate(this), prototype, name);
        // Allocate the constructor with the given {prototype}.
        let array_buffer_fun = create_function(
            Self::isolate(this),
            name,
            instance_types::JS_ARRAY_BUFFER_TYPE,
            JSArrayBuffer::SIZE_WITH_EMBEDDER_FIELDS,
            0,
            DirectHandle::<UnionNullJSReceiver>::from_direct_handle_js_object(prototype),
            builtin::ArrayBufferConstructor,
            1,
            ADAPT,
        );
        // Install the "constructor" property on the {prototype}.
        JSObject::add_property(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::constructor_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle_js_function(array_buffer_fun),
            DONT_ENUM,
        );
        match array_buffer_kind {
            ArrayBufferKind::ARRAY_BUFFER => {
                install_function_with_builtin_id(
                    Self::isolate(this),
                    DirectHandle::<JSObject>::from_direct_handle_js_function(array_buffer_fun),
                    c"isView".as_ptr(),
                    builtin::ArrayBufferIsView,
                    1,
                    ADAPT,
                );
                // Install the "byteLength" getter on the {prototype}.
                simple_install_getter(
                    Self::isolate(this),
                    prototype,
                    DirectHandle::<Name>::from_handle_internalized_string(
                        FactoryBase::<Factory>::byte_length_string::<Isolate>(
                            Self::factory(this) as *mut FactoryBase<Factory>
                        ),
                    ),
                    builtin::ArrayBufferPrototypeGetByteLength,
                    ADAPT,
                );
                simple_install_function(
                    Self::isolate(this),
                    prototype,
                    c"slice".as_ptr(),
                    builtin::ArrayBufferPrototypeSlice,
                    2,
                    ADAPT,
                    DONT_ENUM,
                );
            }
            ArrayBufferKind::SHARED_ARRAY_BUFFER => {
                // Install the "byteLength" getter on the {prototype}.
                simple_install_getter(
                    Self::isolate(this),
                    prototype,
                    DirectHandle::<Name>::from_handle_internalized_string(
                        FactoryBase::<Factory>::byte_length_string::<Isolate>(
                            Self::factory(this) as *mut FactoryBase<Factory>
                        ),
                    ),
                    builtin::SharedArrayBufferPrototypeGetByteLength,
                    DONT_ADAPT,
                );
                simple_install_function(
                    Self::isolate(this),
                    prototype,
                    c"slice".as_ptr(),
                    builtin::SharedArrayBufferPrototypeSlice,
                    2,
                    ADAPT,
                    DONT_ENUM,
                );
            }
        }
        array_buffer_fun
    }

    /// TODO(jgruber): Refactor this into some kind of meaningful organization. There
    /// is likely no reason remaining for these objects to be installed here. For
    /// example, global object setup done in this function could likely move to
    /// initialize_global.
    pub unsafe fn install_a_bunch_of_random_things(this: *mut Self) -> bool {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let fast_template_instantiations_cache = FactoryBase::<Factory>::new_fixed_array_with_holes::<Isolate>(
            Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            TemplateInfo::FAST_TEMPLATE_INSTANTIATIONS_CACHE_SIZE as u32,
            AllocationType::Young,
        );
        Context::set_fast_template_instantiations_cache(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            fast_template_instantiations_cache.deref(),
        );
        let slow_template_instantiations_cache = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::make(
            Self::isolate(this),
            ApiNatives::INITIAL_FUNCTION_CACHE_SIZE as u32,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        );
        Context::set_slow_template_instantiations_cache(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            slow_template_instantiations_cache.deref(),
        );
        let wasm_debug_maps = FactoryBase::<Factory>::empty_fixed_array(
            Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
        );
        Context::set_wasm_debug_maps(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            wasm_debug_maps.deref(),
        );
        // Store the map for the %ObjectPrototype% after the natives has been compiled
        // and the Object function has been set up.
        let object_function = DirectHandle::<JSFunction>::with_object(
            Context::object_function(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        Context::set_object_function_prototype(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            cast::<TaggedJSPrototype, Tagged<JSObject>, JSObject, Union<JSReceiver, Null>>(Map::prototype(
                JSFunction::initial_map(object_function.arrow().arrow().arrow()).arrow(),
            )),
        );
        Context::set_object_function_prototype_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            HeapObject::map(
                cast::<TaggedJSPrototype, TaggedHeapObject, HeapObject, Union<JSReceiver, Null>>(Map::prototype(
                    JSFunction::initial_map(object_function.arrow().arrow().arrow()).arrow(),
                ))
                .arrow(),
            ),
        );
        // Store the map for the %StringPrototype% after the natives has been compiled
        // and the String function has been set up.
        let string_function = DirectHandle::<JSFunction>::with_object(
            Context::string_function(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let string_function_prototype = cast::<TaggedJSPrototype, Tagged<JSObject>, JSObject, Union<JSReceiver, Null>>(
            Map::prototype(JSFunction::initial_map(string_function.arrow().arrow().arrow()).arrow()),
        );
        Context::set_string_function_prototype_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            HeapObject::map(string_function_prototype.arrow() as *const HeapObject),
        );
        let global_object = DirectHandle::<JSGlobalObject>::with_object(
            NativeContext::global_object(Self::native_context(this).arrow().arrow().arrow()),
            Self::isolate(this),
        );
        // Install Global.decodeURI.
        install_function_with_builtin_id(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global_object),
            c"decodeURI".as_ptr(),
            builtin::GlobalDecodeURI,
            1,
            DONT_ADAPT,
        );
        // Install Global.decodeURIComponent.
        install_function_with_builtin_id(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global_object),
            c"decodeURIComponent".as_ptr(),
            builtin::GlobalDecodeURIComponent,
            1,
            DONT_ADAPT,
        );
        // Install Global.encodeURI.
        install_function_with_builtin_id(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global_object),
            c"encodeURI".as_ptr(),
            builtin::GlobalEncodeURI,
            1,
            DONT_ADAPT,
        );
        // Install Global.encodeURIComponent.
        install_function_with_builtin_id(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global_object),
            c"encodeURIComponent".as_ptr(),
            builtin::GlobalEncodeURIComponent,
            1,
            DONT_ADAPT,
        );
        // Install Global.escape.
        install_function_with_builtin_id(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global_object),
            c"escape".as_ptr(),
            builtin::GlobalEscape,
            1,
            DONT_ADAPT,
        );
        // Install Global.unescape.
        install_function_with_builtin_id(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global_object),
            c"unescape".as_ptr(),
            builtin::GlobalUnescape,
            1,
            DONT_ADAPT,
        );
        // Install Global.eval.
        let eval = DirectHandle::<JSFunction>::from_handle(simple_install_function(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global_object),
            c"eval".as_ptr(),
            builtin::GlobalEval,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        Context::set_global_eval_fun(Self::native_context(this).arrow().arrow().arrow() as *mut Context, eval.deref());
        // Install Global.isFinite
        install_function_with_builtin_id(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global_object),
            c"isFinite".as_ptr(),
            builtin::GlobalIsFinite,
            1,
            ADAPT,
        );
        // Install Global.isNaN
        install_function_with_builtin_id(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global_object),
            c"isNaN".as_ptr(),
            builtin::GlobalIsNaN,
            1,
            ADAPT,
        );
        // Install Array builtin functions.
        let array_constructor = DirectHandle::<JSFunction>::with_object(
            Context::array_function(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let proto = DirectHandle::<JSArray>::with_object(
            cast::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, Tagged<JSArray>, JSArray, UnionHeapNumberBigInt>(
                JSFunction::prototype(array_constructor.arrow().arrow().arrow()),
            ),
            Self::isolate(this),
        );
        // Verification of important array prototype properties.
        let length = JSArray::length(proto.arrow().arrow().arrow()).base;
        check!(is_smi_object(length), c"IsSmi(length)");
        check_eq!(Smi::to_int(length), 0, c"Smi::ToInt(length) == 0");
        check!(
            JSObject::has_smi_or_object_elements(proto.arrow().arrow().arrow() as *const JSObject),
            c"proto->HasSmiOrObjectElements()"
        );
        // This is necessary to enable fast checks for absence of elements
        // on Array.prototype and below.
        JSObject::set_elements(
            proto.arrow().arrow().arrow() as *mut JSObject,
            <Tagged<FixedArrayBase>>::from_tagged_fixed_array(
                ReadOnlyRoots::from_heap(Self::heap(this)).empty_fixed_array(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Create a map for accessor property descriptors (a variant of JSObject
        // that predefines four properties get, set, configurable and enumerable).
        // AccessorPropertyDescriptor initial map.
        let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            Self::factory(this),
            instance_types::JS_OBJECT_TYPE,
            JSAccessorPropertyDescriptor::SIZE as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            4,
            AllocationType::Map,
        ));
        // Create the descriptor array for the property descriptor object.
        Map::ensure_descriptor_slack(Self::isolate(this), map, 4);
        // get
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::get_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            JSAccessorPropertyDescriptor::GET_OFFSET as i32,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // set
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::set_string_2(Self::factory(
                this,
            )
                as *mut FactoryBase<Factory>)),
            JSAccessorPropertyDescriptor::SET_OFFSET as i32,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // enumerable
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::enumerable_string::<Isolate>(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            JSAccessorPropertyDescriptor::ENUMERABLE_OFFSET as i32,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // configurable
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::configurable_string::<Isolate>(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            JSAccessorPropertyDescriptor::CONFIGURABLE_OFFSET as i32,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_handle_js_object(Isolate::initial_object_prototype(Self::isolate(this))),
            true,
        );
        Map::set_constructor(
            map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(
                Context::object_function(Self::native_context(this).arrow().arrow().arrow() as *const Context)
                    .base
                    .base,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_accessor_property_descriptor_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        // Create a map for data property descriptors (a variant of JSObject
        // that predefines four properties value, writable, configurable and
        // enumerable).
        // DataPropertyDescriptor initial map.
        let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            Self::factory(this),
            instance_types::JS_OBJECT_TYPE,
            JSDataPropertyDescriptor::SIZE as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            4,
            AllocationType::Map,
        ));
        // Create the descriptor array for the property descriptor object.
        Map::ensure_descriptor_slack(Self::isolate(this), map, 4);
        // value
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::value_string(Self::factory(
                this,
            )
                as *mut FactoryBase<Factory>)),
            JSDataPropertyDescriptor::VALUE_OFFSET as i32,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // writable
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::writable_string::<Isolate>(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            JSDataPropertyDescriptor::WRITABLE_OFFSET as i32,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // enumerable
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::enumerable_string::<Isolate>(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            JSDataPropertyDescriptor::ENUMERABLE_OFFSET as i32,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // configurable
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::configurable_string::<Isolate>(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            JSDataPropertyDescriptor::CONFIGURABLE_OFFSET as i32,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        Map::set_prototype_isolate(
            Self::isolate(this),
            map,
            DirectHandleNullJSPrototype::from_handle_js_object(Isolate::initial_object_prototype(Self::isolate(this))),
            true,
        );
        Map::set_constructor(
            map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(
                Context::object_function(Self::native_context(this).arrow().arrow().arrow() as *const Context)
                    .base
                    .base,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_data_property_descriptor_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            map.deref(),
        );
        // -- TemplateLiteral JSArray Map
        let array_function = DirectHandle::<JSFunction>::with_object(
            Context::array_function(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let mut template_map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(array_function.arrow().arrow().arrow()),
            (*this).isolate,
        );
        template_map = DirectHandle::<Map>::from_handle(Map::copy_as_elements_kind(
            (*this).isolate,
            template_map,
            ElementsKind::PACKED_ELEMENTS,
            TransitionFlag::OMIT_TRANSITION,
        ));
        Map::set_instance_size(template_map.arrow().arrow().arrow(), TemplateLiteralObject::HEADER_SIZE);
        // Temporarily instantiate a full template_literal_object to get the final
        // map.
        let template_object =
            cast::<Handle<JSObject>, Handle<JSArray>, JSArray, JSObject>(Factory::new_js_object_from_map(
                Self::factory(this),
                template_map,
                AllocationType::Young,
                MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
        let raw = template_object.deref();
        JSObject::set_elements(
            raw.arrow() as *mut JSObject,
            <Tagged<FixedArrayBase>>::from_tagged_fixed_array(
                ReadOnlyRoots::from_isolate(Self::isolate(this)).empty_fixed_array(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        JSArray::set_length(raw.arrow(), Smi::from_int(0));
        // Install a "raw" data property for {raw_object} on {template_object}.
        // See https://tc39.es/ecma262/#sec-gettemplateobject.
        let mut raw_desc = PropertyDescriptor::new();
        // Use arbrirary object {template_object} as ".raw" value.
        PropertyDescriptor::set_value(
            &raw mut raw_desc,
            DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_array(template_object),
        );
        PropertyDescriptor::set_configurable(&raw mut raw_desc, false);
        PropertyDescriptor::set_enumerable(&raw mut raw_desc, false);
        PropertyDescriptor::set_writable(&raw mut raw_desc, false);
        Maybe::<bool>::to_checked(&JSArray::define_own_property(
            Self::isolate(this),
            DirectHandle::<JSArray>::from_handle(template_object),
            DirectHandle::<Object>::from_handle_internalized_string(FactoryBase::<Factory>::raw_string::<Isolate>(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            &raw mut raw_desc,
            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
        ));
        // Install private symbol fields for function_literal_id and slot_id.
        PropertyDescriptor::set_value(
            &raw mut raw_desc,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                Smi::zero(),
                Self::isolate(this),
            )),
        );
        Maybe::<bool>::to_checked(&JSArray::define_own_property(
            Self::isolate(this),
            DirectHandle::<JSArray>::from_handle(template_object),
            DirectHandle::<Object>::from_handle_symbol(
                FactoryBase::<Factory>::template_literal_function_literal_id_symbol::<Isolate>(
                    Self::factory(this) as *mut FactoryBase<Factory>
                ),
            ),
            &raw mut raw_desc,
            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
        ));
        Maybe::<bool>::to_checked(&JSArray::define_own_property(
            Self::isolate(this),
            DirectHandle::<JSArray>::from_handle(template_object),
            DirectHandle::<Object>::from_handle_symbol(FactoryBase::<Factory>::template_literal_slot_id_symbol::<
                Isolate,
            >(Self::factory(this) as *mut FactoryBase<Factory>)),
            &raw mut raw_desc,
            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
        ));
        // Freeze the {template_object} as well.
        Maybe::<bool>::to_checked(&JSReceiver::set_integrity_level(
            Self::isolate(this),
            DirectHandle::<JSReceiver>::from_handle_js_array(template_object),
            FROZEN,
            ShouldThrow::ThrowOnError,
        ));
        let desc =
            Map::instance_descriptors(HeapObject::map(template_object.arrow().arrow() as *const HeapObject).arrow());
        // Verify TemplateLiteralObject::kRawOffset
        let descriptor_index = DescriptorArray::search(
            desc.arrow(),
            <Tagged<Name>>::from_tagged::<InternalizedString>(
                FactoryBase::<Factory>::raw_string::<Isolate>(Self::factory(this) as *mut FactoryBase<Factory>).deref(),
            ),
            DescriptorArray::number_of_descriptors(desc.arrow()) as i32,
            false,
        );
        let index = FieldIndex::for_descriptor(
            HeapObject::map(template_object.arrow().arrow() as *const HeapObject),
            descriptor_index,
        );
        {
            rt::check!(index.is_inobject(), v8_fatal, c"index.is_inobject()");
        }
        let _cmp = cmp_eq_impl_i32_usize(index.offset(), offset_of!(TemplateLiteralObject, raw));
        rt::check!(_cmp, v8_fatal, c"index.offset() == __builtin_offsetof(TemplateLiteralObject, raw_)");
        // Verify TemplateLiteralObject::kFunctionLiteralIdOffset
        let descriptor_index = DescriptorArray::search(
            desc.arrow(),
            <Tagged<Name>>::from_tagged::<Symbol>(
                FactoryBase::<Factory>::template_literal_function_literal_id_symbol::<Isolate>(
                    Self::factory(this) as *mut FactoryBase<Factory>
                )
                .deref(),
            ),
            DescriptorArray::number_of_descriptors(desc.arrow()) as i32,
            false,
        );
        let index = FieldIndex::for_descriptor(
            HeapObject::map(template_object.arrow().arrow() as *const HeapObject),
            descriptor_index,
        );
        {
            rt::check!(index.is_inobject(), v8_fatal, c"index.is_inobject()");
        }
        let _cmp = cmp_eq_impl_i32_usize(index.offset(), offset_of!(TemplateLiteralObject, function_literal_id));
        rt::check!(
            _cmp,
            v8_fatal,
            c"index.offset() == __builtin_offsetof(TemplateLiteralObject, function_literal_id_)"
        );
        // Verify TemplateLiteralObject::kSlotIdOffset
        let descriptor_index = DescriptorArray::search(
            desc.arrow(),
            <Tagged<Name>>::from_tagged::<Symbol>(
                FactoryBase::<Factory>::template_literal_slot_id_symbol::<Isolate>(
                    Self::factory(this) as *mut FactoryBase<Factory>
                )
                .deref(),
            ),
            DescriptorArray::number_of_descriptors(desc.arrow()) as i32,
            false,
        );
        let index = FieldIndex::for_descriptor(
            HeapObject::map(template_object.arrow().arrow() as *const HeapObject),
            descriptor_index,
        );
        {
            rt::check!(index.is_inobject(), v8_fatal, c"index.is_inobject()");
        }
        let _cmp = cmp_eq_impl_i32_usize(index.offset(), offset_of!(TemplateLiteralObject, slot_id));
        rt::check!(_cmp, v8_fatal, c"index.offset() == __builtin_offsetof(TemplateLiteralObject, slot_id_)");
        Context::set_js_array_template_literal_object_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            HeapObject::map(template_object.arrow().arrow() as *const HeapObject),
        );
        // Create a constructor for RegExp results (a variant of Array that
        // predefines the properties index, input, and groups).
        // JSRegExpResult initial map.
        // Add additional slack to the initial map in case regexp_match_indices
        // are enabled to account for the additional descriptor.
        let initial_map = Self::create_initial_map_for_array_subclass(
            this,
            JSRegExpResult::SIZE,
            JSRegExpResult::IN_OBJECT_PROPERTY_COUNT,
        );
        // index descriptor.
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::index_string::<Isolate>(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            JSRegExpResult::INDEX_OFFSET,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(initial_map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // input descriptor.
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::input_string::<Isolate>(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            JSRegExpResult::INPUT_OFFSET,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(initial_map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // groups descriptor.
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::groups_string::<Isolate>(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            JSRegExpResult::GROUPS_OFFSET,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(initial_map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // Private internal only fields. All of the remaining fields have special
        // symbols to prevent their use in Javascript.
        let attribs = DONT_ENUM;
        // regexp_input_index descriptor.
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::regexp_result_regexp_input_symbol::<
                Isolate,
            >(Self::factory(this) as *mut FactoryBase<Factory>)),
            JSRegExpResult::REGEXP_INPUT_OFFSET,
            attribs,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(initial_map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // regexp_last_index descriptor.
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::regexp_result_regexp_last_index_symbol::<
                Isolate,
            >(Self::factory(this) as *mut FactoryBase<Factory>)),
            JSRegExpResult::REGEXP_LAST_INDEX_OFFSET,
            attribs,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(initial_map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        // Set up the map for RegExp results objects for regexps with the /d flag.
        let initial_with_indices_map = DirectHandle::<Map>::from_handle(Map::copy(
            Self::isolate(this),
            initial_map,
            c"JSRegExpResult with indices".as_ptr(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        Map::set_instance_size(initial_with_indices_map.arrow().arrow().arrow(), JSRegExpResultWithIndices::SIZE);
        // indices descriptor
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::indices_string::<Isolate>(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            JSRegExpResultWithIndices::INDICES_OFFSET,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::ensure_descriptor_slack(Self::isolate(this), initial_with_indices_map, 1);
        Map::append_descriptor(initial_with_indices_map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        Context::set_regexp_result_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            initial_map.deref(),
        );
        Context::set_regexp_result_with_indices_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            initial_with_indices_map.deref(),
        );
        // Create a constructor for JSRegExpResultIndices (a variant of Array that
        // predefines the groups property).
        // JSRegExpResultIndices initial map.
        let initial_map = Self::create_initial_map_for_array_subclass(
            this,
            JSRegExpResultIndices::SIZE,
            JSRegExpResultIndices::IN_OBJECT_PROPERTY_COUNT,
        );
        // groups descriptor.
        let mut d = Descriptor::data_field_isolate(
            Self::isolate(this),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::groups_string::<Isolate>(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            JSRegExpResultIndices::GROUPS_OFFSET,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::append_descriptor(initial_map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        Context::set_regexp_result_indices_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            initial_map.deref(),
        );
        // Add @@iterator method to the arguments object maps.
        let attribs = DONT_ENUM;
        let arguments_iterator =
            DirectHandle::<AccessorInfo>::from_handle(Factory::arguments_iterator_accessor(Self::factory(this)));
        let mut d = Descriptor::accessor_constant(
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::iterator_symbol(
                Self::factory(this) as *mut FactoryBase<Factory>
            )),
            DirectHandle::<Object>::from_direct_handle_accessor_info(arguments_iterator),
            attribs,
        );
        let map = DirectHandle::<Map>::with_object(
            Context::sloppy_arguments_map(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        Map::ensure_descriptor_slack(Self::isolate(this), map, 1);
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        let mut d = Descriptor::accessor_constant(
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::iterator_symbol(
                Self::factory(this) as *mut FactoryBase<Factory>
            )),
            DirectHandle::<Object>::from_direct_handle_accessor_info(arguments_iterator),
            attribs,
        );
        let map = DirectHandle::<Map>::with_object(
            Context::fast_aliased_arguments_map(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        Map::ensure_descriptor_slack(Self::isolate(this), map, 1);
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        let mut d = Descriptor::accessor_constant(
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::iterator_symbol(
                Self::factory(this) as *mut FactoryBase<Factory>
            )),
            DirectHandle::<Object>::from_direct_handle_accessor_info(arguments_iterator),
            attribs,
        );
        let map = DirectHandle::<Map>::with_object(
            Context::slow_aliased_arguments_map(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        Map::ensure_descriptor_slack(Self::isolate(this), map, 1);
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        let mut d = Descriptor::accessor_constant(
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::iterator_symbol(
                Self::factory(this) as *mut FactoryBase<Factory>
            )),
            DirectHandle::<Object>::from_direct_handle_accessor_info(arguments_iterator),
            attribs,
        );
        let map = DirectHandle::<Map>::with_object(
            Context::strict_arguments_map(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        Map::ensure_descriptor_slack(Self::isolate(this), map, 1);
        Map::append_descriptor(map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        let promises = DirectHandle::<OrderedHashSet>::from_handle(
            OrderedHashSet::allocate(Self::isolate(this), 0, AllocationType::Young).to_handle_checked(),
        );
        Context::set_atomics_waitasync_promises(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            promises.deref(),
        );
        true
    }

    pub unsafe fn install_extras_bindings(this: *mut Self) -> bool {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let extras_binding =
            DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(Self::factory(this)));
        // binding.isTraceCategoryEnabled(category)
        simple_install_function(
            Self::isolate(this),
            extras_binding,
            c"isTraceCategoryEnabled".as_ptr(),
            builtin::IsTraceCategoryEnabled,
            1,
            ADAPT,
            DONT_ENUM,
        );
        // binding.trace(phase, category, name, id, data)
        simple_install_function(
            Self::isolate(this),
            extras_binding,
            c"trace".as_ptr(),
            builtin::Trace,
            5,
            ADAPT,
            DONT_ENUM,
        );
        // binding.getContinuationPreservedEmbedderData()
        simple_install_function(
            Self::isolate(this),
            extras_binding,
            c"getContinuationPreservedEmbedderData".as_ptr(),
            builtin::GetContinuationPreservedEmbedderData,
            0,
            ADAPT,
            DONT_ENUM,
        );
        // binding.setContinuationPreservedEmbedderData(value)
        simple_install_function(
            Self::isolate(this),
            extras_binding,
            c"setContinuationPreservedEmbedderData".as_ptr(),
            builtin::SetContinuationPreservedEmbedderData,
            1,
            ADAPT,
            DONT_ENUM,
        );
        Self::initialize_console(this, extras_binding);
        Context::set_extras_binding_object(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            extras_binding.deref(),
        );
        true
    }

    pub unsafe fn initialize_map_caches(this: *mut Self) {
        let cache = NormalizedMapCache::make(Self::isolate(this));
        Context::set_normalized_map_cache(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            TaggedObject::from_tagged_impl(cache.deref().base.base),
        );
        let cache = DirectHandle::<WeakFixedArray>::from_handle(FactoryBase::<Factory>::new_weak_fixed_array(
            Self::factory(this) as *mut FactoryBase<Factory>,
            JSObject::MAP_CACHE_SIZE as u32,
            AllocationType::Old,
        ));
        for i in 0..JSObject::MAP_CACHE_SIZE {
            <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::set_value_u32(
                cache.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                i as u32,
                TaggedMaybeObject::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE),
                DEFAULT_MODE,
            );
        }
        Context::set_map_cache(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            TaggedObject::from_tagged_impl(cache.deref().base.base),
        );
        let initial = JSFunction::initial_map(
            Context::object_function(Self::native_context(this).arrow().arrow().arrow() as *const Context).arrow(),
        );
        <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::set_value_u32(
            cache.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
            0,
            TaggedMaybeObject::from_tagged_weak::<Map>(make_weak::<Map>(initial)),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::set_value_u32(
            cache.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
            Map::get_in_object_properties(initial.arrow()) as u32,
            TaggedMaybeObject::from_tagged_weak::<Map>(make_weak::<Map>(initial)),
            DEFAULT_MODE,
        );
    }
}

impl Bootstrapper {
    /// Used for new context creation.
    pub unsafe fn install_extensions(
        this: *mut Self,
        native_context: DirectHandle<NativeContext>,
        extensions: *mut ExtensionConfiguration,
    ) -> bool {
        // Don't install extensions into the snapshot.
        if Isolate::serializer_enabled((*this).isolate) {
            return true;
        }
        let _active = rt::scoped(BootstrapperActive::new(this));
        rt::object!(context_scope = ContextScope::construct(Utils::to_local_native_context(native_context)));
        Genesis::install_extensions(
            (*this).isolate,
            DirectHandle::<Context>::from_direct_handle_native_context(native_context),
            extensions,
        ) && Genesis::install_special_objects((*this).isolate, native_context)
    }
}

impl Genesis {
    pub unsafe fn install_special_objects(isolate: *mut Isolate, native_context: DirectHandle<NativeContext>) -> bool {
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Error.stackTraceLimit.
        let error = DirectHandle::<JSObject>::from_handle_js_function(Isolate::error_function(isolate));
        let name = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::stack_trace_limit_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        let stack_trace_limit =
            DirectHandle::<Smi>::with_object_smi(Smi::from_int((*V8_FLAGS.p()).stack_trace_limit.to_i32()), isolate);
        JSObject::add_property(
            isolate,
            error,
            DirectHandle::<Name>::from_direct_handle(name),
            DirectHandle::<Object>::from_direct_handle_smi(stack_trace_limit),
            NONE,
        );
        WasmJs::install(isolate);
        true
    }
}

pub unsafe fn hash(extension: *mut RegisteredExtension) -> u32 { compute_pointer_hash(extension as *mut rt::c_void) }

impl ExtensionStates {
    pub unsafe fn construct(this: *mut Self) {
        PointerTemplateHashMapImpl::<
            DefaultAllocationPolicy,
            TemplateHashMapImplImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
        >::construct(&raw mut (*this).map, 8, rt::zeroed!(DefaultAllocationPolicy));
    }

    pub unsafe fn get_state(this: *mut Self, extension: *mut RegisteredExtension) -> ExtensionTraversalState {
        let entry = TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy::lookup(
            &raw const (*this).map.base,
            &(extension as *mut rt::c_void),
            hash(extension),
        );
        if entry.is_null() {
            return ExtensionTraversalState::UNVISITED;
        }
        ExtensionTraversalState::extension_traversal_state((*entry).value as usize as u32)
    }

    pub unsafe fn set_state(this: *mut Self, extension: *mut RegisteredExtension, state: ExtensionTraversalState) {
        (*TemplateHashMapImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy::lookup_or_insert_void(
            &raw mut (*this).map.base,
            &(extension as *mut rt::c_void),
            hash(extension),
        ))
        .value = state as usize as *mut rt::c_void;
    }
}

impl Genesis {
    /// Used both for deserialized and from-scratch contexts to add the extensions
    /// provided.
    pub unsafe fn install_extensions(
        isolate: *mut Isolate,
        native_context: DirectHandle<Context>,
        extensions: *mut ExtensionConfiguration,
    ) -> bool {
        rt::object!(extension_states = ExtensionStates::construct()); // All extensions have state UNVISITED.
        // ENABLE_VTUNE_TRACEMARK
        Self::install_auto_extensions(isolate, extension_states)
            && (!(*V8_FLAGS.p()).expose_gc.to_bool()
                || Self::install_extension(isolate, c"v8/gc".as_ptr(), extension_states))
            && (!(*V8_FLAGS.p()).expose_externalize_string.to_bool()
                || Self::install_extension(isolate, c"v8/externalize".as_ptr(), extension_states))
            && (!((*V8_FLAGS.p()).expose_statistics.to_bool() || TracingFlags::is_gc_stats_enabled())
                || Self::install_extension(isolate, c"v8/statistics".as_ptr(), extension_states))
            && (!(*V8_FLAGS.p()).expose_trigger_failure.to_bool()
                || Self::install_extension(isolate, c"v8/trigger-failure".as_ptr(), extension_states))
            && (!is_valid_cpu_trace_mark_function_name()
                || Self::install_extension(isolate, c"v8/cpumark".as_ptr(), extension_states))
            && Self::install_requested_extensions(isolate, extensions, extension_states)
    }

    pub unsafe fn install_auto_extensions(isolate: *mut Isolate, extension_states: *mut ExtensionStates) -> bool {
        let mut it = RegisteredExtension::first_extension();
        while !it.is_null() {
            if Extension::auto_enable((*it).extension())
                && !Self::install_extension_registered_extension(isolate, it, extension_states)
            {
                return false;
            }
            it = (*it).next();
        }
        true
    }

    pub unsafe fn install_requested_extensions(
        isolate: *mut Isolate,
        extensions: *mut ExtensionConfiguration,
        extension_states: *mut ExtensionStates,
    ) -> bool {
        let mut it = (*extensions).begin();
        while it != (*extensions).end() {
            if !Self::install_extension(isolate, *it, extension_states) {
                return false;
            }
            it = it.add(1);
        }
        true
    }

    /// Installs a named extension.  This methods is unoptimized and does
    /// not scale well if we want to support a large number of extensions.
    pub unsafe fn install_extension(
        isolate: *mut Isolate,
        name: *const i8,
        extension_states: *mut ExtensionStates,
    ) -> bool {
        let mut it = RegisteredExtension::first_extension();
        while !it.is_null() {
            if strcmp(name, Extension::name((*it).extension())) == 0 {
                return Self::install_extension_registered_extension(isolate, it, extension_states);
            }
            it = (*it).next();
        }
        Utils::api_check(false, c"v8::Context::New()".as_ptr(), c"Cannot find required extension".as_ptr())
    }

    pub unsafe fn install_extension_registered_extension(
        isolate: *mut Isolate,
        current: *mut RegisteredExtension,
        extension_states: *mut ExtensionStates,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new(isolate));
        if matches!(ExtensionStates::get_state(extension_states, current), ExtensionTraversalState::INSTALLED) {
            return true;
        }
        // The current node has already been visited so there must be a
        // cycle in the dependency graph; fail.
        if !Utils::api_check(
            !matches!(ExtensionStates::get_state(extension_states, current), ExtensionTraversalState::VISITED),
            c"v8::Context::New()".as_ptr(),
            c"Circular extension dependency".as_ptr(),
        ) {
            return false;
        }
        ExtensionStates::set_state(extension_states, current, ExtensionTraversalState::VISITED);
        let extension = (*current).extension();
        // Install the extension's dependencies
        let mut i: i32 = 0;
        while i < Extension::dependency_count(extension) {
            if !Self::install_extension(
                isolate,
                *Extension::dependencies(extension).offset(i as isize),
                extension_states,
            ) {
                return false;
            }
            i += 1;
        }
        if !Self::compile_extension(isolate, extension) {
            // We print out the name of the extension that fail to install.
            // When an error is thrown during bootstrapping we automatically print
            // the line number at which this happened to the console in the isolate
            // error throwing functionality.
            OS::print_error(
                c"Error installing extension '%s'.\n".as_ptr(),
                rt::va!(Extension::name((*current).extension())),
            );
            return false;
        }
        ExtensionStates::set_state(extension_states, current, ExtensionTraversalState::INSTALLED);
        true
    }

    pub unsafe fn configure_global_object(this: *mut Self, global_proxy_template: Local<ObjectTemplate>) -> bool {
        let global_proxy = DirectHandle::<JSObject>::with_object(
            <Tagged<JSObject>>::from_tagged::<JSGlobalProxy>(NativeContext::global_proxy(
                Self::native_context(this).arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        let global_object = DirectHandle::<JSObject>::with_object(
            <Tagged<JSObject>>::from_tagged::<JSGlobalObject>(NativeContext::global_object(
                Self::native_context(this).arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        if !global_proxy_template.base.base.is_empty() {
            // Configure the global proxy object.
            let global_proxy_data = Utils::open_direct_handle_object_template(Local::<ObjectTemplate>::deref(
                &raw const global_proxy_template,
            ));
            if !Self::configure_api_object(this, global_proxy, global_proxy_data) {
                OS::print_error(c"V8 Error: Failed to configure global_proxy_data\n".as_ptr(), rt::va!());
                return false;
            }
            // Configure the global object.
            let proxy_constructor = DirectHandle::<FunctionTemplateInfo>::with_object(
                cast::<
                    TaggedFunctionTemplateInfoUndefined,
                    Tagged<FunctionTemplateInfo>,
                    FunctionTemplateInfo,
                    Union<FunctionTemplateInfo, Undefined>,
                >(ObjectTemplateInfo::constructor(global_proxy_data.arrow().arrow().arrow())),
                Self::isolate(this),
            );
            if !is_undefined(
                FunctionTemplateInfo::get_prototype_template(proxy_constructor.arrow().arrow().arrow()).base,
            ) {
                let global_object_data = DirectHandle::<ObjectTemplateInfo>::with_object(
                    cast::<
                        TaggedUndefinedUnionObjectTemplateInfo,
                        Tagged<ObjectTemplateInfo>,
                        ObjectTemplateInfo,
                        Union<Undefined, ObjectTemplateInfo>,
                    >(FunctionTemplateInfo::get_prototype_template(
                        proxy_constructor.arrow().arrow().arrow(),
                    )),
                    Self::isolate(this),
                );
                if !Self::configure_api_object(this, global_object, global_object_data) {
                    OS::print_error(c"V8 Error: Failed to configure global_object_data\n".as_ptr(), rt::va!());
                    return false;
                }
            }
        }
        JSObject::force_set_prototype(
            Self::isolate(this),
            global_proxy,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(global_object),
        );
        Context::set_array_buffer_map(
            Self::native_context(this).arrow().arrow().arrow() as *mut Context,
            JSFunction::initial_map(
                Context::array_buffer_fun(Self::native_context(this).arrow().arrow().arrow() as *const Context).arrow(),
            ),
        );
        true
    }

    pub unsafe fn configure_api_object(
        this: *mut Self,
        object: DirectHandle<JSObject>,
        object_template: DirectHandle<ObjectTemplateInfo>,
    ) -> bool {
        let maybe_obj = MaybeDirectHandle::<JSObject>::from_maybe_handle(ApiNatives::instantiate_object(
            (*this).isolate,
            object_template,
            DirectHandle::<JSReceiver>::new(),
        ));
        let mut instantiated_template = DirectHandle::<JSObject>::new();
        if !maybe_obj.to_handle(&raw mut instantiated_template) {
            let message = DirectHandle::<String>::from_handle(
                ErrorUtils::to_string(
                    (*this).isolate,
                    direct_handle_tagged::<TaggedObject, Object>(Isolate::exception((*this).isolate), (*this).isolate),
                    ToStringMessageSource::CurrentMessageProperty,
                )
                .to_handle_checked(),
            );
            OS::print_error(
                c"V8 Error: Exception in Genesis::ConfigureApiObject: %s\n".as_ptr(),
                rt::va!(
                    rt::scoped(String::to_c_string(message.arrow().arrow().arrow(), std::ptr::null_mut::<usize>()))
                        .0
                        .get()
                ),
            );
            Isolate::clear_exception(Self::isolate(this));
            return false;
        }
        Self::transfer_object(this, instantiated_template, object);
        true
    }
}

pub unsafe fn property_already_exists(
    isolate: *mut Isolate,
    to: DirectHandle<JSObject>,
    key: DirectHandle<Name>,
) -> bool {
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(to),
            key,
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    let _cmp = cmp_ne_impl_lookup_iterator_state(LookupIteratorState::ACCESS_CHECK, LookupIterator::state(it));
    rt::check!(_cmp, v8_fatal, c"LookupIterator::ACCESS_CHECK != it.state()");
    LookupIterator::is_found(it)
}

impl Genesis {
    pub unsafe fn transfer_named_properties(this: *mut Self, from: DirectHandle<JSObject>, to: DirectHandle<JSObject>) {
        // If JSObject::add_property asserts due to already existing property,
        // it is likely due to both global objects sharing property name(s).
        // Merging those two global objects is impossible.
        // The global template must not create properties that already exist
        // in the snapshotted global object.
        if JSReceiver::has_fast_properties(from.arrow().arrow().arrow() as *const JSReceiver) {
            let descs = DirectHandle::<DescriptorArray>::with_object(
                Map::instance_descriptors(HeapObject::map(from.arrow().arrow().arrow() as *const HeapObject).arrow()),
                Self::isolate(this),
            );
            let mut range = Map::iterate_own_descriptors(
                HeapObject::map(from.arrow().arrow().arrow() as *const HeapObject).arrow(),
            );
            let mut begin = InternalIndexRange::begin(&raw mut range);
            let end = InternalIndexRange::end(&raw mut range);
            while begin.ne(end) {
                'next: {
                    let i = InternalIndex::deref(&raw mut begin);
                    let details = DescriptorArray::get_details(descs.arrow().arrow().arrow(), i);
                    if matches!(details.location(), PropertyLocation::Field) {
                        if matches!(details.kind(), PropertyKind::Data) {
                            let _inner = rt::scoped(HandleScope::new(Self::isolate(this)));
                            let key = DirectHandle::<Name>::with_object(
                                DescriptorArray::get_key(descs.arrow().arrow().arrow(), i),
                                Self::isolate(this),
                            );
                            // If the property is already there we skip it.
                            if property_already_exists(Self::isolate(this), to, key) {
                                break 'next;
                            }
                            let index = FieldIndex::for_details(
                                HeapObject::map(from.arrow().arrow().arrow() as *const HeapObject),
                                details,
                            );
                            let value = DirectHandle::<Object>::from_handle_js_any(JSObject::fast_property_at(
                                Self::isolate(this),
                                from,
                                details.representation(),
                                index,
                            ));
                            JSObject::add_property(Self::isolate(this), to, key, value, details.attributes());
                        } else {
                            unreachable!();
                        }
                    } else {
                        let key = DirectHandle::<Name>::with_object(
                            DescriptorArray::get_key(descs.arrow().arrow().arrow(), i),
                            Self::isolate(this),
                        );
                        // If the property is already there we skip it.
                        if property_already_exists(Self::isolate(this), to, key) {
                            break 'next;
                        }
                        let _inner = rt::scoped(HandleScope::new(Self::isolate(this)));
                        // Add to dictionary.
                        let value = DirectHandle::<Object>::with_object_object(
                            DescriptorArray::get_strong_value(descs.arrow().arrow().arrow(), i),
                            Self::isolate(this),
                        );
                        let d = PropertyDetails::with_kind(
                            PropertyKind::Accessor,
                            details.attributes(),
                            PropertyCellType::Mutable,
                            0,
                        );
                        JSObject::set_normalized_property(to, key, value, d).check();
                    }
                }
                InternalIndex::inc(&raw mut begin);
            }
        } else if is_js_global_object_heap_object(from.deref().base) {
            // Copy all keys and values in enumeration order.
            let properties = DirectHandle::<GlobalDictionary>::with_object(
                JSGlobalObject::global_dictionary(
                    cast::<Tagged<JSObject>, Tagged<JSGlobalObject>, JSGlobalObject, JSObject>(from.deref()).arrow(),
                    ACQUIRE_LOAD,
                ),
                Self::isolate(this),
            );
            let indices = BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::iteration_indices::<
                GlobalDictionaryShape,
            >(Self::isolate(this), properties);
            let indices_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                indices.arrow().arrow().arrow() as *const FixedArrayBase,
            ));
            for i in 0..indices_len {
                let index = InternalIndex::new(Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                    indices.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )) as usize);
                let cell = DirectHandle::<PropertyCell>::with_object(
                    GlobalDictionary::cell_at(properties.arrow().arrow().arrow(), index),
                    Self::isolate(this),
                );
                let key = DirectHandle::<Name>::with_object(
                    PropertyCell::name(cell.arrow().arrow().arrow()),
                    Self::isolate(this),
                );
                // If the property is already there we skip it.
                if property_already_exists(Self::isolate(this), to, key) {
                    continue;
                }
                // Set the property.
                let value = DirectHandle::<Object>::with_object_object(
                    PropertyCell::value(cell.arrow().arrow().arrow()),
                    Self::isolate(this),
                );
                if is_the_hole_object(value.deref_object()) {
                    continue;
                }
                let details = PropertyCell::property_details(cell.arrow().arrow().arrow());
                if matches!(details.kind(), PropertyKind::Data) {
                    JSObject::add_property(Self::isolate(this), to, key, value, details.attributes());
                } else {
                    let d = PropertyDetails::with_kind(
                        PropertyKind::Accessor,
                        details.attributes(),
                        PropertyCellType::Mutable,
                        0,
                    );
                    JSObject::set_normalized_property(to, key, value, d).check();
                }
            }
        } else {
            // Copy all keys and values in enumeration order.
            let properties = DirectHandle::<NameDictionary>::with_object(
                JSReceiver::property_dictionary(from.arrow().arrow().arrow() as *const JSReceiver),
                Self::isolate(this),
            );
            let key_indices = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::iteration_indices::<
                BaseShape<DirectHandle<Name>>,
            >(Self::isolate(this), properties);
            let key_indices_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                key_indices.arrow().arrow().arrow() as *const FixedArrayBase,
            ));
            for i in 0..key_indices_len {
                let key_index = InternalIndex::new(Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                    key_indices.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )) as usize);
                let raw_key = HashTable::<NameDictionary, NameDictionaryShape>::key_at(
                    properties.arrow().arrow().arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
                    key_index,
                );
                let key = DirectHandle::<Name>::with_object(
                    cast::<TaggedObject, Tagged<Name>, Name, Object>(raw_key),
                    Self::isolate(this),
                );
                // If the property is already there we skip it.
                if property_already_exists(Self::isolate(this), to, key) {
                    continue;
                }
                // Set the property.
                let value = DirectHandle::<Object>::with_object_object(
                    Dictionary::<NameDictionary, NameDictionaryShape>::value_at::<{ NameDictionary::ENTRY_VALUE_INDEX }>(
                        properties.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                        key_index,
                    ),
                    Self::isolate(this),
                );
                let details = Dictionary::<NameDictionary, NameDictionaryShape>::details_at_name_dictionary(
                    properties.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    key_index,
                );
                JSObject::add_property(Self::isolate(this), to, key, value, details.attributes());
            }
        }
    }

    pub unsafe fn transfer_indexed_properties(
        this: *mut Self,
        from: DirectHandle<JSObject>,
        to: DirectHandle<JSObject>,
    ) {
        // Cloning the elements array is sufficient.
        let from_elements = Handle::<FixedArray>::with_object(
            cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(JSObject::elements(
                from.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        let to_elements =
            DirectHandle::<FixedArray>::from_handle(Factory::copy_fixed_array(Self::factory(this), from_elements));
        JSObject::set_elements(
            to.arrow().arrow().arrow(),
            <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(to_elements.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Migrates all properties from the 'from' object to the 'to'
    /// object and overrides the prototype in 'to' with the one from
    /// 'from'.
    pub unsafe fn transfer_object(this: *mut Self, from: DirectHandle<JSObject>, to: DirectHandle<JSObject>) {
        let _outer = rt::scoped(HandleScope::new(Self::isolate(this)));
        Self::transfer_named_properties(this, from, to);
        Self::transfer_indexed_properties(this, from, to);
        // Transfer the prototype (new map is needed).
        let proto = DirectHandleNullJSPrototype::with_object_tagged(
            Map::prototype(HeapObject::map(from.arrow().arrow().arrow() as *const HeapObject).arrow()),
            Self::isolate(this),
        );
        JSObject::force_set_prototype(Self::isolate(this), to, proto);
    }

    pub unsafe fn create_initial_map_for_array_subclass(
        this: *mut Self,
        size: i32,
        inobject_properties: i32,
    ) -> DirectHandle<Map> {
        // Find global.Array.prototype to inherit from.
        let array_constructor = DirectHandle::<JSFunction>::with_object(
            Context::array_function(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let array_prototype = DirectHandle::<JSObject>::with_object(
            Context::initial_array_prototype(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        // Add initial map.
        let initial_map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            Self::factory(this),
            instance_types::JS_ARRAY_TYPE,
            size,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            inobject_properties,
            AllocationType::Map,
        ));
        Map::set_constructor(
            initial_map.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(array_constructor.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Set prototype on map.
        Map::set_prototype_isolate(
            Self::isolate(this),
            initial_map,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(array_prototype),
            true,
        );
        // Update map with length accessor from Array.
        Map::ensure_descriptor_slack(
            Self::isolate(this),
            initial_map,
            inobject_properties.wrapping_add(THE_LENGTH_ACCESSOR),
        );
        // length descriptor.
        let array_function =
            Context::array_function(Self::native_context(this).arrow().arrow().arrow() as *const Context);
        let array_descriptors = DirectHandle::<DescriptorArray>::with_object(
            Map::instance_descriptors(JSFunction::initial_map(array_function.arrow()).arrow()),
            Self::isolate(this),
        );
        let length = DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
            Self::factory(this) as *mut FactoryBase<Factory>,
        ));
        let old = DescriptorArray::search_with_cache(
            array_descriptors.arrow().arrow().arrow(),
            Self::isolate(this),
            <Tagged<Name>>::from_tagged::<String>(length.deref()),
            JSFunction::initial_map(array_function.arrow()),
        );
        let mut d = Descriptor::accessor_constant(
            DirectHandle::<Name>::from_direct_handle(length),
            direct_handle_tagged::<TaggedObject, Object>(
                DescriptorArray::get_strong_value(array_descriptors.arrow().arrow().arrow(), old),
                Self::isolate(this),
            ),
            DescriptorArray::get_details(array_descriptors.arrow().arrow().arrow(), old).attributes(),
        );
        Map::append_descriptor(initial_map.arrow().arrow().arrow(), Self::isolate(this), &raw mut d);
        initial_map
    }
}

/// Update map with length accessor from Array.
pub const THE_LENGTH_ACCESSOR: i32 = 1;

impl Genesis {
    pub unsafe fn construct_with_context_snapshot_index(
        this: *mut Self,
        isolate: *mut Isolate,
        maybe_global_proxy: MaybeDirectHandle<JSGlobalProxy>,
        global_proxy_template: Local<ObjectTemplate>,
        context_snapshot_index: usize,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
        microtask_queue: *mut MicrotaskQueue,
    ) {
        (*this).isolate = isolate;
        (*this).result = DirectHandle::<NativeContext>::new();
        (*this).native_context = DirectHandle::<NativeContext>::new();
        (*this).global_proxy = DirectHandle::<JSGlobalProxy>::new();
        (*this).restricted_properties_thrower = DirectHandle::<JSFunction>::new();
        (*this).active = BootstrapperActive::new(Isolate::bootstrapper(isolate));
        (*this).result = DirectHandle::<NativeContext>::new();
        (*this).global_proxy = DirectHandle::<JSGlobalProxy>::new();
        // Before creating the roots we must save the context and restore it
        // on all function exits.
        rt::object!(saved_context = SaveContext::construct(isolate));
        // The deserializer needs to hook up references to the global proxy.
        // Create an uninitialized global proxy now if we don't have one
        // and initialize it later in create_new_globals.
        let mut global_proxy = DirectHandle::<JSGlobalProxy>::new();
        if !maybe_global_proxy.to_handle(&raw mut global_proxy) {
            let instance_size: i32 = if context_snapshot_index > 0 {
                // The global proxy function to reinitialize this global proxy is in the
                // context that is yet to be deserialized. We need to prepare a global
                // proxy of the correct size.
                let size = <TaggedArrayBase<FixedArray, Object>>::get(
                    Heap::serialized_global_proxy_sizes(Isolate::heap(isolate)).arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    (context_snapshot_index as i32 as usize)
                        .wrapping_sub(SnapshotCreatorImpl::FIRST_ADDTL_CONTEXT_INDEX) as u32,
                );
                Smi::to_int(size)
            } else {
                JSGlobalProxy::size_with_embedder_fields(if global_proxy_template.base.base.is_empty() {
                    0
                } else {
                    ObjectTemplate::internal_field_count(Local::<ObjectTemplate>::arrow(
                        &raw const global_proxy_template,
                    ))
                })
            };
            global_proxy = DirectHandle::<JSGlobalProxy>::from_handle(Factory::new_uninitialized_js_global_proxy(
                Isolate::factory(isolate),
                instance_size,
            ));
        }
        // We can only de-serialize a context if the isolate was initialized from
        // a snapshot. Otherwise we have to build the context from scratch.
        // Also create a context from scratch to expose natives, if required by flag.
        if Isolate::initialized_from_snapshot(isolate) {
            let mut context = DirectHandle::<Context>::new();
            if Snapshot::new_context_from_snapshot(
                isolate,
                global_proxy,
                context_snapshot_index,
                embedder_fields_deserializer,
            )
            .to_handle(&raw mut context)
            {
                (*this).native_context =
                    cast::<DirectHandle<Context>, DirectHandle<NativeContext>, NativeContext, Context>(context);
            }
        }
        if !Self::native_context(this).is_null() {
            Isolate::set_context(
                isolate,
                <Tagged<Context>>::from_tagged::<NativeContext>(Self::native_context(this).deref()),
            );
            // If no global proxy template was passed in, simply use the global in the
            // snapshot. If a global proxy template was passed in it's used to recreate
            // the global object and its prototype chain, and the data and the accessor
            // properties from the deserialized global are copied onto it.
            if context_snapshot_index == 0 && !global_proxy_template.base.base.is_empty() {
                let global_object = Self::create_new_globals(this, global_proxy_template, global_proxy);
                Self::hook_up_global_object(this, global_object);
                if !Self::configure_global_object(this, global_proxy_template) {
                    return;
                }
            } else {
                // The global proxy needs to be integrated into the native context.
                Self::hook_up_global_proxy(this, global_proxy);
            }
        } else {
            let _enable_ro_allocation = rt::scoped(EnableRoAllocationForSnapshotScope::new(isolate));
            let mut timer = ElapsedTimer::new();
            if (*V8_FLAGS.p()).profile_deserialization.to_bool() {
                ElapsedTimer::start(&raw mut timer);
            }
            // We get here if there was no context snapshot.
            Self::create_roots(this);
            MathRandom::initialize_context(
                isolate,
                DirectHandle::<Context>::from_direct_handle_native_context(Self::native_context(this)),
            );
            let empty_function = Self::create_empty_function(this);
            Self::create_function_maps(this, empty_function);
            Self::create_object_function(this, empty_function);
            Self::create_iterator_maps(this, empty_function);
            Self::create_async_iterator_maps(this, empty_function);
            Self::create_async_function_maps(this, empty_function);
            let global_object = Self::create_new_globals(this, global_proxy_template, global_proxy);
            Self::initialize_map_caches(this);
            Self::initialize_global(this, global_object, empty_function);
            Self::initialize_iterator_functions(this);
            Self::initialize_call_site_builtins(this);
            if !Self::install_a_bunch_of_random_things(this) {
                return;
            }
            if !Self::install_extras_bindings(this) {
                return;
            }
            if !Self::configure_global_object(this, global_proxy_template) {
                return;
            }
            WasmJs::prepare_for_snapshot(isolate);
            if (*V8_FLAGS.p()).profile_deserialization.to_bool() {
                let ms = TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
                print_f(c"[Initializing context from scratch took %0.3f ms]\n".as_ptr(), rt::va!(ms));
            }
        }
        NativeContext::set_microtask_queue(
            Self::native_context(this).arrow().arrow().arrow(),
            IsolateForPointerCompression::new(isolate),
            if !microtask_queue.is_null() {
                microtask_queue as *mut microtask_queue::MicrotaskQueue
            } else {
                Isolate::default_microtask_queue(isolate)
            },
        );
        // Install experimental natives. Do not include them into the
        // snapshot as we should be able to turn them off at runtime. Re-installing
        // them after they have already been deserialized would also fail.
        if !Isolate::serializer_enabled(isolate) {
            Self::initialize_experimental_global(this);
            // Store String.prototype's map again in case it has been changed by
            // experimental natives.
            let string_function = DirectHandle::<JSFunction>::with_object(
                Context::string_function(Self::native_context(this).arrow().arrow().arrow() as *const Context),
                isolate,
            );
            let string_function_prototype =
                cast::<TaggedJSPrototype, Tagged<JSObject>, JSObject, Union<JSReceiver, Null>>(Map::prototype(
                    JSFunction::initial_map(string_function.arrow().arrow().arrow()).arrow(),
                ));
            Context::set_string_function_prototype_map(
                Self::native_context(this).arrow().arrow().arrow() as *mut Context,
                HeapObject::map(string_function_prototype.arrow() as *const HeapObject),
            );
        }
        if (*V8_FLAGS.p()).disallow_code_generation_from_strings.to_bool() {
            Context::set_allow_code_gen_from_strings(
                Self::native_context(this).arrow().arrow().arrow() as *mut Context,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base),
            );
        }
        // We created new functions, which may require debug instrumentation.
        if Debug::is_active(Isolate::debug(isolate)) {
            Debug::install_debug_break_trampoline(Isolate::debug(isolate));
        }
        NativeContext::reset_errors_thrown(Self::native_context(this).arrow().arrow().arrow());
        (*this).result = Self::native_context(this);
    }

    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        maybe_global_proxy: MaybeDirectHandle<JSGlobalProxy>,
        global_proxy_template: Local<ObjectTemplate>,
    ) {
        (*this).isolate = isolate;
        (*this).result = DirectHandle::<NativeContext>::new();
        (*this).native_context = DirectHandle::<NativeContext>::new();
        (*this).global_proxy = DirectHandle::<JSGlobalProxy>::new();
        (*this).restricted_properties_thrower = DirectHandle::<JSFunction>::new();
        (*this).active = BootstrapperActive::new(Isolate::bootstrapper(isolate));
        (*this).result = DirectHandle::<NativeContext>::new();
        (*this).global_proxy = DirectHandle::<JSGlobalProxy>::new();
        // Before creating the roots we must save the context and restore it
        // on all function exits.
        rt::object!(saved_context = SaveContext::construct(isolate));
        let proxy_size =
            JSGlobalProxy::size_with_embedder_fields(ObjectTemplate::internal_field_count(
                Local::<ObjectTemplate>::arrow(&raw const global_proxy_template),
            ));
        let mut global_proxy = DirectHandle::<JSGlobalProxy>::new();
        if !maybe_global_proxy.to_handle(&raw mut global_proxy) {
            global_proxy = DirectHandle::<JSGlobalProxy>::from_handle(Factory::new_uninitialized_js_global_proxy(
                Self::factory(this),
                proxy_size,
            ));
        }
        // Create a remote object as the global object.
        let global_proxy_data =
            Utils::open_direct_handle_object_template(Local::<ObjectTemplate>::deref(&raw const global_proxy_template));
        let global_constructor = DirectHandle::<FunctionTemplateInfo>::with_object(
            cast::<
                TaggedFunctionTemplateInfoUndefined,
                Tagged<FunctionTemplateInfo>,
                FunctionTemplateInfo,
                Union<FunctionTemplateInfo, Undefined>,
            >(ObjectTemplateInfo::constructor(global_proxy_data.arrow().arrow().arrow())),
            isolate,
        );
        let global_object_template = DirectHandle::<ObjectTemplateInfo>::with_object(
            cast::<
                TaggedUndefinedUnionObjectTemplateInfo,
                Tagged<ObjectTemplateInfo>,
                ObjectTemplateInfo,
                Union<Undefined, ObjectTemplateInfo>,
            >(FunctionTemplateInfo::get_prototype_template(global_constructor.arrow().arrow().arrow())),
            isolate,
        );
        let global_object = DirectHandle::<JSObject>::from_handle(
            ApiNatives::instantiate_remote_object(global_object_template).to_handle_checked(),
        );
        // (Re)initialize the global proxy object and configure its hidden prototype
        // chain on a contextless map.
        JSGlobalProxy::migrate_to_contextless_map(
            isolate,
            global_proxy,
            DirectHandleNullJSPrototype::from_direct_handle_js_object(global_object),
            DirectHandleNullFunctionTemplateInfo::from_direct_handle_function_template_info(global_constructor),
            c"GenesisReinitializeGlobal".as_ptr(),
        );
        (*this).global_proxy = global_proxy;
    }
}

impl Bootstrapper {
    // Support for thread preemption.

    /// Support for thread preemption.
    /// Reserve space for statics needing saving and restoring.
    pub unsafe fn archive_space_per_thread() -> i32 { size_of::<i32>() as i32 }

    /// Archive statics that are thread-local.
    pub unsafe fn archive_state(this: *mut Self, to: *mut i8) -> *mut i8 {
        *(to as *mut i32) = (*this).nesting;
        (*this).nesting = 0;
        to.add(size_of::<i32>())
    }

    /// Restore statics that are thread-local.
    pub unsafe fn restore_state(this: *mut Self, from: *mut i8) -> *mut i8 {
        (*this).nesting = *(from as *mut i32);
        from.add(size_of::<i32>())
    }

    /// Called when the top-level V8 mutex is destroyed.
    pub unsafe fn free_thread_resources(this: *mut Self) {}
}
