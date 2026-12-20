// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/bootstrapper.cc, src/init/bootstrapper.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::imports::strcmp;
use crate::include::v8_context::{Context_Scope, ExtensionConfiguration};
use crate::include::v8_extension::Extension;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{PropertyCallbackInfo, ReturnValue};
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{Maybe, v8_Just_T_148_b0ff5};
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_primitive::String__ExternalOneByteStringResource;
use crate::include::v8_promise::Promise;
use crate::include::v8_script::{ScriptCompiler, ScriptCompiler_CompilationDetails};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::__memory::unique_ptr::unique_ptr_Extension;
use crate::lib::__optional::optional::optional_Tagged_NativeContext;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair_DirectHandle_JSObject_Builtin};
use crate::lib::array::{__Cr_array_b7f31, array_DirectHandle_Name_2, array_DirectHandle_Name_3};
use crate::lib::string_view::basic_string_view;
use crate::opaque::{AdaptArgumentsTag, HeapObjectSizeTag};
use crate::src::api::api::{RegisterExtension, RegisteredExtension, Utils};
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::hashmap::{
    DefaultAllocationPolicy, PointerTemplateHashMapImpl, TemplateHashMapImpl_void_ptr_9936,
    TemplateHashMapImpl_void_ptr_9936_Impl,
};
use crate::src::base::ieee754::{exp, log, log10, log2};
use crate::src::base::logging::{
    CmpEQImpl_i32_usize, CmpNEImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpNEImpl_T_T_425_6be21,
};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::OneByteVector_usize;
use crate::src::builtins::accessors::Accessors;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::compiler::Compiler;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::globals::{
    AllocationHint, EXTENSION_CODE, IMMUTABLE, MUTABLE, MutableMode, ShouldThrow, USE_DEFAULT_MINIMUM_CAPACITY,
    allocation_type, concurrency_mode, kAcquireLoad, kAdapt, kDontAdapt, kDontThrow, kEmbedderDataSlotSize,
    kMaxSafeInteger, kMinSafeInteger, kReleaseStore, kStartAtReceiver, kTaggedSize, kThrowOnError, language_mode,
    new_js_object_type, script_event_type,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_CpuTraceMarkExtension_0, make_unique_ExternalizeStringExtension_0, make_unique_GCExtension_0,
    make_unique_StatisticsExtension_0, make_unique_TriggerFailureExtension_0,
};
use crate::src::debug::debug::Debug;
use crate::src::execution::execution::Execution;
use crate::src::execution::interrupts_scope::PostponeInterruptsScope;
use crate::src::execution::isolate::{
    Isolate, Isolate_EnableRoAllocationForSnapshotScope, SaveAndSwitchContext, SaveContext,
};
use crate::src::execution::messages::{ErrorUtils, error_utils_to_string_message_source};
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::extensions::cputracemark_extension::CpuTraceMarkExtension;
use crate::src::extensions::externalize_string_extension::ExternalizeStringExtension;
use crate::src::extensions::gc_extension::GCExtension;
use crate::src::extensions::statistics_extension::StatisticsExtension;
use crate::src::extensions::trigger_failure_extension::TriggerFailureExtension;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_JSPrototype, DirectHandle_Union_FunctionTemplateInfo_Null,
    DirectHandle_Union_String__Undefined, Handle, HandleScope, direct_handle_Object, direct_handle_Smi,
    internal_direct_handle_T_Isolate_ptr_140_5390d, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, kNullMaybeHandle};
use crate::src::heap::factory::{
    FUNCTION_WITHOUT_PROTOTYPE, FUNCTION_WITH_NAME_AND_WRITEABLE_PROTOTYPE, FUNCTION_WITH_READONLY_PROTOTYPE,
    FUNCTION_WITH_WRITEABLE_PROTOTYPE, Factory, Factory_JSFunctionBuilder, FunctionMode, METHOD_WITH_NAME,
};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::tracing_flags::TracingFlags;
use crate::src::numbers::math_random::MathRandom;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::arguments::{JSSloppyArgumentsObject, JSStrictArgumentsObject};
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_7b03b,
    internal_Cast_T_SourceLocation_520_97cd9, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::{Context, Context_Field, NativeContext, ScriptContextTable};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    BaseNameDictionary, Dictionary, GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape,
};
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, ElementsKind, ElementsKindToShiftSize, FAST_SLOPPY_ARGUMENTS_ELEMENTS,
    FAST_STRING_WRAPPER_ELEMENTS, FLOAT16_ELEMENTS, FLOAT32_ELEMENTS, FLOAT64_ELEMENTS,
    GetCorrespondingRabGsabElementsKind, GetFastElementsKindFromSequenceIndex, GetSequenceIndexFromFastElementsKind,
    HOLEY_ELEMENTS, INT16_ELEMENTS, INT32_ELEMENTS, INT8_ELEMENTS, PACKED_ELEMENTS, PACKED_SMI_ELEMENTS,
    SLOW_SLOPPY_ARGUMENTS_ELEMENTS, TERMINAL_FAST_ELEMENTS_KIND, UINT16_ELEMENTS, UINT32_ELEMENTS,
    UINT8_CLAMPED_ELEMENTS, UINT8_ELEMENTS, kFastElementsKindCount,
};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{
    FixedArray, TaggedArrayBase_FixedArray_Object, TaggedArrayBase_WeakFixedArray_MaybeObject, WeakFixedArray,
    kDefaultMode,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::{IsResumableFunction, function_kind};
use crate::src::objects::hash_table::{EphemeronHashTable, EphemeronHashTableShape, HashTable};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, IsJSGlobalObject_Tagged_HeapObject, IsJSObject_Tagged_HeapObject};
use crate::src::objects::hole::TheHole;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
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
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSFunctionWithPrototype, JSWrappedFunction};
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
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::map::{Map, NormalizedMapCache};
use crate::src::objects::maybe_object::kClearedWeakValue;
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{
    CLEAR_INOBJECT_PROPERTIES, INSERT_TRANSITION, OMIT_TRANSITION, Object, SPECIAL_TRANSITION, UPDATE_WRITE_BARRIER,
    kVariableSizeSentinel,
};
use crate::src::objects::oddball::{False, Null, True, Undefined};
use crate::src::objects::oddball_predicates::{
    IsTheHole, IsTheHole_Tagged_HeapObject, IsUndefined, IsUndefined_Tagged_HeapObject,
};
use crate::src::objects::ordered_hash_table::OrderedHashSet;
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, FROZEN, NONE, PropertyAttributes, PropertyDetails, READ_ONLY, Representation,
    property_cell_type, property_constness, property_kind, property_location,
};
use crate::src::objects::prototype::PrototypeIterator;
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::{Script, Script_Type, script_type};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqOneByteString, String_};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    MakeWeak, Tagged_HeapObject, Tagged_JSPrototype, Tagged_MaybeObject, Tagged_Object, internal_Tagged_351e1,
    internal_Tagged_c3d49,
};
use crate::src::objects::templates::{FunctionTemplateInfo, ObjectTemplateInfo, TemplateInfo};
use crate::src::objects::union::{
    JSAny, Union_JSReceiver_Map_Tuple2_TheHole, Union_JSReceiver_Null_Hole, internal_Union_e13b5,
};
use crate::src::objects::visitors::{RootVisitor, RootVisitor_vtable, VisitorSynchronization, root};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::snapshot::serializer_deserializer::DeserializeEmbedderFieldsCallback;
use crate::src::snapshot::snapshot::{Snapshot, SnapshotCreatorImpl};
use crate::src::utils::utils::{ComputePointerHash, PrintF};
use crate::src::wasm::wasm_js::WasmJs;
use rt::offset_of;

impl SourceCodeCache {
    pub unsafe fn Initialize(this: *mut Self, isolate: *mut Isolate, create_heap_objects: bool) {
        (*this).cache_ = if create_heap_objects {
            internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array(),
            )
        } else {
            internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::new()
        };
    }

    pub unsafe fn Iterate(this: *mut Self, v: *mut RootVisitor) {
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kExtensions,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut (*this).cache_.base.base)),
        );
    }

    pub unsafe fn Lookup(
        this: *mut Self,
        isolate: *mut Isolate,
        name: basic_string_view<i8, char_traits_i8>,
        handle: *mut DirectHandle<SharedFunctionInfo>,
    ) -> bool {
        let cache_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            (*this).cache_.op_arrow() as *const FixedArrayBase,
        ));
        let mut i: u32 = 0;
        while i < cache_len {
            let str_ = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SeqOneByteString>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    (*this).cache_.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            if String_::IsOneByteEqualTo(str_.op_arrow() as *mut String_, name) {
                *handle = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<SharedFunctionInfo>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            (*this).cache_.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            i.wrapping_add(1),
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                return true;
            }
            i = i.wrapping_add(2);
        }
        false
    }

    pub unsafe fn Add(
        this: *mut Self,
        isolate: *mut Isolate,
        name: basic_string_view<i8, char_traits_i8>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            (*this).cache_.op_arrow() as *const FixedArrayBase,
        ));
        let new_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
                length.wrapping_add(2),
                allocation_type::kOld,
                AllocationHint::new(),
            ),
        );
        TaggedArrayBase_FixedArray_Object::CopyElements_Tagged_FixedArray(
            isolate,
            new_array.internal_op_deref_const_6bcd5(),
            0,
            (*this).cache_,
            0,
            length,
            kDefaultMode,
        );
        (*this).cache_ = new_array.internal_op_deref_const_6bcd5();
        let str_ = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
                factory as *mut FactoryBase<Factory>,
                OneByteVector_usize(name.data(), name.size()),
                allocation_type::kOld,
            )
            .ToHandleChecked(),
        );
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            (*this).cache_.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            length,
            Tagged_Object::new_TaggedImpl_1_usize(str_.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            (*this).cache_.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            length.wrapping_add(1),
            Tagged_Object::new_TaggedImpl_1_usize(shared.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        Script::set_type(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                SharedFunctionInfo::script(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            (*this).type_,
        );
    }
}

impl Bootstrapper {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).nesting_ = 0;
        (*this).extensions_cache_ = SourceCodeCache::new(script_type::kExtension);
    }

    /// Requires: Heap::SetUp has been called.
    pub unsafe fn Initialize(this: *mut Self, create_heap_objects: bool) {
        SourceCodeCache::Initialize(&raw mut (*this).extensions_cache_, (*this).isolate_, create_heap_objects);
    }
}

pub unsafe fn GCFunctionName() -> *const i8 {
    let flag_given = !(*v8_flags.p()).expose_gc_as.to_i8_ptr().is_null()
        && rt::strlen((*v8_flags.p()).expose_gc_as.to_i8_ptr()) != 0;
    if flag_given { (*v8_flags.p()).expose_gc_as.to_i8_ptr() } else { c"gc".as_ptr() }
}

pub unsafe fn isValidCpuTraceMarkFunctionName() -> bool {
    !(*v8_flags.p()).expose_cputracemark_as.to_i8_ptr().is_null()
        && rt::strlen((*v8_flags.p()).expose_cputracemark_as.to_i8_ptr()) != 0
}

impl Bootstrapper {
    pub unsafe fn InitializeOncePerProcess() {
        RegisterExtension(unique_ptr_Extension::__Cr_new_T_192_5224d::<GCExtension>(
            &mut rt::scoped(make_unique_GCExtension_0(GCFunctionName())).0,
        ));
        RegisterExtension(unique_ptr_Extension::__Cr_new_T_192_5224d::<ExternalizeStringExtension>(
            &mut rt::scoped(make_unique_ExternalizeStringExtension_0()).0,
        ));
        RegisterExtension(unique_ptr_Extension::__Cr_new_T_192_5224d::<StatisticsExtension>(
            &mut rt::scoped(make_unique_StatisticsExtension_0()).0,
        ));
        RegisterExtension(unique_ptr_Extension::__Cr_new_T_192_5224d::<TriggerFailureExtension>(
            &mut rt::scoped(make_unique_TriggerFailureExtension_0()).0,
        ));
        if isValidCpuTraceMarkFunctionName() {
            RegisterExtension(unique_ptr_Extension::__Cr_new_T_192_5224d::<CpuTraceMarkExtension>(
                &mut rt::scoped(make_unique_CpuTraceMarkExtension_0(
                    (*v8_flags.p()).expose_cputracemark_as.to_i8_ptr(),
                ))
                .0,
            ));
        }
    }

    pub unsafe fn TearDown(this: *mut Self) {
        SourceCodeCache::Initialize(&raw mut (*this).extensions_cache_, (*this).isolate_, false); // Yes, symmetrical
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Genesis {
    pub isolate_: *mut Isolate,
    pub result_: DirectHandle<NativeContext>,
    pub native_context_: DirectHandle<NativeContext>,
    pub global_proxy_: DirectHandle<JSGlobalProxy>,
    /// %ThrowTypeError%. See https://tc39.es/ecma262/#sec-%throwtypeerror% for
    /// details.
    pub restricted_properties_thrower_: DirectHandle<JSFunction>,
    pub active_: BootstrapperActive,
}

impl rt::Destroy for Genesis {
    #[inline(always)]
    unsafe fn destroy(this: *mut Genesis) { Genesis::dtor(this) }
}

impl Genesis {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BootstrapperActive::dtor(&raw mut (*this).active_); }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn factory(this: *const Self) -> *mut Factory { Isolate::factory((*this).isolate_) }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { Isolate::heap((*this).isolate_) }

    #[inline]
    pub unsafe fn result(this: *mut Self) -> DirectHandle<NativeContext> { (*this).result_ }

    #[inline]
    pub unsafe fn global_proxy(this: *mut Self) -> DirectHandle<JSGlobalProxy> { (*this).global_proxy_ }

    #[inline]
    pub unsafe fn native_context(this: *mut Self) -> DirectHandle<NativeContext> { (*this).native_context_ }
}

pub type Genesis_ArrayBufferKind = u32;
impl Genesis {
    pub const ARRAY_BUFFER: Genesis_ArrayBufferKind = 0;
    pub const SHARED_ARRAY_BUFFER: Genesis_ArrayBufferKind = 1;
}

pub type Genesis_ExtensionTraversalState = u32;
impl Genesis {
    pub const UNVISITED: Genesis_ExtensionTraversalState = 0;
    pub const VISITED: Genesis_ExtensionTraversalState = 1;
    pub const INSTALLED: Genesis_ExtensionTraversalState = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Genesis_ExtensionStates {
    pub map_: PointerTemplateHashMapImpl<DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_9936_Impl>,
}

impl rt::Destroy for Genesis_ExtensionStates {
    #[inline(always)]
    unsafe fn destroy(this: *mut Genesis_ExtensionStates) { Genesis_ExtensionStates::dtor(this) }
}

impl Genesis_ExtensionStates {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PointerTemplateHashMapImpl::<DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_9936_Impl>::dtor(
            &raw mut (*this).map_,
        );
    }
}

impl Bootstrapper {
    /// Traverses the pointers for memory management.
    pub unsafe fn Iterate(this: *mut Self, v: *mut RootVisitor) {
        SourceCodeCache::Iterate(&raw mut (*this).extensions_cache_, v);
        ((**(v as *const *const RootVisitor_vtable)).Synchronize)(v, VisitorSynchronization::kExtensions);
    }

    /// Creates a JavaScript Global Context with initial object graph.
    /// The returned value is a global handle casted to V8Environment*.
    pub unsafe fn CreateEnvironment(
        this: *mut Self,
        maybe_global_proxy: MaybeDirectHandle<JSGlobalProxy>,
        global_proxy_template: Local<ObjectTemplate>,
        extensions: *mut ExtensionConfiguration,
        context_snapshot_index: usize,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
        microtask_queue: *mut MicrotaskQueue,
    ) -> DirectHandle<NativeContext> {
        let mut scope = HandleScope::new((*this).isolate_);
        let _scope = rt::guard(&raw mut scope);
        let env: DirectHandle<NativeContext>;
        {
            rt::local!(genesis, Genesis);
            Genesis::ctor_usize(
                genesis,
                (*this).isolate_,
                maybe_global_proxy,
                global_proxy_template,
                context_snapshot_index,
                embedder_fields_deserializer,
                microtask_queue,
            );
            let _genesis = rt::guard(genesis);
            env = Genesis::result(genesis);
            if env.is_null() || !Self::InstallExtensions(this, env, extensions) {
                return DirectHandle::<NativeContext>::new();
            }
        }
        Self::LogAllMaps(this);
        Heap::NotifyBootstrapComplete(Isolate::heap((*this).isolate_));
        HandleScope::internal_CloseAndEscape_T_254_693d5::<NativeContext>(&raw mut scope, env)
    }

    pub unsafe fn NewRemoteContext(
        this: *mut Self,
        maybe_global_proxy: MaybeDirectHandle<JSGlobalProxy>,
        global_proxy_template: Local<ObjectTemplate>,
    ) -> DirectHandle<JSGlobalProxy> {
        let mut scope = HandleScope::new((*this).isolate_);
        let _scope = rt::guard(&raw mut scope);
        let global_proxy: DirectHandle<JSGlobalProxy>;
        {
            rt::local!(genesis, Genesis);
            Genesis::ctor(genesis, (*this).isolate_, maybe_global_proxy, global_proxy_template);
            let _genesis = rt::guard(genesis);
            global_proxy = Genesis::global_proxy(genesis);
            if global_proxy.is_null() {
                return DirectHandle::<JSGlobalProxy>::new();
            }
        }
        Self::LogAllMaps(this);
        HandleScope::internal_CloseAndEscape_T_254_693d5::<JSGlobalProxy>(&raw mut scope, global_proxy)
    }

    /// Log newly created Map objects if no snapshot was used.
    pub unsafe fn LogAllMaps(this: *mut Self) {
        if !(*v8_flags.p()).log_maps.to_bool() || Isolate::initialized_from_snapshot((*this).isolate_) {
            return;
        }
        // Log all created Map objects that are on the heap. For snapshots the Map
        // logging happens during deserialization in order to avoid printing Maps
        // multiple times during partial deserialization.
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::LogAllMaps(Isolate::v8_file_logger((*this).isolate_));
        }
    }
}

pub unsafe fn CreateSharedFunctionInfoForBuiltin(
    isolate: *mut Isolate,
    name: DirectHandle<String_>,
    builtin: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> DirectHandle<SharedFunctionInfo> {
    let info = DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(Factory::NewSharedFunctionInfoForBuiltin(
        Isolate::factory(isolate),
        MaybeDirectHandle::<String_>::new_T_259::<String_>(name),
        builtin,
        len,
        adapt,
        function_kind::kNormalFunction,
    ));
    SharedFunctionInfo::set_language_mode(
        info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        language_mode::kStrict,
    );
    info
}

#[inline(never)]
pub unsafe fn CreateFunctionForBuiltin(
    isolate: *mut Isolate,
    name: DirectHandle<String_>,
    map: DirectHandle<Map>,
    builtin: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> DirectHandle<JSFunction> {
    let context = DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate));
    let info = CreateSharedFunctionInfoForBuiltin(isolate, name, builtin, len, adapt);
    {
        rt::local!(t_1, Factory_JSFunctionBuilder);
        Factory_JSFunctionBuilder::ctor(
            t_1,
            isolate,
            info,
            DirectHandle::<Context>::new_T_669::<NativeContext>(context),
        );
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory_JSFunctionBuilder::Build(
            Factory_JSFunctionBuilder::set_map(t_1, map),
        ))
    }
}

#[inline(never)]
pub unsafe fn CreateFunctionForBuiltinWithPrototype(
    isolate: *mut Isolate,
    name: DirectHandle<String_>,
    builtin: Builtin,
    mut prototype: DirectHandle<Union_JSReceiver_Null_Hole>,
    type_: InstanceType,
    instance_size: i32,
    inobject_properties: i32,
    prototype_mutability: MutableMode,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> DirectHandle<JSFunction> {
    let factory = Isolate::factory(isolate);
    let context = DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate));
    let map = DirectHandle::<Map>::internal_new_T_674_f08ef(if prototype_mutability == MUTABLE {
        Isolate::function_map(isolate)
    } else {
        Isolate::function_with_readonly_prototype_map(isolate)
    });
    let info = CreateSharedFunctionInfoForBuiltin(isolate, name, builtin, len, adapt);
    SharedFunctionInfo::set_expected_nof_properties(
        info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        inobject_properties as u8,
    );
    let result: DirectHandle<JSFunction> = {
        rt::local!(t_1, Factory_JSFunctionBuilder);
        Factory_JSFunctionBuilder::ctor(
            t_1,
            isolate,
            info,
            DirectHandle::<Context>::new_T_669::<NativeContext>(context),
        );
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory_JSFunctionBuilder::Build(
            Factory_JSFunctionBuilder::set_map(t_1, map),
        ))
    };
    let elements_kind: ElementsKind = match type_ {
        instance_types::JS_ARRAY_TYPE => PACKED_SMI_ELEMENTS,
        instance_types::JS_ARGUMENTS_OBJECT_TYPE => PACKED_ELEMENTS,
        _ => TERMINAL_FAST_ELEMENTS_KIND,
    };
    let initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
        factory,
        type_,
        instance_size,
        elements_kind,
        inobject_properties,
        allocation_type::kMap,
    ));
    Map::SetConstructor(
        initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base),
        UPDATE_WRITE_BARRIER,
    );
    // TODO(littledan): Why do we have this is_generator test when
    // NewFunctionPrototype already handles finding an appropriately
    // shared prototype?
    if !IsResumableFunction(SharedFunctionInfo::kind(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
        && IsTheHole_Tagged_HeapObject(prototype.internal_op_deref_const_5a375().base)
    {
        prototype = DirectHandle::<Union_JSReceiver_Null_Hole>::new_T_669::<JSObject>(Factory::NewFunctionPrototype(
            factory, result,
        ));
    }
    JSFunction::SetInitialMap(
        isolate,
        result,
        initial_map,
        internal_Cast_T_SourceLocation_520_cef79::<Union_JSReceiver_Null_Hole, internal_Union_e13b5<JSReceiver, Null>>(
            prototype,
            SourceLocation::CurrentIfDebug(),
        ),
    );
    result
}

#[inline(never)]
pub unsafe fn CreateFunctionForBuiltinWithoutPrototype(
    isolate: *mut Isolate,
    name: DirectHandle<String_>,
    builtin: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> Handle<JSFunction> {
    let context = DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate));
    let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::function_without_prototype_map(isolate));
    let info = CreateSharedFunctionInfoForBuiltin(isolate, name, builtin, len, adapt);
    {
        rt::local!(t_1, Factory_JSFunctionBuilder);
        Factory_JSFunctionBuilder::ctor(
            t_1,
            isolate,
            info,
            DirectHandle::<Context>::new_T_669::<NativeContext>(context),
        );
        Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_map(t_1, map))
    }
}

#[inline(never)]
pub unsafe fn CreateFunction_DirectHandle_String_(
    isolate: *mut Isolate,
    name: DirectHandle<String_>,
    type_: InstanceType,
    instance_size: i32,
    inobject_properties: i32,
    prototype: DirectHandle<Union_JSReceiver_Null_Hole>,
    builtin: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> DirectHandle<JSFunction> {
    let result = CreateFunctionForBuiltinWithPrototype(
        isolate,
        name,
        builtin,
        prototype,
        type_,
        instance_size,
        inobject_properties,
        IMMUTABLE,
        len,
        adapt,
    );
    // Make the JSFunction's prototype object fast.
    JSObject::MakePrototypesFast(
        DirectHandle::<Object>::new_T_669::<JSAny>(internal_direct_handle_T_Isolate_ptr_140_5390d::<JSAny>(
            JSFunction::prototype(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        )),
        kStartAtReceiver,
        isolate,
    );
    // Make the resulting JSFunction object fast.
    JSObject::MakePrototypesFast(DirectHandle::<Object>::new_T_669::<JSFunction>(result), kStartAtReceiver, isolate);
    SharedFunctionInfo::set_native(
        JSFunction::shared(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        true,
    );
    result
}

#[inline(never)]
pub unsafe fn CreateFunction(
    isolate: *mut Isolate,
    name: *const i8,
    type_: InstanceType,
    instance_size: i32,
    inobject_properties: i32,
    prototype: DirectHandle<Union_JSReceiver_Null_Hole>,
    builtin: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> DirectHandle<JSFunction> {
    CreateFunction_DirectHandle_String_(
        isolate,
        DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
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
pub unsafe fn InstallFunction_DirectHandle_String_(
    isolate: *mut Isolate,
    target: DirectHandle<JSObject>,
    name: DirectHandle<String_>,
    type_: InstanceType,
    instance_size: i32,
    inobject_properties: i32,
    prototype: DirectHandle<Union_JSReceiver_Null_Hole>,
    call: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> DirectHandle<JSFunction> {
    let function = CreateFunction_DirectHandle_String_(
        isolate,
        name,
        type_,
        instance_size,
        inobject_properties,
        prototype,
        call,
        len,
        adapt,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        target,
        DirectHandle::<Name>::new_T_669::<String_>(name),
        DirectHandle::<Object>::new_T_669::<JSFunction>(function),
        DONT_ENUM,
    );
    function
}

#[inline(never)]
pub unsafe fn InstallFunction(
    isolate: *mut Isolate,
    target: DirectHandle<JSObject>,
    name: *const i8,
    type_: InstanceType,
    instance_size: i32,
    inobject_properties: i32,
    prototype: DirectHandle<Union_JSReceiver_Null_Hole>,
    call: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> DirectHandle<JSFunction> {
    InstallFunction_DirectHandle_String_(
        isolate,
        target,
        DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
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
pub unsafe fn SetConstructorInstanceType(
    isolate: *mut Isolate,
    constructor: DirectHandle<JSFunction>,
    constructor_type: InstanceType,
) {
    let map = HeapObject::map(constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
    // Check we don't accidentally change one of the existing maps.
    // Constructor function map is always a root map, and thus we don't have to
    // deal with updating the whole transition tree.
    Map::set_instance_type(map.op_arrow(), constructor_type);
}

#[inline(never)]
pub unsafe fn SimpleCreateFunction(
    isolate: *mut Isolate,
    mut name: DirectHandle<String_>,
    call: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> Handle<JSFunction> {
    name = String_::Flatten_String__DirectHandle(isolate, name, allocation_type::kOld);
    let fun = CreateFunctionForBuiltinWithoutPrototype(isolate, name, call, len, adapt);
    // Make the resulting JSFunction object fast.
    JSObject::MakePrototypesFast(
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(fun),
        kStartAtReceiver,
        isolate,
    );
    SharedFunctionInfo::set_native(JSFunction::shared(fun.internal_op_arrow_const_e867b().op_arrow()).op_arrow(), true);
    fun
}

#[inline(never)]
pub unsafe fn InstallFunctionWithBuiltinId(
    isolate: *mut Isolate,
    base: DirectHandle<JSObject>,
    name: *const i8,
    call: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> Handle<JSFunction> {
    let internalized_name = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
    ));
    let fun = SimpleCreateFunction(isolate, internalized_name, call, len, adapt);
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        base,
        DirectHandle::<Name>::new_T_669::<String_>(internalized_name),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(fun),
        DONT_ENUM,
    );
    fun
}

#[inline(never)]
pub unsafe fn InstallFunctionAtSymbol(
    isolate: *mut Isolate,
    base: DirectHandle<JSObject>,
    symbol: DirectHandle<Symbol>,
    symbol_string: *const i8,
    call: Builtin,
    len: i32,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
    attrs: PropertyAttributes,
) -> Handle<JSFunction> {
    let internalized_symbol = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(symbol_string),
    ));
    let fun = SimpleCreateFunction(isolate, internalized_symbol, call, len, adapt);
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        base,
        DirectHandle::<Name>::new_T_669::<Symbol>(symbol),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(fun),
        attrs,
    );
    fun
}

#[inline(never)]
pub unsafe fn SimpleInstallGetterSetter_DirectHandle_Name(
    isolate: *mut Isolate,
    base: DirectHandle<JSObject>,
    name: DirectHandle<Name>,
    call_getter: Builtin,
    call_setter: Builtin,
) {
    let getter_name = Name::ToFunctionName_DirectHandle_String_(
        isolate,
        name,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_get_string_1626c(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
    )
    .ToHandleChecked();
    let getter = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleCreateFunction(
        isolate,
        getter_name,
        call_getter,
        0,
        kAdapt,
    ));
    let setter_name = Name::ToFunctionName_DirectHandle_String_(
        isolate,
        name,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_set_string_62e8c(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
    )
    .ToHandleChecked();
    let setter = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleCreateFunction(
        isolate,
        setter_name,
        call_setter,
        1,
        kAdapt,
    ));
    JSObject::DefineOwnAccessorIgnoreAttributes_DirectHandle_JSObject(
        base,
        name,
        DirectHandle::<Object>::new_T_669::<JSFunction>(getter),
        DirectHandle::<Object>::new_T_669::<JSFunction>(setter),
        DONT_ENUM,
    )
    .Check();
}

pub unsafe fn SimpleInstallGetterSetter(
    isolate: *mut Isolate,
    base: DirectHandle<JSObject>,
    name: *const i8,
    call_getter: Builtin,
    call_setter: Builtin,
) {
    SimpleInstallGetterSetter_DirectHandle_Name(
        isolate,
        base,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
        )),
        call_getter,
        call_setter,
    );
}

#[inline(never)]
pub unsafe fn SimpleInstallGetter_DirectHandle_Name(
    isolate: *mut Isolate,
    base: DirectHandle<JSObject>,
    name: DirectHandle<Name>,
    property_name: DirectHandle<Name>,
    call: Builtin,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> Handle<JSFunction> {
    let getter_name = Name::ToFunctionName_DirectHandle_String_(
        isolate,
        name,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_get_string_1626c(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
    )
    .ToHandleChecked();
    let getter = SimpleCreateFunction(isolate, getter_name, call, 0, adapt);
    let setter = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
        FactoryBase::<Factory>::internal_undefined_value_cd139(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    );
    JSObject::DefineOwnAccessorIgnoreAttributes_DirectHandle_JSObject(
        base,
        property_name,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(getter),
        setter,
        DONT_ENUM,
    )
    .Check();
    getter
}

#[inline(never)]
pub unsafe fn SimpleInstallGetter(
    isolate: *mut Isolate,
    base: DirectHandle<JSObject>,
    name: DirectHandle<Name>,
    call: Builtin,
    adapt: StrongAlias<AdaptArgumentsTag, bool>,
) -> Handle<JSFunction> {
    SimpleInstallGetter_DirectHandle_Name(isolate, base, name, name, call, adapt)
}

#[inline(never)]
pub unsafe fn InstallConstant(
    isolate: *mut Isolate,
    holder: DirectHandle<JSObject>,
    name: *const i8,
    value: DirectHandle<Object>,
) {
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        holder,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
        )),
        value,
        DONT_DELETE | DONT_ENUM | READ_ONLY,
    );
}

#[inline(never)]
pub unsafe fn InstallTrueValuedProperty(isolate: *mut Isolate, holder: DirectHandle<JSObject>, name: *const i8) {
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        holder,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
        )),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        NONE,
    );
}

#[inline(never)]
pub unsafe fn InstallSpeciesGetter(isolate: *mut Isolate, constructor: DirectHandle<JSFunction>) {
    let factory = Isolate::factory(isolate);
    // TODO(adamk): We should be able to share a SharedFunctionInfo
    // between all these JSFunctions.
    SimpleInstallGetter_DirectHandle_Name(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSFunction>(constructor),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_symbol_species_string_cb86f(factory as *mut FactoryBase<Factory>),
        ),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_species_symbol_4b425(factory as *mut FactoryBase<Factory>),
        ),
        builtin::ReturnReceiver,
        kAdapt,
    );
}

#[inline(never)]
pub unsafe fn InstallToStringTag_DirectHandle_String_(
    isolate: *mut Isolate,
    holder: DirectHandle<JSObject>,
    value: DirectHandle<String_>,
) {
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        holder,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_to_string_tag_symbol_4730a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        DirectHandle::<Object>::new_T_669::<String_>(value),
        DONT_ENUM | READ_ONLY,
    );
}

pub unsafe fn InstallToStringTag(isolate: *mut Isolate, holder: DirectHandle<JSObject>, value: *const i8) {
    InstallToStringTag_DirectHandle_String_(
        isolate,
        holder,
        DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(value),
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
pub unsafe fn CreateLiteralObjectMapFromCache<const N: usize, const M: i32>(
    isolate: *mut Isolate,
    properties: *const __Cr_array_b7f31<DirectHandle<Name>, N>,
) -> DirectHandle<Map> {
    let factory = Isolate::factory(isolate);
    let native_context = DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate));
    let mut map =
        DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::ObjectLiteralMapFromCache(factory, native_context, M));
    for name in rt::values(
        __Cr_array_b7f31::<DirectHandle<Name>, N>::begin_const(properties).__i_,
        __Cr_array_b7f31::<DirectHandle<Name>, N>::end_const(properties).__i_,
    ) {
        map = DirectHandle::<Map>::internal_new_T_674_f08ef(
            Map::CopyWithField(
                isolate,
                map,
                name,
                FieldType::Any_Isolate_ptr(isolate),
                NONE,
                property_constness::kConst,
                Representation::Tagged(),
                INSERT_TRANSITION,
            )
            .ToHandleChecked(),
        );
    }
    map
}

impl Genesis {
    /// Creates the empty function.  Used for creating a context from scratch.
    pub unsafe fn CreateEmptyFunction(this: *mut Self) -> DirectHandle<JSFunction> {
        // Allocate the function map first and then patch the prototype later.
        let empty_function_map = Factory::CreateFunctionMap(
            Self::factory(this),
            FUNCTION_WITHOUT_PROTOTYPE,
            MaybeDirectHandle::<JSFunction>::new(),
        );
        Map::set_is_prototype_map(empty_function_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        // Allocate the empty function as the prototype for function according to
        // https://tc39.es/ecma262/#sec-properties-of-the-function-prototype-object
        let empty_function = CreateFunctionForBuiltin(
            Self::isolate(this),
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            empty_function_map,
            builtin::EmptyFunction,
            0,
            kDontAdapt,
        );
        Map::SetConstructor(
            empty_function_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(empty_function.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_empty_function(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            empty_function.internal_op_deref_const_6bcd5(),
        );
        // --- E m p t y ---
        let source = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_InternalizeString_string_view_d7074(
                Self::factory(this) as *mut FactoryBase<Factory>,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"() {}".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        let script = DirectHandle::<Script>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewScript_DirectHandle_Union_String__Undefined_ScriptEven_db99e(
                Self::factory(this) as *mut FactoryBase<Factory>,
                DirectHandle_Union_String__Undefined::new_T_669::<String_>(source),
                script_event_type::kCreate,
            ),
        );
        Script::set_type(script.op_arrow().internal_op_arrow_const_e867b().op_arrow(), script_type::kNative);
        let infos = DirectHandle::<WeakFixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewWeakFixedArray_u32_AllocationType_84294(
                Self::factory(this) as *mut FactoryBase<Factory>,
                2,
                allocation_type::kYoung,
            ),
        );
        Script::set_infos(
            script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            infos.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        let sfi = JSFunction::shared(empty_function.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        SharedFunctionInfo::set_raw_scope_info(
            sfi.op_arrow(),
            internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::internal_new_T_768_ad19d::<ScopeInfo>(
                roots.empty_function_scope_info(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        SharedFunctionInfo::SetScript(
            sfi.op_arrow(),
            IsolateForSandbox::new_Isolate(Self::isolate(this)),
            roots,
            script.internal_op_deref_const_6bcd5().base,
            1,
            true,
        );
        SharedFunctionInfo::UpdateFunctionMapIndex(sfi.op_arrow());
        empty_function
    }

    /// Returns the %ThrowTypeError% intrinsic function.
    /// See https://tc39.es/ecma262/#sec-%throwtypeerror% for details.
    pub unsafe fn GetThrowTypeErrorIntrinsic(this: *mut Self) -> DirectHandle<JSFunction> {
        if !(*this).restricted_properties_thrower_.is_null() {
            return (*this).restricted_properties_thrower_;
        }
        let name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Self::factory(this) as *mut FactoryBase<Factory>),
        );
        let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(CreateFunctionForBuiltinWithoutPrototype(
            Self::isolate(this),
            name,
            builtin::StrictPoisonPillThrower,
            0,
            kAdapt,
        ));
        // %ThrowTypeError% must have a name property with an empty string value. Per
        // spec, ThrowTypeError's name is non-configurable, unlike ordinary functions'
        // name property. To redefine it to be non-configurable, use
        // SetOwnPropertyIgnoreAttributes.
        JSObject::SetOwnPropertyIgnoreAttributes(
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(function),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_name_string_1aaa9(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            DONT_ENUM | DONT_DELETE | READ_ONLY,
        )
        .Assert();
        // length needs to be non configurable.
        let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                Smi::FromUInt(JSFunction::length(function.op_arrow().internal_op_arrow_const_e867b().op_arrow())).base,
            ),
            Self::isolate(this),
        );
        JSObject::SetOwnPropertyIgnoreAttributes(
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(function),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            value,
            DONT_ENUM | DONT_DELETE | READ_ONLY,
        )
        .Assert();
        JSObject::PreventExtensions(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(function),
            kThrowOnError,
        )
        .v8_IsNothing_const_179c1();
        JSObject::MigrateSlowToFast(
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(function),
            0,
            c"Bootstrapping".as_ptr(),
        );
        (*this).restricted_properties_thrower_ = function;
        function
    }

    pub unsafe fn CreateFunctionMaps(this: *mut Self, empty: DirectHandle<JSFunction>) {
        let factory = Isolate::factory((*this).isolate_);
        //
        // Allocate maps for functions without prototype.
        //
        let mut map = Factory::CreateFunctionMap(
            factory,
            FUNCTION_WITHOUT_PROTOTYPE,
            MaybeDirectHandle::<JSFunction>::new_T_259::<JSFunction>(empty),
        );
        Context::set_function_without_prototype_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        map = Factory::CreateFunctionMap(
            factory,
            METHOD_WITH_NAME,
            MaybeDirectHandle::<JSFunction>::new_T_259::<JSFunction>(empty),
        );
        Context::set_method_with_name_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        //
        // Allocate maps for functions with writable prototype.
        //
        map = Factory::CreateFunctionMap(
            factory,
            FUNCTION_WITH_WRITEABLE_PROTOTYPE,
            MaybeDirectHandle::<JSFunction>::new_T_259::<JSFunction>(empty),
        );
        Context::set_function_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        map = Factory::CreateFunctionMap(
            factory,
            FUNCTION_WITH_NAME_AND_WRITEABLE_PROTOTYPE,
            MaybeDirectHandle::<JSFunction>::new_T_259::<JSFunction>(empty),
        );
        Context::set_function_with_name_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        //
        // Allocate maps for functions with readonly prototype.
        //
        map = Factory::CreateFunctionMap(
            factory,
            FUNCTION_WITH_READONLY_PROTOTYPE,
            MaybeDirectHandle::<JSFunction>::new_T_259::<JSFunction>(empty),
        );
        Context::set_function_with_readonly_prototype_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        //
        // Allocate map for class functions.
        //
        map = Factory::CreateClassFunctionMap(factory, empty);
        Context::set_class_function_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
    }

    pub unsafe fn CreateObjectFunction(this: *mut Self, empty_function: DirectHandle<JSFunction>) {
        let factory = Isolate::factory((*this).isolate_);
        // --- O b j e c t ---
        let inobject_properties = JSObject::kInitialGlobalObjectUnusedPropertiesCount;
        let instance_size = JSObject::kHeaderSize.wrapping_add(kTaggedSize.wrapping_mul(inobject_properties));
        let object_fun = CreateFunction_DirectHandle_String_(
            (*this).isolate_,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_Object_string_c9f9a(factory as *mut FactoryBase<Factory>),
            ),
            instance_types::JS_OBJECT_TYPE,
            instance_size,
            inobject_properties,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<Null>(
                FactoryBase::<Factory>::internal_null_value_df4cf(factory as *mut FactoryBase<Factory>),
            ),
            builtin::ObjectConstructor,
            1,
            kDontAdapt,
        );
        Context::set_object_function(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            object_fun.internal_op_deref_const_6bcd5(),
        );
        // Finish setting up Object function's initial map.
        let initial_map = JSFunction::initial_map(object_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        Map::set_elements_kind(initial_map.op_arrow(), HOLEY_ELEMENTS);
        // Allocate a new prototype for the object function.
        let object_function_prototype = Factory::NewFunctionPrototype(factory, object_fun);
        let mut map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
            Self::isolate(this),
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                HeapObject::map(object_function_prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const HeapObject),
                Self::isolate(this),
            ),
            c"EmptyObjectPrototype".as_ptr(),
            SPECIAL_TRANSITION,
        ));
        Map::set_is_prototype_map(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        // Ban re-setting Object.prototype.__proto__ to prevent Proxy security bug
        Map::set_is_immutable_proto(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        HeapObject::set_map(
            object_function_prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
            Self::isolate(this),
            map.internal_op_deref_const_6bcd5(),
        );
        // Complete setting up empty function.
        let empty_function_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(empty_function.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            (*this).isolate_,
        );
        Map::SetPrototype(
            Self::isolate(this),
            empty_function_map,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(object_function_prototype),
            true,
        );
        Context::set_initial_object_prototype(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            object_function_prototype.internal_op_deref_const_6bcd5(),
        );
        JSFunction::SetPrototype(
            (*this).isolate_,
            object_fun,
            DirectHandle::<Object>::new_T_669::<JSObject>(object_function_prototype),
        );
        Map::set_instance_type(
            HeapObject::map(
                object_function_prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
            )
            .op_arrow(),
            instance_types::JS_OBJECT_PROTOTYPE_TYPE,
        );
        // Set up slow map for Object.create(null) instances without in-object
        // properties.
        let mut map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(object_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate_,
        );
        map = Map::CopyInitialMapNormalized(Self::isolate(this), map, CLEAR_INOBJECT_PROPERTIES);
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::internal_new_T_674_84c5b::<Null>(
                FactoryBase::<Factory>::internal_null_value_df4cf(factory as *mut FactoryBase<Factory>),
            ),
            true,
        );
        Context::set_slow_object_with_null_prototype_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        // Set up slow map for literals with too many properties.
        map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
            Self::isolate(this),
            map,
            c"slow_object_with_object_prototype_map".as_ptr(),
            SPECIAL_TRANSITION,
        ));
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(object_function_prototype),
            true,
        );
        Context::set_slow_object_with_object_prototype_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
    }
}

pub unsafe fn CreateNonConstructorMap(
    isolate: *mut Isolate,
    function_mode: FunctionMode,
    empty: DirectHandle<JSFunction>,
    prototype: DirectHandle<JSObject>,
) -> DirectHandle<Map> {
    // Ensure the resulting map has prototype slot (it is necessary for storing
    // initial map even when the prototype property is not required).
    // Create a fresh function map instead of calling Map::Copy on an existing
    // function map, as Map::Copy would call NotifyLeafMapLayoutChange and mark
    // the source map as unstable.
    let map = Factory::CreateFunctionMap(
        Isolate::factory(isolate),
        function_mode,
        MaybeDirectHandle::<JSFunction>::new_T_259::<JSFunction>(empty),
    );
    Map::set_is_constructor(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), false);
    Map::SetPrototype(isolate, map, DirectHandle_JSPrototype::new_T_669::<JSObject>(prototype), true);
    map
}

/// Exposed for Wasm bootstrapping.
#[inline(never)]
pub unsafe fn SimpleInstallFunction(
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
    let internalized_name = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
    ));
    let fun = SimpleCreateFunction(isolate, internalized_name, call, len, adapt);
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        base,
        DirectHandle::<Name>::new_T_669::<String_>(internalized_name),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(fun),
        attrs,
    );
    fun
}

impl Genesis {
    pub unsafe fn CreateIteratorMaps(this: *mut Self, empty: DirectHandle<JSFunction>) {
        // Create iterator-related meta-objects.
        let iterator_prototype = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Self::factory(this),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(Self::isolate(this))),
            allocation_type::kOld,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        InstallFunctionAtSymbol(
            Self::isolate(this),
            iterator_prototype,
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_iterator_symbol_b0d00(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.iterator]".as_ptr(),
            builtin::ReturnReceiver,
            0,
            kAdapt,
            DONT_ENUM,
        );
        Context::set_initial_iterator_prototype(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            iterator_prototype.internal_op_deref_const_6bcd5(),
        );
        let _cmp = CmpNEImpl_usize_usize(
            HeapObject::map(
                iterator_prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
            )
            .base
            .base
            .ptr(),
            HeapObject::map(
                Isolate::initial_object_prototype((*this).isolate_).internal_op_arrow_const_e867b().op_arrow()
                    as *const HeapObject,
            )
            .base
            .base
            .ptr(),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"iterator_prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()"
        );
        Map::set_instance_type(
            HeapObject::map(
                iterator_prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
            )
            .op_arrow(),
            instance_types::JS_ITERATOR_PROTOTYPE_TYPE,
        );
        let generator_object_prototype = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Self::factory(this),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(Self::isolate(this))),
            allocation_type::kOld,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        Context::set_initial_generator_prototype(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            generator_object_prototype.internal_op_deref_const_6bcd5(),
        );
        JSObject::ForceSetPrototype(
            Self::isolate(this),
            generator_object_prototype,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(iterator_prototype),
        );
        let generator_function_prototype = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Self::factory(this),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(Self::isolate(this))),
            allocation_type::kOld,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::ForceSetPrototype(
            Self::isolate(this),
            generator_function_prototype,
            DirectHandle_JSPrototype::new_T_669::<JSFunction>(empty),
        );
        InstallToStringTag(Self::isolate(this), generator_function_prototype, c"GeneratorFunction".as_ptr());
        JSObject::AddProperty_DirectHandle_Name(
            Self::isolate(this),
            generator_function_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_prototype_string_dca74(
                    Self::factory(this) as *mut FactoryBase<Factory>
                ),
            ),
            DirectHandle::<Object>::new_T_669::<JSObject>(generator_object_prototype),
            DONT_ENUM | READ_ONLY,
        );
        JSObject::AddProperty_DirectHandle_Name(
            Self::isolate(this),
            generator_object_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_constructor_string_80644(
                    Self::factory(this) as *mut FactoryBase<Factory>
                ),
            ),
            DirectHandle::<Object>::new_T_669::<JSObject>(generator_function_prototype),
            DONT_ENUM | READ_ONLY,
        );
        InstallToStringTag(Self::isolate(this), generator_object_prototype, c"Generator".as_ptr());
        SimpleInstallFunction(
            Self::isolate(this),
            generator_object_prototype,
            c"next".as_ptr(),
            builtin::GeneratorPrototypeNext,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            generator_object_prototype,
            c"return".as_ptr(),
            builtin::GeneratorPrototypeReturn,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            generator_object_prototype,
            c"throw".as_ptr(),
            builtin::GeneratorPrototypeThrow,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        // Internal version of generator_prototype_next, flagged as non-native such
        // that it doesn't show up in Error traces.
        let generator_next_internal = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleCreateFunction(
            Self::isolate(this),
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_next_string_57aa9(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            builtin::GeneratorPrototypeNext,
            1,
            kDontAdapt,
        ));
        SharedFunctionInfo::set_native(
            JSFunction::shared(generator_next_internal.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
            false,
        );
        Context::set_generator_next_internal(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            generator_next_internal.internal_op_deref_const_6bcd5(),
        );
        // Internal version of async module functions, flagged as non-native such
        // that they don't show up in Error traces.
        let async_module_evaluate_internal = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(
            SimpleCreateFunction(
                Self::isolate(this),
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_next_string_57aa9(Self::factory(this) as *mut FactoryBase<Factory>),
                ),
                builtin::AsyncModuleEvaluate,
                1,
                kDontAdapt,
            ),
        );
        SharedFunctionInfo::set_native(
            JSFunction::shared(async_module_evaluate_internal.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
            false,
        );
        Context::set_async_module_evaluate_internal(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            async_module_evaluate_internal.internal_op_deref_const_6bcd5(),
        );
        // Create maps for generator functions and their prototypes.  Store those
        // maps in the native context. The "prototype" property descriptor is
        // writable, non-enumerable, and non-configurable (as per ES6 draft
        // 04-14-15, section 25.2.4.3).
        // Generator functions do not have "caller" or "arguments" accessors.
        let mut map = CreateNonConstructorMap(
            Self::isolate(this),
            FUNCTION_WITH_WRITEABLE_PROTOTYPE,
            empty,
            generator_function_prototype,
        );
        Context::set_generator_function_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        map = CreateNonConstructorMap(
            Self::isolate(this),
            FUNCTION_WITH_NAME_AND_WRITEABLE_PROTOTYPE,
            empty,
            generator_function_prototype,
        );
        Context::set_generator_function_with_name_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::object_function(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
            Self::isolate(this),
        );
        let generator_object_prototype_map =
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(Self::isolate(this), 0));
        Map::SetPrototype(
            Self::isolate(this),
            generator_object_prototype_map,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(generator_object_prototype),
            true,
        );
        Context::set_generator_object_prototype_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            generator_object_prototype_map.internal_op_deref_const_6bcd5(),
        );
    }

    pub unsafe fn CreateAsyncIteratorMaps(this: *mut Self, empty: DirectHandle<JSFunction>) {
        // %AsyncIteratorPrototype%
        // https://tc39.es/proposal-async-iteration/#sec-asynciteratorprototype
        let async_iterator_prototype = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Self::factory(this),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(Self::isolate(this))),
            allocation_type::kOld,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        InstallFunctionAtSymbol(
            Self::isolate(this),
            async_iterator_prototype,
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_async_iterator_symbol_2dd71(
                    Self::factory(this) as *mut FactoryBase<Factory>
                ),
            ),
            c"[Symbol.asyncIterator]".as_ptr(),
            builtin::ReturnReceiver,
            0,
            kAdapt,
            DONT_ENUM,
        );
        Context::set_initial_async_iterator_prototype(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            async_iterator_prototype.internal_op_deref_const_6bcd5(),
        );
        // %AsyncFromSyncIteratorPrototype%
        // https://tc39.es/proposal-async-iteration/#sec-%asyncfromsynciteratorprototype%-object
        let async_from_sync_iterator_prototype =
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
                Self::factory(this),
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(Self::isolate(this))),
                allocation_type::kOld,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
        SimpleInstallFunction(
            Self::isolate(this),
            async_from_sync_iterator_prototype,
            c"next".as_ptr(),
            builtin::AsyncFromSyncIteratorPrototypeNext,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            async_from_sync_iterator_prototype,
            c"return".as_ptr(),
            builtin::AsyncFromSyncIteratorPrototypeReturn,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            async_from_sync_iterator_prototype,
            c"throw".as_ptr(),
            builtin::AsyncFromSyncIteratorPrototypeThrow,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        InstallToStringTag(
            Self::isolate(this),
            async_from_sync_iterator_prototype,
            c"Async-from-Sync Iterator".as_ptr(),
        );
        JSObject::ForceSetPrototype(
            Self::isolate(this),
            async_from_sync_iterator_prototype,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(async_iterator_prototype),
        );
        let async_from_sync_iterator_map =
            DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
                Self::factory(this),
                instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE,
                size_of::<JSAsyncFromSyncIterator>() as i32,
                TERMINAL_FAST_ELEMENTS_KIND,
                0,
                allocation_type::kMap,
            ));
        Map::SetPrototype(
            Self::isolate(this),
            async_from_sync_iterator_map,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(async_from_sync_iterator_prototype),
            true,
        );
        Context::set_async_from_sync_iterator_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            async_from_sync_iterator_map.internal_op_deref_const_6bcd5(),
        );
        // Async Generators
        let async_generator_object_prototype =
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
                Self::factory(this),
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(Self::isolate(this))),
                allocation_type::kOld,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
        let async_generator_function_prototype =
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
                Self::factory(this),
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(Self::isolate(this))),
                allocation_type::kOld,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
        // %AsyncGenerator% / %AsyncGeneratorFunction%.prototype
        JSObject::ForceSetPrototype(
            Self::isolate(this),
            async_generator_function_prototype,
            DirectHandle_JSPrototype::new_T_669::<JSFunction>(empty),
        );
        // The value of AsyncGeneratorFunction.prototype.prototype is the
        //     %AsyncGeneratorPrototype% intrinsic object.
        // This property has the attributes
        //     { [[Writable]]: false, [[Enumerable]]: false, [[Configurable]]: true }.
        JSObject::AddProperty_DirectHandle_Name(
            Self::isolate(this),
            async_generator_function_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_prototype_string_dca74(
                    Self::factory(this) as *mut FactoryBase<Factory>
                ),
            ),
            DirectHandle::<Object>::new_T_669::<JSObject>(async_generator_object_prototype),
            DONT_ENUM | READ_ONLY,
        );
        JSObject::AddProperty_DirectHandle_Name(
            Self::isolate(this),
            async_generator_object_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_constructor_string_80644(
                    Self::factory(this) as *mut FactoryBase<Factory>
                ),
            ),
            DirectHandle::<Object>::new_T_669::<JSObject>(async_generator_function_prototype),
            DONT_ENUM | READ_ONLY,
        );
        InstallToStringTag(Self::isolate(this), async_generator_function_prototype, c"AsyncGeneratorFunction".as_ptr());
        // %AsyncGeneratorPrototype%
        JSObject::ForceSetPrototype(
            Self::isolate(this),
            async_generator_object_prototype,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(async_iterator_prototype),
        );
        Context::set_initial_async_generator_prototype(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            async_generator_object_prototype.internal_op_deref_const_6bcd5(),
        );
        InstallToStringTag(Self::isolate(this), async_generator_object_prototype, c"AsyncGenerator".as_ptr());
        SimpleInstallFunction(
            Self::isolate(this),
            async_generator_object_prototype,
            c"next".as_ptr(),
            builtin::AsyncGeneratorPrototypeNext,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            async_generator_object_prototype,
            c"return".as_ptr(),
            builtin::AsyncGeneratorPrototypeReturn,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            async_generator_object_prototype,
            c"throw".as_ptr(),
            builtin::AsyncGeneratorPrototypeThrow,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        // Create maps for generator functions and their prototypes.  Store those
        // maps in the native context. The "prototype" property descriptor is
        // writable, non-enumerable, and non-configurable (as per ES6 draft
        // 04-14-15, section 25.2.4.3).
        // Async Generator functions do not have "caller" or "arguments" accessors.
        let mut map = CreateNonConstructorMap(
            Self::isolate(this),
            FUNCTION_WITH_WRITEABLE_PROTOTYPE,
            empty,
            async_generator_function_prototype,
        );
        Context::set_async_generator_function_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        map = CreateNonConstructorMap(
            Self::isolate(this),
            FUNCTION_WITH_NAME_AND_WRITEABLE_PROTOTYPE,
            empty,
            async_generator_function_prototype,
        );
        Context::set_async_generator_function_with_name_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::object_function(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
            Self::isolate(this),
        );
        let async_generator_object_prototype_map =
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(Self::isolate(this), 0));
        Map::SetPrototype(
            Self::isolate(this),
            async_generator_object_prototype_map,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(async_generator_object_prototype),
            true,
        );
        Context::set_async_generator_object_prototype_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            async_generator_object_prototype_map.internal_op_deref_const_6bcd5(),
        );
    }

    pub unsafe fn CreateAsyncFunctionMaps(this: *mut Self, empty: DirectHandle<JSFunction>) {
        // %AsyncFunctionPrototype% intrinsic
        let async_function_prototype = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Self::factory(this),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(Self::isolate(this))),
            allocation_type::kOld,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::ForceSetPrototype(
            Self::isolate(this),
            async_function_prototype,
            DirectHandle_JSPrototype::new_T_669::<JSFunction>(empty),
        );
        InstallToStringTag(Self::isolate(this), async_function_prototype, c"AsyncFunction".as_ptr());
        let mut map = Factory::CreateFunctionMap(
            Self::factory(this),
            FUNCTION_WITHOUT_PROTOTYPE,
            MaybeDirectHandle::<JSFunction>::new_T_259::<JSFunction>(empty),
        );
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(async_function_prototype),
            true,
        );
        Context::set_async_function_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        map = Factory::CreateFunctionMap(
            Self::factory(this),
            METHOD_WITH_NAME,
            MaybeDirectHandle::<JSFunction>::new_T_259::<JSFunction>(empty),
        );
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(async_function_prototype),
            true,
        );
        Context::set_async_function_with_name_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
    }

    pub unsafe fn CreateJSProxyMaps(this: *mut Self) {
        // Allocate maps for all Proxy types.
        // Next to the default proxy, we need maps indicating callable and
        // constructable proxies.
        let proxy_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            Self::factory(this),
            instance_types::JS_PROXY_TYPE,
            JSProxy::kSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        Map::set_is_dictionary_map(proxy_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        Map::set_may_have_interesting_properties(proxy_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        Context::set_proxy_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            proxy_map.internal_op_deref_const_6bcd5(),
        );
        Map::SetConstructor(
            proxy_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                Context::object_function(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                )
                .base
                .base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        let proxy_callable_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
            (*this).isolate_,
            proxy_map,
            c"callable Proxy".as_ptr(),
            SPECIAL_TRANSITION,
        ));
        Map::set_is_callable(proxy_callable_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        Context::set_proxy_callable_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            proxy_callable_map.internal_op_deref_const_6bcd5(),
        );
        Map::SetConstructor(
            proxy_callable_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                Context::function_function(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                )
                .base
                .base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        let proxy_constructor_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
            (*this).isolate_,
            proxy_callable_map,
            c"constructor Proxy".as_ptr(),
            SPECIAL_TRANSITION,
        ));
        Map::set_is_constructor(proxy_constructor_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        Context::set_proxy_constructor_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            proxy_constructor_map.internal_op_deref_const_6bcd5(),
        );
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            Self::factory(this),
            instance_types::JS_OBJECT_TYPE,
            JSProxyRevocableResult::kSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            2,
            allocation_type::kMap,
        ));
        Map::EnsureDescriptorSlack((*this).isolate_, map, 2);
        // proxy
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_proxy_string_9e5cd(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            JSProxyRevocableResult::kProxyOffset,
            NONE,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // revoke
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_revoke_string_0dc99(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            JSProxyRevocableResult::kRevokeOffset,
            NONE,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::internal_new_T_674_84c5b::<JSObject>(Isolate::initial_object_prototype(
                Self::isolate(this),
            )),
            true,
        );
        Map::SetConstructor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                Context::object_function(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                )
                .base
                .base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_proxy_revocable_result_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
    }
}

pub unsafe fn InitializeJSArrayMaps(
    isolate: *mut Isolate,
    native_context: DirectHandle<Context>,
    initial_map: DirectHandle<Map>,
) {
    // Replace all of the cached initial array maps in the native context with
    // the appropriate transitioned elements kind maps.
    let mut current_map = initial_map;
    let kind = Map::elements_kind(current_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    Context::SetNoCell_ReleaseStoreTag(
        native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        Context::ArrayMapIndex(kind),
        Tagged_Object::new_TaggedImpl_1_usize(current_map.internal_op_deref_const_6bcd5().base.base),
        kReleaseStore,
        UPDATE_WRITE_BARRIER,
    );
    let mut i = GetSequenceIndexFromFastElementsKind(kind).wrapping_add(1);
    while i < kFastElementsKindCount {
        let next_kind = GetFastElementsKindFromSequenceIndex(i);
        let maybe_elements_transition = Map::ElementsTransitionMap(
            current_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            concurrency_mode::kSynchronous,
        );
        let new_map: DirectHandle<Map> = if !maybe_elements_transition.base.is_null() {
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(maybe_elements_transition, isolate)
        } else {
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::CopyAsElementsKind(
                isolate,
                current_map,
                next_kind,
                INSERT_TRANSITION,
            ))
        };
        Context::SetNoCell_ReleaseStoreTag(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Context::ArrayMapIndex(next_kind),
            Tagged_Object::new_TaggedImpl_1_usize(new_map.internal_op_deref_const_6bcd5().base.base),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        current_map = new_map;
        i = i.wrapping_add(1);
    }
}

impl Genesis {
    /// Creates some basic objects. Used for creating a context from scratch.
    pub unsafe fn CreateRoots(this: *mut Self) {
        // Allocate the native context FixedArray first and then patch the
        // closure and extension object later (we need the empty function
        // and the global object, but in order to create those, we need the
        // native context).
        (*this).native_context_ =
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Factory::NewNativeContext(Self::factory(this)));
        Heap::AddToWeakNativeContextList(
            Isolate::heap(Self::isolate(this)),
            internal_Tagged_c3d49::<Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(
                Self::native_context(this).internal_op_deref_const_6bcd5(),
            ),
        );
        Isolate::set_context(
            Self::isolate(this),
            internal_Tagged_c3d49::<Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(
                Self::native_context(this).internal_op_deref_const_6bcd5(),
            ),
        );
    }

    /// The native context has a ScriptContextTable that store declarative bindings
    /// made in script scopes.  Add a "this" binding to that table pointing to the
    /// global proxy.
    pub unsafe fn InstallGlobalThisBinding(this: *mut Self) {
        let scope_info = DirectHandle::<ScopeInfo>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_global_this_binding_scope_info_9a825(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            ),
        );
        let context = Factory::NewScriptContext(Self::factory(this), Self::native_context(this), scope_info);
        // Go ahead and hook it up while we're at it.
        let slot =
            ScopeInfo::ReceiverContextSlotIndex(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        Context::SetNoCell(
            context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            slot,
            Tagged_Object::new_TaggedImpl_1_usize(
                NativeContext::global_proxy(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        let script_contexts = Handle::<ScriptContextTable>::internal_new_T_Isolate_ptr_8d6f3(
            Context::script_context_table(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            Self::isolate(this),
        );
        let new_script_contexts = DirectHandle::<ScriptContextTable>::internal_new_T_674_f08ef(
            ScriptContextTable::Add(Self::isolate(this), script_contexts, context, false),
        );
        Context::set_script_context_table(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            new_script_contexts.internal_op_deref_const_6bcd5(),
        );
    }

    /// Creates the global objects using the global proxy and the template passed
    /// in through the API.  We call this regardless of whether we are building a
    /// context from scratch or using a deserialized one from the context snapshot
    /// but in the latter case we don't use the objects it produces directly, as
    /// we have to use the deserialized ones that are linked together with the
    /// rest of the context snapshot. At the end we link the global proxy and the
    /// context to each other.
    pub unsafe fn CreateNewGlobals(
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
        if !global_proxy_template.base.base.IsEmpty() {
            // Get prototype template of the global_proxy_template.
            let data = Utils::OpenDirectHandle_ObjectTemplate_ptr(
                Local::<ObjectTemplate>::op_deref(&raw const global_proxy_template),
                false,
            );
            let global_constructor = DirectHandle::<FunctionTemplateInfo>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_31341::<
                    internal_Union_e13b5<FunctionTemplateInfo, Undefined>,
                    FunctionTemplateInfo,
                >(
                    ObjectTemplateInfo::constructor(data.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                Self::isolate(this),
            );
            let proto_template = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(
                    FunctionTemplateInfo::GetPrototypeTemplate(
                        global_constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .base
                    .base,
                ),
                Self::isolate(this),
            );
            if !IsUndefined(proto_template.internal_op_deref_const_1a7e3()) {
                js_global_object_template = internal_Cast_T_SourceLocation_520_cef79::<Object, ObjectTemplateInfo>(
                    proto_template,
                    SourceLocation::CurrentIfDebug(),
                );
            }
        }
        let js_global_object_function: DirectHandle<JSFunction> = if js_global_object_template.is_null() {
            let name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(Self::factory(this) as *mut FactoryBase<Factory>),
            );
            let prototype = Factory::NewFunctionPrototype(
                Self::factory(this),
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(Self::isolate(this))),
            );
            CreateFunctionForBuiltinWithPrototype(
                Self::isolate(this),
                name,
                builtin::Illegal,
                DirectHandle::<Union_JSReceiver_Null_Hole>::new_T_669::<JSObject>(prototype),
                instance_types::JS_GLOBAL_OBJECT_TYPE,
                JSGlobalObject::kHeaderSize,
                0,
                MUTABLE,
                0,
                kDontAdapt,
            )
        } else {
            let js_global_object_constructor = DirectHandle::<FunctionTemplateInfo>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_31341::<
                    internal_Union_e13b5<FunctionTemplateInfo, Undefined>,
                    FunctionTemplateInfo,
                >(
                    ObjectTemplateInfo::constructor(
                        js_global_object_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                Self::isolate(this),
            );
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(ApiNatives::CreateApiFunction(
                Self::isolate(this),
                DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(Self::isolate(this))),
                js_global_object_constructor,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<TheHole>(
                    FactoryBase::<Factory>::internal_the_hole_value_53af7(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    ),
                ),
                instance_types::JS_GLOBAL_OBJECT_TYPE,
                MaybeDirectHandle::<Name>::new(),
            ))
        };
        Map::set_is_prototype_map(
            JSFunction::initial_map(js_global_object_function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
            true,
        );
        Map::set_is_dictionary_map(
            JSFunction::initial_map(js_global_object_function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
            true,
        );
        Map::set_may_have_interesting_properties(
            JSFunction::initial_map(js_global_object_function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
            true,
        );
        let global_object = DirectHandle::<JSGlobalObject>::internal_new_T_674_f08ef(Factory::NewJSGlobalObject(
            Self::factory(this),
            js_global_object_function,
        ));
        // Step 2: (re)initialize the global proxy object.
        let global_proxy_function: DirectHandle<JSFunction> = if global_proxy_template.base.base.IsEmpty() {
            let name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(Self::factory(this) as *mut FactoryBase<Factory>),
            );
            CreateFunctionForBuiltinWithPrototype(
                Self::isolate(this),
                name,
                builtin::Illegal,
                DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                    FactoryBase::<Factory>::internal_the_hole_value_53af7(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    ),
                ),
                instance_types::JS_GLOBAL_PROXY_TYPE,
                JSGlobalProxy::SizeWithEmbedderFields(0),
                0,
                MUTABLE,
                0,
                kDontAdapt,
            )
        } else {
            let data = Utils::OpenDirectHandle_ObjectTemplate_ptr(
                Local::<ObjectTemplate>::op_deref(&raw const global_proxy_template),
                false,
            );
            let global_constructor = DirectHandle::<FunctionTemplateInfo>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_31341::<
                    internal_Union_e13b5<FunctionTemplateInfo, Undefined>,
                    FunctionTemplateInfo,
                >(
                    ObjectTemplateInfo::constructor(data.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                Self::isolate(this),
            );
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(ApiNatives::CreateApiFunction(
                Self::isolate(this),
                DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(Self::isolate(this))),
                global_constructor,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<TheHole>(
                    FactoryBase::<Factory>::internal_the_hole_value_53af7(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    ),
                ),
                instance_types::JS_GLOBAL_PROXY_TYPE,
                MaybeDirectHandle::<Name>::new(),
            ))
        };
        Map::set_is_access_check_needed(
            JSFunction::initial_map(global_proxy_function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
            true,
        );
        Map::set_may_have_interesting_properties(
            JSFunction::initial_map(global_proxy_function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
            true,
        );
        Context::set_global_proxy_function(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            global_proxy_function.internal_op_deref_const_6bcd5(),
        );
        // Set the global object as the (hidden) __proto__ of the global proxy after
        // ConfigureGlobalObject
        Factory::ReinitializeJSGlobalProxy(Self::factory(this), global_proxy, global_proxy_function);
        // Set up the pointer back from the global object to the global proxy.
        JSGlobalObject::set_global_proxy(
            global_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            global_proxy.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        JSGlobalObject::set_global_proxy_for_api(
            global_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            global_proxy.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        // Set the native context of the global proxy.
        HeapObject::set_map(
            HeapObject::map(global_proxy.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow() as *mut HeapObject,
            Self::isolate(this),
            Context::meta_map(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
        );
        // Set the global proxy of the native context. If the native context has been
        // deserialized, the global proxy is already correctly set up by the
        // deserializer. Otherwise it's undefined.
        Context::set_global_proxy_object(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            global_proxy.internal_op_deref_const_6bcd5(),
        );
        global_object
    }

    /// Hooks the given global proxy into the context in the case we do not
    /// replace the global object from the deserialized native context.
    pub unsafe fn HookUpGlobalProxy(this: *mut Self, global_proxy: DirectHandle<JSGlobalProxy>) {
        // Re-initialize the global proxy with the global proxy function from the
        // snapshot, and then set up the link to the native context.
        let global_proxy_function = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::global_proxy_function(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            Self::isolate(this),
        );
        Factory::ReinitializeJSGlobalProxy(Self::factory(this), global_proxy, global_proxy_function);
        let global_object = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSGlobalObject, JSObject>(
                NativeContext::global_object(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        JSObject::ForceSetPrototype(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSGlobalProxy>(global_proxy),
            DirectHandle_JSPrototype::new_T_669::<JSObject>(global_object),
        );
        HeapObject::set_map(
            HeapObject::map(global_proxy.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow() as *mut HeapObject,
            Self::isolate(this),
            Context::meta_map(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
        );
    }

    /// Similarly, we want to use the global that has been created by the templates
    /// passed through the API.  The global from the snapshot is detached from the
    /// other objects in the snapshot.
    pub unsafe fn HookUpGlobalObject(this: *mut Self, global_object: DirectHandle<JSGlobalObject>) {
        let global_object_from_snapshot = DirectHandle::<JSGlobalObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSGlobalObject>(
                Context::extension(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        Context::set_extension(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            global_object.internal_op_deref_const_6bcd5().base,
            UPDATE_WRITE_BARRIER,
        );
        Context::set_security_token(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            Tagged_Object::new_TaggedImpl_1_usize(global_object.internal_op_deref_const_6bcd5().base.base),
        );
        Self::TransferNamedProperties(
            this,
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global_object_from_snapshot),
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global_object),
        );
        if JSObject::HasDictionaryElements(
            internal_Cast_T_SourceLocation_520_cef79::<JSGlobalObject, JSObject>(
                global_object_from_snapshot,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow()
            .internal_op_arrow_const_e867b()
            .op_arrow(),
        ) {
            JSObject::NormalizeElements(
                Self::isolate(this),
                DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global_object),
            );
        }
        Self::TransferIndexedProperties(
            this,
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global_object_from_snapshot),
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global_object),
        );
    }
}

/// See https://tc39.es/ecma262/#sec-ordinarycreatefromconstructor for details
/// about intrinsicDefaultProto concept. In short it's about using proper
/// prototype object from constructor's realm when the constructor has
/// non-instance prototype.
pub unsafe fn InstallWithIntrinsicDefaultProto(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    context_index: i32,
) {
    let index = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(context_index), isolate);
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSFunction>(function),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_native_context_index_symbol_23346(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        DirectHandle::<Object>::new_T_669::<Smi>(index),
        NONE,
    );
    NativeContext::set(
        Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow(),
        context_index,
        Tagged_Object::new_TaggedImpl_1_usize(function.internal_op_deref_const_6bcd5().base.base),
        UPDATE_WRITE_BARRIER,
        kReleaseStore,
    );
}

/// Exposed for Wasm bootstrapping.
#[inline(never)]
pub unsafe fn InstallError(
    isolate: *mut Isolate,
    global: DirectHandle<JSObject>,
    name: DirectHandle<String_>,
    context_index: i32,
    error_constructor: Builtin,
    error_function_length: i32,
) {
    let factory = Isolate::factory(isolate);
    // Most Error objects consist of a message, a stack trace, and possibly a
    // cause. Reserve three in-object properties for these.
    let in_object_properties: i32 = 3;
    let kErrorObjectSize = JSObject::kHeaderSize.wrapping_add(in_object_properties.wrapping_mul(kTaggedSize));
    let error_fun = InstallFunction_DirectHandle_String_(
        isolate,
        global,
        name,
        instance_types::JS_ERROR_TYPE,
        kErrorObjectSize,
        in_object_properties,
        DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
            FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
        ),
        error_constructor,
        error_function_length,
        kDontAdapt,
    );
    if context_index == Context::ERROR_FUNCTION_INDEX as i32 {
        SimpleInstallFunction(
            isolate,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(error_fun),
            c"captureStackTrace".as_ptr(),
            builtin::ErrorCaptureStackTrace,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            isolate,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(error_fun),
            c"isError".as_ptr(),
            builtin::ErrorIsError,
            1,
            kAdapt,
            DONT_ENUM,
        );
    }
    InstallWithIntrinsicDefaultProto(isolate, error_fun, context_index);
    // Setup %XXXErrorPrototype%.
    let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
            JSFunction::instance_prototype(error_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_name_string_1aaa9(factory as *mut FactoryBase<Factory>),
        ),
        DirectHandle::<Object>::new_T_669::<String_>(name),
        DONT_ENUM,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_message_string_ed18c(factory as *mut FactoryBase<Factory>),
        ),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
        ),
        DONT_ENUM,
    );
    if context_index == Context::ERROR_FUNCTION_INDEX as i32 {
        let to_string_fun = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            isolate,
            prototype,
            c"toString".as_ptr(),
            builtin::ErrorPrototypeToString,
            0,
            kAdapt,
            DONT_ENUM,
        ));
        Context::set_error_to_string(
            Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            to_string_fun.internal_op_deref_const_6bcd5(),
        );
        Context::set_initial_error_prototype(
            Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            prototype.internal_op_deref_const_6bcd5(),
        );
    } else {
        let global_error = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::error_function(isolate));
        rt::check!(
            JSReceiver::SetPrototype(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSFunction>(error_fun),
                DirectHandle::<Object>::new_T_669::<JSFunction>(global_error),
                false,
                kThrowOnError
            )
            .FromMaybe(&false),
            V8_Fatal,
            c"JSReceiver::SetPrototype(isolate, error_fun, global_error, false, kThrowOnError) .FromMaybe(false)"
        );
        rt::check!(JSReceiver::SetPrototype(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(prototype), DirectHandle::<Object>::new_T_669::<JSAny>(internal_direct_handle_T_Isolate_ptr_140_5390d::<JSAny>(JSFunction::prototype(global_error.op_arrow().internal_op_arrow_const_e867b().op_arrow()), isolate)), false, kThrowOnError).FromMaybe(&false), V8_Fatal, c"JSReceiver::SetPrototype( isolate, prototype, direct_handle(global_error->prototype(), isolate), false, kThrowOnError) .FromMaybe(false)");
    }
    let initial_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        JSFunction::initial_map(error_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    Map::EnsureDescriptorSlack(isolate, initial_map, 3);
    let kJSErrorErrorStackSymbolOffset =
        Map::GetInObjectPropertyOffset(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
    let kJSErrorErrorMessageSymbolOffset =
        Map::GetInObjectPropertyOffset(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 1);
    // error_stack_symbol
    let mut d = Descriptor::DataField(
        isolate,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_error_stack_symbol_b1c15(factory as *mut FactoryBase<Factory>),
        ),
        kJSErrorErrorStackSymbolOffset,
        DONT_ENUM,
        Representation::Tagged(),
        true,
    );
    Map::AppendDescriptor(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate, &raw mut d);
    // error_message_symbol
    let mut d = Descriptor::DataField(
        isolate,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_error_message_symbol_7e9aa(factory as *mut FactoryBase<Factory>),
        ),
        kJSErrorErrorMessageSymbolOffset,
        DONT_ENUM,
        Representation::Tagged(),
        true,
    );
    Map::AppendDescriptor(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate, &raw mut d);
    // stack
    let new_pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewAccessorPair_f605e(factory as *mut FactoryBase<Factory>),
    );
    AccessorPair::set_getter(
        new_pair.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::error_stack_getter_fun_template(factory).internal_op_deref_const_a21ff().base.base,
        ),
        UPDATE_WRITE_BARRIER,
    );
    AccessorPair::set_setter(
        new_pair.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::error_stack_setter_fun_template(factory).internal_op_deref_const_a21ff().base.base,
        ),
        UPDATE_WRITE_BARRIER,
    );
    let mut d = Descriptor::AccessorConstant(
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_stack_string_9ad1f(factory as *mut FactoryBase<Factory>),
        ),
        DirectHandle::<Object>::new_T_669::<AccessorPair>(new_pair),
        DONT_ENUM,
    );
    Map::AppendDescriptor(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate, &raw mut d);
}

pub unsafe fn InitializeTemporal(isolate: *mut Isolate) -> Handle<JSObject> {
    let native_context = DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate));
    // Already initialized?
    let maybe_temporal = Handle::<HeapObject>::new_Tagged_HeapObject_Isolate_ptr(
        Context::temporal_object(native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context),
        isolate,
    );
    if IsJSObject_Tagged_HeapObject(maybe_temporal.internal_op_deref_const_34859()) {
        return internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, JSObject>(
            maybe_temporal,
            SourceLocation::CurrentIfDebug(),
        );
    }
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kTemporalObject);
    // -- T e m p o r a l
    // https://tc39.es/ecma262/#sec-temporal-objects
    let temporal = Factory::NewJSObject(
        Isolate::factory(isolate),
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
        allocation_type::kOld,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    // The initial value of the @@toStringTag property is the string value
    // *"Temporal"*.
    // https://github.com/tc39/proposal-temporal/issues/1539
    InstallToStringTag(isolate, DirectHandle::<JSObject>::internal_new_T_674_f08ef(temporal), c"Temporal".as_ptr());
    // -- N o w
    // https://tc39.es/ecma262/#sec-temporal-now-object
    let now = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
        Isolate::factory(isolate),
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
        allocation_type::kOld,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    JSObject::AddProperty(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(temporal),
        c"Now".as_ptr(),
        DirectHandle::<Object>::new_T_669::<JSObject>(now),
        DONT_ENUM,
    );
    InstallToStringTag(isolate, now, c"Temporal.Now".as_ptr());
    SimpleInstallFunction(isolate, now, c"instant".as_ptr(), builtin::TemporalNowInstant, 0, kDontAdapt, DONT_ENUM);
    SimpleInstallFunction(
        isolate,
        now,
        c"timeZoneId".as_ptr(),
        builtin::TemporalNowTimeZoneId,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        now,
        c"plainDateTimeISO".as_ptr(),
        builtin::TemporalNowPlainDateTimeISO,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        now,
        c"zonedDateTimeISO".as_ptr(),
        builtin::TemporalNowZonedDateTimeISO,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        now,
        c"plainDateISO".as_ptr(),
        builtin::TemporalNowPlainDateISO,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        now,
        c"plainTimeISO".as_ptr(),
        builtin::TemporalNowPlainTimeISO,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    // -- P l a i n D a t e
    // https://tc39.es/ecma262/#sec-temporal-plaindate-objects
    // https://tc39.es/ecma262/#sec-temporal.plaindate
    let obj_func = InstallFunction(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(temporal),
        c"PlainDate".as_ptr(),
        instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE,
        size_of::<JSTemporalPlainDate>() as i32,
        0,
        DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
            FactoryBase::<Factory>::internal_the_hole_value_53af7(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDateConstructor,
        3,
        kDontAdapt,
    );
    InstallWithIntrinsicDefaultProto(isolate, obj_func, Context::JS_TEMPORAL_PLAIN_DATE_FUNCTION_INDEX as i32);
    let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
            JSFunction::instance_prototype(obj_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    InstallToStringTag(isolate, prototype, c"Temporal.PlainDate".as_ptr());
    SimpleInstallFunction(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSFunction>(obj_func),
        c"from".as_ptr(),
        builtin::TemporalPlainDateFrom,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSFunction>(obj_func),
        c"compare".as_ptr(),
        builtin::TemporalPlainDateCompare,
        2,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_era_string_cc8dc(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalPlainDatePrototypeEra,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_eraYear_string_17ba0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDatePrototypeEraYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_calendarId_string_e47e1(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDatePrototypeCalendarId,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_year_string_1c3df(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalPlainDatePrototypeYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_month_string_0cbf7(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalPlainDatePrototypeMonth,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_monthCode_string_a8c1a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDatePrototypeMonthCode,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_day_string_54940(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalPlainDatePrototypeDay,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_dayOfWeek_string_07d4c(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDatePrototypeDayOfWeek,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_dayOfYear_string_04ba6(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDatePrototypeDayOfYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_weekOfYear_string_881ef(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDatePrototypeWeekOfYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_yearOfWeek_string_6e804(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDatePrototypeYearOfWeek,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_daysInWeek_string_db5bc(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDatePrototypeDaysInWeek,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_daysInMonth_string_de194(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDatePrototypeDaysInMonth,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_daysInYear_string_f27b9(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDatePrototypeDaysInYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_monthsInYear_string_40b41(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDatePrototypeMonthsInYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_inLeapYear_string_14f05(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDatePrototypeInLeapYear,
        kAdapt,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toPlainYearMonth".as_ptr(),
        builtin::TemporalPlainDatePrototypeToPlainYearMonth,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toPlainMonthDay".as_ptr(),
        builtin::TemporalPlainDatePrototypeToPlainMonthDay,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"add".as_ptr(),
        builtin::TemporalPlainDatePrototypeAdd,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"subtract".as_ptr(),
        builtin::TemporalPlainDatePrototypeSubtract,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"with".as_ptr(),
        builtin::TemporalPlainDatePrototypeWith,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"withCalendar".as_ptr(),
        builtin::TemporalPlainDatePrototypeWithCalendar,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"until".as_ptr(),
        builtin::TemporalPlainDatePrototypeUntil,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"since".as_ptr(),
        builtin::TemporalPlainDatePrototypeSince,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"equals".as_ptr(),
        builtin::TemporalPlainDatePrototypeEquals,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toPlainDateTime".as_ptr(),
        builtin::TemporalPlainDatePrototypeToPlainDateTime,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toZonedDateTime".as_ptr(),
        builtin::TemporalPlainDatePrototypeToZonedDateTime,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toString".as_ptr(),
        builtin::TemporalPlainDatePrototypeToString,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toLocaleString".as_ptr(),
        builtin::TemporalPlainDatePrototypeToLocaleString,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toJSON".as_ptr(),
        builtin::TemporalPlainDatePrototypeToJSON,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"valueOf".as_ptr(),
        builtin::TemporalPlainDatePrototypeValueOf,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    // -- P l a i n T i m e
    // https://tc39.es/ecma262/#sec-temporal-plaintime-objects
    // https://tc39.es/ecma262/#sec-temporal.plaintime
    let obj_func = InstallFunction(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(temporal),
        c"PlainTime".as_ptr(),
        instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE,
        size_of::<JSTemporalPlainTime>() as i32,
        0,
        DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
            FactoryBase::<Factory>::internal_the_hole_value_53af7(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainTimeConstructor,
        0,
        kDontAdapt,
    );
    InstallWithIntrinsicDefaultProto(isolate, obj_func, Context::JS_TEMPORAL_PLAIN_TIME_FUNCTION_INDEX as i32);
    let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
            JSFunction::instance_prototype(obj_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    InstallToStringTag(isolate, prototype, c"Temporal.PlainTime".as_ptr());
    SimpleInstallFunction(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSFunction>(obj_func),
        c"from".as_ptr(),
        builtin::TemporalPlainTimeFrom,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSFunction>(obj_func),
        c"compare".as_ptr(),
        builtin::TemporalPlainTimeCompare,
        2,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_hour_string_6be09(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalPlainTimePrototypeHour,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_minute_string_4bf42(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalPlainTimePrototypeMinute,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_second_string_a125c(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalPlainTimePrototypeSecond,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_millisecond_string_c8b1f(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainTimePrototypeMillisecond,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_microsecond_string_15577(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainTimePrototypeMicrosecond,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_nanosecond_string_65a72(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainTimePrototypeNanosecond,
        kAdapt,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"add".as_ptr(),
        builtin::TemporalPlainTimePrototypeAdd,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"subtract".as_ptr(),
        builtin::TemporalPlainTimePrototypeSubtract,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"with".as_ptr(),
        builtin::TemporalPlainTimePrototypeWith,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"until".as_ptr(),
        builtin::TemporalPlainTimePrototypeUntil,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"since".as_ptr(),
        builtin::TemporalPlainTimePrototypeSince,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"round".as_ptr(),
        builtin::TemporalPlainTimePrototypeRound,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"equals".as_ptr(),
        builtin::TemporalPlainTimePrototypeEquals,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toLocaleString".as_ptr(),
        builtin::TemporalPlainTimePrototypeToLocaleString,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toString".as_ptr(),
        builtin::TemporalPlainTimePrototypeToString,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toJSON".as_ptr(),
        builtin::TemporalPlainTimePrototypeToJSON,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"valueOf".as_ptr(),
        builtin::TemporalPlainTimePrototypeValueOf,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    // -- P l a i n D a t e T i m e
    // https://tc39.es/ecma262/#sec-temporal-plaindatetime-objects
    // https://tc39.es/ecma262/#sec-temporal.plaindatetime
    let obj_func = InstallFunction(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(temporal),
        c"PlainDateTime".as_ptr(),
        instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE,
        size_of::<JSTemporalPlainDateTime>() as i32,
        0,
        DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
            FactoryBase::<Factory>::internal_the_hole_value_53af7(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDateTimeConstructor,
        3,
        kDontAdapt,
    );
    InstallWithIntrinsicDefaultProto(isolate, obj_func, Context::JS_TEMPORAL_PLAIN_DATE_TIME_FUNCTION_INDEX as i32);
    let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
            JSFunction::instance_prototype(obj_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    InstallToStringTag(isolate, prototype, c"Temporal.PlainDateTime".as_ptr());
    SimpleInstallFunction(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSFunction>(obj_func),
        c"from".as_ptr(),
        builtin::TemporalPlainDateTimeFrom,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSFunction>(obj_func),
        c"compare".as_ptr(),
        builtin::TemporalPlainDateTimeCompare,
        2,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_calendarId_string_e47e1(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDateTimePrototypeCalendarId,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_era_string_cc8dc(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalPlainDateTimePrototypeEra,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_eraYear_string_17ba0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDateTimePrototypeEraYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_year_string_1c3df(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalPlainDateTimePrototypeYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_month_string_0cbf7(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalPlainDateTimePrototypeMonth,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_monthCode_string_a8c1a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDateTimePrototypeMonthCode,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_day_string_54940(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalPlainDateTimePrototypeDay,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_hour_string_6be09(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalPlainDateTimePrototypeHour,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_minute_string_4bf42(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalPlainDateTimePrototypeMinute,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_second_string_a125c(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalPlainDateTimePrototypeSecond,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_millisecond_string_c8b1f(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDateTimePrototypeMillisecond,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_microsecond_string_15577(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDateTimePrototypeMicrosecond,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_nanosecond_string_65a72(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDateTimePrototypeNanosecond,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_dayOfWeek_string_07d4c(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDateTimePrototypeDayOfWeek,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_dayOfYear_string_04ba6(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDateTimePrototypeDayOfYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_weekOfYear_string_881ef(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDateTimePrototypeWeekOfYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_yearOfWeek_string_6e804(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDateTimePrototypeYearOfWeek,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_daysInWeek_string_db5bc(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDateTimePrototypeDaysInWeek,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_daysInMonth_string_de194(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDateTimePrototypeDaysInMonth,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_daysInYear_string_f27b9(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDateTimePrototypeDaysInYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_monthsInYear_string_40b41(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDateTimePrototypeMonthsInYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_inLeapYear_string_14f05(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainDateTimePrototypeInLeapYear,
        kAdapt,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"with".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeWith,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"withCalendar".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeWithCalendar,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"withPlainTime".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeWithPlainTime,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"add".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeAdd,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"subtract".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeSubtract,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"until".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeUntil,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"since".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeSince,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"round".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeRound,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"equals".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeEquals,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toLocaleString".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeToLocaleString,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toJSON".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeToJSON,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toString".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeToString,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"valueOf".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeValueOf,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toZonedDateTime".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeToZonedDateTime,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toPlainDate".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeToPlainDate,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toPlainTime".as_ptr(),
        builtin::TemporalPlainDateTimePrototypeToPlainTime,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    // -- Z o n e d D a t e T i m e
    // https://tc39.es/ecma262/#sec-temporal-zoneddatetime-objects
    // https://tc39.es/ecma262/#sec-temporal.zoneddatetime
    let obj_func = InstallFunction(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(temporal),
        c"ZonedDateTime".as_ptr(),
        instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE,
        size_of::<JSTemporalZonedDateTime>() as i32,
        0,
        DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
            FactoryBase::<Factory>::internal_the_hole_value_53af7(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimeConstructor,
        2,
        kDontAdapt,
    );
    InstallWithIntrinsicDefaultProto(isolate, obj_func, Context::JS_TEMPORAL_ZONED_DATE_TIME_FUNCTION_INDEX as i32);
    let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
            JSFunction::instance_prototype(obj_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    InstallToStringTag(isolate, prototype, c"Temporal.ZonedDateTime".as_ptr());
    SimpleInstallFunction(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSFunction>(obj_func),
        c"from".as_ptr(),
        builtin::TemporalZonedDateTimeFrom,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSFunction>(obj_func),
        c"compare".as_ptr(),
        builtin::TemporalZonedDateTimeCompare,
        2,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_timeZoneId_string_9a211(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeTimeZoneId,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_calendarId_string_e47e1(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeCalendarId,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_era_string_cc8dc(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalZonedDateTimePrototypeEra,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_eraYear_string_17ba0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeEraYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_year_string_1c3df(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalZonedDateTimePrototypeYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_month_string_0cbf7(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalZonedDateTimePrototypeMonth,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_monthCode_string_a8c1a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeMonthCode,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_day_string_54940(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalZonedDateTimePrototypeDay,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_hour_string_6be09(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalZonedDateTimePrototypeHour,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_minute_string_4bf42(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalZonedDateTimePrototypeMinute,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_second_string_a125c(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalZonedDateTimePrototypeSecond,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_millisecond_string_c8b1f(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeMillisecond,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_microsecond_string_15577(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeMicrosecond,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_nanosecond_string_65a72(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeNanosecond,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_epochMilliseconds_string_783f6(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeEpochMilliseconds,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_epochNanoseconds_string_22206(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeEpochNanoseconds,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_dayOfWeek_string_07d4c(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeDayOfWeek,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_dayOfYear_string_04ba6(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeDayOfYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_weekOfYear_string_881ef(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeWeekOfYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_yearOfWeek_string_6e804(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeYearOfWeek,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_hoursInDay_string_29250(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeHoursInDay,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_daysInWeek_string_db5bc(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeDaysInWeek,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_daysInMonth_string_de194(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeDaysInMonth,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_daysInYear_string_f27b9(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeDaysInYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_monthsInYear_string_40b41(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeMonthsInYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_inLeapYear_string_14f05(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeInLeapYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_offsetNanoseconds_string_db35b(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalZonedDateTimePrototypeOffsetNanoseconds,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_offset_string_8084e(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalZonedDateTimePrototypeOffset,
        kAdapt,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"with".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeWith,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"withCalendar".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeWithCalendar,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"withPlainTime".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeWithPlainTime,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"withTimeZone".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeWithTimeZone,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"add".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeAdd,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"subtract".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeSubtract,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"until".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeUntil,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"since".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeSince,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"round".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeRound,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"equals".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeEquals,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toLocaleString".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeToLocaleString,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toString".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeToString,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toJSON".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeToJSON,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"valueOf".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeValueOf,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"startOfDay".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeStartOfDay,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"getTimeZoneTransition".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeGetTimeZoneTransition,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toInstant".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeToInstant,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toPlainDate".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeToPlainDate,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toPlainTime".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeToPlainTime,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toPlainDateTime".as_ptr(),
        builtin::TemporalZonedDateTimePrototypeToPlainDateTime,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    // -- D u r a t i o n
    // https://tc39.es/ecma262/#sec-temporal-duration-objects
    // https://tc39.es/ecma262/#sec-temporal.duration
    let obj_func = InstallFunction(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(temporal),
        c"Duration".as_ptr(),
        instance_types::JS_TEMPORAL_DURATION_TYPE,
        size_of::<JSTemporalDuration>() as i32,
        0,
        DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
            FactoryBase::<Factory>::internal_the_hole_value_53af7(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalDurationConstructor,
        0,
        kDontAdapt,
    );
    InstallWithIntrinsicDefaultProto(isolate, obj_func, Context::JS_TEMPORAL_DURATION_FUNCTION_INDEX as i32);
    let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
            JSFunction::instance_prototype(obj_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    InstallToStringTag(isolate, prototype, c"Temporal.Duration".as_ptr());
    SimpleInstallFunction(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSFunction>(obj_func),
        c"from".as_ptr(),
        builtin::TemporalDurationFrom,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSFunction>(obj_func),
        c"compare".as_ptr(),
        builtin::TemporalDurationCompare,
        2,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_years_string_9a6de(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalDurationPrototypeYears,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_months_string_69e10(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalDurationPrototypeMonths,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_weeks_string_f341a(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalDurationPrototypeWeeks,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_days_string_df867(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalDurationPrototypeDays,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_hours_string_be513(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalDurationPrototypeHours,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_minutes_string_76c04(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalDurationPrototypeMinutes,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_seconds_string_f6e82(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalDurationPrototypeSeconds,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_milliseconds_string_ad944(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalDurationPrototypeMilliseconds,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_microseconds_string_d94e2(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalDurationPrototypeMicroseconds,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_nanoseconds_string_a0ec9(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalDurationPrototypeNanoseconds,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_sign_string_9e086(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalDurationPrototypeSign,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_blank_string_17db2(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalDurationPrototypeBlank,
        kAdapt,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"with".as_ptr(),
        builtin::TemporalDurationPrototypeWith,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"negated".as_ptr(),
        builtin::TemporalDurationPrototypeNegated,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"abs".as_ptr(),
        builtin::TemporalDurationPrototypeAbs,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"add".as_ptr(),
        builtin::TemporalDurationPrototypeAdd,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"subtract".as_ptr(),
        builtin::TemporalDurationPrototypeSubtract,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"round".as_ptr(),
        builtin::TemporalDurationPrototypeRound,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"total".as_ptr(),
        builtin::TemporalDurationPrototypeTotal,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toLocaleString".as_ptr(),
        builtin::TemporalDurationPrototypeToLocaleString,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toString".as_ptr(),
        builtin::TemporalDurationPrototypeToString,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toJSON".as_ptr(),
        builtin::TemporalDurationPrototypeToJSON,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"valueOf".as_ptr(),
        builtin::TemporalDurationPrototypeValueOf,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    // -- I n s t a n t
    // https://tc39.es/ecma262/#sec-temporal-instant-objects
    // https://tc39.es/ecma262/#sec-temporal.instant
    let obj_func = InstallFunction(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(temporal),
        c"Instant".as_ptr(),
        instance_types::JS_TEMPORAL_INSTANT_TYPE,
        size_of::<JSTemporalInstant>() as i32,
        0,
        DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
            FactoryBase::<Factory>::internal_the_hole_value_53af7(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalInstantConstructor,
        1,
        kDontAdapt,
    );
    InstallWithIntrinsicDefaultProto(isolate, obj_func, Context::JS_TEMPORAL_INSTANT_FUNCTION_INDEX as i32);
    let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
            JSFunction::instance_prototype(obj_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    InstallToStringTag(isolate, prototype, c"Temporal.Instant".as_ptr());
    SimpleInstallFunction(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSFunction>(obj_func),
        c"from".as_ptr(),
        builtin::TemporalInstantFrom,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSFunction>(obj_func),
        c"fromEpochMilliseconds".as_ptr(),
        builtin::TemporalInstantFromEpochMilliseconds,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSFunction>(obj_func),
        c"fromEpochNanoseconds".as_ptr(),
        builtin::TemporalInstantFromEpochNanoseconds,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSFunction>(obj_func),
        c"compare".as_ptr(),
        builtin::TemporalInstantCompare,
        2,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_epochMilliseconds_string_783f6(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalInstantPrototypeEpochMilliseconds,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_epochNanoseconds_string_22206(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalInstantPrototypeEpochNanoseconds,
        kAdapt,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"add".as_ptr(),
        builtin::TemporalInstantPrototypeAdd,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"subtract".as_ptr(),
        builtin::TemporalInstantPrototypeSubtract,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"until".as_ptr(),
        builtin::TemporalInstantPrototypeUntil,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"since".as_ptr(),
        builtin::TemporalInstantPrototypeSince,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"round".as_ptr(),
        builtin::TemporalInstantPrototypeRound,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"equals".as_ptr(),
        builtin::TemporalInstantPrototypeEquals,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toLocaleString".as_ptr(),
        builtin::TemporalInstantPrototypeToLocaleString,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toString".as_ptr(),
        builtin::TemporalInstantPrototypeToString,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toJSON".as_ptr(),
        builtin::TemporalInstantPrototypeToJSON,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"valueOf".as_ptr(),
        builtin::TemporalInstantPrototypeValueOf,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toZonedDateTimeISO".as_ptr(),
        builtin::TemporalInstantPrototypeToZonedDateTimeISO,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    // -- P l a i n Y e a r M o n t h
    // https://tc39.es/ecma262/#sec-temporal-plainyearmonth-objects
    // https://tc39.es/ecma262/#sec-temporal.plainyearmonth
    let obj_func = InstallFunction(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(temporal),
        c"PlainYearMonth".as_ptr(),
        instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE,
        size_of::<JSTemporalPlainYearMonth>() as i32,
        0,
        DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
            FactoryBase::<Factory>::internal_the_hole_value_53af7(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainYearMonthConstructor,
        2,
        kDontAdapt,
    );
    InstallWithIntrinsicDefaultProto(isolate, obj_func, Context::JS_TEMPORAL_PLAIN_YEAR_MONTH_FUNCTION_INDEX as i32);
    let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
            JSFunction::instance_prototype(obj_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    InstallToStringTag(isolate, prototype, c"Temporal.PlainYearMonth".as_ptr());
    SimpleInstallFunction(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSFunction>(obj_func),
        c"from".as_ptr(),
        builtin::TemporalPlainYearMonthFrom,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSFunction>(obj_func),
        c"compare".as_ptr(),
        builtin::TemporalPlainYearMonthCompare,
        2,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_calendarId_string_e47e1(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainYearMonthPrototypeCalendarId,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_era_string_cc8dc(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalPlainYearMonthPrototypeEra,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_eraYear_string_17ba0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainYearMonthPrototypeEraYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_year_string_1c3df(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalPlainYearMonthPrototypeYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_month_string_0cbf7(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalPlainYearMonthPrototypeMonth,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_monthCode_string_a8c1a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainYearMonthPrototypeMonthCode,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_daysInYear_string_f27b9(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainYearMonthPrototypeDaysInYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_daysInMonth_string_de194(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainYearMonthPrototypeDaysInMonth,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_monthsInYear_string_40b41(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainYearMonthPrototypeMonthsInYear,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_inLeapYear_string_14f05(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainYearMonthPrototypeInLeapYear,
        kAdapt,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"with".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeWith,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"add".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeAdd,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"subtract".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeSubtract,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"until".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeUntil,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"since".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeSince,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"equals".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeEquals,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toLocaleString".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeToLocaleString,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toString".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeToString,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toJSON".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeToJSON,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"valueOf".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeValueOf,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toPlainDate".as_ptr(),
        builtin::TemporalPlainYearMonthPrototypeToPlainDate,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    // -- P l a i n M o n t h D a y
    // https://tc39.es/ecma262/#sec-temporal-plainmonthday-objects
    // https://tc39.es/ecma262/#sec-temporal.plainmonthday
    let obj_func = InstallFunction(
        isolate,
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(temporal),
        c"PlainMonthDay".as_ptr(),
        instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE,
        size_of::<JSTemporalPlainMonthDay>() as i32,
        0,
        DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
            FactoryBase::<Factory>::internal_the_hole_value_53af7(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainMonthDayConstructor,
        2,
        kDontAdapt,
    );
    InstallWithIntrinsicDefaultProto(isolate, obj_func, Context::JS_TEMPORAL_PLAIN_MONTH_DAY_FUNCTION_INDEX as i32);
    let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
            JSFunction::instance_prototype(obj_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    InstallToStringTag(isolate, prototype, c"Temporal.PlainMonthDay".as_ptr());
    SimpleInstallFunction(
        isolate,
        DirectHandle::<JSObject>::new_T_669::<JSFunction>(obj_func),
        c"from".as_ptr(),
        builtin::TemporalPlainMonthDayFrom,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_calendarId_string_e47e1(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainMonthDayPrototypeCalendarId,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_monthCode_string_a8c1a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        builtin::TemporalPlainMonthDayPrototypeMonthCode,
        kAdapt,
    );
    SimpleInstallGetter(
        isolate,
        prototype,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_day_string_54940(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        builtin::TemporalPlainMonthDayPrototypeDay,
        kAdapt,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"with".as_ptr(),
        builtin::TemporalPlainMonthDayPrototypeWith,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"equals".as_ptr(),
        builtin::TemporalPlainMonthDayPrototypeEquals,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toLocaleString".as_ptr(),
        builtin::TemporalPlainMonthDayPrototypeToLocaleString,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toString".as_ptr(),
        builtin::TemporalPlainMonthDayPrototypeToString,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toJSON".as_ptr(),
        builtin::TemporalPlainMonthDayPrototypeToJSON,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"valueOf".as_ptr(),
        builtin::TemporalPlainMonthDayPrototypeValueOf,
        0,
        kDontAdapt,
        DONT_ENUM,
    );
    SimpleInstallFunction(
        isolate,
        prototype,
        c"toPlainDate".as_ptr(),
        builtin::TemporalPlainMonthDayPrototypeToPlainDate,
        1,
        kDontAdapt,
        DONT_ENUM,
    );
    Context::set_temporal_object(
        native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
        temporal.internal_op_deref_const_a21ff().base,
    );
    temporal
}

/// The lazy Temporal accessors may be reached cross-realm, in which case the
/// current context is the caller's. Initialize Temporal in the holder's realm,
/// since the result is installed on the holder.
pub unsafe fn GetHolderNativeContext(
    info: *const PropertyCallbackInfo<Value>,
) -> internal_Tagged_c3d49<NativeContext, Tagged_HeapObject> {
    let holder = Utils::OpenDirectHandle_Object_ptr(
        Local::<crate::include::v8_object::Object>::op_deref(&PropertyCallbackInfo::<Value>::Holder::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(info)),
        false,
    );
    *optional_Tagged_NativeContext::__Cr_value_35947(&mut JSReceiver::GetCreationContext(
        holder.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    ))
}

pub unsafe fn LazyInitializeDateToTemporalInstant(
    name: Local<crate::include::v8_primitive::Name>,
    info: *const PropertyCallbackInfo<Value>,
) {
    let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info) as *mut Isolate;
    rt::local!(save, SaveAndSwitchContext);
    SaveAndSwitchContext::ctor(
        save,
        isolate,
        internal_Tagged_c3d49::<Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(
            GetHolderNativeContext(info),
        ),
    );
    let _save = rt::guard(save);
    InitializeTemporal(isolate);
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleCreateFunction(
        isolate,
        DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"toTemporalInstant".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
        )),
        builtin::DatePrototypeToTemporalInstant,
        0,
        kDontAdapt,
    ));
    ReturnValue::<Value>::Set_T::<Function>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Utils::ToLocal_DirectHandle_JSFunction(function),
    );
}

pub unsafe fn LazyInitializeDateToTemporalInstant_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    LazyInitializeDateToTemporalInstant(rt::same_bytes(p0), p1)
}

pub unsafe fn LazyInitializeGlobalThisTemporal(
    name: Local<crate::include::v8_primitive::Name>,
    info: *const PropertyCallbackInfo<Value>,
) {
    let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info) as *mut Isolate;
    rt::local!(save, SaveAndSwitchContext);
    SaveAndSwitchContext::ctor(
        save,
        isolate,
        internal_Tagged_c3d49::<Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(
            GetHolderNativeContext(info),
        ),
    );
    let _save = rt::guard(save);
    let temporal = DirectHandle::<JSObject>::internal_new_T_674_f08ef(InitializeTemporal(isolate));
    ReturnValue::<Value>::Set_T::<crate::include::v8_object::Object>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Utils::ToLocal_DirectHandle_JSObject(temporal),
    );
}

pub unsafe fn LazyInitializeGlobalThisTemporal_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    LazyInitializeGlobalThisTemporal(rt::same_bytes(p0), p1)
}

impl Bootstrapper {
    /// Triggers initialization of a lazily initialized part of the context,
    /// e.g. the Temporal object.
    pub unsafe fn InitializeLazyPartOfContext(
        this: *mut Self,
        native_context: DirectHandle<NativeContext>,
        index: Context_Field,
    ) {
        match index {
            Context::JS_TEMPORAL_DURATION_FUNCTION_INDEX
            | Context::JS_TEMPORAL_INSTANT_FUNCTION_INDEX
            | Context::JS_TEMPORAL_PLAIN_DATE_FUNCTION_INDEX
            | Context::JS_TEMPORAL_PLAIN_DATE_TIME_FUNCTION_INDEX
            | Context::JS_TEMPORAL_PLAIN_MONTH_DAY_FUNCTION_INDEX
            | Context::JS_TEMPORAL_PLAIN_TIME_FUNCTION_INDEX
            | Context::JS_TEMPORAL_PLAIN_YEAR_MONTH_FUNCTION_INDEX
            | Context::JS_TEMPORAL_TIME_ZONE_FUNCTION_INDEX
            | Context::JS_TEMPORAL_ZONED_DATE_TIME_FUNCTION_INDEX
            | Context::TEMPORAL_OBJECT_INDEX => {
                if !(*v8_flags.p()).harmony_temporal.to_bool() {
                    return;
                }
                // Switch context since bootstrapper functions install constructors
                // into current context.
                rt::local!(save, SaveAndSwitchContext);
                SaveAndSwitchContext::ctor(
                    save,
                    (*this).isolate_,
                    internal_Tagged_c3d49::<Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(
                        native_context.internal_op_deref_const_6bcd5(),
                    ),
                );
                let _save = rt::guard(save);
                // Initialize Temporal-related part of the native context. The value
                // of globalThis.Temporal remains unchanged (the user code might have
                // already replaced it with something else).
                InitializeTemporal((*this).isolate_);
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
    /// work in the snapshot case is done in HookUpGlobalObject.
    pub unsafe fn InitializeGlobal(
        this: *mut Self,
        global_object: DirectHandle<JSGlobalObject>,
        empty_function: DirectHandle<JSFunction>,
    ) {
        // --- N a t i v e   C o n t e x t ---
        // Set extension and global object.
        Context::set_extension(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            global_object.internal_op_deref_const_6bcd5().base,
            UPDATE_WRITE_BARRIER,
        );
        // Security setup: Set the security token of the native context to the global
        // object. This makes the security check between two different contexts fail
        // by default even in case of global object reinitialization.
        Context::set_security_token(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            Tagged_Object::new_TaggedImpl_1_usize(global_object.internal_op_deref_const_6bcd5().base.base),
        );
        let factory = Isolate::factory((*this).isolate_);
        // -- C o n t e x t
        let meta_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            Context::meta_map(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
            Self::isolate(this),
        );
        let mut map = Factory::NewMapWithMetaMap(
            factory,
            meta_map,
            instance_types::FUNCTION_CONTEXT_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        );
        Map::set_native_context(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::native_context(this).internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_function_context_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        map = Factory::NewMapWithMetaMap(
            factory,
            meta_map,
            instance_types::CATCH_CONTEXT_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        );
        Map::set_native_context(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::native_context(this).internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_catch_context_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        map = Factory::NewMapWithMetaMap(
            factory,
            meta_map,
            instance_types::WITH_CONTEXT_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        );
        Map::set_native_context(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::native_context(this).internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_with_context_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        map = Factory::NewMapWithMetaMap(
            factory,
            meta_map,
            instance_types::DEBUG_EVALUATE_CONTEXT_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        );
        Map::set_native_context(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::native_context(this).internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_debug_evaluate_context_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        map = Factory::NewMapWithMetaMap(
            factory,
            meta_map,
            instance_types::BLOCK_CONTEXT_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        );
        Map::set_native_context(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::native_context(this).internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_block_context_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        map = Factory::NewMapWithMetaMap(
            factory,
            meta_map,
            instance_types::MODULE_CONTEXT_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        );
        Map::set_native_context(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::native_context(this).internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_module_context_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        map = Factory::NewMapWithMetaMap(
            factory,
            meta_map,
            instance_types::AWAIT_CONTEXT_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        );
        Map::set_native_context(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::native_context(this).internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_await_context_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        map = Factory::NewMapWithMetaMap(
            factory,
            meta_map,
            instance_types::SCRIPT_CONTEXT_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        );
        Map::set_native_context(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::native_context(this).internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_script_context_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        map = Factory::NewMapWithMetaMap(
            factory,
            meta_map,
            instance_types::EVAL_CONTEXT_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        );
        Map::set_native_context(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::native_context(this).internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_eval_context_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        let script_context_table =
            DirectHandle::<ScriptContextTable>::internal_new_T_674_f08ef(Factory::NewScriptContextTable(factory));
        Context::set_script_context_table(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            script_context_table.internal_op_deref_const_6bcd5(),
        );
        Self::InstallGlobalThisBinding(this);
        // --- O b j e c t ---
        let object_name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_Object_string_c9f9a(factory as *mut FactoryBase<Factory>),
        );
        let object_function =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function((*this).isolate_));
        JSObject::AddProperty_DirectHandle_Name(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global_object),
            DirectHandle::<Name>::new_T_669::<String_>(object_name),
            DirectHandle::<Object>::new_T_669::<JSFunction>(object_function),
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"assign".as_ptr(),
            builtin::ObjectAssign,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"getOwnPropertyDescriptor".as_ptr(),
            builtin::ObjectGetOwnPropertyDescriptor,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"getOwnPropertyDescriptors".as_ptr(),
            builtin::ObjectGetOwnPropertyDescriptors,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"getOwnPropertyNames".as_ptr(),
            builtin::ObjectGetOwnPropertyNames,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"getOwnPropertySymbols".as_ptr(),
            builtin::ObjectGetOwnPropertySymbols,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"hasOwn".as_ptr(),
            builtin::ObjectHasOwn,
            2,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"is".as_ptr(),
            builtin::ObjectIs,
            2,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"preventExtensions".as_ptr(),
            builtin::ObjectPreventExtensions,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"seal".as_ptr(),
            builtin::ObjectSeal,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"create".as_ptr(),
            builtin::ObjectCreate,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"defineProperties".as_ptr(),
            builtin::ObjectDefineProperties,
            2,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"defineProperty".as_ptr(),
            builtin::ObjectDefineProperty,
            3,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"freeze".as_ptr(),
            builtin::ObjectFreeze,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"getPrototypeOf".as_ptr(),
            builtin::ObjectGetPrototypeOf,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"setPrototypeOf".as_ptr(),
            builtin::ObjectSetPrototypeOf,
            2,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"isExtensible".as_ptr(),
            builtin::ObjectIsExtensible,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"isFrozen".as_ptr(),
            builtin::ObjectIsFrozen,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"isSealed".as_ptr(),
            builtin::ObjectIsSealed,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"keys".as_ptr(),
            builtin::ObjectKeys,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"entries".as_ptr(),
            builtin::ObjectEntries,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"fromEntries".as_ptr(),
            builtin::ObjectFromEntries,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"values".as_ptr(),
            builtin::ObjectValues,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(object_function),
            c"groupBy".as_ptr(),
            builtin::ObjectGroupBy,
            2,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Isolate::initial_object_prototype((*this).isolate_)),
            c"__defineGetter__".as_ptr(),
            builtin::ObjectDefineGetter,
            2,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Isolate::initial_object_prototype((*this).isolate_)),
            c"__defineSetter__".as_ptr(),
            builtin::ObjectDefineSetter,
            2,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Isolate::initial_object_prototype((*this).isolate_)),
            c"hasOwnProperty".as_ptr(),
            builtin::ObjectPrototypeHasOwnProperty,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Isolate::initial_object_prototype((*this).isolate_)),
            c"__lookupGetter__".as_ptr(),
            builtin::ObjectLookupGetter,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Isolate::initial_object_prototype((*this).isolate_)),
            c"__lookupSetter__".as_ptr(),
            builtin::ObjectLookupSetter,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Isolate::initial_object_prototype((*this).isolate_)),
            c"isPrototypeOf".as_ptr(),
            builtin::ObjectPrototypeIsPrototypeOf,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Isolate::initial_object_prototype((*this).isolate_)),
            c"propertyIsEnumerable".as_ptr(),
            builtin::ObjectPrototypePropertyIsEnumerable,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        let object_to_string = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Isolate::initial_object_prototype((*this).isolate_)),
            c"toString".as_ptr(),
            builtin::ObjectPrototypeToString,
            0,
            kAdapt,
            DONT_ENUM,
        ));
        Context::set_object_to_string(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            object_to_string.internal_op_deref_const_6bcd5(),
        );
        let object_value_of = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Isolate::initial_object_prototype((*this).isolate_)),
            c"valueOf".as_ptr(),
            builtin::ObjectPrototypeValueOf,
            0,
            kAdapt,
            DONT_ENUM,
        ));
        Context::set_object_value_of_function(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            object_value_of.internal_op_deref_const_6bcd5(),
        );
        SimpleInstallGetterSetter_DirectHandle_Name(
            (*this).isolate_,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Isolate::initial_object_prototype((*this).isolate_)),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_proto_string_4fbf2(factory as *mut FactoryBase<Factory>),
            ),
            builtin::ObjectPrototypeGetProto,
            builtin::ObjectPrototypeSetProto,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Isolate::initial_object_prototype((*this).isolate_)),
            c"toLocaleString".as_ptr(),
            builtin::ObjectPrototypeToLocaleString,
            0,
            kAdapt,
            DONT_ENUM,
        );
        let global = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSGlobalObject>(
                NativeContext::global_object(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
            ),
            Self::isolate(this),
        );
        // --- F u n c t i o n ---
        let prototype = empty_function;
        let function_fun = InstallFunction(
            (*this).isolate_,
            global,
            c"Function".as_ptr(),
            instance_types::JS_FUNCTION_TYPE,
            JSFunctionWithPrototype::kMinSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::new_T_669::<JSFunction>(prototype),
            builtin::FunctionConstructor,
            1,
            kDontAdapt,
        );
        JSFunction::set_prototype_or_initial_map(
            function_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_351e1::<Union_JSReceiver_Map_Tuple2_TheHole, Tagged_HeapObject>::internal_new_T_674_418ab::<
                Map,
            >(Isolate::function_map((*this).isolate_).internal_op_deref_const_a21ff()),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, function_fun, Context::FUNCTION_FUNCTION_INDEX as i32);
        Context::set_function_prototype(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSFunction>(
                prototype.internal_op_deref_const_6bcd5(),
            ),
        );
        // Setup the methods on the %FunctionPrototype%.
        JSObject::AddProperty_DirectHandle_Name(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(prototype),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_constructor_string_80644(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<JSFunction>(function_fun),
            DONT_ENUM,
        );
        let function_prototype_apply = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(prototype),
            c"apply".as_ptr(),
            builtin::FunctionPrototypeApply,
            2,
            kDontAdapt,
            DONT_ENUM,
        ));
        Context::set_function_prototype_apply(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            function_prototype_apply.internal_op_deref_const_6bcd5(),
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(prototype),
            c"bind".as_ptr(),
            builtin::FastFunctionPrototypeBind,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(prototype),
            c"call".as_ptr(),
            builtin::FunctionPrototypeCall,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        let function_to_string = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(prototype),
            c"toString".as_ptr(),
            builtin::FunctionPrototypeToString,
            0,
            kDontAdapt,
            DONT_ENUM,
        ));
        Context::set_function_to_string(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            function_to_string.internal_op_deref_const_6bcd5(),
        );
        // Install the @@hasInstance function.
        let has_instance = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(InstallFunctionAtSymbol(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(prototype),
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_has_instance_symbol_7e968(factory as *mut FactoryBase<Factory>),
            ),
            c"[Symbol.hasInstance]".as_ptr(),
            builtin::FunctionPrototypeHasInstance,
            1,
            kAdapt,
            DONT_ENUM | DONT_DELETE | READ_ONLY,
        ));
        Context::set_function_has_instance(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            has_instance.internal_op_deref_const_6bcd5(),
        );
        // The .arguments and .caller getters are non-standard.
        SimpleInstallGetterSetter_DirectHandle_Name(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(prototype),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_arguments_string_77a9c(factory as *mut FactoryBase<Factory>),
            ),
            builtin::FunctionPrototypeLegacyArgumentsGetter,
            builtin::FunctionPrototypeLegacyArgumentsSetter,
        );
        SimpleInstallGetterSetter_DirectHandle_Name(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(prototype),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_caller_string_31640(factory as *mut FactoryBase<Factory>),
            ),
            builtin::FunctionPrototypeLegacyCallerGetter,
            builtin::FunctionPrototypeLegacyCallerSetter,
        );
        // Complete setting up function maps.
        Map::SetConstructor(
            Isolate::function_map((*this).isolate_).internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(function_fun.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Map::SetConstructor(
            Isolate::function_with_name_map((*this).isolate_).internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(function_fun.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Map::SetConstructor(
            Isolate::function_with_readonly_prototype_map((*this).isolate_).internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(function_fun.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Map::SetConstructor(
            Isolate::function_without_prototype_map((*this).isolate_).internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(function_fun.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Map::SetConstructor(
            Isolate::class_function_map((*this).isolate_).internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(function_fun.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        // --- A r r a y ---
        // This seems a bit hackish, but we need to make sure Array.length is 1.
        let length: i32 = 1;
        let array_function = InstallFunction(
            (*this).isolate_,
            global,
            c"Array".as_ptr(),
            instance_types::JS_ARRAY_TYPE,
            JSArray::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<JSObject>(
                Isolate::initial_object_prototype((*this).isolate_),
            ),
            builtin::ArrayConstructor,
            length,
            kDontAdapt,
        );
        let initial_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(array_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            Self::isolate(this),
        );
        // This assert protects an optimization in
        // HGraphBuilder::JSArrayBuilder::EmitMapCode()
        Map::EnsureDescriptorSlack((*this).isolate_, initial_map, 1);
        let attribs = DONT_ENUM | DONT_DELETE;
        // Add length.
        let mut d = Descriptor::AccessorConstant(
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<AccessorInfo>(Factory::array_length_accessor(factory)),
            attribs,
        );
        Map::AppendDescriptor(
            initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, array_function, Context::ARRAY_FUNCTION_INDEX as i32);
        InstallSpeciesGetter((*this).isolate_, array_function);
        // Create the initial array map for Array.prototype which is required by
        // the used ArrayConstructorStub.
        // This is repeated after properly instantiating the Array.prototype.
        InitializeJSArrayMaps(
            (*this).isolate_,
            DirectHandle::<Context>::new_T_669::<NativeContext>(Self::native_context(this)),
            initial_map,
        );
        // Set up %ArrayPrototype%.
        // The %ArrayPrototype% has TERMINAL_FAST_ELEMENTS_KIND in order to ensure
        // that constant functions stay constant after turning prototype to setup
        // mode and back.
        let proto = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArray(
            factory,
            0,
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kOld,
        ));
        JSFunction::SetPrototype((*this).isolate_, array_function, DirectHandle::<Object>::new_T_669::<JSArray>(proto));
        Context::set_initial_array_prototype(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSArray>(
                proto.internal_op_deref_const_6bcd5(),
            ),
        );
        InitializeJSArrayMaps(
            (*this).isolate_,
            DirectHandle::<Context>::new_T_669::<NativeContext>(Self::native_context(this)),
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                JSFunction::initial_map(array_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                (*this).isolate_,
            ),
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(array_function),
            c"isArray".as_ptr(),
            builtin::ArrayIsArray,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(array_function),
            c"from".as_ptr(),
            builtin::ArrayFrom,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(array_function),
            c"fromAsync".as_ptr(),
            builtin::ArrayFromAsync,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(array_function),
            c"of".as_ptr(),
            builtin::ArrayOf,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SetConstructorInstanceType((*this).isolate_, array_function, instance_types::JS_ARRAY_CONSTRUCTOR_TYPE);
        JSObject::AddProperty_DirectHandle_Name(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_constructor_string_80644(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<JSFunction>(array_function),
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"at".as_ptr(),
            builtin::ArrayPrototypeAt,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"concat".as_ptr(),
            builtin::ArrayPrototypeConcat,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"copyWithin".as_ptr(),
            builtin::ArrayPrototypeCopyWithin,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"fill".as_ptr(),
            builtin::ArrayPrototypeFill,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"find".as_ptr(),
            builtin::ArrayPrototypeFind,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"findIndex".as_ptr(),
            builtin::ArrayPrototypeFindIndex,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"findLast".as_ptr(),
            builtin::ArrayPrototypeFindLast,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"findLastIndex".as_ptr(),
            builtin::ArrayPrototypeFindLastIndex,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"lastIndexOf".as_ptr(),
            builtin::ArrayPrototypeLastIndexOf,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"pop".as_ptr(),
            builtin::ArrayPrototypePop,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"push".as_ptr(),
            builtin::ArrayPrototypePush,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"reverse".as_ptr(),
            builtin::ArrayPrototypeReverse,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"shift".as_ptr(),
            builtin::ArrayPrototypeShift,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"unshift".as_ptr(),
            builtin::ArrayPrototypeUnshift,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"slice".as_ptr(),
            builtin::ArrayPrototypeSlice,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"sort".as_ptr(),
            builtin::ArrayPrototypeSort,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"splice".as_ptr(),
            builtin::ArrayPrototypeSplice,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"includes".as_ptr(),
            builtin::ArrayIncludes,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"indexOf".as_ptr(),
            builtin::ArrayIndexOf,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"join".as_ptr(),
            builtin::ArrayPrototypeJoin,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        // Set up iterator-related properties.
        let keys = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(InstallFunctionWithBuiltinId(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"keys".as_ptr(),
            builtin::ArrayPrototypeKeys,
            0,
            kAdapt,
        ));
        Context::set_array_keys_iterator(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            keys.internal_op_deref_const_6bcd5(),
        );
        let entries = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(InstallFunctionWithBuiltinId(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"entries".as_ptr(),
            builtin::ArrayPrototypeEntries,
            0,
            kAdapt,
        ));
        Context::set_array_entries_iterator(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            entries.internal_op_deref_const_6bcd5(),
        );
        let values = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(InstallFunctionWithBuiltinId(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"values".as_ptr(),
            builtin::ArrayPrototypeValues,
            0,
            kAdapt,
        ));
        JSObject::AddProperty_DirectHandle_Name(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_iterator_symbol_b0d00(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<JSFunction>(values),
            DONT_ENUM,
        );
        Context::set_array_values_iterator(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            values.internal_op_deref_const_6bcd5(),
        );
        let for_each_fun = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"forEach".as_ptr(),
            builtin::ArrayForEach,
            1,
            kDontAdapt,
            DONT_ENUM,
        ));
        Context::set_array_for_each_iterator(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            for_each_fun.internal_op_deref_const_6bcd5(),
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"filter".as_ptr(),
            builtin::ArrayFilter,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"flat".as_ptr(),
            builtin::ArrayPrototypeFlat,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"flatMap".as_ptr(),
            builtin::ArrayPrototypeFlatMap,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"map".as_ptr(),
            builtin::ArrayMap,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"every".as_ptr(),
            builtin::ArrayEvery,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"some".as_ptr(),
            builtin::ArraySome,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"reduce".as_ptr(),
            builtin::ArrayReduce,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"reduceRight".as_ptr(),
            builtin::ArrayReduceRight,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"toReversed".as_ptr(),
            builtin::ArrayPrototypeToReversed,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"toSorted".as_ptr(),
            builtin::ArrayPrototypeToSorted,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"toSpliced".as_ptr(),
            builtin::ArrayPrototypeToSpliced,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"with".as_ptr(),
            builtin::ArrayPrototypeWith,
            2,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            c"toLocaleString".as_ptr(),
            builtin::ArrayPrototypeToLocaleString,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        let array_prototype_to_string_fun =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
                (*this).isolate_,
                DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
                c"toString".as_ptr(),
                builtin::ArrayPrototypeToString,
                0,
                kDontAdapt,
                DONT_ENUM,
            ));
        let unscopables =
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(factory));
        InstallTrueValuedProperty((*this).isolate_, unscopables, c"at".as_ptr());
        InstallTrueValuedProperty((*this).isolate_, unscopables, c"copyWithin".as_ptr());
        InstallTrueValuedProperty((*this).isolate_, unscopables, c"entries".as_ptr());
        InstallTrueValuedProperty((*this).isolate_, unscopables, c"fill".as_ptr());
        InstallTrueValuedProperty((*this).isolate_, unscopables, c"find".as_ptr());
        InstallTrueValuedProperty((*this).isolate_, unscopables, c"findIndex".as_ptr());
        InstallTrueValuedProperty((*this).isolate_, unscopables, c"findLast".as_ptr());
        InstallTrueValuedProperty((*this).isolate_, unscopables, c"findLastIndex".as_ptr());
        InstallTrueValuedProperty((*this).isolate_, unscopables, c"flat".as_ptr());
        InstallTrueValuedProperty((*this).isolate_, unscopables, c"flatMap".as_ptr());
        InstallTrueValuedProperty((*this).isolate_, unscopables, c"includes".as_ptr());
        InstallTrueValuedProperty((*this).isolate_, unscopables, c"keys".as_ptr());
        InstallTrueValuedProperty((*this).isolate_, unscopables, c"toReversed".as_ptr());
        InstallTrueValuedProperty((*this).isolate_, unscopables, c"toSorted".as_ptr());
        InstallTrueValuedProperty((*this).isolate_, unscopables, c"toSpliced".as_ptr());
        InstallTrueValuedProperty((*this).isolate_, unscopables, c"values".as_ptr());
        JSObject::MigrateSlowToFast(unscopables, 0, c"Bootstrapping".as_ptr());
        JSObject::AddProperty_DirectHandle_Name(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSArray>(proto),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_unscopables_symbol_9c9d0(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<JSObject>(unscopables),
            DONT_ENUM | READ_ONLY,
        );
        let mut map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(proto.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            (*this).isolate_,
        );
        Map::SetShouldBeFastPrototypeMap(map, true, (*this).isolate_);
        let validity_cell = internal_Cast_T_SourceLocation_520_d4b93::<internal_Union_e13b5<Smi, Cell>, Cell>(
            Map::GetOrCreatePrototypeChainValidityCell(
                map,
                Self::isolate(this),
                std::ptr::null_mut::<DirectHandle<PrototypeInfo>>(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Context::set_initial_array_prototype_validity_cell(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            validity_cell.internal_op_deref_const_a21ff(),
        );
        // --- A r r a y I t e r a t o r ---
        let iterator_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            Context::initial_iterator_prototype(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            Self::isolate(this),
        );
        let array_iterator_prototype = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function((*this).isolate_)),
            allocation_type::kOld,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::ForceSetPrototype(
            Self::isolate(this),
            array_iterator_prototype,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(iterator_prototype),
        );
        let _cmp = CmpNEImpl_usize_usize(
            HeapObject::map(
                array_iterator_prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
            )
            .base
            .base
            .ptr(),
            HeapObject::map(
                Isolate::initial_object_prototype((*this).isolate_).internal_op_arrow_const_e867b().op_arrow()
                    as *const HeapObject,
            )
            .base
            .base
            .ptr(),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"array_iterator_prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()"
        );
        Map::set_instance_type(
            HeapObject::map(
                array_iterator_prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
            )
            .op_arrow(),
            instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE,
        );
        InstallToStringTag_DirectHandle_String_(
            (*this).isolate_,
            array_iterator_prototype,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_ArrayIterator_string_21a82(factory as *mut FactoryBase<Factory>),
            ),
        );
        InstallFunctionWithBuiltinId(
            (*this).isolate_,
            array_iterator_prototype,
            c"next".as_ptr(),
            builtin::ArrayIteratorPrototypeNext,
            0,
            kAdapt,
        );
        let array_iterator_function = CreateFunction_DirectHandle_String_(
            (*this).isolate_,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_ArrayIterator_string_21a82(factory as *mut FactoryBase<Factory>),
            ),
            instance_types::JS_ARRAY_ITERATOR_TYPE,
            size_of::<JSArrayIterator>() as i32,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::new_T_669::<JSObject>(array_iterator_prototype),
            builtin::Illegal,
            0,
            kDontAdapt,
        );
        SharedFunctionInfo::set_native(
            JSFunction::shared(array_iterator_function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
            false,
        );
        Context::set_initial_array_iterator_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            JSFunction::initial_map(array_iterator_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        Context::set_initial_array_iterator_prototype(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            array_iterator_prototype.internal_op_deref_const_6bcd5(),
        );
        // --- N u m b e r ---
        let number_fun = InstallFunction(
            (*this).isolate_,
            global,
            c"Number".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            size_of::<JSPrimitiveWrapper>() as i32,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<JSObject>(
                Isolate::initial_object_prototype((*this).isolate_),
            ),
            builtin::NumberConstructor,
            1,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, number_fun, Context::NUMBER_FUNCTION_INDEX as i32);
        // Create the %NumberPrototype%
        let prototype =
            DirectHandle::<JSPrimitiveWrapper>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                JSObject,
                JSPrimitiveWrapper,
            >(
                Factory::NewJSObject(
                    factory,
                    number_fun,
                    allocation_type::kOld,
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ));
        JSPrimitiveWrapper::set_value(
            prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_Tagged_Smi_674_36c61(Smi::zero()),
            UPDATE_WRITE_BARRIER,
        );
        JSFunction::SetPrototype(
            (*this).isolate_,
            number_fun,
            DirectHandle::<Object>::new_T_669::<JSPrimitiveWrapper>(prototype),
        );
        // Install the "constructor" property on the {prototype}.
        JSObject::AddProperty_DirectHandle_Name(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_constructor_string_80644(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<JSFunction>(number_fun),
            DONT_ENUM,
        );
        // Install the Number.prototype methods.
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"toExponential".as_ptr(),
            builtin::NumberPrototypeToExponential,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"toFixed".as_ptr(),
            builtin::NumberPrototypeToFixed,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"toPrecision".as_ptr(),
            builtin::NumberPrototypeToPrecision,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"toString".as_ptr(),
            builtin::NumberPrototypeToString,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"valueOf".as_ptr(),
            builtin::NumberPrototypeValueOf,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"toLocaleString".as_ptr(),
            builtin::NumberPrototypeToLocaleString,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        // Install the Number functions.
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(number_fun),
            c"isFinite".as_ptr(),
            builtin::NumberIsFinite,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(number_fun),
            c"isInteger".as_ptr(),
            builtin::NumberIsInteger,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(number_fun),
            c"isNaN".as_ptr(),
            builtin::NumberIsNaN,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(number_fun),
            c"isSafeInteger".as_ptr(),
            builtin::NumberIsSafeInteger,
            1,
            kAdapt,
            DONT_ENUM,
        );
        // Install Number.parseFloat and Global.parseFloat.
        let parse_float_fun = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(number_fun),
            c"parseFloat".as_ptr(),
            builtin::NumberParseFloat,
            1,
            kAdapt,
            DONT_ENUM,
        ));
        JSObject::AddProperty(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global_object),
            c"parseFloat".as_ptr(),
            DirectHandle::<Object>::new_T_669::<JSFunction>(parse_float_fun),
            DONT_ENUM,
        );
        Context::set_global_parse_float_fun(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            parse_float_fun.internal_op_deref_const_6bcd5(),
        );
        // Install Number.parseInt and Global.parseInt.
        let parse_int_fun = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(number_fun),
            c"parseInt".as_ptr(),
            builtin::NumberParseInt,
            2,
            kAdapt,
            DONT_ENUM,
        ));
        JSObject::AddProperty(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global_object),
            c"parseInt".as_ptr(),
            DirectHandle::<Object>::new_T_669::<JSFunction>(parse_int_fun),
            DONT_ENUM,
        );
        Context::set_global_parse_int_fun(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            parse_int_fun.internal_op_deref_const_6bcd5(),
        );
        // Install Number constants
        let kMaxValue: f64 = f64::MAX;
        let kMinValue: f64 = 5e-324;
        let kEPS: f64 = 2.220446049250313e-16;
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(number_fun),
            c"MAX_VALUE".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                kMaxValue,
            )),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(number_fun),
            c"MIN_VALUE".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                kMinValue,
            )),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(number_fun),
            c"NaN".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
                FactoryBase::<Factory>::internal_nan_value_cf2f3(factory as *mut FactoryBase<Factory>),
            ),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(number_fun),
            c"NEGATIVE_INFINITY".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                -f64::INFINITY,
            )),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(number_fun),
            c"POSITIVE_INFINITY".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
                FactoryBase::<Factory>::internal_infinity_value_ce223(factory as *mut FactoryBase<Factory>),
            ),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(number_fun),
            c"MAX_SAFE_INTEGER".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                kMaxSafeInteger,
            )),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(number_fun),
            c"MIN_SAFE_INTEGER".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                kMinSafeInteger,
            )),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(number_fun),
            c"EPSILON".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                kEPS,
            )),
        );
        InstallConstant(
            (*this).isolate_,
            global,
            c"Infinity".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
                FactoryBase::<Factory>::internal_infinity_value_ce223(factory as *mut FactoryBase<Factory>),
            ),
        );
        InstallConstant(
            (*this).isolate_,
            global,
            c"NaN".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
                FactoryBase::<Factory>::internal_nan_value_cf2f3(factory as *mut FactoryBase<Factory>),
            ),
        );
        InstallConstant(
            (*this).isolate_,
            global,
            c"undefined".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
            ),
        );
        // --- B o o l e a n ---
        let boolean_fun = InstallFunction(
            (*this).isolate_,
            global,
            c"Boolean".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            size_of::<JSPrimitiveWrapper>() as i32,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<JSObject>(
                Isolate::initial_object_prototype((*this).isolate_),
            ),
            builtin::BooleanConstructor,
            1,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, boolean_fun, Context::BOOLEAN_FUNCTION_INDEX as i32);
        // Create the %BooleanPrototype%
        let prototype =
            DirectHandle::<JSPrimitiveWrapper>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                JSObject,
                JSPrimitiveWrapper,
            >(
                Factory::NewJSObject(
                    factory,
                    boolean_fun,
                    allocation_type::kOld,
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ));
        JSPrimitiveWrapper::set_value(
            prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_d916f::<False>(
                ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).false_value(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        JSFunction::SetPrototype(
            (*this).isolate_,
            boolean_fun,
            DirectHandle::<Object>::new_T_669::<JSPrimitiveWrapper>(prototype),
        );
        // Install the "constructor" property on the {prototype}.
        JSObject::AddProperty_DirectHandle_Name(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_constructor_string_80644(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<JSFunction>(boolean_fun),
            DONT_ENUM,
        );
        // Install the Boolean.prototype methods.
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"toString".as_ptr(),
            builtin::BooleanPrototypeToString,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"valueOf".as_ptr(),
            builtin::BooleanPrototypeValueOf,
            0,
            kAdapt,
            DONT_ENUM,
        );
        // --- S t r i n g ---
        let string_fun = InstallFunction(
            (*this).isolate_,
            global,
            c"String".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            size_of::<JSPrimitiveWrapper>() as i32,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<JSObject>(
                Isolate::initial_object_prototype((*this).isolate_),
            ),
            builtin::StringConstructor,
            1,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, string_fun, Context::STRING_FUNCTION_INDEX as i32);
        let string_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(
                Context::string_function(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                )
                .op_arrow(),
            ),
            Self::isolate(this),
        );
        Map::set_elements_kind(
            string_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            FAST_STRING_WRAPPER_ELEMENTS,
        );
        Map::EnsureDescriptorSlack((*this).isolate_, string_map, 1);
        let attribs = DONT_ENUM | DONT_DELETE | READ_ONLY;
        // Add length.
        let mut d = Descriptor::AccessorConstant(
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<AccessorInfo>(Factory::string_length_accessor(factory)),
            attribs,
        );
        Map::AppendDescriptor(
            string_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // Install the String.fromCharCode function.
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(string_fun),
            c"fromCharCode".as_ptr(),
            builtin::StringFromCharCode,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        // Install the String.fromCodePoint function.
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(string_fun),
            c"fromCodePoint".as_ptr(),
            builtin::StringFromCodePoint,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        // Install the String.raw function.
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(string_fun),
            c"raw".as_ptr(),
            builtin::StringRaw,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        // Create the %StringPrototype%
        let prototype =
            DirectHandle::<JSPrimitiveWrapper>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                JSObject,
                JSPrimitiveWrapper,
            >(
                Factory::NewJSObject(
                    factory,
                    string_fun,
                    allocation_type::kOld,
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ));
        JSPrimitiveWrapper::set_value(
            prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_d916f::<InternalizedString>(
                ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).empty_string(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        JSFunction::SetPrototype(
            (*this).isolate_,
            string_fun,
            DirectHandle::<Object>::new_T_669::<JSPrimitiveWrapper>(prototype),
        );
        Context::set_initial_string_prototype(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSPrimitiveWrapper>(
                prototype.internal_op_deref_const_6bcd5(),
            ),
        );
        // Install the "constructor" property on the {prototype}.
        JSObject::AddProperty_DirectHandle_Name(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_constructor_string_80644(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<JSFunction>(string_fun),
            DONT_ENUM,
        );
        // Install the String.prototype methods.
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"anchor".as_ptr(),
            builtin::StringPrototypeAnchor,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"at".as_ptr(),
            builtin::StringPrototypeAt,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"big".as_ptr(),
            builtin::StringPrototypeBig,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"blink".as_ptr(),
            builtin::StringPrototypeBlink,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"bold".as_ptr(),
            builtin::StringPrototypeBold,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"charAt".as_ptr(),
            builtin::StringPrototypeCharAt,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"charCodeAt".as_ptr(),
            builtin::StringPrototypeCharCodeAt,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"codePointAt".as_ptr(),
            builtin::StringPrototypeCodePointAt,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"concat".as_ptr(),
            builtin::StringPrototypeConcat,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"endsWith".as_ptr(),
            builtin::StringPrototypeEndsWith,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"fontcolor".as_ptr(),
            builtin::StringPrototypeFontcolor,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"fontsize".as_ptr(),
            builtin::StringPrototypeFontsize,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"fixed".as_ptr(),
            builtin::StringPrototypeFixed,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"includes".as_ptr(),
            builtin::StringPrototypeIncludes,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"indexOf".as_ptr(),
            builtin::StringPrototypeIndexOf,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"isWellFormed".as_ptr(),
            builtin::StringPrototypeIsWellFormed,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"italics".as_ptr(),
            builtin::StringPrototypeItalics,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"lastIndexOf".as_ptr(),
            builtin::StringPrototypeLastIndexOf,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"link".as_ptr(),
            builtin::StringPrototypeLink,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"localeCompare".as_ptr(),
            builtin::StringPrototypeLocaleCompareIntl,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"match".as_ptr(),
            builtin::StringPrototypeMatch,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"matchAll".as_ptr(),
            builtin::StringPrototypeMatchAll,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"normalize".as_ptr(),
            builtin::StringPrototypeNormalizeIntl,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"padEnd".as_ptr(),
            builtin::StringPrototypePadEnd,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"padStart".as_ptr(),
            builtin::StringPrototypePadStart,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"repeat".as_ptr(),
            builtin::StringPrototypeRepeat,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"replace".as_ptr(),
            builtin::StringPrototypeReplace,
            2,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"replaceAll".as_ptr(),
            builtin::StringPrototypeReplaceAll,
            2,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"search".as_ptr(),
            builtin::StringPrototypeSearch,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"slice".as_ptr(),
            builtin::StringPrototypeSlice,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"small".as_ptr(),
            builtin::StringPrototypeSmall,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"split".as_ptr(),
            builtin::StringPrototypeSplit,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"strike".as_ptr(),
            builtin::StringPrototypeStrike,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"sub".as_ptr(),
            builtin::StringPrototypeSub,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"substr".as_ptr(),
            builtin::StringPrototypeSubstr,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"substring".as_ptr(),
            builtin::StringPrototypeSubstring,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"sup".as_ptr(),
            builtin::StringPrototypeSup,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"startsWith".as_ptr(),
            builtin::StringPrototypeStartsWith,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"toString".as_ptr(),
            builtin::StringPrototypeToString,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"toWellFormed".as_ptr(),
            builtin::StringPrototypeToWellFormed,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"trim".as_ptr(),
            builtin::StringPrototypeTrim,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        // Install `String.prototype.trimStart` with `trimLeft` alias.
        let trim_start_fun = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"trimStart".as_ptr(),
            builtin::StringPrototypeTrimStart,
            0,
            kDontAdapt,
            DONT_ENUM,
        ));
        JSObject::AddProperty(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"trimLeft".as_ptr(),
            DirectHandle::<Object>::new_T_669::<JSFunction>(trim_start_fun),
            DONT_ENUM,
        );
        // Install `String.prototype.trimEnd` with `trimRight` alias.
        let trim_end_fun = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"trimEnd".as_ptr(),
            builtin::StringPrototypeTrimEnd,
            0,
            kDontAdapt,
            DONT_ENUM,
        ));
        JSObject::AddProperty(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"trimRight".as_ptr(),
            DirectHandle::<Object>::new_T_669::<JSFunction>(trim_end_fun),
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"toLocaleLowerCase".as_ptr(),
            builtin::StringPrototypeToLocaleLowerCase,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"toLocaleUpperCase".as_ptr(),
            builtin::StringPrototypeToLocaleUpperCase,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"toLowerCase".as_ptr(),
            builtin::StringPrototypeToLowerCaseIntl,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"toUpperCase".as_ptr(),
            builtin::StringPrototypeToUpperCaseIntl,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            c"valueOf".as_ptr(),
            builtin::StringPrototypeValueOf,
            0,
            kAdapt,
            DONT_ENUM,
        );
        InstallFunctionAtSymbol(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSPrimitiveWrapper>(prototype),
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_iterator_symbol_b0d00(
                factory as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.iterator]".as_ptr(),
            builtin::StringPrototypeIterator,
            0,
            kAdapt,
            DONT_ENUM,
        );
        // --- S t r i n g I t e r a t o r ---
        let iterator_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            Context::initial_iterator_prototype(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            Self::isolate(this),
        );
        let string_iterator_prototype = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function((*this).isolate_)),
            allocation_type::kOld,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::ForceSetPrototype(
            Self::isolate(this),
            string_iterator_prototype,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(iterator_prototype),
        );
        let _cmp = CmpNEImpl_usize_usize(
            HeapObject::map(
                string_iterator_prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
            )
            .base
            .base
            .ptr(),
            HeapObject::map(
                Isolate::initial_object_prototype((*this).isolate_).internal_op_arrow_const_e867b().op_arrow()
                    as *const HeapObject,
            )
            .base
            .base
            .ptr(),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"string_iterator_prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()"
        );
        Map::set_instance_type(
            HeapObject::map(
                string_iterator_prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
            )
            .op_arrow(),
            instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE,
        );
        InstallToStringTag((*this).isolate_, string_iterator_prototype, c"String Iterator".as_ptr());
        InstallFunctionWithBuiltinId(
            (*this).isolate_,
            string_iterator_prototype,
            c"next".as_ptr(),
            builtin::StringIteratorPrototypeNext,
            0,
            kAdapt,
        );
        let string_iterator_function = CreateFunction_DirectHandle_String_(
            (*this).isolate_,
            DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"StringIterator".as_ptr(),
                    __size_: 14,
                    _of: std::marker::PhantomData,
                },
            )),
            instance_types::JS_STRING_ITERATOR_TYPE,
            size_of::<JSStringIterator>() as i32,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::new_T_669::<JSObject>(string_iterator_prototype),
            builtin::Illegal,
            0,
            kDontAdapt,
        );
        SharedFunctionInfo::set_native(
            JSFunction::shared(string_iterator_function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
            false,
        );
        Context::set_initial_string_iterator_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            JSFunction::initial_map(string_iterator_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        Context::set_initial_string_iterator_prototype(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            string_iterator_prototype.internal_op_deref_const_6bcd5(),
        );
        // --- S y m b o l ---
        let symbol_fun = InstallFunction(
            (*this).isolate_,
            global,
            c"Symbol".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            size_of::<JSPrimitiveWrapper>() as i32,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::SymbolConstructor,
            0,
            kDontAdapt,
        );
        Context::set_symbol_function(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            symbol_fun.internal_op_deref_const_6bcd5(),
        );
        // Install the Symbol.for and Symbol.keyFor functions.
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(symbol_fun),
            c"for".as_ptr(),
            builtin::SymbolFor,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(symbol_fun),
            c"keyFor".as_ptr(),
            builtin::SymbolKeyFor,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        // Install well-known symbols.
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(symbol_fun),
            c"asyncIterator".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_async_iterator_symbol_2dd71(factory as *mut FactoryBase<Factory>),
            ),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(symbol_fun),
            c"hasInstance".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_has_instance_symbol_7e968(factory as *mut FactoryBase<Factory>),
            ),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(symbol_fun),
            c"isConcatSpreadable".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_is_concat_spreadable_symbol_0148b(
                    factory as *mut FactoryBase<Factory>,
                ),
            ),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(symbol_fun),
            c"iterator".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_iterator_symbol_b0d00(factory as *mut FactoryBase<Factory>),
            ),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(symbol_fun),
            c"match".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_match_symbol_2f430(factory as *mut FactoryBase<Factory>),
            ),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(symbol_fun),
            c"matchAll".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_match_all_symbol_56dbd(factory as *mut FactoryBase<Factory>),
            ),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(symbol_fun),
            c"replace".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_replace_symbol_86ad2(factory as *mut FactoryBase<Factory>),
            ),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(symbol_fun),
            c"search".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_search_symbol_1cf57(factory as *mut FactoryBase<Factory>),
            ),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(symbol_fun),
            c"species".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_species_symbol_4b425(factory as *mut FactoryBase<Factory>),
            ),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(symbol_fun),
            c"split".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_split_symbol_ba870(factory as *mut FactoryBase<Factory>),
            ),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(symbol_fun),
            c"toPrimitive".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_to_primitive_symbol_d6d95(factory as *mut FactoryBase<Factory>),
            ),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(symbol_fun),
            c"toStringTag".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_to_string_tag_symbol_4730a(factory as *mut FactoryBase<Factory>),
            ),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(symbol_fun),
            c"unscopables".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_unscopables_symbol_9c9d0(factory as *mut FactoryBase<Factory>),
            ),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(symbol_fun),
            c"dispose".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_dispose_symbol_1d9dd(factory as *mut FactoryBase<Factory>),
            ),
        );
        InstallConstant(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(symbol_fun),
            c"asyncDispose".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_async_dispose_symbol_1c5c8(factory as *mut FactoryBase<Factory>),
            ),
        );
        // Setup %SymbolPrototype%.
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(symbol_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        InstallToStringTag((*this).isolate_, prototype, c"Symbol".as_ptr());
        // Install the Symbol.prototype methods.
        InstallFunctionWithBuiltinId(
            (*this).isolate_,
            prototype,
            c"toString".as_ptr(),
            builtin::SymbolPrototypeToString,
            0,
            kAdapt,
        );
        InstallFunctionWithBuiltinId(
            (*this).isolate_,
            prototype,
            c"valueOf".as_ptr(),
            builtin::SymbolPrototypeValueOf,
            0,
            kAdapt,
        );
        // Install the Symbol.prototype.description getter.
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"description".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
            )),
            builtin::SymbolPrototypeDescriptionGetter,
            kAdapt,
        );
        // Install the @@toPrimitive function.
        InstallFunctionAtSymbol(
            (*this).isolate_,
            prototype,
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_to_primitive_symbol_d6d95(factory as *mut FactoryBase<Factory>),
            ),
            c"[Symbol.toPrimitive]".as_ptr(),
            builtin::SymbolPrototypeToPrimitive,
            1,
            kAdapt,
            DONT_ENUM | READ_ONLY,
        );
        // --- D a t e ---
        let date_fun = InstallFunction(
            (*this).isolate_,
            global,
            c"Date".as_ptr(),
            instance_types::JS_DATE_TYPE,
            size_of::<JSDate>() as i32,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::DateConstructor,
            7,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, date_fun, Context::DATE_FUNCTION_INDEX as i32);
        // Install the Date.now, Date.parse and Date.UTC functions.
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(date_fun),
            c"now".as_ptr(),
            builtin::DateNow,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(date_fun),
            c"parse".as_ptr(),
            builtin::DateParse,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(date_fun),
            c"UTC".as_ptr(),
            builtin::DateUTC,
            7,
            kDontAdapt,
            DONT_ENUM,
        );
        // Setup %DatePrototype%.
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(date_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        // Install the Date.prototype methods.
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"toString".as_ptr(),
            builtin::DatePrototypeToString,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"toDateString".as_ptr(),
            builtin::DatePrototypeToDateString,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"toTimeString".as_ptr(),
            builtin::DatePrototypeToTimeString,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"toISOString".as_ptr(),
            builtin::DatePrototypeToISOString,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        let to_utc_string = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"toUTCString".as_ptr(),
            builtin::DatePrototypeToUTCString,
            0,
            kDontAdapt,
            DONT_ENUM,
        ));
        JSObject::AddProperty(
            (*this).isolate_,
            prototype,
            c"toGMTString".as_ptr(),
            DirectHandle::<Object>::new_T_669::<JSFunction>(to_utc_string),
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getDate".as_ptr(),
            builtin::DatePrototypeGetDate,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setDate".as_ptr(),
            builtin::DatePrototypeSetDate,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getDay".as_ptr(),
            builtin::DatePrototypeGetDay,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getFullYear".as_ptr(),
            builtin::DatePrototypeGetFullYear,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setFullYear".as_ptr(),
            builtin::DatePrototypeSetFullYear,
            3,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getHours".as_ptr(),
            builtin::DatePrototypeGetHours,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setHours".as_ptr(),
            builtin::DatePrototypeSetHours,
            4,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getMilliseconds".as_ptr(),
            builtin::DatePrototypeGetMilliseconds,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setMilliseconds".as_ptr(),
            builtin::DatePrototypeSetMilliseconds,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getMinutes".as_ptr(),
            builtin::DatePrototypeGetMinutes,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setMinutes".as_ptr(),
            builtin::DatePrototypeSetMinutes,
            3,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getMonth".as_ptr(),
            builtin::DatePrototypeGetMonth,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setMonth".as_ptr(),
            builtin::DatePrototypeSetMonth,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getSeconds".as_ptr(),
            builtin::DatePrototypeGetSeconds,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setSeconds".as_ptr(),
            builtin::DatePrototypeSetSeconds,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getTime".as_ptr(),
            builtin::DatePrototypeGetTime,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setTime".as_ptr(),
            builtin::DatePrototypeSetTime,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getTimezoneOffset".as_ptr(),
            builtin::DatePrototypeGetTimezoneOffset,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getUTCDate".as_ptr(),
            builtin::DatePrototypeGetUTCDate,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setUTCDate".as_ptr(),
            builtin::DatePrototypeSetUTCDate,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getUTCDay".as_ptr(),
            builtin::DatePrototypeGetUTCDay,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getUTCFullYear".as_ptr(),
            builtin::DatePrototypeGetUTCFullYear,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setUTCFullYear".as_ptr(),
            builtin::DatePrototypeSetUTCFullYear,
            3,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getUTCHours".as_ptr(),
            builtin::DatePrototypeGetUTCHours,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setUTCHours".as_ptr(),
            builtin::DatePrototypeSetUTCHours,
            4,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getUTCMilliseconds".as_ptr(),
            builtin::DatePrototypeGetUTCMilliseconds,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setUTCMilliseconds".as_ptr(),
            builtin::DatePrototypeSetUTCMilliseconds,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getUTCMinutes".as_ptr(),
            builtin::DatePrototypeGetUTCMinutes,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setUTCMinutes".as_ptr(),
            builtin::DatePrototypeSetUTCMinutes,
            3,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getUTCMonth".as_ptr(),
            builtin::DatePrototypeGetUTCMonth,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setUTCMonth".as_ptr(),
            builtin::DatePrototypeSetUTCMonth,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getUTCSeconds".as_ptr(),
            builtin::DatePrototypeGetUTCSeconds,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setUTCSeconds".as_ptr(),
            builtin::DatePrototypeSetUTCSeconds,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"valueOf".as_ptr(),
            builtin::DatePrototypeValueOf,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getYear".as_ptr(),
            builtin::DatePrototypeGetYear,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setYear".as_ptr(),
            builtin::DatePrototypeSetYear,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"toJSON".as_ptr(),
            builtin::DatePrototypeToJson,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"toLocaleString".as_ptr(),
            builtin::DatePrototypeToLocaleString,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"toLocaleDateString".as_ptr(),
            builtin::DatePrototypeToLocaleDateString,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"toLocaleTimeString".as_ptr(),
            builtin::DatePrototypeToLocaleTimeString,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        // Install the @@toPrimitive function.
        InstallFunctionAtSymbol(
            (*this).isolate_,
            prototype,
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_to_primitive_symbol_d6d95(factory as *mut FactoryBase<Factory>),
            ),
            c"[Symbol.toPrimitive]".as_ptr(),
            builtin::DatePrototypeToPrimitive,
            1,
            kAdapt,
            DONT_ENUM | READ_ONLY,
        );
        // -- P r o m i s e
        let promise_fun = InstallFunction(
            (*this).isolate_,
            global,
            c"Promise".as_ptr(),
            instance_types::JS_PROMISE_TYPE,
            (size_of::<JSPromise>() + (Promise::kEmbedderFieldCount * kEmbedderDataSlotSize) as usize) as i32,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::PromiseConstructor,
            1,
            kAdapt,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, promise_fun, Context::PROMISE_FUNCTION_INDEX as i32);
        InstallSpeciesGetter((*this).isolate_, promise_fun);
        let promise_all = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(InstallFunctionWithBuiltinId(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(promise_fun),
            c"all".as_ptr(),
            builtin::PromiseAll,
            1,
            kAdapt,
        ));
        Context::set_promise_all(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            promise_all.internal_op_deref_const_6bcd5(),
        );
        let promise_all_settled = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(InstallFunctionWithBuiltinId(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(promise_fun),
            c"allSettled".as_ptr(),
            builtin::PromiseAllSettled,
            1,
            kAdapt,
        ));
        Context::set_promise_all_settled(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            promise_all_settled.internal_op_deref_const_6bcd5(),
        );
        let promise_any = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(InstallFunctionWithBuiltinId(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(promise_fun),
            c"any".as_ptr(),
            builtin::PromiseAny,
            1,
            kAdapt,
        ));
        Context::set_promise_any(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            promise_any.internal_op_deref_const_6bcd5(),
        );
        InstallFunctionWithBuiltinId(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(promise_fun),
            c"race".as_ptr(),
            builtin::PromiseRace,
            1,
            kAdapt,
        );
        let promise_resolve = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(InstallFunctionWithBuiltinId(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(promise_fun),
            c"resolve".as_ptr(),
            builtin::PromiseResolveTrampoline,
            1,
            kAdapt,
        ));
        Context::set_promise_resolve(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            promise_resolve.internal_op_deref_const_6bcd5(),
        );
        InstallFunctionWithBuiltinId(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(promise_fun),
            c"reject".as_ptr(),
            builtin::PromiseReject,
            1,
            kAdapt,
        );
        let fields = array_DirectHandle_Name_3 {
            __elems_: [
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_promise_string_96aea(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_resolve_string_31170(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_reject_string_e55ae(factory as *mut FactoryBase<Factory>),
                ),
            ],
        };
        let result_map = CreateLiteralObjectMapFromCache::<3, 3>((*this).isolate_, &raw const fields);
        Context::set_promise_withresolvers_result_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            result_map.internal_op_deref_const_6bcd5(),
        );
        InstallFunctionWithBuiltinId(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(promise_fun),
            c"withResolvers".as_ptr(),
            builtin::PromiseWithResolvers,
            0,
            kAdapt,
        );
        InstallFunctionWithBuiltinId(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(promise_fun),
            c"try".as_ptr(),
            builtin::PromiseTry,
            1,
            kDontAdapt,
        );
        SetConstructorInstanceType((*this).isolate_, promise_fun, instance_types::JS_PROMISE_CONSTRUCTOR_TYPE);
        // Setup %PromisePrototype%.
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(promise_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        Context::set_promise_prototype(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            prototype.internal_op_deref_const_6bcd5(),
        );
        InstallToStringTag_DirectHandle_String_(
            (*this).isolate_,
            prototype,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_Promise_string_1bab7(factory as *mut FactoryBase<Factory>),
            ),
        );
        let promise_then = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(InstallFunctionWithBuiltinId(
            (*this).isolate_,
            prototype,
            c"then".as_ptr(),
            builtin::PromisePrototypeThen,
            2,
            kAdapt,
        ));
        Context::set_promise_then(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            promise_then.internal_op_deref_const_6bcd5(),
        );
        let perform_promise_then = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleCreateFunction(
            (*this).isolate_,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
            ),
            builtin::PerformPromiseThenFunction,
            3,
            kAdapt,
        ));
        Context::set_perform_promise_then(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            perform_promise_then.internal_op_deref_const_6bcd5(),
        );
        InstallFunctionWithBuiltinId(
            (*this).isolate_,
            prototype,
            c"catch".as_ptr(),
            builtin::PromisePrototypeCatch,
            1,
            kAdapt,
        );
        InstallFunctionWithBuiltinId(
            (*this).isolate_,
            prototype,
            c"finally".as_ptr(),
            builtin::PromisePrototypeFinally,
            1,
            kAdapt,
        );
        let prototype_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            Self::isolate(this),
        );
        Map::SetShouldBeFastPrototypeMap(prototype_map, true, (*this).isolate_);
        let _cmp = CmpNEImpl_usize_usize(
            HeapObject::map(prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .base
                .base
                .ptr(),
            HeapObject::map(
                Isolate::initial_object_prototype((*this).isolate_).internal_op_arrow_const_e867b().op_arrow()
                    as *const HeapObject,
            )
            .base
            .base
            .ptr(),
        );
        rt::check!(_cmp, V8_Fatal, c"prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()");
        Map::set_instance_type(
            HeapObject::map(prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
            instance_types::JS_PROMISE_PROTOTYPE_TYPE,
        );
        // -- R e g E x p
        // Builtin functions for RegExp.prototype.
        let regexp_fun = InstallFunction(
            (*this).isolate_,
            global,
            c"RegExp".as_ptr(),
            instance_types::JS_REG_EXP_TYPE,
            JSRegExp::kHeaderSize + JSRegExp::kInObjectFieldCount * kTaggedSize,
            JSRegExp::kInObjectFieldCount,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::RegExpConstructor,
            2,
            kAdapt,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, regexp_fun, Context::REGEXP_FUNCTION_INDEX as i32);
        // Setup %RegExpPrototype%.
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(regexp_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        Context::set_regexp_prototype(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            prototype.internal_op_deref_const_6bcd5(),
        );
        let fun = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"exec".as_ptr(),
            builtin::RegExpPrototypeExec,
            1,
            kAdapt,
            DONT_ENUM,
        ));
        Context::set_regexp_exec_function(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            fun.internal_op_deref_const_6bcd5(),
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_dotAll_string_85696(factory as *mut FactoryBase<Factory>),
            ),
            builtin::RegExpPrototypeDotAllGetter,
            kAdapt,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_flags_string_815e3(factory as *mut FactoryBase<Factory>),
            ),
            builtin::RegExpPrototypeFlagsGetter,
            kAdapt,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_global_string_f544e(factory as *mut FactoryBase<Factory>),
            ),
            builtin::RegExpPrototypeGlobalGetter,
            kAdapt,
        );
        SimpleInstallGetter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_hasIndices_string_d623f(factory as *mut FactoryBase<Factory>),
            ),
            builtin::RegExpPrototypeHasIndicesGetter,
            kAdapt,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_ignoreCase_string_0165e(factory as *mut FactoryBase<Factory>),
            ),
            builtin::RegExpPrototypeIgnoreCaseGetter,
            kAdapt,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_multiline_string_0be1e(factory as *mut FactoryBase<Factory>),
            ),
            builtin::RegExpPrototypeMultilineGetter,
            kAdapt,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_source_string_897fb(factory as *mut FactoryBase<Factory>),
            ),
            builtin::RegExpPrototypeSourceGetter,
            kAdapt,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_sticky_string_b1c0e(factory as *mut FactoryBase<Factory>),
            ),
            builtin::RegExpPrototypeStickyGetter,
            kAdapt,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_unicode_string_5a446(factory as *mut FactoryBase<Factory>),
            ),
            builtin::RegExpPrototypeUnicodeGetter,
            kAdapt,
        );
        SimpleInstallGetter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_unicodeSets_string_3034d(factory as *mut FactoryBase<Factory>),
            ),
            builtin::RegExpPrototypeUnicodeSetsGetter,
            kAdapt,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"compile".as_ptr(),
            builtin::RegExpPrototypeCompile,
            2,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"toString".as_ptr(),
            builtin::RegExpPrototypeToString,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"test".as_ptr(),
            builtin::RegExpPrototypeTest,
            1,
            kAdapt,
            DONT_ENUM,
        );
        let fun = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(InstallFunctionAtSymbol(
            (*this).isolate_,
            prototype,
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_match_symbol_2f430(
                factory as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.match]".as_ptr(),
            builtin::RegExpPrototypeMatch,
            1,
            kAdapt,
            DONT_ENUM,
        ));
        Context::set_regexp_match_function(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            fun.internal_op_deref_const_6bcd5(),
        );
        let fun = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(InstallFunctionAtSymbol(
            (*this).isolate_,
            prototype,
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_match_all_symbol_56dbd(
                factory as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.matchAll]".as_ptr(),
            builtin::RegExpPrototypeMatchAll,
            1,
            kAdapt,
            DONT_ENUM,
        ));
        Context::set_regexp_match_all_function(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            fun.internal_op_deref_const_6bcd5(),
        );
        let fun = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(InstallFunctionAtSymbol(
            (*this).isolate_,
            prototype,
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_replace_symbol_86ad2(
                factory as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.replace]".as_ptr(),
            builtin::RegExpPrototypeReplace,
            2,
            kDontAdapt,
            DONT_ENUM,
        ));
        Context::set_regexp_replace_function(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            fun.internal_op_deref_const_6bcd5(),
        );
        let fun = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(InstallFunctionAtSymbol(
            (*this).isolate_,
            prototype,
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_search_symbol_1cf57(
                factory as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.search]".as_ptr(),
            builtin::RegExpPrototypeSearch,
            1,
            kAdapt,
            DONT_ENUM,
        ));
        Context::set_regexp_search_function(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            fun.internal_op_deref_const_6bcd5(),
        );
        let fun = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(InstallFunctionAtSymbol(
            (*this).isolate_,
            prototype,
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_split_symbol_ba870(
                factory as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.split]".as_ptr(),
            builtin::RegExpPrototypeSplit,
            2,
            kDontAdapt,
            DONT_ENUM,
        ));
        Context::set_regexp_split_function(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            fun.internal_op_deref_const_6bcd5(),
        );
        let prototype_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            Self::isolate(this),
        );
        Map::SetShouldBeFastPrototypeMap(prototype_map, true, (*this).isolate_);
        let _cmp = CmpNEImpl_usize_usize(
            prototype_map.internal_op_deref_const_6bcd5().base.base.ptr(),
            HeapObject::map(
                Isolate::initial_object_prototype((*this).isolate_).internal_op_arrow_const_e867b().op_arrow()
                    as *const HeapObject,
            )
            .base
            .base
            .ptr(),
        );
        rt::check!(_cmp, V8_Fatal, c"(*prototype_map).ptr() != isolate_->initial_object_prototype()->map().ptr()");
        Map::set_instance_type(
            prototype_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            instance_types::JS_REG_EXP_PROTOTYPE_TYPE,
        );
        // Store the initial RegExp.prototype map. This is used in fast-path
        // checks. Do not alter the prototype after this point.
        Context::set_regexp_prototype_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            prototype_map.internal_op_deref_const_6bcd5(),
        );
        // RegExp getters and setters.

        InstallSpeciesGetter((*this).isolate_, regexp_fun);
        // Static properties set by a successful match.

        SimpleInstallGetterSetter_DirectHandle_Name(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(regexp_fun),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_input_string_e9aa9(factory as *mut FactoryBase<Factory>),
            ),
            builtin::RegExpInputGetter,
            builtin::RegExpInputSetter,
        );
        SimpleInstallGetterSetter(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(regexp_fun),
            c"$_".as_ptr(),
            builtin::RegExpInputGetter,
            builtin::RegExpInputSetter,
        );
        SimpleInstallGetterSetter(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(regexp_fun),
            c"lastMatch".as_ptr(),
            builtin::RegExpLastMatchGetter,
            builtin::EmptyFunction1,
        );
        SimpleInstallGetterSetter(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(regexp_fun),
            c"$&".as_ptr(),
            builtin::RegExpLastMatchGetter,
            builtin::EmptyFunction1,
        );
        SimpleInstallGetterSetter(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(regexp_fun),
            c"lastParen".as_ptr(),
            builtin::RegExpLastParenGetter,
            builtin::EmptyFunction1,
        );
        SimpleInstallGetterSetter(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(regexp_fun),
            c"$+".as_ptr(),
            builtin::RegExpLastParenGetter,
            builtin::EmptyFunction1,
        );
        SimpleInstallGetterSetter(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(regexp_fun),
            c"leftContext".as_ptr(),
            builtin::RegExpLeftContextGetter,
            builtin::EmptyFunction1,
        );
        SimpleInstallGetterSetter(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(regexp_fun),
            c"$`".as_ptr(),
            builtin::RegExpLeftContextGetter,
            builtin::EmptyFunction1,
        );
        SimpleInstallGetterSetter(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(regexp_fun),
            c"rightContext".as_ptr(),
            builtin::RegExpRightContextGetter,
            builtin::EmptyFunction1,
        );
        SimpleInstallGetterSetter(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(regexp_fun),
            c"$'".as_ptr(),
            builtin::RegExpRightContextGetter,
            builtin::EmptyFunction1,
        );
        SimpleInstallGetterSetter(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(regexp_fun),
            c"$1".as_ptr(),
            builtin::RegExpCapture1Getter,
            builtin::EmptyFunction1,
        );
        SimpleInstallGetterSetter(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(regexp_fun),
            c"$2".as_ptr(),
            builtin::RegExpCapture2Getter,
            builtin::EmptyFunction1,
        );
        SimpleInstallGetterSetter(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(regexp_fun),
            c"$3".as_ptr(),
            builtin::RegExpCapture3Getter,
            builtin::EmptyFunction1,
        );
        SimpleInstallGetterSetter(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(regexp_fun),
            c"$4".as_ptr(),
            builtin::RegExpCapture4Getter,
            builtin::EmptyFunction1,
        );
        SimpleInstallGetterSetter(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(regexp_fun),
            c"$5".as_ptr(),
            builtin::RegExpCapture5Getter,
            builtin::EmptyFunction1,
        );
        SimpleInstallGetterSetter(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(regexp_fun),
            c"$6".as_ptr(),
            builtin::RegExpCapture6Getter,
            builtin::EmptyFunction1,
        );
        SimpleInstallGetterSetter(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(regexp_fun),
            c"$7".as_ptr(),
            builtin::RegExpCapture7Getter,
            builtin::EmptyFunction1,
        );
        SimpleInstallGetterSetter(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(regexp_fun),
            c"$8".as_ptr(),
            builtin::RegExpCapture8Getter,
            builtin::EmptyFunction1,
        );
        SimpleInstallGetterSetter(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(regexp_fun),
            c"$9".as_ptr(),
            builtin::RegExpCapture9Getter,
            builtin::EmptyFunction1,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(regexp_fun),
            c"escape".as_ptr(),
            builtin::RegExpEscape,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SetConstructorInstanceType((*this).isolate_, regexp_fun, instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE);
        let initial_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(regexp_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            Self::isolate(this),
        );
        Map::EnsureDescriptorSlack((*this).isolate_, initial_map, 1);
        // ECMA-262, section 15.10.7.5.
        let writable = DONT_ENUM | DONT_DELETE;
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_lastIndex_string_c2485(factory as *mut FactoryBase<Factory>),
            ),
            JSRegExp::kLastIndexOffset,
            writable,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // Create the last match info.
        let last_match_info =
            RegExpMatchInfo::New(Self::isolate(this), RegExpMatchInfo::kMinCapacity as i32, allocation_type::kYoung);
        Context::set_regexp_last_match_info(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            last_match_info.internal_op_deref_const_6bcd5(),
        );
        // --- R e g E x p S t r i n g  I t e r a t o r ---
        let iterator_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            Context::initial_iterator_prototype(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            Self::isolate(this),
        );
        let regexp_string_iterator_prototype =
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
                factory,
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(Self::isolate(this))),
                allocation_type::kOld,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
        JSObject::ForceSetPrototype(
            Self::isolate(this),
            regexp_string_iterator_prototype,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(iterator_prototype),
        );
        InstallToStringTag(Self::isolate(this), regexp_string_iterator_prototype, c"RegExp String Iterator".as_ptr());
        SimpleInstallFunction(
            Self::isolate(this),
            regexp_string_iterator_prototype,
            c"next".as_ptr(),
            builtin::RegExpStringIteratorPrototypeNext,
            0,
            kAdapt,
            DONT_ENUM,
        );
        let regexp_string_iterator_function = CreateFunction(
            Self::isolate(this),
            c"RegExpStringIterator".as_ptr(),
            instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE,
            size_of::<JSRegExpStringIterator>() as i32,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::new_T_669::<JSObject>(regexp_string_iterator_prototype),
            builtin::Illegal,
            0,
            kDontAdapt,
        );
        SharedFunctionInfo::set_native(
            JSFunction::shared(regexp_string_iterator_function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
            false,
        );
        Context::set_initial_regexp_string_iterator_prototype_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            JSFunction::initial_map(
                regexp_string_iterator_function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
        );
        // -- E r r o r
        InstallError(
            (*this).isolate_,
            global,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_Error_string_3405c(factory as *mut FactoryBase<Factory>),
            ),
            Context::ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- A g g r e g a t e E r r o r
        InstallError(
            (*this).isolate_,
            global,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_AggregateError_string_54716(factory as *mut FactoryBase<Factory>),
            ),
            Context::AGGREGATE_ERROR_FUNCTION_INDEX as i32,
            builtin::AggregateErrorConstructor,
            2,
        );
        // -- E v a l E r r o r
        InstallError(
            (*this).isolate_,
            global,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_EvalError_string_ee36f(factory as *mut FactoryBase<Factory>),
            ),
            Context::EVAL_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- R a n g e E r r o r
        InstallError(
            (*this).isolate_,
            global,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_RangeError_string_2f8dd(factory as *mut FactoryBase<Factory>),
            ),
            Context::RANGE_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- R e f e r e n c e E r r o r
        InstallError(
            (*this).isolate_,
            global,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_ReferenceError_string_c4f8b(factory as *mut FactoryBase<Factory>),
            ),
            Context::REFERENCE_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- S y n t a x E r r o r
        InstallError(
            (*this).isolate_,
            global,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_SyntaxError_string_16524(factory as *mut FactoryBase<Factory>),
            ),
            Context::SYNTAX_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- T y p e E r r o r
        InstallError(
            (*this).isolate_,
            global,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_TypeError_string_1767c(factory as *mut FactoryBase<Factory>),
            ),
            Context::TYPE_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- U R I E r r o r
        InstallError(
            (*this).isolate_,
            global,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_URIError_string_572fc(factory as *mut FactoryBase<Factory>),
            ),
            Context::URI_ERROR_FUNCTION_INDEX as i32,
            builtin::ErrorConstructor,
            1,
        );
        // -- S u p p r e s s e d E r r o r
        InstallError(
            (*this).isolate_,
            global,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_SuppressedError_string_288bd(factory as *mut FactoryBase<Factory>),
            ),
            Context::SUPPRESSED_ERROR_FUNCTION_INDEX as i32,
            builtin::SuppressedErrorConstructor,
            3,
        );
        // Initialize the embedder data slot.
        // TODO(ishell): microtask queue pointer will be moved from native context
        // to the embedder data array so we don't need an empty embedder data array.
        let embedder_data = Factory::NewEmbedderDataArray(factory, 5);
        Context::set_embedder_data(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            embedder_data.internal_op_deref_const_6bcd5().base,
        );
        // -- g l o b a l T h i s
        let global_proxy = DirectHandle::<JSGlobalProxy>::internal_new_T_Isolate_ptr_439a9(
            NativeContext::global_proxy(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            (*this).isolate_,
        );
        JSObject::AddProperty_DirectHandle_Name(
            (*this).isolate_,
            global,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_globalThis_string_776b8(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<JSGlobalProxy>(global_proxy),
            DONT_ENUM,
        );
        // -- J S O N
        let raw_json_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            factory,
            instance_types::JS_RAW_JSON_TYPE,
            (size_of::<JSRawJson>() + kTaggedSize as usize) as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            1,
            allocation_type::kMap,
        ));
        Map::EnsureDescriptorSlack((*this).isolate_, raw_json_map, 1);
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_raw_json_string_6f3d8(factory as *mut FactoryBase<Factory>),
            ),
            size_of::<JSRawJson>() as i32,
            NONE,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            raw_json_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        Map::SetPrototype(
            Self::isolate(this),
            raw_json_map,
            DirectHandle_JSPrototype::internal_new_T_674_84c5b::<Null>(
                FactoryBase::<Factory>::internal_null_value_df4cf(factory as *mut FactoryBase<Factory>),
            ),
            true,
        );
        Map::SetConstructor(
            raw_json_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                Context::object_function(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                )
                .base
                .base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_js_raw_json_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            raw_json_map.internal_op_deref_const_6bcd5(),
        );
        let json_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function((*this).isolate_)),
            allocation_type::kOld,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::AddProperty(
            (*this).isolate_,
            global,
            c"JSON".as_ptr(),
            DirectHandle::<Object>::new_T_669::<JSObject>(json_object),
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            json_object,
            c"parse".as_ptr(),
            builtin::JsonParse,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            json_object,
            c"stringify".as_ptr(),
            builtin::JsonStringify,
            3,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            json_object,
            c"rawJSON".as_ptr(),
            builtin::JsonRawJson,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            json_object,
            c"isRawJSON".as_ptr(),
            builtin::JsonIsRawJson,
            1,
            kAdapt,
            DONT_ENUM,
        );
        InstallToStringTag((*this).isolate_, json_object, c"JSON".as_ptr());
        Context::set_json_object(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            json_object.internal_op_deref_const_6bcd5(),
        );
        // -- M a t h
        let math = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function((*this).isolate_)),
            allocation_type::kOld,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::AddProperty(
            (*this).isolate_,
            global,
            c"Math".as_ptr(),
            DirectHandle::<Object>::new_T_669::<JSObject>(math),
            DONT_ENUM,
        );
        SimpleInstallFunction((*this).isolate_, math, c"abs".as_ptr(), builtin::MathAbs, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"acos".as_ptr(), builtin::MathAcos, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"acosh".as_ptr(), builtin::MathAcosh, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"asin".as_ptr(), builtin::MathAsin, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"asinh".as_ptr(), builtin::MathAsinh, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"atan".as_ptr(), builtin::MathAtan, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"atanh".as_ptr(), builtin::MathAtanh, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"atan2".as_ptr(), builtin::MathAtan2, 2, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"ceil".as_ptr(), builtin::MathCeil, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"cbrt".as_ptr(), builtin::MathCbrt, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"expm1".as_ptr(), builtin::MathExpm1, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"clz32".as_ptr(), builtin::MathClz32, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"cos".as_ptr(), builtin::MathCos, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"cosh".as_ptr(), builtin::MathCosh, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"exp".as_ptr(), builtin::MathExp, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"floor".as_ptr(), builtin::MathFloor, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction(
            (*this).isolate_,
            math,
            c"f16round".as_ptr(),
            builtin::MathF16round,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction((*this).isolate_, math, c"fround".as_ptr(), builtin::MathFround, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"hypot".as_ptr(), builtin::MathHypot, 2, kDontAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"imul".as_ptr(), builtin::MathImul, 2, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"log".as_ptr(), builtin::MathLog, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"log1p".as_ptr(), builtin::MathLog1p, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"log2".as_ptr(), builtin::MathLog2, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"log10".as_ptr(), builtin::MathLog10, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"max".as_ptr(), builtin::MathMax, 2, kDontAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"min".as_ptr(), builtin::MathMin, 2, kDontAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"pow".as_ptr(), builtin::MathPow, 2, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"random".as_ptr(), builtin::MathRandom, 0, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"round".as_ptr(), builtin::MathRound, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"sign".as_ptr(), builtin::MathSign, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"sin".as_ptr(), builtin::MathSin, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"sinh".as_ptr(), builtin::MathSinh, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"sqrt".as_ptr(), builtin::MathSqrt, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction(
            (*this).isolate_,
            math,
            c"sumPrecise".as_ptr(),
            builtin::MathSumPrecise,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction((*this).isolate_, math, c"tan".as_ptr(), builtin::MathTan, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"tanh".as_ptr(), builtin::MathTanh, 1, kAdapt, DONT_ENUM);
        SimpleInstallFunction((*this).isolate_, math, c"trunc".as_ptr(), builtin::MathTrunc, 1, kAdapt, DONT_ENUM);
        // Install math constants.
        let kE = exp(1.0);
        let kPI: f64 = 3.1415926535897932;
        InstallConstant(
            (*this).isolate_,
            math,
            c"E".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                kE,
            )),
        );
        InstallConstant(
            (*this).isolate_,
            math,
            c"LN10".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                log(10.0),
            )),
        );
        InstallConstant(
            (*this).isolate_,
            math,
            c"LN2".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                log(2.0),
            )),
        );
        InstallConstant(
            (*this).isolate_,
            math,
            c"LOG10E".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                log10(kE),
            )),
        );
        InstallConstant(
            (*this).isolate_,
            math,
            c"LOG2E".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                log2(kE),
            )),
        );
        InstallConstant(
            (*this).isolate_,
            math,
            c"PI".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                kPI,
            )),
        );
        InstallConstant(
            (*this).isolate_,
            math,
            c"SQRT1_2".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                rt::math::sqrt(0.5f64),
            )),
        );
        InstallConstant(
            (*this).isolate_,
            math,
            c"SQRT2".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                rt::math::sqrt(2.0f64),
            )),
        );
        InstallToStringTag((*this).isolate_, math, c"Math".as_ptr());
        // -- I n t l
        let intl = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function((*this).isolate_)),
            allocation_type::kOld,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::AddProperty(
            (*this).isolate_,
            global,
            c"Intl".as_ptr(),
            DirectHandle::<Object>::new_T_669::<JSObject>(intl),
            DONT_ENUM,
        );
        // https://tc39.es/ecma402/#sec-Intl-toStringTag
        // The initial value of the @@toStringTag property is the string value
        // *"Intl"*.
        InstallToStringTag((*this).isolate_, intl, c"Intl".as_ptr());
        SimpleInstallFunction(
            Self::isolate(this),
            intl,
            c"getCanonicalLocales".as_ptr(),
            builtin::IntlGetCanonicalLocales,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            intl,
            c"supportedValuesOf".as_ptr(),
            builtin::IntlSupportedValuesOf,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        // -- D a t e T i m e F o r m a t
        let date_time_format_constructor = InstallFunction(
            (*this).isolate_,
            intl,
            c"DateTimeFormat".as_ptr(),
            instance_types::JS_DATE_TIME_FORMAT_TYPE,
            JSDateTimeFormat::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::DateTimeFormatConstructor,
            0,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto(
            (*this).isolate_,
            date_time_format_constructor,
            Context::INTL_DATE_TIME_FORMAT_FUNCTION_INDEX as i32,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(date_time_format_constructor),
            c"supportedLocalesOf".as_ptr(),
            builtin::DateTimeFormatSupportedLocalesOf,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSObject>(
                JSFunction::prototype(
                    date_time_format_constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        InstallToStringTag((*this).isolate_, prototype, c"Intl.DateTimeFormat".as_ptr());
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"resolvedOptions".as_ptr(),
            builtin::DateTimeFormatPrototypeResolvedOptions,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"formatToParts".as_ptr(),
            builtin::DateTimeFormatPrototypeFormatToParts,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_format_string_b5bcf(factory as *mut FactoryBase<Factory>),
            ),
            builtin::DateTimeFormatPrototypeFormat,
            kDontAdapt,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"formatRange".as_ptr(),
            builtin::DateTimeFormatPrototypeFormatRange,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"formatRangeToParts".as_ptr(),
            builtin::DateTimeFormatPrototypeFormatRangeToParts,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        // -- N u m b e r F o r m a t
        let number_format_constructor = InstallFunction(
            (*this).isolate_,
            intl,
            c"NumberFormat".as_ptr(),
            instance_types::JS_NUMBER_FORMAT_TYPE,
            JSNumberFormat::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::NumberFormatConstructor,
            0,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto(
            (*this).isolate_,
            number_format_constructor,
            Context::INTL_NUMBER_FORMAT_FUNCTION_INDEX as i32,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(number_format_constructor),
            c"supportedLocalesOf".as_ptr(),
            builtin::NumberFormatSupportedLocalesOf,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSObject>(
                JSFunction::prototype(number_format_constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        InstallToStringTag((*this).isolate_, prototype, c"Intl.NumberFormat".as_ptr());
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"resolvedOptions".as_ptr(),
            builtin::NumberFormatPrototypeResolvedOptions,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"formatToParts".as_ptr(),
            builtin::NumberFormatPrototypeFormatToParts,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_format_string_b5bcf(factory as *mut FactoryBase<Factory>),
            ),
            builtin::NumberFormatPrototypeFormatNumber,
            kDontAdapt,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"formatRange".as_ptr(),
            builtin::NumberFormatPrototypeFormatRange,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"formatRangeToParts".as_ptr(),
            builtin::NumberFormatPrototypeFormatRangeToParts,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        // -- C o l l a t o r
        let collator_constructor = InstallFunction(
            (*this).isolate_,
            intl,
            c"Collator".as_ptr(),
            instance_types::JS_COLLATOR_TYPE,
            JSCollator::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::CollatorConstructor,
            0,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto(
            (*this).isolate_,
            collator_constructor,
            Context::INTL_COLLATOR_FUNCTION_INDEX as i32,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(collator_constructor),
            c"supportedLocalesOf".as_ptr(),
            builtin::CollatorSupportedLocalesOf,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSObject>(
                JSFunction::prototype(collator_constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        InstallToStringTag((*this).isolate_, prototype, c"Intl.Collator".as_ptr());
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"resolvedOptions".as_ptr(),
            builtin::CollatorPrototypeResolvedOptions,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_compare_string_7caa4(factory as *mut FactoryBase<Factory>),
            ),
            builtin::CollatorPrototypeCompare,
            kDontAdapt,
        );
        // -- V 8 B r e a k I t e r a t o r
        let v8_break_iterator_constructor = InstallFunction(
            (*this).isolate_,
            intl,
            c"v8BreakIterator".as_ptr(),
            instance_types::JS_V8_BREAK_ITERATOR_TYPE,
            JSV8BreakIterator::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::V8BreakIteratorConstructor,
            0,
            kDontAdapt,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(v8_break_iterator_constructor),
            c"supportedLocalesOf".as_ptr(),
            builtin::V8BreakIteratorSupportedLocalesOf,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSObject>(
                JSFunction::prototype(
                    v8_break_iterator_constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        InstallToStringTag_DirectHandle_String_(
            (*this).isolate_,
            prototype,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_Object_string_c9f9a(factory as *mut FactoryBase<Factory>),
            ),
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"resolvedOptions".as_ptr(),
            builtin::V8BreakIteratorPrototypeResolvedOptions,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_adoptText_string_b17e3(factory as *mut FactoryBase<Factory>),
            ),
            builtin::V8BreakIteratorPrototypeAdoptText,
            kDontAdapt,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_first_string_b6c94(factory as *mut FactoryBase<Factory>),
            ),
            builtin::V8BreakIteratorPrototypeFirst,
            kDontAdapt,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_next_string_57aa9(factory as *mut FactoryBase<Factory>),
            ),
            builtin::V8BreakIteratorPrototypeNext,
            kDontAdapt,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_current_string_8b412(factory as *mut FactoryBase<Factory>),
            ),
            builtin::V8BreakIteratorPrototypeCurrent,
            kDontAdapt,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_breakType_string_8b70a(factory as *mut FactoryBase<Factory>),
            ),
            builtin::V8BreakIteratorPrototypeBreakType,
            kDontAdapt,
        );
        // -- P l u r a l R u l e s
        let plural_rules_constructor = InstallFunction(
            (*this).isolate_,
            intl,
            c"PluralRules".as_ptr(),
            instance_types::JS_PLURAL_RULES_TYPE,
            JSPluralRules::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::PluralRulesConstructor,
            0,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto(
            (*this).isolate_,
            plural_rules_constructor,
            Context::INTL_PLURAL_RULES_FUNCTION_INDEX as i32,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(plural_rules_constructor),
            c"supportedLocalesOf".as_ptr(),
            builtin::PluralRulesSupportedLocalesOf,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSObject>(
                JSFunction::prototype(plural_rules_constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        InstallToStringTag((*this).isolate_, prototype, c"Intl.PluralRules".as_ptr());
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"resolvedOptions".as_ptr(),
            builtin::PluralRulesPrototypeResolvedOptions,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"select".as_ptr(),
            builtin::PluralRulesPrototypeSelect,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"selectRange".as_ptr(),
            builtin::PluralRulesPrototypeSelectRange,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        // -- R e l a t i v e T i m e F o r m a t
        let relative_time_format_fun = InstallFunction(
            Self::isolate(this),
            intl,
            c"RelativeTimeFormat".as_ptr(),
            instance_types::JS_RELATIVE_TIME_FORMAT_TYPE,
            JSRelativeTimeFormat::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::RelativeTimeFormatConstructor,
            0,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto(
            (*this).isolate_,
            relative_time_format_fun,
            Context::INTL_RELATIVE_TIME_FORMAT_FUNCTION_INDEX as i32,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(relative_time_format_fun),
            c"supportedLocalesOf".as_ptr(),
            builtin::RelativeTimeFormatSupportedLocalesOf,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        // Setup %RelativeTimeFormatPrototype%.
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(
                    relative_time_format_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        InstallToStringTag(Self::isolate(this), prototype, c"Intl.RelativeTimeFormat".as_ptr());
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"resolvedOptions".as_ptr(),
            builtin::RelativeTimeFormatPrototypeResolvedOptions,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"format".as_ptr(),
            builtin::RelativeTimeFormatPrototypeFormat,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"formatToParts".as_ptr(),
            builtin::RelativeTimeFormatPrototypeFormatToParts,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        // -- L i s t F o r m a t
        let list_format_fun = InstallFunction(
            Self::isolate(this),
            intl,
            c"ListFormat".as_ptr(),
            instance_types::JS_LIST_FORMAT_TYPE,
            JSListFormat::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::ListFormatConstructor,
            0,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto(
            (*this).isolate_,
            list_format_fun,
            Context::INTL_LIST_FORMAT_FUNCTION_INDEX as i32,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(list_format_fun),
            c"supportedLocalesOf".as_ptr(),
            builtin::ListFormatSupportedLocalesOf,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        // Setup %ListFormatPrototype%.
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(list_format_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        InstallToStringTag(Self::isolate(this), prototype, c"Intl.ListFormat".as_ptr());
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"resolvedOptions".as_ptr(),
            builtin::ListFormatPrototypeResolvedOptions,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"format".as_ptr(),
            builtin::ListFormatPrototypeFormat,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"formatToParts".as_ptr(),
            builtin::ListFormatPrototypeFormatToParts,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        // -- L o c a l e
        let locale_fun = InstallFunction(
            Self::isolate(this),
            intl,
            c"Locale".as_ptr(),
            instance_types::JS_LOCALE_TYPE,
            JSLocale::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::LocaleConstructor,
            1,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto(Self::isolate(this), locale_fun, Context::INTL_LOCALE_FUNCTION_INDEX as i32);
        // Setup %LocalePrototype%.
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(locale_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        InstallToStringTag(Self::isolate(this), prototype, c"Intl.Locale".as_ptr());
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"toString".as_ptr(),
            builtin::LocalePrototypeToString,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"maximize".as_ptr(),
            builtin::LocalePrototypeMaximize,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"minimize".as_ptr(),
            builtin::LocalePrototypeMinimize,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        // Base locale getters.
        SimpleInstallGetter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_language_string_08fbf(factory as *mut FactoryBase<Factory>),
            ),
            builtin::LocalePrototypeLanguage,
            kAdapt,
        );
        SimpleInstallGetter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_script_string_09231(factory as *mut FactoryBase<Factory>),
            ),
            builtin::LocalePrototypeScript,
            kAdapt,
        );
        SimpleInstallGetter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_region_string_d445c(factory as *mut FactoryBase<Factory>),
            ),
            builtin::LocalePrototypeRegion,
            kAdapt,
        );
        SimpleInstallGetter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_variants_string_0408c(factory as *mut FactoryBase<Factory>),
            ),
            builtin::LocalePrototypeVariants,
            kAdapt,
        );
        SimpleInstallGetter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_baseName_string_20b8c(factory as *mut FactoryBase<Factory>),
            ),
            builtin::LocalePrototypeBaseName,
            kAdapt,
        );
        // Unicode extension getters.
        SimpleInstallGetter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_calendar_string_5021e(factory as *mut FactoryBase<Factory>),
            ),
            builtin::LocalePrototypeCalendar,
            kAdapt,
        );
        SimpleInstallGetter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_caseFirst_string_6d28e(factory as *mut FactoryBase<Factory>),
            ),
            builtin::LocalePrototypeCaseFirst,
            kAdapt,
        );
        SimpleInstallGetter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_collation_string_98683(factory as *mut FactoryBase<Factory>),
            ),
            builtin::LocalePrototypeCollation,
            kAdapt,
        );
        SimpleInstallGetter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_firstDayOfWeek_string_8aacc(factory as *mut FactoryBase<Factory>),
            ),
            builtin::LocalePrototypeFirstDayOfWeek,
            kAdapt,
        );
        SimpleInstallGetter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_hourCycle_string_56e31(factory as *mut FactoryBase<Factory>),
            ),
            builtin::LocalePrototypeHourCycle,
            kAdapt,
        );
        SimpleInstallGetter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_numeric_string_fa658(factory as *mut FactoryBase<Factory>),
            ),
            builtin::LocalePrototypeNumeric,
            kAdapt,
        );
        SimpleInstallGetter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_numberingSystem_string_b1c4d(factory as *mut FactoryBase<Factory>),
            ),
            builtin::LocalePrototypeNumberingSystem,
            kAdapt,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"getCalendars".as_ptr(),
            builtin::LocalePrototypeGetCalendars,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"getCollations".as_ptr(),
            builtin::LocalePrototypeGetCollations,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"getHourCycles".as_ptr(),
            builtin::LocalePrototypeGetHourCycles,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"getNumberingSystems".as_ptr(),
            builtin::LocalePrototypeGetNumberingSystems,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"getTimeZones".as_ptr(),
            builtin::LocalePrototypeGetTimeZones,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"getTextInfo".as_ptr(),
            builtin::LocalePrototypeGetTextInfo,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"getWeekInfo".as_ptr(),
            builtin::LocalePrototypeGetWeekInfo,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        // -- D i s p l a y N a m e s
        let display_names_fun = InstallFunction(
            Self::isolate(this),
            intl,
            c"DisplayNames".as_ptr(),
            instance_types::JS_DISPLAY_NAMES_TYPE,
            JSDisplayNames::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::DisplayNamesConstructor,
            2,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto(
            Self::isolate(this),
            display_names_fun,
            Context::INTL_DISPLAY_NAMES_FUNCTION_INDEX as i32,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(display_names_fun),
            c"supportedLocalesOf".as_ptr(),
            builtin::DisplayNamesSupportedLocalesOf,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        // Setup %DisplayNamesPrototype%.
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(display_names_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        InstallToStringTag(Self::isolate(this), prototype, c"Intl.DisplayNames".as_ptr());
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"resolvedOptions".as_ptr(),
            builtin::DisplayNamesPrototypeResolvedOptions,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"of".as_ptr(),
            builtin::DisplayNamesPrototypeOf,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        // -- S e g m e n t e r
        let segmenter_fun = InstallFunction(
            Self::isolate(this),
            intl,
            c"Segmenter".as_ptr(),
            instance_types::JS_SEGMENTER_TYPE,
            JSSegmenter::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::SegmenterConstructor,
            0,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto(
            (*this).isolate_,
            segmenter_fun,
            Context::INTL_SEGMENTER_FUNCTION_INDEX as i32,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(segmenter_fun),
            c"supportedLocalesOf".as_ptr(),
            builtin::SegmenterSupportedLocalesOf,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        // Setup %SegmenterPrototype%.
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(segmenter_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        // https://tc39.es/ecma262/#sec-intl.segmenter.prototype-@@tostringtag
        //
        // Intl.Segmenter.prototype [ @@toStringTag ]
        //
        // The initial value of the @@toStringTag property is the String value
        // "Intl.Segmenter".
        InstallToStringTag(Self::isolate(this), prototype, c"Intl.Segmenter".as_ptr());
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"resolvedOptions".as_ptr(),
            builtin::SegmenterPrototypeResolvedOptions,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"segment".as_ptr(),
            builtin::SegmenterPrototypeSegment,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        // Setup %SegmentsPrototype%.
        let prototype = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(Self::isolate(this))),
            allocation_type::kOld,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let name_string = Name::ToFunctionName(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_Segments_string_4bcc0(factory as *mut FactoryBase<Factory>),
            ),
        )
        .ToHandleChecked();
        let segments_fun = CreateFunction_DirectHandle_String_(
            Self::isolate(this),
            name_string,
            instance_types::JS_SEGMENTS_TYPE,
            JSSegments::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::new_T_669::<JSObject>(prototype),
            builtin::Illegal,
            0,
            kDontAdapt,
        );
        SharedFunctionInfo::set_native(
            JSFunction::shared(segments_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            false,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"containing".as_ptr(),
            builtin::SegmentsPrototypeContaining,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        InstallFunctionAtSymbol(
            (*this).isolate_,
            prototype,
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_iterator_symbol_b0d00(
                factory as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.iterator]".as_ptr(),
            builtin::SegmentsPrototypeIterator,
            0,
            kAdapt,
            DONT_ENUM,
        );
        let segments_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(segments_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            Self::isolate(this),
        );
        Context::set_intl_segments_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            segments_map.internal_op_deref_const_6bcd5(),
        );
        // Setup %SegmentIteratorPrototype%.
        let iterator_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            Context::initial_iterator_prototype(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            Self::isolate(this),
        );
        let prototype = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(Self::isolate(this))),
            allocation_type::kOld,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::ForceSetPrototype(
            Self::isolate(this),
            prototype,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(iterator_prototype),
        );
        // https://tc39.es/ecma262/#sec-%segmentiteratorprototype%.@@tostringtag
        //
        // %SegmentIteratorPrototype% [ @@toStringTag ]
        //
        // The initial value of the @@toStringTag property is the String value
        // "Segmenter String Iterator".
        InstallToStringTag(Self::isolate(this), prototype, c"Segmenter String Iterator".as_ptr());
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"next".as_ptr(),
            builtin::SegmentIteratorPrototypeNext,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        // Setup SegmentIterator constructor.
        let name_string = Name::ToFunctionName(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_SegmentIterator_string_9b943(factory as *mut FactoryBase<Factory>),
            ),
        )
        .ToHandleChecked();
        let segment_iterator_fun = CreateFunction_DirectHandle_String_(
            Self::isolate(this),
            name_string,
            instance_types::JS_SEGMENT_ITERATOR_TYPE,
            JSSegmentIterator::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::new_T_669::<JSObject>(prototype),
            builtin::Illegal,
            0,
            kDontAdapt,
        );
        SharedFunctionInfo::set_native(
            JSFunction::shared(segment_iterator_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            false,
        );
        let segment_iterator_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(segment_iterator_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            Self::isolate(this),
        );
        Context::set_intl_segment_iterator_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            segment_iterator_map.internal_op_deref_const_6bcd5(),
        );
        // Set up the maps for SegmentDataObjects, with and without "isWordLike"
        // property.
        let kNumProperties: i32 = 3;
        let kNumPropertiesWithWordlike: i32 = 3 + 1;
        let kInstanceSize = JSObject::kHeaderSize + 3 * kTaggedSize;
        let kInstanceSizeWithWordlike = JSObject::kHeaderSize + (3 + 1) * kTaggedSize;
        let mut map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            factory,
            instance_types::JS_OBJECT_TYPE,
            kInstanceSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            kNumProperties,
            allocation_type::kMap,
        ));
        let map_with_wordlike =
            DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
                factory,
                instance_types::JS_OBJECT_TYPE,
                kInstanceSizeWithWordlike,
                TERMINAL_FAST_ELEMENTS_KIND,
                kNumPropertiesWithWordlike,
                allocation_type::kMap,
            ));
        Map::SetConstructor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                Context::object_function(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                )
                .base
                .base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        Map::SetConstructor(
            map_with_wordlike.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                Context::object_function(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                )
                .base
                .base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        Map::set_prototype(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_JSPrototype::internal_new_T_674_418ab::<JSObject>(
                Isolate::initial_object_prototype((*this).isolate_).internal_op_deref_const_a21ff(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Map::set_prototype(
            map_with_wordlike.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_JSPrototype::internal_new_T_674_418ab::<JSObject>(
                Isolate::initial_object_prototype((*this).isolate_).internal_op_deref_const_a21ff(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Map::EnsureDescriptorSlack((*this).isolate_, map, kNumProperties);
        Map::EnsureDescriptorSlack((*this).isolate_, map_with_wordlike, kNumPropertiesWithWordlike);
        let start_offset = JSObject::kHeaderSize;
        let mut offset = start_offset;
        // segment
        let mut d = Descriptor::DataField(
            (*this).isolate_,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_segment_string_00eab(factory as *mut FactoryBase<Factory>),
            ),
            offset,
            NONE,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), (*this).isolate_, &raw mut d);
        Map::AppendDescriptor(
            map_with_wordlike.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            (*this).isolate_,
            &raw mut d,
        );
        offset = offset.wrapping_add(kTaggedSize);
        // index
        let mut d = Descriptor::DataField(
            (*this).isolate_,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_index_string_841b6(factory as *mut FactoryBase<Factory>),
            ),
            offset,
            NONE,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), (*this).isolate_, &raw mut d);
        Map::AppendDescriptor(
            map_with_wordlike.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            (*this).isolate_,
            &raw mut d,
        );
        offset = offset.wrapping_add(kTaggedSize);
        // input
        let mut d = Descriptor::DataField(
            (*this).isolate_,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_input_string_e9aa9(factory as *mut FactoryBase<Factory>),
            ),
            offset,
            NONE,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), (*this).isolate_, &raw mut d);
        Map::AppendDescriptor(
            map_with_wordlike.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            (*this).isolate_,
            &raw mut d,
        );
        offset = offset.wrapping_add(kTaggedSize);
        // isWordLike
        let mut d = Descriptor::DataField(
            (*this).isolate_,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_isWordLike_string_403b3(factory as *mut FactoryBase<Factory>),
            ),
            offset,
            NONE,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            map_with_wordlike.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            (*this).isolate_,
            &raw mut d,
        );
        offset = offset.wrapping_add(kTaggedSize);
        Context::set_intl_segment_data_object_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        Context::set_intl_segment_data_object_wordlike_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map_with_wordlike.internal_op_deref_const_6bcd5(),
        );
        // -- D u r a t i o n F o r m a t
        let duration_format_fun = InstallFunction(
            Self::isolate(this),
            intl,
            c"DurationFormat".as_ptr(),
            instance_types::JS_DURATION_FORMAT_TYPE,
            JSDurationFormat::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::DurationFormatConstructor,
            0,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto(
            Self::isolate(this),
            duration_format_fun,
            Context::INTL_DURATION_FORMAT_FUNCTION_INDEX as i32,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(duration_format_fun),
            c"supportedLocalesOf".as_ptr(),
            builtin::DurationFormatSupportedLocalesOf,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(
                    duration_format_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        InstallToStringTag(Self::isolate(this), prototype, c"Intl.DurationFormat".as_ptr());
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"resolvedOptions".as_ptr(),
            builtin::DurationFormatPrototypeResolvedOptions,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"format".as_ptr(),
            builtin::DurationFormatPrototypeFormat,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"formatToParts".as_ptr(),
            builtin::DurationFormatPrototypeFormatToParts,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        // -- A r r a y B u f f e r
        let name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_ArrayBuffer_string_fc4b8(factory as *mut FactoryBase<Factory>),
        );
        let array_buffer_fun = Self::CreateArrayBuffer(this, name, Self::ARRAY_BUFFER);
        JSObject::AddProperty_DirectHandle_Name(
            (*this).isolate_,
            global,
            DirectHandle::<Name>::new_T_669::<String_>(name),
            DirectHandle::<Object>::new_T_669::<JSFunction>(array_buffer_fun),
            DONT_ENUM,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, array_buffer_fun, Context::ARRAY_BUFFER_FUN_INDEX as i32);
        InstallSpeciesGetter((*this).isolate_, array_buffer_fun);
        let array_buffer_noinit_fun = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleCreateFunction(
            (*this).isolate_,
            DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"arrayBufferConstructor_DoNotInitialize".as_ptr(),
                    __size_: 38,
                    _of: std::marker::PhantomData,
                },
            )),
            builtin::ArrayBufferConstructor_DoNotInitialize,
            1,
            kDontAdapt,
        ));
        Context::set_array_buffer_noinit_fun(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            array_buffer_noinit_fun.internal_op_deref_const_6bcd5(),
        );
        let array_buffer_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(array_buffer_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            array_buffer_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_max_byte_length_string_1ddc4(factory as *mut FactoryBase<Factory>),
            ),
            builtin::ArrayBufferPrototypeGetMaxByteLength,
            kAdapt,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            array_buffer_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_resizable_string_b4c26(factory as *mut FactoryBase<Factory>),
            ),
            builtin::ArrayBufferPrototypeGetResizable,
            kAdapt,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            array_buffer_prototype,
            c"resize".as_ptr(),
            builtin::ArrayBufferPrototypeResize,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            array_buffer_prototype,
            c"transfer".as_ptr(),
            builtin::ArrayBufferPrototypeTransfer,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            array_buffer_prototype,
            c"transferToFixedLength".as_ptr(),
            builtin::ArrayBufferPrototypeTransferToFixedLength,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            array_buffer_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_detached_string_c57e4(factory as *mut FactoryBase<Factory>),
            ),
            builtin::ArrayBufferPrototypeGetDetached,
            kAdapt,
        );
        // -- S h a r e d A r r a y B u f f e r
        let name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_SharedArrayBuffer_string_663d6(factory as *mut FactoryBase<Factory>),
        );
        let shared_array_buffer_fun = Self::CreateArrayBuffer(this, name, Self::SHARED_ARRAY_BUFFER);
        InstallWithIntrinsicDefaultProto(
            (*this).isolate_,
            shared_array_buffer_fun,
            Context::SHARED_ARRAY_BUFFER_FUN_INDEX as i32,
        );
        InstallSpeciesGetter((*this).isolate_, shared_array_buffer_fun);
        let shared_array_buffer_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(
                    shared_array_buffer_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            shared_array_buffer_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_max_byte_length_string_1ddc4(factory as *mut FactoryBase<Factory>),
            ),
            builtin::SharedArrayBufferPrototypeGetMaxByteLength,
            kAdapt,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            shared_array_buffer_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_growable_string_acf2b(factory as *mut FactoryBase<Factory>),
            ),
            builtin::SharedArrayBufferPrototypeGetGrowable,
            kAdapt,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            shared_array_buffer_prototype,
            c"grow".as_ptr(),
            builtin::SharedArrayBufferPrototypeGrow,
            1,
            kAdapt,
            DONT_ENUM,
        );
        // -- A t o m i c s
        let atomics_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function((*this).isolate_)),
            allocation_type::kOld,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::AddProperty(
            (*this).isolate_,
            global,
            c"Atomics".as_ptr(),
            DirectHandle::<Object>::new_T_669::<JSObject>(atomics_object),
            DONT_ENUM,
        );
        InstallToStringTag((*this).isolate_, atomics_object, c"Atomics".as_ptr());
        SimpleInstallFunction(
            (*this).isolate_,
            atomics_object,
            c"load".as_ptr(),
            builtin::AtomicsLoad,
            2,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            atomics_object,
            c"store".as_ptr(),
            builtin::AtomicsStore,
            3,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            atomics_object,
            c"add".as_ptr(),
            builtin::AtomicsAdd,
            3,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            atomics_object,
            c"sub".as_ptr(),
            builtin::AtomicsSub,
            3,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            atomics_object,
            c"and".as_ptr(),
            builtin::AtomicsAnd,
            3,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            atomics_object,
            c"or".as_ptr(),
            builtin::AtomicsOr,
            3,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            atomics_object,
            c"xor".as_ptr(),
            builtin::AtomicsXor,
            3,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            atomics_object,
            c"exchange".as_ptr(),
            builtin::AtomicsExchange,
            3,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            atomics_object,
            c"compareExchange".as_ptr(),
            builtin::AtomicsCompareExchange,
            4,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            atomics_object,
            c"isLockFree".as_ptr(),
            builtin::AtomicsIsLockFree,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            atomics_object,
            c"wait".as_ptr(),
            builtin::AtomicsWait,
            4,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            atomics_object,
            c"waitAsync".as_ptr(),
            builtin::AtomicsWaitAsync,
            4,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            atomics_object,
            c"notify".as_ptr(),
            builtin::AtomicsNotify,
            3,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            atomics_object,
            c"pause".as_ptr(),
            builtin::AtomicsPause,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        // -- T y p e d A r r a y
        let typed_array_fun = CreateFunction_DirectHandle_String_(
            (*this).isolate_,
            DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TypedArray".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
            )),
            instance_types::JS_TYPED_ARRAY_TYPE,
            JSTypedArray::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::TypedArrayBaseConstructor,
            0,
            kAdapt,
        );
        SharedFunctionInfo::set_native(
            JSFunction::shared(typed_array_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            false,
        );
        InstallSpeciesGetter((*this).isolate_, typed_array_fun);
        Context::set_typed_array_function(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            typed_array_fun.internal_op_deref_const_6bcd5(),
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(typed_array_fun),
            c"of".as_ptr(),
            builtin::TypedArrayOf,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(typed_array_fun),
            c"from".as_ptr(),
            builtin::TypedArrayFrom,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        // Setup %TypedArrayPrototype%.
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(typed_array_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        Context::set_typed_array_prototype(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            prototype.internal_op_deref_const_6bcd5(),
        );
        // Install the "buffer", "byteOffset", "byteLength", "length"
        // and @@toStringTag getters on the {prototype}.
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_buffer_string_9c30f(factory as *mut FactoryBase<Factory>),
            ),
            builtin::TypedArrayPrototypeBuffer,
            kDontAdapt,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_byte_length_string_a9b59(factory as *mut FactoryBase<Factory>),
            ),
            builtin::TypedArrayPrototypeByteLength,
            kAdapt,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_byte_offset_string_2a75f(factory as *mut FactoryBase<Factory>),
            ),
            builtin::TypedArrayPrototypeByteOffset,
            kAdapt,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(factory as *mut FactoryBase<Factory>),
            ),
            builtin::TypedArrayPrototypeLength,
            kAdapt,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_to_string_tag_symbol_4730a(factory as *mut FactoryBase<Factory>),
            ),
            builtin::TypedArrayPrototypeToStringTag,
            kAdapt,
        );
        // Install "keys", "values" and "entries" methods on the {prototype}.
        InstallFunctionWithBuiltinId(
            (*this).isolate_,
            prototype,
            c"entries".as_ptr(),
            builtin::TypedArrayPrototypeEntries,
            0,
            kDontAdapt,
        );
        InstallFunctionWithBuiltinId(
            (*this).isolate_,
            prototype,
            c"keys".as_ptr(),
            builtin::TypedArrayPrototypeKeys,
            0,
            kDontAdapt,
        );
        let values = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(InstallFunctionWithBuiltinId(
            (*this).isolate_,
            prototype,
            c"values".as_ptr(),
            builtin::TypedArrayPrototypeValues,
            0,
            kDontAdapt,
        ));
        JSObject::AddProperty_DirectHandle_Name(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_iterator_symbol_b0d00(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<JSFunction>(values),
            DONT_ENUM,
        );
        // TODO(caitp): alphasort accessors/methods
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"at".as_ptr(),
            builtin::TypedArrayPrototypeAt,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"copyWithin".as_ptr(),
            builtin::TypedArrayPrototypeCopyWithin,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"every".as_ptr(),
            builtin::TypedArrayPrototypeEvery,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"fill".as_ptr(),
            builtin::TypedArrayPrototypeFill,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"filter".as_ptr(),
            builtin::TypedArrayPrototypeFilter,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"find".as_ptr(),
            builtin::TypedArrayPrototypeFind,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"findIndex".as_ptr(),
            builtin::TypedArrayPrototypeFindIndex,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"findLast".as_ptr(),
            builtin::TypedArrayPrototypeFindLast,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"findLastIndex".as_ptr(),
            builtin::TypedArrayPrototypeFindLastIndex,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"forEach".as_ptr(),
            builtin::TypedArrayPrototypeForEach,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"includes".as_ptr(),
            builtin::TypedArrayPrototypeIncludes,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"indexOf".as_ptr(),
            builtin::TypedArrayPrototypeIndexOf,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"join".as_ptr(),
            builtin::TypedArrayPrototypeJoin,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"lastIndexOf".as_ptr(),
            builtin::TypedArrayPrototypeLastIndexOf,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"map".as_ptr(),
            builtin::TypedArrayPrototypeMap,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"reverse".as_ptr(),
            builtin::TypedArrayPrototypeReverse,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"reduce".as_ptr(),
            builtin::TypedArrayPrototypeReduce,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"reduceRight".as_ptr(),
            builtin::TypedArrayPrototypeReduceRight,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"set".as_ptr(),
            builtin::TypedArrayPrototypeSet,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"slice".as_ptr(),
            builtin::TypedArrayPrototypeSlice,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"some".as_ptr(),
            builtin::TypedArrayPrototypeSome,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"sort".as_ptr(),
            builtin::TypedArrayPrototypeSort,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"subarray".as_ptr(),
            builtin::TypedArrayPrototypeSubArray,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"toReversed".as_ptr(),
            builtin::TypedArrayPrototypeToReversed,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"toSorted".as_ptr(),
            builtin::TypedArrayPrototypeToSorted,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"with".as_ptr(),
            builtin::TypedArrayPrototypeWith,
            2,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"toLocaleString".as_ptr(),
            builtin::TypedArrayPrototypeToLocaleString,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        JSObject::AddProperty_DirectHandle_Name(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_toString_string_ccdce(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<JSFunction>(array_prototype_to_string_fun),
            DONT_ENUM,
        );
        // -- T y p e d A r r a y s
        let fun = Self::InstallTypedArray(
            this,
            c"Uint8Array".as_ptr(),
            UINT8_ELEMENTS,
            instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            Context::RAB_GSAB_UINT8_ARRAY_MAP_INDEX as i32,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, fun, Context::UINT8_ARRAY_FUN_INDEX as i32);
        let fun = Self::InstallTypedArray(
            this,
            c"Int8Array".as_ptr(),
            INT8_ELEMENTS,
            instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            Context::RAB_GSAB_INT8_ARRAY_MAP_INDEX as i32,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, fun, Context::INT8_ARRAY_FUN_INDEX as i32);
        let fun = Self::InstallTypedArray(
            this,
            c"Uint16Array".as_ptr(),
            UINT16_ELEMENTS,
            instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            Context::RAB_GSAB_UINT16_ARRAY_MAP_INDEX as i32,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, fun, Context::UINT16_ARRAY_FUN_INDEX as i32);
        let fun = Self::InstallTypedArray(
            this,
            c"Int16Array".as_ptr(),
            INT16_ELEMENTS,
            instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            Context::RAB_GSAB_INT16_ARRAY_MAP_INDEX as i32,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, fun, Context::INT16_ARRAY_FUN_INDEX as i32);
        let fun = Self::InstallTypedArray(
            this,
            c"Uint32Array".as_ptr(),
            UINT32_ELEMENTS,
            instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            Context::RAB_GSAB_UINT32_ARRAY_MAP_INDEX as i32,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, fun, Context::UINT32_ARRAY_FUN_INDEX as i32);
        let fun = Self::InstallTypedArray(
            this,
            c"Int32Array".as_ptr(),
            INT32_ELEMENTS,
            instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            Context::RAB_GSAB_INT32_ARRAY_MAP_INDEX as i32,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, fun, Context::INT32_ARRAY_FUN_INDEX as i32);
        let fun = Self::InstallTypedArray(
            this,
            c"BigUint64Array".as_ptr(),
            BIGUINT64_ELEMENTS,
            instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            Context::RAB_GSAB_BIGUINT64_ARRAY_MAP_INDEX as i32,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, fun, Context::BIGUINT64_ARRAY_FUN_INDEX as i32);
        let fun = Self::InstallTypedArray(
            this,
            c"BigInt64Array".as_ptr(),
            BIGINT64_ELEMENTS,
            instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            Context::RAB_GSAB_BIGINT64_ARRAY_MAP_INDEX as i32,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, fun, Context::BIGINT64_ARRAY_FUN_INDEX as i32);
        let fun = Self::InstallTypedArray(
            this,
            c"Uint8ClampedArray".as_ptr(),
            UINT8_CLAMPED_ELEMENTS,
            instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            Context::RAB_GSAB_UINT8_CLAMPED_ARRAY_MAP_INDEX as i32,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, fun, Context::UINT8_CLAMPED_ARRAY_FUN_INDEX as i32);
        let fun = Self::InstallTypedArray(
            this,
            c"Float32Array".as_ptr(),
            FLOAT32_ELEMENTS,
            instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            Context::RAB_GSAB_FLOAT32_ARRAY_MAP_INDEX as i32,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, fun, Context::FLOAT32_ARRAY_FUN_INDEX as i32);
        let fun = Self::InstallTypedArray(
            this,
            c"Float64Array".as_ptr(),
            FLOAT64_ELEMENTS,
            instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            Context::RAB_GSAB_FLOAT64_ARRAY_MAP_INDEX as i32,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, fun, Context::FLOAT64_ARRAY_FUN_INDEX as i32);
        let fun = Self::InstallTypedArray(
            this,
            c"Float16Array".as_ptr(),
            FLOAT16_ELEMENTS,
            instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE,
            Context::RAB_GSAB_FLOAT16_ARRAY_MAP_INDEX as i32,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, fun, Context::FLOAT16_ARRAY_FUN_INDEX as i32);
        let fields = array_DirectHandle_Name_2 {
            __elems_: [
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_read_string_726c4(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_written_string_158a3(factory as *mut FactoryBase<Factory>),
                ),
            ],
        };
        let mut map = CreateLiteralObjectMapFromCache::<2, 2>(Self::isolate(this), &raw const fields);
        Context::set_set_unit8_array_result_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        let uint8_array_function =
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                JSObject,
            >(
                JSReceiver::GetProperty(
                    Self::isolate(this),
                    DirectHandle::<JSReceiver>::new_T_669::<JSObject>(global),
                    c"Uint8Array".as_ptr(),
                )
                .ToHandleChecked(),
                SourceLocation::CurrentIfDebug(),
            ));
        SimpleInstallFunction(
            Self::isolate(this),
            uint8_array_function,
            c"fromBase64".as_ptr(),
            builtin::Uint8ArrayFromBase64,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            uint8_array_function,
            c"fromHex".as_ptr(),
            builtin::Uint8ArrayFromHex,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        let uint8_array_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(
                    internal_Cast_T_SourceLocation_520_cef79::<JSObject, JSFunction>(
                        uint8_array_function,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        SimpleInstallFunction(
            Self::isolate(this),
            uint8_array_prototype,
            c"toBase64".as_ptr(),
            builtin::Uint8ArrayPrototypeToBase64,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            uint8_array_prototype,
            c"setFromBase64".as_ptr(),
            builtin::Uint8ArrayPrototypeSetFromBase64,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            uint8_array_prototype,
            c"toHex".as_ptr(),
            builtin::Uint8ArrayPrototypeToHex,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            uint8_array_prototype,
            c"setFromHex".as_ptr(),
            builtin::Uint8ArrayPrototypeSetFromHex,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        // -- D a t a V i e w
        let data_view_fun = InstallFunction(
            (*this).isolate_,
            global,
            c"DataView".as_ptr(),
            instance_types::JS_DATA_VIEW_TYPE,
            JSDataViewOrRabGsabDataView::kSizeWithEmbedderFields,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::DataViewConstructor,
            1,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, data_view_fun, Context::DATA_VIEW_FUN_INDEX as i32);
        // Setup %DataViewPrototype%.
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(data_view_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        InstallToStringTag((*this).isolate_, prototype, c"DataView".as_ptr());
        // Setup objects needed for the JSRabGsabDataView.
        let rab_gsab_data_view_map =
            DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
                factory,
                instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE,
                JSDataViewOrRabGsabDataView::kSizeWithEmbedderFields,
                TERMINAL_FAST_ELEMENTS_KIND,
                0,
                allocation_type::kMap,
            ));
        Map::SetPrototype(
            Self::isolate(this),
            rab_gsab_data_view_map,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(prototype),
            true,
        );
        Map::SetConstructor(
            rab_gsab_data_view_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(data_view_fun.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_js_rab_gsab_data_view_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            rab_gsab_data_view_map.internal_op_deref_const_6bcd5(),
        );
        // Install the "buffer", "byteOffset" and "byteLength" getters
        // on the {prototype}.
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_buffer_string_9c30f(factory as *mut FactoryBase<Factory>),
            ),
            builtin::DataViewPrototypeGetBuffer,
            kDontAdapt,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_byte_length_string_a9b59(factory as *mut FactoryBase<Factory>),
            ),
            builtin::DataViewPrototypeGetByteLength,
            kDontAdapt,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_byte_offset_string_2a75f(factory as *mut FactoryBase<Factory>),
            ),
            builtin::DataViewPrototypeGetByteOffset,
            kDontAdapt,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getInt8".as_ptr(),
            builtin::DataViewPrototypeGetInt8,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setInt8".as_ptr(),
            builtin::DataViewPrototypeSetInt8,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getUint8".as_ptr(),
            builtin::DataViewPrototypeGetUint8,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setUint8".as_ptr(),
            builtin::DataViewPrototypeSetUint8,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getInt16".as_ptr(),
            builtin::DataViewPrototypeGetInt16,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setInt16".as_ptr(),
            builtin::DataViewPrototypeSetInt16,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getUint16".as_ptr(),
            builtin::DataViewPrototypeGetUint16,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setUint16".as_ptr(),
            builtin::DataViewPrototypeSetUint16,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getInt32".as_ptr(),
            builtin::DataViewPrototypeGetInt32,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setInt32".as_ptr(),
            builtin::DataViewPrototypeSetInt32,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getUint32".as_ptr(),
            builtin::DataViewPrototypeGetUint32,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setUint32".as_ptr(),
            builtin::DataViewPrototypeSetUint32,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getFloat16".as_ptr(),
            builtin::DataViewPrototypeGetFloat16,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setFloat16".as_ptr(),
            builtin::DataViewPrototypeSetFloat16,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getFloat32".as_ptr(),
            builtin::DataViewPrototypeGetFloat32,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setFloat32".as_ptr(),
            builtin::DataViewPrototypeSetFloat32,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getFloat64".as_ptr(),
            builtin::DataViewPrototypeGetFloat64,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setFloat64".as_ptr(),
            builtin::DataViewPrototypeSetFloat64,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getBigInt64".as_ptr(),
            builtin::DataViewPrototypeGetBigInt64,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setBigInt64".as_ptr(),
            builtin::DataViewPrototypeSetBigInt64,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getBigUint64".as_ptr(),
            builtin::DataViewPrototypeGetBigUint64,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"setBigUint64".as_ptr(),
            builtin::DataViewPrototypeSetBigUint64,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        // -- M a p
        let js_map_fun = InstallFunction(
            (*this).isolate_,
            global,
            c"Map".as_ptr(),
            instance_types::JS_MAP_TYPE,
            size_of::<JSMap>() as i32,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::MapConstructor,
            0,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, js_map_fun, Context::JS_MAP_FUN_INDEX as i32);
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(js_map_fun),
            c"groupBy".as_ptr(),
            builtin::MapGroupBy,
            2,
            kAdapt,
            DONT_ENUM,
        );
        // Setup %MapPrototype%.
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(js_map_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        InstallToStringTag_DirectHandle_String_(
            (*this).isolate_,
            prototype,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_Map_string_7e09c(factory as *mut FactoryBase<Factory>),
            ),
        );
        let map_get = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"get".as_ptr(),
            builtin::MapPrototypeGet,
            1,
            kAdapt,
            DONT_ENUM,
        ));
        Context::set_map_get(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map_get.internal_op_deref_const_6bcd5(),
        );
        let map_set = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"set".as_ptr(),
            builtin::MapPrototypeSet,
            2,
            kAdapt,
            DONT_ENUM,
        ));
        // Check that index of "set" function in JSCollection is correct.
        Context::set_map_set(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map_set.internal_op_deref_const_6bcd5(),
        );
        let map_has = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"has".as_ptr(),
            builtin::MapPrototypeHas,
            1,
            kAdapt,
            DONT_ENUM,
        ));
        Context::set_map_has(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map_has.internal_op_deref_const_6bcd5(),
        );
        let map_delete = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"delete".as_ptr(),
            builtin::MapPrototypeDelete,
            1,
            kAdapt,
            DONT_ENUM,
        ));
        Context::set_map_delete(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map_delete.internal_op_deref_const_6bcd5(),
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"clear".as_ptr(),
            builtin::MapPrototypeClear,
            0,
            kAdapt,
            DONT_ENUM,
        );
        let entries = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"entries".as_ptr(),
            builtin::MapPrototypeEntries,
            0,
            kAdapt,
            DONT_ENUM,
        ));
        JSObject::AddProperty_DirectHandle_Name(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_iterator_symbol_b0d00(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<JSFunction>(entries),
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"forEach".as_ptr(),
            builtin::MapPrototypeForEach,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"keys".as_ptr(),
            builtin::MapPrototypeKeys,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"size".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            )),
            builtin::MapPrototypeGetSize,
            kAdapt,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"values".as_ptr(),
            builtin::MapPrototypeValues,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getOrInsert".as_ptr(),
            builtin::MapPrototypeGetOrInsert,
            2,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getOrInsertComputed".as_ptr(),
            builtin::MapPrototypeGetOrInsertComputed,
            2,
            kAdapt,
            DONT_ENUM,
        );
        Context::set_initial_map_prototype_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            HeapObject::map(prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        );
        InstallSpeciesGetter((*this).isolate_, js_map_fun);
        Context::set_js_map_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            JSFunction::initial_map(js_map_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        // -- B i g I n t
        let bigint_fun = InstallFunction(
            (*this).isolate_,
            global,
            c"BigInt".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            size_of::<JSPrimitiveWrapper>() as i32,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::BigIntConstructor,
            1,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, bigint_fun, Context::BIGINT_FUNCTION_INDEX as i32);
        // Install the properties of the BigInt constructor.
        // asUintN(bits, bigint)
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(bigint_fun),
            c"asUintN".as_ptr(),
            builtin::BigIntAsUintN,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        // asIntN(bits, bigint)
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(bigint_fun),
            c"asIntN".as_ptr(),
            builtin::BigIntAsIntN,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        // Set up the %BigIntPrototype%.
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(bigint_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        JSFunction::SetPrototype(
            (*this).isolate_,
            bigint_fun,
            DirectHandle::<Object>::new_T_669::<JSObject>(prototype),
        );
        // Install the properties of the BigInt.prototype.
        // "constructor" is created implicitly by InstallFunction() above.
        // toLocaleString([reserved1 [, reserved2]])
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"toLocaleString".as_ptr(),
            builtin::BigIntPrototypeToLocaleString,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        // toString([radix])
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"toString".as_ptr(),
            builtin::BigIntPrototypeToString,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        // valueOf()
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"valueOf".as_ptr(),
            builtin::BigIntPrototypeValueOf,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        // @@toStringTag
        InstallToStringTag_DirectHandle_String_(
            (*this).isolate_,
            prototype,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_BigInt_string_e2e96(factory as *mut FactoryBase<Factory>),
            ),
        );
        // -- S e t
        let js_set_fun = InstallFunction(
            (*this).isolate_,
            global,
            c"Set".as_ptr(),
            instance_types::JS_SET_TYPE,
            size_of::<JSSet>() as i32,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::SetConstructor,
            0,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, js_set_fun, Context::JS_SET_FUN_INDEX as i32);
        // Setup %SetPrototype%.
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(js_set_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        InstallToStringTag_DirectHandle_String_(
            (*this).isolate_,
            prototype,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_Set_string_a9856(factory as *mut FactoryBase<Factory>),
            ),
        );
        let set_has = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"has".as_ptr(),
            builtin::SetPrototypeHas,
            1,
            kAdapt,
            DONT_ENUM,
        ));
        Context::set_set_has(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            set_has.internal_op_deref_const_6bcd5(),
        );
        let set_add = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"add".as_ptr(),
            builtin::SetPrototypeAdd,
            1,
            kAdapt,
            DONT_ENUM,
        ));
        // Check that index of "add" function in JSCollection is correct.
        Context::set_set_add(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            set_add.internal_op_deref_const_6bcd5(),
        );
        let set_delete = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"delete".as_ptr(),
            builtin::SetPrototypeDelete,
            1,
            kAdapt,
            DONT_ENUM,
        ));
        Context::set_set_delete(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            set_delete.internal_op_deref_const_6bcd5(),
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"difference".as_ptr(),
            builtin::SetPrototypeDifference,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"clear".as_ptr(),
            builtin::SetPrototypeClear,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"entries".as_ptr(),
            builtin::SetPrototypeEntries,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"forEach".as_ptr(),
            builtin::SetPrototypeForEach,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"intersection".as_ptr(),
            builtin::SetPrototypeIntersection,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"isSubsetOf".as_ptr(),
            builtin::SetPrototypeIsSubsetOf,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"isSupersetOf".as_ptr(),
            builtin::SetPrototypeIsSupersetOf,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"isDisjointFrom".as_ptr(),
            builtin::SetPrototypeIsDisjointFrom,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallGetter(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"size".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            )),
            builtin::SetPrototypeGetSize,
            kAdapt,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"symmetricDifference".as_ptr(),
            builtin::SetPrototypeSymmetricDifference,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"union".as_ptr(),
            builtin::SetPrototypeUnion,
            1,
            kAdapt,
            DONT_ENUM,
        );
        let values = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"values".as_ptr(),
            builtin::SetPrototypeValues,
            0,
            kAdapt,
            DONT_ENUM,
        ));
        JSObject::AddProperty_DirectHandle_Name(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_keys_string_dff93(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<JSFunction>(values),
            DONT_ENUM,
        );
        JSObject::AddProperty_DirectHandle_Name(
            (*this).isolate_,
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_iterator_symbol_b0d00(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<JSFunction>(values),
            DONT_ENUM,
        );
        Context::set_initial_set_prototype_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            HeapObject::map(prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        );
        Context::set_initial_set_prototype(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            prototype.internal_op_deref_const_6bcd5(),
        );
        InstallSpeciesGetter((*this).isolate_, js_set_fun);
        Context::set_js_set_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            JSFunction::initial_map(js_set_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        let _cmp = CmpNEImpl_usize_usize(
            HeapObject::map(prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .base
                .base
                .ptr(),
            HeapObject::map(
                Isolate::initial_object_prototype((*this).isolate_).internal_op_arrow_const_e867b().op_arrow()
                    as *const HeapObject,
            )
            .base
            .base
            .ptr(),
        );
        rt::check!(_cmp, V8_Fatal, c"prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()");
        Map::set_instance_type(
            HeapObject::map(prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
            instance_types::JS_SET_PROTOTYPE_TYPE,
        );
        // -- J S M o d u l e N a m e s p a c e
        let mut map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            factory,
            instance_types::JS_MODULE_NAMESPACE_TYPE,
            JSModuleNamespace::kSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            JSModuleNamespace::kInObjectFieldCount as i32,
            allocation_type::kMap,
        ));
        Map::SetConstructor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                Context::object_function(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                )
                .base
                .base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::internal_new_T_674_84c5b::<Null>(
                FactoryBase::<Factory>::internal_null_value_df4cf(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            ),
            true,
        );
        Map::EnsureDescriptorSlack((*this).isolate_, map, 1);
        Context::set_js_module_namespace_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        // Install @@toStringTag.
        let attribs = DONT_DELETE | DONT_ENUM | READ_ONLY;
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_to_string_tag_symbol_4730a(factory as *mut FactoryBase<Factory>),
            ),
            Map::GetInObjectPropertyOffset(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                JSModuleNamespace::kToStringTagIndex as i32,
            ),
            attribs,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // -- J S D e f e r r e d M o d u l e N a m e s p a c e
        let mut map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            factory,
            instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE,
            JSDeferredModuleNamespace::kSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            JSModuleNamespace::kInObjectFieldCount as i32,
            allocation_type::kMap,
        ));
        Map::SetConstructor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                Context::object_function(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                )
                .base
                .base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::internal_new_T_674_84c5b::<Null>(
                FactoryBase::<Factory>::internal_null_value_df4cf(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            ),
            true,
        );
        Map::EnsureDescriptorSlack(Self::isolate(this), map, 1);
        Context::set_js_deferred_module_namespace_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        // Install @@toStringTag.
        let attribs = DONT_DELETE | DONT_ENUM | READ_ONLY;
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_to_string_tag_symbol_4730a(factory as *mut FactoryBase<Factory>),
            ),
            Map::GetInObjectPropertyOffset(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                JSModuleNamespace::kToStringTagIndex as i32,
            ),
            attribs,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // -- I t e r a t o r and helpers
        let iterator_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            Context::initial_iterator_prototype(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            Self::isolate(this),
        );
        let iterator_function = InstallFunction(
            Self::isolate(this),
            global,
            c"Iterator".as_ptr(),
            instance_types::JS_OBJECT_TYPE,
            JSObject::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::new_T_669::<JSObject>(iterator_prototype),
            builtin::IteratorConstructor,
            0,
            kAdapt,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(iterator_function),
            c"from".as_ptr(),
            builtin::IteratorFrom,
            1,
            kAdapt,
            DONT_ENUM,
        );
        InstallWithIntrinsicDefaultProto(
            Self::isolate(this),
            iterator_function,
            Context::ITERATOR_FUNCTION_INDEX as i32,
        );
        // --- %WrapForValidIteratorPrototype%
        let wrap_for_valid_iterator_prototype =
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
                factory,
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(Self::isolate(this))),
                allocation_type::kOld,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
        JSObject::ForceSetPrototype(
            Self::isolate(this),
            wrap_for_valid_iterator_prototype,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(iterator_prototype),
        );
        JSObject::AddProperty_DirectHandle_Name(
            Self::isolate(this),
            iterator_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_constructor_string_80644(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<JSFunction>(iterator_function),
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            wrap_for_valid_iterator_prototype,
            c"next".as_ptr(),
            builtin::WrapForValidIteratorPrototypeNext,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            wrap_for_valid_iterator_prototype,
            c"return".as_ptr(),
            builtin::WrapForValidIteratorPrototypeReturn,
            0,
            kAdapt,
            DONT_ENUM,
        );
        let valid_iterator_wrapper_map =
            DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
                factory,
                instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE,
                size_of::<JSValidIteratorWrapper>() as i32,
                TERMINAL_FAST_ELEMENTS_KIND,
                0,
                allocation_type::kMap,
            ));
        Map::SetPrototype(
            Self::isolate(this),
            valid_iterator_wrapper_map,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(wrap_for_valid_iterator_prototype),
            true,
        );
        Map::SetConstructor(
            valid_iterator_wrapper_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(iterator_function.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_valid_iterator_wrapper_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            valid_iterator_wrapper_map.internal_op_deref_const_6bcd5(),
        );
        // --- %IteratorHelperPrototype%
        let iterator_helper_prototype = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(Self::isolate(this))),
            allocation_type::kOld,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::ForceSetPrototype(
            Self::isolate(this),
            iterator_helper_prototype,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(iterator_prototype),
        );
        InstallToStringTag(Self::isolate(this), iterator_helper_prototype, c"Iterator Helper".as_ptr());
        SimpleInstallFunction(
            Self::isolate(this),
            iterator_helper_prototype,
            c"next".as_ptr(),
            builtin::IteratorHelperPrototypeNext,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            iterator_helper_prototype,
            c"return".as_ptr(),
            builtin::IteratorHelperPrototypeReturn,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            iterator_prototype,
            c"reduce".as_ptr(),
            builtin::IteratorPrototypeReduce,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            iterator_prototype,
            c"toArray".as_ptr(),
            builtin::IteratorPrototypeToArray,
            0,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            iterator_prototype,
            c"forEach".as_ptr(),
            builtin::IteratorPrototypeForEach,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            iterator_prototype,
            c"some".as_ptr(),
            builtin::IteratorPrototypeSome,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            iterator_prototype,
            c"every".as_ptr(),
            builtin::IteratorPrototypeEvery,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            iterator_prototype,
            c"find".as_ptr(),
            builtin::IteratorPrototypeFind,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallGetterSetter_DirectHandle_Name(
            Self::isolate(this),
            iterator_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_to_string_tag_symbol_4730a(factory as *mut FactoryBase<Factory>),
            ),
            builtin::IteratorPrototypeGetToStringTag,
            builtin::IteratorPrototypeSetToStringTag,
        );
        SimpleInstallGetterSetter_DirectHandle_Name(
            Self::isolate(this),
            iterator_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_constructor_string_80644(factory as *mut FactoryBase<Factory>),
            ),
            builtin::IteratorPrototypeGetConstructor,
            builtin::IteratorPrototypeSetConstructor,
        );
        let mut map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            factory,
            instance_types::JS_ITERATOR_MAP_HELPER_TYPE,
            size_of::<JSIteratorMapHelper>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(iterator_helper_prototype),
            true,
        );
        Map::SetConstructor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(iterator_function.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_iterator_map_helper_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        let mut parts = pair_DirectHandle_JSObject_Builtin::__Cr_new_T_T_155_a811d(
            iterator_prototype,
            builtin::IteratorPrototypeMap,
        );
        let base = __Cr_get_T_610_8d36b::<DirectHandle<JSObject>, Builtin>(&raw mut parts);
        let builtin = __Cr_get_T_610_04e97::<DirectHandle<JSObject>, Builtin>(&raw mut parts);
        SimpleInstallFunction(Self::isolate(this), *base, c"map".as_ptr(), *builtin, 1, kAdapt, DONT_ENUM);
        let mut map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            factory,
            instance_types::JS_ITERATOR_FILTER_HELPER_TYPE,
            size_of::<JSIteratorFilterHelper>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(iterator_helper_prototype),
            true,
        );
        Map::SetConstructor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(iterator_function.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_iterator_filter_helper_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        let mut parts_2 = pair_DirectHandle_JSObject_Builtin::__Cr_new_T_T_155_a811d(
            iterator_prototype,
            builtin::IteratorPrototypeFilter,
        );
        let base = __Cr_get_T_610_8d36b::<DirectHandle<JSObject>, Builtin>(&raw mut parts_2);
        let builtin = __Cr_get_T_610_04e97::<DirectHandle<JSObject>, Builtin>(&raw mut parts_2);
        SimpleInstallFunction(Self::isolate(this), *base, c"filter".as_ptr(), *builtin, 1, kAdapt, DONT_ENUM);
        let mut map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            factory,
            instance_types::JS_ITERATOR_TAKE_HELPER_TYPE,
            size_of::<JSIteratorTakeHelper>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(iterator_helper_prototype),
            true,
        );
        Map::SetConstructor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(iterator_function.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_iterator_take_helper_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        let mut parts_3 = pair_DirectHandle_JSObject_Builtin::__Cr_new_T_T_155_a811d(
            iterator_prototype,
            builtin::IteratorPrototypeTake,
        );
        let base = __Cr_get_T_610_8d36b::<DirectHandle<JSObject>, Builtin>(&raw mut parts_3);
        let builtin = __Cr_get_T_610_04e97::<DirectHandle<JSObject>, Builtin>(&raw mut parts_3);
        SimpleInstallFunction(Self::isolate(this), *base, c"take".as_ptr(), *builtin, 1, kAdapt, DONT_ENUM);
        let mut map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            factory,
            instance_types::JS_ITERATOR_DROP_HELPER_TYPE,
            size_of::<JSIteratorDropHelper>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(iterator_helper_prototype),
            true,
        );
        Map::SetConstructor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(iterator_function.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_iterator_drop_helper_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        let mut parts_4 = pair_DirectHandle_JSObject_Builtin::__Cr_new_T_T_155_a811d(
            iterator_prototype,
            builtin::IteratorPrototypeDrop,
        );
        let base = __Cr_get_T_610_8d36b::<DirectHandle<JSObject>, Builtin>(&raw mut parts_4);
        let builtin = __Cr_get_T_610_04e97::<DirectHandle<JSObject>, Builtin>(&raw mut parts_4);
        SimpleInstallFunction(Self::isolate(this), *base, c"drop".as_ptr(), *builtin, 1, kAdapt, DONT_ENUM);
        let mut map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            factory,
            instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE,
            size_of::<JSIteratorFlatMapHelper>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(iterator_helper_prototype),
            true,
        );
        Map::SetConstructor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(iterator_function.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_iterator_flatMap_helper_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        let mut parts_5 = pair_DirectHandle_JSObject_Builtin::__Cr_new_T_T_155_a811d(
            iterator_prototype,
            builtin::IteratorPrototypeFlatMap,
        );
        let base = __Cr_get_T_610_8d36b::<DirectHandle<JSObject>, Builtin>(&raw mut parts_5);
        let builtin = __Cr_get_T_610_04e97::<DirectHandle<JSObject>, Builtin>(&raw mut parts_5);
        SimpleInstallFunction(Self::isolate(this), *base, c"flatMap".as_ptr(), *builtin, 1, kAdapt, DONT_ENUM);
        // TODO(nikolaos, 434977727): Once the --js-iterator-sequencing flag is
        // removed, remove the three lines below.
        Context::set_initial_iterator_helper_prototype(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            iterator_helper_prototype.internal_op_deref_const_6bcd5(),
        );
        Context::set_initial_iterator_function(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            iterator_function.internal_op_deref_const_6bcd5(),
        );
        // -- I t e r a t o r R e s u l t
        let fields = array_DirectHandle_Name_2 {
            __elems_: [
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_value_string_cbbd6(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_done_string_15b91(factory as *mut FactoryBase<Factory>),
                ),
            ],
        };
        let mut map = CreateLiteralObjectMapFromCache::<2, 2>(Self::isolate(this), &raw const fields);
        Context::set_iterator_result_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        // -- W e a k M a p
        let cons = InstallFunction(
            (*this).isolate_,
            global,
            c"WeakMap".as_ptr(),
            instance_types::JS_WEAK_MAP_TYPE,
            size_of::<JSWeakMap>() as i32,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::WeakMapConstructor,
            0,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, cons, Context::JS_WEAK_MAP_FUN_INDEX as i32);
        // Setup %WeakMapPrototype%.
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(cons.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        let weakmap_delete = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"delete".as_ptr(),
            builtin::WeakMapPrototypeDelete,
            1,
            kAdapt,
            DONT_ENUM,
        ));
        Context::set_weakmap_delete(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            weakmap_delete.internal_op_deref_const_6bcd5(),
        );
        let weakmap_get = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"get".as_ptr(),
            builtin::WeakMapPrototypeGet,
            1,
            kAdapt,
            DONT_ENUM,
        ));
        Context::set_weakmap_get(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            weakmap_get.internal_op_deref_const_6bcd5(),
        );
        let weakmap_set = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"set".as_ptr(),
            builtin::WeakMapPrototypeSet,
            2,
            kAdapt,
            DONT_ENUM,
        ));
        // Check that index of "set" function in JSWeakCollection is correct.
        Context::set_weakmap_set(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            weakmap_set.internal_op_deref_const_6bcd5(),
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"has".as_ptr(),
            builtin::WeakMapPrototypeHas,
            1,
            kAdapt,
            DONT_ENUM,
        );
        InstallToStringTag((*this).isolate_, prototype, c"WeakMap".as_ptr());
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getOrInsert".as_ptr(),
            builtin::WeakMapPrototypeGetOrInsert,
            2,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"getOrInsertComputed".as_ptr(),
            builtin::WeakMapPrototypeGetOrInsertComputed,
            2,
            kAdapt,
            DONT_ENUM,
        );
        Context::set_initial_weakmap_prototype_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            HeapObject::map(prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        );
        // -- W e a k S e t
        let cons = InstallFunction(
            (*this).isolate_,
            global,
            c"WeakSet".as_ptr(),
            instance_types::JS_WEAK_SET_TYPE,
            size_of::<JSWeakSet>() as i32,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::WeakSetConstructor,
            0,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, cons, Context::JS_WEAK_SET_FUN_INDEX as i32);
        // Setup %WeakSetPrototype%.
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(cons.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"delete".as_ptr(),
            builtin::WeakSetPrototypeDelete,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"has".as_ptr(),
            builtin::WeakSetPrototypeHas,
            1,
            kAdapt,
            DONT_ENUM,
        );
        let weakset_add = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"add".as_ptr(),
            builtin::WeakSetPrototypeAdd,
            1,
            kAdapt,
            DONT_ENUM,
        ));
        // Check that index of "add" function in JSWeakCollection is correct.
        Context::set_weakset_add(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            weakset_add.internal_op_deref_const_6bcd5(),
        );
        InstallToStringTag_DirectHandle_String_(
            (*this).isolate_,
            prototype,
            DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"WeakSet".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            )),
        );
        Context::set_initial_weakset_prototype_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            HeapObject::map(prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        );
        // -- P r o x y
        Self::CreateJSProxyMaps(this);
        // Proxy function map has prototype slot for storing initial map but does
        // not have a prototype property.
        let proxy_function_map = Factory::CreateFunctionMap(
            factory,
            FUNCTION_WITHOUT_PROTOTYPE,
            MaybeDirectHandle::<JSFunction>::new_T_259::<JSFunction>(empty_function),
        );
        Map::SetConstructor(
            proxy_function_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                Context::function_function(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                )
                .base
                .base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        Map::set_is_constructor(proxy_function_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        let name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_Proxy_string_452b7(factory as *mut FactoryBase<Factory>),
        );
        let proxy_function = CreateFunctionForBuiltin(
            Self::isolate(this),
            name,
            proxy_function_map,
            builtin::ProxyConstructor,
            2,
            kAdapt,
        );
        Map::SetConstructor(
            Isolate::proxy_map((*this).isolate_).internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(proxy_function.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_proxy_function(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            proxy_function.internal_op_deref_const_6bcd5(),
        );
        JSObject::AddProperty_DirectHandle_Name(
            (*this).isolate_,
            global,
            DirectHandle::<Name>::new_T_669::<String_>(name),
            DirectHandle::<Object>::new_T_669::<JSFunction>(proxy_function),
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(proxy_function),
            c"revocable".as_ptr(),
            builtin::ProxyRevocable,
            2,
            kAdapt,
            DONT_ENUM,
        );
        // -- R e f l e c t
        let reflect_string = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Reflect".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ));
        let reflect = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function((*this).isolate_)),
            allocation_type::kOld,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::AddProperty_DirectHandle_Name(
            (*this).isolate_,
            global,
            DirectHandle::<Name>::new_T_669::<String_>(reflect_string),
            DirectHandle::<Object>::new_T_669::<JSObject>(reflect),
            DONT_ENUM,
        );
        InstallToStringTag_DirectHandle_String_((*this).isolate_, reflect, reflect_string);
        SimpleInstallFunction(
            (*this).isolate_,
            reflect,
            c"defineProperty".as_ptr(),
            builtin::ReflectDefineProperty,
            3,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            reflect,
            c"deleteProperty".as_ptr(),
            builtin::ReflectDeleteProperty,
            2,
            kAdapt,
            DONT_ENUM,
        );
        let apply = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            reflect,
            c"apply".as_ptr(),
            builtin::ReflectApply,
            3,
            kDontAdapt,
            DONT_ENUM,
        ));
        Context::set_reflect_apply(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            apply.internal_op_deref_const_6bcd5(),
        );
        let construct = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            (*this).isolate_,
            reflect,
            c"construct".as_ptr(),
            builtin::ReflectConstruct,
            2,
            kDontAdapt,
            DONT_ENUM,
        ));
        Context::set_reflect_construct(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            construct.internal_op_deref_const_6bcd5(),
        );
        SimpleInstallFunction(
            (*this).isolate_,
            reflect,
            c"get".as_ptr(),
            builtin::ReflectGet,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            reflect,
            c"getOwnPropertyDescriptor".as_ptr(),
            builtin::ReflectGetOwnPropertyDescriptor,
            2,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            reflect,
            c"getPrototypeOf".as_ptr(),
            builtin::ReflectGetPrototypeOf,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction((*this).isolate_, reflect, c"has".as_ptr(), builtin::ReflectHas, 2, kAdapt, DONT_ENUM);
        SimpleInstallFunction(
            (*this).isolate_,
            reflect,
            c"isExtensible".as_ptr(),
            builtin::ReflectIsExtensible,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            reflect,
            c"ownKeys".as_ptr(),
            builtin::ReflectOwnKeys,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            reflect,
            c"preventExtensions".as_ptr(),
            builtin::ReflectPreventExtensions,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            reflect,
            c"set".as_ptr(),
            builtin::ReflectSet,
            3,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            reflect,
            c"setPrototypeOf".as_ptr(),
            builtin::ReflectSetPrototypeOf,
            2,
            kAdapt,
            DONT_ENUM,
        );
        // --- B o u n d F u n c t i o n
        let mut map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            factory,
            instance_types::JS_BOUND_FUNCTION_TYPE,
            JSBoundFunction::kHeaderSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        Map::SetConstructor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                Context::object_function(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                )
                .base
                .base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        Map::set_is_callable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::new_T_669::<JSFunction>(empty_function),
            true,
        );
        let roc_attribs = DONT_ENUM | READ_ONLY;
        Map::EnsureDescriptorSlack((*this).isolate_, map, 2);
        // length
        let mut d = Descriptor::AccessorConstant(
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<AccessorInfo>(Factory::bound_function_length_accessor(
                factory,
            )),
            roc_attribs,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // name
        let mut d = Descriptor::AccessorConstant(
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_name_string_1aaa9(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<AccessorInfo>(Factory::bound_function_name_accessor(
                factory,
            )),
            roc_attribs,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        Context::set_bound_function_without_constructor_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
            (*this).isolate_,
            map,
            c"IsConstructor".as_ptr(),
            SPECIAL_TRANSITION,
        ));
        Map::set_is_constructor(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        Context::set_bound_function_with_constructor_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        // -- F i n a l i z a t i o n R e g i s t r y
        let finalization_registry_fun = InstallFunction_DirectHandle_String_(
            (*this).isolate_,
            global,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_FinalizationRegistry_string_97d8a(
                    factory as *mut FactoryBase<Factory>,
                ),
            ),
            instance_types::JS_FINALIZATION_REGISTRY_TYPE,
            JSFinalizationRegistry::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::FinalizationRegistryConstructor,
            1,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto(
            (*this).isolate_,
            finalization_registry_fun,
            Context::JS_FINALIZATION_REGISTRY_FUNCTION_INDEX as i32,
        );
        let finalization_registry_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(
                    finalization_registry_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        InstallToStringTag_DirectHandle_String_(
            (*this).isolate_,
            finalization_registry_prototype,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_FinalizationRegistry_string_97d8a(
                    factory as *mut FactoryBase<Factory>,
                ),
            ),
        );
        SimpleInstallFunction(
            (*this).isolate_,
            finalization_registry_prototype,
            c"register".as_ptr(),
            builtin::FinalizationRegistryRegister,
            2,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            finalization_registry_prototype,
            c"unregister".as_ptr(),
            builtin::FinalizationRegistryUnregister,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        // -- W e a k R e f
        let weak_ref_fun = InstallFunction(
            (*this).isolate_,
            global,
            c"WeakRef".as_ptr(),
            instance_types::JS_WEAK_REF_TYPE,
            size_of::<JSWeakRef>() as i32,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::WeakRefConstructor,
            1,
            kDontAdapt,
        );
        InstallWithIntrinsicDefaultProto((*this).isolate_, weak_ref_fun, Context::JS_WEAK_REF_FUNCTION_INDEX as i32);
        let weak_ref_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(weak_ref_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        InstallToStringTag_DirectHandle_String_(
            (*this).isolate_,
            weak_ref_prototype,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_WeakRef_string_4ca72(factory as *mut FactoryBase<Factory>),
            ),
        );
        SimpleInstallFunction(
            (*this).isolate_,
            weak_ref_prototype,
            c"deref".as_ptr(),
            builtin::WeakRefDeref,
            0,
            kAdapt,
            DONT_ENUM,
        );
        // --- sloppy arguments map
        let arguments_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_Arguments_string_04072(factory as *mut FactoryBase<Factory>),
        );
        let function = CreateFunctionForBuiltinWithPrototype(
            Self::isolate(this),
            arguments_string,
            builtin::Illegal,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<JSObject>(
                Isolate::initial_object_prototype(Self::isolate(this)),
            ),
            instance_types::JS_ARGUMENTS_OBJECT_TYPE,
            JSSloppyArgumentsObject::kSize,
            2,
            MUTABLE,
            0,
            kDontAdapt,
        );
        let mut map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            Self::isolate(this),
        );
        // Create the descriptor array for the arguments object.
        Map::EnsureDescriptorSlack((*this).isolate_, map, 2);
        // length
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(factory as *mut FactoryBase<Factory>),
            ),
            JSSloppyArgumentsObject::kLengthOffset,
            DONT_ENUM,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // callee
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_callee_string_0d67c(factory as *mut FactoryBase<Factory>),
            ),
            JSSloppyArgumentsObject::kCalleeOffset,
            DONT_ENUM,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // @@iterator method is added later.

        Context::set_sloppy_arguments_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        // --- fast and slow aliased arguments map
        let mut map = DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::sloppy_arguments_map((*this).isolate_));
        map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
            (*this).isolate_,
            map,
            c"FastAliasedArguments".as_ptr(),
            SPECIAL_TRANSITION,
        ));
        Map::set_elements_kind(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            FAST_SLOPPY_ARGUMENTS_ELEMENTS,
        );
        Context::set_fast_aliased_arguments_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
            (*this).isolate_,
            map,
            c"SlowAliasedArguments".as_ptr(),
            SPECIAL_TRANSITION,
        ));
        Map::set_elements_kind(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            SLOW_SLOPPY_ARGUMENTS_ELEMENTS,
        );
        Context::set_slow_aliased_arguments_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        // --- strict mode arguments map
        let attributes = DONT_ENUM | DONT_DELETE | READ_ONLY;
        // Create the ThrowTypeError function.
        let callee = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewAccessorPair_f605e(factory as *mut FactoryBase<Factory>),
        );
        let poison = Self::GetThrowTypeErrorIntrinsic(this);
        // Install the ThrowTypeError function.
        AccessorPair::set_getter(
            callee.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(poison.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        AccessorPair::set_setter(
            callee.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(poison.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        // Create the map. Allocate one in-object field for length.
        let mut map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            factory,
            instance_types::JS_ARGUMENTS_OBJECT_TYPE,
            JSStrictArgumentsObject::kSize,
            PACKED_ELEMENTS,
            1,
            allocation_type::kMap,
        ));
        // Create the descriptor array for the arguments object.
        Map::EnsureDescriptorSlack((*this).isolate_, map, 2);
        // length
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(factory as *mut FactoryBase<Factory>),
            ),
            JSStrictArgumentsObject::kLengthOffset,
            DONT_ENUM,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // callee
        let mut d = Descriptor::AccessorConstant(
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_callee_string_0d67c(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<AccessorPair>(callee),
            attributes,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // @@iterator method is added later.

        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::internal_new_T_674_84c5b::<JSObject>(Isolate::initial_object_prototype(
                (*this).isolate_,
            )),
            true,
        );
        // Copy constructor from the sloppy arguments boilerplate.
        Map::SetConstructor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Map::GetConstructor(
                Context::sloppy_arguments_map(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                )
                .op_arrow(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_strict_arguments_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        // --- context extension
        // Create a function for the context extension objects.
        let context_extension_fun = CreateFunction_DirectHandle_String_(
            (*this).isolate_,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
            ),
            instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE,
            JSObject::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::Illegal,
            0,
            kDontAdapt,
        );
        Context::set_context_extension_function(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            context_extension_fun.internal_op_deref_const_6bcd5(),
        );
        // Set up the call-as-function delegate.
        let delegate = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleCreateFunction(
            (*this).isolate_,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
            ),
            builtin::HandleApiCallAsFunctionDelegate,
            0,
            kDontAdapt,
        ));
        Context::set_call_as_function_delegate(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            delegate.internal_op_deref_const_6bcd5(),
        );
        // Set up the call-as-constructor delegate.
        let delegate = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleCreateFunction(
            (*this).isolate_,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
            ),
            builtin::HandleApiCallAsConstructorDelegate,
            0,
            kDontAdapt,
        ));
        Context::set_call_as_constructor_delegate(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            delegate.internal_op_deref_const_6bcd5(),
        );
        // -- D i s p o s a b l e S t a c k
        let js_disposable_stack_map =
            DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
                factory,
                instance_types::JS_DISPOSABLE_STACK_BASE_TYPE,
                size_of::<JSDisposableStackBase>() as i32,
                TERMINAL_FAST_ELEMENTS_KIND,
                0,
                allocation_type::kMap,
            ));
        Map::SetConstructor(
            js_disposable_stack_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                Context::object_function(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                )
                .base
                .base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_js_disposable_stack_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            js_disposable_stack_map.internal_op_deref_const_6bcd5(),
        );
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::MapDetails(
                Isolate::v8_file_logger(Self::isolate(this)),
                js_disposable_stack_map.internal_op_deref_const_6bcd5(),
            );
        }
        // SyncDisposableStack
        let disposable_stack_function = InstallFunction(
            Self::isolate(this),
            global,
            c"DisposableStack".as_ptr(),
            instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE,
            size_of::<JSSyncDisposableStack>() as i32,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::DisposableStackConstructor,
            0,
            kDontAdapt,
        );
        let sync_disposable_stack_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(
                    disposable_stack_function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        InstallWithIntrinsicDefaultProto(
            Self::isolate(this),
            disposable_stack_function,
            Context::JS_DISPOSABLE_STACK_FUNCTION_INDEX as i32,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            sync_disposable_stack_prototype,
            c"use".as_ptr(),
            builtin::DisposableStackPrototypeUse,
            1,
            kAdapt,
            DONT_ENUM,
        );
        let dispose = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            Self::isolate(this),
            sync_disposable_stack_prototype,
            c"dispose".as_ptr(),
            builtin::DisposableStackPrototypeDispose,
            0,
            kAdapt,
            DONT_ENUM,
        ));
        JSObject::AddProperty_DirectHandle_Name(
            Self::isolate(this),
            sync_disposable_stack_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_dispose_symbol_1d9dd(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<JSFunction>(dispose),
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            sync_disposable_stack_prototype,
            c"adopt".as_ptr(),
            builtin::DisposableStackPrototypeAdopt,
            2,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            sync_disposable_stack_prototype,
            c"defer".as_ptr(),
            builtin::DisposableStackPrototypeDefer,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            sync_disposable_stack_prototype,
            c"move".as_ptr(),
            builtin::DisposableStackPrototypeMove,
            0,
            kAdapt,
            DONT_ENUM,
        );
        InstallToStringTag(Self::isolate(this), sync_disposable_stack_prototype, c"DisposableStack".as_ptr());
        SimpleInstallGetter(
            Self::isolate(this),
            sync_disposable_stack_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_disposed_string_4865c(factory as *mut FactoryBase<Factory>),
            ),
            builtin::DisposableStackPrototypeGetDisposed,
            kAdapt,
        );
        // AsyncDisposableStack
        let async_disposable_stack_function = InstallFunction(
            Self::isolate(this),
            global,
            c"AsyncDisposableStack".as_ptr(),
            instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE,
            size_of::<JSAsyncDisposableStack>() as i32,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::AsyncDisposableStackConstructor,
            0,
            kDontAdapt,
        );
        let async_disposable_stack_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(
                    async_disposable_stack_function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        InstallWithIntrinsicDefaultProto(
            Self::isolate(this),
            async_disposable_stack_function,
            Context::JS_ASYNC_DISPOSABLE_STACK_FUNCTION_INDEX as i32,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            async_disposable_stack_prototype,
            c"use".as_ptr(),
            builtin::AsyncDisposableStackPrototypeUse,
            1,
            kAdapt,
            DONT_ENUM,
        );
        let dispose_async = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            Self::isolate(this),
            async_disposable_stack_prototype,
            c"disposeAsync".as_ptr(),
            builtin::AsyncDisposableStackPrototypeDisposeAsync,
            0,
            kAdapt,
            DONT_ENUM,
        ));
        JSObject::AddProperty_DirectHandle_Name(
            Self::isolate(this),
            async_disposable_stack_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_async_dispose_symbol_1c5c8(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<JSFunction>(dispose_async),
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            async_disposable_stack_prototype,
            c"adopt".as_ptr(),
            builtin::AsyncDisposableStackPrototypeAdopt,
            2,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            async_disposable_stack_prototype,
            c"defer".as_ptr(),
            builtin::AsyncDisposableStackPrototypeDefer,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            async_disposable_stack_prototype,
            c"move".as_ptr(),
            builtin::AsyncDisposableStackPrototypeMove,
            0,
            kAdapt,
            DONT_ENUM,
        );
        InstallToStringTag(Self::isolate(this), async_disposable_stack_prototype, c"AsyncDisposableStack".as_ptr());
        SimpleInstallGetter(
            Self::isolate(this),
            async_disposable_stack_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_disposed_string_4865c(factory as *mut FactoryBase<Factory>),
            ),
            builtin::AsyncDisposableStackPrototypeGetDisposed,
            kAdapt,
        );
        // Add symbols to iterator prototypes
        let iterator_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            Context::initial_iterator_prototype(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            Self::isolate(this),
        );
        InstallFunctionAtSymbol(
            Self::isolate(this),
            iterator_prototype,
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_dispose_symbol_1d9dd(
                factory as *mut FactoryBase<Factory>,
            )),
            c"[Symbol.dispose]".as_ptr(),
            builtin::IteratorPrototypeDispose,
            0,
            kAdapt,
            DONT_ENUM,
        );
        let async_iterator_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            Context::initial_async_iterator_prototype(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            Self::isolate(this),
        );
        InstallFunctionAtSymbol(
            Self::isolate(this),
            async_iterator_prototype,
            DirectHandle::<Symbol>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_async_dispose_symbol_1c5c8(factory as *mut FactoryBase<Factory>),
            ),
            c"[Symbol.asyncDispose]".as_ptr(),
            builtin::AsyncIteratorPrototypeAsyncDispose,
            0,
            kAdapt,
            DONT_ENUM,
        );
    }

    pub unsafe fn InstallTypedArray(
        this: *mut Self,
        name: *const i8,
        elements_kind: ElementsKind,
        constructor_type: InstanceType,
        rab_gsab_initial_map_index: i32,
    ) -> DirectHandle<JSFunction> {
        let global = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSGlobalObject>(
                NativeContext::global_object(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
            ),
            Self::isolate(this),
        );
        let typed_array_prototype =
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Isolate::typed_array_prototype(Self::isolate(this)));
        let typed_array_function =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::typed_array_function(Self::isolate(this)));
        let result = InstallFunction(
            Self::isolate(this),
            global,
            name,
            instance_types::JS_TYPED_ARRAY_TYPE,
            JSTypedArray::kSizeWithEmbedderFields,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            builtin::TypedArrayConstructor,
            3,
            kDontAdapt,
        );
        Map::set_elements_kind(
            JSFunction::initial_map(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            elements_kind,
        );
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut JSObject::SetPrototype(
                Self::isolate(this),
                DirectHandle::<JSObject>::new_T_669::<JSFunction>(result),
                DirectHandle::<Object>::new_T_669::<JSFunction>(typed_array_function),
                false,
                kDontThrow
            )),
            V8_Fatal,
            c"JSObject::SetPrototype(isolate(), result, typed_array_function, false, kDontThrow) .FromJust()"
        );
        let bytes_per_element = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(
            Smi::FromInt(1i32.wrapping_shl(ElementsKindToShiftSize(elements_kind) as u32)),
            Self::isolate(this),
        );
        InstallConstant(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(result),
            c"BYTES_PER_ELEMENT".as_ptr(),
            DirectHandle::<Object>::new_T_669::<Smi>(bytes_per_element),
        );
        // TODO(v8:11256, ishell): given the granularity of typed array constructor
        // protectors, consider creating only one constructor instance type for all
        // typed array constructors.
        SetConstructorInstanceType((*this).isolate_, result, constructor_type);
        // Setup prototype object.
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSObject>(
                JSFunction::prototype(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut JSObject::SetPrototype(
                Self::isolate(this),
                prototype,
                DirectHandle::<Object>::new_T_669::<JSObject>(typed_array_prototype),
                false,
                kDontThrow
            )),
            V8_Fatal,
            c"JSObject::SetPrototype(isolate(), prototype, typed_array_prototype, false, kDontThrow) .FromJust()"
        );
        let _cmp = CmpNEImpl_usize_usize(
            HeapObject::map(prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .base
                .base
                .ptr(),
            HeapObject::map(
                Isolate::initial_object_prototype((*this).isolate_).internal_op_arrow_const_e867b().op_arrow()
                    as *const HeapObject,
            )
            .base
            .base
            .ptr(),
        );
        rt::check!(_cmp, V8_Fatal, c"prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()");
        Map::set_instance_type(
            HeapObject::map(prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
            instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE,
        );
        InstallConstant(
            Self::isolate(this),
            prototype,
            c"BYTES_PER_ELEMENT".as_ptr(),
            DirectHandle::<Object>::new_T_669::<Smi>(bytes_per_element),
        );
        // RAB / GSAB backed TypedArrays don't have separate constructors, but they
        // have their own maps. Create the corresponding map here.
        let rab_gsab_initial_map =
            DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
                Self::factory(this),
                instance_types::JS_TYPED_ARRAY_TYPE,
                JSTypedArray::kSizeWithEmbedderFields,
                GetCorrespondingRabGsabElementsKind(elements_kind),
                0,
                allocation_type::kMap,
            ));
        Map::SetConstructor(
            rab_gsab_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        NativeContext::set(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            rab_gsab_initial_map_index,
            Tagged_Object::new_TaggedImpl_1_usize(rab_gsab_initial_map.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
        Map::SetPrototype(
            Self::isolate(this),
            rab_gsab_initial_map,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(prototype),
            true,
        );
        result
    }

    pub unsafe fn InitializeExperimentalGlobal(this: *mut Self) {
        Self::InitializeGlobal_harmony_import_attributes(this);
        Self::InitializeGlobal_harmony_temporal(this);
        Self::InitializeGlobal_js_esm_ns_reexport(this);
        Self::InitializeGlobal_js_iterator_join(this);
        Self::InitializeGlobal_js_iterator_sequencing(this);
        Self::InitializeGlobal_js_joint_iteration(this);
        Self::InitializeGlobal_js_pr_3883(this);
        Self::InitializeGlobal_js_iterator_includes(this);
        Self::InitializeGlobal_js_import_text(this);
        Self::InitializeGlobal_js_immutable_arraybuffer(this);
        Self::InitializeGlobal_js_import_bytes(this);
        Self::InitializeGlobal_js_defer_import_eval(this);
        Self::InitializeGlobal_js_regexp_buffer_boundaries(this);
        Self::InitializeGlobal_harmony_shadow_realm(this);
        Self::InitializeGlobal_harmony_intl_best_fit_matcher(this);
        Self::InitializeGlobal_js_decorators(this);
        Self::InitializeGlobal_js_source_phase_imports(this);
        Self::InitializeGlobal_regexp_linear_flag(this);
        Self::InitializeGlobal_sharedarraybuffer(this);
        Self::InitializeGlobal_queueMicrotask(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCallScope {
    pub top: *mut ThreadLocalTop,
    pub previous_stack_height_: usize,
}

impl rt::Destroy for TryCallScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TryCallScope) { TryCallScope::dtor(this) }
}

impl TryCallScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).top = Isolate::thread_local_top(isolate);
        ThreadLocalTop::IncrementCallDepth_1_TryCallScope((*this).top, this);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadLocalTop::DecrementCallDepth_TryCallScope((*this).top, this); }
}

impl Genesis {
    pub unsafe fn CompileExtension(isolate: *mut Isolate, extension: *mut Extension) -> bool {
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut function_info = DirectHandle::<SharedFunctionInfo>::new();
        // TODO(crbug.com/562847435): Make v8::Extension::source() non-const to avoid
        // the const_cast.
        let source = Factory::NewExternalStringFromOneByte(
            Isolate::factory(isolate),
            Extension::source(extension) as *mut String__ExternalOneByteStringResource,
        )
        .ToHandleChecked();
        // If we can't find the function in the cache, we compile a new
        // function and insert it into the cache.
        let name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Extension::name(extension));
        let cache = Bootstrapper::extensions_cache(Isolate::bootstrapper(isolate));
        let context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(Isolate::context(isolate), isolate);
        if !SourceCodeCache::Lookup(cache, isolate, name, &raw mut function_info) {
            let script_name = Factory::NewStringFromUtf8(factory, name, allocation_type::kYoung).ToHandleChecked();
            let mut compilation_details = ScriptCompiler_CompilationDetails::new();
            let maybe_function_info = Compiler::GetSharedFunctionInfoForScriptWithExtension(
                isolate,
                source,
                &ScriptDetails::new_Handle_Object(
                    Handle::<Object>::new_T_172::<String_>(script_name),
                    ScriptOriginOptions::new_bool(false, false, false, false),
                ),
                extension,
                ScriptCompiler::kNoCompileOptions,
                EXTENSION_CODE,
                &raw mut compilation_details,
            );
            if !maybe_function_info.internal_ToHandle_T_const_282_87837(&raw mut function_info) {
                return false;
            }
            SourceCodeCache::Add(cache, isolate, name, function_info);
        }
        // Set up the function context. Conceptually, we should clone the
        // function before overwriting the context but since we're in a
        // single-threaded environment it is not strictly necessary.
        let fun: DirectHandle<JSFunction> = {
            rt::local!(t_1, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(t_1, isolate, function_info, context);
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory_JSFunctionBuilder::Build(t_1))
        };
        // Call function using either the runtime object or the global
        // object as the receiver. Provide no parameters.
        let receiver =
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSGlobalObject>(Isolate::global_object(isolate));
        let host_defined_options = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        rt::local!(try_call_scope, TryCallScope);
        TryCallScope::ctor(try_call_scope, isolate);
        let _try_call_scope = rt::guard(try_call_scope);
        // Blink generally assumes that context creation (where extension compilation
        // is part) cannot be interrupted.
        rt::local!(postpone, PostponeInterruptsScope);
        PostponeInterruptsScope::ctor(postpone, isolate, StackGuard::ALL_INTERRUPTS);
        let _postpone = rt::guard(postpone);
        !Execution::TryCallScript(isolate, fun, receiver, host_defined_options).is_null()
    }

    pub unsafe fn InitializeIteratorFunctions(this: *mut Self) {
        let isolate = (*this).isolate_;
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let native_context = DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate));
        let iterator_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            Context::initial_iterator_prototype(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
            isolate,
        );
        // -- G e n e r a t o r
        let iter = PrototypeIterator::new(
            isolate,
            Context::generator_function_map(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
            PrototypeIterator::END_AT_NULL,
        );
        let generator_function_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            PrototypeIterator::GetCurrent::<JSObject>(&raw const iter),
            isolate,
        );
        let generator_function_function = CreateFunction(
            isolate,
            c"GeneratorFunction".as_ptr(),
            instance_types::JS_FUNCTION_TYPE,
            JSFunctionWithPrototype::kMinSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::new_T_669::<JSObject>(generator_function_prototype),
            builtin::GeneratorFunctionConstructor,
            1,
            kDontAdapt,
        );
        JSFunction::set_prototype_or_initial_map(
            generator_function_function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_351e1::<Union_JSReceiver_Map_Tuple2_TheHole, Tagged_HeapObject>::internal_new_T_674_418ab::<
                Map,
            >(Context::generator_function_map(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            )),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        InstallWithIntrinsicDefaultProto(
            isolate,
            generator_function_function,
            Context::GENERATOR_FUNCTION_FUNCTION_INDEX as i32,
        );
        JSObject::ForceSetPrototype(
            isolate,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(generator_function_function),
            DirectHandle_JSPrototype::internal_new_T_674_84c5b::<JSFunction>(Isolate::function_function(isolate)),
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            generator_function_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_constructor_string_80644(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<JSFunction>(generator_function_function),
            DONT_ENUM | READ_ONLY,
        );
        Map::SetConstructor(
            Context::generator_function_map(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            )
            .op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                generator_function_function.internal_op_deref_const_6bcd5().base.base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        Map::SetConstructor(
            Context::generator_function_with_name_map(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            )
            .op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                generator_function_function.internal_op_deref_const_6bcd5().base.base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        // -- A s y n c G e n e r a t o r
        let iter = PrototypeIterator::new(
            isolate,
            Context::async_generator_function_map(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
            PrototypeIterator::END_AT_NULL,
        );
        let async_generator_function_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            PrototypeIterator::GetCurrent::<JSObject>(&raw const iter),
            isolate,
        );
        let async_generator_function_function = CreateFunction(
            isolate,
            c"AsyncGeneratorFunction".as_ptr(),
            instance_types::JS_FUNCTION_TYPE,
            JSFunctionWithPrototype::kMinSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::new_T_669::<JSObject>(async_generator_function_prototype),
            builtin::AsyncGeneratorFunctionConstructor,
            1,
            kDontAdapt,
        );
        JSFunction::set_prototype_or_initial_map(
            async_generator_function_function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_351e1::<Union_JSReceiver_Map_Tuple2_TheHole, Tagged_HeapObject>::internal_new_T_674_418ab::<
                Map,
            >(Context::async_generator_function_map(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            )),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        InstallWithIntrinsicDefaultProto(
            isolate,
            async_generator_function_function,
            Context::ASYNC_GENERATOR_FUNCTION_FUNCTION_INDEX as i32,
        );
        JSObject::ForceSetPrototype(
            isolate,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(async_generator_function_function),
            DirectHandle_JSPrototype::internal_new_T_674_84c5b::<JSFunction>(Isolate::function_function(isolate)),
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            async_generator_function_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_constructor_string_80644(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<JSFunction>(async_generator_function_function),
            DONT_ENUM | READ_ONLY,
        );
        Map::SetConstructor(
            Context::async_generator_function_map(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            )
            .op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                async_generator_function_function.internal_op_deref_const_6bcd5().base.base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        Map::SetConstructor(
            Context::async_generator_function_with_name_map(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            )
            .op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                async_generator_function_function.internal_op_deref_const_6bcd5().base.base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        // -- S e t I t e r a t o r
        // Setup %SetIteratorPrototype%.
        let prototype = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kOld,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::ForceSetPrototype(
            isolate,
            prototype,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(iterator_prototype),
        );
        InstallToStringTag_DirectHandle_String_(
            isolate,
            prototype,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_SetIterator_string_0ae86(factory as *mut FactoryBase<Factory>),
            ),
        );
        // Install the next function on the {prototype}.
        InstallFunctionWithBuiltinId(
            isolate,
            prototype,
            c"next".as_ptr(),
            builtin::SetIteratorPrototypeNext,
            0,
            kAdapt,
        );
        Context::set_initial_set_iterator_prototype(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            prototype.internal_op_deref_const_6bcd5(),
        );
        let _cmp = CmpNEImpl_usize_usize(
            HeapObject::map(prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .base
                .base
                .ptr(),
            HeapObject::map(
                Isolate::initial_object_prototype((*this).isolate_).internal_op_arrow_const_e867b().op_arrow()
                    as *const HeapObject,
            )
            .base
            .base
            .ptr(),
        );
        rt::check!(_cmp, V8_Fatal, c"prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()");
        Map::set_instance_type(
            HeapObject::map(prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
            instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE,
        );
        // Setup SetIterator constructor.
        let set_iterator_function = CreateFunction(
            isolate,
            c"SetIterator".as_ptr(),
            instance_types::JS_SET_VALUE_ITERATOR_TYPE,
            JSCollectionIterator::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::new_T_669::<JSObject>(prototype),
            builtin::Illegal,
            0,
            kDontAdapt,
        );
        SharedFunctionInfo::set_native(
            JSFunction::shared(set_iterator_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            false,
        );
        let set_value_iterator_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(set_iterator_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        Context::set_set_value_iterator_map(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            set_value_iterator_map.internal_op_deref_const_6bcd5(),
        );
        let set_key_value_iterator_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
            isolate,
            set_value_iterator_map,
            c"JS_SET_KEY_VALUE_ITERATOR_TYPE".as_ptr(),
            SPECIAL_TRANSITION,
        ));
        Map::set_instance_type(
            set_key_value_iterator_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE,
        );
        Context::set_set_key_value_iterator_map(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            set_key_value_iterator_map.internal_op_deref_const_6bcd5(),
        );
        // -- M a p I t e r a t o r
        // Setup %MapIteratorPrototype%.
        let prototype = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kOld,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::ForceSetPrototype(
            isolate,
            prototype,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(iterator_prototype),
        );
        InstallToStringTag_DirectHandle_String_(
            isolate,
            prototype,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_MapIterator_string_b6979(factory as *mut FactoryBase<Factory>),
            ),
        );
        // Install the next function on the {prototype}.
        InstallFunctionWithBuiltinId(
            isolate,
            prototype,
            c"next".as_ptr(),
            builtin::MapIteratorPrototypeNext,
            0,
            kAdapt,
        );
        Context::set_initial_map_iterator_prototype(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            prototype.internal_op_deref_const_6bcd5(),
        );
        let _cmp = CmpNEImpl_usize_usize(
            HeapObject::map(prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .base
                .base
                .ptr(),
            HeapObject::map(
                Isolate::initial_object_prototype((*this).isolate_).internal_op_arrow_const_e867b().op_arrow()
                    as *const HeapObject,
            )
            .base
            .base
            .ptr(),
        );
        rt::check!(_cmp, V8_Fatal, c"prototype->map().ptr() != isolate_->initial_object_prototype()->map().ptr()");
        Map::set_instance_type(
            HeapObject::map(prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
            instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE,
        );
        // Setup MapIterator constructor.
        let map_iterator_function = CreateFunction(
            isolate,
            c"MapIterator".as_ptr(),
            instance_types::JS_MAP_KEY_ITERATOR_TYPE,
            JSCollectionIterator::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::new_T_669::<JSObject>(prototype),
            builtin::Illegal,
            0,
            kDontAdapt,
        );
        SharedFunctionInfo::set_native(
            JSFunction::shared(map_iterator_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            false,
        );
        let map_key_iterator_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(map_iterator_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        Context::set_map_key_iterator_map(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map_key_iterator_map.internal_op_deref_const_6bcd5(),
        );
        let map_key_value_iterator_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
            isolate,
            map_key_iterator_map,
            c"JS_MAP_KEY_VALUE_ITERATOR_TYPE".as_ptr(),
            SPECIAL_TRANSITION,
        ));
        Map::set_instance_type(
            map_key_value_iterator_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE,
        );
        Context::set_map_key_value_iterator_map(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map_key_value_iterator_map.internal_op_deref_const_6bcd5(),
        );
        let map_value_iterator_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
            isolate,
            map_key_iterator_map,
            c"JS_MAP_VALUE_ITERATOR_TYPE".as_ptr(),
            SPECIAL_TRANSITION,
        ));
        Map::set_instance_type(
            map_value_iterator_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            instance_types::JS_MAP_VALUE_ITERATOR_TYPE,
        );
        Context::set_map_value_iterator_map(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map_value_iterator_map.internal_op_deref_const_6bcd5(),
        );
        // -- A s y n c F u n c t i o n
        // Builtin functions for AsyncFunction.
        let iter = PrototypeIterator::new(
            isolate,
            Context::async_function_map(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
            PrototypeIterator::END_AT_NULL,
        );
        let async_function_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            PrototypeIterator::GetCurrent::<JSObject>(&raw const iter),
            isolate,
        );
        let async_function_constructor = CreateFunction(
            isolate,
            c"AsyncFunction".as_ptr(),
            instance_types::JS_FUNCTION_TYPE,
            JSFunctionWithPrototype::kMinSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::new_T_669::<JSObject>(async_function_prototype),
            builtin::AsyncFunctionConstructor,
            1,
            kDontAdapt,
        );
        JSFunction::set_prototype_or_initial_map(
            async_function_constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_351e1::<Union_JSReceiver_Map_Tuple2_TheHole, Tagged_HeapObject>::internal_new_T_674_418ab::<
                Map,
            >(Context::async_function_map(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            )),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        InstallWithIntrinsicDefaultProto(
            isolate,
            async_function_constructor,
            Context::ASYNC_FUNCTION_FUNCTION_INDEX as i32,
        );
        Context::set_async_function_constructor(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            async_function_constructor.internal_op_deref_const_6bcd5(),
        );
        JSObject::ForceSetPrototype(
            isolate,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(async_function_constructor),
            DirectHandle_JSPrototype::internal_new_T_674_84c5b::<JSFunction>(Isolate::function_function(isolate)),
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            async_function_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_constructor_string_80644(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<JSFunction>(async_function_constructor),
            DONT_ENUM | READ_ONLY,
        );
        // Async functions don't have a prototype, but they use generator objects
        // under the hood to model the suspend/resume (in await). Instead of using
        // the "prototype" / initial_map machinery (like for (async) generators),
        // there's one global (per native context) map here that is used for the
        // async function generator objects. These objects never escape to user
        // JavaScript anyways.
        let async_function_object_map =
            DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
                factory,
                instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE,
                size_of::<JSAsyncFunctionObject>() as i32,
                TERMINAL_FAST_ELEMENTS_KIND,
                0,
                allocation_type::kMap,
            ));
        Context::set_async_function_object_map(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            async_function_object_map.internal_op_deref_const_6bcd5(),
        );
        Map::SetConstructor(
            Isolate::async_function_map((*this).isolate_).internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(async_function_constructor.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Map::SetConstructor(
            Isolate::async_function_with_name_map((*this).isolate_).internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(async_function_constructor.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn InitializeCallSiteBuiltins(this: *mut Self) {
        let factory = Isolate::factory(Self::isolate(this));
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        // -- C a l l S i t e
        // Builtin functions for CallSite.

        // CallSites are a special case; the constructor is for our private use
        // only, therefore we set it up as a builtin that throws. Internally, we use
        // CallSiteUtils::Construct to create CallSite objects.

        let callsite_fun = CreateFunction(
            Self::isolate(this),
            c"CallSite".as_ptr(),
            instance_types::JS_OBJECT_TYPE,
            JSObject::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::UnsupportedThrower,
            0,
            kDontAdapt,
        );
        Context::set_callsite_function(
            Isolate::native_context(Self::isolate(this)).internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            callsite_fun.internal_op_deref_const_6bcd5(),
        );
        // Setup CallSite.prototype.
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(callsite_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        let mut infos: [Genesis_InitializeCallSiteBuiltins_FunctionInfo; 22] = [
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"getColumnNumber".as_ptr(),
                id: builtin::CallSitePrototypeGetColumnNumber,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"getEnclosingColumnNumber".as_ptr(),
                id: builtin::CallSitePrototypeGetEnclosingColumnNumber,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"getEnclosingLineNumber".as_ptr(),
                id: builtin::CallSitePrototypeGetEnclosingLineNumber,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"getEvalOrigin".as_ptr(),
                id: builtin::CallSitePrototypeGetEvalOrigin,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"getFileName".as_ptr(),
                id: builtin::CallSitePrototypeGetFileName,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"getFunction".as_ptr(),
                id: builtin::CallSitePrototypeGetFunction,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"getFunctionName".as_ptr(),
                id: builtin::CallSitePrototypeGetFunctionName,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"getLineNumber".as_ptr(),
                id: builtin::CallSitePrototypeGetLineNumber,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"getMethodName".as_ptr(),
                id: builtin::CallSitePrototypeGetMethodName,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"getPosition".as_ptr(),
                id: builtin::CallSitePrototypeGetPosition,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"getPromiseIndex".as_ptr(),
                id: builtin::CallSitePrototypeGetPromiseIndex,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"getScriptNameOrSourceURL".as_ptr(),
                id: builtin::CallSitePrototypeGetScriptNameOrSourceURL,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"getScriptHash".as_ptr(),
                id: builtin::CallSitePrototypeGetScriptHash,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"getThis".as_ptr(),
                id: builtin::CallSitePrototypeGetThis,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"getTypeName".as_ptr(),
                id: builtin::CallSitePrototypeGetTypeName,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"isAsync".as_ptr(),
                id: builtin::CallSitePrototypeIsAsync,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"isConstructor".as_ptr(),
                id: builtin::CallSitePrototypeIsConstructor,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"isEval".as_ptr(),
                id: builtin::CallSitePrototypeIsEval,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"isNative".as_ptr(),
                id: builtin::CallSitePrototypeIsNative,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"isPromiseAll".as_ptr(),
                id: builtin::CallSitePrototypeIsPromiseAll,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"isToplevel".as_ptr(),
                id: builtin::CallSitePrototypeIsToplevel,
            },
            Genesis_InitializeCallSiteBuiltins_FunctionInfo {
                name: c"toString".as_ptr(),
                id: builtin::CallSitePrototypeToString,
            },
        ];
        let attrs = DONT_ENUM | DONT_DELETE | READ_ONLY;
        for info in rt::each_in(&raw mut infos) {
            SimpleInstallFunction(Self::isolate(this), prototype, (*info).name, (*info).id, 0, kAdapt, attrs);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Genesis_InitializeCallSiteBuiltins_FunctionInfo {
    pub name: *const i8,
    pub id: Builtin,
}

impl Genesis {
    pub unsafe fn InitializeConsole(this: *mut Self, extras_binding: DirectHandle<JSObject>) {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let factory = Isolate::factory((*this).isolate_);
        // -- C o n s o l e
        let name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_console_string_a5cce(factory as *mut FactoryBase<Factory>),
        );
        let context =
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context((*this).isolate_));
        let global = DirectHandle::<JSGlobalObject>::internal_new_T_Isolate_ptr_439a9(
            NativeContext::global_object(context.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            Self::isolate(this),
        );
        let info =
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(Factory::NewSharedFunctionInfoForBuiltin(
                factory,
                MaybeDirectHandle::<String_>::new_T_259::<String_>(name),
                builtin::Illegal,
                0,
                kDontAdapt,
                function_kind::kNormalFunction,
            ));
        SharedFunctionInfo::set_language_mode(
            info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            language_mode::kStrict,
        );
        let cons: DirectHandle<JSFunction> = {
            rt::local!(t_1, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                t_1,
                Self::isolate(this),
                info,
                DirectHandle::<Context>::new_T_669::<NativeContext>(context),
            );
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory_JSFunctionBuilder::Build(t_1))
        };
        let empty = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function((*this).isolate_)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSFunction::SetPrototype((*this).isolate_, cons, DirectHandle::<Object>::new_T_669::<JSObject>(empty));
        let console = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            cons,
            allocation_type::kOld,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::AddProperty_DirectHandle_Name(
            (*this).isolate_,
            extras_binding,
            DirectHandle::<Name>::new_T_669::<String_>(name),
            DirectHandle::<Object>::new_T_669::<JSObject>(console),
            DONT_ENUM,
        );
        // TODO(v8:11989): remove this in the next release
        JSObject::AddProperty_DirectHandle_Name(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            DirectHandle::<Object>::new_T_669::<JSObject>(console),
            DONT_ENUM,
        );
        SimpleInstallFunction((*this).isolate_, console, c"debug".as_ptr(), builtin::ConsoleDebug, 0, kDontAdapt, NONE);
        SimpleInstallFunction((*this).isolate_, console, c"error".as_ptr(), builtin::ConsoleError, 0, kDontAdapt, NONE);
        SimpleInstallFunction((*this).isolate_, console, c"info".as_ptr(), builtin::ConsoleInfo, 0, kDontAdapt, NONE);
        SimpleInstallFunction((*this).isolate_, console, c"log".as_ptr(), builtin::ConsoleLog, 0, kDontAdapt, NONE);
        SimpleInstallFunction((*this).isolate_, console, c"warn".as_ptr(), builtin::ConsoleWarn, 0, kDontAdapt, NONE);
        SimpleInstallFunction((*this).isolate_, console, c"dir".as_ptr(), builtin::ConsoleDir, 0, kDontAdapt, NONE);
        SimpleInstallFunction(
            (*this).isolate_,
            console,
            c"dirxml".as_ptr(),
            builtin::ConsoleDirXml,
            0,
            kDontAdapt,
            NONE,
        );
        SimpleInstallFunction((*this).isolate_, console, c"table".as_ptr(), builtin::ConsoleTable, 0, kDontAdapt, NONE);
        SimpleInstallFunction((*this).isolate_, console, c"trace".as_ptr(), builtin::ConsoleTrace, 0, kDontAdapt, NONE);
        SimpleInstallFunction((*this).isolate_, console, c"group".as_ptr(), builtin::ConsoleGroup, 0, kDontAdapt, NONE);
        SimpleInstallFunction(
            (*this).isolate_,
            console,
            c"groupCollapsed".as_ptr(),
            builtin::ConsoleGroupCollapsed,
            0,
            kDontAdapt,
            NONE,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            console,
            c"groupEnd".as_ptr(),
            builtin::ConsoleGroupEnd,
            0,
            kDontAdapt,
            NONE,
        );
        SimpleInstallFunction((*this).isolate_, console, c"clear".as_ptr(), builtin::ConsoleClear, 0, kDontAdapt, NONE);
        SimpleInstallFunction((*this).isolate_, console, c"count".as_ptr(), builtin::ConsoleCount, 0, kDontAdapt, NONE);
        SimpleInstallFunction(
            (*this).isolate_,
            console,
            c"countReset".as_ptr(),
            builtin::ConsoleCountReset,
            0,
            kDontAdapt,
            NONE,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            console,
            c"assert".as_ptr(),
            builtin::FastConsoleAssert,
            0,
            kDontAdapt,
            NONE,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            console,
            c"profile".as_ptr(),
            builtin::ConsoleProfile,
            0,
            kDontAdapt,
            NONE,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            console,
            c"profileEnd".as_ptr(),
            builtin::ConsoleProfileEnd,
            0,
            kDontAdapt,
            NONE,
        );
        SimpleInstallFunction((*this).isolate_, console, c"time".as_ptr(), builtin::ConsoleTime, 0, kDontAdapt, NONE);
        SimpleInstallFunction(
            (*this).isolate_,
            console,
            c"timeLog".as_ptr(),
            builtin::ConsoleTimeLog,
            0,
            kDontAdapt,
            NONE,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            console,
            c"timeEnd".as_ptr(),
            builtin::ConsoleTimeEnd,
            0,
            kDontAdapt,
            NONE,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            console,
            c"timeStamp".as_ptr(),
            builtin::ConsoleTimeStamp,
            0,
            kDontAdapt,
            NONE,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            console,
            c"context".as_ptr(),
            builtin::ConsoleContext,
            1,
            kDontAdapt,
            NONE,
        );
        InstallToStringTag((*this).isolate_, console, c"console".as_ptr());
    }

    pub unsafe fn InitializeGlobal_harmony_import_attributes(this: *mut Self) {}

    pub unsafe fn InitializeGlobal_js_import_text(this: *mut Self) {}

    pub unsafe fn InitializeGlobal_js_regexp_buffer_boundaries(this: *mut Self) {}

    pub unsafe fn InitializeGlobal_js_decorators(this: *mut Self) {}

    pub unsafe fn InitializeGlobal_js_import_bytes(this: *mut Self) {}

    pub unsafe fn InitializeGlobal_harmony_intl_best_fit_matcher(this: *mut Self) {}

    pub unsafe fn InitializeGlobal_js_esm_ns_reexport(this: *mut Self) {}

    pub unsafe fn InitializeGlobal_js_pr_3883(this: *mut Self) {}

    pub unsafe fn InitializeGlobal_js_immutable_arraybuffer(this: *mut Self) {
        if !(*v8_flags.p()).js_immutable_arraybuffer.to_bool() {
            return;
        }
        let array_buffer_fun = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::array_buffer_fun(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
            Self::isolate(this),
        );
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(array_buffer_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        SimpleInstallGetter(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_immutable_string_8710c(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
            builtin::ArrayBufferPrototypeGetImmutable,
            kAdapt,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"transferToImmutable".as_ptr(),
            builtin::ArrayBufferPrototypeTransferToImmutable,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            Self::isolate(this),
            prototype,
            c"sliceToImmutable".as_ptr(),
            builtin::ArrayBufferPrototypeSliceToImmutable,
            2,
            kAdapt,
            DONT_ENUM,
        );
    }

    pub unsafe fn InitializeGlobal_js_iterator_sequencing(this: *mut Self) {
        if !(*v8_flags.p()).js_iterator_sequencing.to_bool() {
            return;
        }
        let iterator_helper_prototype = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSObject>(
            Context::initial_iterator_helper_prototype(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            (*this).isolate_,
        );
        let iterator_function = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSFunction>(
            Context::initial_iterator_function(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            (*this).isolate_,
        );
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            Isolate::factory((*this).isolate_),
            instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE,
            size_of::<JSIteratorConcatHelper>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(iterator_helper_prototype),
            true,
        );
        Map::SetConstructor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(iterator_function.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_iterator_concat_helper_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::MapDetails(Isolate::v8_file_logger((*this).isolate_), map.internal_op_deref_const_6bcd5());
        }
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(iterator_function),
            c"concat".as_ptr(),
            builtin::IteratorConcat,
            0,
            kDontAdapt,
            DONT_ENUM,
        );
    }

    pub unsafe fn InitializeGlobal_js_joint_iteration(this: *mut Self) {
        if !(*v8_flags.p()).js_joint_iteration.to_bool() {
            return;
        }
        let iterator_helper_prototype = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSObject>(
            Context::initial_iterator_helper_prototype(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            (*this).isolate_,
        );
        let iterator_function = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSFunction>(
            Context::initial_iterator_function(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            (*this).isolate_,
        );
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            Isolate::factory((*this).isolate_),
            instance_types::JS_ITERATOR_ZIP_HELPER_TYPE,
            size_of::<JSIteratorZipHelper>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(iterator_helper_prototype),
            true,
        );
        Map::SetConstructor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(iterator_function.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_iterator_zip_helper_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::MapDetails(Isolate::v8_file_logger((*this).isolate_), map.internal_op_deref_const_6bcd5());
        }
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(iterator_function),
            c"zip".as_ptr(),
            builtin::IteratorZip,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            Isolate::factory((*this).isolate_),
            instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE,
            size_of::<JSIteratorZipKeyedHelper>() as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(iterator_helper_prototype),
            true,
        );
        Map::SetConstructor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(iterator_function.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_iterator_zip_keyed_helper_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::MapDetails(Isolate::v8_file_logger((*this).isolate_), map.internal_op_deref_const_6bcd5());
        }
        SimpleInstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(iterator_function),
            c"zipKeyed".as_ptr(),
            builtin::IteratorZipKeyed,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
    }

    pub unsafe fn InitializeGlobal_js_iterator_join(this: *mut Self) {
        if !(*v8_flags.p()).js_iterator_join.to_bool() {
            return;
        }
        let iterator_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            Context::initial_iterator_prototype(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            Self::isolate(this),
        );
        SimpleInstallFunction(
            Self::isolate(this),
            iterator_prototype,
            c"join".as_ptr(),
            builtin::IteratorPrototypeJoin,
            1,
            kAdapt,
            DONT_ENUM,
        );
    }

    pub unsafe fn InitializeGlobal_js_iterator_includes(this: *mut Self) {
        if !(*v8_flags.p()).js_iterator_includes.to_bool() {
            return;
        }
        let iterator_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            Context::initial_iterator_prototype(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            Self::isolate(this),
        );
        SimpleInstallFunction(
            Self::isolate(this),
            iterator_prototype,
            c"includes".as_ptr(),
            builtin::IteratorPrototypeIncludes,
            1,
            kDontAdapt,
            DONT_ENUM,
        );
    }

    pub unsafe fn InitializeGlobal_harmony_shadow_realm(this: *mut Self) {
        if !(*v8_flags.p()).harmony_shadow_realm.to_bool() {
            return;
        }
        let factory = Isolate::factory(Self::isolate(this));
        // -- S h a d o w R e a l m
        // https://tc39.es/ecma262/#sec-shadowrealm-objects
        let global = DirectHandle::<JSGlobalObject>::internal_new_T_Isolate_ptr_439a9(
            NativeContext::global_object(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            Self::isolate(this),
        );
        let shadow_realm_fun = InstallFunction(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global),
            c"ShadowRealm".as_ptr(),
            instance_types::JS_SHADOW_REALM_TYPE,
            size_of::<JSShadowRealm>() as i32,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::ShadowRealmConstructor,
            0,
            kDontAdapt,
        );
        // Setup %ShadowRealmPrototype%.
        let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(shadow_realm_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        InstallToStringTag_DirectHandle_String_(
            (*this).isolate_,
            prototype,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_ShadowRealm_string_2b354(factory as *mut FactoryBase<Factory>),
            ),
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"evaluate".as_ptr(),
            builtin::ShadowRealmPrototypeEvaluate,
            1,
            kAdapt,
            DONT_ENUM,
        );
        SimpleInstallFunction(
            (*this).isolate_,
            prototype,
            c"importValue".as_ptr(),
            builtin::ShadowRealmPrototypeImportValue,
            2,
            kAdapt,
            DONT_ENUM,
        );
        // --- W r a p p e d F u n c t i o n
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            factory,
            instance_types::JS_WRAPPED_FUNCTION_TYPE,
            JSWrappedFunction::kHeaderSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        Map::SetConstructor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                Context::object_function(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                )
                .base
                .base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        Map::set_is_callable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        let empty_function = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            Context::function_prototype(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            Self::isolate(this),
        );
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(empty_function),
            true,
        );
        let roc_attribs = DONT_ENUM | READ_ONLY;
        Map::EnsureDescriptorSlack((*this).isolate_, map, 2);
        // length
        let mut d = Descriptor::AccessorConstant(
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<AccessorInfo>(
                Factory::wrapped_function_length_accessor(factory),
            ),
            roc_attribs,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // name
        let mut d = Descriptor::AccessorConstant(
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_name_string_1aaa9(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<AccessorInfo>(Factory::wrapped_function_name_accessor(
                factory,
            )),
            roc_attribs,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        Context::set_wrapped_function_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        // Internal steps of ShadowRealmImportValue
        let shadow_realm_import_value_rejected =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleCreateFunction(
                Self::isolate(this),
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
                ),
                builtin::ShadowRealmImportValueRejected,
                1,
                kAdapt,
            ));
        SharedFunctionInfo::set_native(
            JSFunction::shared(
                shadow_realm_import_value_rejected.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
            .op_arrow(),
            false,
        );
        Context::set_shadow_realm_import_value_rejected(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            shadow_realm_import_value_rejected.internal_op_deref_const_6bcd5(),
        );
    }

    pub unsafe fn InitializeGlobal_sharedarraybuffer(this: *mut Self) {
        if (*v8_flags.p()).enable_sharedarraybuffer_per_context.to_bool() {
            return;
        }
        let global = DirectHandle::<JSGlobalObject>::internal_new_T_Isolate_ptr_439a9(
            NativeContext::global_object(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            Self::isolate(this),
        );
        JSObject::AddProperty(
            (*this).isolate_,
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global),
            c"SharedArrayBuffer".as_ptr(),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(Isolate::shared_array_buffer_fun(
                Self::isolate(this),
            )),
            DONT_ENUM,
        );
    }

    pub unsafe fn InitializeGlobal_js_defer_import_eval(this: *mut Self) {}

    pub unsafe fn InitializeGlobal_js_source_phase_imports(this: *mut Self) {
        if !(*v8_flags.p()).js_source_phase_imports.to_bool() {
            return;
        }
        let factory = Isolate::factory(Self::isolate(this));
        // -- %AbstractModuleSource%
        // https://tc39.es/ecma262/#sec-%abstractmodulesource%
        // https://tc39.es/proposal-source-phase-imports/#sec-%abstractmodulesource%
        let abstract_module_source_fun = CreateFunction(
            (*this).isolate_,
            c"AbstractModuleSource".as_ptr(),
            instance_types::JS_OBJECT_TYPE,
            JSObject::kHeaderSize,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::internal_new_T_674_84c5b::<TheHole>(
                FactoryBase::<Factory>::internal_the_hole_value_53af7(factory as *mut FactoryBase<Factory>),
            ),
            builtin::IllegalInvocationThrower,
            0,
            kDontAdapt,
        );
        Context::set_abstract_module_source_function(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            abstract_module_source_fun.internal_op_deref_const_6bcd5(),
        );
        // Setup %AbstractModuleSourcePrototype%.
        let abstract_module_source_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(
                    abstract_module_source_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        Context::set_abstract_module_source_prototype(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            abstract_module_source_prototype.internal_op_deref_const_6bcd5(),
        );
        SimpleInstallGetter(
            Self::isolate(this),
            abstract_module_source_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_to_string_tag_symbol_4730a(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
            builtin::AbstractModuleSourceToStringTag,
            kAdapt,
        );
    }

    pub unsafe fn InitializeGlobal_regexp_linear_flag(this: *mut Self) {
        if !(*v8_flags.p()).enable_experimental_regexp_engine.to_bool() {
            return;
        }
        let regexp_fun = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::regexp_function(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
            Self::isolate(this),
        );
        let regexp_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(regexp_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        SimpleInstallGetter(
            Self::isolate(this),
            regexp_prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_linear_string_181d1(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                ),
            ),
            builtin::RegExpPrototypeLinearGetter,
            kAdapt,
        );
        // Store regexp prototype map again after change.
        Context::set_regexp_prototype_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            HeapObject::map(regexp_prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        );
    }

    pub unsafe fn InitializeGlobal_harmony_temporal(this: *mut Self) {
        if !(*v8_flags.p()).harmony_temporal.to_bool() {
            return;
        }
        // The Temporal object is set up lazily upon first access.
        let global = DirectHandle::<JSGlobalObject>::internal_new_T_Isolate_ptr_439a9(
            NativeContext::global_object(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            Self::isolate(this),
        );
        let name = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Self::factory(this),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Temporal".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
        ));
        let accessor = Accessors::MakeAccessor(
            Self::isolate(this),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            Some(LazyInitializeGlobalThisTemporal_plain),
            None,
        );
        AccessorInfo::set_replace_on_access(accessor.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        JSObject::SetAccessor(
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            accessor,
            DONT_ENUM,
        )
        .Check();
        // Likewise Date.toTemporalInstant.
        let date_func = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::date_function(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
            Self::isolate(this),
        );
        let date_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                JSFunction::instance_prototype(date_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        let name = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Self::factory(this),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"toTemporalInstant".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
        ));
        let accessor = Accessors::MakeAccessor(
            Self::isolate(this),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            Some(LazyInitializeDateToTemporalInstant_plain),
            None,
        );
        AccessorInfo::set_replace_on_access(accessor.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        JSObject::SetAccessor(date_prototype, DirectHandle::<Name>::new_T_669::<String_>(name), accessor, DONT_ENUM)
            .Check();
    }

    pub unsafe fn InitializeGlobal_queueMicrotask(this: *mut Self) {
        if !(*v8_flags.p()).enable_queue_microtask.to_bool() {
            return;
        }
        // Install Global.queueMicrotask
        let global_object = DirectHandle::<JSGlobalObject>::internal_new_T_Isolate_ptr_439a9(
            NativeContext::global_object(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            Self::isolate(this),
        );
        InstallFunctionWithBuiltinId(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global_object),
            c"queueMicrotask".as_ptr(),
            builtin::GlobalQueueMicrotask,
            1,
            kAdapt,
        );
    }

    pub unsafe fn CreateArrayBuffer(
        this: *mut Self,
        name: DirectHandle<String_>,
        array_buffer_kind: Genesis_ArrayBufferKind,
    ) -> DirectHandle<JSFunction> {
        // Create the %ArrayBufferPrototype%
        // Setup the {prototype} with the given {name} for @@toStringTag.
        let prototype = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Self::factory(this),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(Self::isolate(this))),
            allocation_type::kOld,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        InstallToStringTag_DirectHandle_String_(Self::isolate(this), prototype, name);
        // Allocate the constructor with the given {prototype}.
        let array_buffer_fun = CreateFunction_DirectHandle_String_(
            Self::isolate(this),
            name,
            instance_types::JS_ARRAY_BUFFER_TYPE,
            JSArrayBuffer::kSizeWithEmbedderFields,
            0,
            DirectHandle::<Union_JSReceiver_Null_Hole>::new_T_669::<JSObject>(prototype),
            builtin::ArrayBufferConstructor,
            1,
            kAdapt,
        );
        // Install the "constructor" property on the {prototype}.
        JSObject::AddProperty_DirectHandle_Name(
            Self::isolate(this),
            prototype,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_constructor_string_80644(
                    Self::factory(this) as *mut FactoryBase<Factory>
                ),
            ),
            DirectHandle::<Object>::new_T_669::<JSFunction>(array_buffer_fun),
            DONT_ENUM,
        );
        match array_buffer_kind {
            Self::ARRAY_BUFFER => {
                InstallFunctionWithBuiltinId(
                    Self::isolate(this),
                    DirectHandle::<JSObject>::new_T_669::<JSFunction>(array_buffer_fun),
                    c"isView".as_ptr(),
                    builtin::ArrayBufferIsView,
                    1,
                    kAdapt,
                );
                // Install the "byteLength" getter on the {prototype}.
                SimpleInstallGetter(
                    Self::isolate(this),
                    prototype,
                    DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                        FactoryBase::<Factory>::internal_byte_length_string_a9b59(
                            Self::factory(this) as *mut FactoryBase<Factory>
                        ),
                    ),
                    builtin::ArrayBufferPrototypeGetByteLength,
                    kAdapt,
                );
                SimpleInstallFunction(
                    Self::isolate(this),
                    prototype,
                    c"slice".as_ptr(),
                    builtin::ArrayBufferPrototypeSlice,
                    2,
                    kAdapt,
                    DONT_ENUM,
                );
            }
            Self::SHARED_ARRAY_BUFFER => {
                // Install the "byteLength" getter on the {prototype}.
                SimpleInstallGetter(
                    Self::isolate(this),
                    prototype,
                    DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                        FactoryBase::<Factory>::internal_byte_length_string_a9b59(
                            Self::factory(this) as *mut FactoryBase<Factory>
                        ),
                    ),
                    builtin::SharedArrayBufferPrototypeGetByteLength,
                    kDontAdapt,
                );
                SimpleInstallFunction(
                    Self::isolate(this),
                    prototype,
                    c"slice".as_ptr(),
                    builtin::SharedArrayBufferPrototypeSlice,
                    2,
                    kAdapt,
                    DONT_ENUM,
                );
            }
            _ => {}
        }
        array_buffer_fun
    }

    /// TODO(jgruber): Refactor this into some kind of meaningful organization. There
    /// is likely no reason remaining for these objects to be installed here. For
    /// example, global object setup done in this function could likely move to
    /// InitializeGlobal.
    pub unsafe fn InstallABunchOfRandomThings(this: *mut Self) -> bool {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let fast_template_instantiations_cache =
            FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                TemplateInfo::kFastTemplateInstantiationsCacheSize as u32,
                allocation_type::kYoung,
            );
        Context::set_fast_template_instantiations_cache(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            fast_template_instantiations_cache.internal_op_deref_const_a21ff(),
        );
        let slow_template_instantiations_cache = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__b68e6(Self::isolate(this), ApiNatives::kInitialFunctionCacheSize as u32, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        Context::set_slow_template_instantiations_cache(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            slow_template_instantiations_cache.internal_op_deref_const_a21ff(),
        );
        let wasm_debug_maps = FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(Isolate::factory(Self::isolate(
            this,
        ))
            as *mut FactoryBase<Factory>);
        Context::set_wasm_debug_maps(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            wasm_debug_maps.internal_op_deref_const_a21ff(),
        );
        // Store the map for the %ObjectPrototype% after the natives has been compiled
        // and the Object function has been set up.
        let object_function = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::object_function(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
            Self::isolate(this),
        );
        Context::set_object_function_prototype(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Null>, JSObject>(
                Map::prototype(
                    JSFunction::initial_map(object_function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        Context::set_object_function_prototype_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            HeapObject::map(
                internal_Cast_T_SourceLocation_520_97cd9::<internal_Union_e13b5<JSReceiver, Null>>(
                    Map::prototype(
                        JSFunction::initial_map(object_function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                            .op_arrow(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
        );
        // Store the map for the %StringPrototype% after the natives has been compiled
        // and the String function has been set up.
        let string_function = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::string_function(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
            Self::isolate(this),
        );
        let string_function_prototype =
            internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Null>, JSObject>(
                Map::prototype(
                    JSFunction::initial_map(string_function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            );
        Context::set_string_function_prototype_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            HeapObject::map(string_function_prototype.op_arrow() as *const HeapObject),
        );
        let global_object = DirectHandle::<JSGlobalObject>::internal_new_T_Isolate_ptr_439a9(
            NativeContext::global_object(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            Self::isolate(this),
        );
        // Install Global.decodeURI.
        InstallFunctionWithBuiltinId(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global_object),
            c"decodeURI".as_ptr(),
            builtin::GlobalDecodeURI,
            1,
            kDontAdapt,
        );
        // Install Global.decodeURIComponent.
        InstallFunctionWithBuiltinId(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global_object),
            c"decodeURIComponent".as_ptr(),
            builtin::GlobalDecodeURIComponent,
            1,
            kDontAdapt,
        );
        // Install Global.encodeURI.
        InstallFunctionWithBuiltinId(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global_object),
            c"encodeURI".as_ptr(),
            builtin::GlobalEncodeURI,
            1,
            kDontAdapt,
        );
        // Install Global.encodeURIComponent.
        InstallFunctionWithBuiltinId(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global_object),
            c"encodeURIComponent".as_ptr(),
            builtin::GlobalEncodeURIComponent,
            1,
            kDontAdapt,
        );
        // Install Global.escape.
        InstallFunctionWithBuiltinId(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global_object),
            c"escape".as_ptr(),
            builtin::GlobalEscape,
            1,
            kDontAdapt,
        );
        // Install Global.unescape.
        InstallFunctionWithBuiltinId(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global_object),
            c"unescape".as_ptr(),
            builtin::GlobalUnescape,
            1,
            kDontAdapt,
        );
        // Install Global.eval.
        let eval = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(SimpleInstallFunction(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global_object),
            c"eval".as_ptr(),
            builtin::GlobalEval,
            1,
            kDontAdapt,
            DONT_ENUM,
        ));
        Context::set_global_eval_fun(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            eval.internal_op_deref_const_6bcd5(),
        );
        // Install Global.isFinite
        InstallFunctionWithBuiltinId(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global_object),
            c"isFinite".as_ptr(),
            builtin::GlobalIsFinite,
            1,
            kAdapt,
        );
        // Install Global.isNaN
        InstallFunctionWithBuiltinId(
            Self::isolate(this),
            DirectHandle::<JSObject>::new_T_669::<JSGlobalObject>(global_object),
            c"isNaN".as_ptr(),
            builtin::GlobalIsNaN,
            1,
            kAdapt,
        );
        // Install Array builtin functions.
        let array_constructor = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::array_function(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
            Self::isolate(this),
        );
        let proto = DirectHandle::<JSArray>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSArray>(
                JSFunction::prototype(array_constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        // Verification of important array prototype properties.
        let length = JSArray::length(proto.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base;
        rt::check!(IsSmi_Tagged_Object(length), V8_Fatal, c"IsSmi(length)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(Smi::ToInt(length), 0);
        rt::check!(_cmp, V8_Fatal, c"Smi::ToInt(length) == 0");
        rt::check!(
            JSObject::HasSmiOrObjectElements(
                proto.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
            ),
            V8_Fatal,
            c"proto->HasSmiOrObjectElements()"
        );
        // This is necessary to enable fast checks for absence of elements
        // on Array.prototype and below.
        JSObject::set_elements(
            proto.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSObject,
            internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
                ReadOnlyRoots::new(Self::heap(this)).empty_fixed_array(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        // Create a map for accessor property descriptors (a variant of JSObject
        // that predefines four properties get, set, configurable and enumerable).
        // AccessorPropertyDescriptor initial map.
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            Self::factory(this),
            instance_types::JS_OBJECT_TYPE,
            JSAccessorPropertyDescriptor::kSize as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            4,
            allocation_type::kMap,
        ));
        // Create the descriptor array for the property descriptor object.
        Map::EnsureDescriptorSlack(Self::isolate(this), map, 4);
        // get
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_get_string_1626c(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            JSAccessorPropertyDescriptor::kGetOffset as i32,
            NONE,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // set
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_set_string_62e8c(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            JSAccessorPropertyDescriptor::kSetOffset as i32,
            NONE,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // enumerable
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_enumerable_string_7d458(
                    Self::factory(this) as *mut FactoryBase<Factory>
                ),
            ),
            JSAccessorPropertyDescriptor::kEnumerableOffset as i32,
            NONE,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // configurable
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_configurable_string_a048c(
                    Self::factory(this) as *mut FactoryBase<Factory>
                ),
            ),
            JSAccessorPropertyDescriptor::kConfigurableOffset as i32,
            NONE,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::internal_new_T_674_84c5b::<JSObject>(Isolate::initial_object_prototype(
                Self::isolate(this),
            )),
            true,
        );
        Map::SetConstructor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                Context::object_function(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                )
                .base
                .base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_accessor_property_descriptor_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        // Create a map for data property descriptors (a variant of JSObject
        // that predefines four properties value, writable, configurable and
        // enumerable).
        // DataPropertyDescriptor initial map.
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            Self::factory(this),
            instance_types::JS_OBJECT_TYPE,
            JSDataPropertyDescriptor::kSize as i32,
            TERMINAL_FAST_ELEMENTS_KIND,
            4,
            allocation_type::kMap,
        ));
        // Create the descriptor array for the property descriptor object.
        Map::EnsureDescriptorSlack(Self::isolate(this), map, 4);
        // value
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_value_string_cbbd6(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            JSDataPropertyDescriptor::kValueOffset as i32,
            NONE,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // writable
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_writable_string_3c86d(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            JSDataPropertyDescriptor::kWritableOffset as i32,
            NONE,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // enumerable
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_enumerable_string_7d458(
                    Self::factory(this) as *mut FactoryBase<Factory>
                ),
            ),
            JSDataPropertyDescriptor::kEnumerableOffset as i32,
            NONE,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // configurable
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_configurable_string_a048c(
                    Self::factory(this) as *mut FactoryBase<Factory>
                ),
            ),
            JSDataPropertyDescriptor::kConfigurableOffset as i32,
            NONE,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::internal_new_T_674_84c5b::<JSObject>(Isolate::initial_object_prototype(
                Self::isolate(this),
            )),
            true,
        );
        Map::SetConstructor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                Context::object_function(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                )
                .base
                .base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_data_property_descriptor_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            map.internal_op_deref_const_6bcd5(),
        );
        // -- TemplateLiteral JSArray Map
        let array_function = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::array_function(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
            Self::isolate(this),
        );
        let mut template_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(array_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate_,
        );
        template_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::CopyAsElementsKind(
            (*this).isolate_,
            template_map,
            PACKED_ELEMENTS,
            OMIT_TRANSITION,
        ));
        Map::set_instance_size(
            template_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            TemplateLiteralObject::kHeaderSize,
        );
        // Temporarily instantiate a full template_literal_object to get the final
        // map.
        let template_object = internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSArray>(
            Factory::NewJSObjectFromMap(
                Self::factory(this),
                template_map,
                allocation_type::kYoung,
                MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let raw = template_object.internal_op_deref_const_a21ff();
        JSObject::set_elements(
            raw.op_arrow() as *mut JSObject,
            internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
                ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).empty_fixed_array(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        JSArray::set_length(raw.op_arrow(), Smi::FromInt(0));
        // Install a "raw" data property for {raw_object} on {template_object}.
        // See https://tc39.es/ecma262/#sec-gettemplateobject.
        let mut raw_desc = PropertyDescriptor::new();
        // Use arbrirary object {template_object} as ".raw" value.
        PropertyDescriptor::set_value(
            &raw mut raw_desc,
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSArray>(template_object),
        );
        PropertyDescriptor::set_configurable(&raw mut raw_desc, false);
        PropertyDescriptor::set_enumerable(&raw mut raw_desc, false);
        PropertyDescriptor::set_writable(&raw mut raw_desc, false);
        Maybe::<bool>::v8_ToChecked_const_dd023(&JSArray::DefineOwnProperty(
            Self::isolate(this),
            DirectHandle::<JSArray>::internal_new_T_674_f08ef(template_object),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_raw_string_df318(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            &raw mut raw_desc,
            v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
        ));
        // Install private symbol fields for function_literal_id and slot_id.
        PropertyDescriptor::set_value(
            &raw mut raw_desc,
            DirectHandle::<JSAny>::new_T_669::<Smi>(direct_handle_Smi(Smi::zero(), Self::isolate(this))),
        );
        Maybe::<bool>::v8_ToChecked_const_dd023(&JSArray::DefineOwnProperty(
            Self::isolate(this),
            DirectHandle::<JSArray>::internal_new_T_674_f08ef(template_object),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_template_literal_function_literal_id_symbol_5b798(
                    Self::factory(this) as *mut FactoryBase<Factory>
                ),
            ),
            &raw mut raw_desc,
            v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
        ));
        Maybe::<bool>::v8_ToChecked_const_dd023(&JSArray::DefineOwnProperty(
            Self::isolate(this),
            DirectHandle::<JSArray>::internal_new_T_674_f08ef(template_object),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_template_literal_slot_id_symbol_01492(
                    Self::factory(this) as *mut FactoryBase<Factory>
                ),
            ),
            &raw mut raw_desc,
            v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
        ));
        // Freeze the {template_object} as well.
        Maybe::<bool>::v8_ToChecked_const_dd023(&JSReceiver::SetIntegrityLevel(
            Self::isolate(this),
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(template_object),
            FROZEN,
            kThrowOnError,
        ));
        let desc = Map::instance_descriptors(
            HeapObject::map(template_object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        );
        // Verify TemplateLiteralObject::kRawOffset
        let descriptor_index = DescriptorArray::Search(
            desc.op_arrow(),
            internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<InternalizedString>(
                FactoryBase::<Factory>::internal_raw_string_df318(Self::factory(this) as *mut FactoryBase<Factory>)
                    .internal_op_deref_const_a21ff(),
            ),
            DescriptorArray::number_of_descriptors(desc.op_arrow()) as i32,
            false,
        );
        let index = FieldIndex::ForDescriptor(
            HeapObject::map(template_object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            descriptor_index,
        );
        {
            rt::check!(index.is_inobject(), V8_Fatal, c"index.is_inobject()");
        }
        let _cmp = CmpEQImpl_i32_usize(index.offset(), offset_of!(TemplateLiteralObject, raw_));
        rt::check!(_cmp, V8_Fatal, c"index.offset() == __builtin_offsetof(TemplateLiteralObject, raw_)");
        // Verify TemplateLiteralObject::kFunctionLiteralIdOffset
        let descriptor_index = DescriptorArray::Search(
            desc.op_arrow(),
            internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<Symbol>(
                FactoryBase::<Factory>::internal_template_literal_function_literal_id_symbol_5b798(
                    Self::factory(this) as *mut FactoryBase<Factory>
                )
                .internal_op_deref_const_a21ff(),
            ),
            DescriptorArray::number_of_descriptors(desc.op_arrow()) as i32,
            false,
        );
        let index = FieldIndex::ForDescriptor(
            HeapObject::map(template_object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            descriptor_index,
        );
        {
            rt::check!(index.is_inobject(), V8_Fatal, c"index.is_inobject()");
        }
        let _cmp = CmpEQImpl_i32_usize(index.offset(), offset_of!(TemplateLiteralObject, function_literal_id_));
        rt::check!(
            _cmp,
            V8_Fatal,
            c"index.offset() == __builtin_offsetof(TemplateLiteralObject, function_literal_id_)"
        );
        // Verify TemplateLiteralObject::kSlotIdOffset
        let descriptor_index = DescriptorArray::Search(
            desc.op_arrow(),
            internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<Symbol>(
                FactoryBase::<Factory>::internal_template_literal_slot_id_symbol_01492(
                    Self::factory(this) as *mut FactoryBase<Factory>
                )
                .internal_op_deref_const_a21ff(),
            ),
            DescriptorArray::number_of_descriptors(desc.op_arrow()) as i32,
            false,
        );
        let index = FieldIndex::ForDescriptor(
            HeapObject::map(template_object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            descriptor_index,
        );
        {
            rt::check!(index.is_inobject(), V8_Fatal, c"index.is_inobject()");
        }
        let _cmp = CmpEQImpl_i32_usize(index.offset(), offset_of!(TemplateLiteralObject, slot_id_));
        rt::check!(_cmp, V8_Fatal, c"index.offset() == __builtin_offsetof(TemplateLiteralObject, slot_id_)");
        Context::set_js_array_template_literal_object_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            HeapObject::map(template_object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        );
        // Create a constructor for RegExp results (a variant of Array that
        // predefines the properties index, input, and groups).
        // JSRegExpResult initial map.
        // Add additional slack to the initial map in case regexp_match_indices
        // are enabled to account for the additional descriptor.
        let initial_map =
            Self::CreateInitialMapForArraySubclass(this, JSRegExpResult::kSize, JSRegExpResult::kInObjectPropertyCount);
        // index descriptor.
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_index_string_841b6(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            JSRegExpResult::kIndexOffset,
            NONE,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // input descriptor.
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_input_string_e9aa9(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            JSRegExpResult::kInputOffset,
            NONE,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // groups descriptor.
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_groups_string_a853d(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            JSRegExpResult::kGroupsOffset,
            NONE,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // Private internal only fields. All of the remaining fields have special
        // symbols to prevent their use in Javascript.
        let attribs = DONT_ENUM;
        // regexp_input_index descriptor.
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_regexp_result_regexp_input_symbol_0151d(
                    Self::factory(this) as *mut FactoryBase<Factory>
                ),
            ),
            JSRegExpResult::kRegexpInputOffset,
            attribs,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // regexp_last_index descriptor.
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_regexp_result_regexp_last_index_symbol_f0479(
                    Self::factory(this) as *mut FactoryBase<Factory>
                ),
            ),
            JSRegExpResult::kRegexpLastIndexOffset,
            attribs,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // Set up the map for RegExp results objects for regexps with the /d flag.
        let initial_with_indices_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
            Self::isolate(this),
            initial_map,
            c"JSRegExpResult with indices".as_ptr(),
            SPECIAL_TRANSITION,
        ));
        Map::set_instance_size(
            initial_with_indices_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            JSRegExpResultWithIndices::kSize,
        );
        // indices descriptor
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_indices_string_152b2(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            JSRegExpResultWithIndices::kIndicesOffset,
            NONE,
            Representation::Tagged(),
            true,
        );
        Map::EnsureDescriptorSlack(Self::isolate(this), initial_with_indices_map, 1);
        Map::AppendDescriptor(
            initial_with_indices_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        Context::set_regexp_result_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            initial_map.internal_op_deref_const_6bcd5(),
        );
        Context::set_regexp_result_with_indices_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            initial_with_indices_map.internal_op_deref_const_6bcd5(),
        );
        // Create a constructor for JSRegExpResultIndices (a variant of Array that
        // predefines the groups property).
        // JSRegExpResultIndices initial map.
        let initial_map = Self::CreateInitialMapForArraySubclass(
            this,
            JSRegExpResultIndices::kSize,
            JSRegExpResultIndices::kInObjectPropertyCount,
        );
        // groups descriptor.
        let mut d = Descriptor::DataField(
            Self::isolate(this),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_groups_string_a853d(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            JSRegExpResultIndices::kGroupsOffset,
            NONE,
            Representation::Tagged(),
            true,
        );
        Map::AppendDescriptor(
            initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        Context::set_regexp_result_indices_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            initial_map.internal_op_deref_const_6bcd5(),
        );
        // Add @@iterator method to the arguments object maps.
        let attribs = DONT_ENUM;
        let arguments_iterator = DirectHandle::<AccessorInfo>::internal_new_T_674_f08ef(
            Factory::arguments_iterator_accessor(Self::factory(this)),
        );
        let mut d = Descriptor::AccessorConstant(
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_iterator_symbol_b0d00(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<AccessorInfo>(arguments_iterator),
            attribs,
        );
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            Context::sloppy_arguments_map(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            Self::isolate(this),
        );
        Map::EnsureDescriptorSlack(Self::isolate(this), map, 1);
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        let mut d = Descriptor::AccessorConstant(
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_iterator_symbol_b0d00(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<AccessorInfo>(arguments_iterator),
            attribs,
        );
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            Context::fast_aliased_arguments_map(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            Self::isolate(this),
        );
        Map::EnsureDescriptorSlack(Self::isolate(this), map, 1);
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        let mut d = Descriptor::AccessorConstant(
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_iterator_symbol_b0d00(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<AccessorInfo>(arguments_iterator),
            attribs,
        );
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            Context::slow_aliased_arguments_map(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            Self::isolate(this),
        );
        Map::EnsureDescriptorSlack(Self::isolate(this), map, 1);
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        let mut d = Descriptor::AccessorConstant(
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_iterator_symbol_b0d00(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<AccessorInfo>(arguments_iterator),
            attribs,
        );
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            Context::strict_arguments_map(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            Self::isolate(this),
        );
        Map::EnsureDescriptorSlack(Self::isolate(this), map, 1);
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        let promises = DirectHandle::<OrderedHashSet>::internal_new_T_674_f08ef(
            OrderedHashSet::Allocate_Isolate(Self::isolate(this), 0, allocation_type::kYoung).ToHandleChecked(),
        );
        Context::set_atomics_waitasync_promises(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            promises.internal_op_deref_const_6bcd5(),
        );
        true
    }

    pub unsafe fn InstallExtrasBindings(this: *mut Self) -> bool {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let extras_binding =
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(Self::factory(this)));
        // binding.isTraceCategoryEnabled(category)
        SimpleInstallFunction(
            Self::isolate(this),
            extras_binding,
            c"isTraceCategoryEnabled".as_ptr(),
            builtin::IsTraceCategoryEnabled,
            1,
            kAdapt,
            DONT_ENUM,
        );
        // binding.trace(phase, category, name, id, data)
        SimpleInstallFunction(
            Self::isolate(this),
            extras_binding,
            c"trace".as_ptr(),
            builtin::Trace,
            5,
            kAdapt,
            DONT_ENUM,
        );
        // binding.getContinuationPreservedEmbedderData()
        SimpleInstallFunction(
            Self::isolate(this),
            extras_binding,
            c"getContinuationPreservedEmbedderData".as_ptr(),
            builtin::GetContinuationPreservedEmbedderData,
            0,
            kAdapt,
            DONT_ENUM,
        );
        // binding.setContinuationPreservedEmbedderData(value)
        SimpleInstallFunction(
            Self::isolate(this),
            extras_binding,
            c"setContinuationPreservedEmbedderData".as_ptr(),
            builtin::SetContinuationPreservedEmbedderData,
            1,
            kAdapt,
            DONT_ENUM,
        );
        Self::InitializeConsole(this, extras_binding);
        Context::set_extras_binding_object(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            extras_binding.internal_op_deref_const_6bcd5(),
        );
        true
    }

    pub unsafe fn InitializeMapCaches(this: *mut Self) {
        let cache = NormalizedMapCache::New(Self::isolate(this));
        Context::set_normalized_map_cache(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            Tagged_Object::new_TaggedImpl_1_usize(cache.internal_op_deref_const_6bcd5().base.base),
        );
        let cache = DirectHandle::<WeakFixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewWeakFixedArray_u32_AllocationType_84294(
                Self::factory(this) as *mut FactoryBase<Factory>,
                JSObject::kMapCacheSize as u32,
                allocation_type::kOld,
            ),
        );
        for i in 0..JSObject::kMapCacheSize {
            TaggedArrayBase_WeakFixedArray_MaybeObject::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
                cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                i as u32,
                Tagged_MaybeObject::new_Tagged_ClearedWeakValue(kClearedWeakValue),
                kDefaultMode,
            );
        }
        Context::set_map_cache(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            Tagged_Object::new_TaggedImpl_1_usize(cache.internal_op_deref_const_6bcd5().base.base),
        );
        let initial = JSFunction::initial_map(
            Context::object_function(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            )
            .op_arrow(),
        );
        TaggedArrayBase_WeakFixedArray_MaybeObject::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
            cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            0,
            Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(initial)),
            kDefaultMode,
        );
        TaggedArrayBase_WeakFixedArray_MaybeObject::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
            cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            Map::GetInObjectProperties(initial.op_arrow()) as u32,
            Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(initial)),
            kDefaultMode,
        );
    }
}

impl Bootstrapper {
    /// Used for new context creation.
    pub unsafe fn InstallExtensions(
        this: *mut Self,
        native_context: DirectHandle<NativeContext>,
        extensions: *mut ExtensionConfiguration,
    ) -> bool {
        // Don't install extensions into the snapshot.
        if Isolate::serializer_enabled((*this).isolate_) {
            return true;
        }
        let _active = rt::scoped(BootstrapperActive::new(this));
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, Utils::ToLocal_DirectHandle_NativeContext(native_context));
        let _context_scope = rt::guard(context_scope);
        Genesis::InstallExtensions(
            (*this).isolate_,
            DirectHandle::<Context>::new_T_669::<NativeContext>(native_context),
            extensions,
        ) && Genesis::InstallSpecialObjects((*this).isolate_, native_context)
    }
}

impl Genesis {
    pub unsafe fn InstallSpecialObjects(isolate: *mut Isolate, native_context: DirectHandle<NativeContext>) -> bool {
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Error.stackTraceLimit.
        let Error = DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSFunction>(Isolate::error_function(isolate));
        let name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_stackTraceLimit_string_bc1f9(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        let stack_trace_limit = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(
            Smi::FromInt((*v8_flags.p()).stack_trace_limit.to_i32()),
            isolate,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            Error,
            DirectHandle::<Name>::new_T_669::<String_>(name),
            DirectHandle::<Object>::new_T_669::<Smi>(stack_trace_limit),
            NONE,
        );
        WasmJs::Install(isolate);
        true
    }
}

pub unsafe fn Hash(extension: *mut RegisteredExtension) -> u32 { ComputePointerHash(extension as *mut rt::c_void) }

impl Genesis_ExtensionStates {
    pub unsafe fn ctor(this: *mut Self) {
        PointerTemplateHashMapImpl::<DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_9936_Impl>::ctor_DefaultAllocationPolicy(&raw mut (*this).map_, 8, rt::zeroed!(DefaultAllocationPolicy));
    }

    pub unsafe fn get_state(this: *mut Self, extension: *mut RegisteredExtension) -> Genesis_ExtensionTraversalState {
        let entry = TemplateHashMapImpl_void_ptr_9936::base_Lookup_void_ptr_ref_u32_const_acfcf(
            &raw const (*this).map_.base,
            &(extension as *mut rt::c_void),
            Hash(extension),
        );
        if entry.is_null() {
            return Genesis::UNVISITED;
        }
        (*entry).value as usize as Genesis_ExtensionTraversalState
    }

    pub unsafe fn set_state(
        this: *mut Self,
        extension: *mut RegisteredExtension,
        state: Genesis_ExtensionTraversalState,
    ) {
        (*TemplateHashMapImpl_void_ptr_9936::base_LookupOrInsert_void_ptr_ref_u32_3edc1(
            &raw mut (*this).map_.base,
            &(extension as *mut rt::c_void),
            Hash(extension),
        ))
        .value = state as usize as *mut rt::c_void;
    }
}

impl Genesis {
    /// Used both for deserialized and from-scratch contexts to add the extensions
    /// provided.
    pub unsafe fn InstallExtensions(
        isolate: *mut Isolate,
        native_context: DirectHandle<Context>,
        extensions: *mut ExtensionConfiguration,
    ) -> bool {
        rt::local!(extension_states, Genesis_ExtensionStates);
        Genesis_ExtensionStates::ctor(extension_states);
        let _extension_states = rt::guard(extension_states); // All extensions have state UNVISITED.
        // ENABLE_VTUNE_TRACEMARK
        Self::InstallAutoExtensions(isolate, extension_states)
            && (!(*v8_flags.p()).expose_gc.to_bool()
                || Self::InstallExtension(isolate, c"v8/gc".as_ptr(), extension_states))
            && (!(*v8_flags.p()).expose_externalize_string.to_bool()
                || Self::InstallExtension(isolate, c"v8/externalize".as_ptr(), extension_states))
            && (!((*v8_flags.p()).expose_statistics.to_bool() || TracingFlags::is_gc_stats_enabled())
                || Self::InstallExtension(isolate, c"v8/statistics".as_ptr(), extension_states))
            && (!(*v8_flags.p()).expose_trigger_failure.to_bool()
                || Self::InstallExtension(isolate, c"v8/trigger-failure".as_ptr(), extension_states))
            && (!isValidCpuTraceMarkFunctionName()
                || Self::InstallExtension(isolate, c"v8/cpumark".as_ptr(), extension_states))
            && Self::InstallRequestedExtensions(isolate, extensions, extension_states)
    }

    pub unsafe fn InstallAutoExtensions(isolate: *mut Isolate, extension_states: *mut Genesis_ExtensionStates) -> bool {
        let mut it = RegisteredExtension::first_extension();
        while !it.is_null() {
            if Extension::auto_enable((*it).extension())
                && !Self::InstallExtension_RegisteredExtension_ptr(isolate, it, extension_states)
            {
                return false;
            }
            it = (*it).next();
        }
        true
    }

    pub unsafe fn InstallRequestedExtensions(
        isolate: *mut Isolate,
        extensions: *mut ExtensionConfiguration,
        extension_states: *mut Genesis_ExtensionStates,
    ) -> bool {
        let mut it = (*extensions).begin();
        while it != (*extensions).end() {
            if !Self::InstallExtension(isolate, *it, extension_states) {
                return false;
            }
            it = it.add(1);
        }
        true
    }

    /// Installs a named extension.  This methods is unoptimized and does
    /// not scale well if we want to support a large number of extensions.
    pub unsafe fn InstallExtension(
        isolate: *mut Isolate,
        name: *const i8,
        extension_states: *mut Genesis_ExtensionStates,
    ) -> bool {
        let mut it = RegisteredExtension::first_extension();
        while !it.is_null() {
            if strcmp(name, Extension::name((*it).extension())) == 0 {
                return Self::InstallExtension_RegisteredExtension_ptr(isolate, it, extension_states);
            }
            it = (*it).next();
        }
        Utils::ApiCheck(false, c"v8::Context::New()".as_ptr(), c"Cannot find required extension".as_ptr())
    }

    pub unsafe fn InstallExtension_RegisteredExtension_ptr(
        isolate: *mut Isolate,
        current: *mut RegisteredExtension,
        extension_states: *mut Genesis_ExtensionStates,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new(isolate));
        if Genesis_ExtensionStates::get_state(extension_states, current) == Self::INSTALLED {
            return true;
        }
        // The current node has already been visited so there must be a
        // cycle in the dependency graph; fail.
        if !Utils::ApiCheck(
            Genesis_ExtensionStates::get_state(extension_states, current) != Self::VISITED,
            c"v8::Context::New()".as_ptr(),
            c"Circular extension dependency".as_ptr(),
        ) {
            return false;
        }
        Genesis_ExtensionStates::set_state(extension_states, current, Self::VISITED);
        let extension = (*current).extension();
        // Install the extension's dependencies
        let mut i: i32 = 0;
        while i < Extension::dependency_count(extension) {
            if !Self::InstallExtension(
                isolate,
                *Extension::dependencies(extension).offset(i as isize),
                extension_states,
            ) {
                return false;
            }
            i = i.wrapping_add(1);
        }
        if !Self::CompileExtension(isolate, extension) {
            // We print out the name of the extension that fail to install.
            // When an error is thrown during bootstrapping we automatically print
            // the line number at which this happened to the console in the isolate
            // error throwing functionality.
            OS::PrintError(
                c"Error installing extension '%s'.\n".as_ptr(),
                rt::va!(Extension::name((*current).extension())),
            );
            return false;
        }
        Genesis_ExtensionStates::set_state(extension_states, current, Self::INSTALLED);
        true
    }

    pub unsafe fn ConfigureGlobalObject(this: *mut Self, global_proxy_template: Local<ObjectTemplate>) -> bool {
        let global_proxy = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSGlobalProxy>(
                NativeContext::global_proxy(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
            ),
            Self::isolate(this),
        );
        let global_object = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSGlobalObject>(
                NativeContext::global_object(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
            ),
            Self::isolate(this),
        );
        if !global_proxy_template.base.base.IsEmpty() {
            // Configure the global proxy object.
            let global_proxy_data = Utils::OpenDirectHandle_ObjectTemplate_ptr(
                Local::<ObjectTemplate>::op_deref(&raw const global_proxy_template),
                false,
            );
            if !Self::ConfigureApiObject(this, global_proxy, global_proxy_data) {
                OS::PrintError(c"V8 Error: Failed to configure global_proxy_data\n".as_ptr(), rt::va!());
                return false;
            }
            // Configure the global object.
            let proxy_constructor = DirectHandle::<FunctionTemplateInfo>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_31341::<
                    internal_Union_e13b5<FunctionTemplateInfo, Undefined>,
                    FunctionTemplateInfo,
                >(
                    ObjectTemplateInfo::constructor(
                        global_proxy_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                Self::isolate(this),
            );
            if !IsUndefined_Tagged_HeapObject(
                FunctionTemplateInfo::GetPrototypeTemplate(
                    proxy_constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base,
            ) {
                let global_object_data = DirectHandle::<ObjectTemplateInfo>::internal_new_T_Isolate_ptr_439a9(
                    internal_Cast_T_SourceLocation_520_31341::<
                        internal_Union_e13b5<Undefined, ObjectTemplateInfo>,
                        ObjectTemplateInfo,
                    >(
                        FunctionTemplateInfo::GetPrototypeTemplate(
                            proxy_constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    Self::isolate(this),
                );
                if !Self::ConfigureApiObject(this, global_object, global_object_data) {
                    OS::PrintError(c"V8 Error: Failed to configure global_object_data\n".as_ptr(), rt::va!());
                    return false;
                }
            }
        }
        JSObject::ForceSetPrototype(
            Self::isolate(this),
            global_proxy,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(global_object),
        );
        Context::set_array_buffer_map(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            JSFunction::initial_map(
                Context::array_buffer_fun(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                )
                .op_arrow(),
            ),
        );
        true
    }

    pub unsafe fn ConfigureApiObject(
        this: *mut Self,
        object: DirectHandle<JSObject>,
        object_template: DirectHandle<ObjectTemplateInfo>,
    ) -> bool {
        let maybe_obj = MaybeDirectHandle::<JSObject>::internal_new_T_271_1b3f5(ApiNatives::InstantiateObject(
            (*this).isolate_,
            object_template,
            DirectHandle::<JSReceiver>::new(),
        ));
        let mut instantiated_template = DirectHandle::<JSObject>::new();
        if !maybe_obj.internal_ToHandle_T_const_282_87837(&raw mut instantiated_template) {
            let message = DirectHandle::<String_>::internal_new_T_674_f08ef(
                ErrorUtils::ToString(
                    (*this).isolate_,
                    direct_handle_Object(Isolate::exception((*this).isolate_), (*this).isolate_),
                    error_utils_to_string_message_source::kCurrentMessageProperty,
                )
                .ToHandleChecked(),
            );
            OS::PrintError(
                c"V8 Error: Exception in Genesis::ConfigureApiObject: %s\n".as_ptr(),
                rt::va!(
                    rt::scoped(String_::ToCString(
                        message.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        std::ptr::null_mut::<usize>()
                    ))
                    .0
                    .get()
                ),
            );
            Isolate::clear_exception(Self::isolate(this));
            return false;
        }
        Self::TransferObject(this, instantiated_template, object);
        true
    }
}

pub unsafe fn PropertyAlreadyExists(
    isolate: *mut Isolate,
    to: DirectHandle<JSObject>,
    key: DirectHandle<Name>,
) -> bool {
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::new_T_669::<JSObject>(to),
        key,
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    let _cmp = base_CmpNEImpl_T_T_425_6be21(LookupIterator::ACCESS_CHECK, LookupIterator::state(it));
    rt::check!(_cmp, V8_Fatal, c"LookupIterator::ACCESS_CHECK != it.state()");
    LookupIterator::IsFound(it)
}

impl Genesis {
    pub unsafe fn TransferNamedProperties(this: *mut Self, from: DirectHandle<JSObject>, to: DirectHandle<JSObject>) {
        // If JSObject::AddProperty asserts due to already existing property,
        // it is likely due to both global objects sharing property name(s).
        // Merging those two global objects is impossible.
        // The global template must not create properties that already exist
        // in the snapshotted global object.
        if JSReceiver::HasFastProperties(from.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver)
        {
            let descs = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
                Map::instance_descriptors(
                    HeapObject::map(from.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                ),
                Self::isolate(this),
            );
            let mut range_1 = Map::IterateOwnDescriptors(
                HeapObject::map(from.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            );
            let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
            let end_1 = InternalIndex_Range::end(&raw mut range_1);
            while begin_1.op_ne(end_1) {
                'next: {
                    let i = InternalIndex::op_deref(&raw mut begin_1);
                    let details =
                        DescriptorArray::GetDetails(descs.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i);
                    if details.location() == property_location::kField {
                        if details.kind() == property_kind::kData {
                            let _inner = rt::scoped(HandleScope::new(Self::isolate(this)));
                            let key = DirectHandle::<Name>::internal_new_T_Isolate_ptr_439a9(
                                DescriptorArray::GetKey(descs.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i),
                                Self::isolate(this),
                            );
                            // If the property is already there we skip it.
                            if PropertyAlreadyExists(Self::isolate(this), to, key) {
                                break 'next;
                            }
                            let index = FieldIndex::ForDetails(
                                HeapObject::map(
                                    from.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                                ),
                                details,
                            );
                            let value = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(
                                JSObject::FastPropertyAt(Self::isolate(this), from, details.representation(), index),
                            );
                            JSObject::AddProperty_DirectHandle_Name(
                                Self::isolate(this),
                                to,
                                key,
                                value,
                                details.attributes(),
                            );
                        } else {
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                    } else {
                        let key = DirectHandle::<Name>::internal_new_T_Isolate_ptr_439a9(
                            DescriptorArray::GetKey(descs.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i),
                            Self::isolate(this),
                        );
                        // If the property is already there we skip it.
                        if PropertyAlreadyExists(Self::isolate(this), to, key) {
                            break 'next;
                        }
                        let _inner_2 = rt::scoped(HandleScope::new(Self::isolate(this)));
                        // Add to dictionary.
                        let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                            DescriptorArray::GetStrongValue(
                                descs.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                i,
                            ),
                            Self::isolate(this),
                        );
                        let d = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
                            property_kind::kAccessor,
                            details.attributes(),
                            property_cell_type::kMutable,
                            0,
                        );
                        JSObject::SetNormalizedProperty(to, key, value, d).Check();
                    }
                }
                InternalIndex::op_inc(&raw mut begin_1);
            }
        } else if IsJSGlobalObject_Tagged_HeapObject(from.internal_op_deref_const_6bcd5().base) {
            // Copy all keys and values in enumeration order.
            let properties = DirectHandle::<GlobalDictionary>::internal_new_T_Isolate_ptr_439a9(
                JSGlobalObject::global_dictionary(
                    internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSGlobalObject>(
                        from.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    kAcquireLoad,
                ),
                Self::isolate(this),
            );
            let indices = BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::IterationIndices_DirectHandle_GlobalDictionary(Self::isolate(this), properties);
            let indices_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                indices.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
            for i in 0..indices_len {
                let index =
                    InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        indices.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    )) as usize);
                let cell = DirectHandle::<PropertyCell>::internal_new_T_Isolate_ptr_439a9(
                    GlobalDictionary::CellAt(properties.op_arrow().internal_op_arrow_const_e867b().op_arrow(), index),
                    Self::isolate(this),
                );
                let key = DirectHandle::<Name>::internal_new_T_Isolate_ptr_439a9(
                    PropertyCell::name(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    Self::isolate(this),
                );
                // If the property is already there we skip it.
                if PropertyAlreadyExists(Self::isolate(this), to, key) {
                    continue;
                }
                // Set the property.
                let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                    PropertyCell::value(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    Self::isolate(this),
                );
                if IsTheHole(value.internal_op_deref_const_1a7e3()) {
                    continue;
                }
                let details =
                    PropertyCell::property_details(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                if details.kind() == property_kind::kData {
                    JSObject::AddProperty_DirectHandle_Name(Self::isolate(this), to, key, value, details.attributes());
                } else {
                    let d = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
                        property_kind::kAccessor,
                        details.attributes(),
                        property_cell_type::kMutable,
                        0,
                    );
                    JSObject::SetNormalizedProperty(to, key, value, d).Check();
                }
            }
        } else {
            // Copy all keys and values in enumeration order.
            let properties = DirectHandle::<NameDictionary>::internal_new_T_Isolate_ptr_439a9(
                JSReceiver::property_dictionary(
                    from.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                ),
                Self::isolate(this),
            );
            let key_indices = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::IterationIndices(
                Self::isolate(this),
                properties,
            );
            let key_indices_len =
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    key_indices.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
                ));
            for i in 0..key_indices_len {
                let key_index =
                    InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        key_indices.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    )) as usize);
                let raw_key = HashTable::<NameDictionary, NameDictionaryShape>::KeyAt::<
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                >(
                    properties.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut HashTable<NameDictionary, NameDictionaryShape>,
                    key_index,
                );
                let key = DirectHandle::<Name>::internal_new_T_Isolate_ptr_439a9(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
                        raw_key,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    Self::isolate(this),
                );
                // If the property is already there we skip it.
                if PropertyAlreadyExists(Self::isolate(this), to, key) {
                    continue;
                }
                // Set the property.
                let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                    Dictionary::<NameDictionary, NameDictionaryShape>::ValueAt::<
                        { NameDictionary::kEntryValueIndex },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                    >(
                        properties.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                        key_index,
                    ),
                    Self::isolate(this),
                );
                let details = Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
                    DirectHandle<Name>,
                    { NameDictionary::kEntryDetailsIndex },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                >(
                    properties.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    key_index,
                );
                JSObject::AddProperty_DirectHandle_Name(Self::isolate(this), to, key, value, details.attributes());
            }
        }
    }

    pub unsafe fn TransferIndexedProperties(this: *mut Self, from: DirectHandle<JSObject>, to: DirectHandle<JSObject>) {
        // Cloning the elements array is sufficient.
        let from_elements = Handle::<FixedArray>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                JSObject::elements(from.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        let to_elements = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(Factory::CopyFixedArray(
            Self::factory(this),
            from_elements,
        ));
        JSObject::set_elements(
            to.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<FixedArray>(
                to_elements.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// Migrates all properties from the 'from' object to the 'to'
    /// object and overrides the prototype in 'to' with the one from
    /// 'from'.
    pub unsafe fn TransferObject(this: *mut Self, from: DirectHandle<JSObject>, to: DirectHandle<JSObject>) {
        let _outer = rt::scoped(HandleScope::new(Self::isolate(this)));
        Self::TransferNamedProperties(this, from, to);
        Self::TransferIndexedProperties(this, from, to);
        // Transfer the prototype (new map is needed).
        let proto = DirectHandle_JSPrototype::internal_new_T_Isolate_ptr_8f423(
            Map::prototype(
                HeapObject::map(from.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
            Self::isolate(this),
        );
        JSObject::ForceSetPrototype(Self::isolate(this), to, proto);
    }

    pub unsafe fn CreateInitialMapForArraySubclass(
        this: *mut Self,
        size: i32,
        inobject_properties: i32,
    ) -> DirectHandle<Map> {
        // Find global.Array.prototype to inherit from.
        let array_constructor = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::array_function(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
            Self::isolate(this),
        );
        let array_prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            Context::initial_array_prototype(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            Self::isolate(this),
        );
        // Add initial map.
        let initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            Self::factory(this),
            instance_types::JS_ARRAY_TYPE,
            size,
            TERMINAL_FAST_ELEMENTS_KIND,
            inobject_properties,
            allocation_type::kMap,
        ));
        Map::SetConstructor(
            initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(array_constructor.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        // Set prototype on map.
        Map::SetPrototype(
            Self::isolate(this),
            initial_map,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(array_prototype),
            true,
        );
        // Update map with length accessor from Array.
        Map::EnsureDescriptorSlack(
            Self::isolate(this),
            initial_map,
            inobject_properties.wrapping_add(Genesis_CreateInitialMapForArraySubclass_kTheLengthAccessor),
        );
        // length descriptor.
        let array_function = Context::array_function(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
        );
        let array_descriptors = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
            Map::instance_descriptors(JSFunction::initial_map(array_function.op_arrow()).op_arrow()),
            Self::isolate(this),
        );
        let length = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_length_string_e82f3(Self::factory(this) as *mut FactoryBase<Factory>),
        );
        let old = DescriptorArray::SearchWithCache(
            array_descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<String_>(
                length.internal_op_deref_const_6bcd5(),
            ),
            JSFunction::initial_map(array_function.op_arrow()),
        );
        let mut d = Descriptor::AccessorConstant(
            DirectHandle::<Name>::new_T_669::<String_>(length),
            direct_handle_Object(
                DescriptorArray::GetStrongValue(
                    array_descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    old,
                ),
                Self::isolate(this),
            ),
            DescriptorArray::GetDetails(array_descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(), old)
                .attributes(),
        );
        Map::AppendDescriptor(
            initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        initial_map
    }
}

/// Update map with length accessor from Array.
pub const Genesis_CreateInitialMapForArraySubclass_kTheLengthAccessor: i32 = 1;

impl Genesis {
    pub unsafe fn ctor_usize(
        this: *mut Self,
        isolate: *mut Isolate,
        maybe_global_proxy: MaybeDirectHandle<JSGlobalProxy>,
        global_proxy_template: Local<ObjectTemplate>,
        context_snapshot_index: usize,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
        microtask_queue: *mut MicrotaskQueue,
    ) {
        (*this).isolate_ = isolate;
        (*this).result_ = DirectHandle::<NativeContext>::new();
        (*this).native_context_ = DirectHandle::<NativeContext>::new();
        (*this).global_proxy_ = DirectHandle::<JSGlobalProxy>::new();
        (*this).restricted_properties_thrower_ = DirectHandle::<JSFunction>::new();
        (*this).active_ = BootstrapperActive::new(Isolate::bootstrapper(isolate));
        (*this).result_ = DirectHandle::<NativeContext>::new();
        (*this).global_proxy_ = DirectHandle::<JSGlobalProxy>::new();
        // Before creating the roots we must save the context and restore it
        // on all function exits.
        rt::local!(saved_context, SaveContext);
        SaveContext::ctor(saved_context, isolate);
        let _saved_context = rt::guard(saved_context);
        // The deserializer needs to hook up references to the global proxy.
        // Create an uninitialized global proxy now if we don't have one
        // and initialize it later in CreateNewGlobals.
        let mut global_proxy = DirectHandle::<JSGlobalProxy>::new();
        if !maybe_global_proxy.internal_ToHandle_T_const_282_87837(&raw mut global_proxy) {
            let instance_size: i32 = if context_snapshot_index > 0 {
                // The global proxy function to reinitialize this global proxy is in the
                // context that is yet to be deserialized. We need to prepare a global
                // proxy of the correct size.
                let size = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    Heap::serialized_global_proxy_sizes(Isolate::heap(isolate)).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    (context_snapshot_index as i32 as usize).wrapping_sub(SnapshotCreatorImpl::kFirstAddtlContextIndex)
                        as u32,
                );
                Smi::ToInt(size)
            } else {
                JSGlobalProxy::SizeWithEmbedderFields(if global_proxy_template.base.base.IsEmpty() {
                    0
                } else {
                    ObjectTemplate::InternalFieldCount(Local::<ObjectTemplate>::op_arrow(
                        &raw const global_proxy_template,
                    ))
                })
            };
            global_proxy = DirectHandle::<JSGlobalProxy>::internal_new_T_674_f08ef(
                Factory::NewUninitializedJSGlobalProxy(Isolate::factory(isolate), instance_size),
            );
        }
        // We can only de-serialize a context if the isolate was initialized from
        // a snapshot. Otherwise we have to build the context from scratch.
        // Also create a context from scratch to expose natives, if required by flag.
        if Isolate::initialized_from_snapshot(isolate) {
            let mut context = DirectHandle::<Context>::new();
            if Snapshot::NewContextFromSnapshot(
                isolate,
                global_proxy,
                context_snapshot_index,
                embedder_fields_deserializer,
            )
            .internal_ToHandle_T_const_282_87837(&raw mut context)
            {
                (*this).native_context_ = internal_Cast_T_SourceLocation_520_cef79::<Context, NativeContext>(
                    context,
                    SourceLocation::CurrentIfDebug(),
                );
            }
        }
        if !Self::native_context(this).is_null() {
            Isolate::set_context(
                isolate,
                internal_Tagged_c3d49::<Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(
                    Self::native_context(this).internal_op_deref_const_6bcd5(),
                ),
            );
            // If no global proxy template was passed in, simply use the global in the
            // snapshot. If a global proxy template was passed in it's used to recreate
            // the global object and its prototype chain, and the data and the accessor
            // properties from the deserialized global are copied onto it.
            if context_snapshot_index == 0 && !global_proxy_template.base.base.IsEmpty() {
                let global_object = Self::CreateNewGlobals(this, global_proxy_template, global_proxy);
                Self::HookUpGlobalObject(this, global_object);
                if !Self::ConfigureGlobalObject(this, global_proxy_template) {
                    return;
                }
            } else {
                // The global proxy needs to be integrated into the native context.
                Self::HookUpGlobalProxy(this, global_proxy);
            }
        } else {
            let _enable_ro_allocation = rt::scoped(Isolate_EnableRoAllocationForSnapshotScope::new(isolate));
            let mut timer = ElapsedTimer::new();
            if (*v8_flags.p()).profile_deserialization.to_bool() {
                ElapsedTimer::Start(&raw mut timer);
            }
            // We get here if there was no context snapshot.
            Self::CreateRoots(this);
            MathRandom::InitializeContext(
                isolate,
                DirectHandle::<Context>::new_T_669::<NativeContext>(Self::native_context(this)),
            );
            let empty_function = Self::CreateEmptyFunction(this);
            Self::CreateFunctionMaps(this, empty_function);
            Self::CreateObjectFunction(this, empty_function);
            Self::CreateIteratorMaps(this, empty_function);
            Self::CreateAsyncIteratorMaps(this, empty_function);
            Self::CreateAsyncFunctionMaps(this, empty_function);
            let global_object = Self::CreateNewGlobals(this, global_proxy_template, global_proxy);
            Self::InitializeMapCaches(this);
            Self::InitializeGlobal(this, global_object, empty_function);
            Self::InitializeIteratorFunctions(this);
            Self::InitializeCallSiteBuiltins(this);
            if !Self::InstallABunchOfRandomThings(this) {
                return;
            }
            if !Self::InstallExtrasBindings(this) {
                return;
            }
            if !Self::ConfigureGlobalObject(this, global_proxy_template) {
                return;
            }
            WasmJs::PrepareForSnapshot(isolate);
            if (*v8_flags.p()).profile_deserialization.to_bool() {
                let ms = TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
                PrintF(c"[Initializing context from scratch took %0.3f ms]\n".as_ptr(), rt::va!(ms));
            }
        }
        NativeContext::set_microtask_queue(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForPointerCompression::new_Isolate(isolate),
            if !microtask_queue.is_null() {
                microtask_queue as *mut crate::src::execution::microtask_queue::MicrotaskQueue
            } else {
                Isolate::default_microtask_queue(isolate)
            },
        );
        // Install experimental natives. Do not include them into the
        // snapshot as we should be able to turn them off at runtime. Re-installing
        // them after they have already been deserialized would also fail.
        if !Isolate::serializer_enabled(isolate) {
            Self::InitializeExperimentalGlobal(this);
            // Store String.prototype's map again in case it has been changed by
            // experimental natives.
            let string_function = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
                Context::string_function(
                    Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                ),
                isolate,
            );
            let string_function_prototype =
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Null>, JSObject>(
                    Map::prototype(
                        JSFunction::initial_map(string_function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                            .op_arrow(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
            Context::set_string_function_prototype_map(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
                HeapObject::map(string_function_prototype.op_arrow() as *const HeapObject),
            );
        }
        if (*v8_flags.p()).disallow_code_generation_from_strings.to_bool() {
            Context::set_allow_code_gen_from_strings(
                Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
                ),
            );
        }
        // We created new functions, which may require debug instrumentation.
        if Debug::is_active(Isolate::debug(isolate)) {
            Debug::InstallDebugBreakTrampoline(Isolate::debug(isolate));
        }
        NativeContext::ResetErrorsThrown(
            Self::native_context(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        );
        (*this).result_ = Self::native_context(this);
    }

    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        maybe_global_proxy: MaybeDirectHandle<JSGlobalProxy>,
        global_proxy_template: Local<ObjectTemplate>,
    ) {
        (*this).isolate_ = isolate;
        (*this).result_ = DirectHandle::<NativeContext>::new();
        (*this).native_context_ = DirectHandle::<NativeContext>::new();
        (*this).global_proxy_ = DirectHandle::<JSGlobalProxy>::new();
        (*this).restricted_properties_thrower_ = DirectHandle::<JSFunction>::new();
        (*this).active_ = BootstrapperActive::new(Isolate::bootstrapper(isolate));
        (*this).result_ = DirectHandle::<NativeContext>::new();
        (*this).global_proxy_ = DirectHandle::<JSGlobalProxy>::new();
        // Before creating the roots we must save the context and restore it
        // on all function exits.
        rt::local!(saved_context, SaveContext);
        SaveContext::ctor(saved_context, isolate);
        let _saved_context = rt::guard(saved_context);
        let proxy_size =
            JSGlobalProxy::SizeWithEmbedderFields(ObjectTemplate::InternalFieldCount(
                Local::<ObjectTemplate>::op_arrow(&raw const global_proxy_template),
            ));
        let mut global_proxy = DirectHandle::<JSGlobalProxy>::new();
        if !maybe_global_proxy.internal_ToHandle_T_const_282_87837(&raw mut global_proxy) {
            global_proxy = DirectHandle::<JSGlobalProxy>::internal_new_T_674_f08ef(
                Factory::NewUninitializedJSGlobalProxy(Self::factory(this), proxy_size),
            );
        }
        // Create a remote object as the global object.
        let global_proxy_data = Utils::OpenDirectHandle_ObjectTemplate_ptr(
            Local::<ObjectTemplate>::op_deref(&raw const global_proxy_template),
            false,
        );
        let global_constructor = DirectHandle::<FunctionTemplateInfo>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_31341::<
                internal_Union_e13b5<FunctionTemplateInfo, Undefined>,
                FunctionTemplateInfo,
            >(
                ObjectTemplateInfo::constructor(
                    global_proxy_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let global_object_template = DirectHandle::<ObjectTemplateInfo>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_31341::<
                internal_Union_e13b5<Undefined, ObjectTemplateInfo>,
                ObjectTemplateInfo,
            >(
                FunctionTemplateInfo::GetPrototypeTemplate(
                    global_constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let global_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(
            ApiNatives::InstantiateRemoteObject(global_object_template).ToHandleChecked(),
        );
        // (Re)initialize the global proxy object and configure its hidden prototype
        // chain on a contextless map.
        JSGlobalProxy::MigrateToContextlessMap(
            isolate,
            global_proxy,
            DirectHandle_JSPrototype::new_T_669::<JSObject>(global_object),
            DirectHandle_Union_FunctionTemplateInfo_Null::new_T_669::<FunctionTemplateInfo>(global_constructor),
            c"GenesisReinitializeGlobal".as_ptr(),
        );
        (*this).global_proxy_ = global_proxy;
    }
}

impl Bootstrapper {
    // Support for thread preemption.

    /// Support for thread preemption.
    /// Reserve space for statics needing saving and restoring.
    pub unsafe fn ArchiveSpacePerThread() -> i32 { size_of::<i32>() as i32 }

    /// Archive statics that are thread-local.
    pub unsafe fn ArchiveState(this: *mut Self, to: *mut i8) -> *mut i8 {
        *(to as *mut i32) = (*this).nesting_;
        (*this).nesting_ = 0;
        to.add(size_of::<i32>())
    }

    /// Restore statics that are thread-local.
    pub unsafe fn RestoreState(this: *mut Self, from: *mut i8) -> *mut i8 {
        (*this).nesting_ = *(from as *mut i32);
        from.add(size_of::<i32>())
    }

    /// Called when the top-level V8 mutex is destroyed.
    pub unsafe fn FreeThreadResources(this: *mut Self) {}
}

/// A SourceCodeCache uses a FixedArray to store pairs of (OneByteString,
/// SharedFunctionInfo), mapping names of native extensions code files to
/// precompiled functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceCodeCache {
    pub type_: Script_Type,
    pub cache_: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
}

impl SourceCodeCache {
    #[inline]
    pub unsafe fn new(type_: Script_Type) -> Self {
        Self { type_, cache_: internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::new() }
    }
}

/// The Boostrapper is the public interface for creating a JavaScript global
/// context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bootstrapper {
    pub isolate_: *mut Isolate,
    pub nesting_: i32,
    pub extensions_cache_: SourceCodeCache,
}

impl Bootstrapper {
    /// Used for testing context deserialization. No code runs in the generated
    /// context. It only needs to pass heap verification.
    #[inline]
    pub unsafe fn CreateEnvironmentForTesting(this: *mut Self) -> DirectHandle<NativeContext> {
        let no_global_proxy = MaybeDirectHandle::<JSGlobalProxy>::new();
        let no_global_object_template = Local::<ObjectTemplate>::new();
        let mut no_extensions = ExtensionConfiguration::new();
        let no_callback = DeserializeEmbedderFieldsCallback::new(
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let no_microtask_queue: *mut MicrotaskQueue = std::ptr::null_mut::<MicrotaskQueue>();
        Self::CreateEnvironment(
            this,
            no_global_proxy,
            no_global_object_template,
            &raw mut no_extensions,
            Bootstrapper_CreateEnvironmentForTesting_kDefaultContextIndex as usize,
            no_callback,
            no_microtask_queue,
        )
    }
}

pub const Bootstrapper_CreateEnvironmentForTesting_kDefaultContextIndex: i32 = 0;

impl Bootstrapper {
    /// Tells whether bootstrapping is active.
    #[inline]
    pub unsafe fn IsActive(this: *const Self) -> bool { (*this).nesting_ != 0 }

    #[inline]
    pub unsafe fn extensions_cache(this: *mut Self) -> *mut SourceCodeCache { &raw mut (*this).extensions_cache_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BootstrapperActive {
    pub bootstrapper_: *mut Bootstrapper,
}

impl rt::Destroy for BootstrapperActive {
    #[inline(always)]
    unsafe fn destroy(this: *mut BootstrapperActive) { BootstrapperActive::dtor(this) }
}

impl BootstrapperActive {
    #[inline]
    pub unsafe fn new(bootstrapper: *mut Bootstrapper) -> Self {
        let this = Self { bootstrapper_: bootstrapper };
        (*this.bootstrapper_).nesting_ = (*this.bootstrapper_).nesting_.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).bootstrapper_).nesting_ = (*(*this).bootstrapper_).nesting_.wrapping_sub(1);
    }
}
