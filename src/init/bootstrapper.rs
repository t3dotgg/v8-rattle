// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/bootstrapper.cc, src/init/bootstrapper.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::imports::strcmp;
use crate::include::v8_primitive;
use crate::include::v8_context::{ContextScope, ExtensionConfiguration};
use crate::include::v8_extension::Extension;
use crate::include::v8_function_callback::PropertyCallbackInfo;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::just;
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_promise::Promise;
use crate::include::v8_script::{CompilationDetails, ScriptCompiler};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::src::api::api::{RegisteredExtension, Utils, register_extension};
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::ieee754;
use crate::src::base::hashmap::{
    DefaultAllocationPolicy, HashMap, TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy,
};
use crate::src::base::ieee754::{exp, log10, log2};
use crate::src::base::logging::{check, check_eq, check_eq_2, check_ne, unreachable, v8_fatal};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::AdaptArguments;
use crate::src::base::vector::one_byte_vector_with_length;
use crate::src::builtins::accessors::Accessors;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::compiler::Compiler;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::globals::{
    ACQUIRE_LOAD, ADAPT, AllocationHint, AllocationType, ConcurrencyMode, DONT_ADAPT, EMBEDDER_DATA_SLOT_SIZE,
    LanguageMode, MAX_SAFE_INTEGER, MIN_SAFE_INTEGER, MinimumCapacity, MutableMode, NativesFlag, NewJSObjectType,
    RELEASE_STORE, ScriptEventType, ShouldThrow, TAGGED_SIZE, WhereToStart,
};
use crate::src::copies::lib::memory::{
    make_unique_cpu_trace_mark_extension, make_unique_externalize_string_extension, make_unique_gc_extension,
    make_unique_statistics_extension, make_unique_trigger_failure_extension,
};
use crate::src::execution::execution::Execution;
use crate::src::execution::interrupts_scope::PostponeInterruptsScope;
use crate::src::execution::isolate::{EnableRoAllocationForSnapshotScope, Isolate, SaveAndSwitchContext, SaveContext};
use crate::src::execution::messages::{ErrorUtils, ToStringMessageSource};
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleFunctionTemplateInfo, DirectHandleJSReceiverNull, DirectHandleString, Handle,
    HandleScope, Handle_2, direct_handle_tagged,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::{Factory, FunctionMode, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::json::json_parser::JsonMapCache;
use crate::src::logging::log::log;
use crate::src::logging::tracing_flags::TracingFlags;
use crate::src::numbers::math_random::MathRandom;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::arguments::{JSSloppyArgumentsObject, JSStrictArgumentsObject};
use crate::src::objects::casting::cast;
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::{Context, ContextField, NativeContext, ScriptContextTable};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    BaseNameDictionary, GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape,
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
use crate::src::objects::hole::Hole;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::internal_index::InternalIndex;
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
use crate::src::objects::oddball::{Null, Undefined};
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
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::{Script, ScriptType};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqOneByteString, String};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedObject, TaggedUnion, TaggedUnionMapJSReceiver, make_weak,
};
use crate::src::objects::templates::{FunctionTemplateInfo, ObjectTemplateInfo, TemplateInfo};
use crate::src::objects::union::{JSAny, JSPrototype, Union, Union3};
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::snapshot::serializer_deserializer::DeserializeEmbedderFieldsCallback;
use crate::src::snapshot::snapshot::{Snapshot, SnapshotCreatorImpl};
use crate::src::utils::utils::{compute_pointer_hash, printf};
use crate::src::wasm::wasm_js::WasmJs;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::builtins::builtins::Builtins, src::heap::factory::is_function_mode_with_prototype,
    src::objects::elements_kind::get_initial_fast_elements_kind, src::objects::heap_object::is_cell,
    src::objects::heap_object::is_name, src::objects::instance_type::is_js_function_with_prototype,
};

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
    pub unsafe fn new(type_: ScriptType) -> Self { Self { type_, cache: Tagged::new() } }
}

/// The Boostrapper is the public interface for creating a JavaScript global
/// context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bootstrapper {
    pub isolate: Ptr<Isolate>,
    pub nesting: i32,
    pub extensions_cache: SourceCodeCache,
}

impl Bootstrapper {
    /// Used for testing context deserialization. No code runs in the generated
    /// context. It only needs to pass heap verification.
    #[inline]
    pub unsafe fn create_environment_for_testing(&self) -> DirectHandle<NativeContext> {
        let no_global_proxy = MaybeDirectHandle::<JSGlobalProxy>::new();
        let no_global_object_template = Local::<ObjectTemplate>::new();
        let mut no_extensions = ExtensionConfiguration::new();
        let no_callback = DeserializeEmbedderFieldsCallback::new(
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let no_microtask_queue: Ptr<MicrotaskQueue> = Ptr::null();
        self.create_environment(
            no_global_proxy,
            no_global_object_template,
            no_extensions.p(),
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
    pub unsafe fn is_active(&self) -> bool { self.nesting != 0 }

    pub unsafe fn is_active_raw(p0: *const Self) -> bool { (*p0).is_active() }

    #[inline]
    pub unsafe fn extensions_cache(&self) -> Ptr<SourceCodeCache> { self.extensions_cache.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BootstrapperActive {
    pub bootstrapper: Ptr<Bootstrapper>,
}

impl BootstrapperActive {
    #[inline]
    pub unsafe fn new(bootstrapper: Ptr<Bootstrapper>) -> Self {
        let this = Self { bootstrapper };
        this.bootstrapper.m().nesting = this.bootstrapper.nesting.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.bootstrapper.m().nesting = self.bootstrapper.nesting.wrapping_sub(1); }
}

impl rt::Destroy for BootstrapperActive {
    #[inline(always)]
    unsafe fn destroy(this: *mut BootstrapperActive) { BootstrapperActive::destroy(&*this) }
}

impl SourceCodeCache {
    pub unsafe fn initialize(&self, isolate: Ptr<Isolate>, create_heap_objects: bool) {
        self.m().cache = if create_heap_objects {
            Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).empty_fixed_array())
        } else {
            <Tagged<FixedArray>>::new()
        };
    }

    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        v.dyn_visit_root_pointer(Root::Extensions, Ptr::null(), FullObjectSlot::with_object(self.cache.base.base.p()));
    }

    pub unsafe fn lookup(
        &self,
        isolate: Ptr<Isolate>,
        name: string_view,
        handle: Ptr<DirectHandle<SharedFunctionInfo>>,
    ) -> bool {
        let cache_len = *Ptr::to(&mut self.cache.ulength()).value_move();
        let mut i: u32 = 0;
        while i < cache_len {
            let str_ = cast::<SeqOneByteString, Object, _, Tagged<SeqOneByteString>>(self.cache.get(i));
            if str_.is_one_byte_equal_to(name) {
                *handle.m() = direct_handle_tagged(
                    cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(self.cache.get(i + 1)),
                    isolate,
                );
                return true;
            }
            i = i.wrapping_add(2);
        }
        false
    }

    pub unsafe fn add(&self, isolate: Ptr<Isolate>, name: string_view, shared: DirectHandle<SharedFunctionInfo>) {
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let length = *Ptr::to(&mut self.cache.ulength()).value_move();
        let new_array = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
            length.wrapping_add(2),
            AllocationType::Old,
            AllocationHint::new(),
        ));
        <TaggedArrayBase<FixedArray, Object>>::copy_elements(
            isolate,
            new_array.deref(),
            0,
            self.cache,
            0,
            length,
            DEFAULT_MODE,
        );
        self.m().cache = new_array.deref();
        let str_ = <DirectHandle<String>>::from_handle(
            factory
                .new_string_from_one_byte(one_byte_vector_with_length(name.data(), name.size()), AllocationType::Old)
                .to_handle_checked(),
        );
        // DCHECK(!str.is_null());
        self.cache.set_value(length, TaggedObject::from_tagged_impl(str_.deref().base.base), DEFAULT_MODE);
        self.cache.set_value(
            length.wrapping_add(1),
            TaggedObject::from_tagged_impl(shared.deref().base.base),
            DEFAULT_MODE,
        );
        cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()).set_type(self.type_);
    }
}

impl Bootstrapper {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().nesting = 0;
        self.m().extensions_cache = SourceCodeCache::new(ScriptType::Extension);
    }

    /// Requires: Heap::set_up has been called.
    pub unsafe fn initialize(&self, create_heap_objects: bool) {
        self.extensions_cache.initialize(self.isolate, create_heap_objects);
    }
}

pub unsafe fn gc_function_name() -> Ptr<i8> {
    let flag_given = !V8_FLAGS.expose_gc_as.to_value().is_null() && rt::strlen(V8_FLAGS.expose_gc_as.to_value()) != 0;
    if flag_given { V8_FLAGS.expose_gc_as.to_value() } else { c"gc".p() }
}

pub unsafe fn is_valid_cpu_trace_mark_function_name() -> bool {
    !V8_FLAGS.expose_cputracemark_as.to_value().is_null() && rt::strlen(V8_FLAGS.expose_cputracemark_as.to_value()) != 0
}

impl Bootstrapper {
    pub unsafe fn initialize_once_per_process() {
        register_extension(unique_ptr::<Extension, default_delete<Extension>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_gc_extension(gc_function_name())).0,
        )));
        register_extension(unique_ptr::<Extension, default_delete<Extension>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_externalize_string_extension()).0,
        )));
        register_extension(unique_ptr::<Extension, default_delete<Extension>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_statistics_extension()).0,
        )));
        register_extension(unique_ptr::<Extension, default_delete<Extension>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_trigger_failure_extension()).0,
        )));
        if is_valid_cpu_trace_mark_function_name() {
            register_extension(unique_ptr::<Extension, default_delete<Extension>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_cpu_trace_mark_extension(V8_FLAGS.expose_cputracemark_as.to_value())).0,
            )));
        }
    }

    pub unsafe fn tear_down(&self) {
        self.extensions_cache.initialize(self.isolate, false); // Yes, symmetrical
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Genesis {
    pub isolate: Ptr<Isolate>,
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
    pub map: HashMap,
}

impl rt::Destroy for ExtensionStates {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExtensionStates) { ExtensionStates::destroy(&*this) }
}

impl Genesis {
    #[inline]
    pub unsafe fn destroy(&self) { self.active.destroy(); }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn factory(&self) -> Ptr<Factory> { self.isolate.factory() }

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.isolate.heap_mut() }

    #[inline]
    pub unsafe fn result(&self) -> DirectHandle<NativeContext> { self.result }

    #[inline]
    pub unsafe fn global_proxy(&self) -> DirectHandle<JSGlobalProxy> { self.global_proxy }

    #[inline]
    pub unsafe fn native_context(&self) -> DirectHandle<NativeContext> { self.native_context }
}

impl ExtensionTraversalState {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::INSTALLED as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ExtensionStates {
    #[inline]
    pub unsafe fn destroy(&self) { self.map.destroy(); }
}

impl rt::Destroy for Genesis {
    #[inline(always)]
    unsafe fn destroy(this: *mut Genesis) { Genesis::destroy(&*this) }
}

impl Bootstrapper {
    /// Traverses the pointers for memory management.
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        self.extensions_cache.iterate(v);
        v.dyn_synchronize(SyncTag::Extensions);
    }

    /// Creates a JavaScript Global Context with initial object graph.
    /// The returned value is a global handle casted to V8Environment*.
    pub unsafe fn create_environment(
        &self,
        maybe_global_proxy: MaybeDirectHandle<JSGlobalProxy>,
        global_proxy_template: Local<ObjectTemplate>,
        extensions: Ptr<ExtensionConfiguration>,
        context_snapshot_index: usize,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
        microtask_queue: Ptr<MicrotaskQueue>,
    ) -> DirectHandle<NativeContext> {
        rt::scoped!(HandleScope, scope = HandleScope::new(self.isolate));
        let env: DirectHandle<NativeContext>;
        {
            rt::object!(
                genesis = Genesis::construct_with_context_snapshot_index(
                    self.isolate,
                    maybe_global_proxy,
                    global_proxy_template,
                    context_snapshot_index,
                    embedder_fields_deserializer,
                    microtask_queue
                )
            );
            env = genesis.result();
            if env.is_null() || !self.install_extensions(env, extensions) {
                return DirectHandle::new();
            }
        }
        self.log_all_maps();
        self.isolate.heap_mut().notify_bootstrap_complete();
        scope.close_and_escape_direct_handle::<_, _, Tagged<NativeContext>>(env)
    }

    pub unsafe fn new_remote_context(
        &self,
        maybe_global_proxy: MaybeDirectHandle<JSGlobalProxy>,
        global_proxy_template: Local<ObjectTemplate>,
    ) -> DirectHandle<JSGlobalProxy> {
        rt::scoped!(HandleScope, scope = HandleScope::new(self.isolate));
        let global_proxy: DirectHandle<JSGlobalProxy>;
        {
            rt::object!(genesis = Genesis::construct(self.isolate, maybe_global_proxy, global_proxy_template));
            global_proxy = genesis.global_proxy();
            if global_proxy.is_null() {
                return DirectHandle::new();
            }
        }
        self.log_all_maps();
        scope.close_and_escape_direct_handle::<_, _, Tagged<JSGlobalProxy>>(global_proxy)
    }

    /// Log newly created Map objects if no snapshot was used.
    pub unsafe fn log_all_maps(&self) {
        if !V8_FLAGS.log_maps.to_value() || self.isolate.initialized_from_snapshot() {
            return;
        }
        // Log all created Map objects that are on the heap. For snapshots the Map
        // logging happens during deserialization in order to avoid printing Maps
        // multiple times during partial deserialization.
        log!(self.isolate, log_all_maps());
    }
}

pub unsafe fn create_shared_function_info_for_builtin(
    isolate: Ptr<Isolate>,
    name: DirectHandle<String>,
    builtin: Builtin,
    len: i32,
    adapt: AdaptArguments,
) -> DirectHandle<SharedFunctionInfo> {
    let info = <DirectHandle<SharedFunctionInfo>>::from_handle(isolate.factory().new_shared_function_info_for_builtin(
        MaybeDirectHandle::from_direct_handle(name),
        builtin,
        len,
        adapt,
        FunctionKind::NormalFunction,
    ));
    info.set_language_mode(LanguageMode::Strict);
    info
}

#[inline(never)]
pub unsafe fn create_function_for_builtin(
    isolate: Ptr<Isolate>,
    name: DirectHandle<String>,
    map: DirectHandle<Map>,
    builtin: Builtin,
    len: i32,
    adapt: AdaptArguments,
) -> DirectHandle<JSFunction> {
    let context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
    // DCHECK(IsFunctionMapOrSpecialBuiltin(map, builtin, context));
    let info = create_shared_function_info_for_builtin(isolate, name, builtin, len, adapt);
    rt::local!(
        t = JSFunctionBuilder::construct(isolate, info, DirectHandle::from_direct_handle_native_context(context))
    );
    DirectHandle::from_handle(t.set_map(map).build())
}

#[inline(never)]
pub unsafe fn create_function_for_builtin_with_prototype(
    isolate: Ptr<Isolate>,
    name: DirectHandle<String>,
    builtin: Builtin,
    mut prototype: DirectHandleJSReceiverNull,
    type_: InstanceType,
    instance_size: i32,
    inobject_properties: i32,
    prototype_mutability: MutableMode,
    len: i32,
    adapt: AdaptArguments,
) -> DirectHandle<JSFunction> {
    let factory = isolate.factory();
    let context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
    let map = <DirectHandle<Map>>::from_handle(if matches!(prototype_mutability, MutableMode::MUTABLE) {
        isolate.function_map()
    } else {
        isolate.function_with_readonly_prototype_map()
    });
    // DCHECK(IsFunctionMapOrSpecialBuiltin(map, builtin, context));
    let info = create_shared_function_info_for_builtin(isolate, name, builtin, len, adapt);
    info.set_expected_nof_properties(inobject_properties as u8);
    let result: DirectHandle<JSFunction> = {
        rt::local!(
            t = JSFunctionBuilder::construct(isolate, info, DirectHandle::from_direct_handle_native_context(context))
        );
        <DirectHandle<JSFunction>>::from_handle(t.set_map(map).build())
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
    let initial_map = <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
        type_,
        instance_size,
        elements_kind,
        inobject_properties,
        AllocationType::Map,
    ));
    initial_map.set_constructor(
        TaggedObject::from_tagged_impl(result.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // TODO(littledan): Why do we have this is_generator test when
    // new_function_prototype already handles finding an appropriately
    // shared prototype?
    if !is_resumable_function(info.kind()) && is_the_hole_tagged(prototype.deref_2().base) {
        prototype = DirectHandleJSReceiverNull::from_direct_handle_js_object(factory.new_function_prototype(result));
    }
    JSFunction::set_initial_map(
        isolate,
        result,
        initial_map,
        cast::<JSPrototype, Union3<JSReceiver, Null, Hole>, _, _>(prototype),
    );
    result
}

#[inline(never)]
pub unsafe fn create_function_for_builtin_without_prototype(
    isolate: Ptr<Isolate>,
    name: DirectHandle<String>,
    builtin: Builtin,
    len: i32,
    adapt: AdaptArguments,
) -> Handle_2<JSFunction> {
    let context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
    let map = <DirectHandle<Map>>::from_handle(isolate.function_without_prototype_map());
    // DCHECK(IsFunctionMapOrSpecialBuiltin(map, builtin, context));
    let info = create_shared_function_info_for_builtin(isolate, name, builtin, len, adapt);
    rt::local!(
        t = JSFunctionBuilder::construct(isolate, info, DirectHandle::from_direct_handle_native_context(context))
    );
    t.set_map(map).build()
}

#[inline(never)]
pub unsafe fn create_function(
    isolate: Ptr<Isolate>,
    name: DirectHandle<String>,
    type_: InstanceType,
    instance_size: i32,
    inobject_properties: i32,
    prototype: DirectHandleJSReceiverNull,
    builtin: Builtin,
    len: i32,
    adapt: AdaptArguments,
) -> DirectHandle<JSFunction> {
    rt::dcheck!(Builtins::HasJSLinkage(builtin));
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
        DirectHandle::from_direct_handle_js_any(direct_handle_tagged(result.prototype(), isolate)),
        WhereToStart::StartAtReceiver,
        isolate,
    );
    // Make the resulting JSFunction object fast.
    JSObject::make_prototypes_fast(
        DirectHandle::from_direct_handle_js_function(result),
        WhereToStart::StartAtReceiver,
        isolate,
    );
    result.shared().set_native(true);
    result
}

#[inline(never)]
pub unsafe fn create_function_str(
    isolate: Ptr<Isolate>,
    name: Ptr<i8>,
    type_: InstanceType,
    instance_size: i32,
    inobject_properties: i32,
    prototype: DirectHandleJSReceiverNull,
    builtin: Builtin,
    len: i32,
    adapt: AdaptArguments,
) -> DirectHandle<JSFunction> {
    create_function(
        isolate,
        DirectHandle::from_handle(isolate.factory().internalize_utf8_string(string_view::from_value(name))),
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
    isolate: Ptr<Isolate>,
    target: DirectHandle<JSObject>,
    name: DirectHandle<String>,
    type_: InstanceType,
    instance_size: i32,
    inobject_properties: i32,
    prototype: DirectHandleJSReceiverNull,
    call: Builtin,
    len: i32,
    adapt: AdaptArguments,
) -> DirectHandle<JSFunction> {
    rt::dcheck!(Builtins::HasJSLinkage(call));
    let function =
        create_function(isolate, name, type_, instance_size, inobject_properties, prototype, call, len, adapt);
    JSObject::add_property(
        isolate,
        target,
        DirectHandle::from_direct_handle(name),
        DirectHandle::from_direct_handle_js_function(function),
        DONT_ENUM,
    );
    function
}

#[inline(never)]
pub unsafe fn install_function_str(
    isolate: Ptr<Isolate>,
    target: DirectHandle<JSObject>,
    name: Ptr<i8>,
    type_: InstanceType,
    instance_size: i32,
    inobject_properties: i32,
    prototype: DirectHandleJSReceiverNull,
    call: Builtin,
    len: i32,
    adapt: AdaptArguments,
) -> DirectHandle<JSFunction> {
    install_function(
        isolate,
        target,
        DirectHandle::from_handle(isolate.factory().internalize_utf8_string(string_view::from_value(name))),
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
    isolate: Ptr<Isolate>,
    constructor: DirectHandle<JSFunction>,
    constructor_type: InstanceType,
) {
    rt::dcheck!(is_js_function_with_prototype(constructor_type));
    rt::dcheck!(constructor_type != instance_types::JS_FUNCTION_TYPE);
    let map = constructor.map();
    // Check we don't accidentally change one of the existing maps.
    // DCHECK_NE(map, *isolate->function_map());
    // DCHECK_NE(map, *isolate->function_with_readonly_prototype_map());
    // Constructor function map is always a root map, and thus we don't have to
    // deal with updating the whole transition tree.
    // DCHECK(IsUndefined(map->get_back_pointer()));
    // DCHECK_EQ(JS_FUNCTION_TYPE, map->instance_type());
    map.set_instance_type(constructor_type);
}

#[inline(never)]
pub unsafe fn simple_create_function(
    isolate: Ptr<Isolate>,
    mut name: DirectHandle<String>,
    call: Builtin,
    len: i32,
    adapt: AdaptArguments,
) -> Handle_2<JSFunction> {
    rt::dcheck!(Builtins::HasJSLinkage(call));
    name = String::flatten_isolate_string_direct_handle(isolate, name, AllocationType::Old);
    let fun = create_function_for_builtin_without_prototype(isolate, name, call, len, adapt);
    // Make the resulting JSFunction object fast.
    JSObject::make_prototypes_fast(DirectHandle::from_handle_js_function(fun), WhereToStart::StartAtReceiver, isolate);
    fun.shared().set_native(true);
    fun
}

#[inline(never)]
pub unsafe fn install_function_with_builtin_id(
    isolate: Ptr<Isolate>,
    base: DirectHandle<JSObject>,
    name: Ptr<i8>,
    call: Builtin,
    len: i32,
    adapt: AdaptArguments,
) -> Handle_2<JSFunction> {
    let internalized_name =
        <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::from_value(name)));
    let fun = simple_create_function(isolate, internalized_name, call, len, adapt);
    JSObject::add_property(
        isolate,
        base,
        DirectHandle::from_direct_handle(internalized_name),
        DirectHandle::from_handle_js_function(fun),
        DONT_ENUM,
    );
    fun
}

#[inline(never)]
pub unsafe fn install_function_at_symbol(
    isolate: Ptr<Isolate>,
    base: DirectHandle<JSObject>,
    symbol: DirectHandle<Symbol>,
    symbol_string: Ptr<i8>,
    call: Builtin,
    len: i32,
    adapt: AdaptArguments,
    attrs: PropertyAttributes,
) -> Handle_2<JSFunction> {
    let internalized_symbol = <DirectHandle<String>>::from_handle(
        isolate.factory().internalize_utf8_string(string_view::from_value(symbol_string)),
    );
    let fun = simple_create_function(isolate, internalized_symbol, call, len, adapt);
    JSObject::add_property(
        isolate,
        base,
        DirectHandle::from_direct_handle_symbol(symbol),
        DirectHandle::from_handle_js_function(fun),
        attrs,
    );
    fun
}

#[inline(never)]
pub unsafe fn simple_install_getter_setter(
    isolate: Ptr<Isolate>,
    base: DirectHandle<JSObject>,
    name: DirectHandle<Name>,
    call_getter: Builtin,
    call_setter: Builtin,
) {
    let getter_name = Name::to_function_name_with_prefix(
        isolate,
        name,
        DirectHandle::from_handle_internalized_string(isolate.factory().get_string()),
    )
    .to_handle_checked();
    let getter =
        <DirectHandle<JSFunction>>::from_handle(simple_create_function(isolate, getter_name, call_getter, 0, ADAPT));
    let setter_name = Name::to_function_name_with_prefix(
        isolate,
        name,
        DirectHandle::from_handle_internalized_string(isolate.factory().set_string_2()),
    )
    .to_handle_checked();
    let setter =
        <DirectHandle<JSFunction>>::from_handle(simple_create_function(isolate, setter_name, call_setter, 1, ADAPT));
    JSObject::define_own_accessor_ignore_attributes_js_object(
        base,
        name,
        DirectHandle::from_direct_handle_js_function(getter),
        DirectHandle::from_direct_handle_js_function(setter),
        DONT_ENUM,
    )
    .check();
}

pub unsafe fn simple_install_getter_setter_str(
    isolate: Ptr<Isolate>,
    base: DirectHandle<JSObject>,
    name: Ptr<i8>,
    call_getter: Builtin,
    call_setter: Builtin,
) {
    simple_install_getter_setter(
        isolate,
        base,
        DirectHandle::from_handle_string(isolate.factory().internalize_utf8_string(string_view::from_value(name))),
        call_getter,
        call_setter,
    );
}

#[inline(never)]
pub unsafe fn simple_install_getter_name(
    isolate: Ptr<Isolate>,
    base: DirectHandle<JSObject>,
    name: DirectHandle<Name>,
    property_name: DirectHandle<Name>,
    call: Builtin,
    adapt: AdaptArguments,
) -> Handle_2<JSFunction> {
    let getter_name = Name::to_function_name_with_prefix(
        isolate,
        name,
        DirectHandle::from_handle_internalized_string(isolate.factory().get_string()),
    )
    .to_handle_checked();
    let getter = simple_create_function(isolate, getter_name, call, 0, adapt);
    let setter = DirectHandle::<Object, Handle<Object>>::from_handle_undefined(isolate.factory().undefined_value());
    JSObject::define_own_accessor_ignore_attributes_js_object(
        base,
        property_name,
        DirectHandle::from_handle_js_function(getter),
        setter,
        DONT_ENUM,
    )
    .check();
    getter
}

#[inline(never)]
pub unsafe fn simple_install_getter(
    isolate: Ptr<Isolate>,
    base: DirectHandle<JSObject>,
    name: DirectHandle<Name>,
    call: Builtin,
    adapt: AdaptArguments,
) -> Handle_2<JSFunction> {
    simple_install_getter_name(isolate, base, name, name, call, adapt)
}

#[inline(never)]
pub unsafe fn install_constant(
    isolate: Ptr<Isolate>,
    holder: DirectHandle<JSObject>,
    name: Ptr<i8>,
    value: DirectHandle<Object, Handle<Object>>,
) {
    JSObject::add_property(
        isolate,
        holder,
        DirectHandle::from_handle_string(isolate.factory().internalize_utf8_string(string_view::from_value(name))),
        value,
        DONT_DELETE | DONT_ENUM | READ_ONLY,
    );
}

#[inline(never)]
pub unsafe fn install_true_valued_property(isolate: Ptr<Isolate>, holder: DirectHandle<JSObject>, name: Ptr<i8>) {
    JSObject::add_property(
        isolate,
        holder,
        DirectHandle::from_handle_string(isolate.factory().internalize_utf8_string(string_view::from_value(name))),
        DirectHandle::from_handle_true(isolate.factory().true_value()),
        NONE,
    );
}

#[inline(never)]
pub unsafe fn install_species_getter(isolate: Ptr<Isolate>, constructor: DirectHandle<JSFunction>) {
    let factory = isolate.factory();
    // TODO(adamk): We should be able to share a SharedFunctionInfo
    // between all these JSFunctions.
    simple_install_getter_name(
        isolate,
        DirectHandle::from_direct_handle_js_function(constructor),
        DirectHandle::from_handle_internalized_string(factory.symbol_species_string_2()),
        DirectHandle::from_handle_symbol(factory.species_symbol()),
        builtin::ReturnReceiver,
        ADAPT,
    );
}

#[inline(never)]
pub unsafe fn install_to_string_tag(
    isolate: Ptr<Isolate>,
    holder: DirectHandle<JSObject>,
    value: DirectHandle<String>,
) {
    JSObject::add_property(
        isolate,
        holder,
        DirectHandle::from_handle_symbol(isolate.factory().to_string_tag_symbol()),
        DirectHandle::from_direct_handle(value),
        DONT_ENUM | READ_ONLY,
    );
}

pub unsafe fn install_to_string_tag_str(isolate: Ptr<Isolate>, holder: DirectHandle<JSObject>, value: Ptr<i8>) {
    install_to_string_tag(
        isolate,
        holder,
        DirectHandle::from_handle(isolate.factory().internalize_utf8_string(string_view::from_value(value))),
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
    isolate: Ptr<Isolate>,
    properties: Ptr<array<DirectHandle<Name>, N>>,
) -> DirectHandle<Map> {
    let factory = isolate.factory();
    let native_context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
    let mut map = <DirectHandle<Map>>::from_handle(factory.object_literal_map_from_cache(native_context, M));
    for name in rt::values(properties.begin().__i, properties.end().__i) {
        map = <DirectHandle<Map>>::from_handle(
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
    pub unsafe fn create_empty_function(&self) -> DirectHandle<JSFunction> {
        // Allocate the function map first and then patch the prototype later.
        let empty_function_map =
            self.factory().create_function_map(FunctionMode::FUNCTION_WITHOUT_PROTOTYPE, MaybeDirectHandle::new());
        empty_function_map.set_is_prototype_map(true);
        // DCHECK(!empty_function_map->is_dictionary_map());
        // Allocate the empty function as the prototype for function according to
        // https://tc39.es/ecma262/#sec-properties-of-the-function-prototype-object
        let empty_function = create_function_for_builtin(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(self.factory().empty_string()),
            empty_function_map,
            builtin::EmptyFunction,
            0,
            DONT_ADAPT,
        );
        empty_function_map.set_constructor(
            TaggedObject::from_tagged_impl(empty_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.native_context().set_empty_function(empty_function.deref());
        // --- E m p t y ---
        let source = <DirectHandle<String>>::from_handle_internalized_string(
            FactoryBase::<Factory>::internalize_string(&*self.factory(), string_view::of(c"() {}")),
        );
        let script = <DirectHandle<Script>>::from_handle(
            self.factory().new_script(DirectHandleString::from_direct_handle(source), ScriptEventType::Create),
        );
        script.set_type(ScriptType::Native);
        let infos =
            <DirectHandle<WeakFixedArray>>::from_handle(self.factory().new_weak_fixed_array(2, AllocationType::Young));
        script.set_infos(infos.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let roots = ReadOnlyRoots::from_isolate(self.isolate());
        let sfi = empty_function.shared();
        sfi.set_raw_scope_info(
            Tagged::from_tagged_read_only(roots.empty_function_scope_info()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        sfi.set_script_isolate_for_sandbox(
            IsolateForSandbox::from_isolate(self.isolate()),
            roots,
            script.deref().base,
            1,
            true,
        );
        sfi.update_function_map_index();
        empty_function
    }

    /// Returns the %ThrowTypeError% intrinsic function.
    /// See https://tc39.es/ecma262/#sec-%throwtypeerror% for details.
    pub unsafe fn get_throw_type_error_intrinsic(&self) -> DirectHandle<JSFunction> {
        if !self.restricted_properties_thrower.is_null() {
            return self.restricted_properties_thrower;
        }
        let name = <DirectHandle<String>>::from_handle_internalized_string(self.factory().empty_string());
        let function = <DirectHandle<JSFunction>>::from_handle(create_function_for_builtin_without_prototype(
            self.isolate(),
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
            DirectHandle::from_direct_handle_js_function(function),
            DirectHandle::from_handle_internalized_string(self.factory().name_string()),
            DirectHandle::from_handle_internalized_string(self.factory().empty_string()),
            DONT_ENUM | DONT_DELETE | READ_ONLY,
        )
        .assert();
        // length needs to be non configurable.
        let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_uint(function.length()).base),
            self.isolate(),
        );
        JSObject::set_own_property_ignore_attributes(
            DirectHandle::from_direct_handle_js_function(function),
            DirectHandle::from_handle_internalized_string(self.factory().length_string()),
            value,
            DONT_ENUM | DONT_DELETE | READ_ONLY,
        )
        .assert();
        // DCHECK(false);
        JSObject::prevent_extensions(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(function),
            ShouldThrow::ThrowOnError,
        )
        .is_nothing();
        JSObject::migrate_slow_to_fast(DirectHandle::from_direct_handle_js_function(function), 0, c"Bootstrapping".p());
        self.m().restricted_properties_thrower = function;
        function
    }

    pub unsafe fn create_function_maps(&self, empty: DirectHandle<JSFunction>) {
        let factory = self.isolate.factory();
        //
        // Allocate maps for functions without prototype.
        //
        let mut map = factory.create_function_map(
            FunctionMode::FUNCTION_WITHOUT_PROTOTYPE,
            MaybeDirectHandle::from_direct_handle(empty),
        );
        self.native_context().set_function_without_prototype_map(map.deref());
        map = factory.create_function_map(FunctionMode::METHOD_WITH_NAME, MaybeDirectHandle::from_direct_handle(empty));
        self.native_context().set_method_with_name_map(map.deref());
        //
        // Allocate maps for functions with writable prototype.
        //
        map = factory.create_function_map(
            FunctionMode::FUNCTION_WITH_WRITEABLE_PROTOTYPE,
            MaybeDirectHandle::from_direct_handle(empty),
        );
        self.native_context().set_function_map(map.deref());
        map = factory.create_function_map(
            FunctionMode::FUNCTION_WITH_NAME_AND_WRITEABLE_PROTOTYPE,
            MaybeDirectHandle::from_direct_handle(empty),
        );
        self.native_context().set_function_with_name_map(map.deref());
        //
        // Allocate maps for functions with readonly prototype.
        //
        map = factory.create_function_map(
            FunctionMode::FUNCTION_WITH_READONLY_PROTOTYPE,
            MaybeDirectHandle::from_direct_handle(empty),
        );
        self.native_context().set_function_with_readonly_prototype_map(map.deref());
        //
        // Allocate map for class functions.
        //
        map = factory.create_class_function_map(empty);
        self.native_context().set_class_function_map(map.deref());
    }

    pub unsafe fn create_object_function(&self, empty_function: DirectHandle<JSFunction>) {
        let factory = self.isolate.factory();
        // --- O b j e c t ---
        let inobject_properties = JSObject::INITIAL_GLOBAL_OBJECT_UNUSED_PROPERTIES_COUNT;
        let instance_size = JSObject::HEADER_SIZE + TAGGED_SIZE * inobject_properties;
        let object_fun = create_function(
            self.isolate,
            DirectHandle::from_handle_internalized_string(factory.object_string()),
            instance_types::JS_OBJECT_TYPE,
            instance_size,
            inobject_properties,
            DirectHandleJSReceiverNull::from_handle_null(factory.null_value()),
            builtin::ObjectConstructor,
            1,
            DONT_ADAPT,
        );
        self.native_context().set_object_function(object_fun.deref());
        // Finish setting up Object function's initial map.
        let initial_map = object_fun.initial_map();
        initial_map.set_elements_kind(ElementsKind::HOLEY_ELEMENTS);
        // Allocate a new prototype for the object function.
        let object_function_prototype = factory.new_function_prototype(object_fun);
        let mut map = <DirectHandle<Map>>::from_handle(Map::copy(
            self.isolate(),
            direct_handle_tagged(object_function_prototype.map(), self.isolate()),
            c"EmptyObjectPrototype".p(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        map.set_is_prototype_map(true);
        // Ban re-setting Object.prototype.__proto__ to prevent Proxy security bug
        map.set_is_immutable_proto(true);
        object_function_prototype.set_map(self.isolate(), map.deref());
        // Complete setting up empty function.
        let empty_function_map = <DirectHandle<Map>>::with_object(empty_function.map(), self.isolate);
        Map::set_prototype_isolate(
            self.isolate(),
            empty_function_map,
            DirectHandle::from_direct_handle_js_object(object_function_prototype),
            true,
        );
        self.native_context().set_initial_object_prototype(object_function_prototype.deref());
        JSFunction::set_prototype(
            self.isolate,
            object_fun,
            DirectHandle::from_direct_handle_js_object(object_function_prototype),
        );
        object_function_prototype.map().set_instance_type(instance_types::JS_OBJECT_PROTOTYPE_TYPE);
        // Set up slow map for Object.create(null) instances without in-object
        // properties.
        let mut map = <DirectHandle<Map>>::with_object(object_fun.initial_map(), self.isolate);
        map =
            Map::copy_initial_map_normalized(self.isolate(), map, PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES);
        Map::set_prototype_isolate(self.isolate(), map, DirectHandle::from_handle_null(factory.null_value()), true);
        self.native_context().set_slow_object_with_null_prototype_map(map.deref());
        // Set up slow map for literals with too many properties.
        map = <DirectHandle<Map>>::from_handle(Map::copy(
            self.isolate(),
            map,
            c"slow_object_with_object_prototype_map".p(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        Map::set_prototype_isolate(
            self.isolate(),
            map,
            DirectHandle::from_direct_handle_js_object(object_function_prototype),
            true,
        );
        self.native_context().set_slow_object_with_object_prototype_map(map.deref());
    }
}

pub unsafe fn create_non_constructor_map(
    isolate: Ptr<Isolate>,
    function_mode: FunctionMode,
    empty: DirectHandle<JSFunction>,
    prototype: DirectHandle<JSObject>,
) -> DirectHandle<Map> {
    // Ensure the resulting map has prototype slot (it is necessary for storing
    // initial map even when the prototype property is not required).
    rt::dcheck!(is_function_mode_with_prototype(function_mode));
    // Create a fresh function map instead of calling Map::Copy on an existing
    // function map, as Map::Copy would call notify_leaf_map_layout_change and mark
    // the source map as unstable.
    let map = isolate.factory().create_function_map(function_mode, MaybeDirectHandle::from_direct_handle(empty));
    // DCHECK(is_js_function_with_prototype_map(*map));
    map.set_is_constructor(false);
    Map::set_prototype_isolate(isolate, map, DirectHandle::from_direct_handle_js_object(prototype), true);
    map
}

/// Exposed for Wasm bootstrapping.
#[inline(never)]
pub unsafe fn simple_install_function(
    isolate: Ptr<Isolate>,
    base: DirectHandle<JSObject>,
    name: Ptr<i8>,
    call: Builtin,
    len: i32,
    adapt: AdaptArguments,
    attrs: PropertyAttributes,
) -> Handle_2<JSFunction> {
    // Although function name does not have to be internalized the property name
    // will be internalized during property addition anyway, so do it here now.
    let internalized_name =
        <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::from_value(name)));
    let fun = simple_create_function(isolate, internalized_name, call, len, adapt);
    JSObject::add_property(
        isolate,
        base,
        DirectHandle::from_direct_handle(internalized_name),
        DirectHandle::from_handle_js_function(fun),
        attrs,
    );
    fun
}

impl Genesis {
    pub unsafe fn create_iterator_maps(&self, empty: DirectHandle<JSFunction>) {
        // Create iterator-related meta-objects.
        let iterator_prototype = <DirectHandle<JSObject>>::from_handle(self.factory().new_js_object(
            DirectHandle::from_handle(self.isolate().object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        install_function_at_symbol(
            self.isolate(),
            iterator_prototype,
            DirectHandle::from_handle(self.factory().iterator_symbol()),
            c"[Symbol.iterator]".p(),
            builtin::ReturnReceiver,
            0,
            ADAPT,
            DONT_ENUM,
        );
        self.native_context().set_initial_iterator_prototype(iterator_prototype.deref());
        check_ne!(
            iterator_prototype.map().base.base.ptr(),
            self.isolate.initial_object_prototype().map().base.base.ptr(),
            c"iterator_prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()"
        );
        iterator_prototype.map().set_instance_type(instance_types::JS_ITERATOR_PROTOTYPE_TYPE);
        let generator_object_prototype = <DirectHandle<JSObject>>::from_handle(self.factory().new_js_object(
            DirectHandle::from_handle(self.isolate().object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        self.native_context().set_initial_generator_prototype(generator_object_prototype.deref());
        JSObject::force_set_prototype(
            self.isolate(),
            generator_object_prototype,
            DirectHandle::from_direct_handle_js_object(iterator_prototype),
        );
        let generator_function_prototype = <DirectHandle<JSObject>>::from_handle(self.factory().new_js_object(
            DirectHandle::from_handle(self.isolate().object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::force_set_prototype(
            self.isolate(),
            generator_function_prototype,
            DirectHandle::from_direct_handle_js_function(empty),
        );
        install_to_string_tag_str(self.isolate(), generator_function_prototype, c"GeneratorFunction".p());
        JSObject::add_property(
            self.isolate(),
            generator_function_prototype,
            DirectHandle::from_handle_internalized_string(self.factory().prototype_string()),
            DirectHandle::from_direct_handle_js_object(generator_object_prototype),
            DONT_ENUM | READ_ONLY,
        );
        JSObject::add_property(
            self.isolate(),
            generator_object_prototype,
            DirectHandle::from_handle_internalized_string(self.factory().constructor_string()),
            DirectHandle::from_direct_handle_js_object(generator_function_prototype),
            DONT_ENUM | READ_ONLY,
        );
        install_to_string_tag_str(self.isolate(), generator_object_prototype, c"Generator".p());
        simple_install_function(
            self.isolate(),
            generator_object_prototype,
            c"next".p(),
            builtin::GeneratorPrototypeNext,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            generator_object_prototype,
            c"return".p(),
            builtin::GeneratorPrototypeReturn,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            generator_object_prototype,
            c"throw".p(),
            builtin::GeneratorPrototypeThrow,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Internal version of generator_prototype_next, flagged as non-native such
        // that it doesn't show up in Error traces.
        let generator_next_internal = <DirectHandle<JSFunction>>::from_handle(simple_create_function(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(self.factory().next_string()),
            builtin::GeneratorPrototypeNext,
            1,
            DONT_ADAPT,
        ));
        generator_next_internal.shared().set_native(false);
        self.native_context().set_generator_next_internal(generator_next_internal.deref());
        // Internal version of async module functions, flagged as non-native such
        // that they don't show up in Error traces.
        let async_module_evaluate_internal = <DirectHandle<JSFunction>>::from_handle(simple_create_function(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(self.factory().next_string()),
            builtin::AsyncModuleEvaluate,
            1,
            DONT_ADAPT,
        ));
        async_module_evaluate_internal.shared().set_native(false);
        self.native_context().set_async_module_evaluate_internal(async_module_evaluate_internal.deref());
        // Create maps for generator functions and their prototypes.  Store those
        // maps in the native context. The "prototype" property descriptor is
        // writable, non-enumerable, and non-configurable (as per ES6 draft
        // 04-14-15, section 25.2.4.3).
        // Generator functions do not have "caller" or "arguments" accessors.
        let mut map = create_non_constructor_map(
            self.isolate(),
            FunctionMode::FUNCTION_WITH_WRITEABLE_PROTOTYPE,
            empty,
            generator_function_prototype,
        );
        self.native_context().set_generator_function_map(map.deref());
        map = create_non_constructor_map(
            self.isolate(),
            FunctionMode::FUNCTION_WITH_NAME_AND_WRITEABLE_PROTOTYPE,
            empty,
            generator_function_prototype,
        );
        self.native_context().set_generator_function_with_name_map(map.deref());
        <DirectHandle<JSFunction>>::with_object(self.native_context().object_function(), self.isolate());
        let generator_object_prototype_map = <DirectHandle<Map>>::from_handle(Map::create(self.isolate(), 0));
        Map::set_prototype_isolate(
            self.isolate(),
            generator_object_prototype_map,
            DirectHandle::from_direct_handle_js_object(generator_object_prototype),
            true,
        );
        self.native_context().set_generator_object_prototype_map(generator_object_prototype_map.deref());
    }

    pub unsafe fn create_async_iterator_maps(&self, empty: DirectHandle<JSFunction>) {
        // %AsyncIteratorPrototype%
        // https://tc39.es/proposal-async-iteration/#sec-asynciteratorprototype
        let async_iterator_prototype = <DirectHandle<JSObject>>::from_handle(self.factory().new_js_object(
            DirectHandle::from_handle(self.isolate().object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        install_function_at_symbol(
            self.isolate(),
            async_iterator_prototype,
            DirectHandle::from_handle(self.factory().async_iterator_symbol()),
            c"[Symbol.asyncIterator]".p(),
            builtin::ReturnReceiver,
            0,
            ADAPT,
            DONT_ENUM,
        );
        self.native_context().set_initial_async_iterator_prototype(async_iterator_prototype.deref());
        // %AsyncFromSyncIteratorPrototype%
        // https://tc39.es/proposal-async-iteration/#sec-%asyncfromsynciteratorprototype%-object
        let async_from_sync_iterator_prototype = <DirectHandle<JSObject>>::from_handle(self.factory().new_js_object(
            DirectHandle::from_handle(self.isolate().object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        simple_install_function(
            self.isolate(),
            async_from_sync_iterator_prototype,
            c"next".p(),
            builtin::AsyncFromSyncIteratorPrototypeNext,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            async_from_sync_iterator_prototype,
            c"return".p(),
            builtin::AsyncFromSyncIteratorPrototypeReturn,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            async_from_sync_iterator_prototype,
            c"throw".p(),
            builtin::AsyncFromSyncIteratorPrototypeThrow,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        install_to_string_tag_str(self.isolate(), async_from_sync_iterator_prototype, c"Async-from-Sync Iterator".p());
        JSObject::force_set_prototype(
            self.isolate(),
            async_from_sync_iterator_prototype,
            DirectHandle::from_direct_handle_js_object(async_iterator_prototype),
        );
        let async_from_sync_iterator_map =
            <DirectHandle<Map>>::from_handle(self.factory().new_contextful_map_for_current_context(
                instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE,
                size_of::<JSAsyncFromSyncIterator>() as i32,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                AllocationType::Map,
            ));
        Map::set_prototype_isolate(
            self.isolate(),
            async_from_sync_iterator_map,
            DirectHandle::from_direct_handle_js_object(async_from_sync_iterator_prototype),
            true,
        );
        self.native_context().set_async_from_sync_iterator_map(async_from_sync_iterator_map.deref());
        // Async Generators
        let async_generator_object_prototype = <DirectHandle<JSObject>>::from_handle(self.factory().new_js_object(
            DirectHandle::from_handle(self.isolate().object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let async_generator_function_prototype = <DirectHandle<JSObject>>::from_handle(self.factory().new_js_object(
            DirectHandle::from_handle(self.isolate().object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        // %async_generator% / %AsyncGeneratorFunction%.prototype
        JSObject::force_set_prototype(
            self.isolate(),
            async_generator_function_prototype,
            DirectHandle::from_direct_handle_js_function(empty),
        );
        // The value of AsyncGeneratorFunction.prototype.prototype is the
        //     %AsyncGeneratorPrototype% intrinsic object.
        // This property has the attributes
        //     { [[Writable]]: false, [[Enumerable]]: false, [[Configurable]]: true }.
        JSObject::add_property(
            self.isolate(),
            async_generator_function_prototype,
            DirectHandle::from_handle_internalized_string(self.factory().prototype_string()),
            DirectHandle::from_direct_handle_js_object(async_generator_object_prototype),
            DONT_ENUM | READ_ONLY,
        );
        JSObject::add_property(
            self.isolate(),
            async_generator_object_prototype,
            DirectHandle::from_handle_internalized_string(self.factory().constructor_string()),
            DirectHandle::from_direct_handle_js_object(async_generator_function_prototype),
            DONT_ENUM | READ_ONLY,
        );
        install_to_string_tag_str(self.isolate(), async_generator_function_prototype, c"AsyncGeneratorFunction".p());
        // %AsyncGeneratorPrototype%
        JSObject::force_set_prototype(
            self.isolate(),
            async_generator_object_prototype,
            DirectHandle::from_direct_handle_js_object(async_iterator_prototype),
        );
        self.native_context().set_initial_async_generator_prototype(async_generator_object_prototype.deref());
        install_to_string_tag_str(self.isolate(), async_generator_object_prototype, c"AsyncGenerator".p());
        simple_install_function(
            self.isolate(),
            async_generator_object_prototype,
            c"next".p(),
            builtin::AsyncGeneratorPrototypeNext,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            async_generator_object_prototype,
            c"return".p(),
            builtin::AsyncGeneratorPrototypeReturn,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            async_generator_object_prototype,
            c"throw".p(),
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
            self.isolate(),
            FunctionMode::FUNCTION_WITH_WRITEABLE_PROTOTYPE,
            empty,
            async_generator_function_prototype,
        );
        self.native_context().set_async_generator_function_map(map.deref());
        map = create_non_constructor_map(
            self.isolate(),
            FunctionMode::FUNCTION_WITH_NAME_AND_WRITEABLE_PROTOTYPE,
            empty,
            async_generator_function_prototype,
        );
        self.native_context().set_async_generator_function_with_name_map(map.deref());
        <DirectHandle<JSFunction>>::with_object(self.native_context().object_function(), self.isolate());
        let async_generator_object_prototype_map = <DirectHandle<Map>>::from_handle(Map::create(self.isolate(), 0));
        Map::set_prototype_isolate(
            self.isolate(),
            async_generator_object_prototype_map,
            DirectHandle::from_direct_handle_js_object(async_generator_object_prototype),
            true,
        );
        self.native_context().set_async_generator_object_prototype_map(async_generator_object_prototype_map.deref());
    }

    pub unsafe fn create_async_function_maps(&self, empty: DirectHandle<JSFunction>) {
        // %AsyncFunctionPrototype% intrinsic
        let async_function_prototype = <DirectHandle<JSObject>>::from_handle(self.factory().new_js_object(
            DirectHandle::from_handle(self.isolate().object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::force_set_prototype(
            self.isolate(),
            async_function_prototype,
            DirectHandle::from_direct_handle_js_function(empty),
        );
        install_to_string_tag_str(self.isolate(), async_function_prototype, c"AsyncFunction".p());
        let mut map = self.factory().create_function_map(
            FunctionMode::FUNCTION_WITHOUT_PROTOTYPE,
            MaybeDirectHandle::from_direct_handle(empty),
        );
        Map::set_prototype_isolate(
            self.isolate(),
            map,
            DirectHandle::from_direct_handle_js_object(async_function_prototype),
            true,
        );
        self.native_context().set_async_function_map(map.deref());
        map = self
            .factory()
            .create_function_map(FunctionMode::METHOD_WITH_NAME, MaybeDirectHandle::from_direct_handle(empty));
        Map::set_prototype_isolate(
            self.isolate(),
            map,
            DirectHandle::from_direct_handle_js_object(async_function_prototype),
            true,
        );
        self.native_context().set_async_function_with_name_map(map.deref());
    }

    pub unsafe fn create_js_proxy_maps(&self) {
        // Allocate maps for all Proxy types.
        // Next to the default proxy, we need maps indicating callable and
        // constructable proxies.
        let proxy_map = <DirectHandle<Map>>::from_handle(self.factory().new_contextful_map_for_current_context(
            instance_types::JS_PROXY_TYPE,
            JSProxy::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        proxy_map.set_is_dictionary_map(true);
        proxy_map.set_may_have_interesting_properties(true);
        self.native_context().set_proxy_map(proxy_map.deref());
        proxy_map.set_constructor(
            TaggedObject::from_tagged_impl(self.native_context().object_function().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let proxy_callable_map = <DirectHandle<Map>>::from_handle(Map::copy(
            self.isolate,
            proxy_map,
            c"callable Proxy".p(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        proxy_callable_map.set_is_callable(true);
        self.native_context().set_proxy_callable_map(proxy_callable_map.deref());
        proxy_callable_map.set_constructor(
            TaggedObject::from_tagged_impl(self.native_context().function_function().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let proxy_constructor_map = <DirectHandle<Map>>::from_handle(Map::copy(
            self.isolate,
            proxy_callable_map,
            c"constructor Proxy".p(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        proxy_constructor_map.set_is_constructor(true);
        self.native_context().set_proxy_constructor_map(proxy_constructor_map.deref());
        let map = <DirectHandle<Map>>::from_handle(self.factory().new_contextful_map_for_current_context(
            instance_types::JS_OBJECT_TYPE,
            JSProxyRevocableResult::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            2,
            AllocationType::Map,
        ));
        Map::ensure_descriptor_slack(self.isolate, map, 2);
        // proxy
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(self.factory().proxy_string_2()),
            JSProxyRevocableResult::PROXY_OFFSET,
            NONE,
            Representation::tagged(),
            true,
        );
        map.append_descriptor(self.isolate(), d.p());
        // revoke
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(self.factory().revoke_string()),
            JSProxyRevocableResult::REVOKE_OFFSET,
            NONE,
            Representation::tagged(),
            true,
        );
        map.append_descriptor(self.isolate(), d.p());
        Map::set_prototype_isolate(
            self.isolate(),
            map,
            DirectHandle::from_handle_js_object(self.isolate().initial_object_prototype()),
            true,
        );
        map.set_constructor(
            TaggedObject::from_tagged_impl(self.native_context().object_function().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.native_context().set_proxy_revocable_result_map(map.deref());
    }
}

pub unsafe fn initialize_js_array_maps(
    isolate: Ptr<Isolate>,
    native_context: DirectHandle<Context>,
    initial_map: DirectHandle<Map>,
) {
    // Replace all of the cached initial array maps in the native context with
    // the appropriate transitioned elements kind maps.
    let mut current_map = initial_map;
    let kind = current_map.elements_kind();
    rt::dcheck!(get_initial_fast_elements_kind() == kind);
    rt::dcheck!(matches!(kind, ElementsKind::PACKED_SMI_ELEMENTS));
    rt::dcheck!(Context::array_map_index(kind) == ContextField::JS_ARRAY_PACKED_SMI_ELEMENTS_MAP_INDEX as i32);
    native_context.set_no_cell_tag(
        Context::array_map_index(kind),
        TaggedObject::from_tagged_impl(current_map.deref().base.base),
        RELEASE_STORE,
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    let mut i = get_sequence_index_from_fast_elements_kind(kind).wrapping_add(1);
    while i < FAST_ELEMENTS_KIND_COUNT {
        let next_kind = get_fast_elements_kind_from_sequence_index(i);
        let maybe_elements_transition = current_map.elements_transition_map(isolate, ConcurrencyMode::Synchronous);
        let new_map: DirectHandle<Map> = if !maybe_elements_transition.base.is_null() {
            direct_handle_tagged::<Map, _, Handle_2<Map>>(maybe_elements_transition, isolate)
        } else {
            <DirectHandle<Map>>::from_handle(Map::copy_as_elements_kind(
                isolate,
                current_map,
                next_kind,
                TransitionFlag::INSERT_TRANSITION,
            ))
        };
        // DCHECK_EQ(next_kind, new_map->elements_kind());
        native_context.set_no_cell_tag(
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
    pub unsafe fn create_roots(&self) {
        // Allocate the native context FixedArray first and then patch the
        // closure and extension object later (we need the empty function
        // and the global object, but in order to create those, we need the
        // native context).
        self.m().native_context = <DirectHandle<NativeContext>>::from_handle(self.factory().new_native_context());
        self.isolate().heap_mut().add_to_weak_native_context_list(Tagged::from_tagged(self.native_context().deref()));
        self.isolate().set_context(Tagged::from_tagged(self.native_context().deref()));
    }

    /// The native context has a ScriptContextTable that store declarative bindings
    /// made in script scopes.  Add a "this" binding to that table pointing to the
    /// global proxy.
    pub unsafe fn install_global_this_binding(&self) {
        let scope_info =
            <DirectHandle<ScopeInfo>>::from_handle(self.isolate().factory().global_this_binding_scope_info());
        let context = self.factory().new_script_context(self.native_context(), scope_info);
        // Go ahead and hook it up while we're at it.
        let slot = scope_info.receiver_context_slot_index();
        context.set_no_cell(
            slot,
            TaggedObject::from_tagged_impl(self.native_context().global_proxy().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let script_contexts = Handle_2::with_object(self.native_context().script_context_table(), self.isolate());
        let new_script_contexts = <DirectHandle<ScriptContextTable>>::from_handle(ScriptContextTable::add(
            self.isolate(),
            script_contexts,
            context,
            false,
        ));
        self.native_context().set_script_context_table(new_script_contexts.deref());
    }

    /// Creates the global objects using the global proxy and the template passed
    /// in through the API.  We call this regardless of whether we are building a
    /// context from scratch or using a deserialized one from the context snapshot
    /// but in the latter case we don't use the objects it produces directly, as
    /// we have to use the deserialized ones that are linked together with the
    /// rest of the context snapshot. At the end we link the global proxy and the
    /// context to each other.
    pub unsafe fn create_new_globals(
        &self,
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
        let mut js_global_object_template = <DirectHandle<ObjectTemplateInfo>>::new();
        if !global_proxy_template.base.is_empty() {
            // Get prototype template of the global_proxy_template.
            let data = Utils::open_direct_handle_object_template(global_proxy_template.deref());
            let global_constructor = <DirectHandle<FunctionTemplateInfo>>::with_object(
                cast::<FunctionTemplateInfo, Union<FunctionTemplateInfo, Undefined>, _, Tagged<FunctionTemplateInfo>>(
                    data.constructor(),
                ),
                self.isolate(),
            );
            let proto_template = DirectHandle::<Object, Handle<Object>>::with_object_object(
                TaggedObject::from_tagged_impl(global_constructor.get_prototype_template().base.base),
                self.isolate(),
            );
            if !is_undefined_object(proto_template.deref_object()) {
                js_global_object_template =
                    cast::<ObjectTemplateInfo, Object, _, DirectHandle<ObjectTemplateInfo>>(proto_template);
            }
        }
        let js_global_object_function: DirectHandle<JSFunction> = if js_global_object_template.is_null() {
            let name = <DirectHandle<String>>::from_handle_internalized_string(self.factory().empty_string());
            let prototype =
                self.factory().new_function_prototype(DirectHandle::from_handle(self.isolate().object_function()));
            create_function_for_builtin_with_prototype(
                self.isolate(),
                name,
                builtin::Illegal,
                DirectHandleJSReceiverNull::from_direct_handle_js_object(prototype),
                instance_types::JS_GLOBAL_OBJECT_TYPE,
                JSGlobalObject::HEADER_SIZE,
                0,
                MutableMode::MUTABLE,
                0,
                DONT_ADAPT,
            )
        } else {
            let js_global_object_constructor = <DirectHandle<FunctionTemplateInfo>>::with_object(
                cast::<FunctionTemplateInfo, Union<FunctionTemplateInfo, Undefined>, _, Tagged<FunctionTemplateInfo>>(
                    js_global_object_template.constructor(),
                ),
                self.isolate(),
            );
            <DirectHandle<JSFunction>>::from_handle(ApiNatives::create_api_function(
                self.isolate(),
                DirectHandle::from_handle(self.isolate().native_context()),
                js_global_object_constructor,
                DirectHandle::from_handle_the_hole(self.factory().the_hole_value()),
                instance_types::JS_GLOBAL_OBJECT_TYPE,
                MaybeDirectHandle::new(),
            ))
        };
        js_global_object_function.initial_map().set_is_prototype_map(true);
        js_global_object_function.initial_map().set_is_dictionary_map(true);
        js_global_object_function.initial_map().set_may_have_interesting_properties(true);
        let global_object =
            <DirectHandle<JSGlobalObject>>::from_handle(self.factory().new_js_global_object(js_global_object_function));
        // Step 2: (re)initialize the global proxy object.
        let global_proxy_function: DirectHandle<JSFunction> = if global_proxy_template.base.is_empty() {
            let name = <DirectHandle<String>>::from_handle_internalized_string(self.factory().empty_string());
            create_function_for_builtin_with_prototype(
                self.isolate(),
                name,
                builtin::Illegal,
                DirectHandleJSReceiverNull::from_handle_the_hole(self.factory().the_hole_value()),
                instance_types::JS_GLOBAL_PROXY_TYPE,
                JSGlobalProxy::size_with_embedder_fields(0),
                0,
                MutableMode::MUTABLE,
                0,
                DONT_ADAPT,
            )
        } else {
            let data = Utils::open_direct_handle_object_template(global_proxy_template.deref());
            let global_constructor = <DirectHandle<FunctionTemplateInfo>>::with_object(
                cast::<FunctionTemplateInfo, Union<FunctionTemplateInfo, Undefined>, _, Tagged<FunctionTemplateInfo>>(
                    data.constructor(),
                ),
                self.isolate(),
            );
            <DirectHandle<JSFunction>>::from_handle(ApiNatives::create_api_function(
                self.isolate(),
                DirectHandle::from_handle(self.isolate().native_context()),
                global_constructor,
                DirectHandle::from_handle_the_hole(self.factory().the_hole_value()),
                instance_types::JS_GLOBAL_PROXY_TYPE,
                MaybeDirectHandle::new(),
            ))
        };
        global_proxy_function.initial_map().set_is_access_check_needed(true);
        global_proxy_function.initial_map().set_may_have_interesting_properties(true);
        self.native_context().set_global_proxy_function(global_proxy_function.deref());
        // Set the global object as the (hidden) __proto__ of the global proxy after
        // configure_global_object
        self.factory().reinitialize_js_global_proxy(global_proxy, global_proxy_function);
        // Set up the pointer back from the global object to the global proxy.
        global_object.set_global_proxy(global_proxy.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        global_object.set_global_proxy_for_api(global_proxy.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // Set the native context of the global proxy.
        global_proxy.map().set_map(self.isolate(), self.native_context().meta_map());
        // Set the global proxy of the native context. If the native context has been
        // deserialized, the global proxy is already correctly set up by the
        // deserializer. Otherwise it's undefined.
        // DCHECK(IsUndefined(native_context()->get_no_cell(Context::GLOBAL_PROXY_INDEX)) ||
        //     native_context()->global_proxy_object() == *global_proxy);
        self.native_context().set_global_proxy_object(global_proxy.deref());
        global_object
    }

    /// Hooks the given global proxy into the context in the case we do not
    /// replace the global object from the deserialized native context.
    pub unsafe fn hook_up_global_proxy(&self, global_proxy: DirectHandle<JSGlobalProxy>) {
        // Re-initialize the global proxy with the global proxy function from the
        // snapshot, and then set up the link to the native context.
        let global_proxy_function =
            <DirectHandle<JSFunction>>::with_object(self.native_context().global_proxy_function(), self.isolate());
        self.factory().reinitialize_js_global_proxy(global_proxy, global_proxy_function);
        let global_object = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSGlobalObject, _, Tagged<JSObject>>(self.native_context().global_object()),
            self.isolate(),
        );
        JSObject::force_set_prototype(
            self.isolate(),
            DirectHandle::from_direct_handle_js_global_proxy(global_proxy),
            DirectHandle::from_direct_handle_js_object(global_object),
        );
        global_proxy.map().set_map(self.isolate(), self.native_context().meta_map());
        // DCHECK(native_context()->global_proxy() == *global_proxy);
    }

    /// Similarly, we want to use the global that has been created by the templates
    /// passed through the API.  The global from the snapshot is detached from the
    /// other objects in the snapshot.
    pub unsafe fn hook_up_global_object(&self, global_object: DirectHandle<JSGlobalObject>) {
        let global_object_from_snapshot = <DirectHandle<JSGlobalObject>>::with_object(
            cast::<JSGlobalObject, HeapObject, _, Tagged<JSGlobalObject>>(self.native_context().extension()),
            self.isolate(),
        );
        self.native_context().set_extension(global_object.deref().base, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.native_context().set_security_token(TaggedObject::from_tagged_impl(global_object.deref().base.base));
        self.transfer_named_properties(
            DirectHandle::from_direct_handle_js_global_object(global_object_from_snapshot),
            DirectHandle::from_direct_handle_js_global_object(global_object),
        );
        if cast::<JSObject, JSGlobalObject, _, DirectHandle<JSObject>>(global_object_from_snapshot)
            .has_dictionary_elements()
        {
            JSObject::normalize_elements(
                self.isolate(),
                DirectHandle::from_direct_handle_js_global_object(global_object),
            );
        }
        // DCHECK_EQ(Cast<JSObject>(global_object_from_snapshot)->get_elements_kind(),
        //     Cast<JSObject>(global_object)->get_elements_kind());
        self.transfer_indexed_properties(
            DirectHandle::from_direct_handle_js_global_object(global_object_from_snapshot),
            DirectHandle::from_direct_handle_js_global_object(global_object),
        );
    }
}

/// See https://tc39.es/ecma262/#sec-ordinarycreatefromconstructor for details
/// about intrinsicDefaultProto concept. In short it's about using proper
/// prototype object from constructor's realm when the constructor has
/// non-instance prototype.
pub unsafe fn install_with_intrinsic_default_proto(
    isolate: Ptr<Isolate>,
    function: DirectHandle<JSFunction>,
    context_index: i32,
) {
    let index = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(context_index), isolate);
    JSObject::add_property(
        isolate,
        DirectHandle::from_direct_handle_js_function(function),
        DirectHandle::from_handle_symbol(isolate.factory().native_context_index_symbol()),
        DirectHandle::from_direct_handle_smi(index),
        NONE,
    );
    isolate.native_context().set(
        context_index,
        TaggedObject::from_tagged_impl(function.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
        RELEASE_STORE,
    );
}

/// Exposed for Wasm bootstrapping.
#[inline(never)]
pub unsafe fn install_error(
    isolate: Ptr<Isolate>,
    global: DirectHandle<JSObject>,
    name: DirectHandle<String>,
    context_index: i32,
    error_constructor: Builtin,
    error_function_length: i32,
) {
    let factory = isolate.factory();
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
        DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
        error_constructor,
        error_function_length,
        DONT_ADAPT,
    );
    if context_index == ContextField::ERROR_FUNCTION_INDEX as i32 {
        simple_install_function(
            isolate,
            DirectHandle::from_direct_handle_js_function(error_fun),
            c"captureStackTrace".p(),
            builtin::ErrorCaptureStackTrace,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            isolate,
            DirectHandle::from_direct_handle_js_function(error_fun),
            c"isError".p(),
            builtin::ErrorIsError,
            1,
            ADAPT,
            DONT_ENUM,
        );
    }
    install_with_intrinsic_default_proto(isolate, error_fun, context_index);
    // Setup %XXXErrorPrototype%.
    let prototype = <DirectHandle<JSObject>>::with_object(
        cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(error_fun.instance_prototype()),
        isolate,
    );
    JSObject::add_property(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(factory.name_string()),
        DirectHandle::from_direct_handle(name),
        DONT_ENUM,
    );
    JSObject::add_property(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(factory.message_string()),
        DirectHandle::from_handle_internalized_string(factory.empty_string()),
        DONT_ENUM,
    );
    if context_index == ContextField::ERROR_FUNCTION_INDEX as i32 {
        let to_string_fun = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            isolate,
            prototype,
            c"toString".p(),
            builtin::ErrorPrototypeToString,
            0,
            ADAPT,
            DONT_ENUM,
        ));
        isolate.native_context().set_error_to_string(to_string_fun.deref());
        isolate.native_context().set_initial_error_prototype(prototype.deref());
    } else {
        let global_error = <DirectHandle<JSFunction>>::from_handle(isolate.error_function());
        check!(
            JSReceiver::set_prototype(
                isolate,
                DirectHandle::from_direct_handle_js_function(error_fun),
                DirectHandle::from_direct_handle_js_function(global_error),
                false,
                ShouldThrow::ThrowOnError
            )
            .from_maybe(Ptr::to(&mut false)),
            c"JSReceiver::SetPrototype(isolate, error_fun, global_error, false, kThrowOnError) .FromMaybe(false)"
        );
        check!(JSReceiver::set_prototype(isolate, DirectHandle::from_direct_handle_js_object(prototype), DirectHandle::from_direct_handle_js_any(direct_handle_tagged(global_error.prototype(), isolate)), false, ShouldThrow::ThrowOnError).from_maybe(Ptr::to(&mut false)), c"JSReceiver::SetPrototype( isolate, prototype, direct_handle(global_error->prototype(), isolate), false, kThrowOnError) .FromMaybe(false)");
    }
    let initial_map = <DirectHandle<Map>>::with_object(error_fun.initial_map(), isolate);
    Map::ensure_descriptor_slack(isolate, initial_map, 3);
    let js_error_error_stack_symbol_offset = initial_map.get_in_object_property_offset(0);
    let js_error_error_message_symbol_offset = initial_map.get_in_object_property_offset(1);
    // error_stack_symbol
    let mut d = Descriptor::data_field_isolate(
        isolate,
        DirectHandle::from_handle_symbol(factory.error_stack_symbol()),
        js_error_error_stack_symbol_offset,
        DONT_ENUM,
        Representation::tagged(),
        true,
    );
    initial_map.append_descriptor(isolate, d.p());
    // error_message_symbol
    let mut d = Descriptor::data_field_isolate(
        isolate,
        DirectHandle::from_handle_symbol(factory.error_message_symbol()),
        js_error_error_message_symbol_offset,
        DONT_ENUM,
        Representation::tagged(),
        true,
    );
    initial_map.append_descriptor(isolate, d.p());
    // stack
    let new_pair = <DirectHandle<AccessorPair>>::from_handle(factory.new_accessor_pair());
    new_pair.set_getter(
        TaggedObject::from_tagged_impl(factory.error_stack_getter_fun_template().deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    new_pair.set_setter(
        TaggedObject::from_tagged_impl(factory.error_stack_setter_fun_template().deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    let mut d = Descriptor::accessor_constant(
        DirectHandle::from_handle_internalized_string(factory.stack_string()),
        DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_pair(new_pair),
        DONT_ENUM,
    );
    initial_map.append_descriptor(isolate, d.p());
}

pub unsafe fn initialize_temporal(isolate: Ptr<Isolate>) -> Handle_2<JSObject> {
    let native_context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
    // Already initialized?
    let maybe_temporal = Handle_2::<HeapObject>::with_object_heap_object(native_context.temporal_object(), isolate);
    if is_js_object_heap_object(maybe_temporal.deref_heap_object()) {
        return cast::<JSObject, HeapObject, _, _>(maybe_temporal);
    }
    isolate.count_usage(UseCounterFeature::TemporalObject);
    // -- T e m p o r a l
    // https://tc39.es/ecma262/#sec-temporal-objects
    let temporal = isolate.factory().new_js_object(
        DirectHandle::from_handle(isolate.object_function()),
        AllocationType::Old,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    // The initial value of the @@toStringTag property is the string value
    // *"Temporal"*.
    // https://github.com/tc39/proposal-temporal/issues/1539
    install_to_string_tag_str(isolate, DirectHandle::from_handle(temporal), c"Temporal".p());
    // -- N o w
    // https://tc39.es/ecma262/#sec-temporal-now-object
    let now = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
        DirectHandle::from_handle(isolate.object_function()),
        AllocationType::Old,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    JSObject::add_property_str(
        isolate,
        DirectHandle::from_handle(temporal),
        c"Now".p(),
        DirectHandle::from_direct_handle_js_object(now),
        DONT_ENUM,
    );
    install_to_string_tag_str(isolate, now, c"Temporal.Now".p());
    simple_install_function(isolate, now, c"instant".p(), builtin::TemporalNowInstant, 0, DONT_ADAPT, DONT_ENUM);
    simple_install_function(isolate, now, c"timeZoneId".p(), builtin::TemporalNowTimeZoneId, 0, DONT_ADAPT, DONT_ENUM);
    simple_install_function(
        isolate,
        now,
        c"plainDateTimeISO".p(),
        builtin::TemporalNowPlainDateTimeISO,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        now,
        c"zonedDateTimeISO".p(),
        builtin::TemporalNowZonedDateTimeISO,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        now,
        c"plainDateISO".p(),
        builtin::TemporalNowPlainDateISO,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        now,
        c"plainTimeISO".p(),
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
        DirectHandle::from_handle(temporal),
        c"PlainDate".p(),
        instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE,
        size_of::<JSTemporalPlainDate>() as i32,
        0,
        DirectHandleJSReceiverNull::from_handle_the_hole(isolate.factory().the_hole_value()),
        builtin::TemporalPlainDateConstructor,
        3,
        DONT_ADAPT,
    );
    install_with_intrinsic_default_proto(isolate, obj_func, ContextField::JS_TEMPORAL_PLAIN_DATE_FUNCTION_INDEX as i32);
    let prototype = <DirectHandle<JSObject>>::with_object(
        cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(obj_func.instance_prototype()),
        isolate,
    );
    install_to_string_tag_str(isolate, prototype, c"Temporal.PlainDate".p());
    simple_install_function(
        isolate,
        DirectHandle::from_direct_handle_js_function(obj_func),
        c"from".p(),
        builtin::TemporalPlainDateFrom,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        DirectHandle::from_direct_handle_js_function(obj_func),
        c"compare".p(),
        builtin::TemporalPlainDateCompare,
        2,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().era_string()),
        builtin::TemporalPlainDatePrototypeEra,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().era_year_string()),
        builtin::TemporalPlainDatePrototypeEraYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().calendar_id_string()),
        builtin::TemporalPlainDatePrototypeCalendarId,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().year_string()),
        builtin::TemporalPlainDatePrototypeYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().month_string()),
        builtin::TemporalPlainDatePrototypeMonth,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().month_code_string()),
        builtin::TemporalPlainDatePrototypeMonthCode,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().day_string()),
        builtin::TemporalPlainDatePrototypeDay,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().day_of_week_string()),
        builtin::TemporalPlainDatePrototypeDayOfWeek,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().day_of_year_string()),
        builtin::TemporalPlainDatePrototypeDayOfYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().week_of_year_string()),
        builtin::TemporalPlainDatePrototypeWeekOfYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().year_of_week_string()),
        builtin::TemporalPlainDatePrototypeYearOfWeek,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().days_in_week_string()),
        builtin::TemporalPlainDatePrototypeDaysInWeek,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().days_in_month_string()),
        builtin::TemporalPlainDatePrototypeDaysInMonth,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().days_in_year_string()),
        builtin::TemporalPlainDatePrototypeDaysInYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().months_in_year_string()),
        builtin::TemporalPlainDatePrototypeMonthsInYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().in_leap_year_string()),
        builtin::TemporalPlainDatePrototypeInLeapYear,
        ADAPT,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toPlainYearMonth".p(),
        builtin::TemporalPlainDatePrototypeToPlainYearMonth,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toPlainMonthDay".p(),
        builtin::TemporalPlainDatePrototypeToPlainMonthDay,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"add".p(),
        builtin::TemporalPlainDatePrototypeAdd,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"subtract".p(),
        builtin::TemporalPlainDatePrototypeSubtract,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"with".p(),
        builtin::TemporalPlainDatePrototypeWith,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"withCalendar".p(),
        builtin::TemporalPlainDatePrototypeWithCalendar,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"until".p(),
        builtin::TemporalPlainDatePrototypeUntil,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"since".p(),
        builtin::TemporalPlainDatePrototypeSince,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"equals".p(),
        builtin::TemporalPlainDatePrototypeEquals,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toPlainDateTime".p(),
        builtin::TemporalPlainDatePrototypeToPlainDateTime,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toZonedDateTime".p(),
        builtin::TemporalPlainDatePrototypeToZonedDateTime,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toString".p(),
        builtin::TemporalPlainDatePrototypeToString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toLocaleString".p(),
        builtin::TemporalPlainDatePrototypeToLocaleString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toJSON".p(),
        builtin::TemporalPlainDatePrototypeToJSON,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"valueOf".p(),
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
        DirectHandle::from_handle(temporal),
        c"PlainTime".p(),
        instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE,
        size_of::<JSTemporalPlainTime>() as i32,
        0,
        DirectHandleJSReceiverNull::from_handle_the_hole(isolate.factory().the_hole_value()),
        builtin::TemporalPlainTimeConstructor,
        0,
        DONT_ADAPT,
    );
    install_with_intrinsic_default_proto(isolate, obj_func, ContextField::JS_TEMPORAL_PLAIN_TIME_FUNCTION_INDEX as i32);
    let prototype = <DirectHandle<JSObject>>::with_object(
        cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(obj_func.instance_prototype()),
        isolate,
    );
    install_to_string_tag_str(isolate, prototype, c"Temporal.PlainTime".p());
    simple_install_function(
        isolate,
        DirectHandle::from_direct_handle_js_function(obj_func),
        c"from".p(),
        builtin::TemporalPlainTimeFrom,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        DirectHandle::from_direct_handle_js_function(obj_func),
        c"compare".p(),
        builtin::TemporalPlainTimeCompare,
        2,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().hour_string()),
        builtin::TemporalPlainTimePrototypeHour,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().minute_string()),
        builtin::TemporalPlainTimePrototypeMinute,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().second_string()),
        builtin::TemporalPlainTimePrototypeSecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().millisecond_string()),
        builtin::TemporalPlainTimePrototypeMillisecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().microsecond_string()),
        builtin::TemporalPlainTimePrototypeMicrosecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().nanosecond_string()),
        builtin::TemporalPlainTimePrototypeNanosecond,
        ADAPT,
    );
    simple_install_function(
        isolate,
        prototype,
        c"add".p(),
        builtin::TemporalPlainTimePrototypeAdd,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"subtract".p(),
        builtin::TemporalPlainTimePrototypeSubtract,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"with".p(),
        builtin::TemporalPlainTimePrototypeWith,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"until".p(),
        builtin::TemporalPlainTimePrototypeUntil,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"since".p(),
        builtin::TemporalPlainTimePrototypeSince,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"round".p(),
        builtin::TemporalPlainTimePrototypeRound,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"equals".p(),
        builtin::TemporalPlainTimePrototypeEquals,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toLocaleString".p(),
        builtin::TemporalPlainTimePrototypeToLocaleString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toString".p(),
        builtin::TemporalPlainTimePrototypeToString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toJSON".p(),
        builtin::TemporalPlainTimePrototypeToJSON,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"valueOf".p(),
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
        DirectHandle::from_handle(temporal),
        c"PlainDateTime".p(),
        instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE,
        size_of::<JSTemporalPlainDateTime>() as i32,
        0,
        DirectHandleJSReceiverNull::from_handle_the_hole(isolate.factory().the_hole_value()),
        builtin::TemporalPlainDateTimeConstructor,
        3,
        DONT_ADAPT,
    );
    install_with_intrinsic_default_proto(
        isolate,
        obj_func,
        ContextField::JS_TEMPORAL_PLAIN_DATE_TIME_FUNCTION_INDEX as i32,
    );
    let prototype = <DirectHandle<JSObject>>::with_object(
        cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(obj_func.instance_prototype()),
        isolate,
    );
    install_to_string_tag_str(isolate, prototype, c"Temporal.PlainDateTime".p());
    simple_install_function(
        isolate,
        DirectHandle::from_direct_handle_js_function(obj_func),
        c"from".p(),
        builtin::TemporalPlainDateTimeFrom,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        DirectHandle::from_direct_handle_js_function(obj_func),
        c"compare".p(),
        builtin::TemporalPlainDateTimeCompare,
        2,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().calendar_id_string()),
        builtin::TemporalPlainDateTimePrototypeCalendarId,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().era_string()),
        builtin::TemporalPlainDateTimePrototypeEra,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().era_year_string()),
        builtin::TemporalPlainDateTimePrototypeEraYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().year_string()),
        builtin::TemporalPlainDateTimePrototypeYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().month_string()),
        builtin::TemporalPlainDateTimePrototypeMonth,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().month_code_string()),
        builtin::TemporalPlainDateTimePrototypeMonthCode,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().day_string()),
        builtin::TemporalPlainDateTimePrototypeDay,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().hour_string()),
        builtin::TemporalPlainDateTimePrototypeHour,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().minute_string()),
        builtin::TemporalPlainDateTimePrototypeMinute,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().second_string()),
        builtin::TemporalPlainDateTimePrototypeSecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().millisecond_string()),
        builtin::TemporalPlainDateTimePrototypeMillisecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().microsecond_string()),
        builtin::TemporalPlainDateTimePrototypeMicrosecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().nanosecond_string()),
        builtin::TemporalPlainDateTimePrototypeNanosecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().day_of_week_string()),
        builtin::TemporalPlainDateTimePrototypeDayOfWeek,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().day_of_year_string()),
        builtin::TemporalPlainDateTimePrototypeDayOfYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().week_of_year_string()),
        builtin::TemporalPlainDateTimePrototypeWeekOfYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().year_of_week_string()),
        builtin::TemporalPlainDateTimePrototypeYearOfWeek,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().days_in_week_string()),
        builtin::TemporalPlainDateTimePrototypeDaysInWeek,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().days_in_month_string()),
        builtin::TemporalPlainDateTimePrototypeDaysInMonth,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().days_in_year_string()),
        builtin::TemporalPlainDateTimePrototypeDaysInYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().months_in_year_string()),
        builtin::TemporalPlainDateTimePrototypeMonthsInYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().in_leap_year_string()),
        builtin::TemporalPlainDateTimePrototypeInLeapYear,
        ADAPT,
    );
    simple_install_function(
        isolate,
        prototype,
        c"with".p(),
        builtin::TemporalPlainDateTimePrototypeWith,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"withCalendar".p(),
        builtin::TemporalPlainDateTimePrototypeWithCalendar,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"withPlainTime".p(),
        builtin::TemporalPlainDateTimePrototypeWithPlainTime,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"add".p(),
        builtin::TemporalPlainDateTimePrototypeAdd,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"subtract".p(),
        builtin::TemporalPlainDateTimePrototypeSubtract,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"until".p(),
        builtin::TemporalPlainDateTimePrototypeUntil,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"since".p(),
        builtin::TemporalPlainDateTimePrototypeSince,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"round".p(),
        builtin::TemporalPlainDateTimePrototypeRound,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"equals".p(),
        builtin::TemporalPlainDateTimePrototypeEquals,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toLocaleString".p(),
        builtin::TemporalPlainDateTimePrototypeToLocaleString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toJSON".p(),
        builtin::TemporalPlainDateTimePrototypeToJSON,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toString".p(),
        builtin::TemporalPlainDateTimePrototypeToString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"valueOf".p(),
        builtin::TemporalPlainDateTimePrototypeValueOf,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toZonedDateTime".p(),
        builtin::TemporalPlainDateTimePrototypeToZonedDateTime,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toPlainDate".p(),
        builtin::TemporalPlainDateTimePrototypeToPlainDate,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toPlainTime".p(),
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
        DirectHandle::from_handle(temporal),
        c"ZonedDateTime".p(),
        instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE,
        size_of::<JSTemporalZonedDateTime>() as i32,
        0,
        DirectHandleJSReceiverNull::from_handle_the_hole(isolate.factory().the_hole_value()),
        builtin::TemporalZonedDateTimeConstructor,
        2,
        DONT_ADAPT,
    );
    install_with_intrinsic_default_proto(
        isolate,
        obj_func,
        ContextField::JS_TEMPORAL_ZONED_DATE_TIME_FUNCTION_INDEX as i32,
    );
    let prototype = <DirectHandle<JSObject>>::with_object(
        cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(obj_func.instance_prototype()),
        isolate,
    );
    install_to_string_tag_str(isolate, prototype, c"Temporal.ZonedDateTime".p());
    simple_install_function(
        isolate,
        DirectHandle::from_direct_handle_js_function(obj_func),
        c"from".p(),
        builtin::TemporalZonedDateTimeFrom,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        DirectHandle::from_direct_handle_js_function(obj_func),
        c"compare".p(),
        builtin::TemporalZonedDateTimeCompare,
        2,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().time_zone_id_string()),
        builtin::TemporalZonedDateTimePrototypeTimeZoneId,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().calendar_id_string()),
        builtin::TemporalZonedDateTimePrototypeCalendarId,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().era_string()),
        builtin::TemporalZonedDateTimePrototypeEra,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().era_year_string()),
        builtin::TemporalZonedDateTimePrototypeEraYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().year_string()),
        builtin::TemporalZonedDateTimePrototypeYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().month_string()),
        builtin::TemporalZonedDateTimePrototypeMonth,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().month_code_string()),
        builtin::TemporalZonedDateTimePrototypeMonthCode,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().day_string()),
        builtin::TemporalZonedDateTimePrototypeDay,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().hour_string()),
        builtin::TemporalZonedDateTimePrototypeHour,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().minute_string()),
        builtin::TemporalZonedDateTimePrototypeMinute,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().second_string()),
        builtin::TemporalZonedDateTimePrototypeSecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().millisecond_string()),
        builtin::TemporalZonedDateTimePrototypeMillisecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().microsecond_string()),
        builtin::TemporalZonedDateTimePrototypeMicrosecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().nanosecond_string()),
        builtin::TemporalZonedDateTimePrototypeNanosecond,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().epoch_milliseconds_string()),
        builtin::TemporalZonedDateTimePrototypeEpochMilliseconds,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().epoch_nanoseconds_string()),
        builtin::TemporalZonedDateTimePrototypeEpochNanoseconds,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().day_of_week_string()),
        builtin::TemporalZonedDateTimePrototypeDayOfWeek,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().day_of_year_string()),
        builtin::TemporalZonedDateTimePrototypeDayOfYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().week_of_year_string()),
        builtin::TemporalZonedDateTimePrototypeWeekOfYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().year_of_week_string()),
        builtin::TemporalZonedDateTimePrototypeYearOfWeek,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().hours_in_day_string()),
        builtin::TemporalZonedDateTimePrototypeHoursInDay,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().days_in_week_string()),
        builtin::TemporalZonedDateTimePrototypeDaysInWeek,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().days_in_month_string()),
        builtin::TemporalZonedDateTimePrototypeDaysInMonth,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().days_in_year_string()),
        builtin::TemporalZonedDateTimePrototypeDaysInYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().months_in_year_string()),
        builtin::TemporalZonedDateTimePrototypeMonthsInYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().in_leap_year_string()),
        builtin::TemporalZonedDateTimePrototypeInLeapYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().offset_nanoseconds_string()),
        builtin::TemporalZonedDateTimePrototypeOffsetNanoseconds,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().offset_string()),
        builtin::TemporalZonedDateTimePrototypeOffset,
        ADAPT,
    );
    simple_install_function(
        isolate,
        prototype,
        c"with".p(),
        builtin::TemporalZonedDateTimePrototypeWith,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"withCalendar".p(),
        builtin::TemporalZonedDateTimePrototypeWithCalendar,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"withPlainTime".p(),
        builtin::TemporalZonedDateTimePrototypeWithPlainTime,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"withTimeZone".p(),
        builtin::TemporalZonedDateTimePrototypeWithTimeZone,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"add".p(),
        builtin::TemporalZonedDateTimePrototypeAdd,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"subtract".p(),
        builtin::TemporalZonedDateTimePrototypeSubtract,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"until".p(),
        builtin::TemporalZonedDateTimePrototypeUntil,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"since".p(),
        builtin::TemporalZonedDateTimePrototypeSince,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"round".p(),
        builtin::TemporalZonedDateTimePrototypeRound,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"equals".p(),
        builtin::TemporalZonedDateTimePrototypeEquals,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toLocaleString".p(),
        builtin::TemporalZonedDateTimePrototypeToLocaleString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toString".p(),
        builtin::TemporalZonedDateTimePrototypeToString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toJSON".p(),
        builtin::TemporalZonedDateTimePrototypeToJSON,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"valueOf".p(),
        builtin::TemporalZonedDateTimePrototypeValueOf,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"startOfDay".p(),
        builtin::TemporalZonedDateTimePrototypeStartOfDay,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"getTimeZoneTransition".p(),
        builtin::TemporalZonedDateTimePrototypeGetTimeZoneTransition,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toInstant".p(),
        builtin::TemporalZonedDateTimePrototypeToInstant,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toPlainDate".p(),
        builtin::TemporalZonedDateTimePrototypeToPlainDate,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toPlainTime".p(),
        builtin::TemporalZonedDateTimePrototypeToPlainTime,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toPlainDateTime".p(),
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
        DirectHandle::from_handle(temporal),
        c"Duration".p(),
        instance_types::JS_TEMPORAL_DURATION_TYPE,
        size_of::<JSTemporalDuration>() as i32,
        0,
        DirectHandleJSReceiverNull::from_handle_the_hole(isolate.factory().the_hole_value()),
        builtin::TemporalDurationConstructor,
        0,
        DONT_ADAPT,
    );
    install_with_intrinsic_default_proto(isolate, obj_func, ContextField::JS_TEMPORAL_DURATION_FUNCTION_INDEX as i32);
    let prototype = <DirectHandle<JSObject>>::with_object(
        cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(obj_func.instance_prototype()),
        isolate,
    );
    install_to_string_tag_str(isolate, prototype, c"Temporal.Duration".p());
    simple_install_function(
        isolate,
        DirectHandle::from_direct_handle_js_function(obj_func),
        c"from".p(),
        builtin::TemporalDurationFrom,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        DirectHandle::from_direct_handle_js_function(obj_func),
        c"compare".p(),
        builtin::TemporalDurationCompare,
        2,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().years_string()),
        builtin::TemporalDurationPrototypeYears,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().months_string()),
        builtin::TemporalDurationPrototypeMonths,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().weeks_string()),
        builtin::TemporalDurationPrototypeWeeks,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().days_string()),
        builtin::TemporalDurationPrototypeDays,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().hours_string()),
        builtin::TemporalDurationPrototypeHours,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().minutes_string()),
        builtin::TemporalDurationPrototypeMinutes,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().seconds_string()),
        builtin::TemporalDurationPrototypeSeconds,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().milliseconds_string()),
        builtin::TemporalDurationPrototypeMilliseconds,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().microseconds_string()),
        builtin::TemporalDurationPrototypeMicroseconds,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().nanoseconds_string()),
        builtin::TemporalDurationPrototypeNanoseconds,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().sign_string()),
        builtin::TemporalDurationPrototypeSign,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().blank_string()),
        builtin::TemporalDurationPrototypeBlank,
        ADAPT,
    );
    simple_install_function(
        isolate,
        prototype,
        c"with".p(),
        builtin::TemporalDurationPrototypeWith,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"negated".p(),
        builtin::TemporalDurationPrototypeNegated,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"abs".p(),
        builtin::TemporalDurationPrototypeAbs,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"add".p(),
        builtin::TemporalDurationPrototypeAdd,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"subtract".p(),
        builtin::TemporalDurationPrototypeSubtract,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"round".p(),
        builtin::TemporalDurationPrototypeRound,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"total".p(),
        builtin::TemporalDurationPrototypeTotal,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toLocaleString".p(),
        builtin::TemporalDurationPrototypeToLocaleString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toString".p(),
        builtin::TemporalDurationPrototypeToString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toJSON".p(),
        builtin::TemporalDurationPrototypeToJSON,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"valueOf".p(),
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
        DirectHandle::from_handle(temporal),
        c"Instant".p(),
        instance_types::JS_TEMPORAL_INSTANT_TYPE,
        size_of::<JSTemporalInstant>() as i32,
        0,
        DirectHandleJSReceiverNull::from_handle_the_hole(isolate.factory().the_hole_value()),
        builtin::TemporalInstantConstructor,
        1,
        DONT_ADAPT,
    );
    install_with_intrinsic_default_proto(isolate, obj_func, ContextField::JS_TEMPORAL_INSTANT_FUNCTION_INDEX as i32);
    let prototype = <DirectHandle<JSObject>>::with_object(
        cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(obj_func.instance_prototype()),
        isolate,
    );
    install_to_string_tag_str(isolate, prototype, c"Temporal.Instant".p());
    simple_install_function(
        isolate,
        DirectHandle::from_direct_handle_js_function(obj_func),
        c"from".p(),
        builtin::TemporalInstantFrom,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        DirectHandle::from_direct_handle_js_function(obj_func),
        c"fromEpochMilliseconds".p(),
        builtin::TemporalInstantFromEpochMilliseconds,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        DirectHandle::from_direct_handle_js_function(obj_func),
        c"fromEpochNanoseconds".p(),
        builtin::TemporalInstantFromEpochNanoseconds,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        DirectHandle::from_direct_handle_js_function(obj_func),
        c"compare".p(),
        builtin::TemporalInstantCompare,
        2,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().epoch_milliseconds_string()),
        builtin::TemporalInstantPrototypeEpochMilliseconds,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().epoch_nanoseconds_string()),
        builtin::TemporalInstantPrototypeEpochNanoseconds,
        ADAPT,
    );
    simple_install_function(
        isolate,
        prototype,
        c"add".p(),
        builtin::TemporalInstantPrototypeAdd,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"subtract".p(),
        builtin::TemporalInstantPrototypeSubtract,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"until".p(),
        builtin::TemporalInstantPrototypeUntil,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"since".p(),
        builtin::TemporalInstantPrototypeSince,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"round".p(),
        builtin::TemporalInstantPrototypeRound,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"equals".p(),
        builtin::TemporalInstantPrototypeEquals,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toLocaleString".p(),
        builtin::TemporalInstantPrototypeToLocaleString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toString".p(),
        builtin::TemporalInstantPrototypeToString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toJSON".p(),
        builtin::TemporalInstantPrototypeToJSON,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"valueOf".p(),
        builtin::TemporalInstantPrototypeValueOf,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toZonedDateTimeISO".p(),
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
        DirectHandle::from_handle(temporal),
        c"PlainYearMonth".p(),
        instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE,
        size_of::<JSTemporalPlainYearMonth>() as i32,
        0,
        DirectHandleJSReceiverNull::from_handle_the_hole(isolate.factory().the_hole_value()),
        builtin::TemporalPlainYearMonthConstructor,
        2,
        DONT_ADAPT,
    );
    install_with_intrinsic_default_proto(
        isolate,
        obj_func,
        ContextField::JS_TEMPORAL_PLAIN_YEAR_MONTH_FUNCTION_INDEX as i32,
    );
    let prototype = <DirectHandle<JSObject>>::with_object(
        cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(obj_func.instance_prototype()),
        isolate,
    );
    install_to_string_tag_str(isolate, prototype, c"Temporal.PlainYearMonth".p());
    simple_install_function(
        isolate,
        DirectHandle::from_direct_handle_js_function(obj_func),
        c"from".p(),
        builtin::TemporalPlainYearMonthFrom,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        DirectHandle::from_direct_handle_js_function(obj_func),
        c"compare".p(),
        builtin::TemporalPlainYearMonthCompare,
        2,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().calendar_id_string()),
        builtin::TemporalPlainYearMonthPrototypeCalendarId,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().era_string()),
        builtin::TemporalPlainYearMonthPrototypeEra,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().era_year_string()),
        builtin::TemporalPlainYearMonthPrototypeEraYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().year_string()),
        builtin::TemporalPlainYearMonthPrototypeYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().month_string()),
        builtin::TemporalPlainYearMonthPrototypeMonth,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().month_code_string()),
        builtin::TemporalPlainYearMonthPrototypeMonthCode,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().days_in_year_string()),
        builtin::TemporalPlainYearMonthPrototypeDaysInYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().days_in_month_string()),
        builtin::TemporalPlainYearMonthPrototypeDaysInMonth,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().months_in_year_string()),
        builtin::TemporalPlainYearMonthPrototypeMonthsInYear,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().in_leap_year_string()),
        builtin::TemporalPlainYearMonthPrototypeInLeapYear,
        ADAPT,
    );
    simple_install_function(
        isolate,
        prototype,
        c"with".p(),
        builtin::TemporalPlainYearMonthPrototypeWith,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"add".p(),
        builtin::TemporalPlainYearMonthPrototypeAdd,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"subtract".p(),
        builtin::TemporalPlainYearMonthPrototypeSubtract,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"until".p(),
        builtin::TemporalPlainYearMonthPrototypeUntil,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"since".p(),
        builtin::TemporalPlainYearMonthPrototypeSince,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"equals".p(),
        builtin::TemporalPlainYearMonthPrototypeEquals,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toLocaleString".p(),
        builtin::TemporalPlainYearMonthPrototypeToLocaleString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toString".p(),
        builtin::TemporalPlainYearMonthPrototypeToString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toJSON".p(),
        builtin::TemporalPlainYearMonthPrototypeToJSON,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"valueOf".p(),
        builtin::TemporalPlainYearMonthPrototypeValueOf,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toPlainDate".p(),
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
        DirectHandle::from_handle(temporal),
        c"PlainMonthDay".p(),
        instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE,
        size_of::<JSTemporalPlainMonthDay>() as i32,
        0,
        DirectHandleJSReceiverNull::from_handle_the_hole(isolate.factory().the_hole_value()),
        builtin::TemporalPlainMonthDayConstructor,
        2,
        DONT_ADAPT,
    );
    install_with_intrinsic_default_proto(
        isolate,
        obj_func,
        ContextField::JS_TEMPORAL_PLAIN_MONTH_DAY_FUNCTION_INDEX as i32,
    );
    let prototype = <DirectHandle<JSObject>>::with_object(
        cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(obj_func.instance_prototype()),
        isolate,
    );
    install_to_string_tag_str(isolate, prototype, c"Temporal.PlainMonthDay".p());
    simple_install_function(
        isolate,
        DirectHandle::from_direct_handle_js_function(obj_func),
        c"from".p(),
        builtin::TemporalPlainMonthDayFrom,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().calendar_id_string()),
        builtin::TemporalPlainMonthDayPrototypeCalendarId,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().month_code_string()),
        builtin::TemporalPlainMonthDayPrototypeMonthCode,
        ADAPT,
    );
    simple_install_getter(
        isolate,
        prototype,
        DirectHandle::from_handle_internalized_string(isolate.factory().day_string()),
        builtin::TemporalPlainMonthDayPrototypeDay,
        ADAPT,
    );
    simple_install_function(
        isolate,
        prototype,
        c"with".p(),
        builtin::TemporalPlainMonthDayPrototypeWith,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"equals".p(),
        builtin::TemporalPlainMonthDayPrototypeEquals,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toLocaleString".p(),
        builtin::TemporalPlainMonthDayPrototypeToLocaleString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toString".p(),
        builtin::TemporalPlainMonthDayPrototypeToString,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toJSON".p(),
        builtin::TemporalPlainMonthDayPrototypeToJSON,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"valueOf".p(),
        builtin::TemporalPlainMonthDayPrototypeValueOf,
        0,
        DONT_ADAPT,
        DONT_ENUM,
    );
    simple_install_function(
        isolate,
        prototype,
        c"toPlainDate".p(),
        builtin::TemporalPlainMonthDayPrototypeToPlainDate,
        1,
        DONT_ADAPT,
        DONT_ENUM,
    );
    native_context.set_temporal_object(temporal.deref().base);
    temporal
}

/// The lazy Temporal accessors may be reached cross-realm, in which case the
/// current context is the caller's. Initialize Temporal in the holder's realm,
/// since the result is installed on the holder.
pub unsafe fn get_holder_native_context(info: Ptr<PropertyCallbackInfo<Value>>) -> Tagged<NativeContext> {
    let holder = Utils::open_direct_handle_object(info.holder().deref());
    *Ptr::to(&mut holder.get_creation_context()).value_move()
}

pub unsafe fn lazy_initialize_date_to_temporal_instant(
    name: Local<v8_primitive::Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) {
    let isolate = info.get_isolate().cast::<Isolate>();
    rt::object!(save = SaveAndSwitchContext::construct(isolate, Tagged::from_tagged(get_holder_native_context(info))));
    initialize_temporal(isolate);
    let function = <DirectHandle<JSFunction>>::from_handle(simple_create_function(
        isolate,
        DirectHandle::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"toTemporalInstant"))),
        builtin::DatePrototypeToTemporalInstant,
        0,
        DONT_ADAPT,
    ));
    Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_js_function(function));
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn lazy_initialize_date_to_temporal_instant_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    lazy_initialize_date_to_temporal_instant(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe fn lazy_initialize_global_this_temporal(
    name: Local<v8_primitive::Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) {
    let isolate = info.get_isolate().cast::<Isolate>();
    rt::object!(save = SaveAndSwitchContext::construct(isolate, Tagged::from_tagged(get_holder_native_context(info))));
    let temporal = <DirectHandle<JSObject>>::from_handle(initialize_temporal(isolate));
    Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_js_object(temporal));
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn lazy_initialize_global_this_temporal_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    lazy_initialize_global_this_temporal(rt::same_bytes(p0), Ptr::new(p1))
}

impl Bootstrapper {
    /// Triggers initialization of a lazily initialized part of the context,
    /// e.g. the Temporal object.
    pub unsafe fn initialize_lazy_part_of_context(
        &self,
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
                if !V8_FLAGS.harmony_temporal.to_value() {
                    return;
                }
                // Switch context since bootstrapper functions install constructors
                // into current context.
                rt::object!(
                    save = SaveAndSwitchContext::construct(self.isolate, Tagged::from_tagged(native_context.deref()))
                );
                // Initialize Temporal-related part of the native context. The value
                // of globalThis.Temporal remains unchanged (the user code might have
                // already replaced it with something else).
                initialize_temporal(self.isolate);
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
        &self,
        global_object: DirectHandle<JSGlobalObject>,
        empty_function: DirectHandle<JSFunction>,
    ) {
        // --- N a t i v e   C o n t e x t ---
        // Set extension and global object.
        self.native_context().set_extension(global_object.deref().base, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // Security setup: Set the security token of the native context to the global
        // object. This makes the security check between two different contexts fail
        // by default even in case of global object reinitialization.
        self.native_context().set_security_token(TaggedObject::from_tagged_impl(global_object.deref().base.base));
        let factory = self.isolate.factory();
        // -- C o n t e x t
        let meta_map = <DirectHandle<Map>>::with_object(self.native_context().meta_map(), self.isolate());
        let mut map = factory.new_map_with_meta_map(
            meta_map,
            instance_types::FUNCTION_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        map.set_native_context(self.native_context().deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.native_context().set_function_context_map(map.deref());
        map = factory.new_map_with_meta_map(
            meta_map,
            instance_types::CATCH_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        map.set_native_context(self.native_context().deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.native_context().set_catch_context_map(map.deref());
        map = factory.new_map_with_meta_map(
            meta_map,
            instance_types::WITH_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        map.set_native_context(self.native_context().deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.native_context().set_with_context_map(map.deref());
        map = factory.new_map_with_meta_map(
            meta_map,
            instance_types::DEBUG_EVALUATE_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        map.set_native_context(self.native_context().deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.native_context().set_debug_evaluate_context_map(map.deref());
        map = factory.new_map_with_meta_map(
            meta_map,
            instance_types::BLOCK_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        map.set_native_context(self.native_context().deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.native_context().set_block_context_map(map.deref());
        map = factory.new_map_with_meta_map(
            meta_map,
            instance_types::MODULE_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        map.set_native_context(self.native_context().deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.native_context().set_module_context_map(map.deref());
        map = factory.new_map_with_meta_map(
            meta_map,
            instance_types::AWAIT_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        map.set_native_context(self.native_context().deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.native_context().set_await_context_map(map.deref());
        map = factory.new_map_with_meta_map(
            meta_map,
            instance_types::SCRIPT_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        map.set_native_context(self.native_context().deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.native_context().set_script_context_map(map.deref());
        map = factory.new_map_with_meta_map(
            meta_map,
            instance_types::EVAL_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        map.set_native_context(self.native_context().deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.native_context().set_eval_context_map(map.deref());
        let script_context_table = <DirectHandle<ScriptContextTable>>::from_handle(factory.new_script_context_table());
        self.native_context().set_script_context_table(script_context_table.deref());
        self.install_global_this_binding();
        // --- O b j e c t ---
        let object_name = <DirectHandle<String>>::from_handle_internalized_string(factory.object_string());
        let object_function = <DirectHandle<JSFunction>>::from_handle(self.isolate.object_function());
        JSObject::add_property(
            self.isolate,
            DirectHandle::from_direct_handle_js_global_object(global_object),
            DirectHandle::from_direct_handle(object_name),
            DirectHandle::from_direct_handle_js_function(object_function),
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"assign".p(),
            builtin::ObjectAssign,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"getOwnPropertyDescriptor".p(),
            builtin::ObjectGetOwnPropertyDescriptor,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"getOwnPropertyDescriptors".p(),
            builtin::ObjectGetOwnPropertyDescriptors,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"getOwnPropertyNames".p(),
            builtin::ObjectGetOwnPropertyNames,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"getOwnPropertySymbols".p(),
            builtin::ObjectGetOwnPropertySymbols,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"hasOwn".p(),
            builtin::ObjectHasOwn,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"is".p(),
            builtin::ObjectIs,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"preventExtensions".p(),
            builtin::ObjectPreventExtensions,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"seal".p(),
            builtin::ObjectSeal,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"create".p(),
            builtin::ObjectCreate,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"defineProperties".p(),
            builtin::ObjectDefineProperties,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"defineProperty".p(),
            builtin::ObjectDefineProperty,
            3,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"freeze".p(),
            builtin::ObjectFreeze,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"getPrototypeOf".p(),
            builtin::ObjectGetPrototypeOf,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"setPrototypeOf".p(),
            builtin::ObjectSetPrototypeOf,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"isExtensible".p(),
            builtin::ObjectIsExtensible,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"isFrozen".p(),
            builtin::ObjectIsFrozen,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"isSealed".p(),
            builtin::ObjectIsSealed,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"keys".p(),
            builtin::ObjectKeys,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"entries".p(),
            builtin::ObjectEntries,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"fromEntries".p(),
            builtin::ObjectFromEntries,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"values".p(),
            builtin::ObjectValues,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(object_function),
            c"groupBy".p(),
            builtin::ObjectGroupBy,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_handle(self.isolate.initial_object_prototype()),
            c"__defineGetter__".p(),
            builtin::ObjectDefineGetter,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_handle(self.isolate.initial_object_prototype()),
            c"__defineSetter__".p(),
            builtin::ObjectDefineSetter,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_handle(self.isolate.initial_object_prototype()),
            c"hasOwnProperty".p(),
            builtin::ObjectPrototypeHasOwnProperty,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_handle(self.isolate.initial_object_prototype()),
            c"__lookupGetter__".p(),
            builtin::ObjectLookupGetter,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_handle(self.isolate.initial_object_prototype()),
            c"__lookupSetter__".p(),
            builtin::ObjectLookupSetter,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_handle(self.isolate.initial_object_prototype()),
            c"isPrototypeOf".p(),
            builtin::ObjectPrototypeIsPrototypeOf,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_handle(self.isolate.initial_object_prototype()),
            c"propertyIsEnumerable".p(),
            builtin::ObjectPrototypePropertyIsEnumerable,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let object_to_string = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            DirectHandle::from_handle(self.isolate.initial_object_prototype()),
            c"toString".p(),
            builtin::ObjectPrototypeToString,
            0,
            ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_object_to_string(object_to_string.deref());
        let object_value_of = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            DirectHandle::from_handle(self.isolate.initial_object_prototype()),
            c"valueOf".p(),
            builtin::ObjectPrototypeValueOf,
            0,
            ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_object_value_of_function(object_value_of.deref());
        simple_install_getter_setter(
            self.isolate,
            DirectHandle::from_handle(self.isolate.initial_object_prototype()),
            DirectHandle::from_handle_internalized_string(factory.proto_string()),
            builtin::ObjectPrototypeGetProto,
            builtin::ObjectPrototypeSetProto,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_handle(self.isolate.initial_object_prototype()),
            c"toLocaleString".p(),
            builtin::ObjectPrototypeToLocaleString,
            0,
            ADAPT,
            DONT_ENUM,
        );
        let global = <DirectHandle<JSObject>>::with_object(
            <Tagged<JSObject>>::from_tagged(self.native_context().global_object()),
            self.isolate(),
        );
        // --- F u n c t i o n ---
        let prototype = empty_function;
        let function_fun = install_function_str(
            self.isolate,
            global,
            c"Function".p(),
            instance_types::JS_FUNCTION_TYPE,
            JSFunctionWithPrototype::MIN_SIZE,
            0,
            DirectHandleJSReceiverNull::from_direct_handle_js_function(prototype),
            builtin::FunctionConstructor,
            1,
            DONT_ADAPT,
        );
        function_fun.set_prototype_or_initial_map(
            TaggedUnionMapJSReceiver::from_tagged(self.isolate.function_map().deref()),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        install_with_intrinsic_default_proto(self.isolate, function_fun, ContextField::FUNCTION_FUNCTION_INDEX as i32);
        self.native_context().set_function_prototype(Tagged::from_tagged(prototype.deref()));
        // Setup the methods on the %FunctionPrototype%.
        JSObject::add_property(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(prototype),
            DirectHandle::from_handle_internalized_string(factory.constructor_string()),
            DirectHandle::from_direct_handle_js_function(function_fun),
            DONT_ENUM,
        );
        let function_prototype_apply = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(prototype),
            c"apply".p(),
            builtin::FunctionPrototypeApply,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_function_prototype_apply(function_prototype_apply.deref());
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(prototype),
            c"bind".p(),
            builtin::FastFunctionPrototypeBind,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(prototype),
            c"call".p(),
            builtin::FunctionPrototypeCall,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let function_to_string = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(prototype),
            c"toString".p(),
            builtin::FunctionPrototypeToString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_function_to_string(function_to_string.deref());
        // Install the @@hasInstance function.
        let has_instance = <DirectHandle<JSFunction>>::from_handle(install_function_at_symbol(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(prototype),
            DirectHandle::from_handle(factory.has_instance_symbol()),
            c"[Symbol.hasInstance]".p(),
            builtin::FunctionPrototypeHasInstance,
            1,
            ADAPT,
            DONT_ENUM | DONT_DELETE | READ_ONLY,
        ));
        self.native_context().set_function_has_instance(has_instance.deref());
        // The .arguments and .caller getters are non-standard.
        simple_install_getter_setter(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(prototype),
            DirectHandle::from_handle_internalized_string(factory.arguments_string_2()),
            builtin::FunctionPrototypeLegacyArgumentsGetter,
            builtin::FunctionPrototypeLegacyArgumentsSetter,
        );
        simple_install_getter_setter(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(prototype),
            DirectHandle::from_handle_internalized_string(factory.caller_string()),
            builtin::FunctionPrototypeLegacyCallerGetter,
            builtin::FunctionPrototypeLegacyCallerSetter,
        );
        // Complete setting up function maps.
        self.isolate.function_map().set_constructor(
            TaggedObject::from_tagged_impl(function_fun.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.isolate.function_with_name_map().set_constructor(
            TaggedObject::from_tagged_impl(function_fun.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.isolate.function_with_readonly_prototype_map().set_constructor(
            TaggedObject::from_tagged_impl(function_fun.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.isolate.function_without_prototype_map().set_constructor(
            TaggedObject::from_tagged_impl(function_fun.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.isolate.class_function_map().set_constructor(
            TaggedObject::from_tagged_impl(function_fun.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // --- A r r a y ---
        // This seems a bit hackish, but we need to make sure Array.length is 1.
        let length: i32 = 1;
        let array_function = install_function_str(
            self.isolate,
            global,
            c"Array".p(),
            instance_types::JS_ARRAY_TYPE,
            JSArray::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_handle_js_object(self.isolate.initial_object_prototype()),
            builtin::ArrayConstructor,
            length,
            DONT_ADAPT,
        );
        let initial_map = <DirectHandle<Map>>::with_object(array_function.initial_map(), self.isolate());
        // This assert protects an optimization in
        // HGraphBuilder::JSArrayBuilder::EmitMapCode()
        // DCHECK(initial_map->elements_kind() == get_initial_fast_elements_kind());
        Map::ensure_descriptor_slack(self.isolate, initial_map, 1);
        let attribs = DONT_ENUM | DONT_DELETE;
        const { assert!(JSArray::LENGTH_DESCRIPTOR_INDEX == 0) };
        // Add length.
        let mut d = Descriptor::accessor_constant(
            DirectHandle::from_handle_internalized_string(factory.length_string()),
            DirectHandle::<Object, Handle<Object>>::from_handle_accessor_info(factory.array_length_accessor()),
            attribs,
        );
        initial_map.append_descriptor(self.isolate(), d.p());
        install_with_intrinsic_default_proto(self.isolate, array_function, ContextField::ARRAY_FUNCTION_INDEX as i32);
        install_species_getter(self.isolate, array_function);
        // Create the initial array map for Array.prototype which is required by
        // the used ArrayConstructorStub.
        // This is repeated after properly instantiating the Array.prototype.
        initialize_js_array_maps(
            self.isolate,
            DirectHandle::from_direct_handle_native_context(self.native_context()),
            initial_map,
        );
        // Set up %ArrayPrototype%.
        // The %ArrayPrototype% has TERMINAL_FAST_ELEMENTS_KIND in order to ensure
        // that constant functions stay constant after turning prototype to setup
        // mode and back.
        let proto = <DirectHandle<JSArray>>::from_handle(factory.new_js_array(
            0,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Old,
        ));
        JSFunction::set_prototype(self.isolate, array_function, DirectHandle::from_direct_handle_js_array(proto));
        self.native_context().set_initial_array_prototype(Tagged::from_tagged(proto.deref()));
        initialize_js_array_maps(
            self.isolate,
            DirectHandle::from_direct_handle_native_context(self.native_context()),
            direct_handle_tagged(array_function.initial_map(), self.isolate),
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(array_function),
            c"isArray".p(),
            builtin::ArrayIsArray,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(array_function),
            c"from".p(),
            builtin::ArrayFrom,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            DirectHandle::from_direct_handle_js_function(array_function),
            c"fromAsync".p(),
            builtin::ArrayFromAsync,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(array_function),
            c"of".p(),
            builtin::ArrayOf,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        set_constructor_instance_type(self.isolate, array_function, instance_types::JS_ARRAY_CONSTRUCTOR_TYPE);
        JSObject::add_property(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            DirectHandle::from_handle_internalized_string(factory.constructor_string()),
            DirectHandle::from_direct_handle_js_function(array_function),
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"at".p(),
            builtin::ArrayPrototypeAt,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"concat".p(),
            builtin::ArrayPrototypeConcat,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"copyWithin".p(),
            builtin::ArrayPrototypeCopyWithin,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"fill".p(),
            builtin::ArrayPrototypeFill,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"find".p(),
            builtin::ArrayPrototypeFind,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"findIndex".p(),
            builtin::ArrayPrototypeFindIndex,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"findLast".p(),
            builtin::ArrayPrototypeFindLast,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"findLastIndex".p(),
            builtin::ArrayPrototypeFindLastIndex,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"lastIndexOf".p(),
            builtin::ArrayPrototypeLastIndexOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"pop".p(),
            builtin::ArrayPrototypePop,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"push".p(),
            builtin::ArrayPrototypePush,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"reverse".p(),
            builtin::ArrayPrototypeReverse,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"shift".p(),
            builtin::ArrayPrototypeShift,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"unshift".p(),
            builtin::ArrayPrototypeUnshift,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"slice".p(),
            builtin::ArrayPrototypeSlice,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"sort".p(),
            builtin::ArrayPrototypeSort,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"splice".p(),
            builtin::ArrayPrototypeSplice,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"includes".p(),
            builtin::ArrayIncludes,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"indexOf".p(),
            builtin::ArrayIndexOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"join".p(),
            builtin::ArrayPrototypeJoin,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Set up iterator-related properties.
        let keys = <DirectHandle<JSFunction>>::from_handle(install_function_with_builtin_id(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"keys".p(),
            builtin::ArrayPrototypeKeys,
            0,
            ADAPT,
        ));
        self.native_context().set_array_keys_iterator(keys.deref());
        let entries = <DirectHandle<JSFunction>>::from_handle(install_function_with_builtin_id(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"entries".p(),
            builtin::ArrayPrototypeEntries,
            0,
            ADAPT,
        ));
        self.native_context().set_array_entries_iterator(entries.deref());
        let values = <DirectHandle<JSFunction>>::from_handle(install_function_with_builtin_id(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"values".p(),
            builtin::ArrayPrototypeValues,
            0,
            ADAPT,
        ));
        JSObject::add_property(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            DirectHandle::from_handle_symbol(factory.iterator_symbol()),
            DirectHandle::from_direct_handle_js_function(values),
            DONT_ENUM,
        );
        self.native_context().set_array_values_iterator(values.deref());
        let for_each_fun = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"forEach".p(),
            builtin::ArrayForEach,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_array_for_each_iterator(for_each_fun.deref());
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"filter".p(),
            builtin::ArrayFilter,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"flat".p(),
            builtin::ArrayPrototypeFlat,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"flatMap".p(),
            builtin::ArrayPrototypeFlatMap,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"map".p(),
            builtin::ArrayMap,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"every".p(),
            builtin::ArrayEvery,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"some".p(),
            builtin::ArraySome,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"reduce".p(),
            builtin::ArrayReduce,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"reduceRight".p(),
            builtin::ArrayReduceRight,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"toReversed".p(),
            builtin::ArrayPrototypeToReversed,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"toSorted".p(),
            builtin::ArrayPrototypeToSorted,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"toSpliced".p(),
            builtin::ArrayPrototypeToSpliced,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"with".p(),
            builtin::ArrayPrototypeWith,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"toLocaleString".p(),
            builtin::ArrayPrototypeToLocaleString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let array_prototype_to_string_fun = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            c"toString".p(),
            builtin::ArrayPrototypeToString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        let unscopables = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_with_null_proto());
        install_true_valued_property(self.isolate, unscopables, c"at".p());
        install_true_valued_property(self.isolate, unscopables, c"copyWithin".p());
        install_true_valued_property(self.isolate, unscopables, c"entries".p());
        install_true_valued_property(self.isolate, unscopables, c"fill".p());
        install_true_valued_property(self.isolate, unscopables, c"find".p());
        install_true_valued_property(self.isolate, unscopables, c"findIndex".p());
        install_true_valued_property(self.isolate, unscopables, c"findLast".p());
        install_true_valued_property(self.isolate, unscopables, c"findLastIndex".p());
        install_true_valued_property(self.isolate, unscopables, c"flat".p());
        install_true_valued_property(self.isolate, unscopables, c"flatMap".p());
        install_true_valued_property(self.isolate, unscopables, c"includes".p());
        install_true_valued_property(self.isolate, unscopables, c"keys".p());
        install_true_valued_property(self.isolate, unscopables, c"toReversed".p());
        install_true_valued_property(self.isolate, unscopables, c"toSorted".p());
        install_true_valued_property(self.isolate, unscopables, c"toSpliced".p());
        install_true_valued_property(self.isolate, unscopables, c"values".p());
        JSObject::migrate_slow_to_fast(unscopables, 0, c"Bootstrapping".p());
        JSObject::add_property(
            self.isolate,
            DirectHandle::from_direct_handle_js_array(proto),
            DirectHandle::from_handle_symbol(factory.unscopables_symbol()),
            DirectHandle::from_direct_handle_js_object(unscopables),
            DONT_ENUM | READ_ONLY,
        );
        let mut map = <DirectHandle<Map>>::with_object(proto.map(), self.isolate);
        Map::set_should_be_fast_prototype_map(map, true, self.isolate);
        let validity_cell = cast::<Cell, Union<Smi, Cell>, _, Handle_2<Cell>>(
            Map::get_or_create_prototype_chain_validity_cell(map, self.isolate(), Ptr::null()),
        );
        self.native_context().set_initial_array_prototype_validity_cell(validity_cell.deref());
        // --- A r r a y I t e r a t o r ---
        let iterator_prototype =
            <DirectHandle<JSObject>>::with_object(self.native_context().initial_iterator_prototype(), self.isolate());
        let array_iterator_prototype = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(self.isolate.object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::force_set_prototype(
            self.isolate(),
            array_iterator_prototype,
            DirectHandle::from_direct_handle_js_object(iterator_prototype),
        );
        check_ne!(
            array_iterator_prototype.map().base.base.ptr(),
            self.isolate.initial_object_prototype().map().base.base.ptr(),
            c"array_iterator_prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()"
        );
        array_iterator_prototype.map().set_instance_type(instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE);
        install_to_string_tag(
            self.isolate,
            array_iterator_prototype,
            DirectHandle::from_handle_internalized_string(factory.array_iterator_string()),
        );
        install_function_with_builtin_id(
            self.isolate,
            array_iterator_prototype,
            c"next".p(),
            builtin::ArrayIteratorPrototypeNext,
            0,
            ADAPT,
        );
        let array_iterator_function = create_function(
            self.isolate,
            DirectHandle::from_handle_internalized_string(factory.array_iterator_string()),
            instance_types::JS_ARRAY_ITERATOR_TYPE,
            size_of::<JSArrayIterator>() as i32,
            0,
            DirectHandleJSReceiverNull::from_direct_handle_js_object(array_iterator_prototype),
            builtin::Illegal,
            0,
            DONT_ADAPT,
        );
        array_iterator_function.shared().set_native(false);
        self.native_context().set_initial_array_iterator_map(array_iterator_function.initial_map());
        self.native_context().set_initial_array_iterator_prototype(array_iterator_prototype.deref());
        // --- N u m b e r ---
        let number_fun = install_function_str(
            self.isolate,
            global,
            c"Number".p(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            size_of::<JSPrimitiveWrapper>() as i32,
            0,
            DirectHandleJSReceiverNull::from_handle_js_object(self.isolate.initial_object_prototype()),
            builtin::NumberConstructor,
            1,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(self.isolate, number_fun, ContextField::NUMBER_FUNCTION_INDEX as i32);
        // Create the %NumberPrototype%
        let prototype = <DirectHandle<JSPrimitiveWrapper>>::from_handle(cast::<
            JSPrimitiveWrapper,
            JSObject,
            _,
            Handle_2<JSPrimitiveWrapper>,
        >(factory.new_js_object(
            number_fun,
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )));
        prototype
            .arrow()
            .arrow()
            .arrow()
            .set_value(TaggedUnion::from_tagged_smi(Smi::zero()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        JSFunction::set_prototype(
            self.isolate,
            number_fun,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
        );
        // Install the "constructor" property on the {prototype}.
        JSObject::add_property(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            DirectHandle::from_handle_internalized_string(factory.constructor_string()),
            DirectHandle::from_direct_handle_js_function(number_fun),
            DONT_ENUM,
        );
        // Install the Number.prototype methods.
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"toExponential".p(),
            builtin::NumberPrototypeToExponential,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"toFixed".p(),
            builtin::NumberPrototypeToFixed,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"toPrecision".p(),
            builtin::NumberPrototypeToPrecision,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"toString".p(),
            builtin::NumberPrototypeToString,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"valueOf".p(),
            builtin::NumberPrototypeValueOf,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"toLocaleString".p(),
            builtin::NumberPrototypeToLocaleString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Install the Number functions.
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(number_fun),
            c"isFinite".p(),
            builtin::NumberIsFinite,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(number_fun),
            c"isInteger".p(),
            builtin::NumberIsInteger,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(number_fun),
            c"isNaN".p(),
            builtin::NumberIsNaN,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(number_fun),
            c"isSafeInteger".p(),
            builtin::NumberIsSafeInteger,
            1,
            ADAPT,
            DONT_ENUM,
        );
        // Install Number.parseFloat and Global.parseFloat.
        let parse_float_fun = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(number_fun),
            c"parseFloat".p(),
            builtin::NumberParseFloat,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        JSObject::add_property_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_global_object(global_object),
            c"parseFloat".p(),
            DirectHandle::from_direct_handle_js_function(parse_float_fun),
            DONT_ENUM,
        );
        self.native_context().set_global_parse_float_fun(parse_float_fun.deref());
        // Install Number.parseInt and Global.parseInt.
        let parse_int_fun = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(number_fun),
            c"parseInt".p(),
            builtin::NumberParseInt,
            2,
            ADAPT,
            DONT_ENUM,
        ));
        JSObject::add_property_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_global_object(global_object),
            c"parseInt".p(),
            DirectHandle::from_direct_handle_js_function(parse_int_fun),
            DONT_ENUM,
        );
        self.native_context().set_global_parse_int_fun(parse_int_fun.deref());
        // Install Number constants
        let max_value: f64 = f64::MAX;
        let min_value: f64 = 5e-324;
        let eps: f64 = 2.220446049250313e-16;
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(number_fun),
            c"MAX_VALUE".p(),
            DirectHandle::from_handle_number(factory.new_number_young(max_value)),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(number_fun),
            c"MIN_VALUE".p(),
            DirectHandle::from_handle_number(factory.new_number_young(min_value)),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(number_fun),
            c"NaN".p(),
            DirectHandle::from_handle_heap_number(factory.nan_value()),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(number_fun),
            c"NEGATIVE_INFINITY".p(),
            DirectHandle::from_handle_number(factory.new_number_young(-f64::INFINITY)),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(number_fun),
            c"POSITIVE_INFINITY".p(),
            DirectHandle::from_handle_heap_number(factory.infinity_value()),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(number_fun),
            c"MAX_SAFE_INTEGER".p(),
            DirectHandle::from_handle_number(factory.new_number_young(MAX_SAFE_INTEGER)),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(number_fun),
            c"MIN_SAFE_INTEGER".p(),
            DirectHandle::from_handle_number(factory.new_number_young(MIN_SAFE_INTEGER)),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(number_fun),
            c"EPSILON".p(),
            DirectHandle::from_handle_number(factory.new_number_young(eps)),
        );
        install_constant(
            self.isolate,
            global,
            c"Infinity".p(),
            DirectHandle::from_handle_heap_number(factory.infinity_value()),
        );
        install_constant(self.isolate, global, c"NaN".p(), DirectHandle::from_handle_heap_number(factory.nan_value()));
        install_constant(
            self.isolate,
            global,
            c"undefined".p(),
            DirectHandle::from_handle_undefined(factory.undefined_value()),
        );
        // --- B o o l e a n ---
        let boolean_fun = install_function_str(
            self.isolate,
            global,
            c"Boolean".p(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            size_of::<JSPrimitiveWrapper>() as i32,
            0,
            DirectHandleJSReceiverNull::from_handle_js_object(self.isolate.initial_object_prototype()),
            builtin::BooleanConstructor,
            1,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(self.isolate, boolean_fun, ContextField::BOOLEAN_FUNCTION_INDEX as i32);
        // Create the %BooleanPrototype%
        let prototype = <DirectHandle<JSPrimitiveWrapper>>::from_handle(cast::<
            JSPrimitiveWrapper,
            JSObject,
            _,
            Handle_2<JSPrimitiveWrapper>,
        >(factory.new_js_object(
            boolean_fun,
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )));
        prototype.arrow().arrow().arrow().set_value(
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(self.isolate).false_value()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        JSFunction::set_prototype(
            self.isolate,
            boolean_fun,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
        );
        // Install the "constructor" property on the {prototype}.
        JSObject::add_property(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            DirectHandle::from_handle_internalized_string(factory.constructor_string()),
            DirectHandle::from_direct_handle_js_function(boolean_fun),
            DONT_ENUM,
        );
        // Install the Boolean.prototype methods.
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"toString".p(),
            builtin::BooleanPrototypeToString,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"valueOf".p(),
            builtin::BooleanPrototypeValueOf,
            0,
            ADAPT,
            DONT_ENUM,
        );
        // --- S t r i n g ---
        let string_fun = install_function_str(
            self.isolate,
            global,
            c"String".p(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            size_of::<JSPrimitiveWrapper>() as i32,
            0,
            DirectHandleJSReceiverNull::from_handle_js_object(self.isolate.initial_object_prototype()),
            builtin::StringConstructor,
            1,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(self.isolate, string_fun, ContextField::STRING_FUNCTION_INDEX as i32);
        let string_map =
            <DirectHandle<Map>>::with_object(self.native_context().string_function().initial_map(), self.isolate());
        string_map.set_elements_kind(ElementsKind::FAST_STRING_WRAPPER_ELEMENTS);
        Map::ensure_descriptor_slack(self.isolate, string_map, 1);
        let attribs = DONT_ENUM | DONT_DELETE | READ_ONLY;
        // Add length.
        let mut d = Descriptor::accessor_constant(
            DirectHandle::from_handle_internalized_string(factory.length_string()),
            DirectHandle::<Object, Handle<Object>>::from_handle_accessor_info(factory.string_length_accessor()),
            attribs,
        );
        string_map.append_descriptor(self.isolate(), d.p());
        // Install the String.fromCharCode function.
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(string_fun),
            c"fromCharCode".p(),
            builtin::StringFromCharCode,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Install the String.fromCodePoint function.
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(string_fun),
            c"fromCodePoint".p(),
            builtin::StringFromCodePoint,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Install the String.raw function.
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(string_fun),
            c"raw".p(),
            builtin::StringRaw,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Create the %StringPrototype%
        let prototype = <DirectHandle<JSPrimitiveWrapper>>::from_handle(cast::<
            JSPrimitiveWrapper,
            JSObject,
            _,
            Handle_2<JSPrimitiveWrapper>,
        >(factory.new_js_object(
            string_fun,
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )));
        prototype.arrow().arrow().arrow().set_value(
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(self.isolate).empty_string()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        JSFunction::set_prototype(
            self.isolate,
            string_fun,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
        );
        self.native_context().set_initial_string_prototype(Tagged::from_tagged(prototype.deref()));
        // Install the "constructor" property on the {prototype}.
        JSObject::add_property(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            DirectHandle::from_handle_internalized_string(factory.constructor_string()),
            DirectHandle::from_direct_handle_js_function(string_fun),
            DONT_ENUM,
        );
        // Install the String.prototype methods.
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"anchor".p(),
            builtin::StringPrototypeAnchor,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"at".p(),
            builtin::StringPrototypeAt,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"big".p(),
            builtin::StringPrototypeBig,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"blink".p(),
            builtin::StringPrototypeBlink,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"bold".p(),
            builtin::StringPrototypeBold,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"charAt".p(),
            builtin::StringPrototypeCharAt,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"charCodeAt".p(),
            builtin::StringPrototypeCharCodeAt,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"codePointAt".p(),
            builtin::StringPrototypeCodePointAt,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"concat".p(),
            builtin::StringPrototypeConcat,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"endsWith".p(),
            builtin::StringPrototypeEndsWith,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"fontcolor".p(),
            builtin::StringPrototypeFontcolor,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"fontsize".p(),
            builtin::StringPrototypeFontsize,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"fixed".p(),
            builtin::StringPrototypeFixed,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"includes".p(),
            builtin::StringPrototypeIncludes,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"indexOf".p(),
            builtin::StringPrototypeIndexOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"isWellFormed".p(),
            builtin::StringPrototypeIsWellFormed,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"italics".p(),
            builtin::StringPrototypeItalics,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"lastIndexOf".p(),
            builtin::StringPrototypeLastIndexOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"link".p(),
            builtin::StringPrototypeLink,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"localeCompare".p(),
            builtin::StringPrototypeLocaleCompareIntl,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"match".p(),
            builtin::StringPrototypeMatch,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"matchAll".p(),
            builtin::StringPrototypeMatchAll,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"normalize".p(),
            builtin::StringPrototypeNormalizeIntl,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"padEnd".p(),
            builtin::StringPrototypePadEnd,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"padStart".p(),
            builtin::StringPrototypePadStart,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"repeat".p(),
            builtin::StringPrototypeRepeat,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"replace".p(),
            builtin::StringPrototypeReplace,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"replaceAll".p(),
            builtin::StringPrototypeReplaceAll,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"search".p(),
            builtin::StringPrototypeSearch,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"slice".p(),
            builtin::StringPrototypeSlice,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"small".p(),
            builtin::StringPrototypeSmall,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"split".p(),
            builtin::StringPrototypeSplit,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"strike".p(),
            builtin::StringPrototypeStrike,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"sub".p(),
            builtin::StringPrototypeSub,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"substr".p(),
            builtin::StringPrototypeSubstr,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"substring".p(),
            builtin::StringPrototypeSubstring,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"sup".p(),
            builtin::StringPrototypeSup,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"startsWith".p(),
            builtin::StringPrototypeStartsWith,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"toString".p(),
            builtin::StringPrototypeToString,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"toWellFormed".p(),
            builtin::StringPrototypeToWellFormed,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"trim".p(),
            builtin::StringPrototypeTrim,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Install `String.prototype.trimStart` with `trimLeft` alias.
        let trim_start_fun = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"trimStart".p(),
            builtin::StringPrototypeTrimStart,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        JSObject::add_property_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"trimLeft".p(),
            DirectHandle::from_direct_handle_js_function(trim_start_fun),
            DONT_ENUM,
        );
        // Install `String.prototype.trimEnd` with `trimRight` alias.
        let trim_end_fun = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"trimEnd".p(),
            builtin::StringPrototypeTrimEnd,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        JSObject::add_property_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"trimRight".p(),
            DirectHandle::from_direct_handle_js_function(trim_end_fun),
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"toLocaleLowerCase".p(),
            builtin::StringPrototypeToLocaleLowerCase,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"toLocaleUpperCase".p(),
            builtin::StringPrototypeToLocaleUpperCase,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"toLowerCase".p(),
            builtin::StringPrototypeToLowerCaseIntl,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"toUpperCase".p(),
            builtin::StringPrototypeToUpperCaseIntl,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            c"valueOf".p(),
            builtin::StringPrototypeValueOf,
            0,
            ADAPT,
            DONT_ENUM,
        );
        install_function_at_symbol(
            self.isolate,
            DirectHandle::from_direct_handle_js_primitive_wrapper(prototype),
            DirectHandle::from_handle(factory.iterator_symbol()),
            c"[Symbol.iterator]".p(),
            builtin::StringPrototypeIterator,
            0,
            ADAPT,
            DONT_ENUM,
        );
        // --- S t r i n g I t e r a t o r ---
        let iterator_prototype =
            <DirectHandle<JSObject>>::with_object(self.native_context().initial_iterator_prototype(), self.isolate());
        let string_iterator_prototype = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(self.isolate.object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::force_set_prototype(
            self.isolate(),
            string_iterator_prototype,
            DirectHandle::from_direct_handle_js_object(iterator_prototype),
        );
        check_ne!(
            string_iterator_prototype.map().base.base.ptr(),
            self.isolate.initial_object_prototype().map().base.base.ptr(),
            c"string_iterator_prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()"
        );
        string_iterator_prototype.map().set_instance_type(instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE);
        install_to_string_tag_str(self.isolate, string_iterator_prototype, c"String Iterator".p());
        install_function_with_builtin_id(
            self.isolate,
            string_iterator_prototype,
            c"next".p(),
            builtin::StringIteratorPrototypeNext,
            0,
            ADAPT,
        );
        let string_iterator_function = create_function(
            self.isolate,
            DirectHandle::from_handle(factory.internalize_utf8_string(string_view::of(c"StringIterator"))),
            instance_types::JS_STRING_ITERATOR_TYPE,
            size_of::<JSStringIterator>() as i32,
            0,
            DirectHandleJSReceiverNull::from_direct_handle_js_object(string_iterator_prototype),
            builtin::Illegal,
            0,
            DONT_ADAPT,
        );
        string_iterator_function.shared().set_native(false);
        self.native_context().set_initial_string_iterator_map(string_iterator_function.initial_map());
        self.native_context().set_initial_string_iterator_prototype(string_iterator_prototype.deref());
        // --- S y m b o l ---
        let symbol_fun = install_function_str(
            self.isolate,
            global,
            c"Symbol".p(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            size_of::<JSPrimitiveWrapper>() as i32,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::SymbolConstructor,
            0,
            DONT_ADAPT,
        );
        self.native_context().set_symbol_function(symbol_fun.deref());
        // Install the Symbol.for and Symbol.keyFor functions.
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(symbol_fun),
            c"for".p(),
            builtin::SymbolFor,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(symbol_fun),
            c"keyFor".p(),
            builtin::SymbolKeyFor,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Install well-known symbols.
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(symbol_fun),
            c"asyncIterator".p(),
            DirectHandle::from_handle_symbol(factory.async_iterator_symbol()),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(symbol_fun),
            c"hasInstance".p(),
            DirectHandle::from_handle_symbol(factory.has_instance_symbol()),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(symbol_fun),
            c"isConcatSpreadable".p(),
            DirectHandle::from_handle_symbol(factory.is_concat_spreadable_symbol()),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(symbol_fun),
            c"iterator".p(),
            DirectHandle::from_handle_symbol(factory.iterator_symbol()),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(symbol_fun),
            c"match".p(),
            DirectHandle::from_handle_symbol(factory.match_symbol()),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(symbol_fun),
            c"matchAll".p(),
            DirectHandle::from_handle_symbol(factory.match_all_symbol()),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(symbol_fun),
            c"replace".p(),
            DirectHandle::from_handle_symbol(factory.replace_symbol()),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(symbol_fun),
            c"search".p(),
            DirectHandle::from_handle_symbol(factory.search_symbol()),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(symbol_fun),
            c"species".p(),
            DirectHandle::from_handle_symbol(factory.species_symbol()),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(symbol_fun),
            c"split".p(),
            DirectHandle::from_handle_symbol(factory.split_symbol()),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(symbol_fun),
            c"toPrimitive".p(),
            DirectHandle::from_handle_symbol(factory.to_primitive_symbol()),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(symbol_fun),
            c"toStringTag".p(),
            DirectHandle::from_handle_symbol(factory.to_string_tag_symbol()),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(symbol_fun),
            c"unscopables".p(),
            DirectHandle::from_handle_symbol(factory.unscopables_symbol()),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(symbol_fun),
            c"dispose".p(),
            DirectHandle::from_handle_symbol(factory.dispose_symbol()),
        );
        install_constant(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(symbol_fun),
            c"asyncDispose".p(),
            DirectHandle::from_handle_symbol(factory.async_dispose_symbol()),
        );
        // Setup %SymbolPrototype%.
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(symbol_fun.instance_prototype()),
            self.isolate(),
        );
        install_to_string_tag_str(self.isolate, prototype, c"Symbol".p());
        // Install the Symbol.prototype methods.
        install_function_with_builtin_id(
            self.isolate,
            prototype,
            c"toString".p(),
            builtin::SymbolPrototypeToString,
            0,
            ADAPT,
        );
        install_function_with_builtin_id(
            self.isolate,
            prototype,
            c"valueOf".p(),
            builtin::SymbolPrototypeValueOf,
            0,
            ADAPT,
        );
        // Install the Symbol.prototype.description getter.
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_string(factory.internalize_utf8_string(string_view::of(c"description"))),
            builtin::SymbolPrototypeDescriptionGetter,
            ADAPT,
        );
        // Install the @@toPrimitive function.
        install_function_at_symbol(
            self.isolate,
            prototype,
            DirectHandle::from_handle(factory.to_primitive_symbol()),
            c"[Symbol.toPrimitive]".p(),
            builtin::SymbolPrototypeToPrimitive,
            1,
            ADAPT,
            DONT_ENUM | READ_ONLY,
        );
        // --- D a t e ---
        let date_fun = install_function_str(
            self.isolate,
            global,
            c"Date".p(),
            instance_types::JS_DATE_TYPE,
            size_of::<JSDate>() as i32,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::DateConstructor,
            7,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(self.isolate, date_fun, ContextField::DATE_FUNCTION_INDEX as i32);
        // Install the Date.now, Date.parse and Date.UTC functions.
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(date_fun),
            c"now".p(),
            builtin::DateNow,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(date_fun),
            c"parse".p(),
            builtin::DateParse,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(date_fun),
            c"UTC".p(),
            builtin::DateUTC,
            7,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Setup %DatePrototype%.
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(date_fun.instance_prototype()),
            self.isolate(),
        );
        // Install the Date.prototype methods.
        simple_install_function(
            self.isolate,
            prototype,
            c"toString".p(),
            builtin::DatePrototypeToString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"toDateString".p(),
            builtin::DatePrototypeToDateString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"toTimeString".p(),
            builtin::DatePrototypeToTimeString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"toISOString".p(),
            builtin::DatePrototypeToISOString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let to_utc_string = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            prototype,
            c"toUTCString".p(),
            builtin::DatePrototypeToUTCString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        JSObject::add_property_str(
            self.isolate,
            prototype,
            c"toGMTString".p(),
            DirectHandle::from_direct_handle_js_function(to_utc_string),
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getDate".p(),
            builtin::DatePrototypeGetDate,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setDate".p(),
            builtin::DatePrototypeSetDate,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getDay".p(),
            builtin::DatePrototypeGetDay,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getFullYear".p(),
            builtin::DatePrototypeGetFullYear,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setFullYear".p(),
            builtin::DatePrototypeSetFullYear,
            3,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getHours".p(),
            builtin::DatePrototypeGetHours,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setHours".p(),
            builtin::DatePrototypeSetHours,
            4,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getMilliseconds".p(),
            builtin::DatePrototypeGetMilliseconds,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setMilliseconds".p(),
            builtin::DatePrototypeSetMilliseconds,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getMinutes".p(),
            builtin::DatePrototypeGetMinutes,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setMinutes".p(),
            builtin::DatePrototypeSetMinutes,
            3,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getMonth".p(),
            builtin::DatePrototypeGetMonth,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setMonth".p(),
            builtin::DatePrototypeSetMonth,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getSeconds".p(),
            builtin::DatePrototypeGetSeconds,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setSeconds".p(),
            builtin::DatePrototypeSetSeconds,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getTime".p(),
            builtin::DatePrototypeGetTime,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setTime".p(),
            builtin::DatePrototypeSetTime,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getTimezoneOffset".p(),
            builtin::DatePrototypeGetTimezoneOffset,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getUTCDate".p(),
            builtin::DatePrototypeGetUTCDate,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setUTCDate".p(),
            builtin::DatePrototypeSetUTCDate,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getUTCDay".p(),
            builtin::DatePrototypeGetUTCDay,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getUTCFullYear".p(),
            builtin::DatePrototypeGetUTCFullYear,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setUTCFullYear".p(),
            builtin::DatePrototypeSetUTCFullYear,
            3,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getUTCHours".p(),
            builtin::DatePrototypeGetUTCHours,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setUTCHours".p(),
            builtin::DatePrototypeSetUTCHours,
            4,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getUTCMilliseconds".p(),
            builtin::DatePrototypeGetUTCMilliseconds,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setUTCMilliseconds".p(),
            builtin::DatePrototypeSetUTCMilliseconds,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getUTCMinutes".p(),
            builtin::DatePrototypeGetUTCMinutes,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setUTCMinutes".p(),
            builtin::DatePrototypeSetUTCMinutes,
            3,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getUTCMonth".p(),
            builtin::DatePrototypeGetUTCMonth,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setUTCMonth".p(),
            builtin::DatePrototypeSetUTCMonth,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getUTCSeconds".p(),
            builtin::DatePrototypeGetUTCSeconds,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setUTCSeconds".p(),
            builtin::DatePrototypeSetUTCSeconds,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"valueOf".p(),
            builtin::DatePrototypeValueOf,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getYear".p(),
            builtin::DatePrototypeGetYear,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setYear".p(),
            builtin::DatePrototypeSetYear,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"toJSON".p(),
            builtin::DatePrototypeToJson,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"toLocaleString".p(),
            builtin::DatePrototypeToLocaleString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"toLocaleDateString".p(),
            builtin::DatePrototypeToLocaleDateString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"toLocaleTimeString".p(),
            builtin::DatePrototypeToLocaleTimeString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Install the @@toPrimitive function.
        install_function_at_symbol(
            self.isolate,
            prototype,
            DirectHandle::from_handle(factory.to_primitive_symbol()),
            c"[Symbol.toPrimitive]".p(),
            builtin::DatePrototypeToPrimitive,
            1,
            ADAPT,
            DONT_ENUM | READ_ONLY,
        );
        // -- P r o m i s e
        let promise_fun = install_function_str(
            self.isolate,
            global,
            c"Promise".p(),
            instance_types::JS_PROMISE_TYPE,
            (size_of::<JSPromise>() as i32).wrapping_add(Promise::EMBEDDER_FIELD_COUNT * EMBEDDER_DATA_SLOT_SIZE),
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::PromiseConstructor,
            1,
            ADAPT,
        );
        install_with_intrinsic_default_proto(self.isolate, promise_fun, ContextField::PROMISE_FUNCTION_INDEX as i32);
        install_species_getter(self.isolate, promise_fun);
        let promise_all = <DirectHandle<JSFunction>>::from_handle(install_function_with_builtin_id(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(promise_fun),
            c"all".p(),
            builtin::PromiseAll,
            1,
            ADAPT,
        ));
        self.native_context().set_promise_all(promise_all.deref());
        let promise_all_settled = <DirectHandle<JSFunction>>::from_handle(install_function_with_builtin_id(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(promise_fun),
            c"allSettled".p(),
            builtin::PromiseAllSettled,
            1,
            ADAPT,
        ));
        self.native_context().set_promise_all_settled(promise_all_settled.deref());
        let promise_any = <DirectHandle<JSFunction>>::from_handle(install_function_with_builtin_id(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(promise_fun),
            c"any".p(),
            builtin::PromiseAny,
            1,
            ADAPT,
        ));
        self.native_context().set_promise_any(promise_any.deref());
        install_function_with_builtin_id(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(promise_fun),
            c"race".p(),
            builtin::PromiseRace,
            1,
            ADAPT,
        );
        let promise_resolve = <DirectHandle<JSFunction>>::from_handle(install_function_with_builtin_id(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(promise_fun),
            c"resolve".p(),
            builtin::PromiseResolveTrampoline,
            1,
            ADAPT,
        ));
        self.native_context().set_promise_resolve(promise_resolve.deref());
        install_function_with_builtin_id(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(promise_fun),
            c"reject".p(),
            builtin::PromiseReject,
            1,
            ADAPT,
        );
        let fields = array::<DirectHandle<Name>, 3> {
            __elems: [
                <DirectHandle<Name>>::from_handle_internalized_string(factory.promise_string_2()),
                <DirectHandle<Name>>::from_handle_internalized_string(factory.resolve_string()),
                <DirectHandle<Name>>::from_handle_internalized_string(factory.reject_string()),
            ],
        };
        let result_map = create_literal_object_map_from_cache::<_, 3>(self.isolate, fields.p());
        self.native_context().set_promise_withresolvers_result_map(result_map.deref());
        install_function_with_builtin_id(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(promise_fun),
            c"withResolvers".p(),
            builtin::PromiseWithResolvers,
            0,
            ADAPT,
        );
        install_function_with_builtin_id(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(promise_fun),
            c"try".p(),
            builtin::PromiseTry,
            1,
            DONT_ADAPT,
        );
        set_constructor_instance_type(self.isolate, promise_fun, instance_types::JS_PROMISE_CONSTRUCTOR_TYPE);
        // Setup %PromisePrototype%.
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(promise_fun.instance_prototype()),
            self.isolate(),
        );
        self.native_context().set_promise_prototype(prototype.deref());
        install_to_string_tag(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.promise_string()),
        );
        let promise_then = <DirectHandle<JSFunction>>::from_handle(install_function_with_builtin_id(
            self.isolate,
            prototype,
            c"then".p(),
            builtin::PromisePrototypeThen,
            2,
            ADAPT,
        ));
        self.native_context().set_promise_then(promise_then.deref());
        let perform_promise_then = <DirectHandle<JSFunction>>::from_handle(simple_create_function(
            self.isolate,
            DirectHandle::from_handle_internalized_string(factory.empty_string()),
            builtin::PerformPromiseThenFunction,
            3,
            ADAPT,
        ));
        self.native_context().set_perform_promise_then(perform_promise_then.deref());
        install_function_with_builtin_id(
            self.isolate,
            prototype,
            c"catch".p(),
            builtin::PromisePrototypeCatch,
            1,
            ADAPT,
        );
        install_function_with_builtin_id(
            self.isolate,
            prototype,
            c"finally".p(),
            builtin::PromisePrototypeFinally,
            1,
            ADAPT,
        );
        rt::dcheck!(JSReceiver::has_fast_properties(&promise_fun));
        let prototype_map = <DirectHandle<Map>>::with_object(prototype.map(), self.isolate());
        Map::set_should_be_fast_prototype_map(prototype_map, true, self.isolate);
        check_ne!(
            prototype.map().base.base.ptr(),
            self.isolate.initial_object_prototype().map().base.base.ptr(),
            c"prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()"
        );
        prototype.map().set_instance_type(instance_types::JS_PROMISE_PROTOTYPE_TYPE);
        rt::dcheck!(JSReceiver::has_fast_properties(&promise_fun));
        // -- R e g E x p
        // Builtin functions for RegExp.prototype.
        let regexp_fun = install_function_str(
            self.isolate,
            global,
            c"RegExp".p(),
            instance_types::JS_REG_EXP_TYPE,
            JSRegExp::HEADER_SIZE + JSRegExp::IN_OBJECT_FIELD_COUNT * TAGGED_SIZE,
            JSRegExp::IN_OBJECT_FIELD_COUNT,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::RegExpConstructor,
            2,
            ADAPT,
        );
        install_with_intrinsic_default_proto(self.isolate, regexp_fun, ContextField::REGEXP_FUNCTION_INDEX as i32);
        // Setup %RegExpPrototype%.
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(regexp_fun.instance_prototype()),
            self.isolate(),
        );
        self.native_context().set_regexp_prototype(prototype.deref());
        let fun = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            prototype,
            c"exec".p(),
            builtin::RegExpPrototypeExec,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_regexp_exec_function(fun.deref());
        // DCHECK_EQ(JSRegExp::EXEC_FUNCTION_DESCRIPTOR_INDEX, prototype->map()->last_added().as_int());
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.dot_all_string()),
            builtin::RegExpPrototypeDotAllGetter,
            ADAPT,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.flags_string()),
            builtin::RegExpPrototypeFlagsGetter,
            ADAPT,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.global_string()),
            builtin::RegExpPrototypeGlobalGetter,
            ADAPT,
        );
        simple_install_getter(
            self.isolate(),
            prototype,
            DirectHandle::from_handle_internalized_string(factory.has_indices_string()),
            builtin::RegExpPrototypeHasIndicesGetter,
            ADAPT,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.ignore_case_string()),
            builtin::RegExpPrototypeIgnoreCaseGetter,
            ADAPT,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.multiline_string()),
            builtin::RegExpPrototypeMultilineGetter,
            ADAPT,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.source_string()),
            builtin::RegExpPrototypeSourceGetter,
            ADAPT,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.sticky_string()),
            builtin::RegExpPrototypeStickyGetter,
            ADAPT,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.unicode_string()),
            builtin::RegExpPrototypeUnicodeGetter,
            ADAPT,
        );
        simple_install_getter(
            self.isolate(),
            prototype,
            DirectHandle::from_handle_internalized_string(factory.unicode_sets_string()),
            builtin::RegExpPrototypeUnicodeSetsGetter,
            ADAPT,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"compile".p(),
            builtin::RegExpPrototypeCompile,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"toString".p(),
            builtin::RegExpPrototypeToString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"test".p(),
            builtin::RegExpPrototypeTest,
            1,
            ADAPT,
            DONT_ENUM,
        );
        let fun = <DirectHandle<JSFunction>>::from_handle(install_function_at_symbol(
            self.isolate,
            prototype,
            DirectHandle::from_handle(factory.match_symbol()),
            c"[Symbol.match]".p(),
            builtin::RegExpPrototypeMatch,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_regexp_match_function(fun.deref());
        // DCHECK_EQ(JSRegExp::SYMBOL_MATCH_FUNCTION_DESCRIPTOR_INDEX, prototype->map()->last_added().as_int());
        let fun = <DirectHandle<JSFunction>>::from_handle(install_function_at_symbol(
            self.isolate,
            prototype,
            DirectHandle::from_handle(factory.match_all_symbol()),
            c"[Symbol.matchAll]".p(),
            builtin::RegExpPrototypeMatchAll,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_regexp_match_all_function(fun.deref());
        // DCHECK_EQ(JSRegExp::SYMBOL_MATCH_ALL_FUNCTION_DESCRIPTOR_INDEX, prototype->map()->last_added().as_int());
        let fun = <DirectHandle<JSFunction>>::from_handle(install_function_at_symbol(
            self.isolate,
            prototype,
            DirectHandle::from_handle(factory.replace_symbol()),
            c"[Symbol.replace]".p(),
            builtin::RegExpPrototypeReplace,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_regexp_replace_function(fun.deref());
        // DCHECK_EQ(JSRegExp::SYMBOL_REPLACE_FUNCTION_DESCRIPTOR_INDEX, prototype->map()->last_added().as_int());
        let fun = <DirectHandle<JSFunction>>::from_handle(install_function_at_symbol(
            self.isolate,
            prototype,
            DirectHandle::from_handle(factory.search_symbol()),
            c"[Symbol.search]".p(),
            builtin::RegExpPrototypeSearch,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_regexp_search_function(fun.deref());
        // DCHECK_EQ(JSRegExp::SYMBOL_SEARCH_FUNCTION_DESCRIPTOR_INDEX, prototype->map()->last_added().as_int());
        let fun = <DirectHandle<JSFunction>>::from_handle(install_function_at_symbol(
            self.isolate,
            prototype,
            DirectHandle::from_handle(factory.split_symbol()),
            c"[Symbol.split]".p(),
            builtin::RegExpPrototypeSplit,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_regexp_split_function(fun.deref());
        // DCHECK_EQ(JSRegExp::SYMBOL_SPLIT_FUNCTION_DESCRIPTOR_INDEX, prototype->map()->last_added().as_int());
        let prototype_map = <DirectHandle<Map>>::with_object(prototype.map(), self.isolate());
        Map::set_should_be_fast_prototype_map(prototype_map, true, self.isolate);
        check_ne!(
            prototype_map.deref().base.base.ptr(),
            self.isolate.initial_object_prototype().map().base.base.ptr(),
            c"(*prototype_map).ptr() != isolate_->initial_object_prototype()->map().ptr()"
        );
        prototype_map.set_instance_type(instance_types::JS_REG_EXP_PROTOTYPE_TYPE);
        // Store the initial RegExp.prototype map. This is used in fast-path
        // checks. Do not alter the prototype after this point.
        self.native_context().set_regexp_prototype_map(prototype_map.deref());
        // RegExp getters and setters.

        install_species_getter(self.isolate, regexp_fun);
        // Static properties set by a successful match.

        simple_install_getter_setter(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(regexp_fun),
            DirectHandle::from_handle_internalized_string(factory.input_string()),
            builtin::RegExpInputGetter,
            builtin::RegExpInputSetter,
        );
        simple_install_getter_setter_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(regexp_fun),
            c"$_".p(),
            builtin::RegExpInputGetter,
            builtin::RegExpInputSetter,
        );
        simple_install_getter_setter_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(regexp_fun),
            c"lastMatch".p(),
            builtin::RegExpLastMatchGetter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(regexp_fun),
            c"$&".p(),
            builtin::RegExpLastMatchGetter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(regexp_fun),
            c"lastParen".p(),
            builtin::RegExpLastParenGetter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(regexp_fun),
            c"$+".p(),
            builtin::RegExpLastParenGetter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(regexp_fun),
            c"leftContext".p(),
            builtin::RegExpLeftContextGetter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(regexp_fun),
            c"$`".p(),
            builtin::RegExpLeftContextGetter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(regexp_fun),
            c"rightContext".p(),
            builtin::RegExpRightContextGetter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(regexp_fun),
            c"$'".p(),
            builtin::RegExpRightContextGetter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(regexp_fun),
            c"$1".p(),
            builtin::RegExpCapture1Getter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(regexp_fun),
            c"$2".p(),
            builtin::RegExpCapture2Getter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(regexp_fun),
            c"$3".p(),
            builtin::RegExpCapture3Getter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(regexp_fun),
            c"$4".p(),
            builtin::RegExpCapture4Getter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(regexp_fun),
            c"$5".p(),
            builtin::RegExpCapture5Getter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(regexp_fun),
            c"$6".p(),
            builtin::RegExpCapture6Getter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(regexp_fun),
            c"$7".p(),
            builtin::RegExpCapture7Getter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(regexp_fun),
            c"$8".p(),
            builtin::RegExpCapture8Getter,
            builtin::EmptyFunction1,
        );
        simple_install_getter_setter_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(regexp_fun),
            c"$9".p(),
            builtin::RegExpCapture9Getter,
            builtin::EmptyFunction1,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(regexp_fun),
            c"escape".p(),
            builtin::RegExpEscape,
            1,
            ADAPT,
            DONT_ENUM,
        );
        set_constructor_instance_type(self.isolate, regexp_fun, instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE);
        // DCHECK(regexp_fun->has_initial_map());
        let initial_map = <DirectHandle<Map>>::with_object(regexp_fun.initial_map(), self.isolate());
        // DCHECK_EQ(1, initial_map->get_in_object_properties());
        Map::ensure_descriptor_slack(self.isolate, initial_map, 1);
        // ECMA-262, section 15.10.7.5.
        let writable = DONT_ENUM | DONT_DELETE;
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(factory.last_index_string()),
            JSRegExp::LAST_INDEX_OFFSET,
            writable,
            Representation::tagged(),
            true,
        );
        initial_map.append_descriptor(self.isolate(), d.p());
        // Create the last match info.
        let last_match_info =
            RegExpMatchInfo::make(self.isolate(), RegExpMatchInfo::MIN_CAPACITY as i32, AllocationType::Young);
        self.native_context().set_regexp_last_match_info(last_match_info.deref());
        rt::dcheck!(JSReceiver::has_fast_properties(&regexp_fun));
        // --- R e g E x p S t r i n g  I t e r a t o r ---
        let iterator_prototype =
            <DirectHandle<JSObject>>::with_object(self.native_context().initial_iterator_prototype(), self.isolate());
        let regexp_string_iterator_prototype = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(self.isolate().object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::force_set_prototype(
            self.isolate(),
            regexp_string_iterator_prototype,
            DirectHandle::from_direct_handle_js_object(iterator_prototype),
        );
        install_to_string_tag_str(self.isolate(), regexp_string_iterator_prototype, c"RegExp String Iterator".p());
        simple_install_function(
            self.isolate(),
            regexp_string_iterator_prototype,
            c"next".p(),
            builtin::RegExpStringIteratorPrototypeNext,
            0,
            ADAPT,
            DONT_ENUM,
        );
        let regexp_string_iterator_function = create_function_str(
            self.isolate(),
            c"RegExpStringIterator".p(),
            instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE,
            size_of::<JSRegExpStringIterator>() as i32,
            0,
            DirectHandleJSReceiverNull::from_direct_handle_js_object(regexp_string_iterator_prototype),
            builtin::Illegal,
            0,
            DONT_ADAPT,
        );
        regexp_string_iterator_function.shared().set_native(false);
        self.native_context()
            .set_initial_regexp_string_iterator_prototype_map(regexp_string_iterator_function.initial_map());
        // -- E r r o r
        install_error(
            self.isolate,
            global,
            DirectHandle::from_handle_internalized_string(factory.error_string()),
            ContextField::ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- A g g r e g a t e E r r o r
        install_error(
            self.isolate,
            global,
            DirectHandle::from_handle_internalized_string(factory.aggregate_error_string()),
            ContextField::AGGREGATE_ERROR_FUNCTION_INDEX as i32,
            builtin::AggregateErrorConstructor,
            2,
        );
        // -- E v a l E r r o r
        install_error(
            self.isolate,
            global,
            DirectHandle::from_handle_internalized_string(factory.eval_error_string()),
            ContextField::EVAL_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- R a n g e E r r o r
        install_error(
            self.isolate,
            global,
            DirectHandle::from_handle_internalized_string(factory.range_error_string()),
            ContextField::RANGE_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- R e f e r e n c e E r r o r
        install_error(
            self.isolate,
            global,
            DirectHandle::from_handle_internalized_string(factory.reference_error_string()),
            ContextField::REFERENCE_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- S y n t a x E r r o r
        install_error(
            self.isolate,
            global,
            DirectHandle::from_handle_internalized_string(factory.syntax_error_string()),
            ContextField::SYNTAX_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- T y p e E r r o r
        install_error(
            self.isolate,
            global,
            DirectHandle::from_handle_internalized_string(factory.type_error_string()),
            ContextField::TYPE_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- U R I E r r o r
        install_error(
            self.isolate,
            global,
            DirectHandle::from_handle_internalized_string(factory.uri_error_string()),
            ContextField::URI_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- S u p p r e s s e d E r r o r
        install_error(
            self.isolate,
            global,
            DirectHandle::from_handle_internalized_string(factory.suppressed_error_string()),
            ContextField::SUPPRESSED_ERROR_FUNCTION_INDEX as i32,
            builtin::SuppressedErrorConstructor,
            3,
        );
        // Initialize the embedder data slot.
        // TODO(ishell): microtask queue pointer will be moved from native context
        // to the embedder data array so we don't need an empty embedder data array.
        let embedder_data = factory.new_embedder_data_array(5);
        self.native_context().set_embedder_data(embedder_data.deref().base);
        // -- g l o b a l T h i s
        let global_proxy =
            <DirectHandle<JSGlobalProxy>>::with_object(self.native_context().global_proxy(), self.isolate);
        JSObject::add_property(
            self.isolate,
            global,
            DirectHandle::from_handle_internalized_string(factory.global_this_string()),
            DirectHandle::from_direct_handle_js_global_proxy(global_proxy),
            DONT_ENUM,
        );
        // -- J S O N
        let raw_json_map = <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
            instance_types::JS_RAW_JSON_TYPE,
            (size_of::<JSRawJson>() as i32).wrapping_add(TAGGED_SIZE),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            1,
            AllocationType::Map,
        ));
        Map::ensure_descriptor_slack(self.isolate, raw_json_map, 1);
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(factory.raw_json_string()),
            size_of::<JSRawJson>() as i32,
            NONE,
            Representation::tagged(),
            true,
        );
        raw_json_map.append_descriptor(self.isolate(), d.p());
        Map::set_prototype_isolate(
            self.isolate(),
            raw_json_map,
            DirectHandle::from_handle_null(factory.null_value()),
            true,
        );
        raw_json_map.set_constructor(
            TaggedObject::from_tagged_impl(self.native_context().object_function().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.native_context().set_js_raw_json_map(raw_json_map.deref());
        let json_object = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(self.isolate.object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::add_property_str(
            self.isolate,
            global,
            c"JSON".p(),
            DirectHandle::from_direct_handle_js_object(json_object),
            DONT_ENUM,
        );
        simple_install_function(self.isolate, json_object, c"parse".p(), builtin::JsonParse, 2, DONT_ADAPT, DONT_ENUM);
        simple_install_function(
            self.isolate,
            json_object,
            c"stringify".p(),
            builtin::JsonStringify,
            3,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(self.isolate, json_object, c"rawJSON".p(), builtin::JsonRawJson, 1, ADAPT, DONT_ENUM);
        simple_install_function(
            self.isolate,
            json_object,
            c"isRawJSON".p(),
            builtin::JsonIsRawJson,
            1,
            ADAPT,
            DONT_ENUM,
        );
        install_to_string_tag_str(self.isolate, json_object, c"JSON".p());
        self.native_context().set_json_object(json_object.deref());
        // -- M a t h
        let math = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(self.isolate.object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::add_property_str(
            self.isolate,
            global,
            c"Math".p(),
            DirectHandle::from_direct_handle_js_object(math),
            DONT_ENUM,
        );
        simple_install_function(self.isolate, math, c"abs".p(), builtin::MathAbs, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"acos".p(), builtin::MathAcos, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"acosh".p(), builtin::MathAcosh, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"asin".p(), builtin::MathAsin, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"asinh".p(), builtin::MathAsinh, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"atan".p(), builtin::MathAtan, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"atanh".p(), builtin::MathAtanh, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"atan2".p(), builtin::MathAtan2, 2, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"ceil".p(), builtin::MathCeil, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"cbrt".p(), builtin::MathCbrt, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"expm1".p(), builtin::MathExpm1, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"clz32".p(), builtin::MathClz32, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"cos".p(), builtin::MathCos, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"cosh".p(), builtin::MathCosh, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"exp".p(), builtin::MathExp, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"floor".p(), builtin::MathFloor, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"f16round".p(), builtin::MathF16round, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"fround".p(), builtin::MathFround, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"hypot".p(), builtin::MathHypot, 2, DONT_ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"imul".p(), builtin::MathImul, 2, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"log".p(), builtin::MathLog, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"log1p".p(), builtin::MathLog1p, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"log2".p(), builtin::MathLog2, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"log10".p(), builtin::MathLog10, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"max".p(), builtin::MathMax, 2, DONT_ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"min".p(), builtin::MathMin, 2, DONT_ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"pow".p(), builtin::MathPow, 2, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"random".p(), builtin::MathRandom, 0, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"round".p(), builtin::MathRound, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"sign".p(), builtin::MathSign, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"sin".p(), builtin::MathSin, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"sinh".p(), builtin::MathSinh, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"sqrt".p(), builtin::MathSqrt, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"sumPrecise".p(), builtin::MathSumPrecise, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"tan".p(), builtin::MathTan, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"tanh".p(), builtin::MathTanh, 1, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, math, c"trunc".p(), builtin::MathTrunc, 1, ADAPT, DONT_ENUM);
        // Install math constants.
        let e = exp(1.0);
        let pi: f64 = 3.1415926535897932;
        install_constant(self.isolate, math, c"E".p(), DirectHandle::from_handle_number(factory.new_number_young(e)));
        install_constant(
            self.isolate,
            math,
            c"LN10".p(),
            DirectHandle::from_handle_number(factory.new_number_young(ieee754::log(10.0))),
        );
        install_constant(
            self.isolate,
            math,
            c"LN2".p(),
            DirectHandle::from_handle_number(factory.new_number_young(ieee754::log(2.0))),
        );
        install_constant(
            self.isolate,
            math,
            c"LOG10E".p(),
            DirectHandle::from_handle_number(factory.new_number_young(log10(e))),
        );
        install_constant(
            self.isolate,
            math,
            c"LOG2E".p(),
            DirectHandle::from_handle_number(factory.new_number_young(log2(e))),
        );
        install_constant(self.isolate, math, c"PI".p(), DirectHandle::from_handle_number(factory.new_number_young(pi)));
        install_constant(
            self.isolate,
            math,
            c"SQRT1_2".p(),
            DirectHandle::from_handle_number(factory.new_number_young(rt::math::sqrt(0.5f64))),
        );
        install_constant(
            self.isolate,
            math,
            c"SQRT2".p(),
            DirectHandle::from_handle_number(factory.new_number_young(rt::math::sqrt(2.0f64))),
        );
        install_to_string_tag_str(self.isolate, math, c"Math".p());
        // -- I n t l
        let intl = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(self.isolate.object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::add_property_str(
            self.isolate,
            global,
            c"Intl".p(),
            DirectHandle::from_direct_handle_js_object(intl),
            DONT_ENUM,
        );
        // https://tc39.es/ecma402/#sec-Intl-toStringTag
        // The initial value of the @@toStringTag property is the string value
        // *"Intl"*.
        install_to_string_tag_str(self.isolate, intl, c"Intl".p());
        simple_install_function(
            self.isolate(),
            intl,
            c"getCanonicalLocales".p(),
            builtin::IntlGetCanonicalLocales,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            intl,
            c"supportedValuesOf".p(),
            builtin::IntlSupportedValuesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- D a t e T i m e F o r m a t
        let date_time_format_constructor = install_function_str(
            self.isolate,
            intl,
            c"DateTimeFormat".p(),
            instance_types::JS_DATE_TIME_FORMAT_TYPE,
            JSDateTimeFormat::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::DateTimeFormatConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            self.isolate,
            date_time_format_constructor,
            ContextField::INTL_DATE_TIME_FORMAT_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            self.isolate(),
            DirectHandle::from_direct_handle_js_function(date_time_format_constructor),
            c"supportedLocalesOf".p(),
            builtin::DateTimeFormatSupportedLocalesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSAny, _, Tagged<JSObject>>(date_time_format_constructor.prototype()),
            self.isolate,
        );
        install_to_string_tag_str(self.isolate, prototype, c"Intl.DateTimeFormat".p());
        simple_install_function(
            self.isolate,
            prototype,
            c"resolvedOptions".p(),
            builtin::DateTimeFormatPrototypeResolvedOptions,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"formatToParts".p(),
            builtin::DateTimeFormatPrototypeFormatToParts,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.format_string()),
            builtin::DateTimeFormatPrototypeFormat,
            DONT_ADAPT,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"formatRange".p(),
            builtin::DateTimeFormatPrototypeFormatRange,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"formatRangeToParts".p(),
            builtin::DateTimeFormatPrototypeFormatRangeToParts,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- N u m b e r F o r m a t
        let number_format_constructor = install_function_str(
            self.isolate,
            intl,
            c"NumberFormat".p(),
            instance_types::JS_NUMBER_FORMAT_TYPE,
            JSNumberFormat::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::NumberFormatConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            self.isolate,
            number_format_constructor,
            ContextField::INTL_NUMBER_FORMAT_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            self.isolate(),
            DirectHandle::from_direct_handle_js_function(number_format_constructor),
            c"supportedLocalesOf".p(),
            builtin::NumberFormatSupportedLocalesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSAny, _, Tagged<JSObject>>(number_format_constructor.prototype()),
            self.isolate,
        );
        install_to_string_tag_str(self.isolate, prototype, c"Intl.NumberFormat".p());
        simple_install_function(
            self.isolate,
            prototype,
            c"resolvedOptions".p(),
            builtin::NumberFormatPrototypeResolvedOptions,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"formatToParts".p(),
            builtin::NumberFormatPrototypeFormatToParts,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.format_string()),
            builtin::NumberFormatPrototypeFormatNumber,
            DONT_ADAPT,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"formatRange".p(),
            builtin::NumberFormatPrototypeFormatRange,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"formatRangeToParts".p(),
            builtin::NumberFormatPrototypeFormatRangeToParts,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- C o l l a t o r
        let collator_constructor = install_function_str(
            self.isolate,
            intl,
            c"Collator".p(),
            instance_types::JS_COLLATOR_TYPE,
            JSCollator::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::CollatorConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            self.isolate,
            collator_constructor,
            ContextField::INTL_COLLATOR_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            self.isolate(),
            DirectHandle::from_direct_handle_js_function(collator_constructor),
            c"supportedLocalesOf".p(),
            builtin::CollatorSupportedLocalesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSAny, _, Tagged<JSObject>>(collator_constructor.prototype()),
            self.isolate,
        );
        install_to_string_tag_str(self.isolate, prototype, c"Intl.Collator".p());
        simple_install_function(
            self.isolate,
            prototype,
            c"resolvedOptions".p(),
            builtin::CollatorPrototypeResolvedOptions,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.compare_string()),
            builtin::CollatorPrototypeCompare,
            DONT_ADAPT,
        );
        // -- V 8 B r e a k I t e r a t o r
        let v8_break_iterator_constructor = install_function_str(
            self.isolate,
            intl,
            c"v8BreakIterator".p(),
            instance_types::JS_V8_BREAK_ITERATOR_TYPE,
            JSV8BreakIterator::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::V8BreakIteratorConstructor,
            0,
            DONT_ADAPT,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(v8_break_iterator_constructor),
            c"supportedLocalesOf".p(),
            builtin::V8BreakIteratorSupportedLocalesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSAny, _, Tagged<JSObject>>(v8_break_iterator_constructor.prototype()),
            self.isolate,
        );
        install_to_string_tag(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.object_string()),
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"resolvedOptions".p(),
            builtin::V8BreakIteratorPrototypeResolvedOptions,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.adopt_text_string()),
            builtin::V8BreakIteratorPrototypeAdoptText,
            DONT_ADAPT,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.first_string()),
            builtin::V8BreakIteratorPrototypeFirst,
            DONT_ADAPT,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.next_string()),
            builtin::V8BreakIteratorPrototypeNext,
            DONT_ADAPT,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.current_string()),
            builtin::V8BreakIteratorPrototypeCurrent,
            DONT_ADAPT,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.break_type_string()),
            builtin::V8BreakIteratorPrototypeBreakType,
            DONT_ADAPT,
        );
        // -- P l u r a l R u l e s
        let plural_rules_constructor = install_function_str(
            self.isolate,
            intl,
            c"PluralRules".p(),
            instance_types::JS_PLURAL_RULES_TYPE,
            JSPluralRules::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::PluralRulesConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            self.isolate,
            plural_rules_constructor,
            ContextField::INTL_PLURAL_RULES_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            self.isolate(),
            DirectHandle::from_direct_handle_js_function(plural_rules_constructor),
            c"supportedLocalesOf".p(),
            builtin::PluralRulesSupportedLocalesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSAny, _, Tagged<JSObject>>(plural_rules_constructor.prototype()),
            self.isolate,
        );
        install_to_string_tag_str(self.isolate, prototype, c"Intl.PluralRules".p());
        simple_install_function(
            self.isolate,
            prototype,
            c"resolvedOptions".p(),
            builtin::PluralRulesPrototypeResolvedOptions,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"select".p(),
            builtin::PluralRulesPrototypeSelect,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"selectRange".p(),
            builtin::PluralRulesPrototypeSelectRange,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- R e l a t i v e T i m e F o r m a t
        let relative_time_format_fun = install_function_str(
            self.isolate(),
            intl,
            c"RelativeTimeFormat".p(),
            instance_types::JS_RELATIVE_TIME_FORMAT_TYPE,
            JSRelativeTimeFormat::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::RelativeTimeFormatConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            self.isolate,
            relative_time_format_fun,
            ContextField::INTL_RELATIVE_TIME_FORMAT_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            self.isolate(),
            DirectHandle::from_direct_handle_js_function(relative_time_format_fun),
            c"supportedLocalesOf".p(),
            builtin::RelativeTimeFormatSupportedLocalesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Setup %RelativeTimeFormatPrototype%.
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(relative_time_format_fun.instance_prototype()),
            self.isolate(),
        );
        install_to_string_tag_str(self.isolate(), prototype, c"Intl.RelativeTimeFormat".p());
        simple_install_function(
            self.isolate(),
            prototype,
            c"resolvedOptions".p(),
            builtin::RelativeTimeFormatPrototypeResolvedOptions,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"format".p(),
            builtin::RelativeTimeFormatPrototypeFormat,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"formatToParts".p(),
            builtin::RelativeTimeFormatPrototypeFormatToParts,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- L i s t F o r m a t
        let list_format_fun = install_function_str(
            self.isolate(),
            intl,
            c"ListFormat".p(),
            instance_types::JS_LIST_FORMAT_TYPE,
            JSListFormat::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::ListFormatConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            self.isolate,
            list_format_fun,
            ContextField::INTL_LIST_FORMAT_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            self.isolate(),
            DirectHandle::from_direct_handle_js_function(list_format_fun),
            c"supportedLocalesOf".p(),
            builtin::ListFormatSupportedLocalesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Setup %ListFormatPrototype%.
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(list_format_fun.instance_prototype()),
            self.isolate(),
        );
        install_to_string_tag_str(self.isolate(), prototype, c"Intl.ListFormat".p());
        simple_install_function(
            self.isolate(),
            prototype,
            c"resolvedOptions".p(),
            builtin::ListFormatPrototypeResolvedOptions,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"format".p(),
            builtin::ListFormatPrototypeFormat,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"formatToParts".p(),
            builtin::ListFormatPrototypeFormatToParts,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- L o c a l e
        let locale_fun = install_function_str(
            self.isolate(),
            intl,
            c"Locale".p(),
            instance_types::JS_LOCALE_TYPE,
            JSLocale::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::LocaleConstructor,
            1,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            self.isolate(),
            locale_fun,
            ContextField::INTL_LOCALE_FUNCTION_INDEX as i32,
        );
        // Setup %LocalePrototype%.
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(locale_fun.instance_prototype()),
            self.isolate(),
        );
        install_to_string_tag_str(self.isolate(), prototype, c"Intl.Locale".p());
        simple_install_function(
            self.isolate(),
            prototype,
            c"toString".p(),
            builtin::LocalePrototypeToString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"maximize".p(),
            builtin::LocalePrototypeMaximize,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"minimize".p(),
            builtin::LocalePrototypeMinimize,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Base locale getters.
        simple_install_getter(
            self.isolate(),
            prototype,
            DirectHandle::from_handle_internalized_string(factory.language_string()),
            builtin::LocalePrototypeLanguage,
            ADAPT,
        );
        simple_install_getter(
            self.isolate(),
            prototype,
            DirectHandle::from_handle_internalized_string(factory.script_string_2()),
            builtin::LocalePrototypeScript,
            ADAPT,
        );
        simple_install_getter(
            self.isolate(),
            prototype,
            DirectHandle::from_handle_internalized_string(factory.region_string()),
            builtin::LocalePrototypeRegion,
            ADAPT,
        );
        simple_install_getter(
            self.isolate(),
            prototype,
            DirectHandle::from_handle_internalized_string(factory.variants_string()),
            builtin::LocalePrototypeVariants,
            ADAPT,
        );
        simple_install_getter(
            self.isolate(),
            prototype,
            DirectHandle::from_handle_internalized_string(factory.base_name_string()),
            builtin::LocalePrototypeBaseName,
            ADAPT,
        );
        // Unicode extension getters.
        simple_install_getter(
            self.isolate(),
            prototype,
            DirectHandle::from_handle_internalized_string(factory.calendar_string()),
            builtin::LocalePrototypeCalendar,
            ADAPT,
        );
        simple_install_getter(
            self.isolate(),
            prototype,
            DirectHandle::from_handle_internalized_string(factory.case_first_string()),
            builtin::LocalePrototypeCaseFirst,
            ADAPT,
        );
        simple_install_getter(
            self.isolate(),
            prototype,
            DirectHandle::from_handle_internalized_string(factory.collation_string()),
            builtin::LocalePrototypeCollation,
            ADAPT,
        );
        simple_install_getter(
            self.isolate(),
            prototype,
            DirectHandle::from_handle_internalized_string(factory.first_day_of_week_string()),
            builtin::LocalePrototypeFirstDayOfWeek,
            ADAPT,
        );
        simple_install_getter(
            self.isolate(),
            prototype,
            DirectHandle::from_handle_internalized_string(factory.hour_cycle_string()),
            builtin::LocalePrototypeHourCycle,
            ADAPT,
        );
        simple_install_getter(
            self.isolate(),
            prototype,
            DirectHandle::from_handle_internalized_string(factory.numeric_string()),
            builtin::LocalePrototypeNumeric,
            ADAPT,
        );
        simple_install_getter(
            self.isolate(),
            prototype,
            DirectHandle::from_handle_internalized_string(factory.numbering_system_string()),
            builtin::LocalePrototypeNumberingSystem,
            ADAPT,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"getCalendars".p(),
            builtin::LocalePrototypeGetCalendars,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"getCollations".p(),
            builtin::LocalePrototypeGetCollations,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"getHourCycles".p(),
            builtin::LocalePrototypeGetHourCycles,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"getNumberingSystems".p(),
            builtin::LocalePrototypeGetNumberingSystems,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"getTimeZones".p(),
            builtin::LocalePrototypeGetTimeZones,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"getTextInfo".p(),
            builtin::LocalePrototypeGetTextInfo,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"getWeekInfo".p(),
            builtin::LocalePrototypeGetWeekInfo,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- D i s p l a y N a m e s
        let display_names_fun = install_function_str(
            self.isolate(),
            intl,
            c"DisplayNames".p(),
            instance_types::JS_DISPLAY_NAMES_TYPE,
            JSDisplayNames::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::DisplayNamesConstructor,
            2,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            self.isolate(),
            display_names_fun,
            ContextField::INTL_DISPLAY_NAMES_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            self.isolate(),
            DirectHandle::from_direct_handle_js_function(display_names_fun),
            c"supportedLocalesOf".p(),
            builtin::DisplayNamesSupportedLocalesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Setup %DisplayNamesPrototype%.
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(display_names_fun.instance_prototype()),
            self.isolate(),
        );
        install_to_string_tag_str(self.isolate(), prototype, c"Intl.DisplayNames".p());
        simple_install_function(
            self.isolate(),
            prototype,
            c"resolvedOptions".p(),
            builtin::DisplayNamesPrototypeResolvedOptions,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"of".p(),
            builtin::DisplayNamesPrototypeOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- S e g m e n t e r
        let segmenter_fun = install_function_str(
            self.isolate(),
            intl,
            c"Segmenter".p(),
            instance_types::JS_SEGMENTER_TYPE,
            JSSegmenter::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::SegmenterConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            self.isolate,
            segmenter_fun,
            ContextField::INTL_SEGMENTER_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            self.isolate(),
            DirectHandle::from_direct_handle_js_function(segmenter_fun),
            c"supportedLocalesOf".p(),
            builtin::SegmenterSupportedLocalesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Setup %SegmenterPrototype%.
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(segmenter_fun.instance_prototype()),
            self.isolate(),
        );
        // https://tc39.es/ecma262/#sec-intl.segmenter.prototype-@@tostringtag
        //
        // Intl.Segmenter.prototype [ @@toStringTag ]
        //
        // The initial value of the @@toStringTag property is the String value
        // "Intl.Segmenter".
        install_to_string_tag_str(self.isolate(), prototype, c"Intl.Segmenter".p());
        simple_install_function(
            self.isolate(),
            prototype,
            c"resolvedOptions".p(),
            builtin::SegmenterPrototypeResolvedOptions,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"segment".p(),
            builtin::SegmenterPrototypeSegment,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Setup %SegmentsPrototype%.
        let prototype = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(self.isolate().object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let name_string = Name::to_function_name(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(factory.segments_string()),
        )
        .to_handle_checked();
        let segments_fun = create_function(
            self.isolate(),
            name_string,
            instance_types::JS_SEGMENTS_TYPE,
            JSSegments::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_direct_handle_js_object(prototype),
            builtin::Illegal,
            0,
            DONT_ADAPT,
        );
        segments_fun.shared().set_native(false);
        simple_install_function(
            self.isolate(),
            prototype,
            c"containing".p(),
            builtin::SegmentsPrototypeContaining,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        install_function_at_symbol(
            self.isolate,
            prototype,
            DirectHandle::from_handle(factory.iterator_symbol()),
            c"[Symbol.iterator]".p(),
            builtin::SegmentsPrototypeIterator,
            0,
            ADAPT,
            DONT_ENUM,
        );
        let segments_map = <DirectHandle<Map>>::with_object(segments_fun.initial_map(), self.isolate());
        self.native_context().set_intl_segments_map(segments_map.deref());
        // Setup %SegmentIteratorPrototype%.
        let iterator_prototype =
            <DirectHandle<JSObject>>::with_object(self.native_context().initial_iterator_prototype(), self.isolate());
        let prototype = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(self.isolate().object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::force_set_prototype(
            self.isolate(),
            prototype,
            DirectHandle::from_direct_handle_js_object(iterator_prototype),
        );
        // https://tc39.es/ecma262/#sec-%segmentiteratorprototype%.@@tostringtag
        //
        // %SegmentIteratorPrototype% [ @@toStringTag ]
        //
        // The initial value of the @@toStringTag property is the String value
        // "Segmenter String Iterator".
        install_to_string_tag_str(self.isolate(), prototype, c"Segmenter String Iterator".p());
        simple_install_function(
            self.isolate(),
            prototype,
            c"next".p(),
            builtin::SegmentIteratorPrototypeNext,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Setup SegmentIterator constructor.
        let name_string = Name::to_function_name(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(factory.segment_iterator_string()),
        )
        .to_handle_checked();
        let segment_iterator_fun = create_function(
            self.isolate(),
            name_string,
            instance_types::JS_SEGMENT_ITERATOR_TYPE,
            JSSegmentIterator::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_direct_handle_js_object(prototype),
            builtin::Illegal,
            0,
            DONT_ADAPT,
        );
        segment_iterator_fun.shared().set_native(false);
        let segment_iterator_map = <DirectHandle<Map>>::with_object(segment_iterator_fun.initial_map(), self.isolate());
        self.native_context().set_intl_segment_iterator_map(segment_iterator_map.deref());
        // Set up the maps for SegmentDataObjects, with and without "isWordLike"
        // property.
        let num_properties: i32 = 3;
        let num_properties_with_wordlike: i32 = 3 + 1;
        let instance_size = JSObject::HEADER_SIZE + 3 * TAGGED_SIZE;
        let instance_size_with_wordlike = JSObject::HEADER_SIZE + (3 + 1) * TAGGED_SIZE;
        let mut map = <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
            instance_types::JS_OBJECT_TYPE,
            instance_size,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            num_properties,
            AllocationType::Map,
        ));
        let map_with_wordlike = <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
            instance_types::JS_OBJECT_TYPE,
            instance_size_with_wordlike,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            num_properties_with_wordlike,
            AllocationType::Map,
        ));
        map.set_constructor(
            TaggedObject::from_tagged_impl(self.native_context().object_function().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        map_with_wordlike.set_constructor(
            TaggedObject::from_tagged_impl(self.native_context().object_function().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        map.set_prototype(
            TaggedUnion::from_tagged(self.isolate.initial_object_prototype().deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        map_with_wordlike.set_prototype(
            TaggedUnion::from_tagged(self.isolate.initial_object_prototype().deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::ensure_descriptor_slack(self.isolate, map, num_properties);
        Map::ensure_descriptor_slack(self.isolate, map_with_wordlike, num_properties_with_wordlike);
        let start_offset = JSObject::HEADER_SIZE;
        // DCHECK_EQ(start_offset, map->get_in_object_property_offset(0));
        // DCHECK_EQ(start_offset, map_with_wordlike->get_in_object_property_offset(0));
        let mut offset = start_offset;
        // segment
        let mut d = Descriptor::data_field_isolate(
            self.isolate,
            DirectHandle::from_handle_internalized_string(factory.segment_string()),
            offset,
            NONE,
            Representation::tagged(),
            true,
        );
        map.append_descriptor(self.isolate, d.p());
        map_with_wordlike.append_descriptor(self.isolate, d.p());
        offset = offset.wrapping_add(TAGGED_SIZE);
        // index
        let mut d = Descriptor::data_field_isolate(
            self.isolate,
            DirectHandle::from_handle_internalized_string(factory.index_string()),
            offset,
            NONE,
            Representation::tagged(),
            true,
        );
        map.append_descriptor(self.isolate, d.p());
        map_with_wordlike.append_descriptor(self.isolate, d.p());
        offset = offset.wrapping_add(TAGGED_SIZE);
        // input
        let mut d = Descriptor::data_field_isolate(
            self.isolate,
            DirectHandle::from_handle_internalized_string(factory.input_string()),
            offset,
            NONE,
            Representation::tagged(),
            true,
        );
        map.append_descriptor(self.isolate, d.p());
        map_with_wordlike.append_descriptor(self.isolate, d.p());
        offset = offset.wrapping_add(TAGGED_SIZE);
        rt::dcheck!(offset == 3 * TAGGED_SIZE + start_offset);
        // DCHECK_LE(offset, map->instance_size());
        // isWordLike
        let mut d = Descriptor::data_field_isolate(
            self.isolate,
            DirectHandle::from_handle_internalized_string(factory.is_word_like_string()),
            offset,
            NONE,
            Representation::tagged(),
            true,
        );
        map_with_wordlike.append_descriptor(self.isolate, d.p());
        offset = offset.wrapping_add(TAGGED_SIZE);
        rt::dcheck!(offset == (3 + 1) * TAGGED_SIZE + start_offset);
        // DCHECK_LE(offset, map_with_wordlike->instance_size());
        // DCHECK(!map->is_dictionary_map());
        // DCHECK(!map_with_wordlike->is_dictionary_map());
        self.native_context().set_intl_segment_data_object_map(map.deref());
        self.native_context().set_intl_segment_data_object_wordlike_map(map_with_wordlike.deref());
        // -- D u r a t i o n F o r m a t
        let duration_format_fun = install_function_str(
            self.isolate(),
            intl,
            c"DurationFormat".p(),
            instance_types::JS_DURATION_FORMAT_TYPE,
            JSDurationFormat::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::DurationFormatConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            self.isolate(),
            duration_format_fun,
            ContextField::INTL_DURATION_FORMAT_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            self.isolate(),
            DirectHandle::from_direct_handle_js_function(duration_format_fun),
            c"supportedLocalesOf".p(),
            builtin::DurationFormatSupportedLocalesOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(duration_format_fun.instance_prototype()),
            self.isolate(),
        );
        install_to_string_tag_str(self.isolate(), prototype, c"Intl.DurationFormat".p());
        simple_install_function(
            self.isolate(),
            prototype,
            c"resolvedOptions".p(),
            builtin::DurationFormatPrototypeResolvedOptions,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"format".p(),
            builtin::DurationFormatPrototypeFormat,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"formatToParts".p(),
            builtin::DurationFormatPrototypeFormatToParts,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- A r r a y B u f f e r
        let name = <DirectHandle<String>>::from_handle_internalized_string(factory.array_buffer_string());
        let array_buffer_fun = self.create_array_buffer(name, ArrayBufferKind::ARRAY_BUFFER);
        JSObject::add_property(
            self.isolate,
            global,
            DirectHandle::from_direct_handle(name),
            DirectHandle::from_direct_handle_js_function(array_buffer_fun),
            DONT_ENUM,
        );
        install_with_intrinsic_default_proto(
            self.isolate,
            array_buffer_fun,
            ContextField::ARRAY_BUFFER_FUN_INDEX as i32,
        );
        install_species_getter(self.isolate, array_buffer_fun);
        let array_buffer_noinit_fun = <DirectHandle<JSFunction>>::from_handle(simple_create_function(
            self.isolate,
            DirectHandle::from_handle(
                factory.internalize_utf8_string(string_view::of(c"arrayBufferConstructor_DoNotInitialize")),
            ),
            builtin::ArrayBufferConstructor_DoNotInitialize,
            1,
            DONT_ADAPT,
        ));
        self.native_context().set_array_buffer_noinit_fun(array_buffer_noinit_fun.deref());
        let array_buffer_prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(array_buffer_fun.instance_prototype()),
            self.isolate,
        );
        simple_install_getter(
            self.isolate,
            array_buffer_prototype,
            DirectHandle::from_handle_internalized_string(factory.max_byte_length_string()),
            builtin::ArrayBufferPrototypeGetMaxByteLength,
            ADAPT,
        );
        simple_install_getter(
            self.isolate,
            array_buffer_prototype,
            DirectHandle::from_handle_internalized_string(factory.resizable_string()),
            builtin::ArrayBufferPrototypeGetResizable,
            ADAPT,
        );
        simple_install_function(
            self.isolate,
            array_buffer_prototype,
            c"resize".p(),
            builtin::ArrayBufferPrototypeResize,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            array_buffer_prototype,
            c"transfer".p(),
            builtin::ArrayBufferPrototypeTransfer,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            array_buffer_prototype,
            c"transferToFixedLength".p(),
            builtin::ArrayBufferPrototypeTransferToFixedLength,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_getter(
            self.isolate,
            array_buffer_prototype,
            DirectHandle::from_handle_internalized_string(factory.detached_string()),
            builtin::ArrayBufferPrototypeGetDetached,
            ADAPT,
        );
        // -- S h a r e d A r r a y B u f f e r
        let name = <DirectHandle<String>>::from_handle_internalized_string(factory.shared_array_buffer_string());
        let shared_array_buffer_fun = self.create_array_buffer(name, ArrayBufferKind::SHARED_ARRAY_BUFFER);
        install_with_intrinsic_default_proto(
            self.isolate,
            shared_array_buffer_fun,
            ContextField::SHARED_ARRAY_BUFFER_FUN_INDEX as i32,
        );
        install_species_getter(self.isolate, shared_array_buffer_fun);
        let shared_array_buffer_prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(shared_array_buffer_fun.instance_prototype()),
            self.isolate,
        );
        simple_install_getter(
            self.isolate,
            shared_array_buffer_prototype,
            DirectHandle::from_handle_internalized_string(factory.max_byte_length_string()),
            builtin::SharedArrayBufferPrototypeGetMaxByteLength,
            ADAPT,
        );
        simple_install_getter(
            self.isolate,
            shared_array_buffer_prototype,
            DirectHandle::from_handle_internalized_string(factory.growable_string()),
            builtin::SharedArrayBufferPrototypeGetGrowable,
            ADAPT,
        );
        simple_install_function(
            self.isolate,
            shared_array_buffer_prototype,
            c"grow".p(),
            builtin::SharedArrayBufferPrototypeGrow,
            1,
            ADAPT,
            DONT_ENUM,
        );
        // -- A t o m i c s
        let atomics_object = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(self.isolate.object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::add_property_str(
            self.isolate,
            global,
            c"Atomics".p(),
            DirectHandle::from_direct_handle_js_object(atomics_object),
            DONT_ENUM,
        );
        install_to_string_tag_str(self.isolate, atomics_object, c"Atomics".p());
        simple_install_function(self.isolate, atomics_object, c"load".p(), builtin::AtomicsLoad, 2, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, atomics_object, c"store".p(), builtin::AtomicsStore, 3, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, atomics_object, c"add".p(), builtin::AtomicsAdd, 3, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, atomics_object, c"sub".p(), builtin::AtomicsSub, 3, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, atomics_object, c"and".p(), builtin::AtomicsAnd, 3, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, atomics_object, c"or".p(), builtin::AtomicsOr, 3, ADAPT, DONT_ENUM);
        simple_install_function(self.isolate, atomics_object, c"xor".p(), builtin::AtomicsXor, 3, ADAPT, DONT_ENUM);
        simple_install_function(
            self.isolate,
            atomics_object,
            c"exchange".p(),
            builtin::AtomicsExchange,
            3,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            atomics_object,
            c"compareExchange".p(),
            builtin::AtomicsCompareExchange,
            4,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            atomics_object,
            c"isLockFree".p(),
            builtin::AtomicsIsLockFree,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(self.isolate, atomics_object, c"wait".p(), builtin::AtomicsWait, 4, ADAPT, DONT_ENUM);
        simple_install_function(
            self.isolate(),
            atomics_object,
            c"waitAsync".p(),
            builtin::AtomicsWaitAsync,
            4,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            atomics_object,
            c"notify".p(),
            builtin::AtomicsNotify,
            3,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            atomics_object,
            c"pause".p(),
            builtin::AtomicsPause,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- T y p e d A r r a y
        let typed_array_fun = create_function(
            self.isolate,
            DirectHandle::from_handle(factory.internalize_utf8_string(string_view::of(c"TypedArray"))),
            instance_types::JS_TYPED_ARRAY_TYPE,
            JSTypedArray::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::TypedArrayBaseConstructor,
            0,
            ADAPT,
        );
        typed_array_fun.shared().set_native(false);
        install_species_getter(self.isolate, typed_array_fun);
        self.native_context().set_typed_array_function(typed_array_fun.deref());
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(typed_array_fun),
            c"of".p(),
            builtin::TypedArrayOf,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(typed_array_fun),
            c"from".p(),
            builtin::TypedArrayFrom,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Setup %TypedArrayPrototype%.
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(typed_array_fun.instance_prototype()),
            self.isolate(),
        );
        self.native_context().set_typed_array_prototype(prototype.deref());
        // Install the "buffer", "byteOffset", "byteLength", "length"
        // and @@toStringTag getters on the {prototype}.
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.buffer_string()),
            builtin::TypedArrayPrototypeBuffer,
            DONT_ADAPT,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.byte_length_string()),
            builtin::TypedArrayPrototypeByteLength,
            ADAPT,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.byte_offset_string()),
            builtin::TypedArrayPrototypeByteOffset,
            ADAPT,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.length_string()),
            builtin::TypedArrayPrototypeLength,
            ADAPT,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_symbol(factory.to_string_tag_symbol()),
            builtin::TypedArrayPrototypeToStringTag,
            ADAPT,
        );
        // Install "keys", "values" and "entries" methods on the {prototype}.
        install_function_with_builtin_id(
            self.isolate,
            prototype,
            c"entries".p(),
            builtin::TypedArrayPrototypeEntries,
            0,
            DONT_ADAPT,
        );
        install_function_with_builtin_id(
            self.isolate,
            prototype,
            c"keys".p(),
            builtin::TypedArrayPrototypeKeys,
            0,
            DONT_ADAPT,
        );
        let values = <DirectHandle<JSFunction>>::from_handle(install_function_with_builtin_id(
            self.isolate,
            prototype,
            c"values".p(),
            builtin::TypedArrayPrototypeValues,
            0,
            DONT_ADAPT,
        ));
        JSObject::add_property(
            self.isolate,
            prototype,
            DirectHandle::from_handle_symbol(factory.iterator_symbol()),
            DirectHandle::from_direct_handle_js_function(values),
            DONT_ENUM,
        );
        // TODO(caitp): alphasort accessors/methods
        simple_install_function(
            self.isolate,
            prototype,
            c"at".p(),
            builtin::TypedArrayPrototypeAt,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"copyWithin".p(),
            builtin::TypedArrayPrototypeCopyWithin,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"every".p(),
            builtin::TypedArrayPrototypeEvery,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"fill".p(),
            builtin::TypedArrayPrototypeFill,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"filter".p(),
            builtin::TypedArrayPrototypeFilter,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"find".p(),
            builtin::TypedArrayPrototypeFind,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"findIndex".p(),
            builtin::TypedArrayPrototypeFindIndex,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"findLast".p(),
            builtin::TypedArrayPrototypeFindLast,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"findLastIndex".p(),
            builtin::TypedArrayPrototypeFindLastIndex,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"forEach".p(),
            builtin::TypedArrayPrototypeForEach,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"includes".p(),
            builtin::TypedArrayPrototypeIncludes,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"indexOf".p(),
            builtin::TypedArrayPrototypeIndexOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"join".p(),
            builtin::TypedArrayPrototypeJoin,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"lastIndexOf".p(),
            builtin::TypedArrayPrototypeLastIndexOf,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"map".p(),
            builtin::TypedArrayPrototypeMap,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"reverse".p(),
            builtin::TypedArrayPrototypeReverse,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"reduce".p(),
            builtin::TypedArrayPrototypeReduce,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"reduceRight".p(),
            builtin::TypedArrayPrototypeReduceRight,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"set".p(),
            builtin::TypedArrayPrototypeSet,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"slice".p(),
            builtin::TypedArrayPrototypeSlice,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"some".p(),
            builtin::TypedArrayPrototypeSome,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"sort".p(),
            builtin::TypedArrayPrototypeSort,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"subarray".p(),
            builtin::TypedArrayPrototypeSubArray,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"toReversed".p(),
            builtin::TypedArrayPrototypeToReversed,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"toSorted".p(),
            builtin::TypedArrayPrototypeToSorted,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"with".p(),
            builtin::TypedArrayPrototypeWith,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"toLocaleString".p(),
            builtin::TypedArrayPrototypeToLocaleString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        JSObject::add_property(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.to_string_string()),
            DirectHandle::from_direct_handle_js_function(array_prototype_to_string_fun),
            DONT_ENUM,
        );
        // -- T y p e d A r r a y s
        let fun = self.install_typed_array(
            c"Uint8Array".p(),
            ElementsKind::UINT8_ELEMENTS,
            instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_UINT8_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto(self.isolate, fun, ContextField::UINT8_ARRAY_FUN_INDEX as i32);
        let fun = self.install_typed_array(
            c"Int8Array".p(),
            ElementsKind::INT8_ELEMENTS,
            instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_INT8_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto(self.isolate, fun, ContextField::INT8_ARRAY_FUN_INDEX as i32);
        let fun = self.install_typed_array(
            c"Uint16Array".p(),
            ElementsKind::UINT16_ELEMENTS,
            instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_UINT16_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto(self.isolate, fun, ContextField::UINT16_ARRAY_FUN_INDEX as i32);
        let fun = self.install_typed_array(
            c"Int16Array".p(),
            ElementsKind::INT16_ELEMENTS,
            instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_INT16_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto(self.isolate, fun, ContextField::INT16_ARRAY_FUN_INDEX as i32);
        let fun = self.install_typed_array(
            c"Uint32Array".p(),
            ElementsKind::UINT32_ELEMENTS,
            instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_UINT32_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto(self.isolate, fun, ContextField::UINT32_ARRAY_FUN_INDEX as i32);
        let fun = self.install_typed_array(
            c"Int32Array".p(),
            ElementsKind::INT32_ELEMENTS,
            instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_INT32_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto(self.isolate, fun, ContextField::INT32_ARRAY_FUN_INDEX as i32);
        let fun = self.install_typed_array(
            c"BigUint64Array".p(),
            ElementsKind::BIGUINT64_ELEMENTS,
            instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_BIGUINT64_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto(self.isolate, fun, ContextField::BIGUINT64_ARRAY_FUN_INDEX as i32);
        let fun = self.install_typed_array(
            c"BigInt64Array".p(),
            ElementsKind::BIGINT64_ELEMENTS,
            instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_BIGINT64_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto(self.isolate, fun, ContextField::BIGINT64_ARRAY_FUN_INDEX as i32);
        let fun = self.install_typed_array(
            c"Uint8ClampedArray".p(),
            ElementsKind::UINT8_CLAMPED_ELEMENTS,
            instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_UINT8_CLAMPED_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto(self.isolate, fun, ContextField::UINT8_CLAMPED_ARRAY_FUN_INDEX as i32);
        let fun = self.install_typed_array(
            c"Float32Array".p(),
            ElementsKind::FLOAT32_ELEMENTS,
            instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_FLOAT32_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto(self.isolate, fun, ContextField::FLOAT32_ARRAY_FUN_INDEX as i32);
        let fun = self.install_typed_array(
            c"Float64Array".p(),
            ElementsKind::FLOAT64_ELEMENTS,
            instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_FLOAT64_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto(self.isolate, fun, ContextField::FLOAT64_ARRAY_FUN_INDEX as i32);
        let fun = self.install_typed_array(
            c"Float16Array".p(),
            ElementsKind::FLOAT16_ELEMENTS,
            instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            ContextField::RAB_GSAB_FLOAT16_ARRAY_MAP_INDEX as i32,
        );
        install_with_intrinsic_default_proto(self.isolate, fun, ContextField::FLOAT16_ARRAY_FUN_INDEX as i32);
        let fields = array::<DirectHandle<Name>, 2> {
            __elems: [
                <DirectHandle<Name>>::from_handle_internalized_string(factory.read_string()),
                <DirectHandle<Name>>::from_handle_internalized_string(factory.written_string()),
            ],
        };
        let mut map = create_literal_object_map_from_cache::<_, 2>(self.isolate(), fields.p());
        self.native_context().set_set_unit8_array_result_map(map.deref());
        let uint8_array_function =
            <DirectHandle<JSObject>>::from_handle(cast::<JSObject, Object, _, Handle_2<JSObject>>(
                JSReceiver::get_property_str(
                    self.isolate(),
                    DirectHandle::from_direct_handle_js_object(global),
                    c"Uint8Array".p(),
                )
                .to_handle_checked_2(),
            ));
        simple_install_function(
            self.isolate(),
            uint8_array_function,
            c"fromBase64".p(),
            builtin::Uint8ArrayFromBase64,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            uint8_array_function,
            c"fromHex".p(),
            builtin::Uint8ArrayFromHex,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let uint8_array_prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(
                cast::<JSFunction, JSObject, _, DirectHandle<JSFunction>>(uint8_array_function).instance_prototype(),
            ),
            self.isolate(),
        );
        simple_install_function(
            self.isolate(),
            uint8_array_prototype,
            c"toBase64".p(),
            builtin::Uint8ArrayPrototypeToBase64,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            uint8_array_prototype,
            c"setFromBase64".p(),
            builtin::Uint8ArrayPrototypeSetFromBase64,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            uint8_array_prototype,
            c"toHex".p(),
            builtin::Uint8ArrayPrototypeToHex,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            uint8_array_prototype,
            c"setFromHex".p(),
            builtin::Uint8ArrayPrototypeSetFromHex,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- D a t a V i e w
        let data_view_fun = install_function_str(
            self.isolate,
            global,
            c"DataView".p(),
            instance_types::JS_DATA_VIEW_TYPE,
            JSDataViewOrRabGsabDataView::SIZE_WITH_EMBEDDER_FIELDS,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::DataViewConstructor,
            1,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(self.isolate, data_view_fun, ContextField::DATA_VIEW_FUN_INDEX as i32);
        // Setup %DataViewPrototype%.
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(data_view_fun.instance_prototype()),
            self.isolate(),
        );
        install_to_string_tag_str(self.isolate, prototype, c"DataView".p());
        // Setup objects needed for the JSRabGsabDataView.
        let rab_gsab_data_view_map = <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
            instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE,
            JSDataViewOrRabGsabDataView::SIZE_WITH_EMBEDDER_FIELDS,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_prototype_isolate(
            self.isolate(),
            rab_gsab_data_view_map,
            DirectHandle::from_direct_handle_js_object(prototype),
            true,
        );
        rab_gsab_data_view_map.set_constructor(
            TaggedObject::from_tagged_impl(data_view_fun.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.native_context().set_js_rab_gsab_data_view_map(rab_gsab_data_view_map.deref());
        // Install the "buffer", "byteOffset" and "byteLength" getters
        // on the {prototype}.
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.buffer_string()),
            builtin::DataViewPrototypeGetBuffer,
            DONT_ADAPT,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.byte_length_string()),
            builtin::DataViewPrototypeGetByteLength,
            DONT_ADAPT,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.byte_offset_string()),
            builtin::DataViewPrototypeGetByteOffset,
            DONT_ADAPT,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getInt8".p(),
            builtin::DataViewPrototypeGetInt8,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setInt8".p(),
            builtin::DataViewPrototypeSetInt8,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getUint8".p(),
            builtin::DataViewPrototypeGetUint8,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setUint8".p(),
            builtin::DataViewPrototypeSetUint8,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getInt16".p(),
            builtin::DataViewPrototypeGetInt16,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setInt16".p(),
            builtin::DataViewPrototypeSetInt16,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getUint16".p(),
            builtin::DataViewPrototypeGetUint16,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setUint16".p(),
            builtin::DataViewPrototypeSetUint16,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getInt32".p(),
            builtin::DataViewPrototypeGetInt32,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setInt32".p(),
            builtin::DataViewPrototypeSetInt32,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getUint32".p(),
            builtin::DataViewPrototypeGetUint32,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setUint32".p(),
            builtin::DataViewPrototypeSetUint32,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getFloat16".p(),
            builtin::DataViewPrototypeGetFloat16,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setFloat16".p(),
            builtin::DataViewPrototypeSetFloat16,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getFloat32".p(),
            builtin::DataViewPrototypeGetFloat32,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setFloat32".p(),
            builtin::DataViewPrototypeSetFloat32,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getFloat64".p(),
            builtin::DataViewPrototypeGetFloat64,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setFloat64".p(),
            builtin::DataViewPrototypeSetFloat64,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getBigInt64".p(),
            builtin::DataViewPrototypeGetBigInt64,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setBigInt64".p(),
            builtin::DataViewPrototypeSetBigInt64,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getBigUint64".p(),
            builtin::DataViewPrototypeGetBigUint64,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"setBigUint64".p(),
            builtin::DataViewPrototypeSetBigUint64,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- M a p
        let js_map_fun = install_function_str(
            self.isolate,
            global,
            c"Map".p(),
            instance_types::JS_MAP_TYPE,
            size_of::<JSMap>() as i32,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::MapConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(self.isolate, js_map_fun, ContextField::JS_MAP_FUN_INDEX as i32);
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(js_map_fun),
            c"groupBy".p(),
            builtin::MapGroupBy,
            2,
            ADAPT,
            DONT_ENUM,
        );
        // Setup %MapPrototype%.
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(js_map_fun.instance_prototype()),
            self.isolate(),
        );
        install_to_string_tag(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.map_string()),
        );
        let map_get = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            prototype,
            c"get".p(),
            builtin::MapPrototypeGet,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_map_get(map_get.deref());
        let map_set = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            prototype,
            c"set".p(),
            builtin::MapPrototypeSet,
            2,
            ADAPT,
            DONT_ENUM,
        ));
        // Check that index of "set" function in JSCollection is correct.
        // DCHECK_EQ(JSCollection::ADD_FUNCTION_DESCRIPTOR_INDEX, prototype->map()->last_added().as_int());
        self.native_context().set_map_set(map_set.deref());
        let map_has = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            prototype,
            c"has".p(),
            builtin::MapPrototypeHas,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_map_has(map_has.deref());
        let map_delete = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            prototype,
            c"delete".p(),
            builtin::MapPrototypeDelete,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_map_delete(map_delete.deref());
        simple_install_function(self.isolate, prototype, c"clear".p(), builtin::MapPrototypeClear, 0, ADAPT, DONT_ENUM);
        let entries = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            prototype,
            c"entries".p(),
            builtin::MapPrototypeEntries,
            0,
            ADAPT,
            DONT_ENUM,
        ));
        JSObject::add_property(
            self.isolate,
            prototype,
            DirectHandle::from_handle_symbol(factory.iterator_symbol()),
            DirectHandle::from_direct_handle_js_function(entries),
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"forEach".p(),
            builtin::MapPrototypeForEach,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(self.isolate, prototype, c"keys".p(), builtin::MapPrototypeKeys, 0, ADAPT, DONT_ENUM);
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_string(factory.internalize_utf8_string(string_view::of(c"size"))),
            builtin::MapPrototypeGetSize,
            ADAPT,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"values".p(),
            builtin::MapPrototypeValues,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getOrInsert".p(),
            builtin::MapPrototypeGetOrInsert,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getOrInsertComputed".p(),
            builtin::MapPrototypeGetOrInsertComputed,
            2,
            ADAPT,
            DONT_ENUM,
        );
        self.native_context().set_initial_map_prototype_map(prototype.map());
        install_species_getter(self.isolate, js_map_fun);
        rt::dcheck!(JSReceiver::has_fast_properties(&js_map_fun));
        self.native_context().set_js_map_map(js_map_fun.initial_map());
        // -- B i g I n t
        let bigint_fun = install_function_str(
            self.isolate,
            global,
            c"BigInt".p(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            size_of::<JSPrimitiveWrapper>() as i32,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::BigIntConstructor,
            1,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(self.isolate, bigint_fun, ContextField::BIGINT_FUNCTION_INDEX as i32);
        // Install the properties of the BigInt constructor.
        // asUintN(bits, bigint)
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(bigint_fun),
            c"asUintN".p(),
            builtin::BigIntAsUintN,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // asIntN(bits, bigint)
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(bigint_fun),
            c"asIntN".p(),
            builtin::BigIntAsIntN,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // Set up the %BigIntPrototype%.
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(bigint_fun.instance_prototype()),
            self.isolate,
        );
        JSFunction::set_prototype(self.isolate, bigint_fun, DirectHandle::from_direct_handle_js_object(prototype));
        // Install the properties of the BigInt.prototype.
        // "constructor" is created implicitly by install_function() above.
        // toLocaleString([reserved1 [, reserved2]])
        simple_install_function(
            self.isolate,
            prototype,
            c"toLocaleString".p(),
            builtin::BigIntPrototypeToLocaleString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // toString([radix])
        simple_install_function(
            self.isolate,
            prototype,
            c"toString".p(),
            builtin::BigIntPrototypeToString,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // valueOf()
        simple_install_function(
            self.isolate,
            prototype,
            c"valueOf".p(),
            builtin::BigIntPrototypeValueOf,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // @@toStringTag
        install_to_string_tag(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.bigint_string()),
        );
        // -- S e t
        let js_set_fun = install_function_str(
            self.isolate,
            global,
            c"Set".p(),
            instance_types::JS_SET_TYPE,
            size_of::<JSSet>() as i32,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::SetConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(self.isolate, js_set_fun, ContextField::JS_SET_FUN_INDEX as i32);
        // Setup %set_prototype%.
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(js_set_fun.instance_prototype()),
            self.isolate(),
        );
        install_to_string_tag(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.set_string()),
        );
        let set_has = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            prototype,
            c"has".p(),
            builtin::SetPrototypeHas,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_set_has(set_has.deref());
        let set_add = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            prototype,
            c"add".p(),
            builtin::SetPrototypeAdd,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        // Check that index of "add" function in JSCollection is correct.
        // DCHECK_EQ(JSCollection::ADD_FUNCTION_DESCRIPTOR_INDEX, prototype->map()->last_added().as_int());
        self.native_context().set_set_add(set_add.deref());
        let set_delete = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            prototype,
            c"delete".p(),
            builtin::SetPrototypeDelete,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_set_delete(set_delete.deref());
        simple_install_function(
            self.isolate,
            prototype,
            c"difference".p(),
            builtin::SetPrototypeDifference,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(self.isolate, prototype, c"clear".p(), builtin::SetPrototypeClear, 0, ADAPT, DONT_ENUM);
        simple_install_function(
            self.isolate,
            prototype,
            c"entries".p(),
            builtin::SetPrototypeEntries,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"forEach".p(),
            builtin::SetPrototypeForEach,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"intersection".p(),
            builtin::SetPrototypeIntersection,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"isSubsetOf".p(),
            builtin::SetPrototypeIsSubsetOf,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"isSupersetOf".p(),
            builtin::SetPrototypeIsSupersetOf,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"isDisjointFrom".p(),
            builtin::SetPrototypeIsDisjointFrom,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_getter(
            self.isolate,
            prototype,
            DirectHandle::from_handle_string(factory.internalize_utf8_string(string_view::of(c"size"))),
            builtin::SetPrototypeGetSize,
            ADAPT,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"symmetricDifference".p(),
            builtin::SetPrototypeSymmetricDifference,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(self.isolate, prototype, c"union".p(), builtin::SetPrototypeUnion, 1, ADAPT, DONT_ENUM);
        let values = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            prototype,
            c"values".p(),
            builtin::SetPrototypeValues,
            0,
            ADAPT,
            DONT_ENUM,
        ));
        JSObject::add_property(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.keys_string()),
            DirectHandle::from_direct_handle_js_function(values),
            DONT_ENUM,
        );
        JSObject::add_property(
            self.isolate,
            prototype,
            DirectHandle::from_handle_symbol(factory.iterator_symbol()),
            DirectHandle::from_direct_handle_js_function(values),
            DONT_ENUM,
        );
        self.native_context().set_initial_set_prototype_map(prototype.map());
        self.native_context().set_initial_set_prototype(prototype.deref());
        install_species_getter(self.isolate, js_set_fun);
        rt::dcheck!(JSReceiver::has_fast_properties(&js_set_fun));
        self.native_context().set_js_set_map(js_set_fun.initial_map());
        check_ne!(
            prototype.map().base.base.ptr(),
            self.isolate.initial_object_prototype().map().base.base.ptr(),
            c"prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()"
        );
        prototype.map().set_instance_type(instance_types::JS_SET_PROTOTYPE_TYPE);
        // -- J S M o d u l e N a m e s p a c e
        let mut map = <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
            instance_types::JS_MODULE_NAMESPACE_TYPE,
            JSModuleNamespace::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            JSModuleNamespace::IN_OBJECT_FIELD_COUNT as i32,
            AllocationType::Map,
        ));
        map.set_constructor(
            TaggedObject::from_tagged_impl(self.native_context().object_function().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_prototype_isolate(
            self.isolate(),
            map,
            DirectHandle::from_handle_null(self.isolate.factory().null_value()),
            true,
        );
        Map::ensure_descriptor_slack(self.isolate, map, 1);
        self.native_context().set_js_module_namespace_map(map.deref());
        // Install @@toStringTag.
        let attribs = DONT_DELETE | DONT_ENUM | READ_ONLY;
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_symbol(factory.to_string_tag_symbol()),
            map.get_in_object_property_offset(JSModuleNamespace::TO_STRING_TAG_INDEX as i32),
            attribs,
            Representation::tagged(),
            true,
        );
        map.append_descriptor(self.isolate(), d.p());
        // -- J S D e f e r r e d M o d u l e N a m e s p a c e
        let mut map = <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
            instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE,
            JSDeferredModuleNamespace::SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            JSModuleNamespace::IN_OBJECT_FIELD_COUNT as i32,
            AllocationType::Map,
        ));
        map.set_constructor(
            TaggedObject::from_tagged_impl(self.native_context().object_function().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Map::set_prototype_isolate(
            self.isolate(),
            map,
            DirectHandle::from_handle_null(self.isolate.factory().null_value()),
            true,
        );
        Map::ensure_descriptor_slack(self.isolate(), map, 1);
        self.native_context().set_js_deferred_module_namespace_map(map.deref());
        // Install @@toStringTag.
        let attribs = DONT_DELETE | DONT_ENUM | READ_ONLY;
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_symbol(factory.to_string_tag_symbol()),
            map.get_in_object_property_offset(JSModuleNamespace::TO_STRING_TAG_INDEX as i32),
            attribs,
            Representation::tagged(),
            true,
        );
        map.append_descriptor(self.isolate(), d.p());
        // -- I t e r a t o r and helpers
        let iterator_prototype =
            <DirectHandle<JSObject>>::with_object(self.native_context().initial_iterator_prototype(), self.isolate());
        let iterator_function = install_function_str(
            self.isolate(),
            global,
            c"Iterator".p(),
            instance_types::JS_OBJECT_TYPE,
            JSObject::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_direct_handle_js_object(iterator_prototype),
            builtin::IteratorConstructor,
            0,
            ADAPT,
        );
        simple_install_function(
            self.isolate(),
            DirectHandle::from_direct_handle_js_function(iterator_function),
            c"from".p(),
            builtin::IteratorFrom,
            1,
            ADAPT,
            DONT_ENUM,
        );
        install_with_intrinsic_default_proto(
            self.isolate(),
            iterator_function,
            ContextField::ITERATOR_FUNCTION_INDEX as i32,
        );
        // --- %WrapForValidIteratorPrototype%
        let wrap_for_valid_iterator_prototype = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(self.isolate().object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::force_set_prototype(
            self.isolate(),
            wrap_for_valid_iterator_prototype,
            DirectHandle::from_direct_handle_js_object(iterator_prototype),
        );
        JSObject::add_property(
            self.isolate(),
            iterator_prototype,
            DirectHandle::from_handle_internalized_string(factory.constructor_string()),
            DirectHandle::from_direct_handle_js_function(iterator_function),
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            wrap_for_valid_iterator_prototype,
            c"next".p(),
            builtin::WrapForValidIteratorPrototypeNext,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            wrap_for_valid_iterator_prototype,
            c"return".p(),
            builtin::WrapForValidIteratorPrototypeReturn,
            0,
            ADAPT,
            DONT_ENUM,
        );
        let valid_iterator_wrapper_map =
            <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
                instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE,
                size_of::<JSValidIteratorWrapper>() as i32,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                AllocationType::Map,
            ));
        Map::set_prototype_isolate(
            self.isolate(),
            valid_iterator_wrapper_map,
            DirectHandle::from_direct_handle_js_object(wrap_for_valid_iterator_prototype),
            true,
        );
        valid_iterator_wrapper_map.set_constructor(
            TaggedObject::from_tagged_impl(iterator_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.native_context().set_valid_iterator_wrapper_map(valid_iterator_wrapper_map.deref());
        // --- %IteratorHelperPrototype%
        let iterator_helper_prototype = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(self.isolate().object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::force_set_prototype(
            self.isolate(),
            iterator_helper_prototype,
            DirectHandle::from_direct_handle_js_object(iterator_prototype),
        );
        install_to_string_tag_str(self.isolate(), iterator_helper_prototype, c"Iterator Helper".p());
        simple_install_function(
            self.isolate(),
            iterator_helper_prototype,
            c"next".p(),
            builtin::IteratorHelperPrototypeNext,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            iterator_helper_prototype,
            c"return".p(),
            builtin::IteratorHelperPrototypeReturn,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            iterator_prototype,
            c"reduce".p(),
            builtin::IteratorPrototypeReduce,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            iterator_prototype,
            c"toArray".p(),
            builtin::IteratorPrototypeToArray,
            0,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            iterator_prototype,
            c"forEach".p(),
            builtin::IteratorPrototypeForEach,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            iterator_prototype,
            c"some".p(),
            builtin::IteratorPrototypeSome,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            iterator_prototype,
            c"every".p(),
            builtin::IteratorPrototypeEvery,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            iterator_prototype,
            c"find".p(),
            builtin::IteratorPrototypeFind,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_getter_setter(
            self.isolate(),
            iterator_prototype,
            DirectHandle::from_handle_symbol(factory.to_string_tag_symbol()),
            builtin::IteratorPrototypeGetToStringTag,
            builtin::IteratorPrototypeSetToStringTag,
        );
        simple_install_getter_setter(
            self.isolate(),
            iterator_prototype,
            DirectHandle::from_handle_internalized_string(factory.constructor_string()),
            builtin::IteratorPrototypeGetConstructor,
            builtin::IteratorPrototypeSetConstructor,
        );
        let mut map = <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
            instance_types::JS_ITERATOR_MAP_HELPER_TYPE,
            size_of::<JSIteratorMapHelper>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_prototype_isolate(
            self.isolate(),
            map,
            DirectHandle::from_direct_handle_js_object(iterator_helper_prototype),
            true,
        );
        map.set_constructor(
            TaggedObject::from_tagged_impl(iterator_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.native_context().set_iterator_map_helper_map(map.deref());
        let pair { first: base, second: builtin } = pair::with_u1(iterator_prototype, builtin::IteratorPrototypeMap);
        simple_install_function(self.isolate(), base, c"map".p(), builtin, 1, ADAPT, DONT_ENUM);
        let mut map = <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
            instance_types::JS_ITERATOR_FILTER_HELPER_TYPE,
            size_of::<JSIteratorFilterHelper>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_prototype_isolate(
            self.isolate(),
            map,
            DirectHandle::from_direct_handle_js_object(iterator_helper_prototype),
            true,
        );
        map.set_constructor(
            TaggedObject::from_tagged_impl(iterator_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.native_context().set_iterator_filter_helper_map(map.deref());
        let pair { first: base, second: builtin } = pair::with_u1(iterator_prototype, builtin::IteratorPrototypeFilter);
        simple_install_function(self.isolate(), base, c"filter".p(), builtin, 1, ADAPT, DONT_ENUM);
        let mut map = <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
            instance_types::JS_ITERATOR_TAKE_HELPER_TYPE,
            size_of::<JSIteratorTakeHelper>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_prototype_isolate(
            self.isolate(),
            map,
            DirectHandle::from_direct_handle_js_object(iterator_helper_prototype),
            true,
        );
        map.set_constructor(
            TaggedObject::from_tagged_impl(iterator_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.native_context().set_iterator_take_helper_map(map.deref());
        let pair { first: base, second: builtin } = pair::with_u1(iterator_prototype, builtin::IteratorPrototypeTake);
        simple_install_function(self.isolate(), base, c"take".p(), builtin, 1, ADAPT, DONT_ENUM);
        let mut map = <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
            instance_types::JS_ITERATOR_DROP_HELPER_TYPE,
            size_of::<JSIteratorDropHelper>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_prototype_isolate(
            self.isolate(),
            map,
            DirectHandle::from_direct_handle_js_object(iterator_helper_prototype),
            true,
        );
        map.set_constructor(
            TaggedObject::from_tagged_impl(iterator_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.native_context().set_iterator_drop_helper_map(map.deref());
        let pair { first: base, second: builtin } = pair::with_u1(iterator_prototype, builtin::IteratorPrototypeDrop);
        simple_install_function(self.isolate(), base, c"drop".p(), builtin, 1, ADAPT, DONT_ENUM);
        let mut map = <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
            instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE,
            size_of::<JSIteratorFlatMapHelper>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_prototype_isolate(
            self.isolate(),
            map,
            DirectHandle::from_direct_handle_js_object(iterator_helper_prototype),
            true,
        );
        map.set_constructor(
            TaggedObject::from_tagged_impl(iterator_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.native_context().set_iterator_flat_map_helper_map(map.deref());
        let pair { first: base, second: builtin } =
            pair::with_u1(iterator_prototype, builtin::IteratorPrototypeFlatMap);
        simple_install_function(self.isolate(), base, c"flatMap".p(), builtin, 1, ADAPT, DONT_ENUM);
        // TODO(nikolaos, 434977727): Once the --js-iterator-sequencing flag is
        // removed, remove the three lines below.
        self.native_context().set_initial_iterator_helper_prototype(iterator_helper_prototype.deref());
        self.native_context().set_initial_iterator_function(iterator_function.deref());
        // -- I t e r a t o r R e s u l t
        let fields = array::<DirectHandle<Name>, 2> {
            __elems: [
                <DirectHandle<Name>>::from_handle_internalized_string(factory.value_string()),
                <DirectHandle<Name>>::from_handle_internalized_string(factory.done_string()),
            ],
        };
        let mut map = create_literal_object_map_from_cache::<_, 2>(self.isolate(), fields.p());
        self.native_context().set_iterator_result_map(map.deref());
        // -- W e a k M a p
        let cons = install_function_str(
            self.isolate,
            global,
            c"WeakMap".p(),
            instance_types::JS_WEAK_MAP_TYPE,
            size_of::<JSWeakMap>() as i32,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::WeakMapConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(self.isolate, cons, ContextField::JS_WEAK_MAP_FUN_INDEX as i32);
        // Setup %WeakMapPrototype%.
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(cons.instance_prototype()),
            self.isolate(),
        );
        let weakmap_delete = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            prototype,
            c"delete".p(),
            builtin::WeakMapPrototypeDelete,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_weakmap_delete(weakmap_delete.deref());
        let weakmap_get = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            prototype,
            c"get".p(),
            builtin::WeakMapPrototypeGet,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_weakmap_get(weakmap_get.deref());
        let weakmap_set = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            prototype,
            c"set".p(),
            builtin::WeakMapPrototypeSet,
            2,
            ADAPT,
            DONT_ENUM,
        ));
        // Check that index of "set" function in JSWeakCollection is correct.
        // DCHECK_EQ(JSWeakCollection::ADD_FUNCTION_DESCRIPTOR_INDEX, prototype->map()->last_added().as_int());
        self.native_context().set_weakmap_set(weakmap_set.deref());
        simple_install_function(self.isolate, prototype, c"has".p(), builtin::WeakMapPrototypeHas, 1, ADAPT, DONT_ENUM);
        install_to_string_tag_str(self.isolate, prototype, c"WeakMap".p());
        simple_install_function(
            self.isolate,
            prototype,
            c"getOrInsert".p(),
            builtin::WeakMapPrototypeGetOrInsert,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"getOrInsertComputed".p(),
            builtin::WeakMapPrototypeGetOrInsertComputed,
            2,
            ADAPT,
            DONT_ENUM,
        );
        self.native_context().set_initial_weakmap_prototype_map(prototype.map());
        // -- W e a k S e t
        let cons = install_function_str(
            self.isolate,
            global,
            c"WeakSet".p(),
            instance_types::JS_WEAK_SET_TYPE,
            size_of::<JSWeakSet>() as i32,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::WeakSetConstructor,
            0,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(self.isolate, cons, ContextField::JS_WEAK_SET_FUN_INDEX as i32);
        // Setup %WeakSetPrototype%.
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(cons.instance_prototype()),
            self.isolate(),
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"delete".p(),
            builtin::WeakSetPrototypeDelete,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(self.isolate, prototype, c"has".p(), builtin::WeakSetPrototypeHas, 1, ADAPT, DONT_ENUM);
        let weakset_add = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            prototype,
            c"add".p(),
            builtin::WeakSetPrototypeAdd,
            1,
            ADAPT,
            DONT_ENUM,
        ));
        // Check that index of "add" function in JSWeakCollection is correct.
        // DCHECK_EQ(JSWeakCollection::ADD_FUNCTION_DESCRIPTOR_INDEX, prototype->map()->last_added().as_int());
        self.native_context().set_weakset_add(weakset_add.deref());
        install_to_string_tag(
            self.isolate,
            prototype,
            DirectHandle::from_handle(factory.internalize_utf8_string(string_view::of(c"WeakSet"))),
        );
        self.native_context().set_initial_weakset_prototype_map(prototype.map());
        // -- P r o x y
        self.create_js_proxy_maps();
        // Proxy function map has prototype slot for storing initial map but does
        // not have a prototype property.
        let proxy_function_map = factory.create_function_map(
            FunctionMode::FUNCTION_WITHOUT_PROTOTYPE,
            MaybeDirectHandle::from_direct_handle(empty_function),
        );
        proxy_function_map.set_constructor(
            TaggedObject::from_tagged_impl(self.native_context().function_function().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        proxy_function_map.set_is_constructor(true);
        let name = <DirectHandle<String>>::from_handle_internalized_string(factory.proxy_string());
        let proxy_function =
            create_function_for_builtin(self.isolate(), name, proxy_function_map, builtin::ProxyConstructor, 2, ADAPT);
        self.isolate.proxy_map().set_constructor(
            TaggedObject::from_tagged_impl(proxy_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.native_context().set_proxy_function(proxy_function.deref());
        JSObject::add_property(
            self.isolate,
            global,
            DirectHandle::from_direct_handle(name),
            DirectHandle::from_direct_handle_js_function(proxy_function),
            DONT_ENUM,
        );
        // DCHECK(!proxy_function->has_prototype_property());
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(proxy_function),
            c"revocable".p(),
            builtin::ProxyRevocable,
            2,
            ADAPT,
            DONT_ENUM,
        );
        // -- R e f l e c t
        let reflect_string =
            <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"Reflect")));
        let reflect = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(self.isolate.object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::add_property(
            self.isolate,
            global,
            DirectHandle::from_direct_handle(reflect_string),
            DirectHandle::from_direct_handle_js_object(reflect),
            DONT_ENUM,
        );
        install_to_string_tag(self.isolate, reflect, reflect_string);
        simple_install_function(
            self.isolate,
            reflect,
            c"defineProperty".p(),
            builtin::ReflectDefineProperty,
            3,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            reflect,
            c"deleteProperty".p(),
            builtin::ReflectDeleteProperty,
            2,
            ADAPT,
            DONT_ENUM,
        );
        let apply = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            reflect,
            c"apply".p(),
            builtin::ReflectApply,
            3,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_reflect_apply(apply.deref());
        let construct = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate,
            reflect,
            c"construct".p(),
            builtin::ReflectConstruct,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_reflect_construct(construct.deref());
        simple_install_function(self.isolate, reflect, c"get".p(), builtin::ReflectGet, 2, DONT_ADAPT, DONT_ENUM);
        simple_install_function(
            self.isolate,
            reflect,
            c"getOwnPropertyDescriptor".p(),
            builtin::ReflectGetOwnPropertyDescriptor,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            reflect,
            c"getPrototypeOf".p(),
            builtin::ReflectGetPrototypeOf,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(self.isolate, reflect, c"has".p(), builtin::ReflectHas, 2, ADAPT, DONT_ENUM);
        simple_install_function(
            self.isolate,
            reflect,
            c"isExtensible".p(),
            builtin::ReflectIsExtensible,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(self.isolate, reflect, c"ownKeys".p(), builtin::ReflectOwnKeys, 1, ADAPT, DONT_ENUM);
        simple_install_function(
            self.isolate,
            reflect,
            c"preventExtensions".p(),
            builtin::ReflectPreventExtensions,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(self.isolate, reflect, c"set".p(), builtin::ReflectSet, 3, DONT_ADAPT, DONT_ENUM);
        simple_install_function(
            self.isolate,
            reflect,
            c"setPrototypeOf".p(),
            builtin::ReflectSetPrototypeOf,
            2,
            ADAPT,
            DONT_ENUM,
        );
        // --- B o u n d F u n c t i o n
        let mut map = <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
            instance_types::JS_BOUND_FUNCTION_TYPE,
            JSBoundFunction::HEADER_SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        map.set_constructor(
            TaggedObject::from_tagged_impl(self.native_context().object_function().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        map.set_is_callable(true);
        Map::set_prototype_isolate(
            self.isolate(),
            map,
            DirectHandle::from_direct_handle_js_function(empty_function),
            true,
        );
        let roc_attribs = DONT_ENUM | READ_ONLY;
        Map::ensure_descriptor_slack(self.isolate, map, 2);
        // length
        const { assert!(JSFunctionOrBoundFunctionOrWrappedFunction::LENGTH_DESCRIPTOR_INDEX == 0) };
        let mut d = Descriptor::accessor_constant(
            DirectHandle::from_handle_internalized_string(factory.length_string()),
            DirectHandle::<Object, Handle<Object>>::from_handle_accessor_info(factory.bound_function_length_accessor()),
            roc_attribs,
        );
        map.append_descriptor(self.isolate(), d.p());
        // name
        const { assert!(JSFunctionOrBoundFunctionOrWrappedFunction::NAME_DESCRIPTOR_INDEX == 1) };
        let mut d = Descriptor::accessor_constant(
            DirectHandle::from_handle_internalized_string(factory.name_string()),
            DirectHandle::<Object, Handle<Object>>::from_handle_accessor_info(factory.bound_function_name_accessor()),
            roc_attribs,
        );
        map.append_descriptor(self.isolate(), d.p());
        self.native_context().set_bound_function_without_constructor_map(map.deref());
        map = <DirectHandle<Map>>::from_handle(Map::copy(
            self.isolate,
            map,
            c"IsConstructor".p(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        map.set_is_constructor(true);
        self.native_context().set_bound_function_with_constructor_map(map.deref());
        // -- F i n a l i z a t i o n R e g i s t r y
        let finalization_registry_fun = install_function(
            self.isolate,
            global,
            DirectHandle::from_handle_internalized_string(factory.finalization_registry_string()),
            instance_types::JS_FINALIZATION_REGISTRY_TYPE,
            JSFinalizationRegistry::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::FinalizationRegistryConstructor,
            1,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            self.isolate,
            finalization_registry_fun,
            ContextField::JS_FINALIZATION_REGISTRY_FUNCTION_INDEX as i32,
        );
        let finalization_registry_prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(finalization_registry_fun.instance_prototype()),
            self.isolate(),
        );
        install_to_string_tag(
            self.isolate,
            finalization_registry_prototype,
            DirectHandle::from_handle_internalized_string(factory.finalization_registry_string()),
        );
        simple_install_function(
            self.isolate,
            finalization_registry_prototype,
            c"register".p(),
            builtin::FinalizationRegistryRegister,
            2,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            finalization_registry_prototype,
            c"unregister".p(),
            builtin::FinalizationRegistryUnregister,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        // -- W e a k R e f
        let weak_ref_fun = install_function_str(
            self.isolate,
            global,
            c"WeakRef".p(),
            instance_types::JS_WEAK_REF_TYPE,
            size_of::<JSWeakRef>() as i32,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::WeakRefConstructor,
            1,
            DONT_ADAPT,
        );
        install_with_intrinsic_default_proto(
            self.isolate,
            weak_ref_fun,
            ContextField::JS_WEAK_REF_FUNCTION_INDEX as i32,
        );
        let weak_ref_prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(weak_ref_fun.instance_prototype()),
            self.isolate(),
        );
        install_to_string_tag(
            self.isolate,
            weak_ref_prototype,
            DirectHandle::from_handle_internalized_string(factory.weak_ref_string()),
        );
        simple_install_function(
            self.isolate,
            weak_ref_prototype,
            c"deref".p(),
            builtin::WeakRefDeref,
            0,
            ADAPT,
            DONT_ENUM,
        );
        // --- sloppy arguments map
        let arguments_string = <DirectHandle<String>>::from_handle_internalized_string(factory.arguments_string());
        let function = create_function_for_builtin_with_prototype(
            self.isolate(),
            arguments_string,
            builtin::Illegal,
            DirectHandleJSReceiverNull::from_handle_js_object(self.isolate().initial_object_prototype()),
            instance_types::JS_ARGUMENTS_OBJECT_TYPE,
            JSSloppyArgumentsObject::SIZE,
            2,
            MutableMode::MUTABLE,
            0,
            DONT_ADAPT,
        );
        let mut map = <DirectHandle<Map>>::with_object(function.initial_map(), self.isolate());
        // Create the descriptor array for the arguments object.
        Map::ensure_descriptor_slack(self.isolate, map, 2);
        // length
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(factory.length_string()),
            JSSloppyArgumentsObject::LENGTH_OFFSET,
            DONT_ENUM,
            Representation::tagged(),
            true,
        );
        map.append_descriptor(self.isolate(), d.p());
        // callee
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(factory.callee_string()),
            JSSloppyArgumentsObject::CALLEE_OFFSET,
            DONT_ENUM,
            Representation::tagged(),
            true,
        );
        map.append_descriptor(self.isolate(), d.p());
        // @@iterator method is added later.

        self.native_context().set_sloppy_arguments_map(map.deref());
        // DCHECK(!map->is_dictionary_map());
        // DCHECK(is_object_elements_kind(map->elements_kind()));
        // --- fast and slow aliased arguments map
        let mut map = <DirectHandle<Map>>::from_handle(self.isolate.sloppy_arguments_map());
        map = <DirectHandle<Map>>::from_handle(Map::copy(
            self.isolate,
            map,
            c"FastAliasedArguments".p(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        map.set_elements_kind(ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS);
        // DCHECK_EQ(2, map->get_in_object_properties());
        self.native_context().set_fast_aliased_arguments_map(map.deref());
        map = <DirectHandle<Map>>::from_handle(Map::copy(
            self.isolate,
            map,
            c"SlowAliasedArguments".p(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        map.set_elements_kind(ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS);
        // DCHECK_EQ(2, map->get_in_object_properties());
        self.native_context().set_slow_aliased_arguments_map(map.deref());
        // --- strict mode arguments map
        let attributes = DONT_ENUM | DONT_DELETE | READ_ONLY;
        // Create the ThrowTypeError function.
        let callee = <DirectHandle<AccessorPair>>::from_handle(factory.new_accessor_pair());
        let poison = self.get_throw_type_error_intrinsic();
        // Install the ThrowTypeError function.
        callee.set_getter(
            TaggedObject::from_tagged_impl(poison.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        callee.set_setter(
            TaggedObject::from_tagged_impl(poison.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Create the map. Allocate one in-object field for length.
        let mut map = <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
            instance_types::JS_ARGUMENTS_OBJECT_TYPE,
            JSStrictArgumentsObject::SIZE,
            ElementsKind::PACKED_ELEMENTS,
            1,
            AllocationType::Map,
        ));
        // Create the descriptor array for the arguments object.
        Map::ensure_descriptor_slack(self.isolate, map, 2);
        // length
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(factory.length_string()),
            JSStrictArgumentsObject::LENGTH_OFFSET,
            DONT_ENUM,
            Representation::tagged(),
            true,
        );
        map.append_descriptor(self.isolate(), d.p());
        // callee
        let mut d = Descriptor::accessor_constant(
            DirectHandle::from_handle_internalized_string(factory.callee_string()),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_pair(callee),
            attributes,
        );
        map.append_descriptor(self.isolate(), d.p());
        // @@iterator method is added later.

        // DCHECK_EQ(native_context()->object_function()->prototype(), *isolate->initial_object_prototype());
        Map::set_prototype_isolate(
            self.isolate(),
            map,
            DirectHandle::from_handle_js_object(self.isolate.initial_object_prototype()),
            true,
        );
        // Copy constructor from the sloppy arguments boilerplate.
        map.set_constructor(
            self.native_context().sloppy_arguments_map().get_constructor(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.native_context().set_strict_arguments_map(map.deref());
        // DCHECK(!map->is_dictionary_map());
        // DCHECK(is_object_elements_kind(map->elements_kind()));
        // --- context extension
        // Create a function for the context extension objects.
        let context_extension_fun = create_function(
            self.isolate,
            DirectHandle::from_handle_internalized_string(factory.empty_string()),
            instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE,
            JSObject::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::Illegal,
            0,
            DONT_ADAPT,
        );
        self.native_context().set_context_extension_function(context_extension_fun.deref());
        // Set up the call-as-function delegate.
        let delegate = <DirectHandle<JSFunction>>::from_handle(simple_create_function(
            self.isolate,
            DirectHandle::from_handle_internalized_string(factory.empty_string()),
            builtin::HandleApiCallAsFunctionDelegate,
            0,
            DONT_ADAPT,
        ));
        self.native_context().set_call_as_function_delegate(delegate.deref());
        // Set up the call-as-constructor delegate.
        let delegate = <DirectHandle<JSFunction>>::from_handle(simple_create_function(
            self.isolate,
            DirectHandle::from_handle_internalized_string(factory.empty_string()),
            builtin::HandleApiCallAsConstructorDelegate,
            0,
            DONT_ADAPT,
        ));
        self.native_context().set_call_as_constructor_delegate(delegate.deref());
        // -- D i s p o s a b l e S t a c k
        let js_disposable_stack_map = <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
            instance_types::JS_DISPOSABLE_STACK_BASE_TYPE,
            size_of::<JSDisposableStackBase>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        js_disposable_stack_map.set_constructor(
            TaggedObject::from_tagged_impl(self.native_context().object_function().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.native_context().set_js_disposable_stack_map(js_disposable_stack_map.deref());
        log!(self.isolate(), map_details(js_disposable_stack_map.deref()));
        // SyncDisposableStack
        let disposable_stack_function = install_function_str(
            self.isolate(),
            global,
            c"DisposableStack".p(),
            instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE,
            size_of::<JSSyncDisposableStack>() as i32,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::DisposableStackConstructor,
            0,
            DONT_ADAPT,
        );
        let sync_disposable_stack_prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(disposable_stack_function.instance_prototype()),
            self.isolate(),
        );
        install_with_intrinsic_default_proto(
            self.isolate(),
            disposable_stack_function,
            ContextField::JS_DISPOSABLE_STACK_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            self.isolate(),
            sync_disposable_stack_prototype,
            c"use".p(),
            builtin::DisposableStackPrototypeUse,
            1,
            ADAPT,
            DONT_ENUM,
        );
        let dispose = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate(),
            sync_disposable_stack_prototype,
            c"dispose".p(),
            builtin::DisposableStackPrototypeDispose,
            0,
            ADAPT,
            DONT_ENUM,
        ));
        JSObject::add_property(
            self.isolate(),
            sync_disposable_stack_prototype,
            DirectHandle::from_handle_symbol(factory.dispose_symbol()),
            DirectHandle::from_direct_handle_js_function(dispose),
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            sync_disposable_stack_prototype,
            c"adopt".p(),
            builtin::DisposableStackPrototypeAdopt,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            sync_disposable_stack_prototype,
            c"defer".p(),
            builtin::DisposableStackPrototypeDefer,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            sync_disposable_stack_prototype,
            c"move".p(),
            builtin::DisposableStackPrototypeMove,
            0,
            ADAPT,
            DONT_ENUM,
        );
        install_to_string_tag_str(self.isolate(), sync_disposable_stack_prototype, c"DisposableStack".p());
        simple_install_getter(
            self.isolate(),
            sync_disposable_stack_prototype,
            DirectHandle::from_handle_internalized_string(factory.disposed_string()),
            builtin::DisposableStackPrototypeGetDisposed,
            ADAPT,
        );
        // AsyncDisposableStack
        let async_disposable_stack_function = install_function_str(
            self.isolate(),
            global,
            c"AsyncDisposableStack".p(),
            instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE,
            size_of::<JSAsyncDisposableStack>() as i32,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::AsyncDisposableStackConstructor,
            0,
            DONT_ADAPT,
        );
        let async_disposable_stack_prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(async_disposable_stack_function.instance_prototype()),
            self.isolate(),
        );
        install_with_intrinsic_default_proto(
            self.isolate(),
            async_disposable_stack_function,
            ContextField::JS_ASYNC_DISPOSABLE_STACK_FUNCTION_INDEX as i32,
        );
        simple_install_function(
            self.isolate(),
            async_disposable_stack_prototype,
            c"use".p(),
            builtin::AsyncDisposableStackPrototypeUse,
            1,
            ADAPT,
            DONT_ENUM,
        );
        let dispose_async = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate(),
            async_disposable_stack_prototype,
            c"disposeAsync".p(),
            builtin::AsyncDisposableStackPrototypeDisposeAsync,
            0,
            ADAPT,
            DONT_ENUM,
        ));
        JSObject::add_property(
            self.isolate(),
            async_disposable_stack_prototype,
            DirectHandle::from_handle_symbol(factory.async_dispose_symbol()),
            DirectHandle::from_direct_handle_js_function(dispose_async),
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            async_disposable_stack_prototype,
            c"adopt".p(),
            builtin::AsyncDisposableStackPrototypeAdopt,
            2,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            async_disposable_stack_prototype,
            c"defer".p(),
            builtin::AsyncDisposableStackPrototypeDefer,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            async_disposable_stack_prototype,
            c"move".p(),
            builtin::AsyncDisposableStackPrototypeMove,
            0,
            ADAPT,
            DONT_ENUM,
        );
        install_to_string_tag_str(self.isolate(), async_disposable_stack_prototype, c"AsyncDisposableStack".p());
        simple_install_getter(
            self.isolate(),
            async_disposable_stack_prototype,
            DirectHandle::from_handle_internalized_string(factory.disposed_string()),
            builtin::AsyncDisposableStackPrototypeGetDisposed,
            ADAPT,
        );
        // Add symbols to iterator prototypes
        let iterator_prototype =
            <DirectHandle<JSObject>>::with_object(self.native_context().initial_iterator_prototype(), self.isolate());
        install_function_at_symbol(
            self.isolate(),
            iterator_prototype,
            DirectHandle::from_handle(factory.dispose_symbol()),
            c"[Symbol.dispose]".p(),
            builtin::IteratorPrototypeDispose,
            0,
            ADAPT,
            DONT_ENUM,
        );
        let async_iterator_prototype = <DirectHandle<JSObject>>::with_object(
            self.native_context().initial_async_iterator_prototype(),
            self.isolate(),
        );
        install_function_at_symbol(
            self.isolate(),
            async_iterator_prototype,
            DirectHandle::from_handle(factory.async_dispose_symbol()),
            c"[Symbol.asyncDispose]".p(),
            builtin::AsyncIteratorPrototypeAsyncDispose,
            0,
            ADAPT,
            DONT_ENUM,
        );
    }

    pub unsafe fn install_typed_array(
        &self,
        name: Ptr<i8>,
        elements_kind: ElementsKind,
        constructor_type: InstanceType,
        rab_gsab_initial_map_index: i32,
    ) -> DirectHandle<JSFunction> {
        let global = <DirectHandle<JSObject>>::with_object(
            <Tagged<JSObject>>::from_tagged(self.native_context().global_object()),
            self.isolate(),
        );
        let typed_array_prototype = <DirectHandle<JSObject>>::from_handle(self.isolate().typed_array_prototype());
        let typed_array_function = <DirectHandle<JSFunction>>::from_handle(self.isolate().typed_array_function());
        let result = install_function_str(
            self.isolate(),
            global,
            name,
            instance_types::JS_TYPED_ARRAY_TYPE,
            JSTypedArray::SIZE_WITH_EMBEDDER_FIELDS,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(self.factory().the_hole_value()),
            builtin::TypedArrayConstructor,
            3,
            DONT_ADAPT,
        );
        result.initial_map().set_elements_kind(elements_kind);
        check!(
            Ptr::to(&mut JSObject::set_prototype(
                self.isolate(),
                DirectHandle::from_direct_handle_js_function(result),
                DirectHandle::from_direct_handle_js_function(typed_array_function),
                false,
                ShouldThrow::DontThrow
            ))
            .from_just_move(),
            c"JSObject::SetPrototype(isolate(), result, typed_array_function, false, kDontThrow) .FromJust()"
        );
        let bytes_per_element = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(
            Smi::from_int(1i32.wrapping_shl(elements_kind_to_shift_size(elements_kind) as u32)),
            self.isolate(),
        );
        install_constant(
            self.isolate(),
            DirectHandle::from_direct_handle_js_function(result),
            c"BYTES_PER_ELEMENT".p(),
            DirectHandle::from_direct_handle_smi(bytes_per_element),
        );
        // TODO(v8:11256, ishell): given the granularity of typed array constructor
        // protectors, consider creating only one constructor instance type for all
        // typed array constructors.
        set_constructor_instance_type(self.isolate, result, constructor_type);
        // Setup prototype object.
        // DCHECK(is_js_object(result->prototype()));
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSAny, _, Tagged<JSObject>>(result.prototype()),
            self.isolate(),
        );
        check!(
            Ptr::to(&mut JSObject::set_prototype(
                self.isolate(),
                prototype,
                DirectHandle::from_direct_handle_js_object(typed_array_prototype),
                false,
                ShouldThrow::DontThrow
            ))
            .from_just_move(),
            c"JSObject::SetPrototype(isolate(), prototype, typed_array_prototype, false, kDontThrow) .FromJust()"
        );
        check_ne!(
            prototype.map().base.base.ptr(),
            self.isolate.initial_object_prototype().map().base.base.ptr(),
            c"prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()"
        );
        prototype.map().set_instance_type(instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE);
        install_constant(
            self.isolate(),
            prototype,
            c"BYTES_PER_ELEMENT".p(),
            DirectHandle::from_direct_handle_smi(bytes_per_element),
        );
        // RAB / GSAB backed TypedArrays don't have separate constructors, but they
        // have their own maps. Create the corresponding map here.
        let rab_gsab_initial_map =
            <DirectHandle<Map>>::from_handle(self.factory().new_contextful_map_for_current_context(
                instance_types::JS_TYPED_ARRAY_TYPE,
                JSTypedArray::SIZE_WITH_EMBEDDER_FIELDS,
                get_corresponding_rab_gsab_elements_kind(elements_kind),
                0,
                AllocationType::Map,
            ));
        rab_gsab_initial_map.set_constructor(
            TaggedObject::from_tagged_impl(result.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.native_context().set(
            rab_gsab_initial_map_index,
            TaggedObject::from_tagged_impl(rab_gsab_initial_map.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            RELEASE_STORE,
        );
        Map::set_prototype_isolate(
            self.isolate(),
            rab_gsab_initial_map,
            DirectHandle::from_direct_handle_js_object(prototype),
            true,
        );
        result
    }

    pub unsafe fn initialize_experimental_global(&self) {
        self.initialize_global_harmony_import_attributes();
        self.initialize_global_harmony_temporal();
        self.initialize_global_js_esm_ns_reexport();
        self.initialize_global_js_iterator_join();
        self.initialize_global_js_iterator_sequencing();
        self.initialize_global_js_joint_iteration();
        self.initialize_global_js_pr_3883();
        self.initialize_global_js_iterator_includes();
        self.initialize_global_js_import_text();
        self.initialize_global_js_immutable_arraybuffer();
        self.initialize_global_js_import_bytes();
        self.initialize_global_js_defer_import_eval();
        self.initialize_global_js_regexp_buffer_boundaries();
        self.initialize_global_harmony_shadow_realm();
        self.initialize_global_harmony_intl_best_fit_matcher();
        self.initialize_global_js_decorators();
        self.initialize_global_js_source_phase_imports();
        self.initialize_global_regexp_linear_flag();
        self.initialize_global_sharedarraybuffer();
        self.initialize_global_queue_microtask();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCallScope {
    pub top: Ptr<ThreadLocalTop>,
    pub previous_stack_height: usize,
}

impl TryCallScope {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().top = isolate.thread_local_top_mut();
        self.top.increment_call_depth_try_call_scope(self.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.top.decrement_call_depth_try_call_scope(self.p()); }
}

impl rt::Destroy for TryCallScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TryCallScope) { TryCallScope::destroy(&*this) }
}

impl Genesis {
    pub unsafe fn compile_extension(isolate: Ptr<Isolate>, extension: Ptr<Extension>) -> bool {
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut function_info = <DirectHandle<SharedFunctionInfo>>::new();
        // TODO(crbug.com/562847435): Make v8::Extension::source() non-const to avoid
        // the const_cast.
        let source = isolate.factory().new_external_string_from_one_byte(extension.source()).to_handle_checked();
        // DCHECK(source->is_one_byte_representation());
        // If we can't find the function in the cache, we compile a new
        // function and insert it into the cache.
        let name = string_view::from_value(extension.name());
        let cache = isolate.bootstrapper().extensions_cache();
        let context = <DirectHandle<Context>>::with_object(isolate.context(), isolate);
        // DCHECK(IsNativeContext(*context));
        if !cache.lookup(isolate, name, function_info.p()) {
            let script_name = factory.new_string_from_utf8(name, AllocationType::Young).to_handle_checked();
            let mut compilation_details = CompilationDetails::new();
            let maybe_function_info = Compiler::get_shared_function_info_for_script_with_extension(
                isolate,
                source,
                Ptr::to(&mut ScriptDetails::with_script_name(
                    Handle::from_handle(script_name),
                    ScriptOriginOptions::with_is_shared_cross_origin(false, false, false, false),
                )),
                extension,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NativesFlag::EXTENSION_CODE,
                compilation_details.p(),
            );
            if !maybe_function_info.to_handle(function_info.p()) {
                return false;
            }
            (*cache).add(isolate, name, function_info);
        }
        // Set up the function context. Conceptually, we should clone the
        // function before overwriting the context but since we're in a
        // single-threaded environment it is not strictly necessary.
        let fun: DirectHandle<JSFunction> = {
            rt::local!(t = JSFunctionBuilder::construct(isolate, function_info, context));
            <DirectHandle<JSFunction>>::from_handle(t.build())
        };
        // Call function using either the runtime object or the global
        // object as the receiver. Provide no parameters.
        let receiver = DirectHandle::<Object, Handle<Object>>::from_handle_js_global_object(isolate.global_object());
        let host_defined_options = <DirectHandle<FixedArray>>::from_handle(isolate.factory().empty_fixed_array());
        rt::object!(try_call_scope = TryCallScope::construct(isolate));
        // Blink generally assumes that context creation (where extension compilation
        // is part) cannot be interrupted.
        rt::object!(postpone = PostponeInterruptsScope::construct(isolate, StackGuard::ALL_INTERRUPTS));
        !Execution::try_call_script(isolate, fun, receiver, host_defined_options).is_null()
    }

    pub unsafe fn initialize_iterator_functions(&self) {
        let isolate = self.isolate;
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let native_context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
        let iterator_prototype =
            <DirectHandle<JSObject>>::with_object(native_context.initial_iterator_prototype(), isolate);
        // -- G e n e r a t o r
        let iter = PrototypeIterator::new(isolate, native_context.generator_function_map(), WhereToEnd::END_AT_NULL);
        let generator_function_prototype =
            <DirectHandle<JSObject>>::with_object(iter.get_current::<JSObject, Tagged<JSObject>>(), isolate);
        let generator_function_function = create_function_str(
            isolate,
            c"GeneratorFunction".p(),
            instance_types::JS_FUNCTION_TYPE,
            JSFunctionWithPrototype::MIN_SIZE,
            0,
            DirectHandleJSReceiverNull::from_direct_handle_js_object(generator_function_prototype),
            builtin::GeneratorFunctionConstructor,
            1,
            DONT_ADAPT,
        );
        generator_function_function.set_prototype_or_initial_map(
            TaggedUnionMapJSReceiver::from_tagged(native_context.generator_function_map()),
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
            DirectHandle::from_direct_handle_js_function(generator_function_function),
            DirectHandle::from_handle_js_function(isolate.function_function()),
        );
        JSObject::add_property(
            isolate,
            generator_function_prototype,
            DirectHandle::from_handle_internalized_string(factory.constructor_string()),
            DirectHandle::from_direct_handle_js_function(generator_function_function),
            DONT_ENUM | READ_ONLY,
        );
        native_context.generator_function_map().set_constructor(
            TaggedObject::from_tagged_impl(generator_function_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        native_context.generator_function_with_name_map().set_constructor(
            TaggedObject::from_tagged_impl(generator_function_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // -- A s y n c G e n e r a t o r
        let iter =
            PrototypeIterator::new(isolate, native_context.async_generator_function_map(), WhereToEnd::END_AT_NULL);
        let async_generator_function_prototype =
            <DirectHandle<JSObject>>::with_object(iter.get_current::<JSObject, Tagged<JSObject>>(), isolate);
        let async_generator_function_function = create_function_str(
            isolate,
            c"AsyncGeneratorFunction".p(),
            instance_types::JS_FUNCTION_TYPE,
            JSFunctionWithPrototype::MIN_SIZE,
            0,
            DirectHandleJSReceiverNull::from_direct_handle_js_object(async_generator_function_prototype),
            builtin::AsyncGeneratorFunctionConstructor,
            1,
            DONT_ADAPT,
        );
        async_generator_function_function.set_prototype_or_initial_map(
            TaggedUnionMapJSReceiver::from_tagged(native_context.async_generator_function_map()),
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
            DirectHandle::from_direct_handle_js_function(async_generator_function_function),
            DirectHandle::from_handle_js_function(isolate.function_function()),
        );
        JSObject::add_property(
            isolate,
            async_generator_function_prototype,
            DirectHandle::from_handle_internalized_string(factory.constructor_string()),
            DirectHandle::from_direct_handle_js_function(async_generator_function_function),
            DONT_ENUM | READ_ONLY,
        );
        native_context.async_generator_function_map().set_constructor(
            TaggedObject::from_tagged_impl(async_generator_function_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        native_context.async_generator_function_with_name_map().set_constructor(
            TaggedObject::from_tagged_impl(async_generator_function_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // -- S e t I t e r a t o r
        // Setup %SetIteratorPrototype%.
        let prototype = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::force_set_prototype(
            isolate,
            prototype,
            DirectHandle::from_direct_handle_js_object(iterator_prototype),
        );
        install_to_string_tag(
            isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.set_iterator_string()),
        );
        // Install the next function on the {prototype}.
        install_function_with_builtin_id(isolate, prototype, c"next".p(), builtin::SetIteratorPrototypeNext, 0, ADAPT);
        native_context.set_initial_set_iterator_prototype(prototype.deref());
        check_ne!(
            prototype.map().base.base.ptr(),
            self.isolate.initial_object_prototype().map().base.base.ptr(),
            c"prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()"
        );
        prototype.map().set_instance_type(instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE);
        // Setup SetIterator constructor.
        let set_iterator_function = create_function_str(
            isolate,
            c"SetIterator".p(),
            instance_types::JS_SET_VALUE_ITERATOR_TYPE,
            JSCollectionIterator::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_direct_handle_js_object(prototype),
            builtin::Illegal,
            0,
            DONT_ADAPT,
        );
        set_iterator_function.shared().set_native(false);
        let set_value_iterator_map = <DirectHandle<Map>>::with_object(set_iterator_function.initial_map(), isolate);
        native_context.set_set_value_iterator_map(set_value_iterator_map.deref());
        let set_key_value_iterator_map = <DirectHandle<Map>>::from_handle(Map::copy(
            isolate,
            set_value_iterator_map,
            c"JS_SET_KEY_VALUE_ITERATOR_TYPE".p(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        set_key_value_iterator_map.set_instance_type(instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE);
        native_context.set_set_key_value_iterator_map(set_key_value_iterator_map.deref());
        // -- M a p I t e r a t o r
        // Setup %MapIteratorPrototype%.
        let prototype = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::force_set_prototype(
            isolate,
            prototype,
            DirectHandle::from_direct_handle_js_object(iterator_prototype),
        );
        install_to_string_tag(
            isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.map_iterator_string()),
        );
        // Install the next function on the {prototype}.
        install_function_with_builtin_id(isolate, prototype, c"next".p(), builtin::MapIteratorPrototypeNext, 0, ADAPT);
        native_context.set_initial_map_iterator_prototype(prototype.deref());
        check_ne!(
            prototype.map().base.base.ptr(),
            self.isolate.initial_object_prototype().map().base.base.ptr(),
            c"prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()"
        );
        prototype.map().set_instance_type(instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE);
        // Setup MapIterator constructor.
        let map_iterator_function = create_function_str(
            isolate,
            c"MapIterator".p(),
            instance_types::JS_MAP_KEY_ITERATOR_TYPE,
            JSCollectionIterator::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_direct_handle_js_object(prototype),
            builtin::Illegal,
            0,
            DONT_ADAPT,
        );
        map_iterator_function.shared().set_native(false);
        let map_key_iterator_map = <DirectHandle<Map>>::with_object(map_iterator_function.initial_map(), isolate);
        native_context.set_map_key_iterator_map(map_key_iterator_map.deref());
        let map_key_value_iterator_map = <DirectHandle<Map>>::from_handle(Map::copy(
            isolate,
            map_key_iterator_map,
            c"JS_MAP_KEY_VALUE_ITERATOR_TYPE".p(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        map_key_value_iterator_map.set_instance_type(instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE);
        native_context.set_map_key_value_iterator_map(map_key_value_iterator_map.deref());
        let map_value_iterator_map = <DirectHandle<Map>>::from_handle(Map::copy(
            isolate,
            map_key_iterator_map,
            c"JS_MAP_VALUE_ITERATOR_TYPE".p(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        map_value_iterator_map.set_instance_type(instance_types::JS_MAP_VALUE_ITERATOR_TYPE);
        native_context.set_map_value_iterator_map(map_value_iterator_map.deref());
        // -- A s y n c F u n c t i o n
        // Builtin functions for AsyncFunction.
        let iter = PrototypeIterator::new(isolate, native_context.async_function_map(), WhereToEnd::END_AT_NULL);
        let async_function_prototype =
            <DirectHandle<JSObject>>::with_object(iter.get_current::<JSObject, Tagged<JSObject>>(), isolate);
        let async_function_constructor = create_function_str(
            isolate,
            c"AsyncFunction".p(),
            instance_types::JS_FUNCTION_TYPE,
            JSFunctionWithPrototype::MIN_SIZE,
            0,
            DirectHandleJSReceiverNull::from_direct_handle_js_object(async_function_prototype),
            builtin::AsyncFunctionConstructor,
            1,
            DONT_ADAPT,
        );
        async_function_constructor.set_prototype_or_initial_map(
            TaggedUnionMapJSReceiver::from_tagged(native_context.async_function_map()),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        install_with_intrinsic_default_proto(
            isolate,
            async_function_constructor,
            ContextField::ASYNC_FUNCTION_FUNCTION_INDEX as i32,
        );
        native_context.set_async_function_constructor(async_function_constructor.deref());
        JSObject::force_set_prototype(
            isolate,
            DirectHandle::from_direct_handle_js_function(async_function_constructor),
            DirectHandle::from_handle_js_function(isolate.function_function()),
        );
        JSObject::add_property(
            isolate,
            async_function_prototype,
            DirectHandle::from_handle_internalized_string(factory.constructor_string()),
            DirectHandle::from_direct_handle_js_function(async_function_constructor),
            DONT_ENUM | READ_ONLY,
        );
        // Async functions don't have a prototype, but they use generator objects
        // under the hood to model the suspend/resume (in await). Instead of using
        // the "prototype" / initial_map machinery (like for (async) generators),
        // there's one global (per native context) map here that is used for the
        // async function generator objects. These objects never escape to user
        // JavaScript anyways.
        let async_function_object_map =
            <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
                instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE,
                size_of::<JSAsyncFunctionObject>() as i32,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                AllocationType::Map,
            ));
        native_context.set_async_function_object_map(async_function_object_map.deref());
        self.isolate.async_function_map().set_constructor(
            TaggedObject::from_tagged_impl(async_function_constructor.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.isolate.async_function_with_name_map().set_constructor(
            TaggedObject::from_tagged_impl(async_function_constructor.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn initialize_call_site_builtins(&self) {
        let factory = self.isolate().factory();
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        // -- C a l l S i t e
        // Builtin functions for CallSite.

        // CallSites are a special case; the constructor is for our private use
        // only, therefore we set it up as a builtin that throws. Internally, we use
        // CallSiteUtils::Construct to create CallSite objects.

        let callsite_fun = create_function_str(
            self.isolate(),
            c"CallSite".p(),
            instance_types::JS_OBJECT_TYPE,
            JSObject::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::UnsupportedThrower,
            0,
            DONT_ADAPT,
        );
        self.isolate().native_context().set_callsite_function(callsite_fun.deref());
        // Setup CallSite.prototype.
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(callsite_fun.instance_prototype()),
            self.isolate(),
        );
        let mut infos: [InitializeCallSiteBuiltinsFunctionInfo; 22] = [
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getColumnNumber".p(),
                id: builtin::CallSitePrototypeGetColumnNumber,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getEnclosingColumnNumber".p(),
                id: builtin::CallSitePrototypeGetEnclosingColumnNumber,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getEnclosingLineNumber".p(),
                id: builtin::CallSitePrototypeGetEnclosingLineNumber,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getEvalOrigin".p(),
                id: builtin::CallSitePrototypeGetEvalOrigin,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getFileName".p(),
                id: builtin::CallSitePrototypeGetFileName,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getFunction".p(),
                id: builtin::CallSitePrototypeGetFunction,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getFunctionName".p(),
                id: builtin::CallSitePrototypeGetFunctionName,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getLineNumber".p(),
                id: builtin::CallSitePrototypeGetLineNumber,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getMethodName".p(),
                id: builtin::CallSitePrototypeGetMethodName,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getPosition".p(),
                id: builtin::CallSitePrototypeGetPosition,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getPromiseIndex".p(),
                id: builtin::CallSitePrototypeGetPromiseIndex,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getScriptNameOrSourceURL".p(),
                id: builtin::CallSitePrototypeGetScriptNameOrSourceURL,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getScriptHash".p(),
                id: builtin::CallSitePrototypeGetScriptHash,
            },
            InitializeCallSiteBuiltinsFunctionInfo { name: c"getThis".p(), id: builtin::CallSitePrototypeGetThis },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"getTypeName".p(),
                id: builtin::CallSitePrototypeGetTypeName,
            },
            InitializeCallSiteBuiltinsFunctionInfo { name: c"isAsync".p(), id: builtin::CallSitePrototypeIsAsync },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"isConstructor".p(),
                id: builtin::CallSitePrototypeIsConstructor,
            },
            InitializeCallSiteBuiltinsFunctionInfo { name: c"isEval".p(), id: builtin::CallSitePrototypeIsEval },
            InitializeCallSiteBuiltinsFunctionInfo { name: c"isNative".p(), id: builtin::CallSitePrototypeIsNative },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"isPromiseAll".p(),
                id: builtin::CallSitePrototypeIsPromiseAll,
            },
            InitializeCallSiteBuiltinsFunctionInfo {
                name: c"isToplevel".p(),
                id: builtin::CallSitePrototypeIsToplevel,
            },
            InitializeCallSiteBuiltinsFunctionInfo { name: c"toString".p(), id: builtin::CallSitePrototypeToString },
        ];
        let attrs = DONT_ENUM | DONT_DELETE | READ_ONLY;
        for info in rt::each_in(infos.p()) {
            simple_install_function(self.isolate(), prototype, info.name, info.id, 0, ADAPT, attrs);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeCallSiteBuiltinsFunctionInfo {
    pub name: Ptr<i8>,
    pub id: Builtin,
}

impl Genesis {
    pub unsafe fn initialize_console(&self, extras_binding: DirectHandle<JSObject>) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let factory = self.isolate.factory();
        // -- C o n s o l e
        let name = <DirectHandle<String>>::from_handle_internalized_string(factory.console_string());
        let context = <DirectHandle<NativeContext>>::from_handle(self.isolate.native_context());
        let global = <DirectHandle<JSGlobalObject>>::with_object(context.global_object(), self.isolate());
        let info = <DirectHandle<SharedFunctionInfo>>::from_handle(factory.new_shared_function_info_for_builtin(
            MaybeDirectHandle::from_direct_handle(name),
            builtin::Illegal,
            0,
            DONT_ADAPT,
            FunctionKind::NormalFunction,
        ));
        info.set_language_mode(LanguageMode::Strict);
        let cons: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    self.isolate(),
                    info,
                    DirectHandle::from_direct_handle_native_context(context)
                )
            );
            <DirectHandle<JSFunction>>::from_handle(t.build())
        };
        let empty = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(self.isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSFunction::set_prototype(self.isolate, cons, DirectHandle::from_direct_handle_js_object(empty));
        let console = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            cons,
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        // DCHECK(is_js_object(*console));
        JSObject::add_property(
            self.isolate,
            extras_binding,
            DirectHandle::from_direct_handle(name),
            DirectHandle::from_direct_handle_js_object(console),
            DONT_ENUM,
        );
        // TODO(v8:11989): remove this in the next release
        JSObject::add_property(
            self.isolate,
            DirectHandle::from_direct_handle_js_global_object(global),
            DirectHandle::from_direct_handle(name),
            DirectHandle::from_direct_handle_js_object(console),
            DONT_ENUM,
        );
        simple_install_function(self.isolate, console, c"debug".p(), builtin::ConsoleDebug, 0, DONT_ADAPT, NONE);
        simple_install_function(self.isolate, console, c"error".p(), builtin::ConsoleError, 0, DONT_ADAPT, NONE);
        simple_install_function(self.isolate, console, c"info".p(), builtin::ConsoleInfo, 0, DONT_ADAPT, NONE);
        simple_install_function(self.isolate, console, c"log".p(), builtin::ConsoleLog, 0, DONT_ADAPT, NONE);
        simple_install_function(self.isolate, console, c"warn".p(), builtin::ConsoleWarn, 0, DONT_ADAPT, NONE);
        simple_install_function(self.isolate, console, c"dir".p(), builtin::ConsoleDir, 0, DONT_ADAPT, NONE);
        simple_install_function(self.isolate, console, c"dirxml".p(), builtin::ConsoleDirXml, 0, DONT_ADAPT, NONE);
        simple_install_function(self.isolate, console, c"table".p(), builtin::ConsoleTable, 0, DONT_ADAPT, NONE);
        simple_install_function(self.isolate, console, c"trace".p(), builtin::ConsoleTrace, 0, DONT_ADAPT, NONE);
        simple_install_function(self.isolate, console, c"group".p(), builtin::ConsoleGroup, 0, DONT_ADAPT, NONE);
        simple_install_function(
            self.isolate,
            console,
            c"groupCollapsed".p(),
            builtin::ConsoleGroupCollapsed,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function(self.isolate, console, c"groupEnd".p(), builtin::ConsoleGroupEnd, 0, DONT_ADAPT, NONE);
        simple_install_function(self.isolate, console, c"clear".p(), builtin::ConsoleClear, 0, DONT_ADAPT, NONE);
        simple_install_function(self.isolate, console, c"count".p(), builtin::ConsoleCount, 0, DONT_ADAPT, NONE);
        simple_install_function(
            self.isolate,
            console,
            c"countReset".p(),
            builtin::ConsoleCountReset,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function(self.isolate, console, c"assert".p(), builtin::FastConsoleAssert, 0, DONT_ADAPT, NONE);
        simple_install_function(self.isolate, console, c"profile".p(), builtin::ConsoleProfile, 0, DONT_ADAPT, NONE);
        simple_install_function(
            self.isolate,
            console,
            c"profileEnd".p(),
            builtin::ConsoleProfileEnd,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function(self.isolate, console, c"time".p(), builtin::ConsoleTime, 0, DONT_ADAPT, NONE);
        simple_install_function(self.isolate, console, c"timeLog".p(), builtin::ConsoleTimeLog, 0, DONT_ADAPT, NONE);
        simple_install_function(self.isolate, console, c"timeEnd".p(), builtin::ConsoleTimeEnd, 0, DONT_ADAPT, NONE);
        simple_install_function(
            self.isolate,
            console,
            c"timeStamp".p(),
            builtin::ConsoleTimeStamp,
            0,
            DONT_ADAPT,
            NONE,
        );
        simple_install_function(self.isolate, console, c"context".p(), builtin::ConsoleContext, 1, DONT_ADAPT, NONE);
        install_to_string_tag_str(self.isolate, console, c"console".p());
    }

    pub unsafe fn initialize_global_harmony_import_attributes(&self) {}

    pub unsafe fn initialize_global_js_import_text(&self) {}

    pub unsafe fn initialize_global_js_regexp_buffer_boundaries(&self) {}

    pub unsafe fn initialize_global_js_decorators(&self) {}

    pub unsafe fn initialize_global_js_import_bytes(&self) {}

    pub unsafe fn initialize_global_harmony_intl_best_fit_matcher(&self) {}

    pub unsafe fn initialize_global_js_esm_ns_reexport(&self) {}

    pub unsafe fn initialize_global_js_pr_3883(&self) {}

    pub unsafe fn initialize_global_js_immutable_arraybuffer(&self) {
        if !V8_FLAGS.js_immutable_arraybuffer.to_value() {
            return;
        }
        let array_buffer_fun =
            <DirectHandle<JSFunction>>::with_object(self.native_context().array_buffer_fun(), self.isolate());
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(array_buffer_fun.instance_prototype()),
            self.isolate(),
        );
        simple_install_getter(
            self.isolate(),
            prototype,
            DirectHandle::from_handle_internalized_string(self.isolate().factory().immutable_string()),
            builtin::ArrayBufferPrototypeGetImmutable,
            ADAPT,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"transferToImmutable".p(),
            builtin::ArrayBufferPrototypeTransferToImmutable,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate(),
            prototype,
            c"sliceToImmutable".p(),
            builtin::ArrayBufferPrototypeSliceToImmutable,
            2,
            ADAPT,
            DONT_ENUM,
        );
    }

    pub unsafe fn initialize_global_js_iterator_sequencing(&self) {
        if !V8_FLAGS.js_iterator_sequencing.to_value() {
            return;
        }
        let iterator_helper_prototype = direct_handle_tagged::<JSObject, _, Handle_2<JSObject>>(
            self.native_context().initial_iterator_helper_prototype(),
            self.isolate,
        );
        let iterator_function = direct_handle_tagged::<JSFunction, _, Handle_2<JSFunction>>(
            self.native_context().initial_iterator_function(),
            self.isolate,
        );
        let map = <DirectHandle<Map>>::from_handle(self.isolate.factory().new_contextful_map_for_current_context(
            instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE,
            size_of::<JSIteratorConcatHelper>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_prototype_isolate(
            self.isolate(),
            map,
            DirectHandle::from_direct_handle_js_object(iterator_helper_prototype),
            true,
        );
        map.set_constructor(
            TaggedObject::from_tagged_impl(iterator_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.native_context().set_iterator_concat_helper_map(map.deref());
        log!(self.isolate, map_details(map.deref()));
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(iterator_function),
            c"concat".p(),
            builtin::IteratorConcat,
            0,
            DONT_ADAPT,
            DONT_ENUM,
        );
    }

    pub unsafe fn initialize_global_js_joint_iteration(&self) {
        if !V8_FLAGS.js_joint_iteration.to_value() {
            return;
        }
        let iterator_helper_prototype = direct_handle_tagged::<JSObject, _, Handle_2<JSObject>>(
            self.native_context().initial_iterator_helper_prototype(),
            self.isolate,
        );
        let iterator_function = direct_handle_tagged::<JSFunction, _, Handle_2<JSFunction>>(
            self.native_context().initial_iterator_function(),
            self.isolate,
        );
        let map = <DirectHandle<Map>>::from_handle(self.isolate.factory().new_contextful_map_for_current_context(
            instance_types::JS_ITERATOR_ZIP_HELPER_TYPE,
            size_of::<JSIteratorZipHelper>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_prototype_isolate(
            self.isolate(),
            map,
            DirectHandle::from_direct_handle_js_object(iterator_helper_prototype),
            true,
        );
        map.set_constructor(
            TaggedObject::from_tagged_impl(iterator_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.native_context().set_iterator_zip_helper_map(map.deref());
        log!(self.isolate, map_details(map.deref()));
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(iterator_function),
            c"zip".p(),
            builtin::IteratorZip,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
        let map = <DirectHandle<Map>>::from_handle(self.isolate.factory().new_contextful_map_for_current_context(
            instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE,
            size_of::<JSIteratorZipKeyedHelper>() as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        Map::set_prototype_isolate(
            self.isolate(),
            map,
            DirectHandle::from_direct_handle_js_object(iterator_helper_prototype),
            true,
        );
        map.set_constructor(
            TaggedObject::from_tagged_impl(iterator_function.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.native_context().set_iterator_zip_keyed_helper_map(map.deref());
        log!(self.isolate, map_details(map.deref()));
        simple_install_function(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(iterator_function),
            c"zipKeyed".p(),
            builtin::IteratorZipKeyed,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
    }

    pub unsafe fn initialize_global_js_iterator_join(&self) {
        if !V8_FLAGS.js_iterator_join.to_value() {
            return;
        }
        let iterator_prototype =
            <DirectHandle<JSObject>>::with_object(self.native_context().initial_iterator_prototype(), self.isolate());
        simple_install_function(
            self.isolate(),
            iterator_prototype,
            c"join".p(),
            builtin::IteratorPrototypeJoin,
            1,
            ADAPT,
            DONT_ENUM,
        );
    }

    pub unsafe fn initialize_global_js_iterator_includes(&self) {
        if !V8_FLAGS.js_iterator_includes.to_value() {
            return;
        }
        let iterator_prototype =
            <DirectHandle<JSObject>>::with_object(self.native_context().initial_iterator_prototype(), self.isolate());
        simple_install_function(
            self.isolate(),
            iterator_prototype,
            c"includes".p(),
            builtin::IteratorPrototypeIncludes,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        );
    }

    pub unsafe fn initialize_global_harmony_shadow_realm(&self) {
        if !V8_FLAGS.harmony_shadow_realm.to_value() {
            return;
        }
        let factory = self.isolate().factory();
        // -- S h a d o w R e a l m
        // https://tc39.es/ecma262/#sec-shadowrealm-objects
        let global = <DirectHandle<JSGlobalObject>>::with_object(self.native_context().global_object(), self.isolate());
        let shadow_realm_fun = install_function_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_global_object(global),
            c"ShadowRealm".p(),
            instance_types::JS_SHADOW_REALM_TYPE,
            size_of::<JSShadowRealm>() as i32,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::ShadowRealmConstructor,
            0,
            DONT_ADAPT,
        );
        // Setup %ShadowRealmPrototype%.
        let prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(shadow_realm_fun.instance_prototype()),
            self.isolate(),
        );
        install_to_string_tag(
            self.isolate,
            prototype,
            DirectHandle::from_handle_internalized_string(factory.shadow_realm_string()),
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"evaluate".p(),
            builtin::ShadowRealmPrototypeEvaluate,
            1,
            ADAPT,
            DONT_ENUM,
        );
        simple_install_function(
            self.isolate,
            prototype,
            c"importValue".p(),
            builtin::ShadowRealmPrototypeImportValue,
            2,
            ADAPT,
            DONT_ENUM,
        );
        // --- W r a p p e d F u n c t i o n
        let map = <DirectHandle<Map>>::from_handle(factory.new_contextful_map_for_current_context(
            instance_types::JS_WRAPPED_FUNCTION_TYPE,
            JSWrappedFunction::HEADER_SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        map.set_constructor(
            TaggedObject::from_tagged_impl(self.native_context().object_function().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        map.set_is_callable(true);
        let empty_function =
            <DirectHandle<JSObject>>::with_object(self.native_context().function_prototype(), self.isolate());
        Map::set_prototype_isolate(
            self.isolate(),
            map,
            DirectHandle::from_direct_handle_js_object(empty_function),
            true,
        );
        let roc_attribs = DONT_ENUM | READ_ONLY;
        Map::ensure_descriptor_slack(self.isolate, map, 2);
        // length
        const { assert!(JSFunctionOrBoundFunctionOrWrappedFunction::LENGTH_DESCRIPTOR_INDEX == 0) };
        let mut d = Descriptor::accessor_constant(
            DirectHandle::from_handle_internalized_string(factory.length_string()),
            DirectHandle::<Object, Handle<Object>>::from_handle_accessor_info(
                factory.wrapped_function_length_accessor(),
            ),
            roc_attribs,
        );
        map.append_descriptor(self.isolate(), d.p());
        // name
        const { assert!(JSFunctionOrBoundFunctionOrWrappedFunction::NAME_DESCRIPTOR_INDEX == 1) };
        let mut d = Descriptor::accessor_constant(
            DirectHandle::from_handle_internalized_string(factory.name_string()),
            DirectHandle::<Object, Handle<Object>>::from_handle_accessor_info(factory.wrapped_function_name_accessor()),
            roc_attribs,
        );
        map.append_descriptor(self.isolate(), d.p());
        self.native_context().set_wrapped_function_map(map.deref());
        // Internal steps of ShadowRealmImportValue
        let shadow_realm_import_value_rejected = <DirectHandle<JSFunction>>::from_handle(simple_create_function(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(factory.empty_string()),
            builtin::ShadowRealmImportValueRejected,
            1,
            ADAPT,
        ));
        shadow_realm_import_value_rejected.shared().set_native(false);
        self.native_context().set_shadow_realm_import_value_rejected(shadow_realm_import_value_rejected.deref());
    }

    pub unsafe fn initialize_global_sharedarraybuffer(&self) {
        if V8_FLAGS.enable_sharedarraybuffer_per_context.to_value() {
            return;
        }
        let global = <DirectHandle<JSGlobalObject>>::with_object(self.native_context().global_object(), self.isolate());
        JSObject::add_property_str(
            self.isolate,
            DirectHandle::from_direct_handle_js_global_object(global),
            c"SharedArrayBuffer".p(),
            DirectHandle::from_handle_js_function(self.isolate().shared_array_buffer_fun()),
            DONT_ENUM,
        );
    }

    pub unsafe fn initialize_global_js_defer_import_eval(&self) {}

    pub unsafe fn initialize_global_js_source_phase_imports(&self) {
        if !V8_FLAGS.js_source_phase_imports.to_value() {
            return;
        }
        let factory = self.isolate().factory();
        // -- %AbstractModuleSource%
        // https://tc39.es/ecma262/#sec-%abstractmodulesource%
        // https://tc39.es/proposal-source-phase-imports/#sec-%abstractmodulesource%
        let abstract_module_source_fun = create_function_str(
            self.isolate,
            c"AbstractModuleSource".p(),
            instance_types::JS_OBJECT_TYPE,
            JSObject::HEADER_SIZE,
            0,
            DirectHandleJSReceiverNull::from_handle_the_hole(factory.the_hole_value()),
            builtin::IllegalInvocationThrower,
            0,
            DONT_ADAPT,
        );
        self.native_context().set_abstract_module_source_function(abstract_module_source_fun.deref());
        // Setup %AbstractModuleSourcePrototype%.
        let abstract_module_source_prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(abstract_module_source_fun.instance_prototype()),
            self.isolate(),
        );
        self.native_context().set_abstract_module_source_prototype(abstract_module_source_prototype.deref());
        simple_install_getter(
            self.isolate(),
            abstract_module_source_prototype,
            DirectHandle::from_handle_symbol(self.isolate().factory().to_string_tag_symbol()),
            builtin::AbstractModuleSourceToStringTag,
            ADAPT,
        );
    }

    pub unsafe fn initialize_global_regexp_linear_flag(&self) {
        if !V8_FLAGS.enable_experimental_regexp_engine.to_value() {
            return;
        }
        let regexp_fun =
            <DirectHandle<JSFunction>>::with_object(self.native_context().regexp_function(), self.isolate());
        let regexp_prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(regexp_fun.instance_prototype()),
            self.isolate(),
        );
        simple_install_getter(
            self.isolate(),
            regexp_prototype,
            DirectHandle::from_handle_internalized_string(self.isolate().factory().linear_string()),
            builtin::RegExpPrototypeLinearGetter,
            ADAPT,
        );
        // Store regexp prototype map again after change.
        self.native_context().set_regexp_prototype_map(regexp_prototype.map());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn initialize_global_harmony_temporal(&self) {
        if !V8_FLAGS.harmony_temporal.to_value() {
            return;
        }
        // The Temporal object is set up lazily upon first access.
        let global = <DirectHandle<JSGlobalObject>>::with_object(self.native_context().global_object(), self.isolate());
        let name =
            <DirectHandle<String>>::from_handle(self.factory().internalize_utf8_string(string_view::of(c"Temporal")));
        let accessor = Accessors::make_accessor(
            self.isolate(),
            DirectHandle::from_direct_handle(name),
            Some(lazy_initialize_global_this_temporal_plain),
            None,
        );
        accessor.set_replace_on_access(true);
        JSObject::set_accessor(
            DirectHandle::from_direct_handle_js_global_object(global),
            DirectHandle::from_direct_handle(name),
            accessor,
            DONT_ENUM,
        )
        .check();
        // Likewise Date.toTemporalInstant.
        let date_func = <DirectHandle<JSFunction>>::with_object(self.native_context().date_function(), self.isolate());
        let date_prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(date_func.instance_prototype()),
            self.isolate(),
        );
        let name = <DirectHandle<String>>::from_handle(
            self.factory().internalize_utf8_string(string_view::of(c"toTemporalInstant")),
        );
        let accessor = Accessors::make_accessor(
            self.isolate(),
            DirectHandle::from_direct_handle(name),
            Some(lazy_initialize_date_to_temporal_instant_plain),
            None,
        );
        accessor.set_replace_on_access(true);
        JSObject::set_accessor(date_prototype, DirectHandle::from_direct_handle(name), accessor, DONT_ENUM).check();
    }

    pub unsafe fn initialize_global_queue_microtask(&self) {
        if !V8_FLAGS.enable_queue_microtask.to_value() {
            return;
        }
        // Install Global.queueMicrotask
        let global_object =
            <DirectHandle<JSGlobalObject>>::with_object(self.native_context().global_object(), self.isolate());
        install_function_with_builtin_id(
            self.isolate(),
            DirectHandle::from_direct_handle_js_global_object(global_object),
            c"queueMicrotask".p(),
            builtin::GlobalQueueMicrotask,
            1,
            ADAPT,
        );
    }

    pub unsafe fn create_array_buffer(
        &self,
        name: DirectHandle<String>,
        array_buffer_kind: ArrayBufferKind,
    ) -> DirectHandle<JSFunction> {
        // Create the %ArrayBufferPrototype%
        // Setup the {prototype} with the given {name} for @@toStringTag.
        let prototype = <DirectHandle<JSObject>>::from_handle(self.factory().new_js_object(
            DirectHandle::from_handle(self.isolate().object_function()),
            AllocationType::Old,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        install_to_string_tag(self.isolate(), prototype, name);
        // Allocate the constructor with the given {prototype}.
        let array_buffer_fun = create_function(
            self.isolate(),
            name,
            instance_types::JS_ARRAY_BUFFER_TYPE,
            JSArrayBuffer::SIZE_WITH_EMBEDDER_FIELDS,
            0,
            DirectHandleJSReceiverNull::from_direct_handle_js_object(prototype),
            builtin::ArrayBufferConstructor,
            1,
            ADAPT,
        );
        // Install the "constructor" property on the {prototype}.
        JSObject::add_property(
            self.isolate(),
            prototype,
            DirectHandle::from_handle_internalized_string(self.factory().constructor_string()),
            DirectHandle::from_direct_handle_js_function(array_buffer_fun),
            DONT_ENUM,
        );
        match array_buffer_kind {
            ArrayBufferKind::ARRAY_BUFFER => {
                install_function_with_builtin_id(
                    self.isolate(),
                    DirectHandle::from_direct_handle_js_function(array_buffer_fun),
                    c"isView".p(),
                    builtin::ArrayBufferIsView,
                    1,
                    ADAPT,
                );
                // Install the "byteLength" getter on the {prototype}.
                simple_install_getter(
                    self.isolate(),
                    prototype,
                    DirectHandle::from_handle_internalized_string(self.factory().byte_length_string()),
                    builtin::ArrayBufferPrototypeGetByteLength,
                    ADAPT,
                );
                simple_install_function(
                    self.isolate(),
                    prototype,
                    c"slice".p(),
                    builtin::ArrayBufferPrototypeSlice,
                    2,
                    ADAPT,
                    DONT_ENUM,
                );
            }
            ArrayBufferKind::SHARED_ARRAY_BUFFER => {
                // Install the "byteLength" getter on the {prototype}.
                simple_install_getter(
                    self.isolate(),
                    prototype,
                    DirectHandle::from_handle_internalized_string(self.factory().byte_length_string()),
                    builtin::SharedArrayBufferPrototypeGetByteLength,
                    DONT_ADAPT,
                );
                simple_install_function(
                    self.isolate(),
                    prototype,
                    c"slice".p(),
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
    pub unsafe fn install_a_bunch_of_random_things(&self) -> bool {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let fast_template_instantiations_cache = self.isolate().factory().new_fixed_array_with_holes(
            TemplateInfo::FAST_TEMPLATE_INSTANTIATIONS_CACHE_SIZE as u32,
            AllocationType::Young,
        );
        self.native_context().set_fast_template_instantiations_cache(fast_template_instantiations_cache.deref());
        let slow_template_instantiations_cache = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::make(
            self.isolate(),
            ApiNatives::INITIAL_FUNCTION_CACHE_SIZE as u32,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        );
        self.native_context().set_slow_template_instantiations_cache(slow_template_instantiations_cache.deref());
        let wasm_debug_maps = self.isolate().factory().empty_fixed_array();
        self.native_context().set_wasm_debug_maps(wasm_debug_maps.deref());
        // Store the map for the %ObjectPrototype% after the natives has been compiled
        // and the Object function has been set up.
        let object_function =
            <DirectHandle<JSFunction>>::with_object(self.native_context().object_function(), self.isolate());
        // DCHECK(Cast<JSObject>(object_function->initial_map()->prototype()) ->has_fast_properties());
        self.native_context().set_object_function_prototype(cast::<JSObject, JSPrototype, _, _>(
            object_function.initial_map().prototype(),
        ));
        self.native_context().set_object_function_prototype_map(
            cast::<HeapObject, JSPrototype, _, TaggedHeapObject>(object_function.initial_map().prototype()).map(),
        );
        // Store the map for the %StringPrototype% after the natives has been compiled
        // and the String function has been set up.
        let string_function =
            <DirectHandle<JSFunction>>::with_object(self.native_context().string_function(), self.isolate());
        let string_function_prototype =
            cast::<JSObject, JSPrototype, _, Tagged<JSObject>>(string_function.initial_map().prototype());
        rt::dcheck!(JSReceiver::has_fast_properties(&string_function_prototype));
        self.native_context().set_string_function_prototype_map(string_function_prototype.map());
        let global_object =
            <DirectHandle<JSGlobalObject>>::with_object(self.native_context().global_object(), self.isolate());
        // Install Global.decodeURI.
        install_function_with_builtin_id(
            self.isolate(),
            DirectHandle::from_direct_handle_js_global_object(global_object),
            c"decodeURI".p(),
            builtin::GlobalDecodeURI,
            1,
            DONT_ADAPT,
        );
        // Install Global.decodeURIComponent.
        install_function_with_builtin_id(
            self.isolate(),
            DirectHandle::from_direct_handle_js_global_object(global_object),
            c"decodeURIComponent".p(),
            builtin::GlobalDecodeURIComponent,
            1,
            DONT_ADAPT,
        );
        // Install Global.encodeURI.
        install_function_with_builtin_id(
            self.isolate(),
            DirectHandle::from_direct_handle_js_global_object(global_object),
            c"encodeURI".p(),
            builtin::GlobalEncodeURI,
            1,
            DONT_ADAPT,
        );
        // Install Global.encodeURIComponent.
        install_function_with_builtin_id(
            self.isolate(),
            DirectHandle::from_direct_handle_js_global_object(global_object),
            c"encodeURIComponent".p(),
            builtin::GlobalEncodeURIComponent,
            1,
            DONT_ADAPT,
        );
        // Install Global.escape.
        install_function_with_builtin_id(
            self.isolate(),
            DirectHandle::from_direct_handle_js_global_object(global_object),
            c"escape".p(),
            builtin::GlobalEscape,
            1,
            DONT_ADAPT,
        );
        // Install Global.unescape.
        install_function_with_builtin_id(
            self.isolate(),
            DirectHandle::from_direct_handle_js_global_object(global_object),
            c"unescape".p(),
            builtin::GlobalUnescape,
            1,
            DONT_ADAPT,
        );
        // Install Global.eval.
        let eval = <DirectHandle<JSFunction>>::from_handle(simple_install_function(
            self.isolate(),
            DirectHandle::from_direct_handle_js_global_object(global_object),
            c"eval".p(),
            builtin::GlobalEval,
            1,
            DONT_ADAPT,
            DONT_ENUM,
        ));
        self.native_context().set_global_eval_fun(eval.deref());
        // Install Global.isFinite
        install_function_with_builtin_id(
            self.isolate(),
            DirectHandle::from_direct_handle_js_global_object(global_object),
            c"isFinite".p(),
            builtin::GlobalIsFinite,
            1,
            ADAPT,
        );
        // Install Global.isNaN
        install_function_with_builtin_id(
            self.isolate(),
            DirectHandle::from_direct_handle_js_global_object(global_object),
            c"isNaN".p(),
            builtin::GlobalIsNaN,
            1,
            ADAPT,
        );
        // Install Array builtin functions.
        let array_constructor =
            <DirectHandle<JSFunction>>::with_object(self.native_context().array_function(), self.isolate());
        let proto = <DirectHandle<JSArray>>::with_object(
            cast::<JSArray, JSAny, _, Tagged<JSArray>>(array_constructor.prototype()),
            self.isolate(),
        );
        // Verification of important array prototype properties.
        let length = proto.length().base;
        check!(is_smi_object(length), c"IsSmi(length)");
        check_eq!(Smi::to_int(length), 0, c"Smi::ToInt(length) == 0");
        check!(proto.has_smi_or_object_elements(), c"proto->HasSmiOrObjectElements()");
        // This is necessary to enable fast checks for absence of elements
        // on Array.prototype and below.
        proto.set_elements(
            <Tagged<FixedArrayBase>>::from_tagged_fixed_array(
                ReadOnlyRoots::from_heap(self.heap()).empty_fixed_array(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Create a map for accessor property descriptors (a variant of JSObject
        // that predefines four properties get, set, configurable and enumerable).
        // AccessorPropertyDescriptor initial map.
        let map = <DirectHandle<Map>>::from_handle(self.factory().new_contextful_map_for_current_context(
            instance_types::JS_OBJECT_TYPE,
            JSAccessorPropertyDescriptor::SIZE as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            4,
            AllocationType::Map,
        ));
        // Create the descriptor array for the property descriptor object.
        Map::ensure_descriptor_slack(self.isolate(), map, 4);
        // get
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(self.factory().get_string()),
            JSAccessorPropertyDescriptor::GET_OFFSET as i32,
            NONE,
            Representation::tagged(),
            true,
        );
        map.append_descriptor(self.isolate(), d.p());
        // set
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(self.factory().set_string_2()),
            JSAccessorPropertyDescriptor::SET_OFFSET as i32,
            NONE,
            Representation::tagged(),
            true,
        );
        map.append_descriptor(self.isolate(), d.p());
        // enumerable
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(self.factory().enumerable_string()),
            JSAccessorPropertyDescriptor::ENUMERABLE_OFFSET as i32,
            NONE,
            Representation::tagged(),
            true,
        );
        map.append_descriptor(self.isolate(), d.p());
        // configurable
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(self.factory().configurable_string()),
            JSAccessorPropertyDescriptor::CONFIGURABLE_OFFSET as i32,
            NONE,
            Representation::tagged(),
            true,
        );
        map.append_descriptor(self.isolate(), d.p());
        Map::set_prototype_isolate(
            self.isolate(),
            map,
            DirectHandle::from_handle_js_object(self.isolate().initial_object_prototype()),
            true,
        );
        map.set_constructor(
            TaggedObject::from_tagged_impl(self.native_context().object_function().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.native_context().set_accessor_property_descriptor_map(map.deref());
        // Create a map for data property descriptors (a variant of JSObject
        // that predefines four properties value, writable, configurable and
        // enumerable).
        // DataPropertyDescriptor initial map.
        let map = <DirectHandle<Map>>::from_handle(self.factory().new_contextful_map_for_current_context(
            instance_types::JS_OBJECT_TYPE,
            JSDataPropertyDescriptor::SIZE as i32,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            4,
            AllocationType::Map,
        ));
        // Create the descriptor array for the property descriptor object.
        Map::ensure_descriptor_slack(self.isolate(), map, 4);
        // value
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(self.factory().value_string()),
            JSDataPropertyDescriptor::VALUE_OFFSET as i32,
            NONE,
            Representation::tagged(),
            true,
        );
        map.append_descriptor(self.isolate(), d.p());
        // writable
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(self.factory().writable_string()),
            JSDataPropertyDescriptor::WRITABLE_OFFSET as i32,
            NONE,
            Representation::tagged(),
            true,
        );
        map.append_descriptor(self.isolate(), d.p());
        // enumerable
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(self.factory().enumerable_string()),
            JSDataPropertyDescriptor::ENUMERABLE_OFFSET as i32,
            NONE,
            Representation::tagged(),
            true,
        );
        map.append_descriptor(self.isolate(), d.p());
        // configurable
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(self.factory().configurable_string()),
            JSDataPropertyDescriptor::CONFIGURABLE_OFFSET as i32,
            NONE,
            Representation::tagged(),
            true,
        );
        map.append_descriptor(self.isolate(), d.p());
        Map::set_prototype_isolate(
            self.isolate(),
            map,
            DirectHandle::from_handle_js_object(self.isolate().initial_object_prototype()),
            true,
        );
        map.set_constructor(
            TaggedObject::from_tagged_impl(self.native_context().object_function().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.native_context().set_data_property_descriptor_map(map.deref());
        // -- TemplateLiteral JSArray Map
        let array_function =
            <DirectHandle<JSFunction>>::with_object(self.native_context().array_function(), self.isolate());
        let mut template_map = <DirectHandle<Map>>::with_object(array_function.initial_map(), self.isolate);
        template_map = <DirectHandle<Map>>::from_handle(Map::copy_as_elements_kind(
            self.isolate,
            template_map,
            ElementsKind::PACKED_ELEMENTS,
            TransitionFlag::OMIT_TRANSITION,
        ));
        // DCHECK_GE(TemplateLiteralObject::HEADER_SIZE, template_map->instance_size());
        template_map.set_instance_size(TemplateLiteralObject::HEADER_SIZE);
        // Temporarily instantiate a full template_literal_object to get the final
        // map.
        let template_object = cast::<JSArray, JSObject, _, Handle_2<JSArray>>(self.factory().new_js_object_from_map(
            template_map,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let raw = template_object.deref();
        raw.set_elements(
            <Tagged<FixedArrayBase>>::from_tagged_fixed_array(
                ReadOnlyRoots::from_isolate(self.isolate()).empty_fixed_array(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        raw.set_length(Smi::from_int(0));
        // Install a "raw" data property for {raw_object} on {template_object}.
        // See https://tc39.es/ecma262/#sec-gettemplateobject.
        let mut raw_desc = PropertyDescriptor::new();
        // Use arbrirary object {template_object} as ".raw" value.
        raw_desc.set_value(DirectHandle::from_handle_js_array(template_object));
        raw_desc.set_configurable(false);
        raw_desc.set_enumerable(false);
        raw_desc.set_writable(false);
        JSArray::define_own_property(
            self.isolate(),
            DirectHandle::from_handle(template_object),
            DirectHandle::from_handle_internalized_string(self.factory().raw_string()),
            raw_desc.p(),
            just(ShouldThrow::ThrowOnError),
        )
        .to_checked();
        // Install private symbol fields for function_literal_id and slot_id.
        raw_desc.set_value(DirectHandle::from_direct_handle_smi(direct_handle_tagged(Smi::zero(), self.isolate())));
        JSArray::define_own_property(
            self.isolate(),
            DirectHandle::from_handle(template_object),
            DirectHandle::from_handle_symbol(self.factory().template_literal_function_literal_id_symbol()),
            raw_desc.p(),
            just(ShouldThrow::ThrowOnError),
        )
        .to_checked();
        JSArray::define_own_property(
            self.isolate(),
            DirectHandle::from_handle(template_object),
            DirectHandle::from_handle_symbol(self.factory().template_literal_slot_id_symbol()),
            raw_desc.p(),
            just(ShouldThrow::ThrowOnError),
        )
        .to_checked();
        // Freeze the {template_object} as well.
        JSReceiver::set_integrity_level(
            self.isolate(),
            DirectHandle::from_handle_js_array(template_object),
            FROZEN,
            ShouldThrow::ThrowOnError,
        )
        .to_checked();
        let desc = template_object.map().instance_descriptors();
        // Verify TemplateLiteralObject::kRawOffset
        let descriptor_index = desc.search(
            Tagged::from_tagged(self.factory().raw_string().deref()),
            desc.number_of_descriptors() as i32,
            false,
        );
        let index = FieldIndex::for_descriptor(template_object.map(), descriptor_index);
        {
            rt::check!(index.is_inobject(), v8_fatal, c"index.is_inobject()");
        }
        check_eq_2!(
            index.offset(),
            offset_of!(TemplateLiteralObject, raw),
            c"index.offset() == __builtin_offsetof(TemplateLiteralObject, raw_)"
        );
        // Verify TemplateLiteralObject::kFunctionLiteralIdOffset
        let descriptor_index = desc.search(
            Tagged::from_tagged(self.factory().template_literal_function_literal_id_symbol().deref()),
            desc.number_of_descriptors() as i32,
            false,
        );
        let index = FieldIndex::for_descriptor(template_object.map(), descriptor_index);
        {
            rt::check!(index.is_inobject(), v8_fatal, c"index.is_inobject()");
        }
        check_eq_2!(
            index.offset(),
            offset_of!(TemplateLiteralObject, function_literal_id),
            c"index.offset() == __builtin_offsetof(TemplateLiteralObject, function_literal_id_)"
        );
        // Verify TemplateLiteralObject::kSlotIdOffset
        let descriptor_index = desc.search(
            Tagged::from_tagged(self.factory().template_literal_slot_id_symbol().deref()),
            desc.number_of_descriptors() as i32,
            false,
        );
        let index = FieldIndex::for_descriptor(template_object.map(), descriptor_index);
        {
            rt::check!(index.is_inobject(), v8_fatal, c"index.is_inobject()");
        }
        check_eq_2!(
            index.offset(),
            offset_of!(TemplateLiteralObject, slot_id),
            c"index.offset() == __builtin_offsetof(TemplateLiteralObject, slot_id_)"
        );
        self.native_context().set_js_array_template_literal_object_map(template_object.map());
        // Create a constructor for RegExp results (a variant of Array that
        // predefines the properties index, input, and groups).
        // JSRegExpResult initial map.
        // Add additional slack to the initial map in case regexp_match_indices
        // are enabled to account for the additional descriptor.
        let initial_map =
            self.create_initial_map_for_array_subclass(JSRegExpResult::SIZE, JSRegExpResult::IN_OBJECT_PROPERTY_COUNT);
        // index descriptor.
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(self.factory().index_string()),
            JSRegExpResult::INDEX_OFFSET,
            NONE,
            Representation::tagged(),
            true,
        );
        initial_map.append_descriptor(self.isolate(), d.p());
        // input descriptor.
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(self.factory().input_string()),
            JSRegExpResult::INPUT_OFFSET,
            NONE,
            Representation::tagged(),
            true,
        );
        initial_map.append_descriptor(self.isolate(), d.p());
        // groups descriptor.
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(self.factory().groups_string()),
            JSRegExpResult::GROUPS_OFFSET,
            NONE,
            Representation::tagged(),
            true,
        );
        initial_map.append_descriptor(self.isolate(), d.p());
        // Set up the map for RegExp results objects for regexps with the /d flag.
        let initial_with_indices_map = <DirectHandle<Map>>::from_handle(Map::copy(
            self.isolate(),
            initial_map,
            c"JSRegExpResult with indices".p(),
            TransitionKindFlag::SPECIAL_TRANSITION,
        ));
        initial_with_indices_map.set_instance_size(JSRegExpResultWithIndices::SIZE);
        // DCHECK_EQ(initial_with_indices_map->get_in_object_properties(),
        //     JSRegExpResultWithIndices::IN_OBJECT_PROPERTY_COUNT);
        // indices descriptor
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(self.factory().indices_string()),
            JSRegExpResultWithIndices::INDICES_OFFSET,
            NONE,
            Representation::tagged(),
            true,
        );
        Map::ensure_descriptor_slack(self.isolate(), initial_with_indices_map, 1);
        initial_with_indices_map.append_descriptor(self.isolate(), d.p());
        self.native_context().set_regexp_result_map(initial_map.deref());
        self.native_context().set_regexp_result_with_indices_map(initial_with_indices_map.deref());
        // Create a constructor for JSRegExpResultIndices (a variant of Array that
        // predefines the groups property).
        // JSRegExpResultIndices initial map.
        let initial_map = self.create_initial_map_for_array_subclass(
            JSRegExpResultIndices::SIZE,
            JSRegExpResultIndices::IN_OBJECT_PROPERTY_COUNT,
        );
        // groups descriptor.
        let mut d = Descriptor::data_field_isolate(
            self.isolate(),
            DirectHandle::from_handle_internalized_string(self.factory().groups_string()),
            JSRegExpResultIndices::GROUPS_OFFSET,
            NONE,
            Representation::tagged(),
            true,
        );
        initial_map.append_descriptor(self.isolate(), d.p());
        // DCHECK_EQ(initial_map->last_added().as_int(), JSRegExpResultIndices::GROUPS_DESCRIPTOR_INDEX);
        self.native_context().set_regexp_result_indices_map(initial_map.deref());
        // Add @@iterator method to the arguments object maps.
        let attribs = DONT_ENUM;
        let arguments_iterator =
            <DirectHandle<AccessorInfo>>::from_handle(self.factory().arguments_iterator_accessor());
        let mut d = Descriptor::accessor_constant(
            DirectHandle::from_handle_symbol(self.factory().iterator_symbol()),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_info(arguments_iterator),
            attribs,
        );
        let map = <DirectHandle<Map>>::with_object(self.native_context().sloppy_arguments_map(), self.isolate());
        Map::ensure_descriptor_slack(self.isolate(), map, 1);
        map.append_descriptor(self.isolate(), d.p());
        let mut d = Descriptor::accessor_constant(
            DirectHandle::from_handle_symbol(self.factory().iterator_symbol()),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_info(arguments_iterator),
            attribs,
        );
        let map = <DirectHandle<Map>>::with_object(self.native_context().fast_aliased_arguments_map(), self.isolate());
        Map::ensure_descriptor_slack(self.isolate(), map, 1);
        map.append_descriptor(self.isolate(), d.p());
        let mut d = Descriptor::accessor_constant(
            DirectHandle::from_handle_symbol(self.factory().iterator_symbol()),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_info(arguments_iterator),
            attribs,
        );
        let map = <DirectHandle<Map>>::with_object(self.native_context().slow_aliased_arguments_map(), self.isolate());
        Map::ensure_descriptor_slack(self.isolate(), map, 1);
        map.append_descriptor(self.isolate(), d.p());
        let mut d = Descriptor::accessor_constant(
            DirectHandle::from_handle_symbol(self.factory().iterator_symbol()),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_info(arguments_iterator),
            attribs,
        );
        let map = <DirectHandle<Map>>::with_object(self.native_context().strict_arguments_map(), self.isolate());
        Map::ensure_descriptor_slack(self.isolate(), map, 1);
        map.append_descriptor(self.isolate(), d.p());
        let promises = <DirectHandle<OrderedHashSet>>::from_handle(
            OrderedHashSet::allocate(self.isolate(), 0, AllocationType::Young).to_handle_checked(),
        );
        self.native_context().set_atomics_waitasync_promises(promises.deref());
        true
    }

    pub unsafe fn install_extras_bindings(&self) -> bool {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let extras_binding = <DirectHandle<JSObject>>::from_handle(self.factory().new_js_object_with_null_proto());
        // binding.isTraceCategoryEnabled(category)
        simple_install_function(
            self.isolate(),
            extras_binding,
            c"isTraceCategoryEnabled".p(),
            builtin::IsTraceCategoryEnabled,
            1,
            ADAPT,
            DONT_ENUM,
        );
        // binding.trace(phase, category, name, id, data)
        simple_install_function(self.isolate(), extras_binding, c"trace".p(), builtin::Trace, 5, ADAPT, DONT_ENUM);
        // binding.getContinuationPreservedEmbedderData()
        simple_install_function(
            self.isolate(),
            extras_binding,
            c"getContinuationPreservedEmbedderData".p(),
            builtin::GetContinuationPreservedEmbedderData,
            0,
            ADAPT,
            DONT_ENUM,
        );
        // binding.setContinuationPreservedEmbedderData(value)
        simple_install_function(
            self.isolate(),
            extras_binding,
            c"setContinuationPreservedEmbedderData".p(),
            builtin::SetContinuationPreservedEmbedderData,
            1,
            ADAPT,
            DONT_ENUM,
        );
        self.initialize_console(extras_binding);
        self.native_context().set_extras_binding_object(extras_binding.deref());
        true
    }

    pub unsafe fn initialize_map_caches(&self) {
        let cache = NormalizedMapCache::make(self.isolate());
        self.native_context().set_normalized_map_cache(TaggedObject::from_tagged_impl(cache.deref().base.base));
        let cache = <DirectHandle<WeakFixedArray>>::from_handle(
            self.factory().new_weak_fixed_array(JSObject::MAP_CACHE_SIZE as u32, AllocationType::Old),
        );
        for i in 0..JSObject::MAP_CACHE_SIZE {
            cache.set_value(i as u32, TaggedUnion::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE), DEFAULT_MODE);
        }
        self.native_context().set_map_cache(TaggedObject::from_tagged_impl(cache.deref().base.base));
        let initial = self.native_context().object_function().initial_map();
        cache.set_value(0, TaggedUnion::from_tagged_weak(make_weak(initial)), DEFAULT_MODE);
        cache.set_value(
            initial.get_in_object_properties() as u32,
            TaggedUnion::from_tagged_weak(make_weak(initial)),
            DEFAULT_MODE,
        );
        let cache = <DirectHandle<WeakFixedArray>>::from_handle(
            self.factory().new_weak_fixed_array(JsonMapCache::LENGTH as u32, AllocationType::Old),
        );
        self.native_context().set_json_map_cache(cache.deref());
    }
}

impl Bootstrapper {
    /// Used for new context creation.
    pub unsafe fn install_extensions(
        &self,
        native_context: DirectHandle<NativeContext>,
        extensions: Ptr<ExtensionConfiguration>,
    ) -> bool {
        // Don't install extensions into the snapshot.
        if self.isolate.serializer_enabled() {
            return true;
        }
        let _active = rt::scoped(BootstrapperActive::new(self.p()));
        rt::object!(context_scope = ContextScope::construct(Utils::to_local_native_context(native_context)));
        Genesis::install_extensions(
            self.isolate,
            DirectHandle::from_direct_handle_native_context(native_context),
            extensions,
        ) && Genesis::install_special_objects(self.isolate, native_context)
    }
}

impl Genesis {
    pub unsafe fn install_special_objects(isolate: Ptr<Isolate>, native_context: DirectHandle<NativeContext>) -> bool {
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Error.stackTraceLimit.
        let error = <DirectHandle<JSObject>>::from_handle_js_function(isolate.error_function());
        let name =
            <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().stack_trace_limit_string());
        let stack_trace_limit = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(
            Smi::from_int(V8_FLAGS.stack_trace_limit.to_value()),
            isolate,
        );
        JSObject::add_property(
            isolate,
            error,
            DirectHandle::from_direct_handle(name),
            DirectHandle::from_direct_handle_smi(stack_trace_limit),
            NONE,
        );
        WasmJs::install(isolate);
        true
    }
}

pub unsafe fn hash(extension: Ptr<RegisteredExtension>) -> u32 { compute_pointer_hash(extension.cast()) }

impl ExtensionStates {
    pub unsafe fn construct(&self) { self.map.construct(8, rt::zeroed!(DefaultAllocationPolicy)); }

    pub unsafe fn get_state(&self, extension: Ptr<RegisteredExtension>) -> ExtensionTraversalState {
        let entry = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup(
            &self.map,
            Ptr::to(&mut extension.cast()),
            hash(extension),
        );
        if entry.is_null() {
            return ExtensionTraversalState::UNVISITED;
        }
        ExtensionTraversalState::from_raw(entry.value.raw() as usize as u32)
    }

    pub unsafe fn set_state(&self, extension: Ptr<RegisteredExtension>, state: ExtensionTraversalState) {
        TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup_or_insert_void(
            &self.map,
            Ptr::to(&mut extension.cast()),
            hash(extension),
        )
        .m()
        .value = Ptr::new(state as usize as *mut rt::c_void);
    }
}

impl Genesis {
    /// Used both for deserialized and from-scratch contexts to add the extensions
    /// provided.
    pub unsafe fn install_extensions(
        isolate: Ptr<Isolate>,
        native_context: DirectHandle<Context>,
        extensions: Ptr<ExtensionConfiguration>,
    ) -> bool {
        rt::object!(extension_states = ExtensionStates::construct()); // All extensions have state UNVISITED.
        // ENABLE_VTUNE_TRACEMARK
        Self::install_auto_extensions(isolate, extension_states)
            && (!V8_FLAGS.expose_gc.to_value() || Self::install_extension(isolate, c"v8/gc".p(), extension_states))
            && (!V8_FLAGS.expose_externalize_string.to_value()
                || Self::install_extension(isolate, c"v8/externalize".p(), extension_states))
            && (!(V8_FLAGS.expose_statistics.to_value() || TracingFlags::is_gc_stats_enabled())
                || Self::install_extension(isolate, c"v8/statistics".p(), extension_states))
            && (!V8_FLAGS.expose_trigger_failure.to_value()
                || Self::install_extension(isolate, c"v8/trigger-failure".p(), extension_states))
            && (!is_valid_cpu_trace_mark_function_name()
                || Self::install_extension(isolate, c"v8/cpumark".p(), extension_states))
            && Self::install_requested_extensions(isolate, extensions, extension_states)
    }

    pub unsafe fn install_auto_extensions(isolate: Ptr<Isolate>, extension_states: Ptr<ExtensionStates>) -> bool {
        let mut it = RegisteredExtension::first_extension();
        while !it.is_null() {
            if it.extension().auto_enable()
                && !Self::install_extension_registered_extension(isolate, it, extension_states)
            {
                return false;
            }
            it = it.next();
        }
        true
    }

    pub unsafe fn install_requested_extensions(
        isolate: Ptr<Isolate>,
        extensions: Ptr<ExtensionConfiguration>,
        extension_states: Ptr<ExtensionStates>,
    ) -> bool {
        let mut it = extensions.begin();
        while it != extensions.end() {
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
        isolate: Ptr<Isolate>,
        name: Ptr<i8>,
        extension_states: Ptr<ExtensionStates>,
    ) -> bool {
        let mut it = RegisteredExtension::first_extension();
        while !it.is_null() {
            if strcmp(name.raw(), it.extension().name().raw()) == 0 {
                return Self::install_extension_registered_extension(isolate, it, extension_states);
            }
            it = it.next();
        }
        Utils::api_check(false, c"v8::Context::New()".p(), c"Cannot find required extension".p())
    }

    pub unsafe fn install_extension_registered_extension(
        isolate: Ptr<Isolate>,
        current: Ptr<RegisteredExtension>,
        extension_states: Ptr<ExtensionStates>,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new(isolate));
        if matches!(extension_states.get_state(current), ExtensionTraversalState::INSTALLED) {
            return true;
        }
        // The current node has already been visited so there must be a
        // cycle in the dependency graph; fail.
        if !Utils::api_check(
            !matches!(extension_states.get_state(current), ExtensionTraversalState::VISITED),
            c"v8::Context::New()".p(),
            c"Circular extension dependency".p(),
        ) {
            return false;
        }
        rt::dcheck!(matches!(extension_states.get_state(current), ExtensionTraversalState::UNVISITED));
        extension_states.set_state(current, ExtensionTraversalState::VISITED);
        let extension = current.extension();
        // Install the extension's dependencies
        let mut i: i32 = 0;
        while i < extension.dependency_count() {
            if !Self::install_extension(isolate, *extension.dependencies().offset(i as isize), extension_states) {
                return false;
            }
            i += 1;
        }
        if !Self::compile_extension(isolate, extension) {
            // We print out the name of the extension that fail to install.
            // When an error is thrown during bootstrapping we automatically print
            // the line number at which this happened to the console in the isolate
            // error throwing functionality.
            OS::print_error(c"Error installing extension '%s'.\n".p(), rt::va!(current.extension().name()));
            return false;
        }
        rt::dcheck!(!isolate.has_exception());
        extension_states.set_state(current, ExtensionTraversalState::INSTALLED);
        true
    }

    pub unsafe fn configure_global_object(&self, global_proxy_template: Local<ObjectTemplate>) -> bool {
        let global_proxy = <DirectHandle<JSObject>>::with_object(
            <Tagged<JSObject>>::from_tagged(self.native_context().global_proxy()),
            self.isolate(),
        );
        let global_object = <DirectHandle<JSObject>>::with_object(
            <Tagged<JSObject>>::from_tagged(self.native_context().global_object()),
            self.isolate(),
        );
        if !global_proxy_template.base.is_empty() {
            // Configure the global proxy object.
            let global_proxy_data = Utils::open_direct_handle_object_template(global_proxy_template.deref());
            if !self.configure_api_object(global_proxy, global_proxy_data) {
                OS::print_error(c"V8 Error: Failed to configure global_proxy_data\n".p(), rt::va!());
                return false;
            }
            // Configure the global object.
            let proxy_constructor = <DirectHandle<FunctionTemplateInfo>>::with_object(
                cast::<FunctionTemplateInfo, Union<FunctionTemplateInfo, Undefined>, _, Tagged<FunctionTemplateInfo>>(
                    global_proxy_data.constructor(),
                ),
                self.isolate(),
            );
            if !is_undefined(proxy_constructor.get_prototype_template().base) {
                let global_object_data = <DirectHandle<ObjectTemplateInfo>>::with_object(
                    cast::<ObjectTemplateInfo, Union<Undefined, ObjectTemplateInfo>, _, Tagged<ObjectTemplateInfo>>(
                        proxy_constructor.get_prototype_template(),
                    ),
                    self.isolate(),
                );
                if !self.configure_api_object(global_object, global_object_data) {
                    OS::print_error(c"V8 Error: Failed to configure global_object_data\n".p(), rt::va!());
                    return false;
                }
            }
        }
        JSObject::force_set_prototype(
            self.isolate(),
            global_proxy,
            DirectHandle::from_direct_handle_js_object(global_object),
        );
        self.native_context().set_array_buffer_map(self.native_context().array_buffer_fun().initial_map());
        true
    }

    pub unsafe fn configure_api_object(
        &self,
        object: DirectHandle<JSObject>,
        object_template: DirectHandle<ObjectTemplateInfo>,
    ) -> bool {
        // DCHECK(!object_template.is_null());
        // DCHECK(Cast<FunctionTemplateInfo>(object_template->constructor()) ->is_template_for(object->map()));
        let maybe_obj = MaybeDirectHandle::from_maybe_handle(ApiNatives::instantiate_object(
            self.isolate,
            object_template,
            DirectHandle::new(),
        ));
        let mut instantiated_template = <DirectHandle<JSObject>>::new();
        if !maybe_obj.to_handle(instantiated_template.p()) {
            rt::dcheck!(self.isolate().has_exception());
            let message = <DirectHandle<String>>::from_handle(
                ErrorUtils::to_string(
                    self.isolate,
                    direct_handle_tagged(self.isolate.exception(), self.isolate),
                    ToStringMessageSource::CurrentMessageProperty,
                )
                .to_handle_checked(),
            );
            OS::print_error(
                c"V8 Error: Exception in Genesis::ConfigureApiObject: %s\n".p(),
                rt::va!(rt::scoped(message.to_c_string(Ptr::null())).0.get()),
            );
            self.isolate().clear_exception();
            return false;
        }
        self.transfer_object(instantiated_template, object);
        true
    }
}

pub unsafe fn property_already_exists(
    isolate: Ptr<Isolate>,
    to: DirectHandle<JSObject>,
    key: DirectHandle<Name>,
) -> bool {
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::from_direct_handle_js_object(to),
            key,
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    let _cmp = !matches!(it.state(), LookupIteratorState::ACCESS_CHECK);
    rt::check!(_cmp, v8_fatal, c"LookupIterator::ACCESS_CHECK != it.state()");
    it.is_found()
}

impl Genesis {
    pub unsafe fn transfer_named_properties(&self, from: DirectHandle<JSObject>, to: DirectHandle<JSObject>) {
        // If JSObject::add_property asserts due to already existing property,
        // it is likely due to both global objects sharing property name(s).
        // Merging those two global objects is impossible.
        // The global template must not create properties that already exist
        // in the snapshotted global object.
        if from.has_fast_properties() {
            let descs = <DirectHandle<DescriptorArray>>::with_object(from.map().instance_descriptors(), self.isolate());
            let range = from.map().iterate_own_descriptors();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                'next: {
                    let i = begin.deref();
                    let details = descs.get_details(i);
                    if matches!(details.location(), PropertyLocation::Field) {
                        if matches!(details.kind(), PropertyKind::Data) {
                            let _inner = rt::scoped(HandleScope::new(self.isolate()));
                            let key = <DirectHandle<Name>>::with_object(descs.get_key(i), self.isolate());
                            // If the property is already there we skip it.
                            if property_already_exists(self.isolate(), to, key) {
                                break 'next;
                            }
                            let index = FieldIndex::for_details(from.map(), details);
                            let value = DirectHandle::<Object, Handle<Object>>::from_handle_js_any(
                                JSObject::fast_property_at(self.isolate(), from, details.representation(), index),
                            );
                            JSObject::add_property(self.isolate(), to, key, value, details.attributes());
                        } else {
                            rt::dcheck!(matches!(details.kind(), PropertyKind::Accessor));
                            unreachable!();
                        }
                    } else {
                        rt::dcheck!(matches!(details.location(), PropertyLocation::Descriptor));
                        rt::dcheck!(matches!(details.kind(), PropertyKind::Accessor));
                        let key = <DirectHandle<Name>>::with_object(descs.get_key(i), self.isolate());
                        // If the property is already there we skip it.
                        if property_already_exists(self.isolate(), to, key) {
                            break 'next;
                        }
                        let _inner = rt::scoped(HandleScope::new(self.isolate()));
                        rt::dcheck!(!JSReceiver::has_fast_properties(&to));
                        // Add to dictionary.
                        let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
                            descs.get_strong_value(i),
                            self.isolate(),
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
                begin.inc();
            }
        } else if is_js_global_object_heap_object(from.deref().base) {
            // Copy all keys and values in enumeration order.
            let properties = <DirectHandle<GlobalDictionary>>::with_object(
                cast::<JSGlobalObject, JSObject, _, Tagged<JSGlobalObject>>(from.deref())
                    .global_dictionary(ACQUIRE_LOAD),
                self.isolate(),
            );
            let indices = BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::iteration_indices::<
                { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE },
                { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
                GlobalDictionaryShape,
            >(self.isolate(), properties);
            let indices_len = *Ptr::to(&mut indices.ulength()).value_move();
            for i in 0..indices_len {
                let index = InternalIndex::new(Smi::to_int(indices.get(i)) as usize);
                let cell = <DirectHandle<PropertyCell>>::with_object(properties.cell_at(index), self.isolate());
                let key = <DirectHandle<Name>>::with_object(cell.name(), self.isolate());
                // If the property is already there we skip it.
                if property_already_exists(self.isolate(), to, key) {
                    continue;
                }
                // Set the property.
                let value = DirectHandle::<Object, Handle<Object>>::with_object_object(cell.value(), self.isolate());
                if is_the_hole_object(value.deref_object()) {
                    continue;
                }
                let details = cell.property_details();
                if matches!(details.kind(), PropertyKind::Data) {
                    JSObject::add_property(self.isolate(), to, key, value, details.attributes());
                } else {
                    rt::dcheck!(matches!(details.kind(), PropertyKind::Accessor));
                    rt::dcheck!(!JSReceiver::has_fast_properties(&to));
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
            let properties = <DirectHandle<NameDictionary>>::with_object(from.property_dictionary(), self.isolate());
            let key_indices = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::iteration_indices::<
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                BaseShape<DirectHandle<Name>>,
            >(self.isolate(), properties);
            let key_indices_len = *Ptr::to(&mut key_indices.ulength()).value_move();
            for i in 0..key_indices_len {
                let key_index = InternalIndex::new(Smi::to_int(key_indices.get(i)) as usize);
                let raw_key = properties.key_at::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }>(key_index);
                // DCHECK(properties->is_key(roots, raw_key));
                rt::dcheck!(is_name(raw_key));
                let key =
                    <DirectHandle<Name>>::with_object(cast::<Name, Object, _, Tagged<Name>>(raw_key), self.isolate());
                // If the property is already there we skip it.
                if property_already_exists(self.isolate(), to, key) {
                    continue;
                }
                // Set the property.
                let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
                    properties.value_at(key_index),
                    self.isolate(),
                );
                rt::dcheck!(!is_cell(value.deref_object()));
                rt::dcheck!(!is_the_hole_object(value.deref_object()));
                let details = properties.details_at_name_dictionary(key_index);
                rt::dcheck!(matches!(details.kind(), PropertyKind::Data));
                JSObject::add_property(self.isolate(), to, key, value, details.attributes());
            }
        }
    }

    pub unsafe fn transfer_indexed_properties(&self, from: DirectHandle<JSObject>, to: DirectHandle<JSObject>) {
        // Cloning the elements array is sufficient.
        let from_elements = Handle_2::with_object(
            cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(from.elements()),
            self.isolate(),
        );
        let to_elements = <DirectHandle<FixedArray>>::from_handle(self.factory().copy_fixed_array(from_elements));
        to.set_elements(Tagged::from_tagged(to_elements.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// Migrates all properties from the 'from' object to the 'to'
    /// object and overrides the prototype in 'to' with the one from
    /// 'from'.
    pub unsafe fn transfer_object(&self, from: DirectHandle<JSObject>, to: DirectHandle<JSObject>) {
        let _outer = rt::scoped(HandleScope::new(self.isolate()));
        // DCHECK(!is_js_array(*from));
        // DCHECK(!is_js_array(*to));
        self.transfer_named_properties(from, to);
        self.transfer_indexed_properties(from, to);
        // Transfer the prototype (new map is needed).
        let proto = DirectHandle::with_object_tagged(from.map().prototype(), self.isolate());
        JSObject::force_set_prototype(self.isolate(), to, proto);
    }

    pub unsafe fn create_initial_map_for_array_subclass(
        &self,
        size: i32,
        inobject_properties: i32,
    ) -> DirectHandle<Map> {
        // Find global.Array.prototype to inherit from.
        let array_constructor =
            <DirectHandle<JSFunction>>::with_object(self.native_context().array_function(), self.isolate());
        let array_prototype =
            <DirectHandle<JSObject>>::with_object(self.native_context().initial_array_prototype(), self.isolate());
        // Add initial map.
        let initial_map = <DirectHandle<Map>>::from_handle(self.factory().new_contextful_map_for_current_context(
            instance_types::JS_ARRAY_TYPE,
            size,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            inobject_properties,
            AllocationType::Map,
        ));
        initial_map.set_constructor(
            TaggedObject::from_tagged_impl(array_constructor.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Set prototype on map.
        Map::set_prototype_isolate(
            self.isolate(),
            initial_map,
            DirectHandle::from_direct_handle_js_object(array_prototype),
            true,
        );
        // Update map with length accessor from Array.
        Map::ensure_descriptor_slack(
            self.isolate(),
            initial_map,
            inobject_properties.wrapping_add(THE_LENGTH_ACCESSOR),
        );
        // length descriptor.
        let array_function = self.native_context().array_function();
        let array_descriptors = <DirectHandle<DescriptorArray>>::with_object(
            array_function.initial_map().instance_descriptors(),
            self.isolate(),
        );
        let length = <DirectHandle<String>>::from_handle_internalized_string(self.factory().length_string());
        let old = array_descriptors.search_with_cache(
            self.isolate(),
            Tagged::from_tagged(length.deref()),
            array_function.initial_map(),
        );
        rt::dcheck!(old.is_found());
        let mut d = Descriptor::accessor_constant(
            DirectHandle::from_direct_handle(length),
            direct_handle_tagged(array_descriptors.get_strong_value(old), self.isolate()),
            array_descriptors.get_details(old).attributes(),
        );
        initial_map.append_descriptor(self.isolate(), d.p());
        initial_map
    }
}

/// Update map with length accessor from Array.
pub const THE_LENGTH_ACCESSOR: i32 = 1;

impl Genesis {
    pub unsafe fn construct_with_context_snapshot_index(
        &self,
        isolate: Ptr<Isolate>,
        maybe_global_proxy: MaybeDirectHandle<JSGlobalProxy>,
        global_proxy_template: Local<ObjectTemplate>,
        context_snapshot_index: usize,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
        microtask_queue: Ptr<MicrotaskQueue>,
    ) {
        self.m().isolate = isolate;
        self.m().result = <DirectHandle<NativeContext>>::new();
        self.m().native_context = <DirectHandle<NativeContext>>::new();
        self.m().global_proxy = <DirectHandle<JSGlobalProxy>>::new();
        self.m().restricted_properties_thrower = <DirectHandle<JSFunction>>::new();
        self.m().active = BootstrapperActive::new(isolate.bootstrapper());
        self.m().result = <DirectHandle<NativeContext>>::new();
        self.m().global_proxy = <DirectHandle<JSGlobalProxy>>::new();
        // Before creating the roots we must save the context and restore it
        // on all function exits.
        rt::object!(saved_context = SaveContext::construct(isolate));
        // The deserializer needs to hook up references to the global proxy.
        // Create an uninitialized global proxy now if we don't have one
        // and initialize it later in create_new_globals.
        let mut global_proxy = <DirectHandle<JSGlobalProxy>>::new();
        if !maybe_global_proxy.to_handle(global_proxy.p()) {
            let instance_size: i32 = if context_snapshot_index > 0 {
                // The global proxy function to reinitialize this global proxy is in the
                // context that is yet to be deserialized. We need to prepare a global
                // proxy of the correct size.
                let size = isolate.heap_mut().serialized_global_proxy_sizes().get(
                    (context_snapshot_index as i32 as usize)
                        .wrapping_sub(SnapshotCreatorImpl::FIRST_ADDTL_CONTEXT_INDEX) as u32,
                );
                Smi::to_int(size)
            } else {
                JSGlobalProxy::size_with_embedder_fields(if global_proxy_template.base.is_empty() {
                    0
                } else {
                    global_proxy_template.internal_field_count()
                })
            };
            global_proxy = <DirectHandle<JSGlobalProxy>>::from_handle(
                isolate.factory().new_uninitialized_js_global_proxy(instance_size),
            );
        }
        // We can only de-serialize a context if the isolate was initialized from
        // a snapshot. Otherwise we have to build the context from scratch.
        // Also create a context from scratch to expose natives, if required by flag.
        // DCHECK(native_context.is_null());
        if isolate.initialized_from_snapshot() {
            let mut context = <DirectHandle<Context>>::new();
            if Snapshot::new_context_from_snapshot(
                isolate,
                global_proxy,
                context_snapshot_index,
                embedder_fields_deserializer,
            )
            .to_handle(context.p())
            {
                self.m().native_context = cast::<NativeContext, Context, _, DirectHandle<NativeContext>>(context);
            }
        }
        if !self.native_context().is_null() {
            isolate.set_context(Tagged::from_tagged(self.native_context().deref()));
            // If no global proxy template was passed in, simply use the global in the
            // snapshot. If a global proxy template was passed in it's used to recreate
            // the global object and its prototype chain, and the data and the accessor
            // properties from the deserialized global are copied onto it.
            if context_snapshot_index == 0 && !global_proxy_template.base.is_empty() {
                let global_object = self.create_new_globals(global_proxy_template, global_proxy);
                self.hook_up_global_object(global_object);
                if !self.configure_global_object(global_proxy_template) {
                    return;
                }
            } else {
                // The global proxy needs to be integrated into the native context.
                self.hook_up_global_proxy(global_proxy);
            }
        // DCHECK_EQ(global_proxy->get_creation_context(), *native_context());
        // DCHECK(!global_proxy->is_detached_from(native_context()->global_object()));
        } else {
            // DCHECK(native_context().is_null());
            let _enable_ro_allocation = rt::scoped(EnableRoAllocationForSnapshotScope::new(isolate));
            let timer = ElapsedTimer::new();
            if V8_FLAGS.profile_deserialization.to_value() {
                timer.start();
            }
            rt::dcheck!(0 == context_snapshot_index);
            // We get here if there was no context snapshot.
            self.create_roots();
            MathRandom::initialize_context(
                isolate,
                DirectHandle::from_direct_handle_native_context(self.native_context()),
            );
            let empty_function = self.create_empty_function();
            self.create_function_maps(empty_function);
            self.create_object_function(empty_function);
            self.create_iterator_maps(empty_function);
            self.create_async_iterator_maps(empty_function);
            self.create_async_function_maps(empty_function);
            let global_object = self.create_new_globals(global_proxy_template, global_proxy);
            self.initialize_map_caches();
            self.initialize_global(global_object, empty_function);
            self.initialize_iterator_functions();
            self.initialize_call_site_builtins();
            if !self.install_a_bunch_of_random_things() {
                return;
            }
            if !self.install_extras_bindings() {
                return;
            }
            if !self.configure_global_object(global_proxy_template) {
                return;
            }
            WasmJs::prepare_for_snapshot(isolate);
            if V8_FLAGS.profile_deserialization.to_value() {
                let ms = timer.elapsed().in_milliseconds_f();
                printf(c"[Initializing context from scratch took %0.3f ms]\n".p(), rt::va!(ms));
            }
        }
        self.native_context().set_microtask_queue(
            IsolateForPointerCompression::new(isolate),
            if !microtask_queue.is_null() { microtask_queue.cast() } else { isolate.default_microtask_queue() },
        );
        // Install experimental natives. Do not include them into the
        // snapshot as we should be able to turn them off at runtime. Re-installing
        // them after they have already been deserialized would also fail.
        if !isolate.serializer_enabled() {
            self.initialize_experimental_global();
            // Store String.prototype's map again in case it has been changed by
            // experimental natives.
            let string_function =
                <DirectHandle<JSFunction>>::with_object(self.native_context().string_function(), isolate);
            let string_function_prototype =
                cast::<JSObject, JSPrototype, _, Tagged<JSObject>>(string_function.initial_map().prototype());
            rt::dcheck!(JSReceiver::has_fast_properties(&string_function_prototype));
            self.native_context().set_string_function_prototype_map(string_function_prototype.map());
        }
        if V8_FLAGS.disallow_code_generation_from_strings.to_value() {
            self.native_context().set_allow_code_gen_from_strings(TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base,
            ));
        }
        // We created new functions, which may require debug instrumentation.
        if isolate.debug().is_active() {
            isolate.debug().install_debug_break_trampoline();
        }
        self.native_context().reset_errors_thrown();
        self.m().result = self.native_context();
    }

    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        maybe_global_proxy: MaybeDirectHandle<JSGlobalProxy>,
        global_proxy_template: Local<ObjectTemplate>,
    ) {
        self.m().isolate = isolate;
        self.m().result = <DirectHandle<NativeContext>>::new();
        self.m().native_context = <DirectHandle<NativeContext>>::new();
        self.m().global_proxy = <DirectHandle<JSGlobalProxy>>::new();
        self.m().restricted_properties_thrower = <DirectHandle<JSFunction>>::new();
        self.m().active = BootstrapperActive::new(isolate.bootstrapper());
        self.m().result = <DirectHandle<NativeContext>>::new();
        self.m().global_proxy = <DirectHandle<JSGlobalProxy>>::new();
        // Before creating the roots we must save the context and restore it
        // on all function exits.
        rt::object!(saved_context = SaveContext::construct(isolate));
        let proxy_size = JSGlobalProxy::size_with_embedder_fields(global_proxy_template.internal_field_count());
        let mut global_proxy = <DirectHandle<JSGlobalProxy>>::new();
        if !maybe_global_proxy.to_handle(global_proxy.p()) {
            global_proxy = <DirectHandle<JSGlobalProxy>>::from_handle(
                self.factory().new_uninitialized_js_global_proxy(proxy_size),
            );
        }
        // Create a remote object as the global object.
        let global_proxy_data = Utils::open_direct_handle_object_template(global_proxy_template.deref());
        let global_constructor = <DirectHandle<FunctionTemplateInfo>>::with_object(
            cast::<FunctionTemplateInfo, Union<FunctionTemplateInfo, Undefined>, _, Tagged<FunctionTemplateInfo>>(
                global_proxy_data.constructor(),
            ),
            isolate,
        );
        let global_object_template = <DirectHandle<ObjectTemplateInfo>>::with_object(
            cast::<ObjectTemplateInfo, Union<Undefined, ObjectTemplateInfo>, _, Tagged<ObjectTemplateInfo>>(
                global_constructor.get_prototype_template(),
            ),
            isolate,
        );
        let global_object = <DirectHandle<JSObject>>::from_handle(
            ApiNatives::instantiate_remote_object(global_object_template).to_handle_checked(),
        );
        // (Re)initialize the global proxy object and configure its hidden prototype
        // chain on a contextless map.
        // DCHECK_EQ(global_proxy_data->embedder_field_count(), global_proxy_template->internal_field_count());
        JSGlobalProxy::migrate_to_contextless_map(
            isolate,
            global_proxy,
            DirectHandle::from_direct_handle_js_object(global_object),
            DirectHandleFunctionTemplateInfo::from_direct_handle_function_template_info(global_constructor),
            c"GenesisReinitializeGlobal".p(),
        );
        self.m().global_proxy = global_proxy;
    }
}

impl Bootstrapper {
    // Support for thread preemption.

    /// Support for thread preemption.
    /// Reserve space for statics needing saving and restoring.
    pub unsafe fn archive_space_per_thread() -> i32 { size_of::<i32>() as i32 }

    /// Archive statics that are thread-local.
    pub unsafe fn archive_state(&self, to: Ptr<i8>) -> Ptr<i8> {
        *to.cast::<i32>().m() = self.nesting;
        self.m().nesting = 0;
        to.add(size_of::<i32>())
    }

    /// Restore statics that are thread-local.
    pub unsafe fn restore_state(&self, from: Ptr<i8>) -> Ptr<i8> {
        self.m().nesting = *from.cast::<i32>();
        from.add(size_of::<i32>())
    }

    /// Called when the top-level V8 mutex is destroyed.
    // DCHECK(!is_active());
    pub unsafe fn free_thread_resources(&self) {}
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/init/bootstrapper.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
