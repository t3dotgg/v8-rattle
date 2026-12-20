// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/module-instantiate.cc, src/wasm/module-instantiate.h

use crate::builtin_definitions::builtin;
use crate::include::v8_fast_api_calls::{CFunctionInfo, CTypeInfo, CTypeInfoFlags, Int64Representation, c_type_info_type};
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::include::v8_maybe::{Maybe, just};
use crate::include::v8_metrics::{RecorderContextId, WasmModuleInstantiated};
use crate::include::v8_platform::{Platform, Task, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::unordered_map;
use crate::lib::atomic::MEMORY_ORDER_RELAXED;
use crate::lib::memory::{
    NewWithNativeModule, allocator, default_delete, make_unique_with_args_2, shared_ptr, unique_ptr, weak_ptr,
};
use crate::lib::optional::{
    NULLOPT, OptionalCFunctionWithSignature, OptionalMoveBaseWasmWrapperHandle, OptionalParkedMutexGuard,
    OptionalStorageBaseWasmWrapperHandle, eq_x, optional, optional_2,
};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_261_VALUE, source_location};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{make_tuple_builtin, tuple};
use crate::lib::unordered_map::UnorderedMapObjectI32;
use crate::lib::utility::pair;
use crate::lib::variant::{UnionWasmValueMessageTemplate, __traits_2, variant_2};
use crate::lib::vector::vector;
use crate::opaque::SharedFlagTag;
use crate::src::base::bounds::is_in_bounds_usize;
use crate::src::base::logging::{check, cmp_eq_impl_tagged, cmp_ge_impl_i32, unreachable, v8_fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::strong_alias::{SafeHeapObjectSize, SharedFlag, eq};
use crate::src::base::vector::{ConstVector, vector_of};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::machine_type::{MachineSemantic, MachineType};
use crate::src::codegen::signature::{
    FixedSizeSignature, FixedSizeSignature0, FunctionSig, MachineSignature, Signature, SignatureBuilder,
};
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::{
    ACQUIRE_LOAD, ADAPT, AllocationAlignment, AllocationHint, AllocationType, HeapObjectReferenceType, LanguageMode,
    MAX_UINT32, ShouldThrow,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::fast_api_calls::can_optimize_fast_signature;
use crate::src::copies::base::logging::{cmp_eq_impl_canonical_value_type, cmp_lt_impl_i32_u32};
use crate::src::copies::lib::algorithm::{equal_str, fill_u8};
use crate::src::diagnostics::code_tracer::CodeTracerScope;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::MessageFormatter;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleVector, Handle, HandleScope, direct_handle_tagged, handle, indirect_handle_with_isolate,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeObjectDirectHandle};
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::init::v8::V8;
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, TimedHistogram};
use crate::src::logging::metrics::Recorder;
use crate::src::numbers::conversions::{double_to_float32, double_to_int32};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    cast, trusted_cast, try_cast_object_direct_handle, try_cast_tagged, try_cast_tagged_union,
};
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::fixed_array::{
    DEFAULT_MODE, FixedArray, ProtectedFixedArray, TaggedArrayBase, TaggedArrayBaseProtectedFixedArray,
    TrustedFixedArray, WeakArrayList, WeakFixedArray,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedUInt32Array, PrimitiveArrayBase};
use crate::src::objects::function_kind::{FunctionKind, is_class_constructor};
use crate::src::objects::heap_object::{
    HeapObject, is_bigint, is_js_bound_function_heap_object, is_js_function, is_js_function_heap_object,
    is_wasm_global_object, is_wasm_memory_object, is_wasm_suspending_object, is_wasm_suspending_object_heap_object,
    is_wasm_table_object, is_wasm_tag_object,
};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::{
    CastTraitsWasmDispatchTable, CastTraitsWasmExportedFunctionData, CastTraitsWasmFunctionData, Object,
    PropertyNormalizationMode, WriteBarrierMode, is_callable,
};
use crate::src::objects::oddball_predicates::{is_undefined, is_undefined_object};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{FROZEN, PropertyConstness, PropertyDetails, PropertyKind};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion, make_weak};
use crate::src::objects::tagged_impl::{TaggedImpl, short_print};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{JSAny, JSCallable, MaybeObject, Union};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::utils::utils::{print_f, print_f_io_file};
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::constant_expression::{
    ConstantExpression, ConstantExpressionKind, evaluate_constant_expression, is_error, to_error, to_value,
};
use crate::src::wasm::constant_expression_interface::{ConstantExpressionInterface, ConstantExpressionInterfaceValue};
use crate::src::wasm::decoder::{Decoder, DecoderNoName, FullValidationTag, NoValidationTag};
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_body_decoder_impl::{
    DecodingMode, WasmFullDecoder, populate, read_heap_type_full_validation_tag,
};
use crate::src::wasm::pgo::dump_profile_to_file;
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalTypeIndex, CanonicalValueType, Exactness, ModuleTypeIndex, RefTypeKind, TypeIndex,
    ValueKind, ValueType, ValueTypeBase, WASM_EXTERN_REF, WASM_F32, WASM_F64, WASM_FUNC_REF, WASM_I32, WASM_I64,
    WASM_S128, equivalent_numeric_sig, generic_kind,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::{
    EXTERNAL_EXACT_FUNCTION, EXTERNAL_FUNCTION, EXTERNAL_GLOBAL, EXTERNAL_MEMORY, EXTERNAL_TABLE, EXTERNAL_TAG,
    WASM_PAGE_SIZE,
};
use crate::src::wasm::wasm_engine::{get_wasm_import_wrapper_cache, get_wasm_stack_entry_wrapper_cache};
use crate::src::wasm::wasm_features::{CompileTimeImport, CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_import_wrapper_cache::{ImportWrapperCacheKey, WasmImportWrapperCache};
use crate::src::wasm::wasm_limits::V8_MAX_WASM_MEMORIES;
use crate::src::wasm::wasm_module::{
    ElementType, TypeDefinition, WasmDataSegment, WasmElemSegment, WasmElemSegmentStatus, WasmExport, WasmFunction,
    WasmGlobal, WasmImport, WasmMemory, WasmModule, WasmModuleSignatureStorage, WasmTable, WasmTag,
    address_type_to_str,
};
use crate::src::wasm::wasm_objects::{
    ImportedFunctionEntry, InternalizeString, NewOrExistingEntry, WasmCapiFunction, WasmDispatchTable,
    WasmDispatchTableForImports, WasmExceptionTag, WasmExportedFunctionData, WasmExternalFunction, WasmFuncRef,
    WasmFunctionData, WasmGlobalObject, WasmImportData, WasmInstanceObject, WasmInternalFunction, WasmMemoryObject,
    WasmModuleObject, WasmSuspendingObject, WasmTableObject, WasmTagObject, WasmTrustedInstanceData, create_array_map,
    create_cont_ref_map, create_func_ref_map, create_struct_map, js_to_wasm_object_wasm_module,
};
use crate::src::wasm::wasm_opcodes::{
    EXPR_END, EXPR_REF_FUNC, EXPR_REF_NULL, SIG_D_D, SIG_D_DD, WasmOpcode, is_js_compatible_signature,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_stack_wrapper_cache::{StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash};
use crate::src::wasm::wasm_subtyping::{
    equivalent_types_with_module2, is_subtype_of_value_type, is_subtype_of_value_type_with_super_module,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::wasm::wasm_wrapper_cache::{WasmWrapperCache, WasmWrapperHandle};
use crate::src::wasm::well_known_imports::{WellKnownImport, is_compile_time_import, well_known_import_name};
use crate::src::zone::zone::Zone;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

impl Suspend {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Suspend as i32 || number > Self::NoSuspend as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Suspend {
    Suspend,
    NoSuspend,
}

impl Promise {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Promise as i32 || number > Self::StressSwitch as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Promise {
    Promise,
    NoPromise,
    StressSwitch,
}

/// Calls to Wasm imports are handled in several different ways, depending on the
/// type of the target function/callable and whether the signature matches the
/// argument arity.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ImportCallKind {
    /// static Wasm->wasm type error
    LinkError,
    /// runtime Wasm->JS type error
    RuntimeTypeError,
    /// fast Wasm->C-API call
    WasmToCapi,
    /// fast Wasm->JS Fast API C call
    WasmToJSFastApi,
    /// fast Wasm->wasm call
    WasmToWasm,
    /// Wasm->JS call reusing an existing wrapper
    ReexportedJSFunction,
    /// fast Wasm->JS call
    JSFunction,
    /// For everything else, there's the call builtin.
    UseCallBuiltin,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PrecreateExternal {
    OnlyInternalFunction = 0,
    PrecreateExternal = 1,
}

pub const DEFAULT_IMPORT_CALL_KIND: ImportCallKind = ImportCallKind::JSFunction;

/// Resolves which import call wrapper is required for the given JS callable.
/// Provides the kind of wrapper needed, the ultimate target callable, and the
/// suspender object if applicable. Note that some callables (e.g. a
/// {WasmExportedFunction}) just wrap another target, which is why the ultimate
/// target is provided as well.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvedWasmImport {
    pub kind: ImportCallKind,
    pub well_known_status: WellKnownImport,
    pub suspend: Suspend,
    pub callable: DirectHandle<JSReceiver>,
    pub trusted_function_data: DirectHandle<WasmFunctionData>,
}

impl ResolvedWasmImport {
    #[inline]
    pub unsafe fn kind(this: *const Self) -> ImportCallKind { (*this).kind }

    #[inline]
    pub unsafe fn well_known_status(this: *const Self) -> WellKnownImport { (*this).well_known_status }

    #[inline]
    pub unsafe fn suspend(this: *const Self) -> Suspend { (*this).suspend }

    #[inline]
    pub unsafe fn callable(this: *const Self) -> DirectHandle<JSReceiver> { (*this).callable }

    /// Avoid reading function data from the result of `callable()`, because it
    /// might have been corrupted in the meantime (in a compromised sandbox).
    /// Instead, use this cached copy.
    #[inline]
    pub unsafe fn trusted_function_data(this: *const Self) -> DirectHandle<WasmFunctionData> {
        (*this).trusted_function_data
    }
}

/// Wrapper information required for graph building.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapperCompilationInfo {
    pub code_kind: CodeKind,
    /// For wasm-js wrappers only:
    pub import_kind: ImportCallKind,
    pub expected_arity: i32,
    pub suspend: Suspend,
}

pub unsafe fn create_map_for_type(
    isolate: *mut Isolate,
    module: *const WasmModule,
    type_index: ModuleTypeIndex,
    maps: DirectHandle<FixedArray>,
) {
    let canonical_type_index = WasmModule::canonical_type_id(module, type_index);
    // Try to find the canonical map for this type in the isolate store.
    let canonical_rtts = direct_handle_tagged::<Tagged<WeakFixedArray>, WeakFixedArray>(
        Heap::wasm_canonical_rtts(Isolate::heap_mut(isolate)),
        isolate,
    );
    let maybe_canonical_map = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
        canonical_rtts.arrow().arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
        canonical_type_index.base.index,
    );
    if !maybe_canonical_map.base.is_cleared_weak() {
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            maps.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            type_index.base.index,
            TaggedObject::from_tagged_impl(maybe_canonical_map.base.get_heap_object_assume_weak_weak().base),
            DEFAULT_MODE,
        );
        return;
    }
    let type_ = *WasmModule::type_(module, type_index);
    let mut shared_space_isolate = std::ptr::null_mut::<Isolate>();
    // Another thread may cause shared GC while holding this mutex. We have to use
    // a safepoint-aware MutexGuard here, otherwise the GC might wait forever on
    // this blocked thread.
    rt::scoped!(OptionalParkedMutexGuard, lock = OptionalParkedMutexGuard::new());
    if *SharedFlag::to_bool(&raw const type_.is_shared) {
        shared_space_isolate = Isolate::shared_space_isolate(isolate);
        OptionalParkedMutexGuard::emplace_0::<*mut LocalIsolate, *mut Mutex, *mut LocalIsolate, *mut Mutex>(
            &raw mut lock,
            &mut Isolate::main_thread_local_isolate(isolate),
            &mut Isolate::wasm_shared_canonical_types_mutex(shared_space_isolate),
        );
        let shared_canonical_rtts = DirectHandle::<WeakFixedArray>::with_object(
            Heap::wasm_shared_canonical_rtts(Isolate::heap_mut(shared_space_isolate)),
            isolate,
        );
        let maybe_shared_canonical_map = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
            shared_canonical_rtts.arrow().arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
            canonical_type_index.base.index,
        );
        if !maybe_shared_canonical_map.base.is_cleared_weak() {
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
                canonical_rtts.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                canonical_type_index.base.index,
                maybe_shared_canonical_map,
                DEFAULT_MODE,
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                maps.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                type_index.base.index,
                TaggedObject::from_tagged_impl(maybe_shared_canonical_map.base.get_heap_object_assume_weak_weak().base),
                DEFAULT_MODE,
            );
            return;
        }
    }
    let num_supertypes = type_.subtyping_depth as i32;
    let mut rtt_parent = DirectHandle::<Map>::new();
    let supertype = WasmModule::supertype(module, type_index);
    if supertype.base.valid() {
        // Validation guarantees that supertypes have lower indices, and we
        // create maps in order, so the supertype map must exist already.
        rtt_parent = direct_handle_tagged::<Tagged<Map>, Map>(
            cast::<TaggedObject, Tagged<Map>, Map, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                maps.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                supertype.base.index,
            )),
            isolate,
        );
    }
    let mut map = DirectHandle::<Map>::new();
    match type_.kind {
        TypeDefinition::STRUCT => {
            let context_independent = DirectHandle::<NativeContext>::new();
            map = create_struct_map(isolate, canonical_type_index, rtt_parent, num_supertypes, context_independent);
        }
        TypeDefinition::ARRAY => {
            map = create_array_map(isolate, canonical_type_index, rtt_parent, num_supertypes);
        }
        TypeDefinition::FUNCTION => {
            map = create_func_ref_map(isolate, canonical_type_index, rtt_parent, num_supertypes);
        }
        TypeDefinition::CONT => {
            map = create_cont_ref_map(isolate, canonical_type_index);
        }
        _ => {}
    }
    <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
        canonical_rtts.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
        canonical_type_index.base.index,
        TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<Map>(
            make_weak::<Map>(map.deref()),
        ),
        DEFAULT_MODE,
    );
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        maps.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        type_index.base.index,
        TaggedObject::from_tagged_impl(map.deref().base.base),
        DEFAULT_MODE,
    );
    if *SharedFlag::to_bool(&raw const type_.is_shared) {
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
            Heap::wasm_shared_canonical_rtts(Isolate::heap_mut(shared_space_isolate)).arrow()
                as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            canonical_type_index.base.index,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<
                Map,
            >(make_weak::<Map>(map.deref())),
            DEFAULT_MODE,
        );
    }
}

pub unsafe fn compare_with_normalized_c_type(
    info: CTypeInfo,
    expected: CanonicalValueType,
    int64_rep: Int64Representation,
) -> bool {
    let t = MachineType::TypeForCType(info);
    // Wasm representation of bool is i32 instead of i1.
    if matches!(t.semantic(), MachineSemantic::Bool) {
        return WASM_I32.eq_canonical_value_type(expected);
    }
    if info.get_type() == c_type_info_type::SEQ_ONE_BYTE_STRING {
        // WebAssembly does not support one byte strings in fast API calls as
        // runtime type checks are not supported so far.
        return false;
    }
    if t.eq(MachineType::Int64()) || t.eq(MachineType::Uint64()) {
        if matches!(int64_rep, Int64Representation::BigInt) {
            return WASM_I64.eq_canonical_value_type(expected);
        }
        return WASM_I32.eq_canonical_value_type(expected)
            || WASM_F32.eq_canonical_value_type(expected)
            || WASM_F64.eq_canonical_value_type(expected);
    }
    t.representation() == expected.base.machine_representation()
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReceiverKind {
    FirstParamIsReceiver,
    AnyReceiver,
}

pub unsafe fn is_fast_call_supported_signature(sig: *const CFunctionInfo) -> bool {
    if (*CFunctionInfo::return_info(sig)).get_type() == c_type_info_type::POINTER {
        return false;
    }
    let mut i: u32 = 0;
    while i < (*sig).argument_count() {
        // In WebAssembly, we don't support any flags on arguments.
        let flags = (*CFunctionInfo::argument_info(sig, i)).get_flags() as u8;
        if flags != 0 {
            return false;
        }
        if (*CFunctionInfo::argument_info(sig, i)).get_type() == c_type_info_type::POINTER {
            return false;
        }
        i += 1;
    }
    can_optimize_fast_signature(sig)
}

pub unsafe fn find_supported_wasm_fast_api_function(
    isolate: *mut Isolate,
    expected_sig: *const CanonicalSig,
    shared: Tagged<SharedFunctionInfo>,
    api_func_data: Tagged<FunctionTemplateInfo>,
    receiver_kind: ReceiverKind,
    only_first_allowed: bool,
) -> OptionalCFunctionWithSignature {
    let c_funcs_count = FunctionTemplateInfo::get_c_functions_count(api_func_data.arrow());
    if c_funcs_count == 0 {
        return OptionalCFunctionWithSignature::from_nullopt_t(NULLOPT);
    }
    if matches!(receiver_kind, ReceiverKind::AnyReceiver)
        && !FunctionTemplateInfo::accept_any_receiver(api_func_data.arrow())
    {
        return OptionalCFunctionWithSignature::from_nullopt_t(NULLOPT);
    }
    if matches!(receiver_kind, ReceiverKind::AnyReceiver)
        && !is_undefined(FunctionTemplateInfo::signature(api_func_data.arrow()).base)
    {
        // TODO(wasm): CFunctionInfo* signature check.
        return OptionalCFunctionWithSignature::from_nullopt_t(NULLOPT);
    }
    let log_imported_function_mismatch = move |func_index: u32, reason: *const i8| {
        if V8_FLAGS.trace_opt.to_bool() {
            rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
            print_f_io_file(
                CodeTracerScope::file(&raw const scope),
                c"[disabled optimization for ".as_ptr(),
                rt::va!(),
            );
            short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(
                shared.base.base,
                CodeTracerScope::file(&raw const scope),
            );
            print_f_io_file(CodeTracerScope::file(&raw const scope), c" for C function %u, reason: the signature of the imported function in the Wasm module doesn't match that of the Fast API function (%s)]\n".as_ptr(), rt::va!(func_index, reason));
        }
    };
    // C functions only have one return value.
    if Signature::<CanonicalValueType>::return_count(expected_sig as *const Signature<CanonicalValueType>) > 1 {
        // Here and below, we log when the function we call is declared as an Api
        // function but we cannot optimize the call, which might be unexpected. In
        // that case we use the "slow" path making a normal Wasm->JS call and
        // calling the "slow" callback specified in FunctionTemplate::New().
        log_imported_function_mismatch(0, c"too many return values".as_ptr());
        return OptionalCFunctionWithSignature::from_nullopt_t(NULLOPT);
    }
    for c_func_id in 0..c_funcs_count {
        if only_first_allowed && c_func_id > 0 {
            break;
        }
        let c_func = FunctionTemplateInfo::get_c_function(api_func_data.arrow(), c_func_id);
        let info = c_func.signature;
        if !is_fast_call_supported_signature(info) {
            log_imported_function_mismatch(c_func_id, c"signature not supported by the fast API".as_ptr());
            continue;
        }
        let return_info = *CFunctionInfo::return_info(info);
        // Unsupported if return type doesn't match.
        if Signature::<CanonicalValueType>::return_count(expected_sig as *const Signature<CanonicalValueType>) == 0
            && return_info.get_type() != c_type_info_type::VOID
        {
            log_imported_function_mismatch(c_func_id, c"too few return values".as_ptr());
            continue;
        }
        // Unsupported if return type doesn't match.
        if Signature::<CanonicalValueType>::return_count(expected_sig as *const Signature<CanonicalValueType>) == 1 {
            if return_info.get_type() == c_type_info_type::VOID {
                log_imported_function_mismatch(c_func_id, c"too many return values".as_ptr());
                continue;
            }
            if !compare_with_normalized_c_type(
                return_info,
                Signature::<CanonicalValueType>::get_return(expected_sig as *const Signature<CanonicalValueType>, 0),
                (*info).get_int64_representation(),
            ) {
                log_imported_function_mismatch(c_func_id, c"mismatching return value".as_ptr());
                continue;
            }
        }
        if matches!(receiver_kind, ReceiverKind::FirstParamIsReceiver) {
            if Signature::<CanonicalValueType>::parameter_count(expected_sig as *const Signature<CanonicalValueType>)
                < 1
            {
                log_imported_function_mismatch(c_func_id, c"at least one parameter is needed as the receiver".as_ptr());
                continue;
            }
            if !Signature::<CanonicalValueType>::get_param(expected_sig as *const Signature<CanonicalValueType>, 0)
                .base
                .is_ref()
            {
                log_imported_function_mismatch(c_func_id, c"the receiver has to be a reference".as_ptr());
                continue;
            }
        }
        let param_offset: i32 = if matches!(receiver_kind, ReceiverKind::FirstParamIsReceiver) { 1 } else { 0 };
        // Unsupported if arity doesn't match.
        if Signature::<CanonicalValueType>::parameter_count(expected_sig as *const Signature<CanonicalValueType>)
            .wrapping_sub(param_offset as usize)
            != (*info).argument_count().wrapping_sub(1) as usize
        {
            log_imported_function_mismatch(c_func_id, c"mismatched arity".as_ptr());
            continue;
        }
        // Unsupported if any argument types don't match.
        let mut param_mismatch = false;
        let mut i: u32 = 0;
        while (i as usize)
            < Signature::<CanonicalValueType>::parameter_count(expected_sig as *const Signature<CanonicalValueType>)
                .wrapping_sub(param_offset as usize)
        {
            let sig_index = (i as i32).wrapping_add(param_offset);
            // Arg 0 is the receiver, skip over it since either the receiver does not
            // matter, or we already checked it above.
            let arg = *CFunctionInfo::argument_info(info, i.wrapping_add(1));
            if !compare_with_normalized_c_type(
                arg,
                Signature::<CanonicalValueType>::get_param(
                    expected_sig as *const Signature<CanonicalValueType>,
                    sig_index as usize,
                ),
                (*info).get_int64_representation(),
            ) {
                log_imported_function_mismatch(c_func_id, c"parameter type mismatch".as_ptr());
                param_mismatch = true;
                break;
            }
            if (arg.get_flags() as i32 & CTypeInfoFlags::ClampBit as i32) != 0 {
                // TODO(crbug.com/445104991): Support clamped arguments.
                log_imported_function_mismatch(c_func_id, c"clamp not supported".as_ptr());
                param_mismatch = true;
                break;
            }
            i = i.wrapping_add(1);
        }
        if param_mismatch {
            continue;
        }
        return OptionalCFunctionWithSignature::from_v(c_func);
    }
    OptionalCFunctionWithSignature::from_nullopt_t(NULLOPT)
}

pub unsafe fn resolve_bound_js_fast_api_function(
    expected_sig: *const CanonicalSig,
    callable: DirectHandle<JSReceiver>,
) -> bool {
    let isolate = Isolate::Current();
    let target: DirectHandle<JSFunction> = if is_js_bound_function_heap_object(callable.deref().base) {
        let bound_target =
            cast::<DirectHandle<JSReceiver>, DirectHandle<JSBoundFunction>, JSBoundFunction, JSReceiver>(callable);
        // Nested bound functions and arguments not supported yet.
        if *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            JSBoundFunction::bound_arguments(bound_target.arrow().arrow().arrow()).arrow() as *const FixedArrayBase,
        )) > 0
        {
            return false;
        }
        if is_js_bound_function_heap_object(
            JSBoundFunction::bound_target_function(bound_target.arrow().arrow().arrow()).base,
        ) {
            return false;
        }
        let bound_target_function = DirectHandle::<JSReceiver>::with_object(
            <Tagged<JSReceiver>>::from_tagged_union::<JSCallable>(JSBoundFunction::bound_target_function(
                bound_target.arrow().arrow().arrow(),
            )),
            isolate,
        );
        if !is_js_function_heap_object(bound_target_function.deref().base) {
            return false;
        }
        cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(bound_target_function)
    } else if is_js_function_heap_object(callable.deref().base) {
        cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(callable)
    } else {
        return false;
    };
    let shared = JSFunction::shared(target.arrow().arrow().arrow());
    if !SharedFunctionInfo::is_api_function(shared.arrow()) {
        return false;
    }
    // The fast API call wrapper currently does not support function overloading.
    // Therefore, if the matching function is not function 0, the fast API cannot
    // be used.
    V8_FLAGS.wasm_unsafe_fast_api_wrapper.to_bool()
        && !eq_x::<OptionalCFunctionWithSignature>(
            &find_supported_wasm_fast_api_function(
                isolate,
                expected_sig,
                shared,
                SharedFunctionInfo::api_func_data(shared.arrow()),
                ReceiverKind::AnyReceiver,
                /* only_first_allowed= */ true,
            ),
            NULLOPT,
        )
}

pub unsafe fn is_string_ref(type_: CanonicalValueType) -> bool {
    // We could use {type == WASM_STRING_REF} for simplicity, but that would
    // reject non-nullable types.
    type_.base.is_abstract_ref()
        && !*SharedFlag::to_bool(&type_.base.is_shared())
        && type_.base.generic_kind() == generic_kind::STRING
}

pub unsafe fn is_extern_ref(type_: CanonicalValueType) -> bool {
    // We could use {type == WASM_EXTERN_REF} for simplicity, but that would
    // reject non-nullable types.
    type_.base.is_abstract_ref()
        && !*SharedFlag::to_bool(&type_.base.is_shared())
        && type_.base.generic_kind() == generic_kind::EXTERN
}

pub unsafe fn is_string_or_extern_ref(type_: CanonicalValueType) -> bool {
    is_string_ref(type_) || is_extern_ref(type_)
}

pub unsafe fn is_data_view_getter_sig(sig: *const CanonicalSig, return_type: CanonicalValueType) -> bool {
    Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) == 3
        && Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) == 1
        && WASM_EXTERN_REF.base.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
            sig as *const Signature<CanonicalValueType>,
            0,
        ))
        && WASM_I32.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
            sig as *const Signature<CanonicalValueType>,
            1,
        ))
        && WASM_I32.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
            sig as *const Signature<CanonicalValueType>,
            2,
        ))
        && Signature::<CanonicalValueType>::get_return(sig as *const Signature<CanonicalValueType>, 0).eq(return_type)
}

pub unsafe fn is_data_view_setter_sig(sig: *const CanonicalSig, value_type: CanonicalValueType) -> bool {
    Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) == 4
        && Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) == 0
        && WASM_EXTERN_REF.base.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
            sig as *const Signature<CanonicalValueType>,
            0,
        ))
        && WASM_I32.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
            sig as *const Signature<CanonicalValueType>,
            1,
        ))
        && Signature::<CanonicalValueType>::get_param(sig as *const Signature<CanonicalValueType>, 2).eq(value_type)
        && WASM_I32.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
            sig as *const Signature<CanonicalValueType>,
            3,
        ))
}

pub unsafe fn get_function_sig_for_fast_api_import(
    storage: *mut WasmModuleSignatureStorage,
    info: *const CFunctionInfo,
) -> *const MachineSignature {
    let arg_count = (*info).argument_count();
    let ret_count =
        if (*CFunctionInfo::return_info(info)).get_type() == c_type_info_type::VOID { 0i32 } else { 1i32 } as u32;
    let param_offset: u32 = 1;
    let mut sig_builder = SignatureBuilder::<MachineSignature, MachineType>::new_wasm_module_signature_storage(
        storage,
        ret_count as usize,
        arg_count.wrapping_sub(param_offset) as usize,
    );
    if ret_count != 0 {
        SignatureBuilder::<MachineSignature, MachineType>::add_return(
            &raw mut sig_builder,
            MachineType::TypeForCType(*CFunctionInfo::return_info(info)),
        );
    }
    for i in param_offset..arg_count {
        SignatureBuilder::<MachineSignature, MachineType>::add_param(
            &raw mut sig_builder,
            MachineType::TypeForCType(*CFunctionInfo::argument_info(info, i)),
        );
    }
    SignatureBuilder::<MachineSignature, MachineType>::get(&raw const sig_builder)
}

/// This detects imports of the forms:
/// - `Function.prototype.call.bind(foo)`, where `foo` is something that has a
///   Builtin id.
/// - JSFunction with Builtin id (e.g. `parseFloat`, `Math.sin`).
pub unsafe fn check_for_well_known_import(
    trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    func_index: i32,
    callable: DirectHandle<JSReceiver>,
    sig: *const CanonicalSig,
) -> WellKnownImport {
    let generic = WellKnownImport::Generic; // "using" is C++20.
    if trusted_instance_data.is_null() {
        return generic;
    }
    // Check for plain JS functions.
    if is_js_function_heap_object(callable.deref().base) {
        let mut sfi = JSFunction::shared(
            cast::<Tagged<JSReceiver>, Tagged<JSFunction>, JSFunction, JSReceiver>(callable.deref()).arrow(),
        );
        if !SharedFunctionInfo::has_builtin_id(sfi.arrow()) {
            return generic;
        }
        // This needs to be a separate switch because it allows other cases than
        // the one below. Merging them would be invalid, because we would then
        // recognize receiver-requiring methods even when they're (erroneously)
        // being imported such that they don't get a receiver.
        match SharedFunctionInfo::builtin_id(sfi.arrow()) {
            // =================================================================
            // String-related imports that aren't part of the JS String Builtins
            // proposal.
            builtin::NumberParseFloat => {
                if Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) == 1
                    && Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) == 1
                    && is_string_ref(Signature::<CanonicalValueType>::get_param(
                        sig as *const Signature<CanonicalValueType>,
                        0,
                    ))
                    && WASM_F64.eq_canonical_value_type(Signature::<CanonicalValueType>::get_return(
                        sig as *const Signature<CanonicalValueType>,
                        0,
                    ))
                {
                    return WellKnownImport::ParseFloat;
                }
            }
            builtin::MathAcos => {
                if !V8_FLAGS.wasm_math_intrinsics.to_bool() {
                    return generic;
                }
                let builtin_sig: *const FunctionSig = SIG_D_D.p();
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Acos;
                }
            }
            builtin::MathAsin => {
                if !V8_FLAGS.wasm_math_intrinsics.to_bool() {
                    return generic;
                }
                let builtin_sig: *const FunctionSig = SIG_D_D.p();
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Asin;
                }
            }
            builtin::MathAtan => {
                if !V8_FLAGS.wasm_math_intrinsics.to_bool() {
                    return generic;
                }
                let builtin_sig: *const FunctionSig = SIG_D_D.p();
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Atan;
                }
            }
            builtin::MathAtan2 => {
                if !V8_FLAGS.wasm_math_intrinsics.to_bool() {
                    return generic;
                }
                let builtin_sig: *const FunctionSig = SIG_D_DD.p();
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Atan2;
                }
            }
            builtin::MathCos => {
                if !V8_FLAGS.wasm_math_intrinsics.to_bool() {
                    return generic;
                }
                let builtin_sig: *const FunctionSig = SIG_D_D.p();
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Cos;
                }
            }
            builtin::MathSin => {
                if !V8_FLAGS.wasm_math_intrinsics.to_bool() {
                    return generic;
                }
                let builtin_sig: *const FunctionSig = SIG_D_D.p();
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Sin;
                }
            }
            builtin::MathTan => {
                if !V8_FLAGS.wasm_math_intrinsics.to_bool() {
                    return generic;
                }
                let builtin_sig: *const FunctionSig = SIG_D_D.p();
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Tan;
                }
            }
            builtin::MathExp => {
                if !V8_FLAGS.wasm_math_intrinsics.to_bool() {
                    return generic;
                }
                let builtin_sig: *const FunctionSig = SIG_D_D.p();
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Exp;
                }
            }
            builtin::MathLog => {
                if !V8_FLAGS.wasm_math_intrinsics.to_bool() {
                    return generic;
                }
                let builtin_sig: *const FunctionSig = SIG_D_D.p();
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Log;
                }
            }
            builtin::MathPow => {
                if !V8_FLAGS.wasm_math_intrinsics.to_bool() {
                    return generic;
                }
                let builtin_sig: *const FunctionSig = SIG_D_DD.p();
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Pow;
                }
            }
            builtin::MathSqrt => {
                if !V8_FLAGS.wasm_math_intrinsics.to_bool() {
                    return generic;
                }
                let builtin_sig: *const FunctionSig = SIG_D_D.p();
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Sqrt;
                }
            }
            _ => {}
        }
        return generic;
    }
    // Check for bound JS functions.
    // First part: check that the callable is a bound function whose target
    // is {Function.prototype.call}, and which only binds a receiver.
    if !is_js_bound_function_heap_object(callable.deref().base) {
        return generic;
    }
    let bound = cast::<DirectHandle<JSReceiver>, DirectHandle<JSBoundFunction>, JSBoundFunction, JSReceiver>(callable);
    if *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
        JSBoundFunction::bound_arguments(bound.arrow().arrow().arrow()).arrow() as *const FixedArrayBase,
    )) != 0
    {
        return generic;
    }
    if !is_js_function_heap_object(JSBoundFunction::bound_target_function(bound.arrow().arrow().arrow()).base) {
        return generic;
    }
    let mut sfi = JSFunction::shared(
        cast::<TaggedUnion<JSCallable>, Tagged<JSFunction>, JSFunction, JSCallable>(
            JSBoundFunction::bound_target_function(bound.arrow().arrow().arrow()),
        )
        .arrow(),
    );
    if !SharedFunctionInfo::has_builtin_id(sfi.arrow()) {
        return generic;
    }
    if SharedFunctionInfo::builtin_id(sfi.arrow()) != builtin::FunctionPrototypeCall {
        return generic;
    }
    // Second part: check if the bound receiver is one of the builtins for which
    // we have special-cased support.
    let bound_this = JSBoundFunction::bound_this(bound.arrow().arrow().arrow()).base;
    if !is_js_function(bound_this) {
        return generic;
    }
    sfi = JSFunction::shared(cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(bound_this).arrow());
    let isolate = Isolate::Current();
    if V8_FLAGS.wasm_fast_api.to_bool() && SharedFunctionInfo::is_api_function(sfi.arrow()) {
        let api_func_data = SharedFunctionInfo::api_func_data(sfi.arrow());
        let mut c_function = find_supported_wasm_fast_api_function(
            isolate,
            sig,
            sfi,
            api_func_data,
            ReceiverKind::FirstParamIsReceiver,
            /* only_first_allowed= */ false,
        );
        if OptionalCFunctionWithSignature::to_bool(&raw const c_function) {
            let native_module = WasmTrustedInstanceData::native_module(trusted_instance_data.arrow().arrow().arrow());
            if !NativeModule::try_set_fast_api_call_target(
                native_module,
                func_index,
                (*OptionalCFunctionWithSignature::arrow_mut(&raw mut c_function)).address,
            ) {
                return generic;
            }
            // Store the signature of the C++ function in the native_module. We check
            // first if the signature already exists in the native_module such that we
            // do not create a copy of the signature unnecessarily. Since
            // `has_fast_api_signature` and `set_fast_api_signature` don't happen
            // atomically, it is still possible that multiple copies of the signature
            // get created. However, the `try_set_fast_api_call_target` above guarantees
            // that if there are concurrent calls to `set_cast_api_signature`, then
            // all calls would store the same signature to the native module.
            if !NativeModule::has_fast_api_signature(native_module, func_index) {
                let _lock = rt::scoped(MutexGuard::new(
                    &raw mut (*(NativeModule::module(native_module) as *mut WasmModule)).signature_storage_mutex,
                ));
                NativeModule::set_fast_api_signature(
                    native_module,
                    func_index,
                    get_function_sig_for_fast_api_import(
                        &raw mut (*(NativeModule::module(native_module) as *mut WasmModule)).signature_storage,
                        (*OptionalCFunctionWithSignature::arrow_mut(&raw mut c_function)).signature,
                    ),
                );
            }
            let js_signature = DirectHandle::<HeapObject>::with_object_heap_object(
                FunctionTemplateInfo::signature(api_func_data.arrow()).base,
                isolate,
            );
            let callback_data = DirectHandle::<Object>::with_object_object(
                FunctionTemplateInfo::callback_data(api_func_data.arrow(), ACQUIRE_LOAD),
                isolate,
            );
            let fast_api_call_data =
                Factory::new_wasm_fast_api_call_data(Isolate::factory(isolate), js_signature, callback_data);
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                WasmTrustedInstanceData::well_known_imports(trusted_instance_data.arrow().arrow().arrow()).arrow()
                    as *mut TaggedArrayBase<FixedArray, Object>,
                func_index as u32,
                TaggedObject::from_tagged_impl(fast_api_call_data.deref().base.base),
                DEFAULT_MODE,
            );
            return WellKnownImport::FastAPICall;
        }
    }
    if !SharedFunctionInfo::has_builtin_id(sfi.arrow()) {
        return generic;
    }
    match SharedFunctionInfo::builtin_id(sfi.arrow()) {
        builtin::StringPrototypeToLocaleLowerCase => {
            if Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) == 2
                && Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) == 1
                && is_string_ref(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
                && is_string_ref(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    1,
                ))
                && is_string_ref(Signature::<CanonicalValueType>::get_return(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
            {
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    WasmTrustedInstanceData::well_known_imports(trusted_instance_data.arrow().arrow().arrow()).arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    func_index as u32,
                    bound_this,
                    DEFAULT_MODE,
                );
                return WellKnownImport::StringToLocaleLowerCaseStringref;
            }
        }
        builtin::StringPrototypeToLowerCaseIntl => {
            if Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) == 1
                && Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) == 1
                && is_string_ref(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
                && is_string_ref(Signature::<CanonicalValueType>::get_return(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
            {
                return WellKnownImport::StringToLowerCaseStringref;
            } else if Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) == 1
                && Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) == 1
                && WASM_EXTERN_REF.base.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
                && WASM_EXTERN_REF.base.eq_canonical_value_type(Signature::<CanonicalValueType>::get_return(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
            {
                return WellKnownImport::StringToLowerCaseImported;
            }
        }
        builtin::DataViewPrototypeGetBigInt64 => {
            if is_data_view_getter_sig(sig, WASM_I64.to_canonical_value_type()) {
                return WellKnownImport::DataViewGetBigInt64;
            }
        }
        builtin::DataViewPrototypeGetBigUint64 => {
            if is_data_view_getter_sig(sig, WASM_I64.to_canonical_value_type()) {
                return WellKnownImport::DataViewGetBigUint64;
            }
        }
        builtin::DataViewPrototypeGetFloat32 => {
            if is_data_view_getter_sig(sig, WASM_F32.to_canonical_value_type()) {
                return WellKnownImport::DataViewGetFloat32;
            }
        }
        builtin::DataViewPrototypeGetFloat64 => {
            if is_data_view_getter_sig(sig, WASM_F64.to_canonical_value_type()) {
                return WellKnownImport::DataViewGetFloat64;
            }
        }
        builtin::DataViewPrototypeGetInt8 => {
            if Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) == 2
                && Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) == 1
                && WASM_EXTERN_REF.base.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
                && WASM_I32.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    1,
                ))
                && WASM_I32.eq_canonical_value_type(Signature::<CanonicalValueType>::get_return(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
            {
                return WellKnownImport::DataViewGetInt8;
            }
        }
        builtin::DataViewPrototypeGetInt16 => {
            if is_data_view_getter_sig(sig, WASM_I32.to_canonical_value_type()) {
                return WellKnownImport::DataViewGetInt16;
            }
        }
        builtin::DataViewPrototypeGetInt32 => {
            if is_data_view_getter_sig(sig, WASM_I32.to_canonical_value_type()) {
                return WellKnownImport::DataViewGetInt32;
            }
        }
        builtin::DataViewPrototypeGetUint8 => {
            if Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) == 2
                && Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) == 1
                && WASM_EXTERN_REF.base.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
                && WASM_I32.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    1,
                ))
                && WASM_I32.eq_canonical_value_type(Signature::<CanonicalValueType>::get_return(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
            {
                return WellKnownImport::DataViewGetUint8;
            }
        }
        builtin::DataViewPrototypeGetUint16 => {
            if is_data_view_getter_sig(sig, WASM_I32.to_canonical_value_type()) {
                return WellKnownImport::DataViewGetUint16;
            }
        }
        builtin::DataViewPrototypeGetUint32 => {
            if is_data_view_getter_sig(sig, WASM_I32.to_canonical_value_type()) {
                return WellKnownImport::DataViewGetUint32;
            }
        }
        builtin::DataViewPrototypeSetBigInt64 => {
            if is_data_view_setter_sig(sig, WASM_I64.to_canonical_value_type()) {
                return WellKnownImport::DataViewSetBigInt64;
            }
        }
        builtin::DataViewPrototypeSetBigUint64 => {
            if is_data_view_setter_sig(sig, WASM_I64.to_canonical_value_type()) {
                return WellKnownImport::DataViewSetBigUint64;
            }
        }
        builtin::DataViewPrototypeSetFloat32 => {
            if is_data_view_setter_sig(sig, WASM_F32.to_canonical_value_type()) {
                return WellKnownImport::DataViewSetFloat32;
            }
        }
        builtin::DataViewPrototypeSetFloat64 => {
            if is_data_view_setter_sig(sig, WASM_F64.to_canonical_value_type()) {
                return WellKnownImport::DataViewSetFloat64;
            }
        }
        builtin::DataViewPrototypeSetInt8 => {
            if Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) == 3
                && Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) == 0
                && WASM_EXTERN_REF.base.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
                && WASM_I32.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    1,
                ))
                && WASM_I32.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    2,
                ))
            {
                return WellKnownImport::DataViewSetInt8;
            }
        }
        builtin::DataViewPrototypeSetInt16 => {
            if is_data_view_setter_sig(sig, WASM_I32.to_canonical_value_type()) {
                return WellKnownImport::DataViewSetInt16;
            }
        }
        builtin::DataViewPrototypeSetInt32 => {
            if is_data_view_setter_sig(sig, WASM_I32.to_canonical_value_type()) {
                return WellKnownImport::DataViewSetInt32;
            }
        }
        builtin::DataViewPrototypeSetUint8 => {
            if Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) == 3
                && Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) == 0
                && WASM_EXTERN_REF.base.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
                && WASM_I32.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    1,
                ))
                && WASM_I32.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    2,
                ))
            {
                return WellKnownImport::DataViewSetUint8;
            }
        }
        builtin::DataViewPrototypeSetUint16 => {
            if is_data_view_setter_sig(sig, WASM_I32.to_canonical_value_type()) {
                return WellKnownImport::DataViewSetUint16;
            }
        }
        builtin::DataViewPrototypeSetUint32 => {
            if is_data_view_setter_sig(sig, WASM_I32.to_canonical_value_type()) {
                return WellKnownImport::DataViewSetUint32;
            }
        }
        builtin::DataViewPrototypeGetByteLength => {
            if Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) == 1
                && Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) == 1
                && WASM_EXTERN_REF.base.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
                && WASM_F64.eq_canonical_value_type(Signature::<CanonicalValueType>::get_return(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
            {
                return WellKnownImport::DataViewByteLength;
            }
        }
        builtin::NumberPrototypeToString => {
            if Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) == 2
                && Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) == 1
                && WASM_I32.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
                && WASM_I32.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    1,
                ))
                && is_string_or_extern_ref(Signature::<CanonicalValueType>::get_return(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
            {
                return WellKnownImport::IntToString;
            }
            if Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) == 1
                && Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) == 1
                && WASM_F64.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
                && is_string_or_extern_ref(Signature::<CanonicalValueType>::get_return(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
            {
                return WellKnownImport::DoubleToString;
            }
        }
        builtin::StringPrototypeIndexOf => {
            // (string, string, i32) -> (i32).
            if Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) == 3
                && Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) == 1
                && is_string_ref(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
                && is_string_ref(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    1,
                ))
                && WASM_I32.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    2,
                ))
                && WASM_I32.eq_canonical_value_type(Signature::<CanonicalValueType>::get_return(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
            {
                return WellKnownImport::StringIndexOf;
            } else if Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) == 3
                && Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) == 1
                && WASM_EXTERN_REF.base.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
                && WASM_EXTERN_REF.base.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    1,
                ))
                && WASM_I32.eq_canonical_value_type(Signature::<CanonicalValueType>::get_param(
                    sig as *const Signature<CanonicalValueType>,
                    2,
                ))
                && WASM_I32.eq_canonical_value_type(Signature::<CanonicalValueType>::get_return(
                    sig as *const Signature<CanonicalValueType>,
                    0,
                ))
            {
                return WellKnownImport::StringIndexOfImported;
            }
        }
        _ => {}
    }
    generic
}

impl ResolvedWasmImport {
    pub unsafe fn construct(
        this: *mut Self,
        trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
        func_index: i32,
        callable: DirectHandle<JSReceiver>,
        expected_type: CanonicalValueType,
        expected_sig: *const CanonicalSig,
        preknown_import: WellKnownImport,
    ) {
        (*this).well_known_status = WellKnownImport::Generic;
        (*this).suspend = Suspend::NoSuspend;
        (*this).callable = DirectHandle::<JSReceiver>::new();
        (*this).trusted_function_data = DirectHandle::<WasmFunctionData>::new();
        Self::set_callable_direct_handle(this, Isolate::Current(), callable);
        (*this).kind =
            Self::compute_kind(this, trusted_instance_data, func_index, expected_type, expected_sig, preknown_import);
        // When the import is a WasmSuspendingObject, the inner callable should be a
        // JS callable, which is checked by the constructor. But it can be corrupted
        // later and replaced with a wasm function. This leads to an invalid state
        // where we 1) have an import of kind WasmToWasm but 2) we did not cache the
        // original WasmFuncRef in the instance. This breaks the logic of
        // {get_or_create_func_ref} and we end up with a function signature confusion if
        // we try to re-export that function.
        // This should also be caught by an SBXCHECK in {get_or_create_func_ref} which
        // protects against a more general version of this issue.
        check!(!(matches!((*this).suspend, Suspend::Suspend) && matches!((*this).kind, ImportCallKind::WasmToWasm | ImportCallKind::ReexportedJSFunction)), c"!(suspend_ == kSuspend && (kind_ == ImportCallKind::kWasmToWasm || kind_ == ImportCallKind::kReexportedJSFunction))");
    }

    pub unsafe fn set_callable(this: *mut Self, isolate: *mut Isolate, callable: Tagged<JSReceiver>) {
        Self::set_callable_direct_handle(
            this,
            isolate,
            direct_handle_tagged::<Tagged<JSReceiver>, JSReceiver>(callable, isolate),
        );
    }

    pub unsafe fn set_callable_direct_handle(
        this: *mut Self,
        isolate: *mut Isolate,
        callable: DirectHandle<JSReceiver>,
    ) {
        (*this).callable = callable;
        (*this).trusted_function_data = DirectHandle::<WasmFunctionData>::new();
        if !is_js_function_heap_object(callable.deref().base) {
            return;
        }
        let sfi = JSFunction::shared(
            cast::<Tagged<JSReceiver>, Tagged<JSFunction>, JSFunction, JSReceiver>((*this).callable.deref()).arrow(),
        );
        let mut function_data = <Tagged<WasmFunctionData>>::new();
        if try_cast_tagged_union::<
            Union<Smi, TrustedObject>,
            TaggedObject,
            Tagged<WasmFunctionData>,
            WasmFunctionData,
            CastTraitsWasmFunctionData,
            (),
        >(
            SharedFunctionInfo::get_trusted_data(sfi.arrow(), IsolateForSandbox::new::<Isolate>(isolate)),
            &raw mut function_data,
        ) {
            let mut exported_data = <Tagged<WasmExportedFunctionData>>::new();
            if try_cast_tagged::<
                WasmFunctionData,
                TaggedHeapObject,
                Tagged<WasmExportedFunctionData>,
                WasmExportedFunctionData,
                CastTraitsWasmExportedFunctionData,
                (),
            >(function_data, &raw mut exported_data)
                && WasmExportedFunctionData::is_promising(exported_data.arrow())
            {
                // `WebAssembly.promising()` wrappers are plain JS functions, not Wasm
                // exported functions.
                return;
            }
            (*this).trusted_function_data =
                direct_handle_tagged::<Tagged<WasmFunctionData>, WasmFunctionData>(function_data, isolate);
        }
    }

    pub unsafe fn compute_kind(
        this: *mut Self,
        trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
        func_index: i32,
        expected_type: CanonicalValueType,
        expected_sig: *const CanonicalSig,
        preknown_import: WellKnownImport,
    ) -> ImportCallKind {
        // If we already have a compile-time import, simply pass that through.
        if is_compile_time_import(preknown_import) {
            (*this).well_known_status = preknown_import;
            if matches!(preknown_import, WellKnownImport::ConfigureAllPrototypes) {
                // Note: this relies on no other WKI storing the same Smi in the
                // FixedArray. If that ever becomes a problem, we could switch to some
                // unique symbol (in read-only space). As of this writing, there are only
                // two other users of this array, and they both store HeapObjects.
                <TaggedArrayBase<FixedArray, Object>>::set(
                    WasmTrustedInstanceData::well_known_imports(trusted_instance_data.arrow().arrow().arrow()).arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    func_index as u32,
                    Smi::from_int(WellKnownImport::ConfigureAllPrototypes as i32),
                );
            }
            return ImportCallKind::JSFunction;
        }
        let isolate = Isolate::Current();
        if is_wasm_suspending_object_heap_object((*this).callable.deref().base) {
            (*this).suspend = Suspend::Suspend;
            (*this).callable = DirectHandle::<JSReceiver>::from_handle(handle::<Tagged<JSReceiver>, JSReceiver>(
                WasmSuspendingObject::callable(
                    cast::<Tagged<JSReceiver>, Tagged<WasmSuspendingObject>, WasmSuspendingObject, JSReceiver>(
                        (*this).callable.deref(),
                    )
                    .arrow(),
                ),
                isolate,
            ));
        }
        if !(*this).trusted_function_data.is_null() {
            let mut data = <Tagged<WasmExportedFunctionData>>::new();
            if try_cast_tagged::<
                WasmFunctionData,
                TaggedHeapObject,
                Tagged<WasmExportedFunctionData>,
                WasmExportedFunctionData,
                CastTraitsWasmExportedFunctionData,
                (),
            >((*this).trusted_function_data.deref(), &raw mut data)
            {
                if !TypeCanonicalizer::is_canonical_subtype(
                    get_type_canonicalizer(),
                    CanonicalSig::index(WasmInternalFunction::sig(
                        WasmFunctionData::internal(data.arrow() as *const WasmFunctionData).arrow(),
                    )),
                    expected_type,
                ) {
                    return ImportCallKind::LinkError;
                }
                let function_index = WasmExportedFunctionData::function_index(data.arrow()) as u32;
                if function_index
                    >= (*WasmTrustedInstanceData::module(WasmExportedFunctionData::instance_data(data.arrow()).arrow()))
                        .num_imported_functions
                {
                    return ImportCallKind::WasmToWasm;
                }
                let mut entry = ImportedFunctionEntry::new(
                    direct_handle_tagged::<Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData>(
                        WasmExportedFunctionData::instance_data(data.arrow()),
                        isolate,
                    ),
                    function_index as i32,
                );
                let import_data = trusted_cast::<TaggedObject, Tagged<WasmImportData>, WasmImportData, Object>(
                    ImportedFunctionEntry::implicit_arg(&raw mut entry),
                );
                if WasmInternalFunction::sig(
                    WasmFunctionData::internal(data.arrow() as *const WasmFunctionData).arrow(),
                ) != expected_sig
                    || WasmImportData::native_context(import_data.arrow()).base.base.ne(Isolate::raw_native_context(
                        isolate,
                    )
                    .base
                    .base)
                {
                    if !FlagValues::WASM_JITLESS.to_bool() {
                        return ImportCallKind::ReexportedJSFunction;
                    }
                    // In jitless mode, fall through without unwrapping so direct
                    // JS-compatible calls invoke the exported function's JS-to-Wasm
                    // interpreter wrapper, preserving its signature checks.
                } else {
                    // Resolve the shortcut to the underlying callable and continue.
                    (*this).suspend = WasmImportData::suspend(import_data.arrow());
                    Self::set_callable(this, isolate, ImportedFunctionEntry::callable(&raw mut entry));
                }
            }
        }
        if WasmCapiFunction::is_wasm_capi_function(TaggedObject::from_tagged_impl((*this).callable.deref().base.base)) {
            // TODO(jkummerow): Update this to follow the style of the other kinds of
            // functions.
            let capi_function =
                cast::<DirectHandle<JSReceiver>, DirectHandle<WasmCapiFunction>, WasmCapiFunction, JSReceiver>(
                    (*this).callable,
                );
            if !WasmCapiFunction::matches_signature(
                capi_function.arrow().arrow().arrow(),
                CanonicalSig::index(expected_sig),
            ) {
                return ImportCallKind::LinkError;
            }
            return ImportCallKind::WasmToCapi;
        }
        // Assuming we are calling to JS, check whether this would be a runtime error.
        if !is_js_compatible_signature(expected_sig) {
            return ImportCallKind::RuntimeTypeError;
        }
        // Check if this can be a JS fast API call.
        if V8_FLAGS.turbo_fast_api_calls.to_bool() && resolve_bound_js_fast_api_function(expected_sig, (*this).callable)
        {
            return ImportCallKind::WasmToJSFastApi;
        }
        (*this).well_known_status =
            check_for_well_known_import(trusted_instance_data, func_index, (*this).callable, expected_sig);
        if matches!((*this).well_known_status, WellKnownImport::LinkError) {
            return ImportCallKind::LinkError;
        }
        // TODO(jkummerow): It would be nice to return {kJSFunction} here
        // whenever {well_known_status != kGeneric}, so that the generic wrapper
        // can be used instead of a compiled wrapper; but that requires adding
        // support for calling bound functions to the generic wrapper first.

        if is_js_function_heap_object((*this).callable.deref().base) {
            let function =
                cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>((*this).callable);
            let shared = DirectHandle::<SharedFunctionInfo>::with_object(
                JSFunction::shared(function.arrow().arrow().arrow()),
                isolate,
            );
            if is_class_constructor(SharedFunctionInfo::kind(shared.arrow().arrow().arrow())) {
                // Class constructor will throw anyway.
                return ImportCallKind::UseCallBuiltin;
            }
            return ImportCallKind::JSFunction;
        }
        // Unknown case. Use the call builtin.
        ImportCallKind::UseCallBuiltin
    }
}

/// A helper class to simplify instantiating a module from a module object.
/// It closes over the {Isolate}, the {ErrorThrower}, etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceBuilder {
    pub isolate: *mut Isolate,
    pub context_id: RecorderContextId,
    pub native_module: shared_ptr<NativeModule>,
    pub wire_bytes: ConstVector<u8>,
    pub enabled: WasmEnabledFeatures,
    pub module: *const WasmModule,
    pub thrower: *mut ErrorThrower,
    pub untrusted_module_object: DirectHandle<WasmModuleObject>,
    pub trusted_data: DirectHandle<WasmTrustedInstanceData>,
    pub ffi: MaybeDirectHandle<JSReceiver>,
    pub maybe_instance_map: MaybeDirectHandle<Map>,
    pub untagged_globals: DirectHandle<ByteArray>,
    pub tagged_globals: DirectHandle<FixedArray>,
    pub tags_wrappers: DirectHandleVector<WasmTagObject>,
    pub start_function: DirectHandle<JSFunction>,
    pub sanitized_imports: DirectHandleVector<Object>,
    pub well_known_imports: vector<WellKnownImport, allocator<WellKnownImport>>,
    /// We pass this {Zone} to the temporary {WasmFullDecoder} we allocate during
    /// each call to {evaluate_constant_expression}, and reset it after each such
    /// call. This has been found to improve performance a bit over allocating a
    /// new {Zone} each time.
    pub init_expr_zone: Zone,
}

impl InstanceBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Zone::destroy(&raw mut (*this).init_expr_zone);
        vector::<WellKnownImport, allocator<WellKnownImport>>::destroy(&raw mut (*this).well_known_imports);
        DirectHandleVector::<Object>::destroy(&raw mut (*this).sanitized_imports);
        DirectHandleVector::<WasmTagObject>::destroy(&raw mut (*this).tags_wrappers);
        <shared_ptr<NativeModule>>::destroy(&raw mut (*this).native_module);
    }

    #[inline]
    pub unsafe fn import_name(ret: *mut string, this: *mut Self, index: u32) {
        let import = vector::<WasmImport, allocator<WasmImport>>::index(
            &raw const (*(*this).module).import_table,
            index as usize,
        );
        let wire_bytes_start = (*this).wire_bytes.data() as *const i8;
        rt::object!(oss = ostringstream::construct());
        print_str(ostream::shl_u32(print_str(oss as *mut ostream, c"Import #".as_ptr()), index), c" \"".as_ptr());
        ostream::write(
            oss as *mut ostream,
            wire_bytes_start.offset((*import).module_name.offset() as isize),
            (*import).module_name.length() as isize,
        );
        print_str(oss as *mut ostream, c"\" \"".as_ptr());
        ostream::write(
            oss as *mut ostream,
            wire_bytes_start.offset((*import).field_name.offset() as isize),
            (*import).field_name.length() as isize,
        );
        print_str(oss as *mut ostream, c"\"".as_ptr());
        ostringstream::str(ret, oss);
    }

    #[inline]
    pub unsafe fn import_name_with_module_name(
        ret: *mut string,
        this: *mut Self,
        index: u32,
        module_name: DirectHandle<String>,
    ) {
        rt::object!(oss = ostringstream::construct());
        print_str(
            print_str(
                print_str(
                    ostream::shl_u32(print_str(oss as *mut ostream, c"Import #".as_ptr()), index),
                    c" \"".as_ptr(),
                ),
                rt::scoped(String::to_c_string(module_name.arrow().arrow().arrow(), std::ptr::null_mut::<usize>()))
                    .0
                    .get(),
            ),
            c"\"".as_ptr(),
        );
        ostringstream::str(ret, oss);
    }
}

impl rt::Destroy for InstanceBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstanceBuilder) { InstanceBuilder::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteOutPGOTask {
    pub base: Task,
    pub native_module: weak_ptr<NativeModule>,
}

impl WriteOutPGOTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const WriteOutPGOTaskVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(WRITE_OUT_PGO_TASK_VTABLE);
        weak_ptr::<NativeModule>::destroy(&raw mut (*this).native_module);
        Task::destroy(this as *mut Task);
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(WriteOutPGOTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl WriteOutPGOTask {
    #[inline]
    pub unsafe fn new(mut native_module: weak_ptr<NativeModule>) -> Self {
        let _native_module = rt::guard(&raw mut native_module);
        let mut this =
            Self { base: Task::new(), native_module: weak_ptr::<NativeModule>::new_move(&raw mut native_module) };
        this.base.vptr = rt::table!(WRITE_OUT_PGO_TASK_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::scoped!(
            shared_ptr<NativeModule>,
            native_module = weak_ptr::<NativeModule>::lock(&raw const (*this).native_module)
        );
        if !native_module.to_bool() {
            return;
        }
        dump_profile_to_file(
            NativeModule::module(native_module.arrow()),
            NativeModule::wire_bytes(native_module.arrow()),
            NativeModule::tiering_budget_array(native_module.arrow()),
        );
        Self::schedule(weak_ptr::<NativeModule>::new_copy((*this).native_module));
    }

    #[inline]
    pub unsafe fn schedule(mut native_module: weak_ptr<NativeModule>) {
        let _native_module = rt::guard(&raw mut native_module);
        // Write out PGO info every 10 seconds.
        Platform::post_delayed_task_on_worker_thread(
            V8::get_current_platform(),
            TaskPriority::UserVisible,
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr::<unique_ptr<Self, default_delete<Self>>, Self>(
                &mut rt::scoped(make_unique_with_args_2::<*mut weak_ptr<NativeModule>, Self, weak_ptr<NativeModule>>(
                    &raw mut native_module,
                ))
                .0,
            ),
            10.0,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_261_VALUE.p() }),
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteOutPGOTaskVtable {
    pub destroy: unsafe fn(*mut WriteOutPGOTask),
    pub delete: unsafe fn(*mut WriteOutPGOTask),
    pub run: unsafe fn(*mut WriteOutPGOTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static WRITE_OUT_PGO_TASK_VTABLE: rt::Const<(rt::VTable<WriteOutPGOTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteOutPGOTaskVtable {
        destroy: WriteOutPGOTask::destroy,
        delete: |p0| unsafe {
            WriteOutPGOTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: WriteOutPGOTask::run,
    },
},));

rt::forward!(WriteOutPGOTask as NewWithNativeModule<weak_ptr<NativeModule>>: new(native_module: weak_ptr<NativeModule>) -> Self = Self::new);

pub unsafe fn instantiate_to_instance_object(
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
    module_object: DirectHandle<WasmModuleObject>,
    imports: MaybeDirectHandle<JSReceiver>,
    maybe_instance_map: MaybeDirectHandle<Map>,
) -> MaybeDirectHandle<WasmInstanceObject> {
    let context_id = Isolate::get_or_register_recorder_context_id(
        isolate,
        DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
    );
    rt::object!(
        builder = InstanceBuilder::construct(isolate, context_id, thrower, module_object, imports, maybe_instance_map)
    );
    let instance_object = InstanceBuilder::build(builder);
    if !instance_object.is_null() {
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = WasmModuleObject::native_module(module_object.arrow().arrow().arrow())
        );
        if V8_FLAGS.wasm_pgo_to_file.to_bool()
            && NativeModule::should_pgo_data_be_written(CppGCManagedPtr::<NativeModule>::arrow_mut(
                &raw mut native_module,
            ))
            && (*NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module)))
                .num_declared_functions
                > 0
        {
            WriteOutPGOTask::schedule(weak_ptr::<NativeModule>::from_shared_ptr(
                rt::scoped(CppGCManagedPtr::<NativeModule>::as_shared_ptr_move(&raw mut native_module)).0,
            ));
        }
        if InstanceBuilder::execute_start_function(builder) {
            return instance_object;
        }
    }
    MaybeDirectHandle::new()
}

impl InstanceBuilder {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        context_id: RecorderContextId,
        thrower: *mut ErrorThrower,
        module_object: DirectHandle<WasmModuleObject>,
        ffi: MaybeDirectHandle<JSReceiver>,
        maybe_instance_map: MaybeDirectHandle<Map>,
    ) {
        (*this).isolate = isolate;
        (*this).context_id = context_id;
        (*this).native_module = {
            CppGCManagedPtr::<NativeModule>::as_shared_ptr_move(
                &mut rt::scoped(WasmModuleObject::native_module(module_object.arrow().arrow().arrow())).0,
            )
        };
        (*this).wire_bytes = NativeModule::wire_bytes((*this).native_module.arrow());
        (*this).enabled = NativeModule::enabled_features((*this).native_module.arrow());
        (*this).module = NativeModule::module((*this).native_module.arrow());
        (*this).thrower = thrower;
        (*this).untrusted_module_object = module_object;
        (*this).trusted_data = DirectHandle::<WasmTrustedInstanceData>::new();
        (*this).ffi = ffi;
        (*this).maybe_instance_map = maybe_instance_map;
        (*this).untagged_globals = DirectHandle::<ByteArray>::new();
        (*this).tagged_globals = DirectHandle::<FixedArray>::new();
        (*this).tags_wrappers = DirectHandleVector::<WasmTagObject>::new(isolate);
        (*this).start_function = DirectHandle::<JSFunction>::new();
        (*this).sanitized_imports = DirectHandleVector::<Object>::new(isolate);
        (*this).well_known_imports = vector::<WellKnownImport, allocator<WellKnownImport>>::new();
        Zone::construct(
            &raw mut (*this).init_expr_zone,
            Isolate::allocator((*this).isolate),
            c"constant expression zone".as_ptr(),
        );
        DirectHandleVector::<Object>::reserve(
            &raw mut (*this).sanitized_imports,
            vector::<WasmImport, allocator<WasmImport>>::size(&raw const (*(*this).module).import_table),
        );
        vector::<WellKnownImport, allocator<WellKnownImport>>::reserve_4(
            &raw mut (*this).well_known_imports,
            (*(*this).module).num_imported_functions as usize,
        );
    }

    /// Build an instance, in all of its glory.
    pub unsafe fn build(this: *mut Self) -> MaybeDirectHandle<WasmInstanceObject> {
        // Will check whether {ffi} is available.
        Self::sanitize_imports(this);
        if ErrorThrower::error((*this).thrower) {
            return MaybeDirectHandle::new();
        }
        // From here on, we expect the build pipeline to run without exiting to JS.
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate((*this).isolate));
        // Remember the start of instantiation, if we have a high resolution timer.
        let mut start = TimeTicks::new();
        if TimeTicks::is_high_resolution() {
            start = TimeTicks::now();
        }
        // Phase 1: uses a {TrustedPointerPublishingScope} to make the new,
        // partially-initialized instance inaccessible in case of failure.
        if Self::build_phase1(this, no_js).is_nothing() {
            return MaybeDirectHandle::new();
        }
        // Phase 2: assumes that the new instance is already sufficiently
        // consistently initialized to be exposed to user code.
        if Self::build_phase2(this).is_nothing() {
            return MaybeDirectHandle::new();
        }
        let mut module_instantiated = WasmModuleInstantiated {
            async_: false,
            success: true,
            imported_function_count: (*(*this).module).num_imported_functions as usize,
            wall_clock_duration_in_us: -1,
        };
        if !start.base.is_null() {
            let duration = TimeTicks::now().base.sub(start);
            module_instantiated.wall_clock_duration_in_us = TimeDelta::in_microseconds(&raw const duration);
            TimedHistogram::add_timed_sample(
                Counters::wasm_instantiate_wasm_module_time(Isolate::counters((*this).isolate)),
                duration,
            );
        }
        Recorder::delay_main_thread_event::<WasmModuleInstantiated>(
            (*Isolate::metrics_recorder((*this).isolate)).arrow(),
            &raw const module_instantiated,
            (*this).context_id,
        );
        // Publish any delayed counter updates.
        DelayedCounterUpdates::publish(NativeModule::counter_updates((*this).native_module.arrow()), (*this).isolate);
        <WasmWrapperCache<ImportWrapperCacheKey>>::publish_counter_updates(
            get_wasm_import_wrapper_cache() as *mut WasmWrapperCache<ImportWrapperCacheKey>,
            (*this).isolate,
        );
        WasmWrapperCache::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>::publish_counter_updates(
            get_wasm_stack_entry_wrapper_cache()
                as *mut WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>,
            (*this).isolate,
        );
        MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<Tagged<WasmInstanceObject>, WasmInstanceObject>(
            WasmTrustedInstanceData::instance_object((*this).trusted_data.arrow().arrow().arrow()),
            (*this).isolate,
        ))
    }

    /// Creation of a Wasm instance with {Build()} is split into several phases:
    ///
    /// First phase: initializes (trusted) objects, so if it fails halfway
    /// through (when validation errors are encountered), it must not leave
    /// pointers to half-initialized objects elsewhere in memory (e.g. it
    /// must not register the instance in "uses" lists, nor write active
    /// element segments into imported tables).
    pub unsafe fn build_phase1(this: *mut Self, no_js: *const DisallowJavascriptExecution) -> Maybe<bool> {
        // Any trusted pointers created here will be zapped unless instantiation
        // successfully runs to completion, to prevent trusted objects that violate
        // their own internal invariants because they're only partially-initialized
        // from becoming accessible to untrusted code.
        // We assume failure for now, and will update to success later.
        rt::object!(publish_trusted_objects = TrustedPointerPublishingScope::construct((*this).isolate, no_js));
        TrustedPointerPublishingScope::mark_failure(publish_trusted_objects);
        // --------------------------------------------------------------------------
        // Create the WebAssembly.Instance object.
        // --------------------------------------------------------------------------
        if FlagValues::TRACE_WASM_INSTANCES.to_bool() {
            print_f(c"New module instantiation for %p\n".as_ptr(), rt::va!((*this).native_module.get()));
        }
        (*this).trusted_data = WasmTrustedInstanceData::make(
            (*this).isolate,
            (*this).untrusted_module_object,
            <shared_ptr<NativeModule>>::new_copy((*this).native_module),
            (*this).maybe_instance_map,
        );
        // --------------------------------------------------------------------------
        // Set up the memory buffers and memory objects and attach them to the
        // instance.
        // --------------------------------------------------------------------------
        let memory_objects = DirectHandle::<FixedArray>::with_object(
            WasmTrustedInstanceData::memory_objects((*this).trusted_data.arrow().arrow().arrow()),
            (*this).isolate,
        );
        // First process all imported memories, then allocate non-imported ones.
        if !Self::process_imported_memories(this, memory_objects) {
            return Maybe::<bool>::new();
        }
        const { assert!(V8_MAX_WASM_MEMORIES <= MAX_UINT32 as usize) };
        let num_memories =
            vector::<WasmMemory, allocator<WasmMemory>>::size(&raw const (*(*this).module).memories) as u32;
        for memory_index in 0..num_memories {
            if !is_undefined_object(<TaggedArrayBase<FixedArray, Object>>::get(
                memory_objects.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                memory_index,
            )) {
                continue;
            }
            let mut memory_object = DirectHandle::<WasmMemoryObject>::new();
            if Self::allocate_memory(this, memory_index).to_handle(&raw mut memory_object) {
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    memory_objects.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    memory_index,
                    TaggedObject::from_tagged_impl(memory_object.deref().base.base),
                    DEFAULT_MODE,
                );
            } else {
                return Maybe::<bool>::new();
            }
        }
        // --------------------------------------------------------------------------
        // Set up the globals for the new instance.
        // --------------------------------------------------------------------------
        let untagged_globals_buffer_size = (*(*this).module).untagged_globals_buffer_size;
        if untagged_globals_buffer_size > 0 {
            (*this).untagged_globals = DirectHandle::<ByteArray>::from_handle(FactoryBase::<Factory>::new_byte_array(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                untagged_globals_buffer_size,
                AllocationType::Old,
                AllocationAlignment::TaggedAligned,
            ));
            fill_u8(
                <PrimitiveArrayBase<ByteArray, u8>>::begin(
                    (*this).untagged_globals.arrow().arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
                ),
                <PrimitiveArrayBase<ByteArray, u8>>::end(
                    (*this).untagged_globals.arrow().arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
                ),
                &0,
            );
            WasmTrustedInstanceData::set_untagged_globals_buffer(
                (*this).trusted_data.arrow().arrow().arrow(),
                (*this).untagged_globals.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        let tagged_globals_buffer_size = (*(*this).module).tagged_globals_buffer_size;
        if tagged_globals_buffer_size > 0 {
            (*this).tagged_globals = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                tagged_globals_buffer_size,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            WasmTrustedInstanceData::set_tagged_globals_buffer(
                (*this).trusted_data.arrow().arrow().arrow(),
                (*this).tagged_globals.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        // --------------------------------------------------------------------------
        // Set up the array of references to imported globals' array buffers.
        // --------------------------------------------------------------------------
        if (*(*this).module).num_imported_mutable_globals > 0 {
            // TODO(binji): This allocates one slot for each mutable global, which is
            // more than required if multiple globals are imported from the same
            // module.
            let buffers_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                (*(*this).module).num_imported_mutable_globals,
                AllocationType::Old,
                AllocationHint::new(),
            ));
            WasmTrustedInstanceData::set_imported_mutable_globals_buffers(
                (*this).trusted_data.arrow().arrow().arrow(),
                buffers_array.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        // --------------------------------------------------------------------------
        // Set up the tag table used for exception tag checks.
        // --------------------------------------------------------------------------
        let tags_count = vector::<WasmTag, allocator<WasmTag>>::size(&raw const (*(*this).module).tags) as i32;
        if tags_count > 0 {
            let tag_table =
                DirectHandle::<TrustedFixedArray>::from_handle(FactoryBase::<Factory>::new_trusted_fixed_array(
                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                    tags_count as u32,
                    AllocationType::Trusted,
                ));
            WasmTrustedInstanceData::set_tags_table(
                (*this).trusted_data.arrow().arrow().arrow(),
                tag_table.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            DirectHandleVector::<WasmTagObject>::resize(&raw mut (*this).tags_wrappers, tags_count as usize);
        }
        // --------------------------------------------------------------------------
        // Set up table storage space, and initialize it for non-imported tables.
        // --------------------------------------------------------------------------
        let table_count = vector::<WasmTable, allocator<WasmTable>>::size(&raw const (*(*this).module).tables) as u32;
        if table_count > 0 {
            let tables = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                table_count,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            let dispatch_tables =
                DirectHandle::<ProtectedFixedArray>::from_handle(FactoryBase::<Factory>::new_protected_fixed_array::<
                    Isolate,
                    Heap,
                >(
                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                    table_count,
                ));
            WasmTrustedInstanceData::set_tables(
                (*this).trusted_data.arrow().arrow().arrow(),
                tables.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            WasmTrustedInstanceData::set_dispatch_tables(
                (*this).trusted_data.arrow().arrow().arrow(),
                dispatch_tables.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            for i in (*(*this).module).num_imported_tables..table_count {
                let table =
                    vector::<WasmTable, allocator<WasmTable>>::index(&raw const (*(*this).module).tables, i as usize);
                let canonical_type = WasmModule::canonical_type((*this).module, (*table).type_);
                // Initialize tables with null for now. We will initialize non-defaultable
                // tables later, in {set_table_initial_values}.
                let mut dispatch_table = DirectHandle::<WasmDispatchTable>::new();
                let table_obj = WasmTableObject::make(
                    (*this).isolate,
                    (*this).trusted_data,
                    (*table).type_,
                    canonical_type,
                    (*table).initial_size,
                    (*table).has_maximum_size,
                    (*table).maximum_size,
                    DirectHandle::<Object>::from_direct_handle_heap_object(if (*table).type_.base.use_wasm_null() {
                        DirectHandle::<HeapObject>::from_handle_wasm_null(FactoryBase::<Factory>::wasm_null(
                            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                        ))
                    } else {
                        DirectHandle::<HeapObject>::from_handle_null(FactoryBase::<Factory>::null_value(
                            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                        ))
                    }),
                    (*table).address_type,
                    &raw mut dispatch_table,
                    MaybeDirectHandle::<Map>::new(),
                );
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    tables.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i,
                    TaggedObject::from_tagged_impl(table_obj.deref().base.base),
                    DEFAULT_MODE,
                );
                TaggedArrayBaseProtectedFixedArray::set_value(
                    dispatch_tables.arrow().arrow().arrow() as *mut TaggedArrayBaseProtectedFixedArray,
                    i,
                    TaggedUnion::<Union<Smi, TrustedObject>, TaggedObject>::from_tagged::<WasmDispatchTable>(
                        dispatch_table.deref(),
                    ),
                    DEFAULT_MODE,
                );
                if i == 0 {
                    WasmTrustedInstanceData::set_dispatch_table0(
                        (*this).trusted_data.arrow().arrow().arrow(),
                        dispatch_table.deref(),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
            }
        }
        // --------------------------------------------------------------------------
        // Process the imports for the module.
        // --------------------------------------------------------------------------
        if !vector::<WasmImport, allocator<WasmImport>>::empty(&raw const (*(*this).module).import_table) {
            if !Self::process_imports(this) {
                return Maybe::<bool>::new();
            }
        }
        // --------------------------------------------------------------------------
        // Create maps for managed objects (GC proposal).
        // Must happen before {init_globals} because globals can refer to these maps.
        // --------------------------------------------------------------------------
        if !vector::<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>::empty(
            &raw const (*(*this).module).isorecursive_canonical_type_ids,
        ) {
            // Make sure all canonical indices have been set.
            TypeCanonicalizer::prepare_for_canonical_type_id(
                (*this).isolate,
                WasmModule::max_canonical_type_index((*this).module),
                SharedFlag::from_copy((*(*this).module).has_shared_part),
            );
        }
        let managed_object_maps = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            vector::<TypeDefinition, allocator<TypeDefinition>>::size(&raw const (*(*this).module).types) as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut index: u32 = 0;
        while (index as usize)
            < vector::<TypeDefinition, allocator<TypeDefinition>>::size(&raw const (*(*this).module).types)
        {
            create_map_for_type(
                (*this).isolate,
                (*this).module,
                ModuleTypeIndex { base: TypeIndex { index } },
                managed_object_maps,
            );
            index = index.wrapping_add(1);
        }
        WasmTrustedInstanceData::set_managed_object_maps(
            (*this).trusted_data.arrow().arrow().arrow(),
            managed_object_maps.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // --------------------------------------------------------------------------
        // Allocate the array that will hold type feedback vectors.
        // --------------------------------------------------------------------------
        if V8_FLAGS.wasm_inlining.to_bool() {
            let num_functions = (*(*this).module).num_declared_functions as i32;
            // Zero-fill the array so we can do a quick Smi-check to test if a given
            // slot was initialized.
            let vectors = FactoryBase::<Factory>::new_fixed_array_with_zeroes::<Isolate>(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                num_functions as u32,
                AllocationType::Old,
            );
            WasmTrustedInstanceData::set_feedback_vectors(
                (*this).trusted_data.arrow().arrow().arrow(),
                vectors.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        // --------------------------------------------------------------------------
        // Process the initialization for the module's globals.
        // --------------------------------------------------------------------------
        Self::init_globals(this);
        if ErrorThrower::error((*this).thrower) {
            return Maybe::<bool>::new();
        }
        // --------------------------------------------------------------------------
        // Initialize non-defaultable tables.
        // --------------------------------------------------------------------------
        Self::set_table_initial_values(this);
        if ErrorThrower::error((*this).thrower) {
            return Maybe::<bool>::new();
        }
        // --------------------------------------------------------------------------
        // Initialize the tags table.
        // --------------------------------------------------------------------------
        if tags_count > 0 {
            Self::initialize_tags(this);
        }
        // --------------------------------------------------------------------------
        // Set up uninitialized element segments.
        // --------------------------------------------------------------------------
        if !vector::<WasmElemSegment, allocator<WasmElemSegment>>::empty(&raw const (*(*this).module).elem_segments) {
            let elements = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                vector::<WasmElemSegment, allocator<WasmElemSegment>>::size(&raw const (*(*this).module).elem_segments)
                    as u32,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            let mut i: u32 = 0;
            while (i as usize)
                < vector::<WasmElemSegment, allocator<WasmElemSegment>>::size(
                    &raw const (*(*this).module).elem_segments,
                )
            {
                // Initialize declarative segments as empty. The rest remain
                // uninitialized.
                let is_declarative = matches!(
                    (*vector::<WasmElemSegment, allocator<WasmElemSegment>>::index(
                        &raw const (*(*this).module).elem_segments,
                        i as usize
                    ))
                    .status,
                    WasmElemSegmentStatus::StatusDeclarative
                );
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    elements.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i,
                    if is_declarative {
                        cast::<Tagged<FixedArray>, TaggedObject, Object, FixedArray>(
                            FactoryBase::<Factory>::empty_fixed_array(
                                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
                            )
                            .deref(),
                        )
                    } else {
                        TaggedObject::from_tagged_impl(
                            FactoryBase::<Factory>::undefined_value(
                                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
                            )
                            .deref()
                            .base
                            .base,
                        )
                    },
                    DEFAULT_MODE,
                );
                i = i.wrapping_add(1);
            }
            WasmTrustedInstanceData::set_element_segments(
                (*this).trusted_data.arrow().arrow().arrow(),
                elements.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        // --------------------------------------------------------------------------
        // Create a wrapper for the start function.
        // --------------------------------------------------------------------------
        if (*(*this).module).start_function_index >= 0 {
            let start_index = (*(*this).module).start_function_index;
            let function = vector::<WasmFunction, allocator<WasmFunction>>::index(
                &raw const (*(*this).module).functions,
                start_index as usize,
            );
            if (*function).imported {
                let mut entry =
                    ImportedFunctionEntry::new((*this).trusted_data, (*(*this).module).start_function_index);
                let callable = ImportedFunctionEntry::maybe_callable(&raw mut entry);
                if is_js_function(callable) {
                    // If the start function was imported and calls into Blink, we have
                    // to pretend that the V8 API was used to enter its correct context.
                    // In order to simplify entering the context in {execute_start_function}
                    // below, we just record the callable as the start function.
                    (*this).start_function = direct_handle_tagged::<Tagged<JSFunction>, JSFunction>(
                        cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(callable),
                        (*this).isolate,
                    );
                }
            }
            if (*this).start_function.is_null() {
                // TODO(clemensb): Don't generate an exported function for the start
                // function. Use CWasmEntry instead.
                let func_ref = WasmTrustedInstanceData::get_or_create_func_ref(
                    (*this).isolate,
                    (*this).trusted_data,
                    start_index,
                    PrecreateExternal::PrecreateExternal,
                );
                let internal = DirectHandle::<WasmInternalFunction>::with_object(
                    WasmFuncRef::internal(
                        func_ref.arrow().arrow().arrow(),
                        IsolateForSandbox::new::<Isolate>((*this).isolate),
                    ),
                    (*this).isolate,
                );
                (*this).start_function = WasmInternalFunction::get_or_create_external(internal);
            }
        }
        if FlagValues::TRACE_WASM_INSTANCES.to_bool() {
            print_f(c"Successfully built instance for module %p\n".as_ptr(), rt::va!((*this).native_module.get()));
        }
        // Skip this event because not (yet) supported by Chromium.

        // v8::metrics::WasmInterpreterJitStatus jit_status;
        // jit_status.jitless = v8_flags.wasm_jitless;
        // isolate->metrics_recorder()->delay_main_thread_event(jit_status,
        // context_id);
        TrustedPointerPublishingScope::mark_success(publish_trusted_objects);
        Self::build_phase1_infallible(this);
        just::<bool>(true)
    }

    /// The last part of the first phase finalizes initialization of trusted
    /// objects and creates pointers from elsewhere to them. This sub-phase
    /// can never fail, but should still happen under the lifetime of the
    /// TrustedPointerPublishingScope.
    /// When reaching the end of this phase, all created objects (for the
    /// instance, tables, globals, etc) must be in fully initialized and
    /// self-consistent state, ready to execute user code (such as the "start"
    /// function, or fallible user-provided initializers).
    pub unsafe fn build_phase1_infallible(this: *mut Self) {
        // --------------------------------------------------------------------------
        // Register with memories.
        // --------------------------------------------------------------------------
        let num_memories = vector::<WasmMemory, allocator<WasmMemory>>::size(&raw const (*(*this).module).memories);
        let memory_objects = DirectHandle::<FixedArray>::with_object(
            WasmTrustedInstanceData::memory_objects((*this).trusted_data.arrow().arrow().arrow()),
            (*this).isolate,
        );
        let mut i: u32 = 0;
        while (i as usize) < num_memories {
            let memory = DirectHandle::<WasmMemoryObject>::with_object(
                cast::<TaggedObject, Tagged<WasmMemoryObject>, WasmMemoryObject, Object>(<TaggedArrayBase<
                    FixedArray,
                    Object,
                >>::get(
                    memory_objects.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )),
                (*this).isolate,
            );
            WasmMemoryObject::use_in_instance((*this).isolate, memory, (*this).trusted_data, i);
            i = i.wrapping_add(1);
        }
        // --------------------------------------------------------------------------
        // Register with tables.
        // --------------------------------------------------------------------------
        let num_tables = vector::<WasmTable, allocator<WasmTable>>::size(&raw const (*(*this).module).tables);
        let mut i: u32 = 0;
        while (i as usize) < num_tables {
            'next: {
                let mut dispatch_table = <Tagged<WasmDispatchTable>>::new();
                if !try_cast_tagged::<
                    WasmDispatchTable,
                    TaggedHeapObject,
                    Tagged<WasmDispatchTable>,
                    WasmDispatchTable,
                    CastTraitsWasmDispatchTable,
                    (),
                >(
                    WasmTrustedInstanceData::dispatch_table((*this).trusted_data.arrow().arrow().arrow(), i),
                    &raw mut dispatch_table,
                ) {
                    // Not a function table.
                    break 'next;
                }
                let dispatch_table_handle =
                    DirectHandle::<WasmDispatchTable>::with_object(dispatch_table, (*this).isolate);
                WasmDispatchTable::add_use((*this).isolate, dispatch_table_handle, (*this).trusted_data, i as i32);
            }
            i = i.wrapping_add(1);
        }
        // --------------------------------------------------------------------------
        // Insert the new instance into the script's weak list of instances. This
        // list is used for breakpoints affecting all instances belonging to the
        // script.
        // --------------------------------------------------------------------------
        let mut weak_instance_list = DirectHandle::<WeakArrayList>::with_object(
            Script::wasm_weak_instance_list(
                WasmModuleObject::script((*this).untrusted_module_object.arrow().arrow().arrow()).arrow(),
            ),
            (*this).isolate,
        );
        let instance_object = DirectHandle::<WasmInstanceObject>::with_object(
            WasmTrustedInstanceData::instance_object((*this).trusted_data.arrow().arrow().arrow()),
            (*this).isolate,
        );
        weak_instance_list = WeakArrayList::append(
            (*this).isolate,
            weak_instance_list,
            MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_wasm_instance_object(
                instance_object,
            )),
            AllocationType::Young,
        );
        Script::set_wasm_weak_instance_list(
            WasmModuleObject::script((*this).untrusted_module_object.arrow().arrow().arrow()).arrow(),
            weak_instance_list.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Second phase: runs module-provided initializers and as such can fail,
    /// but may assume that just-created objects have been initialized to a
    /// consistent state, and *must* assume that these objects are already
    /// reachable from elsewhere (so must no longer be made inaccessible on
    /// failure).
    pub unsafe fn build_phase2(this: *mut Self) -> Maybe<bool> {
        // --------------------------------------------------------------------------
        // Set up the exports object for the new instance.
        // --------------------------------------------------------------------------
        Self::process_exports(this);
        if ErrorThrower::error((*this).thrower) {
            return Maybe::<bool>::new();
        }
        // --------------------------------------------------------------------------
        // Load element segments into tables.
        // --------------------------------------------------------------------------
        if vector::<WasmTable, allocator<WasmTable>>::size(&raw const (*(*this).module).tables) > 0 {
            Self::load_table_segments(this);
            if ErrorThrower::error((*this).thrower) {
                return Maybe::<bool>::new();
            }
        }
        // --------------------------------------------------------------------------
        // Initialize the memory by loading data segments.
        // --------------------------------------------------------------------------
        if !vector::<WasmDataSegment, allocator<WasmDataSegment>>::empty(&raw const (*(*this).module).data_segments) {
            Self::load_data_segments(this);
            if ErrorThrower::error((*this).thrower) {
                return Maybe::<bool>::new();
            }
        }
        just::<bool>(true)
    }

    /// Run the start function, if any.
    pub unsafe fn execute_start_function(this: *mut Self) -> bool {
        if (*this).start_function.is_null() {
            // No start function.
            return true;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        // In case the start function calls out to Blink, we have to make sure that
        // the correct "entered context" is available. This is the equivalent of
        // v8::Context::enter() and must happen in addition to the function call
        // sequence doing the compiled version of "isolate->set_context(...)".
        let hsi = Isolate::handle_scope_implementer((*this).isolate);
        HandleScopeImplementer::enter_context(
            hsi,
            JSFunction::native_context((*this).start_function.arrow().arrow().arrow()),
        );
        // Call the JS function.
        let undefined = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
        ));
        let retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_direct_handle_js_function((*this).start_function),
            undefined,
            ConstVector::<DirectHandle<Object>>::new(),
        ));
        HandleScopeImplementer::leave_context(hsi);
        // {start_function} has to be called only once.
        (*this).start_function = DirectHandle::<JSFunction>::new();
        if retval.is_null() {
            return false;
        }
        true
    }

    /// Look up an import value in the {ffi} object.
    pub unsafe fn lookup_import(
        this: *mut Self,
        index: u32,
        module_name: DirectHandle<String>,
        import_name: DirectHandle<String>,
    ) -> MaybeDirectHandle<Object> {
        // The caller checked that the ffi object is present; and we checked in
        // the JS-API layer that the ffi object, if present, is a JSObject.
        // Look up the module first.
        let mut module = DirectHandle::<Object>::new();
        let mut module_recv = DirectHandle::<JSReceiver>::new();
        if !Object::get_property_or_element(
            (*this).isolate,
            DirectHandle::<JSAny>::from_direct_handle_js_receiver((*this).ffi.to_handle_checked()),
            DirectHandle::<Name>::from_direct_handle(module_name),
        )
        .to_handle_direct_handle(&raw mut module)
            || !try_cast_object_direct_handle::<JSReceiver, (), (), (), ()>(module, &raw mut module_recv)
        {
            let error: *const i8 = if module.is_null() {
                c"module not found".as_ptr()
            } else {
                c"module is not an object or function".as_ptr()
            };
            {
                rt::temp!(t, string);
                ErrorThrower::type_error(
                    (*this).thrower,
                    c"%s: %s".as_ptr(),
                    rt::va!(
                        string::c_str({
                            Self::import_name_with_module_name(t.p(), this, index, module_name);
                            t.live()
                        }),
                        error
                    ),
                );
            }
            return MaybeDirectHandle::new();
        }
        let value = MaybeDirectHandle::<Object>::from_maybe_handle(Object::get_property_or_element(
            (*this).isolate,
            DirectHandle::<JSAny>::from_direct_handle_js_receiver(module_recv),
            DirectHandle::<Name>::from_direct_handle(import_name),
        ));
        if value.is_null() {
            {
                rt::temp!(t, string);
                ErrorThrower::link_error(
                    (*this).thrower,
                    c"%s: import not found".as_ptr(),
                    rt::va!(string::c_str({
                        Self::import_name(t.p(), this, index);
                        t.live()
                    })),
                );
            }
            return MaybeDirectHandle::new();
        }
        value
    }
}

pub unsafe fn maybe_mark_error(
    value: variant_2<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate>,
    thrower: *mut ErrorThrower,
) -> bool {
    if is_error(value) {
        ErrorThrower::runtime_error(
            thrower,
            c"%s".as_ptr(),
            rt::va!(MessageFormatter::template_string(to_error(value))),
        );
        return true;
    }
    false
}

impl InstanceBuilder {
    /// Load data segments into the memory.
    pub unsafe fn load_data_segments(this: *mut Self) {
        for segment in rt::each(
            vector::<WasmDataSegment, allocator<WasmDataSegment>>::begin(&raw const (*(*this).module).data_segments)
                .__i,
            vector::<WasmDataSegment, allocator<WasmDataSegment>>::end(&raw const (*(*this).module).data_segments).__i,
        ) {
            let size = (*segment).source.length();
            // Passive segments are not copied during instantiation.
            if !(*segment).active {
                continue;
            }
            let dst_memory = vector::<WasmMemory, allocator<WasmMemory>>::index(
                &raw const (*(*this).module).memories,
                (*segment).memory_index as usize,
            );
            let result = evaluate_constant_expression(
                &raw mut (*this).init_expr_zone,
                (*segment).dest_addr,
                (if WasmMemory::is_memory64(dst_memory) { WASM_I64 } else { WASM_I32 }).to_value_type(),
                (*this).module,
                (*this).isolate,
                (*this).trusted_data,
            );
            if maybe_mark_error(result, (*this).thrower) {
                return;
            }
            let dest_offset: usize = if WasmMemory::is_memory64(dst_memory) {
                let dest_offset_64 = WasmValue::to_u64(&to_value(result));
                // Clamp to {std::numeric_limits<size_t>::max()}, which is always an
                // invalid offset, so we always fail the bounds check below.
                dest_offset_64.min(usize::MAX)
            } else {
                WasmValue::to_u32(&to_value(result)) as usize
            };
            let memory_size = WasmTrustedInstanceData::memory_size(
                (*this).trusted_data.arrow().arrow().arrow(),
                (*segment).memory_index,
            );
            if !is_in_bounds_usize(dest_offset, size as usize, memory_size) {
                let segment_index = rt::ptr_diff(
                    segment,
                    vector::<WasmDataSegment, allocator<WasmDataSegment>>::data(
                        &raw const (*(*this).module).data_segments,
                    ),
                ) as usize;
                ErrorThrower::runtime_error(
                    (*this).thrower,
                    c"data segment %zu is out of bounds (offset %zu, length %u, memory size %zu)".as_ptr(),
                    rt::va!(segment_index, dest_offset, size, memory_size),
                );
                return;
            }
            let memory_base = WasmTrustedInstanceData::memory_base(
                (*this).trusted_data.arrow().arrow().arrow(),
                (*segment).memory_index,
            );
            rt::memcpy(
                memory_base.add(dest_offset) as *mut rt::c_void,
                (*this).wire_bytes.begin().offset((*segment).source.offset() as isize) as *const rt::c_void,
                size as usize,
            );
        }
    }

    pub unsafe fn write_global_value(this: *mut Self, global: *const WasmGlobal, value: *const WasmValue) {
        if FlagValues::TRACE_WASM_INSTANCES.to_bool() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_f(
                    c"init [globals_start=%p + %u] = %s, type = %s\n".as_ptr(),
                    rt::va!(
                        if (*global).type_.base.is_ref() {
                            HeapObject::address((*this).tagged_globals.arrow().arrow().arrow() as *const HeapObject)
                        } else {
                            HeapObject::address((*this).untagged_globals.arrow().arrow().arrow() as *const HeapObject)
                        } as *mut u8,
                        *(*global).index_in_buffer(),
                        string::c_str({
                            WasmValue::to_string(t.p(), value);
                            t.live()
                        }),
                        string::c_str({
                            ValueTypeBase::name(t_2.p(), &raw const (*global).type_.base);
                            t_2.live()
                        })
                    ),
                );
            }
        }
        if (*global).type_.base.is_numeric() {
            WasmValue::copy_to(value, Self::get_raw_untagged_global_ptr(this, global));
        } else {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                (*this).tagged_globals.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                *(*global).index_in_buffer(),
                WasmValue::to_ref(value).deref_object(),
                DEFAULT_MODE,
            );
        }
    }
}

/// Returns the name, Builtin ID, and "length" (in the JSFunction sense, i.e.
/// number of parameters) for the function representing the given import.
pub unsafe fn name_builtin_length(wki: WellKnownImport) -> tuple<*const i8, Builtin, i32> {
    match wki {
        WellKnownImport::ConfigureAllPrototypes => {
            make_tuple_builtin::<13>(rt::literal(b"configureAll\0"), builtin::WebAssemblyConfigureAllPrototypes, 4)
        }
        WellKnownImport::StringCast => {
            make_tuple_builtin::<5>(rt::literal(b"cast\0"), builtin::WebAssemblyStringCast, 1)
        }
        WellKnownImport::StringCastShared => {
            make_tuple_builtin::<5>(rt::literal(b"cast\0"), builtin::WebAssemblyStringCast, 1)
        }
        WellKnownImport::StringCharCodeAt => {
            make_tuple_builtin::<11>(rt::literal(b"charCodeAt\0"), builtin::WebAssemblyStringCharCodeAt, 2)
        }
        WellKnownImport::StringCharCodeAtShared => {
            make_tuple_builtin::<11>(rt::literal(b"charCodeAt\0"), builtin::WebAssemblyStringCharCodeAt, 2)
        }
        WellKnownImport::StringCodePointAt => {
            make_tuple_builtin::<12>(rt::literal(b"codePointAt\0"), builtin::WebAssemblyStringCodePointAt, 2)
        }
        WellKnownImport::StringCodePointAtShared => {
            make_tuple_builtin::<12>(rt::literal(b"codePointAt\0"), builtin::WebAssemblyStringCodePointAt, 2)
        }
        WellKnownImport::StringCompare => {
            make_tuple_builtin::<8>(rt::literal(b"compare\0"), builtin::WebAssemblyStringCompare, 2)
        }
        WellKnownImport::StringCompareShared => {
            make_tuple_builtin::<8>(rt::literal(b"compare\0"), builtin::WebAssemblyStringCompare, 2)
        }
        WellKnownImport::StringConcat => {
            make_tuple_builtin::<7>(rt::literal(b"concat\0"), builtin::WebAssemblyStringConcat, 2)
        }
        WellKnownImport::StringConcatShared => {
            make_tuple_builtin::<7>(rt::literal(b"concat\0"), builtin::WebAssemblyStringConcat, 2)
        }
        WellKnownImport::StringEquals => {
            make_tuple_builtin::<7>(rt::literal(b"equals\0"), builtin::WebAssemblyStringEquals, 2)
        }
        WellKnownImport::StringEqualsShared => {
            make_tuple_builtin::<7>(rt::literal(b"equals\0"), builtin::WebAssemblyStringEquals, 2)
        }
        WellKnownImport::StringFromCharCode => {
            make_tuple_builtin::<13>(rt::literal(b"fromCharCode\0"), builtin::WebAssemblyStringFromCharCode, 1)
        }
        WellKnownImport::StringFromCharCodeShared => {
            make_tuple_builtin::<13>(rt::literal(b"fromCharCode\0"), builtin::WebAssemblyStringFromCharCodeShared, 1)
        }
        WellKnownImport::StringFromCodePoint => {
            make_tuple_builtin::<14>(rt::literal(b"fromCodePoint\0"), builtin::WebAssemblyStringFromCodePoint, 1)
        }
        WellKnownImport::StringFromCodePointShared => {
            make_tuple_builtin::<14>(rt::literal(b"fromCodePoint\0"), builtin::WebAssemblyStringFromCodePointShared, 1)
        }
        WellKnownImport::StringFromUtf8Array => make_tuple_builtin::<26>(
            rt::literal(b"decodeStringFromUTF8Array\0"),
            builtin::WebAssemblyStringFromUtf8Array,
            3,
        ),
        WellKnownImport::StringFromUtf8ArrayShared => make_tuple_builtin::<26>(
            rt::literal(b"decodeStringFromUTF8Array\0"),
            builtin::WebAssemblyStringFromUtf8ArrayShared,
            3,
        ),
        WellKnownImport::StringFromWtf16Array => {
            make_tuple_builtin::<18>(rt::literal(b"fromCharCodeArray\0"), builtin::WebAssemblyStringFromWtf16Array, 3)
        }
        WellKnownImport::StringFromWtf16ArrayShared => make_tuple_builtin::<18>(
            rt::literal(b"fromCharCodeArray\0"),
            builtin::WebAssemblyStringFromWtf16ArrayShared,
            3,
        ),
        WellKnownImport::StringIntoUtf8Array => make_tuple_builtin::<26>(
            rt::literal(b"encodeStringIntoUTF8Array\0"),
            builtin::WebAssemblyStringIntoUtf8Array,
            3,
        ),
        WellKnownImport::StringIntoUtf8ArrayShared => make_tuple_builtin::<26>(
            rt::literal(b"encodeStringIntoUTF8Array\0"),
            builtin::WebAssemblyStringIntoUtf8ArrayShared,
            3,
        ),
        WellKnownImport::StringLength => {
            make_tuple_builtin::<7>(rt::literal(b"length\0"), builtin::WebAssemblyStringLength, 1)
        }
        WellKnownImport::StringLengthShared => {
            make_tuple_builtin::<7>(rt::literal(b"length\0"), builtin::WebAssemblyStringLength, 1)
        }
        WellKnownImport::StringMeasureUtf8 => {
            make_tuple_builtin::<20>(rt::literal(b"measureStringAsUTF8\0"), builtin::WebAssemblyStringMeasureUtf8, 1)
        }
        WellKnownImport::StringMeasureUtf8Shared => {
            make_tuple_builtin::<20>(rt::literal(b"measureStringAsUTF8\0"), builtin::WebAssemblyStringMeasureUtf8, 1)
        }
        WellKnownImport::StringSubstring => {
            make_tuple_builtin::<10>(rt::literal(b"substring\0"), builtin::WebAssemblyStringSubstring, 3)
        }
        WellKnownImport::StringSubstringShared => {
            make_tuple_builtin::<10>(rt::literal(b"substring\0"), builtin::WebAssemblyStringSubstring, 3)
        }
        WellKnownImport::StringTest => {
            make_tuple_builtin::<5>(rt::literal(b"test\0"), builtin::WebAssemblyStringTest, 1)
        }
        WellKnownImport::StringTestShared => {
            make_tuple_builtin::<5>(rt::literal(b"test\0"), builtin::WebAssemblyStringTest, 1)
        }
        WellKnownImport::StringToUtf8Array => make_tuple_builtin::<24>(
            rt::literal(b"encodeStringToUTF8Array\0"),
            builtin::WebAssemblyStringToUtf8Array,
            1,
        ),
        WellKnownImport::StringToUtf8ArrayShared => make_tuple_builtin::<24>(
            rt::literal(b"encodeStringToUTF8Array\0"),
            builtin::WebAssemblyStringToUtf8ArrayShared,
            1,
        ),
        WellKnownImport::StringToWtf16Array => {
            make_tuple_builtin::<18>(rt::literal(b"intoCharCodeArray\0"), builtin::WebAssemblyStringToWtf16Array, 3)
        }
        WellKnownImport::StringToWtf16ArrayShared => make_tuple_builtin::<18>(
            rt::literal(b"intoCharCodeArray\0"),
            builtin::WebAssemblyStringToWtf16ArrayShared,
            3,
        ),
        _ => {
            // Only call this for compile-time imports.
            unreachable!()
        }
    }
}

pub unsafe fn create_function_for_compile_time_import(
    isolate: *mut Isolate,
    wki: WellKnownImport,
) -> DirectHandle<JSFunction> {
    let (name, builtin, length) = name_builtin_length(wki).parts();
    let factory = Isolate::factory(isolate);
    let context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
    let map = DirectHandle::<Map>::from_handle(Isolate::function_without_prototype_map(isolate));
    let name_str =
        DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(factory, string_view::from_s(name)));
    let info = DirectHandle::<SharedFunctionInfo>::from_handle(Factory::new_shared_function_info_for_builtin(
        factory,
        MaybeDirectHandle::<String>::from_direct_handle(name_str),
        builtin,
        length,
        ADAPT,
        FunctionKind::NormalFunction,
    ));
    SharedFunctionInfo::set_native(info.arrow().arrow().arrow(), true);
    SharedFunctionInfo::set_language_mode(info.arrow().arrow().arrow(), LanguageMode::Strict);
    let fun: DirectHandle<JSFunction> = {
        rt::local!(
            t_2 = JSFunctionBuilder::construct(
                isolate,
                info,
                DirectHandle::<Context>::from_direct_handle_native_context(context)
            )
        );
        DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(JSFunctionBuilder::set_map(t_2, map)))
    };
    fun
}

impl InstanceBuilder {
    pub unsafe fn sanitize_imports(this: *mut Self) {
        let well_known_imports = &raw const (*((*this).module as *mut WasmModule)).type_feedback.well_known_imports;
        let magic_string_constants =
            CompileTimeImports::constants_module(NativeModule::compile_imports((*this).native_module.arrow()));
        let has_magic_string_constants = CompileTimeImports::contains(
            NativeModule::compile_imports((*this).native_module.arrow()),
            CompileTimeImport::StringConstants,
        );
        let import_table = &raw const (*(*this).module).import_table;
        DirectHandleVector::<Object>::resize(
            &raw mut (*this).sanitized_imports,
            vector::<WasmImport, allocator<WasmImport>>::size(import_table),
        );
        let mut index: u32 = 0;
        while (index as usize) < vector::<WasmImport, allocator<WasmImport>>::size(import_table) {
            'next: {
                if !(*DirectHandleVector::<Object>::index_mut(&raw mut (*this).sanitized_imports, index as usize))
                    .is_null()
                {
                    break 'next;
                }
                let import = vector::<WasmImport, allocator<WasmImport>>::index(import_table, index as usize);
                if (*import).kind == EXTERNAL_GLOBAL
                    && has_magic_string_constants
                    && (*import).module_name.length() as usize == string::size(magic_string_constants)
                    && equal_str(
                        string::begin(magic_string_constants),
                        string::end(magic_string_constants),
                        (*this).wire_bytes.begin().offset((*import).module_name.offset() as isize),
                    )
                {
                    let shared = (*vector::<WasmGlobal, allocator<WasmGlobal>>::index(
                        &raw const (*(*this).module).globals,
                        (*import).index as usize,
                    ))
                    .type_
                    .base
                    .is_shared();
                    let value = WasmModuleObject::extract_utf8_string_from_module_bytes(
                        (*this).isolate,
                        (*this).wire_bytes,
                        (*import).field_name,
                        InternalizeString::NoInternalize,
                        shared,
                    );
                    *DirectHandleVector::<Object>::index_mut(&raw mut (*this).sanitized_imports, index as usize) =
                        DirectHandle::<Object>::from_direct_handle(value);
                    break 'next;
                }
                if (*import).kind == EXTERNAL_FUNCTION || (*import).kind == EXTERNAL_EXACT_FUNCTION {
                    let wki = (*well_known_imports).get((*import).index as i32);
                    if is_compile_time_import(wki) {
                        let fun = create_function_for_compile_time_import((*this).isolate, wki);
                        *DirectHandleVector::<Object>::index_mut(&raw mut (*this).sanitized_imports, index as usize) =
                            DirectHandle::<Object>::from_direct_handle_js_function(fun);
                        break 'next;
                    }
                }
                if (*this).ffi.is_null() {
                    // No point in continuing if we don't have an imports object.
                    ErrorThrower::type_error(
                        (*this).thrower,
                        c"Imports argument must be present and must be an object".as_ptr(),
                        rt::va!(),
                    );
                    return;
                }
                let module_name = WasmModuleObject::extract_utf8_string_from_module_bytes(
                    (*this).isolate,
                    (*this).wire_bytes,
                    (*import).module_name,
                    InternalizeString::Internalize,
                    SharedFlag::new(false),
                );
                let import_name = WasmModuleObject::extract_utf8_string_from_module_bytes(
                    (*this).isolate,
                    (*this).wire_bytes,
                    (*import).field_name,
                    InternalizeString::Internalize,
                    SharedFlag::new(false),
                );
                let result = Self::lookup_import(this, index, module_name, import_name);
                if ErrorThrower::error((*this).thrower) {
                    return;
                }
                let value = result.to_handle_checked();
                *DirectHandleVector::<Object>::index_mut(&raw mut (*this).sanitized_imports, index as usize) = value;
            }
            index = index.wrapping_add(1);
        }
    }

    /// Processes a single imported function.
    pub unsafe fn process_imported_function(
        this: *mut Self,
        import_index: i32,
        value: DirectHandle<Object>,
        preknown_import: WellKnownImport,
    ) -> bool {
        let import = vector::<WasmImport, allocator<WasmImport>>::index(
            &raw const (*(*this).module).import_table,
            import_index as usize,
        );
        let func_index = (*import).index;
        let wasm_func = vector::<WasmFunction, allocator<WasmFunction>>::index(
            &raw const (*(*this).module).functions,
            func_index as usize,
        );
        let function_is_shared = (*WasmModule::type_((*this).module, (*wasm_func).sig_index)).is_shared;
        // Function imports must be callable.
        if !is_callable(value.deref_object()) {
            if !is_wasm_suspending_object(value.deref_object()) {
                {
                    rt::temp!(t, string);
                    ErrorThrower::link_error(
                        (*this).thrower,
                        c"%s: function import requires a callable".as_ptr(),
                        rt::va!(string::c_str({
                            Self::import_name(t.p(), this, import_index as u32);
                            t.live()
                        })),
                    );
                }
                return false;
            }
        }
        // Store any {WasmExternalFunction} callable in the instance before the call
        // is resolved to preserve its identity. This handles exported functions as
        // well as functions constructed via other means (e.g. WebAssembly.Function).
        if WasmExternalFunction::is_wasm_external_function(value.deref_object()) {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                WasmTrustedInstanceData::func_refs((*this).trusted_data.arrow().arrow().arrow()).arrow()
                    as *mut TaggedArrayBase<FixedArray, Object>,
                func_index,
                TaggedObject::from_tagged_impl(
                    WasmExternalFunction::func_ref(
                        cast::<TaggedObject, Tagged<WasmExternalFunction>, WasmExternalFunction, Object>(
                            value.deref_object(),
                        )
                        .arrow(),
                    )
                    .base
                    .base,
                ),
                DEFAULT_MODE,
            );
        }
        let mut callable = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(value);
        let sig_index = WasmModule::canonical_sig_id((*this).module, (*wasm_func).sig_index);
        let expected_sig = TypeCanonicalizer::lookup_function_signature(get_type_canonicalizer(), sig_index);
        let mut expected_type = CanonicalValueType::ref_(sig_index, function_is_shared, RefTypeKind::Function);
        if (*wasm_func).exact {
            expected_type = expected_type.as_exact(Exactness::Exact);
        }
        rt::local!(
            resolved = ResolvedWasmImport::construct(
                (*this).trusted_data,
                func_index as i32,
                callable,
                expected_type,
                expected_sig,
                preknown_import
            )
        );
        if !matches!(ResolvedWasmImport::well_known_status(resolved), WellKnownImport::Generic)
            && V8_FLAGS.trace_wasm_inlining.to_bool()
        {
            print_f(
                c"[import %d is well-known built-in %s]\n".as_ptr(),
                rt::va!(import_index, well_known_import_name(ResolvedWasmImport::well_known_status(resolved))),
            );
        }
        vector::<WellKnownImport, allocator<WellKnownImport>>::push_back_move_3(
            &raw mut (*this).well_known_imports,
            ResolvedWasmImport::well_known_status(resolved),
        );
        let kind = ResolvedWasmImport::kind(resolved);
        callable = ResolvedWasmImport::callable(resolved);
        let trusted_function_data = ResolvedWasmImport::trusted_function_data(resolved);
        let mut imported_entry = ImportedFunctionEntry::new((*this).trusted_data, func_index as i32);
        match kind {
            ImportCallKind::LinkError => {
                {
                    rt::temp!(t, string);
                    ErrorThrower::link_error(
                        (*this).thrower,
                        c"%s: imported function does not match the expected type".as_ptr(),
                        rt::va!(string::c_str({
                            Self::import_name(t.p(), this, import_index as u32);
                            t.live()
                        })),
                    );
                }
                return false;
            }
            ImportCallKind::WasmToWasm => {
                // The imported function is a Wasm function from another instance.
                let function_data = trusted_cast::<
                    DirectHandle<WasmFunctionData>,
                    DirectHandle<WasmExportedFunctionData>,
                    WasmExportedFunctionData,
                    WasmFunctionData,
                >(trusted_function_data);
                // The import reference is the trusted instance data itself.
                let instance_data = WasmExportedFunctionData::instance_data(function_data.arrow().arrow().arrow());
                let _cmp = cmp_ge_impl_i32::<u32>(
                    WasmExportedFunctionData::function_index(function_data.arrow().arrow().arrow()),
                    (*WasmTrustedInstanceData::module(instance_data.arrow())).num_imported_functions,
                );
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"function_data->function_index() >= instance_data->module()->num_imported_functions"
                );
                let imported_target = WasmTrustedInstanceData::get_call_target(
                    instance_data.arrow(),
                    WasmExportedFunctionData::function_index(function_data.arrow().arrow().arrow()) as u32,
                );
                // V8_ENABLE_DRUMBRAKE
                ImportedFunctionEntry::set_wasm_to_wasm(&raw mut imported_entry, instance_data, imported_target);
                return true;
            }
            ImportCallKind::ReexportedJSFunction => {
                let function_data = trusted_cast::<
                    DirectHandle<WasmFunctionData>,
                    DirectHandle<WasmExportedFunctionData>,
                    WasmExportedFunctionData,
                    WasmFunctionData,
                >(trusted_function_data);
                let instance_data = WasmExportedFunctionData::instance_data(function_data.arrow().arrow().arrow());
                let imported_func_index =
                    WasmExportedFunctionData::function_index(function_data.arrow().arrow().arrow());
                let _cmp = cmp_lt_impl_i32_u32(
                    imported_func_index,
                    (*WasmTrustedInstanceData::module(instance_data.arrow())).num_imported_functions,
                );
                rt::check!(_cmp, v8_fatal, c"imported_func_index < instance_data->module()->num_imported_functions");
                let import_data = trusted_cast::<TaggedObject, Tagged<WasmImportData>, WasmImportData, Object>(
                    WasmDispatchTableForImports::implicit_arg(
                        WasmTrustedInstanceData::dispatch_table_for_imports(instance_data.arrow()).arrow(),
                        imported_func_index,
                    ),
                );
                rt::object!(
                    optional_2<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle>,
                    wrapper_handle = WasmDispatchTableForImports::maybe_get_wrapper_handle(
                        WasmTrustedInstanceData::dispatch_table_for_imports(instance_data.arrow()).arrow(),
                        imported_func_index
                    )
                );
                check!(
                    OptionalStorageBaseWasmWrapperHandle::has_value(
                        &raw const (*wrapper_handle).base.base.base.base.base
                    ),
                    c"wrapper_handle.has_value()"
                );
                ImportedFunctionEntry::set_reexported_js_function(
                    &raw mut imported_entry,
                    import_data,
                    <shared_ptr<WasmWrapperHandle>>::new_move(optional_2::<
                        shared_ptr<WasmWrapperHandle>,
                        OptionalMoveBaseWasmWrapperHandle,
                    >::deref_move(wrapper_handle)),
                );
                return true;
            }
            ImportCallKind::WasmToJSFastApi => {
                rt::scoped!(
                    shared_ptr<WasmWrapperHandle>,
                    wrapper_handle = WasmImportWrapperCache::compile_wasm_js_fast_call_wrapper(
                        get_wasm_import_wrapper_cache(),
                        (*this).isolate,
                        callable,
                        expected_sig
                    )
                );
                ImportedFunctionEntry::set_wasm_to_wrapper(
                    &raw mut imported_entry,
                    (*this).isolate,
                    callable,
                    <shared_ptr<WasmWrapperHandle>>::new_move(&raw mut wrapper_handle),
                    Suspend::NoSuspend,
                    expected_sig,
                );
                return true;
            }
            ImportCallKind::RuntimeTypeError
            | ImportCallKind::JSFunction
            | ImportCallKind::UseCallBuiltin
            | ImportCallKind::WasmToCapi => {
                // These cases are handled below.
            }
        }
        if FlagValues::WASM_JITLESS.to_bool() {
            ImportedFunctionEntry::set_wasm_to_wrapper(
                &raw mut imported_entry,
                (*this).isolate,
                callable,
                <shared_ptr<WasmWrapperHandle>>::new(),
                Suspend::NoSuspend,
                expected_sig,
            );
            return true;
        }
        let mut expected_arity =
            Signature::<CanonicalValueType>::parameter_count(expected_sig as *const Signature<CanonicalValueType>)
                as i32;
        if matches!(kind, ImportCallKind::JSFunction) {
            let function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(callable);
            let shared = JSFunction::shared(function.arrow().arrow().arrow());
            expected_arity =
                SharedFunctionInfo::internal_formal_parameter_count_without_receiver(shared.arrow()) as i32;
        }
        let cache = get_wasm_import_wrapper_cache();
        rt::scoped!(
            shared_ptr<WasmWrapperHandle>,
            wrapper_handle = WasmImportWrapperCache::get(
                cache,
                (*this).isolate,
                &ImportWrapperCacheKey::new(kind, expected_sig, expected_arity, ResolvedWasmImport::suspend(resolved))
            )
        );
        ImportedFunctionEntry::set_wasm_to_wrapper(
            &raw mut imported_entry,
            (*this).isolate,
            callable,
            <shared_ptr<WasmWrapperHandle>>::new_move(&raw mut wrapper_handle),
            ResolvedWasmImport::suspend(resolved),
            expected_sig,
        );
        true
    }

    /// Process a single imported table.
    pub unsafe fn process_imported_table(
        this: *mut Self,
        import_index: i32,
        table_index: i32,
        value: DirectHandle<Object>,
    ) -> bool {
        let table =
            vector::<WasmTable, allocator<WasmTable>>::index(&raw const (*(*this).module).tables, table_index as usize);
        if !is_wasm_table_object(value.deref_object()) {
            {
                rt::temp!(t, string);
                ErrorThrower::link_error(
                    (*this).thrower,
                    c"%s: table import requires a WebAssembly.Table".as_ptr(),
                    rt::va!(string::c_str({
                        Self::import_name(t.p(), this, import_index as u32);
                        t.live()
                    })),
                );
            }
            return false;
        }
        let table_object = cast::<DirectHandle<Object>, DirectHandle<WasmTableObject>, WasmTableObject, Object>(value);
        let imported_table_size = WasmTableObject::current_length(table_object.arrow().arrow().arrow()) as u32;
        if imported_table_size < (*table).initial_size {
            ErrorThrower::link_error(
                (*this).thrower,
                c"table import %d is smaller than initial %u, got %u".as_ptr(),
                rt::va!(import_index, (*table).initial_size, imported_table_size),
            );
            return false;
        }
        if (*table).has_maximum_size {
            let mut max_size = WasmTableObject::maximum_length_u64(table_object.arrow().arrow().arrow());
            if !max_size.to_bool() {
                ErrorThrower::link_error(
                    (*this).thrower,
                    c"table import %d has no maximum length; required: %lu".as_ptr(),
                    rt::va!(import_index, (*table).maximum_size),
                );
                return false;
            }
            if *optional::<usize>::deref_mut(&raw mut max_size) > (*table).maximum_size {
                ErrorThrower::link_error(
                    (*this).thrower,
                    c"table import %d has a larger maximum size %lx than the module's declared maximum %lu".as_ptr(),
                    rt::va!(import_index, *optional::<usize>::deref_mut(&raw mut max_size), (*table).maximum_size),
                );
                return false;
            }
        }
        if (*table).address_type != WasmTableObject::address_type(table_object.arrow().arrow().arrow()) {
            ErrorThrower::link_error(
                (*this).thrower,
                c"cannot import %s table as %s".as_ptr(),
                rt::va!(
                    address_type_to_str(WasmTableObject::address_type(table_object.arrow().arrow().arrow())),
                    address_type_to_str((*table).address_type)
                ),
            );
            return false;
        }
        let table_type_module: *const WasmModule =
            if WasmTableObject::has_trusted_data(table_object.arrow().arrow().arrow()) {
                WasmTrustedInstanceData::module(
                    WasmTableObject::trusted_data(
                        table_object.arrow().arrow().arrow(),
                        IsolateForSandbox::new::<Isolate>((*this).isolate),
                    )
                    .arrow(),
                )
            } else {
                std::ptr::null::<WasmModule>()
            };
        // We need to check type equivalence (rather than subtyping) because tables
        // are mutable: we cannot allow the importing module to write supertyped
        // values into a subtyped table.
        if !equivalent_types_with_module2(
            (*table).type_,
            WasmTableObject::type_(table_object.arrow().arrow().arrow(), table_type_module),
            (*this).module,
            table_type_module,
        ) {
            {
                rt::temp!(t, string);
                ErrorThrower::link_error(
                    (*this).thrower,
                    c"%s: imported table does not match the expected type".as_ptr(),
                    rt::va!(string::c_str({
                        Self::import_name(t.p(), this, import_index as u32);
                        t.live()
                    })),
                );
            }
            return false;
        }
        // Note: {trusted_instance_data} is selected by the caller to be the
        // shared or non-shared part, depending on {table.shared}.
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            WasmTrustedInstanceData::tables((*this).trusted_data.arrow().arrow().arrow()).arrow()
                as *mut TaggedArrayBase<FixedArray, Object>,
            table_index as u32,
            TaggedObject::from_tagged_impl(table_object.deref().base.base),
            DEFAULT_MODE,
        );
        let dispatch_table = WasmTableObject::trusted_dispatch_table(
            table_object.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>((*this).isolate),
        );
        if is_subtype_of_value_type((*table).type_, WASM_FUNC_REF.base.to_value_type(), (*this).module) {
            sbxcheck!(
                dispatch_table
                    .base
                    .base
                    .ne(Factory::empty_wasm_dispatch_table(Isolate::factory((*this).isolate)).deref().base.base),
                c"dispatch_table != *isolate_->factory()->empty_wasm_dispatch_table()"
            );
            let _cmp = cmp_eq_impl_canonical_value_type(
                WasmDispatchTable::table_type(dispatch_table.arrow()),
                WasmModule::canonical_type((*this).module, (*table).type_),
            );
            rt::check!(_cmp, v8_fatal, c"dispatch_table->table_type() == module_->canonical_type(table.type)");
            let _cmp = cmp_ge_impl_i32::<u32>(WasmDispatchTable::length(dispatch_table.arrow()), (*table).initial_size);
            rt::check!(_cmp, v8_fatal, c"dispatch_table->length() >= table.initial_size");
        } else {
            // Hardening: for non-funcref tables, the dispatch table must be empty.
            // This is not strictly necessary for sandbox safety as these tables are
            // not sensitive to CFI, but it prevents an attacker from placing a wrongly
            // typed trusted_dispatch_table in trusted memory.
            let _cmp = cmp_eq_impl_tagged::<WasmDispatchTable, WasmDispatchTable>(
                dispatch_table,
                Factory::empty_wasm_dispatch_table(Isolate::factory((*this).isolate)).deref(),
            );
            rt::check!(_cmp, v8_fatal, c"dispatch_table == *isolate_->factory()->empty_wasm_dispatch_table()");
        }
        TaggedArrayBaseProtectedFixedArray::set_value(
            WasmTrustedInstanceData::dispatch_tables((*this).trusted_data.arrow().arrow().arrow()).arrow()
                as *mut TaggedArrayBaseProtectedFixedArray,
            table_index as u32,
            TaggedUnion::<Union<Smi, TrustedObject>, TaggedObject>::from_tagged::<WasmDispatchTable>(dispatch_table),
            DEFAULT_MODE,
        );
        if table_index == 0 {
            WasmTrustedInstanceData::set_dispatch_table0(
                (*this).trusted_data.arrow().arrow().arrow(),
                dispatch_table,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        true
    }

    /// Process a single imported WasmGlobalObject.
    pub unsafe fn process_imported_wasm_global_object(
        this: *mut Self,
        import_index: i32,
        global: *const WasmGlobal,
        global_object: DirectHandle<WasmGlobalObject>,
    ) -> bool {
        if (WasmGlobalObject::is_mutable(global_object.arrow().arrow().arrow()) != 0) != (*global).mutability {
            {
                rt::temp!(t, string);
                ErrorThrower::link_error(
                    (*this).thrower,
                    c"%s: imported global does not match the expected mutability".as_ptr(),
                    rt::va!(string::c_str({
                        Self::import_name(t.p(), this, import_index as u32);
                        t.live()
                    })),
                );
            }
            return false;
        }
        let actual_type = WasmGlobalObject::unsafe_type(global_object.arrow().arrow().arrow());
        sbxcheck!(actual_type.base.is_valid(), c"actual_type.is_valid()");
        let mut source_module: *const WasmModule = std::ptr::null::<WasmModule>();
        if WasmGlobalObject::has_trusted_data(global_object.arrow().arrow().arrow()) {
            source_module = WasmTrustedInstanceData::module(
                WasmGlobalObject::trusted_data(
                    global_object.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>((*this).isolate),
                )
                .arrow(),
            );
            sbxcheck!(
                !actual_type.base.has_index() || WasmModule::has_type(source_module, actual_type.ref_index()),
                c"!actual_type.has_index() || source_module->has_type(actual_type.ref_index())"
            );
        } else {
            // We don't have a module, so we wouldn't know what to do with a
            // module-relative type index.
            // Note: since we just read a type from the untrusted heap, this can't
            // be a real security boundary; we just use SBXCHECK to make it obvious
            // to fuzzers that crashing here due to corruption is safe.
            sbxcheck!(!actual_type.base.has_index(), c"!actual_type.has_index()");
        }
        let valid_type: bool = if (*global).mutability {
            equivalent_types_with_module2(actual_type, (*global).type_, source_module, (*this).module)
        } else {
            is_subtype_of_value_type_with_super_module(actual_type, (*global).type_, source_module, (*this).module)
        };
        if !valid_type {
            {
                rt::temp!(t, string);
                ErrorThrower::link_error(
                    (*this).thrower,
                    c"%s: imported global does not match the expected type".as_ptr(),
                    rt::va!(string::c_str({
                        Self::import_name(t.p(), this, import_index as u32);
                        t.live()
                    })),
                );
            }
            return false;
        }
        if (*global).mutability {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                WasmTrustedInstanceData::imported_mutable_globals_buffers((*this).trusted_data.arrow().arrow().arrow())
                    .arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                (*global).mutable_imported_global_index,
                TaggedObject::from_tagged_impl(
                    WasmGlobalObject::buffer(global_object.arrow().arrow().arrow()).base.base,
                ),
                DEFAULT_MODE,
            );
            FixedUInt32Array::set(
                WasmTrustedInstanceData::imported_mutable_globals_offsets((*this).trusted_data.arrow().arrow().arrow())
                    .arrow(),
                (*global).mutable_imported_global_index,
                WasmGlobalObject::offset(global_object.arrow().arrow().arrow()) as u32,
            );
            return true;
        }
        let value: WasmValue = match (*global).type_.base.kind() {
            ValueKind::I32 => {
                rt::local!(
                    t = WasmValue::construct_from_i32(WasmGlobalObject::get_i32(global_object.arrow().arrow().arrow()))
                );
                *t
            }
            ValueKind::I64 => {
                rt::local!(
                    t = WasmValue::construct_from_isize(WasmGlobalObject::get_i64(
                        global_object.arrow().arrow().arrow()
                    ))
                );
                *t
            }
            ValueKind::F32 => {
                rt::local!(
                    t = WasmValue::construct_from_f32(WasmGlobalObject::get_f32(global_object.arrow().arrow().arrow()))
                );
                *t
            }
            ValueKind::F64 => {
                rt::local!(
                    t = WasmValue::construct_from_f64(WasmGlobalObject::get_f64(global_object.arrow().arrow().arrow()))
                );
                *t
            }
            ValueKind::S128 => WasmValue::with_raw_bytes(
                WasmGlobalObject::get_s128_raw_bytes(global_object.arrow().arrow().arrow()),
                WASM_S128.to_canonical_value_type(),
            ),
            ValueKind::Ref | ValueKind::RefNull => {
                rt::local!(
                    t = WasmValue::construct_with_ref(
                        WasmGlobalObject::get_ref(global_object.arrow().arrow().arrow()),
                        WasmModule::canonical_type((*this).module, (*global).type_)
                    )
                );
                *t
            }
            ValueKind::Void | ValueKind::Top | ValueKind::Bottom | ValueKind::I8 | ValueKind::I16 | ValueKind::F16 => {
                unreachable!()
            }
        };
        Self::write_global_value(this, global, &raw const value);
        true
    }

    /// Process a single imported global.
    pub unsafe fn process_imported_global(
        this: *mut Self,
        import_index: i32,
        global_index: i32,
        value: DirectHandle<Object>,
    ) -> bool {
        // Immutable global imports are converted to numbers and written into
        // the {untagged_globals} array buffer.
        //
        // Mutable global imports instead have their backing array buffers
        // referenced by this instance, and store the address of the imported
        // global in the {imported_mutable_globals} array.
        let global = vector::<WasmGlobal, allocator<WasmGlobal>>::index(
            &raw const (*(*this).module).globals,
            global_index as usize,
        );
        // SIMD proposal allows modules to define an imported v128 global, and only
        // supports importing a WebAssembly.Global object for this global, but also
        // defines constructing a WebAssembly.Global of v128 to be a type_error.
        // We *should* never hit this case in the JS API, but the module should should
        // be allowed to declare such a global (no validation error).
        if WASM_S128.eq((*global).type_) && !is_wasm_global_object(value.deref_object()) {
            {
                rt::temp!(t, string);
                ErrorThrower::link_error(
                    (*this).thrower,
                    c"%s: global import of type v128 must be a WebAssembly.Global".as_ptr(),
                    rt::va!(string::c_str({
                        Self::import_name(t.p(), this, import_index as u32);
                        t.live()
                    })),
                );
            }
            return false;
        }
        if is_wasm_global_object(value.deref_object()) {
            let global_object =
                cast::<DirectHandle<Object>, DirectHandle<WasmGlobalObject>, WasmGlobalObject, Object>(value);
            return Self::process_imported_wasm_global_object(this, import_index, global, global_object);
        }
        if (*global).mutability {
            {
                rt::temp!(t, string);
                ErrorThrower::link_error(
                    (*this).thrower,
                    c"%s: imported mutable global must be a WebAssembly.Global object".as_ptr(),
                    rt::va!(string::c_str({
                        Self::import_name(t.p(), this, import_index as u32);
                        t.live()
                    })),
                );
            }
            return false;
        }
        if (*global).type_.base.is_ref() {
            let mut error_message = std::ptr::null::<i8>();
            let mut wasm_value = DirectHandle::<Object>::new();
            if !js_to_wasm_object_wasm_module(
                (*this).isolate,
                (*this).module,
                value,
                (*global).type_,
                &raw mut error_message,
            )
            .to_handle(&raw mut wasm_value)
            {
                {
                    rt::temp!(t, string);
                    ErrorThrower::link_error(
                        (*this).thrower,
                        c"%s: %s".as_ptr(),
                        rt::va!(
                            string::c_str({
                                Self::import_name(t.p(), this, import_index as u32);
                                t.live()
                            }),
                            error_message
                        ),
                    );
                }
                return false;
            }
            {
                rt::local!(
                    t = WasmValue::construct_with_ref(
                        wasm_value,
                        WasmModule::canonical_type((*this).module, (*global).type_)
                    )
                );
                Self::write_global_value(this, global, t);
            }
            return true;
        }
        if is_number(value.deref_object()) && !WASM_I64.eq((*global).type_) {
            let number_value = Object::number_value_object(value.deref_object());
            // The Wasm-BigInt proposal currently says that i64 globals may
            // only be initialized with BigInts. See:
            // https://github.com/WebAssembly/JS-BigInt-integration/issues/12
            rt::local!(wasm_value, WasmValue);
            if WASM_I32.eq((*global).type_) {
                WasmValue::construct_from_i32(wasm_value, double_to_int32(number_value));
            } else if WASM_F32.eq((*global).type_) {
                WasmValue::construct_from_f32(wasm_value, double_to_float32(number_value));
            } else {
                WasmValue::construct_from_f64(wasm_value, number_value);
            }
            Self::write_global_value(this, global, wasm_value);
            return true;
        }
        if WASM_I64.eq((*global).type_) && is_bigint(value.deref_object()) {
            {
                rt::local!(
                    t = WasmValue::construct_from_isize(BigInt::as_int64(
                        cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(value.deref_object()).arrow(),
                        std::ptr::null_mut::<bool>()
                    ))
                );
                Self::write_global_value(this, global, t);
            }
            return true;
        }
        {
            rt::temp!(t, string);
            ErrorThrower::link_error(
                (*this).thrower,
                c"%s: global import must be a number, valid Wasm reference, or WebAssembly.Global object".as_ptr(),
                rt::va!(string::c_str({
                    Self::import_name(t.p(), this, import_index as u32);
                    t.live()
                })),
            );
        }
        false
    }

    /// Process the imports, including functions, tables, and globals, in
    /// order, loading them from the {ffi} object. Returns true on success.
    pub unsafe fn process_imports(this: *mut Self) -> bool {
        let preknown_imports = &raw const (*((*this).module as *mut WasmModule)).type_feedback.well_known_imports;
        let num_imports =
            vector::<WasmImport, allocator<WasmImport>>::size(&raw const (*(*this).module).import_table) as i32;
        for index in 0..num_imports {
            let import = vector::<WasmImport, allocator<WasmImport>>::index(
                &raw const (*(*this).module).import_table,
                index as usize,
            );
            let value = *DirectHandleVector::<Object>::index_mut(&raw mut (*this).sanitized_imports, index as usize);
            match (*import).kind {
                EXTERNAL_FUNCTION | EXTERNAL_EXACT_FUNCTION => {
                    let func_index = (*import).index;
                    if !Self::process_imported_function(this, index, value, (*preknown_imports).get(func_index as i32))
                    {
                        return false;
                    }
                }
                EXTERNAL_TABLE => {
                    let table_index = (*import).index;
                    if !Self::process_imported_table(this, index, table_index as i32, value) {
                        return false;
                    }
                }
                EXTERNAL_MEMORY => {
                    // Imported memories are already handled earlier via
                    // {process_imported_memories}.
                }
                EXTERNAL_GLOBAL => {
                    if !Self::process_imported_global(this, index, (*import).index as i32, value) {
                        return false;
                    }
                }
                EXTERNAL_TAG => {
                    // TODO(14616): Implement shared tags.
                    if !is_wasm_tag_object(value.deref_object()) {
                        {
                            rt::temp!(t, string);
                            ErrorThrower::link_error(
                                (*this).thrower,
                                c"%s: tag import requires a WebAssembly.Tag".as_ptr(),
                                rt::va!(string::c_str({
                                    Self::import_name(t.p(), this, index as u32);
                                    t.live()
                                })),
                            );
                        }
                        return false;
                    }
                    let imported_tag =
                        cast::<DirectHandle<Object>, DirectHandle<WasmTagObject>, WasmTagObject, Object>(value);
                    if !WasmTagObject::matches_signature(
                        imported_tag.arrow().arrow().arrow(),
                        WasmModule::canonical_sig_id(
                            (*this).module,
                            (*vector::<WasmTag, allocator<WasmTag>>::index(
                                &raw const (*(*this).module).tags,
                                (*import).index as usize,
                            ))
                            .sig_index,
                        ),
                    ) {
                        {
                            rt::temp!(t, string);
                            ErrorThrower::link_error(
                                (*this).thrower,
                                c"%s: imported tag does not match the expected type".as_ptr(),
                                rt::va!(string::c_str({
                                    Self::import_name(t.p(), this, index as u32);
                                    t.live()
                                })),
                            );
                        }
                        return false;
                    }
                    let tag =
                        TaggedObject::from_tagged_impl(WasmTagObject::tag(imported_tag.arrow().arrow().arrow()).base);
                    TaggedArrayBase::<TrustedFixedArray, Object, TrustedFixedArrayBase>::set_value(
                        WasmTrustedInstanceData::tags_table((*this).trusted_data.arrow().arrow().arrow()).arrow()
                            as *mut TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase>,
                        (*import).index,
                        tag,
                        DEFAULT_MODE,
                    );
                    *DirectHandleVector::<WasmTagObject>::index_mut(
                        &raw mut (*this).tags_wrappers,
                        (*import).index as usize,
                    ) = imported_tag;
                }
                _ => {
                    unreachable!();
                }
            }
        }
        if !vector::<WellKnownImport, allocator<WellKnownImport>>::empty(&raw const (*this).well_known_imports) {
            NativeModule::update_well_known_imports(
                (*this).native_module.arrow(),
                vector_of::<vector<WellKnownImport, allocator<WellKnownImport>>, WellKnownImport>(
                    &raw mut (*this).well_known_imports,
                ),
            );
        }
        true
    }

    /// Process all imported memories, placing the WasmMemoryObjects in the
    /// supplied {FixedArray}.
    pub unsafe fn process_imported_memories(
        this: *mut Self,
        imported_memory_objects: DirectHandle<FixedArray>,
    ) -> bool {
        let num_imports =
            vector::<WasmImport, allocator<WasmImport>>::size(&raw const (*(*this).module).import_table) as i32;
        for import_index in 0..num_imports {
            let import = vector::<WasmImport, allocator<WasmImport>>::index(
                &raw const (*(*this).module).import_table,
                import_index as usize,
            );
            if (*import).kind != EXTERNAL_MEMORY {
                continue;
            }
            let value =
                *DirectHandleVector::<Object>::index_mut(&raw mut (*this).sanitized_imports, import_index as usize);
            if !is_wasm_memory_object(value.deref_object()) {
                {
                    rt::temp!(t, string);
                    ErrorThrower::link_error(
                        (*this).thrower,
                        c"%s: memory import must be a WebAssembly.Memory object".as_ptr(),
                        rt::va!(string::c_str({
                            Self::import_name(t.p(), this, import_index as u32);
                            t.live()
                        })),
                    );
                }
                return false;
            }
            let memory_index = (*import).index;
            let memory_object =
                cast::<DirectHandle<Object>, DirectHandle<WasmMemoryObject>, WasmMemoryObject, Object>(value);
            rt::scoped!(
                CppGCManagedPtr<BackingStore>,
                backing_store = WasmMemoryObject::backing_store(memory_object.arrow().arrow().arrow())
            );
            let imported_cur_pages = (BackingStore::byte_length(
                CppGCManagedPtr::<BackingStore>::arrow_mut(&raw mut backing_store),
                MEMORY_ORDER_RELAXED,
            ) / WASM_PAGE_SIZE) as u32;
            let memory = vector::<WasmMemory, allocator<WasmMemory>>::index(
                &raw const (*(*this).module).memories,
                memory_index as usize,
            );
            if (*memory).address_type != WasmMemoryObject::address_type(memory_object.arrow().arrow().arrow()) {
                ErrorThrower::link_error(
                    (*this).thrower,
                    c"cannot import %s memory as %s".as_ptr(),
                    rt::va!(
                        address_type_to_str(WasmMemoryObject::address_type(memory_object.arrow().arrow().arrow())),
                        address_type_to_str((*memory).address_type)
                    ),
                );
                return false;
            }
            if imported_cur_pages < (*memory).initial_pages {
                {
                    rt::temp!(t, string);
                    ErrorThrower::link_error(
                        (*this).thrower,
                        c"%s: memory import has %u pages which is smaller than the declared initial of %u".as_ptr(),
                        rt::va!(
                            string::c_str({
                                Self::import_name(t.p(), this, import_index as u32);
                                t.live()
                            }),
                            imported_cur_pages,
                            (*memory).initial_pages
                        ),
                    );
                }
                return false;
            }
            let imported_maximum_pages = WasmMemoryObject::maximum_pages(memory_object.arrow().arrow().arrow());
            if (*memory).has_maximum_pages {
                if imported_maximum_pages < 0 {
                    {
                        rt::temp!(t, string);
                        ErrorThrower::link_error(
                            (*this).thrower,
                            c"%s: memory import has no maximum limit, expected at most %u".as_ptr(),
                            rt::va!(
                                string::c_str({
                                    Self::import_name(t.p(), this, import_index as u32);
                                    t.live()
                                }),
                                imported_maximum_pages
                            ),
                        );
                    }
                    return false;
                }
                if imported_maximum_pages as usize > (*memory).maximum_pages {
                    {
                        rt::temp!(t, string);
                        ErrorThrower::link_error(
                            (*this).thrower,
                            c"%s: memory import has a larger maximum size %u than the module's declared maximum %lu"
                                .as_ptr(),
                            rt::va!(
                                string::c_str({
                                    Self::import_name(t.p(), this, import_index as u32);
                                    t.live()
                                }),
                                imported_maximum_pages,
                                (*memory).maximum_pages
                            ),
                        );
                    }
                    return false;
                }
            }
            let p = &raw const (*memory).is_shared;
            let a = BackingStore::is_shared(CppGCManagedPtr::<BackingStore>::arrow_mut(&raw mut backing_store));
            if !eq::<SharedFlagTag>(*p, a) {
                {
                    rt::temp!(t, string);
                    ErrorThrower::link_error(
                        (*this).thrower,
                        c"%s: mismatch in shared state of memory, declared = %d, imported = %d".as_ptr(),
                        rt::va!(
                            string::c_str({
                                Self::import_name(t.p(), this, import_index as u32);
                                t.live()
                            }),
                            *SharedFlag::value(&raw const (*memory).is_shared) as i32,
                            *SharedFlag::value_move(&mut BackingStore::is_shared(
                                CppGCManagedPtr::<BackingStore>::arrow_mut(&raw mut backing_store)
                            )) as i32
                        ),
                    );
                }
                return false;
            }
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                imported_memory_objects.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                memory_index,
                TaggedObject::from_tagged_impl(memory_object.deref().base.base),
                DEFAULT_MODE,
            );
        }
        true
    }

    pub unsafe fn get_raw_untagged_global_ptr(this: *mut Self, global: *const WasmGlobal) -> *mut u8 {
        HeapObject::address((*this).untagged_globals.arrow().arrow().arrow() as *const HeapObject).wrapping_add(
            <PrimitiveArrayBase<ByteArray, u8>>::offset_of_element_at(*(*global).index_in_buffer() as i32) as usize,
        ) as *mut u8
    }

    /// Process initialization of globals.
    pub unsafe fn init_globals(this: *mut Self) {
        for global in rt::each(
            vector::<WasmGlobal, allocator<WasmGlobal>>::begin(&raw const (*(*this).module).globals).__i,
            vector::<WasmGlobal, allocator<WasmGlobal>>::end(&raw const (*(*this).module).globals).__i,
        ) {
            if !(*global).init.is_set() {
                continue;
            }
            let result = evaluate_constant_expression(
                &raw mut (*this).init_expr_zone,
                (*global).init,
                (*global).type_,
                (*this).module,
                (*this).isolate,
                (*this).trusted_data,
            );
            if maybe_mark_error(result, (*this).thrower) {
                return;
            }
            if (*global).type_.base.is_ref() {
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    (*this).tagged_globals.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    *(*global).index_in_buffer(),
                    WasmValue::to_ref(&to_value(result)).deref_object(),
                    DEFAULT_MODE,
                );
            } else {
                WasmValue::copy_to(&to_value(result), Self::get_raw_untagged_global_ptr(this, global));
            }
        }
    }

    /// Allocate the memory.
    /// Allocate memory for a module instance as a new JSArrayBuffer.
    pub unsafe fn allocate_memory(this: *mut Self, memory_index: u32) -> MaybeDirectHandle<WasmMemoryObject> {
        let memory = vector::<WasmMemory, allocator<WasmMemory>>::index(
            &raw const (*(*this).module).memories,
            memory_index as usize,
        );
        let initial_pages = (*memory).initial_pages as i32;
        let maximum_pages: i32 =
            if (*memory).has_maximum_pages { (*memory).maximum_pages as i32 } else { WasmMemoryObject::NO_MAXIMUM };
        let maybe_memory_object = WasmMemoryObject::make_i32(
            (*this).isolate,
            initial_pages,
            maximum_pages,
            (*memory).is_shared,
            (*memory).address_type,
            MaybeDirectHandle::<Map>::new(),
        );
        if maybe_memory_object.is_null() {
            ErrorThrower::range_error(
                (*this).thrower,
                c"Out of memory: Cannot allocate Wasm memory for new instance".as_ptr(),
                rt::va!(),
            );
            return MaybeDirectHandle::new();
        }
        maybe_memory_object
    }

    /// Process the exports, creating wrappers for functions, tables, memories,
    /// and globals.
    /// Process the exports, creating wrappers for functions, tables, memories,
    /// globals, and exceptions.
    pub unsafe fn process_exports(this: *mut Self) {
        rt::scoped!(UnorderedMapObjectI32, imported_globals = UnorderedMapObjectI32::new());
        // If an imported WebAssembly global gets exported, the export has to be
        // identical to to import. Therefore we cache all re-exported globals
        // in a map here.
        // Note: re-exported functions must also preserve their identity; they
        // have already been cached in the instance by {process_imported_function}.
        let mut index: usize = 0;
        let end = vector::<WasmImport, allocator<WasmImport>>::size(&raw const (*(*this).module).import_table);
        while index < end {
            let import =
                vector::<WasmImport, allocator<WasmImport>>::index(&raw const (*(*this).module).import_table, index);
            if (*import).kind == EXTERNAL_GLOBAL
                && (*vector::<WasmGlobal, allocator<WasmGlobal>>::index(
                    &raw const (*(*this).module).globals,
                    (*import).index as usize,
                ))
                .exported
            {
                let mut value = *DirectHandleVector::<Object>::index_mut(&raw mut (*this).sanitized_imports, index);
                if is_wasm_global_object(value.deref_object()) {
                    *UnorderedMapObjectI32::index_i32::<*mut i32>(
                        &raw mut imported_globals,
                        &mut ((*import).index as i32),
                    ) = indirect_handle_with_isolate::<Object>(value, (*this).isolate);
                }
            }
            index += 1;
        }
        let exports_object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(
            Isolate::factory((*this).isolate),
        ));
        WasmInstanceObject::set_exports_object(
            WasmTrustedInstanceData::instance_object((*this).trusted_data.arrow().arrow().arrow()).arrow(),
            exports_object.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Switch the exports object to dictionary mode and allocate enough storage
        // for the expected number of exports.
        JSObject::normalize_properties(
            (*this).isolate,
            exports_object,
            PropertyNormalizationMode::KEEP_INOBJECT_PROPERTIES,
            vector::<WasmExport, allocator<WasmExport>>::size(&raw const (*(*this).module).export_table) as i32,
            c"WasmExportsObject".as_ptr(),
        );
        let mut desc = PropertyDescriptor::new();
        PropertyDescriptor::set_writable(&raw mut desc, false);
        PropertyDescriptor::set_enumerable(&raw mut desc, true);
        PropertyDescriptor::set_configurable(&raw mut desc, false);
        let details = PropertyDetails::with_kind_and_constness(
            PropertyKind::Data,
            PropertyDescriptor::to_attributes(&raw mut desc),
            PropertyConstness::Mutable,
            0,
        );
        // Process each export in the export table.
        for exp in rt::each(
            vector::<WasmExport, allocator<WasmExport>>::begin(&raw const (*(*this).module).export_table).__i,
            vector::<WasmExport, allocator<WasmExport>>::end(&raw const (*(*this).module).export_table).__i,
        ) {
            let name = WasmModuleObject::extract_utf8_string_from_module_bytes(
                (*this).isolate,
                (*this).wire_bytes,
                (*exp).name,
                InternalizeString::Internalize,
                SharedFlag::new(false),
            );
            let mut value = DirectHandle::<JSAny>::new();
            match (*exp).kind {
                EXTERNAL_FUNCTION => {
                    // Wrap and export the code as a JSFunction.
                    let func_ref = WasmTrustedInstanceData::get_or_create_func_ref(
                        (*this).isolate,
                        (*this).trusted_data,
                        (*exp).index as i32,
                        PrecreateExternal::PrecreateExternal,
                    );
                    let internal_function = DirectHandle::<WasmInternalFunction>::with_object(
                        WasmFuncRef::internal(
                            func_ref.arrow().arrow().arrow(),
                            IsolateForSandbox::new::<Isolate>((*this).isolate),
                        ),
                        (*this).isolate,
                    );
                    let wasm_external_function = WasmInternalFunction::get_or_create_external(internal_function);
                    value = DirectHandle::<JSAny>::from_direct_handle_js_function(wasm_external_function);
                }
                EXTERNAL_TABLE => {
                    value = direct_handle_tagged::<TaggedUnion<JSAny, TaggedObject>, JSAny>(
                        cast::<TaggedObject, TaggedUnion<JSAny, TaggedObject>, JSAny, Object>(<TaggedArrayBase<
                            FixedArray,
                            Object,
                        >>::get(
                            WasmTrustedInstanceData::tables((*this).trusted_data.arrow().arrow().arrow()).arrow()
                                as *const TaggedArrayBase<FixedArray, Object>,
                            (*exp).index,
                        )),
                        (*this).isolate,
                    );
                }
                EXTERNAL_MEMORY => {
                    // Export the memory as a WebAssembly.Memory object. A WasmMemoryObject
                    // should already be available if the module has memory, since we always
                    // create or import it when building an WasmInstanceObject.
                    value = DirectHandle::<JSAny>::from_direct_handle_wasm_memory_object(direct_handle_tagged::<
                        Tagged<WasmMemoryObject>,
                        WasmMemoryObject,
                    >(
                        WasmTrustedInstanceData::memory_object(
                            (*this).trusted_data.arrow().arrow().arrow(),
                            (*exp).index as i32,
                        ),
                        (*this).isolate,
                    ));
                }
                EXTERNAL_GLOBAL => 'switch: {
                    let global = vector::<WasmGlobal, allocator<WasmGlobal>>::index(
                        &raw const (*(*this).module).globals,
                        (*exp).index as usize,
                    );
                    if (*global).imported {
                        let cached_global =
                            UnorderedMapObjectI32::find_mut_i32(&raw mut imported_globals, &((*exp).index as i32));
                        if !unordered_map::eq::<i32, Handle<Object>>(
                            cached_global,
                            UnorderedMapObjectI32::end_mut(&raw mut imported_globals),
                        ) {
                            value =
                                DirectHandle::<JSAny>::from_handle(
                                    cast::<Handle<Object>, Handle<JSAny>, JSAny, Object>(
                                        (*cached_global.arrow()).second,
                                    ),
                                );
                            break 'switch;
                        }
                    }
                    let mut buffer = <TaggedUnion<Union<ByteArray, FixedArray>>>::new();
                    let mut offset: u32 = if (*global).mutability && (*global).imported {
                        buffer = cast::<
                            TaggedObject,
                            TaggedUnion<Union<ByteArray, FixedArray>>,
                            Union<ByteArray, FixedArray>,
                            Object,
                        >(<TaggedArrayBase<FixedArray, Object>>::get(
                            WasmTrustedInstanceData::imported_mutable_globals_buffers(
                                (*this).trusted_data.arrow().arrow().arrow(),
                            )
                            .arrow() as *const TaggedArrayBase<FixedArray, Object>,
                            (*global).mutable_imported_global_index,
                        ));
                        FixedUInt32Array::get(
                            WasmTrustedInstanceData::imported_mutable_globals_offsets(
                                (*this).trusted_data.arrow().arrow().arrow(),
                            )
                            .arrow(),
                            (*global).mutable_imported_global_index,
                        )
                    } else if (*global).type_.base.is_ref() {
                        <TaggedUnion<Union<ByteArray, FixedArray>>>::assign::<Tagged<FixedArray>, FixedArray>(
                            &raw mut buffer,
                            WasmTrustedInstanceData::tagged_globals_buffer(
                                (*this).trusted_data.arrow().arrow().arrow(),
                            ),
                        );
                        <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(*(*global).index_in_buffer() as i32)
                            as u32
                    } else {
                        <TaggedUnion<Union<ByteArray, FixedArray>>>::assign::<Tagged<ByteArray>, ByteArray>(
                            &raw mut buffer,
                            WasmTrustedInstanceData::untagged_globals_buffer(
                                (*this).trusted_data.arrow().arrow().arrow(),
                            ),
                        );
                        <PrimitiveArrayBase<ByteArray, u8>>::offset_of_element_at(*(*global).index_in_buffer() as i32)
                            as u32
                    };
                    // Note: For mutable imported globals we store the offset adjusted for
                    // `HEAP_OBJECT_TAG` (so it's an offset from the tagged address). This
                    // avoids having to subtract that on every access, making generated code
                    // smaller.
                    offset = offset.wrapping_sub(HEAP_OBJECT_TAG as u32);
                    // Since the global's buffer is always provided, allocation should never
                    // fail.
                    value = DirectHandle::<JSAny>::from_direct_handle_wasm_global_object(
                        WasmGlobalObject::make(
                            (*this).isolate,
                            (*this).trusted_data,
                            MaybeDirectHandle::<Union<ByteArray, FixedArray>>::from_direct_handle(
                                direct_handle_tagged::<
                                    TaggedUnion<Union<ByteArray, FixedArray>>,
                                    Union<ByteArray, FixedArray>,
                                >(buffer, (*this).isolate),
                            ),
                            (*global).type_,
                            offset as i32,
                            (*global).mutability,
                            MaybeDirectHandle::<Map>::new(),
                        )
                        .to_handle_checked(),
                    );
                }
                EXTERNAL_TAG => {
                    let tag = vector::<WasmTag, allocator<WasmTag>>::index(
                        &raw const (*(*this).module).tags,
                        (*exp).index as usize,
                    );
                    let mut wrapper = *DirectHandleVector::<WasmTagObject>::index_mut(
                        &raw mut (*this).tags_wrappers,
                        (*exp).index as usize,
                    );
                    if wrapper.is_null() {
                        let tag_object = DirectHandle::<HeapObject>::with_object_heap_object(
                            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedArrayBase::<
                                TrustedFixedArray,
                                Object,
                                TrustedFixedArrayBase,
                            >::get(
                                WasmTrustedInstanceData::tags_table((*this).trusted_data.arrow().arrow().arrow())
                                    .arrow()
                                    as *const TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase>,
                                (*exp).index,
                            )),
                            (*this).isolate,
                        );
                        let sig_index = WasmModule::canonical_sig_id((*this).module, (*tag).sig_index);
                        // TODO(42204563): Support shared tags.
                        wrapper = WasmTagObject::make(
                            (*this).isolate,
                            (*tag).sig,
                            sig_index,
                            tag_object,
                            (*this).trusted_data,
                            MaybeDirectHandle::<Map>::new(),
                        );
                        *DirectHandleVector::<WasmTagObject>::index_mut(
                            &raw mut (*this).tags_wrappers,
                            (*exp).index as usize,
                        ) = wrapper;
                    }
                    value = DirectHandle::<JSAny>::from_direct_handle_wasm_tag_object(wrapper);
                }
                _ => {
                    unreachable!();
                }
            }
            let mut index: u32 = 0;
            if String::as_array_index(name.arrow().arrow().arrow(), &raw mut index) {
                // Add a data element.
                JSObject::add_data_element(
                    (*this).isolate,
                    exports_object,
                    index,
                    DirectHandle::<Object>::from_direct_handle_js_any(value),
                    details.attributes(),
                );
            } else {
                // Add a property to the dictionary.
                JSObject::set_normalized_property(
                    exports_object,
                    DirectHandle::<Name>::from_direct_handle(name),
                    DirectHandle::<Object>::from_direct_handle_js_any(value),
                    details,
                )
                .check();
            }
        }
        // Switch back to fast properties if possible.
        JSObject::migrate_slow_to_fast(exports_object, 0, c"WasmExportsObjectFinished".as_ptr());
        // A well-timed concurrent mutation attack might manage to achieve
        // execution of user code here; that's why process_exports() runs as
        // part of build_phase2().
        check!(
            JSReceiver::set_integrity_level(
                (*this).isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(exports_object),
                FROZEN,
                ShouldThrow::DontThrow
            )
            .from_maybe(&false),
            c"JSReceiver::SetIntegrityLevel(isolate_, exports_object, FROZEN, kDontThrow) .FromMaybe(false)"
        );
    }
}

#[inline(always)]
pub unsafe fn set_function_table_placeholder(
    isolate: *mut Isolate,
    trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    table_object: DirectHandle<WasmTableObject>,
    dispatch_table: DirectHandle<WasmDispatchTable>,
    entry_index: u32,
    func_index: u32,
) {
    let mut func_ref = <Tagged<WasmFuncRef>>::new();
    if WasmTrustedInstanceData::try_get_func_ref(
        trusted_instance_data.arrow().arrow().arrow(),
        func_index as i32,
        &raw mut func_ref,
    ) {
        // Imported functions from another instance have a pre-populated `func_ref`
        // whose canonical signature may be a proper subtype of this module's import
        // signature. Populate both the table entry and the dispatch table from
        // `func_ref` so they stay consistent and preserve the original signature.
        WasmTableObject::set_function_table_entry(
            isolate,
            table_object,
            dispatch_table,
            entry_index as i32,
            DirectHandle::<Object>::from_direct_handle_wasm_func_ref(direct_handle_tagged::<
                Tagged<WasmFuncRef>,
                WasmFuncRef,
            >(func_ref, isolate)),
        );
        return;
    }
    let module = WasmTrustedInstanceData::module(trusted_instance_data.arrow().arrow().arrow());
    let function =
        vector::<WasmFunction, allocator<WasmFunction>>::index(&raw const (*module).functions, func_index as usize);
    WasmTableObject::set_function_table_placeholder(
        isolate,
        table_object,
        entry_index as i32,
        trusted_instance_data,
        func_index as i32,
    );
    // V8_ENABLE_DRUMBRAKE
    WasmTableObject::update_dispatch_table_wasm_function(
        isolate,
        dispatch_table,
        entry_index as i32,
        function,
        trusted_instance_data,
    );
}

#[inline(always)]
pub unsafe fn set_function_table_null_entry(
    isolate: *mut Isolate,
    table_object: DirectHandle<WasmTableObject>,
    dispatch_table: DirectHandle<WasmDispatchTable>,
    entry_index: u32,
) {
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        WasmTableObject::entries(table_object.arrow().arrow().arrow()).arrow()
            as *mut TaggedArrayBase<FixedArray, Object>,
        entry_index,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).wasm_null().base.base.base),
        DEFAULT_MODE,
    );
    WasmDispatchTable::clear(
        dispatch_table.arrow().arrow().arrow(),
        entry_index as i32,
        NewOrExistingEntry::ExistingEntry,
    );
}

impl InstanceBuilder {
    pub unsafe fn set_table_initial_values(this: *mut Self) {
        let mut table_index: i32 = 0;
        while table_index < vector::<WasmTable, allocator<WasmTable>>::size(&raw const (*(*this).module).tables) as i32
        {
            'next: {
                let table = vector::<WasmTable, allocator<WasmTable>>::index(
                    &raw const (*(*this).module).tables,
                    table_index as usize,
                );
                // We must not modify imported tables yet when this is run, because
                // we can't know yet whether the new instance can be successfully
                // initialized.
                if !(*table).initial_value.is_set() {
                    break 'next;
                }
                let table_object = DirectHandle::<WasmTableObject>::with_object(
                    cast::<TaggedObject, Tagged<WasmTableObject>, WasmTableObject, Object>(<TaggedArrayBase<
                        FixedArray,
                        Object,
                    >>::get(
                        WasmTrustedInstanceData::tables((*this).trusted_data.arrow().arrow().arrow()).arrow()
                            as *const TaggedArrayBase<FixedArray, Object>,
                        table_index as u32,
                    )),
                    (*this).isolate,
                );
                let is_function_table =
                    is_subtype_of_value_type((*table).type_, WASM_FUNC_REF.base.to_value_type(), (*this).module);
                let dispatch_table = DirectHandle::<WasmDispatchTable>::with_object(
                    WasmTrustedInstanceData::dispatch_table(
                        (*this).trusted_data.arrow().arrow().arrow(),
                        table_index as u32,
                    ),
                    (*this).isolate,
                );
                if is_function_table && matches!((*table).initial_value.kind(), ConstantExpressionKind::RefFunc) {
                    let mut entry_index: u32 = 0;
                    while entry_index < (*table).initial_size {
                        set_function_table_placeholder(
                            (*this).isolate,
                            (*this).trusted_data,
                            table_object,
                            dispatch_table,
                            entry_index,
                            (*table).initial_value.index(),
                        );
                        entry_index += 1;
                    }
                } else if is_function_table && matches!((*table).initial_value.kind(), ConstantExpressionKind::RefNull)
                {
                    let mut entry_index: u32 = 0;
                    while entry_index < (*table).initial_size {
                        set_function_table_null_entry((*this).isolate, table_object, dispatch_table, entry_index);
                        entry_index += 1;
                    }
                } else {
                    let result = evaluate_constant_expression(
                        &raw mut (*this).init_expr_zone,
                        (*table).initial_value,
                        (*table).type_,
                        (*this).module,
                        (*this).isolate,
                        (*this).trusted_data,
                    );
                    if maybe_mark_error(result, (*this).thrower) {
                        return;
                    }
                    let mut entry_index: u32 = 0;
                    while entry_index < (*table).initial_size {
                        WasmTableObject::set(
                            (*this).isolate,
                            table_object,
                            dispatch_table,
                            entry_index,
                            WasmValue::to_ref(&to_value(result)),
                        );
                        entry_index += 1;
                    }
                }
            }
            table_index += 1;
        }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FunctionComputationMode {
    LazyFunctionsAndNull,
    StrictFunctionsAndNull,
}

/// If {function_mode == LazyFunctionsAndNull}, may return a function index
/// instead of computing a function object, and {WasmValue(-1)} instead of null.
/// Assumes the underlying module is verified.
/// Resets {zone}, so make sure it contains no useful data.
pub unsafe fn consume_element_segment_entry(
    zone: *mut Zone,
    mut isolate: *mut Isolate,
    mut trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    segment: *const WasmElemSegment,
    decoder: *mut Decoder,
    function_mode: FunctionComputationMode,
) -> variant_2<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate> {
    let module = WasmTrustedInstanceData::module(trusted_instance_data.arrow().arrow().arrow());
    if matches!((*segment).element_type, ElementType::FunctionIndexElements) {
        let function_index = Decoder::consume_u32v(decoder, c"var_uint32".as_ptr());
        return {
            rt::local!(t, WasmValue);
            if matches!(function_mode, FunctionComputationMode::StrictFunctionsAndNull) {
                evaluate_constant_expression(
                    zone,
                    ConstantExpression::ref_func(function_index),
                    (*segment).type_,
                    module,
                    isolate,
                    trusted_instance_data,
                )
            } else {
                WasmValue::construct_from_u32(t, function_index);
                variant_2::<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate>::from_wasm_value_move(
                    t,
                )
            }
        };
    }
    match *Decoder::pc(decoder) as WasmOpcode {
        EXPR_REF_FUNC => {
            let pair { first: function_index, second: length } = Decoder::read_u32v::<*const i8, FullValidationTag>(
                decoder,
                Decoder::pc(decoder).add(1),
                c"ref.func".as_ptr(),
            );
            if Decoder::lookahead(decoder, 1u32.wrapping_add(length) as i32, EXPR_END as u8) {
                Decoder::consume_bytes(decoder, length.wrapping_add(2), c"skip".as_ptr());
                return {
                    rt::local!(t_2, WasmValue);
                    if matches!(function_mode, FunctionComputationMode::StrictFunctionsAndNull) {
                        evaluate_constant_expression(
                            zone,
                            ConstantExpression::ref_func(function_index),
                            (*segment).type_,
                            module,
                            isolate,
                            trusted_instance_data,
                        )
                    } else {
                        WasmValue::construct_from_u32(t_2, function_index);
                        variant_2::<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate>::from_wasm_value_move(t_2)
                    }
                };
            }
        }
        EXPR_REF_NULL => {
            let mut detected = WasmDetectedFeatures::new();
            let pair { first: mut heap_type, second: length } = read_heap_type_full_validation_tag(
                decoder,
                Decoder::pc(decoder).add(1),
                WasmEnabledFeatures::all(),
                &raw mut detected,
            );
            populate(&raw mut heap_type, module);
            if Decoder::lookahead(decoder, 1u32.wrapping_add(length) as i32, EXPR_END as u8) {
                Decoder::consume_bytes(decoder, length.wrapping_add(2), c"skip".as_ptr());
                return {
                    rt::local!(t_2, WasmValue);
                    if matches!(function_mode, FunctionComputationMode::StrictFunctionsAndNull) {
                        evaluate_constant_expression(
                            zone,
                            ConstantExpression::ref_null(heap_type),
                            (*segment).type_,
                            module,
                            isolate,
                            trusted_instance_data,
                        )
                    } else {
                        WasmValue::construct_from_i32(t_2, -1);
                        variant_2::<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate>::from_wasm_value_move(t_2)
                    }
                };
            }
        }
        _ => {}
    }
    let mut sig = rt::room!(FixedSizeSignature<ValueType, 1, 0, 1>);
    FixedSizeSignature0::<ValueType>::returns(&raw mut sig, (*segment).type_);
    // TODO(14616): Consider shared element segments.
    let body = FunctionBody::new(
        &raw mut sig as *const FunctionSig,
        Decoder::pc_offset(decoder),
        Decoder::pc(decoder),
        Decoder::end(decoder),
    );
    let mut detected = WasmDetectedFeatures::new();
    let result: variant_2<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate> = {
        // We need a scope for the decoder because its destructor resets some Zone
        // elements, which has to be done before we reset the Zone afterwards.
        // We use FullValidationTag so we do not have to create another template
        // instance of WasmFullDecoder, which would cost us >50Kb binary code
        // size.
        rt::object!(WasmFullDecoder<FullValidationTag, ConstantExpressionInterface, { DecodingMode::ConstantExpression as u32 }, ConstantExpressionInterfaceValue>, full_decoder = <WasmFullDecoder<FullValidationTag, ConstantExpressionInterface, { DecodingMode::ConstantExpression as u32 }, ConstantExpressionInterfaceValue>>::construct(zone, WasmTrustedInstanceData::module(trusted_instance_data.arrow().arrow().arrow()), WasmEnabledFeatures::all(), &raw mut detected, &raw const body, &mut WasmTrustedInstanceData::module(trusted_instance_data.arrow().arrow().arrow()), &raw mut isolate, &raw mut trusted_instance_data));
        <WasmFullDecoder<
            FullValidationTag,
            ConstantExpressionInterface,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >>::decode_function_body(full_decoder);
        Decoder::consume_bytes(
            decoder,
            rt::ptr_diff(Decoder::pc(full_decoder as *const Decoder), Decoder::pc(decoder)) as u32,
            c"skip".as_ptr(),
        );
        if ConstantExpressionInterface::has_error(<WasmFullDecoder<
            FullValidationTag,
            ConstantExpressionInterface,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >>::interface(full_decoder))
        {
            variant_2::<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate>::new::<
                MessageTemplate,
                MessageTemplate,
            >(ConstantExpressionInterface::error(<WasmFullDecoder<
                FullValidationTag,
                ConstantExpressionInterface,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >>::interface(full_decoder)))
        } else {
            variant_2::<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate>::from_wasm_value_move(
                &mut ConstantExpressionInterface::computed_value(<WasmFullDecoder<
                    FullValidationTag,
                    ConstantExpressionInterface,
                    { DecodingMode::ConstantExpression as u32 },
                    ConstantExpressionInterfaceValue,
                >>::interface(full_decoder)),
            )
        }
    };
    Zone::reset(zone);
    result
}

/// Initializes a segment at index {segment_index} of the segment array of
/// {instance}. If successful, returns the empty {Optional}, otherwise an
/// {Optional} that contains the error message. Exits early if the segment is
/// already initialized.
/// {precreate_external_functions} is a non-binding hint that it would be
/// beneficial for performance to create the corresponding WasmExportedFunctions
/// along with any internal funcrefs.
pub unsafe fn initialize_element_segment(
    isolate: *mut Isolate,
    trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    segment_index: u32,
    precreate_external_functions: PrecreateExternal,
) -> optional<MessageTemplate> {
    if !is_undefined_object(<TaggedArrayBase<FixedArray, Object>>::get(
        WasmTrustedInstanceData::element_segments(trusted_instance_data.arrow().arrow().arrow()).arrow()
            as *const TaggedArrayBase<FixedArray, Object>,
        segment_index,
    )) {
        return optional::<MessageTemplate>::new_message_template();
    }
    let native_module =
        WasmTrustedInstanceData::native_module(trusted_instance_data.arrow().arrow().arrow()) as *const NativeModule;
    let module = NativeModule::module(native_module);
    let elem_segment = vector::<WasmElemSegment, allocator<WasmElemSegment>>::index(
        &raw const (*module).elem_segments,
        segment_index as usize,
    );
    let segment_bytes =
        NativeModule::wire_bytes(native_module).add((*elem_segment).elements_wire_bytes_offset as usize);
    rt::scoped!(Decoder, decoder = Decoder::new(segment_bytes, 0));
    let result = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        (*elem_segment).element_count,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    if matches!((*elem_segment).element_type, ElementType::FunctionIndexElements) {
        // Streamlining this path saves about 20ns per function.
        // {precreate_external_functions}, when applicable, saves another 80ns
        // per function.
        // For very large segments (thousands of functions), the macro
        // FOR_WITH_HANDLE_SCOPE saves another 50ns per function.
        let elem_count = (*elem_segment).element_count as usize;
        let mut pc = Decoder::pc(&raw const decoder);
        let mut i: usize = 0;
        let mut should_exit = !(i < elem_count);
        let mut for_with_handle_limit = i.wrapping_add(1024);
        while !should_exit && {
            should_exit = true;
            true
        } {
            {
                let _loop_scope = rt::scoped(HandleScope::new(isolate));
                while i < elem_count
                    && (i < for_with_handle_limit || {
                        should_exit = false;
                        false
                    })
                {
                    // Not using {consume_u32v} to avoid validation overhead. At this point
                    // we already know that the segment is valid.
                    let pair { first: function_index, second: length } =
                        Decoder::read_u32v::<DecoderNoName, NoValidationTag>(
                            &raw mut decoder,
                            pc,
                            DecoderNoName::new(c"function index".as_ptr()),
                        );
                    pc = pc.offset(length as isize);
                    let value = WasmTrustedInstanceData::get_or_create_func_ref(
                        isolate,
                        trusted_instance_data,
                        function_index as i32,
                        precreate_external_functions,
                    );
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        result.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        i as u32,
                        TaggedObject::from_tagged_impl(value.deref().base.base),
                        DEFAULT_MODE,
                    );
                    i += 1;
                }
            }
            for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
        }
    } else {
        rt::object!(temp_zone = Zone::construct(Isolate::allocator(isolate), c"InitializeElementSegment".as_ptr()));
        let mut i: usize = 0;
        while i < (*elem_segment).element_count as usize {
            let value = consume_element_segment_entry(
                temp_zone,
                isolate,
                trusted_instance_data,
                elem_segment,
                &raw mut decoder,
                FunctionComputationMode::StrictFunctionsAndNull,
            );
            if is_error(value) {
                return optional::from_v(to_error(value));
            }
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                result.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                WasmValue::to_ref(&to_value(value)).deref_object(),
                DEFAULT_MODE,
            );
            i += 1;
        }
    }
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        WasmTrustedInstanceData::element_segments(trusted_instance_data.arrow().arrow().arrow()).arrow()
            as *mut TaggedArrayBase<FixedArray, Object>,
        segment_index,
        TaggedObject::from_tagged_impl(result.deref().base.base),
        DEFAULT_MODE,
    );
    optional::<MessageTemplate>::new_message_template()
}

impl InstanceBuilder {
    pub unsafe fn load_table_segments(this: *mut Self) {
        let mut segment_index: u32 = 0;
        while (segment_index as usize)
            < vector::<WasmElemSegment, allocator<WasmElemSegment>>::size(&raw const (*(*this).module).elem_segments)
        {
            'next: {
                let elem_segment = vector::<WasmElemSegment, allocator<WasmElemSegment>>::index(
                    &raw const (*(*this).module).elem_segments,
                    segment_index as usize,
                );
                // Passive segments are not copied during instantiation.
                if !matches!((*elem_segment).status, WasmElemSegmentStatus::StatusActive) {
                    break 'next;
                }
                let table_index = (*elem_segment).table_index;
                let table = vector::<WasmTable, allocator<WasmTable>>::index(
                    &raw const (*(*this).module).tables,
                    table_index as usize,
                );
                let result = evaluate_constant_expression(
                    &raw mut (*this).init_expr_zone,
                    (*elem_segment).offset,
                    (if WasmTable::is_table64(table) { WASM_I64 } else { WASM_I32 }).to_value_type(),
                    (*this).module,
                    (*this).isolate,
                    (*this).trusted_data,
                );
                if maybe_mark_error(result, (*this).thrower) {
                    return;
                }
                let dest_offset: usize = if WasmTable::is_table64(table) {
                    let dest_offset_64 = WasmValue::to_u64(&to_value(result));
                    // Clamp to {std::numeric_limits<size_t>::max()}, which is always an
                    // invalid offset, so we always fail the bounds check below.
                    dest_offset_64.min(usize::MAX)
                } else {
                    WasmValue::to_u32(&to_value(result)) as usize
                };
                let count = (*elem_segment).element_count as usize;
                let table_object = DirectHandle::<WasmTableObject>::with_object(
                    cast::<TaggedObject, Tagged<WasmTableObject>, WasmTableObject, Object>(<TaggedArrayBase<
                        FixedArray,
                        Object,
                    >>::get(
                        WasmTrustedInstanceData::tables((*this).trusted_data.arrow().arrow().arrow()).arrow()
                            as *const TaggedArrayBase<FixedArray, Object>,
                        table_index,
                    )),
                    (*this).isolate,
                );
                if !is_in_bounds_usize(
                    dest_offset,
                    count,
                    WasmTableObject::current_length(table_object.arrow().arrow().arrow()) as usize,
                ) {
                    ErrorThrower::runtime_error(
                        (*this).thrower,
                        c"%s".as_ptr(),
                        rt::va!(MessageFormatter::template_string(MessageTemplate::WasmTrapTableOutOfBounds)),
                    );
                    return;
                }
                rt::scoped!(
                    Decoder,
                    decoder =
                        Decoder::new((*this).wire_bytes.add((*elem_segment).elements_wire_bytes_offset as usize), 0)
                );
                let is_function_table = is_subtype_of_value_type(
                    (*vector::<WasmTable, allocator<WasmTable>>::index(
                        &raw const (*(*this).module).tables,
                        table_index as usize,
                    ))
                    .type_,
                    WASM_FUNC_REF.base.to_value_type(),
                    (*this).module,
                );
                let dispatch_table = DirectHandle::<WasmDispatchTable>::with_object(
                    WasmTrustedInstanceData::dispatch_table((*this).trusted_data.arrow().arrow().arrow(), table_index),
                    (*this).isolate,
                );
                if is_function_table {
                    for i in 0..count {
                        let entry_index = dest_offset.wrapping_add(i) as i32;
                        let computed_element = consume_element_segment_entry(
                            &raw mut (*this).init_expr_zone,
                            (*this).isolate,
                            (*this).trusted_data,
                            elem_segment,
                            &raw mut decoder,
                            FunctionComputationMode::LazyFunctionsAndNull,
                        );
                        if maybe_mark_error(computed_element, (*this).thrower) {
                            return;
                        }
                        let computed_value = to_value(computed_element);
                        if WASM_I32.eq_canonical_value_type(WasmValue::type_(&raw const computed_value)) {
                            if WasmValue::to_i32(&raw const computed_value) >= 0 {
                                // TODO(42204563): Should this use trusted_data(table->shared)?
                                set_function_table_placeholder(
                                    (*this).isolate,
                                    (*this).trusted_data,
                                    table_object,
                                    dispatch_table,
                                    entry_index as u32,
                                    WasmValue::to_i32(&raw const computed_value) as u32,
                                );
                            } else {
                                set_function_table_null_entry(
                                    (*this).isolate,
                                    table_object,
                                    dispatch_table,
                                    entry_index as u32,
                                );
                            }
                        } else {
                            WasmTableObject::set(
                                (*this).isolate,
                                table_object,
                                dispatch_table,
                                entry_index as u32,
                                WasmValue::to_ref(&raw const computed_value),
                            );
                        }
                    }
                } else {
                    for i in 0..count {
                        let entry_index = dest_offset.wrapping_add(i) as i32;
                        let computed_element = consume_element_segment_entry(
                            &raw mut (*this).init_expr_zone,
                            (*this).isolate,
                            (*this).trusted_data,
                            elem_segment,
                            &raw mut decoder,
                            FunctionComputationMode::StrictFunctionsAndNull,
                        );
                        if maybe_mark_error(computed_element, (*this).thrower) {
                            return;
                        }
                        WasmTableObject::set(
                            (*this).isolate,
                            table_object,
                            dispatch_table,
                            entry_index as u32,
                            WasmValue::to_ref(&to_value(computed_element)),
                        );
                    }
                }
                // Active segment have to be set to empty after instance initialization
                // (much like passive segments after dropping).
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    WasmTrustedInstanceData::element_segments((*this).trusted_data.arrow().arrow().arrow()).arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    segment_index,
                    TaggedObject::from_tagged_impl(
                        FactoryBase::<Factory>::empty_fixed_array(
                            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    DEFAULT_MODE,
                );
            }
            segment_index = segment_index.wrapping_add(1);
        }
    }

    /// Creates new tags. Note that some tags might already exist if they were
    /// imported, those tags will be reused.
    pub unsafe fn initialize_tags(this: *mut Self) {
        let tags_table = DirectHandle::<TrustedFixedArray>::with_object(
            WasmTrustedInstanceData::tags_table((*this).trusted_data.arrow().arrow().arrow()),
            (*this).isolate,
        );
        let tags_table_len = *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::length(
            tags_table.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
        ));
        for index in 0..tags_table_len {
            if TaggedArrayBase::<TrustedFixedArray, Object, TrustedFixedArrayBase>::get(
                tags_table.arrow().arrow().arrow()
                    as *const TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase>,
                index,
            )
            .base
            .ne(Smi::zero().base)
            {
                continue;
            }
            let tag = WasmExceptionTag::make((*this).isolate, index as i32);
            TaggedArrayBase::<TrustedFixedArray, Object, TrustedFixedArrayBase>::set_value(
                tags_table.arrow().arrow().arrow()
                    as *mut TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase>,
                index,
                TaggedObject::from_tagged_impl(tag.deref().base.base),
                DEFAULT_MODE,
            );
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/module_instantiate.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
