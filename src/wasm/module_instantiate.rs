// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/module-instantiate.cc, src/wasm/module-instantiate.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_fast_api_calls::{
    CFunctionInfo, CTypeInfo, Int64Representation, c_type_info_flags, c_type_info_type,
};
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::include::v8_maybe::{Maybe, just};
use crate::include::v8_metrics::{RecorderContextId, WasmModuleInstantiated};
use crate::include::v8_platform::{Task, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::unordered_map;
use crate::lib::atomic::MEMORY_ORDER_RELAXED;
use crate::lib::memory::{
    NewWithNativeModule, allocator, default_delete, make_unique_with_args_2, shared_ptr, unique_ptr, weak_ptr,
};
use crate::lib::optional::{
    NULLOPT, OptionalCFunctionWithSignature, OptionalMoveBaseWasmWrapperHandle, OptionalParkedMutexGuard,
    OptionalStorageBaseWasmWrapperHandle, eq_value_2, optional, optional_2,
};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_656_VALUE, source_location};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{make_tuple_builtin, tuple};
use crate::lib::unordered_map::UnorderedMapObjectI32;
use crate::lib::utility::pair;
use crate::lib::variant::{UnionWasmValueMessageTemplate, __traits_2, variant_3};
use crate::lib::vector::vector;
use crate::src::base::bounds::is_in_bounds_usize;
use crate::src::base::logging::{check, cmp_eq_impl_5, cmp_ge_impl_i32, unreachable, v8_fatal};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::strong_alias::{SharedFlag, eq};
use crate::src::base::vector::{Vector, vector_of};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::machine_type::{MachineSemantic, MachineType};
use crate::src::codegen::signature::{
    FixedSizeSignature, FixedSizeSignature0, FunctionSig, MachineSignature, SignatureBuilder,
};
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::{
    ACQUIRE_LOAD, ADAPT, AllocationAlignment, AllocationHint, AllocationType, LanguageMode, MAX_UINT32, ShouldThrow,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::fast_api_calls::can_optimize_fast_signature;
use crate::src::copies::base::logging::{cmp_eq_impl_lhs_canonical_value_type, cmp_lt_impl_i32_u32};
use crate::src::copies::lib::algorithm::{equal_str, fill_u8};
use crate::src::diagnostics::code_tracer::CodeTracerScope;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageFormatter;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleVector, Handle, HandleScope, Handle_2, direct_handle_tagged, handle,
    indirect_handle_with_isolate,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeObjectDirectHandle};
use crate::src::heap::factory::JSFunctionBuilder;
use crate::src::init::v8::V8;
use crate::src::numbers::conversions::{double_to_float32, double_to_int32};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    CastTraitsImpl, cast, trusted_cast, try_cast_direct_handle, try_cast_tagged, try_cast_tagged_union,
};
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::fixed_array::{
    DEFAULT_MODE, FixedArray, ProtectedFixedArray, TaggedArrayBase, TrustedFixedArray, WeakArrayList, WeakFixedArray,
};
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase};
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
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::{
    CastTraitsJSReceiver, CastTraitsWasmDispatchTable, CastTraitsWasmExportedFunctionData, CastTraitsWasmFunctionData,
    Object, PropertyNormalizationMode, WriteBarrierMode, is_callable,
};
use crate::src::objects::oddball_predicates::{is_undefined, is_undefined_object};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{FROZEN, PropertyConstness, PropertyDetails, PropertyKind};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion, make_weak};
use crate::src::objects::tagged_impl::short_print;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::{JSAny, JSCallable, Union};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::utils::utils::{printf, printf_io_file};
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
    CanonicalSig, CanonicalValueType, Exactness, ModuleTypeIndex, RefTypeKind, TypeIndex, ValueKind, ValueType,
    WASM_EXTERN_REF, WASM_F32, WASM_F64, WASM_FUNC_REF, WASM_I32, WASM_I64, WASM_S128, equivalent_numeric_sig,
    generic_kind,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::{
    EXTERNAL_EXACT_FUNCTION, EXTERNAL_FUNCTION, EXTERNAL_GLOBAL, EXTERNAL_MEMORY, EXTERNAL_TABLE, EXTERNAL_TAG,
    WASM_PAGE_SIZE,
};
use crate::src::wasm::wasm_engine::{get_wasm_import_wrapper_cache, get_wasm_stack_entry_wrapper_cache};
use crate::src::wasm::wasm_features::{CompileTimeImport, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_limits::V8_MAX_WASM_MEMORIES;
use crate::src::wasm::wasm_module::{
    ElementType, TypeDefinition, WasmElemSegment, WasmElemSegmentStatus, WasmGlobal, WasmModule,
    WasmModuleSignatureStorage, address_type_to_str,
};
use crate::src::wasm::wasm_objects::{
    ImportedFunctionEntry, InternalizeString, NewOrExistingEntry, WasmCapiFunction, WasmDispatchTable,
    WasmExceptionTag, WasmExportedFunctionData, WasmExternalFunction, WasmFuncRef, WasmFunctionData, WasmGlobalObject,
    WasmImportData, WasmInstanceObject, WasmInternalFunction, WasmMemoryObject, WasmModuleObject, WasmSuspendingObject,
    WasmTableObject, WasmTagObject, WasmTrustedInstanceData, create_array_map, create_cont_ref_map,
    create_func_ref_map, create_struct_map, js_to_wasm_object_wasm_module,
};
use crate::src::wasm::wasm_opcodes::{
    EXPR_END, EXPR_REF_FUNC, EXPR_REF_NULL, SIG_D_D, SIG_D_DD, WasmOpcode, is_js_compatible_signature,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_subtyping::{
    equivalent_types_with_module2, is_subtype_of_value_type, is_subtype_of_value_type_with_super_module,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::wasm::well_known_imports::{WellKnownImport, is_compile_time_import, well_known_import_name};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::heap_object::is_map, src::wasm::wasm_engine::max_table_size, src::wasm::wasm_subtyping::is_subtype_of,
};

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
    pub unsafe fn kind(&self) -> ImportCallKind { self.kind }

    #[inline]
    pub unsafe fn well_known_status(&self) -> WellKnownImport { self.well_known_status }

    #[inline]
    pub unsafe fn suspend(&self) -> Suspend { self.suspend }

    #[inline]
    pub unsafe fn callable(&self) -> DirectHandle<JSReceiver> { self.callable }

    /// Avoid reading function data from the result of `callable()`, because it
    /// might have been corrupted in the meantime (in a compromised sandbox).
    /// Instead, use this cached copy.
    #[inline]
    pub unsafe fn trusted_function_data(&self) -> DirectHandle<WasmFunctionData> { self.trusted_function_data }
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
    isolate: Ptr<Isolate>,
    module: Ptr<WasmModule>,
    type_index: ModuleTypeIndex,
    maps: DirectHandle<FixedArray>,
) {
    let canonical_type_index = module.canonical_type_id(type_index);
    // Try to find the canonical map for this type in the isolate store.
    let canonical_rtts = direct_handle_tagged::<WeakFixedArray, _, Handle_2<WeakFixedArray>>(
        isolate.heap_mut().wasm_canonical_rtts(),
        isolate,
    );
    // DCHECK_GT(canonical_rtts->ulength().value(), canonical_type_index.index);
    let maybe_canonical_map = canonical_rtts.get(canonical_type_index.index);
    if !maybe_canonical_map.is_cleared_weak() {
        maps.set_value(
            type_index.index,
            TaggedObject::from_tagged_impl(maybe_canonical_map.get_heap_object_assume_weak_weak().base),
            DEFAULT_MODE,
        );
        return;
    }
    let type_ = *module.type_(type_index);
    let mut shared_space_isolate = Ptr::<Isolate>::null();
    // Another thread may cause shared GC while holding this mutex. We have to use
    // a safepoint-aware MutexGuard here, otherwise the GC might wait forever on
    // this blocked thread.
    rt::scoped!(OptionalParkedMutexGuard, lock = OptionalParkedMutexGuard::new());
    if *type_.is_shared.to_ref() {
        shared_space_isolate = isolate.shared_space_isolate();
        lock.emplace_ptr(
            Ptr::to(&mut isolate.main_thread_local_isolate()),
            Ptr::to(&mut shared_space_isolate.wasm_shared_canonical_types_mutex()),
        );
        let shared_canonical_rtts = <DirectHandle<WeakFixedArray>>::with_object(
            shared_space_isolate.heap_mut().wasm_shared_canonical_rtts(),
            isolate,
        );
        // DCHECK_GT(shared_canonical_rtts->ulength().value(), canonical_type_index.index);
        let maybe_shared_canonical_map = shared_canonical_rtts.get(canonical_type_index.index);
        if !maybe_shared_canonical_map.is_cleared_weak() {
            canonical_rtts.set_value(canonical_type_index.index, maybe_shared_canonical_map, DEFAULT_MODE);
            maps.set_value(
                type_index.index,
                TaggedObject::from_tagged_impl(maybe_shared_canonical_map.get_heap_object_assume_weak_weak().base),
                DEFAULT_MODE,
            );
            return;
        }
    }
    let num_supertypes = type_.subtyping_depth as i32;
    let mut rtt_parent = <DirectHandle<Map>>::new();
    let supertype = module.supertype(type_index);
    if supertype.valid() {
        // Validation guarantees that supertypes have lower indices, and we
        // create maps in order, so the supertype map must exist already.
        rt::dcheck!(supertype.index < type_index.index);
        rt::dcheck!(is_map(<TaggedArrayBase<FixedArray, Object>>::get(&maps, supertype.index)));
        rt::dcheck!(num_supertypes == module.type_(supertype).subtyping_depth as i32 + 1);
        rtt_parent = direct_handle_tagged::<Map, _, Handle_2<Map>>(
            cast::<Map, Object, _, Tagged<Map>>(maps.get(supertype.index)),
            isolate,
        );
    }
    let mut map = <DirectHandle<Map>>::new();
    match type_.kind {
        TypeDefinition::STRUCT => {
            let context_independent = <DirectHandle<NativeContext>>::new();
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
    canonical_rtts.set_value(
        canonical_type_index.index,
        TaggedUnion::from_tagged_weak(make_weak(map.deref())),
        DEFAULT_MODE,
    );
    maps.set_value(type_index.index, TaggedObject::from_tagged_impl(map.deref().base.base), DEFAULT_MODE);
    if *type_.is_shared.to_ref() {
        shared_space_isolate.heap_mut().wasm_shared_canonical_rtts().set_value(
            canonical_type_index.index,
            TaggedUnion::from_tagged_weak(make_weak(map.deref())),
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
        rt::dcheck!(matches!(int64_rep, Int64Representation::Number));
        return WASM_I32.eq_canonical_value_type(expected)
            || WASM_F32.eq_canonical_value_type(expected)
            || WASM_F64.eq_canonical_value_type(expected);
    }
    t.representation() == expected.machine_representation()
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReceiverKind {
    FirstParamIsReceiver,
    AnyReceiver,
}

pub unsafe fn is_fast_call_supported_signature(sig: Ptr<CFunctionInfo>) -> bool {
    if sig.return_info().get_type() == c_type_info_type::POINTER {
        return false;
    }
    let mut i: u32 = 0;
    while i < sig.argument_count() {
        // In WebAssembly, we don't support any flags on arguments.
        let flags = sig.argument_info(i).get_flags();
        if flags != 0 {
            return false;
        }
        if sig.argument_info(i).get_type() == c_type_info_type::POINTER {
            return false;
        }
        i += 1;
    }
    can_optimize_fast_signature(sig)
}

pub unsafe fn find_supported_wasm_fast_api_function(
    isolate: Ptr<Isolate>,
    expected_sig: Ptr<CanonicalSig>,
    shared: Tagged<SharedFunctionInfo>,
    api_func_data: Tagged<FunctionTemplateInfo>,
    receiver_kind: ReceiverKind,
    only_first_allowed: bool,
) -> OptionalCFunctionWithSignature {
    let c_funcs_count = api_func_data.get_c_functions_count();
    if c_funcs_count == 0 {
        return OptionalCFunctionWithSignature::from_nullopt_t(NULLOPT);
    }
    if matches!(receiver_kind, ReceiverKind::AnyReceiver) && !api_func_data.accept_any_receiver() {
        return OptionalCFunctionWithSignature::from_nullopt_t(NULLOPT);
    }
    if matches!(receiver_kind, ReceiverKind::AnyReceiver) && !is_undefined(api_func_data.signature().base) {
        // TODO(wasm): CFunctionInfo* signature check.
        return OptionalCFunctionWithSignature::from_nullopt_t(NULLOPT);
    }
    let log_imported_function_mismatch = move |func_index: u32, reason: Ptr<i8>| {
        if V8_FLAGS.trace_opt.to_value() {
            rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
            printf_io_file(scope.file(), c"[disabled optimization for ".p(), rt::va!());
            short_print(shared.base.base, scope.file());
            printf_io_file(scope.file(), c" for C function %u, reason: the signature of the imported function in the Wasm module doesn't match that of the Fast API function (%s)]\n".p(), rt::va!(func_index, reason));
        }
    };
    // C functions only have one return value.
    if expected_sig.return_count() > 1 {
        // Here and below, we log when the function we call is declared as an Api
        // function but we cannot optimize the call, which might be unexpected. In
        // that case we use the "slow" path making a normal Wasm->JS call and
        // calling the "slow" callback specified in FunctionTemplate::New().
        log_imported_function_mismatch(0, c"too many return values".p());
        return OptionalCFunctionWithSignature::from_nullopt_t(NULLOPT);
    }
    for c_func_id in 0..c_funcs_count {
        if only_first_allowed && c_func_id > 0 {
            break;
        }
        let c_func = api_func_data.get_c_function(c_func_id);
        let info = c_func.signature;
        if !is_fast_call_supported_signature(info) {
            log_imported_function_mismatch(c_func_id, c"signature not supported by the fast API".p());
            continue;
        }
        let return_info = *info.return_info();
        // Unsupported if return type doesn't match.
        if expected_sig.return_count() == 0 && return_info.get_type() != c_type_info_type::VOID {
            log_imported_function_mismatch(c_func_id, c"too few return values".p());
            continue;
        }
        // Unsupported if return type doesn't match.
        if expected_sig.return_count() == 1 {
            if return_info.get_type() == c_type_info_type::VOID {
                log_imported_function_mismatch(c_func_id, c"too many return values".p());
                continue;
            }
            if !compare_with_normalized_c_type(return_info, expected_sig.get_return(0), info.get_int64_representation())
            {
                log_imported_function_mismatch(c_func_id, c"mismatching return value".p());
                continue;
            }
        }
        if matches!(receiver_kind, ReceiverKind::FirstParamIsReceiver) {
            if expected_sig.parameter_count() < 1 {
                log_imported_function_mismatch(c_func_id, c"at least one parameter is needed as the receiver".p());
                continue;
            }
            if !expected_sig.get_param(0).is_ref() {
                log_imported_function_mismatch(c_func_id, c"the receiver has to be a reference".p());
                continue;
            }
        }
        let param_offset: i32 = if matches!(receiver_kind, ReceiverKind::FirstParamIsReceiver) { 1 } else { 0 };
        // Unsupported if arity doesn't match.
        if expected_sig.parameter_count().wrapping_sub(param_offset as usize)
            != info.argument_count().wrapping_sub(1) as usize
        {
            log_imported_function_mismatch(c_func_id, c"mismatched arity".p());
            continue;
        }
        // Unsupported if any argument types don't match.
        let mut param_mismatch = false;
        let mut i: u32 = 0;
        while (i as usize) < expected_sig.parameter_count().wrapping_sub(param_offset as usize) {
            let sig_index = (i as i32).wrapping_add(param_offset);
            // Arg 0 is the receiver, skip over it since either the receiver does not
            // matter, or we already checked it above.
            let arg = *info.argument_info(i.wrapping_add(1));
            if !compare_with_normalized_c_type(
                arg,
                expected_sig.get_param(sig_index as usize),
                info.get_int64_representation(),
            ) {
                log_imported_function_mismatch(c_func_id, c"parameter type mismatch".p());
                param_mismatch = true;
                break;
            }
            if (arg.get_flags() & c_type_info_flags::CLAMP_BIT) != 0 {
                // TODO(crbug.com/445104991): Support clamped arguments.
                log_imported_function_mismatch(c_func_id, c"clamp not supported".p());
                param_mismatch = true;
                break;
            }
            i = i.wrapping_add(1);
        }
        if param_mismatch {
            continue;
        }
        return OptionalCFunctionWithSignature::from_value(c_func);
    }
    OptionalCFunctionWithSignature::from_nullopt_t(NULLOPT)
}

pub unsafe fn resolve_bound_js_fast_api_function(
    expected_sig: Ptr<CanonicalSig>,
    callable: DirectHandle<JSReceiver>,
) -> bool {
    let isolate = Isolate::Current();
    let target: DirectHandle<JSFunction> = if is_js_bound_function_heap_object(callable.deref().base) {
        let bound_target = cast::<JSBoundFunction, JSReceiver, _, DirectHandle<JSBoundFunction>>(callable);
        // Nested bound functions and arguments not supported yet.
        if *Ptr::to(&mut bound_target.bound_arguments().ulength()).value_move() > 0 {
            return false;
        }
        if is_js_bound_function_heap_object(bound_target.bound_target_function().base) {
            return false;
        }
        let bound_target_function = <DirectHandle<JSReceiver>>::with_object(
            <Tagged<JSReceiver>>::from_tagged_union(bound_target.bound_target_function()),
            isolate,
        );
        if !is_js_function_heap_object(bound_target_function.deref().base) {
            return false;
        }
        cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(bound_target_function)
    } else if is_js_function_heap_object(callable.deref().base) {
        cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(callable)
    } else {
        return false;
    };
    let shared = target.shared();
    if !shared.is_api_function() {
        return false;
    }
    // The fast API call wrapper currently does not support function overloading.
    // Therefore, if the matching function is not function 0, the fast API cannot
    // be used.
    V8_FLAGS.wasm_unsafe_fast_api_wrapper.to_value()
        && !eq_value_2(
            Ptr::to(&mut find_supported_wasm_fast_api_function(
                isolate,
                expected_sig,
                shared,
                shared.api_func_data(),
                ReceiverKind::AnyReceiver,
                /* only_first_allowed= */ true,
            )),
            NULLOPT,
        )
}

pub unsafe fn is_string_ref(type_: CanonicalValueType) -> bool {
    // We could use {type == WASM_STRING_REF} for simplicity, but that would
    // reject non-nullable types.
    type_.is_abstract_ref() && !*type_.is_shared().to_ref() && type_.generic_kind() == generic_kind::STRING
}

pub unsafe fn is_extern_ref(type_: CanonicalValueType) -> bool {
    // We could use {type == WASM_EXTERN_REF} for simplicity, but that would
    // reject non-nullable types.
    type_.is_abstract_ref() && !*type_.is_shared().to_ref() && type_.generic_kind() == generic_kind::EXTERN
}

pub unsafe fn is_string_or_extern_ref(type_: CanonicalValueType) -> bool {
    is_string_ref(type_) || is_extern_ref(type_)
}

pub unsafe fn is_data_view_getter_sig(sig: Ptr<CanonicalSig>, return_type: CanonicalValueType) -> bool {
    sig.parameter_count() == 3
        && sig.return_count() == 1
        && WASM_EXTERN_REF.eq_canonical_value_type(sig.get_param(0))
        && WASM_I32.eq_canonical_value_type(sig.get_param(1))
        && WASM_I32.eq_canonical_value_type(sig.get_param(2))
        && sig.get_return(0).eq(return_type)
}

pub unsafe fn is_data_view_setter_sig(sig: Ptr<CanonicalSig>, value_type: CanonicalValueType) -> bool {
    sig.parameter_count() == 4
        && sig.return_count() == 0
        && WASM_EXTERN_REF.eq_canonical_value_type(sig.get_param(0))
        && WASM_I32.eq_canonical_value_type(sig.get_param(1))
        && sig.get_param(2).eq(value_type)
        && WASM_I32.eq_canonical_value_type(sig.get_param(3))
}

pub unsafe fn get_function_sig_for_fast_api_import(
    storage: Ptr<WasmModuleSignatureStorage>,
    info: Ptr<CFunctionInfo>,
) -> Ptr<MachineSignature> {
    let arg_count = info.argument_count();
    let ret_count = if info.return_info().get_type() == c_type_info_type::VOID { 0i32 } else { 1i32 } as u32;
    let param_offset: u32 = 1;
    let sig_builder = SignatureBuilder::<MachineSignature, MachineType>::new_wasm_module_signature_storage(
        storage,
        ret_count as usize,
        arg_count.wrapping_sub(param_offset) as usize,
    );
    if ret_count != 0 {
        sig_builder.add_return(MachineType::TypeForCType(*info.return_info()));
    }
    for i in param_offset..arg_count {
        sig_builder.add_param(MachineType::TypeForCType(*info.argument_info(i)));
    }
    sig_builder.get()
}

/// This detects imports of the forms:
/// - `Function.prototype.call.bind(foo)`, where `foo` is something that has a
///   Builtin id.
/// - JSFunction with Builtin id (e.g. `parseFloat`, `Math.sin`).
pub unsafe fn check_for_well_known_import(
    trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    func_index: i32,
    callable: DirectHandle<JSReceiver>,
    sig: Ptr<CanonicalSig>,
) -> WellKnownImport {
    let generic = WellKnownImport::Generic; // "using" is C++20.
    if trusted_instance_data.is_null() {
        return generic;
    }
    // Check for plain JS functions.
    if is_js_function_heap_object(callable.deref().base) {
        let mut sfi = cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(callable.deref()).shared();
        if !sfi.has_builtin_id() {
            return generic;
        }
        // This needs to be a separate switch because it allows other cases than
        // the one below. Merging them would be invalid, because we would then
        // recognize receiver-requiring methods even when they're (erroneously)
        // being imported such that they don't get a receiver.
        match sfi.builtin_id() {
            // =================================================================
            // String-related imports that aren't part of the JS String Builtins
            // proposal.
            builtin::NumberParseFloat => {
                if sig.parameter_count() == 1
                    && sig.return_count() == 1
                    && is_string_ref(sig.get_param(0))
                    && WASM_F64.eq_canonical_value_type(sig.get_return(0))
                {
                    return WellKnownImport::ParseFloat;
                }
            }
            builtin::MathAcos => {
                if !V8_FLAGS.wasm_math_intrinsics.to_value() {
                    return generic;
                }
                let builtin_sig: Ptr<FunctionSig> = SIG_D_D.p();
                rt::dcheck!(!builtin_sig.is_null());
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Acos;
                }
            }
            builtin::MathAsin => {
                if !V8_FLAGS.wasm_math_intrinsics.to_value() {
                    return generic;
                }
                let builtin_sig: Ptr<FunctionSig> = SIG_D_D.p();
                rt::dcheck!(!builtin_sig.is_null());
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Asin;
                }
            }
            builtin::MathAtan => {
                if !V8_FLAGS.wasm_math_intrinsics.to_value() {
                    return generic;
                }
                let builtin_sig: Ptr<FunctionSig> = SIG_D_D.p();
                rt::dcheck!(!builtin_sig.is_null());
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Atan;
                }
            }
            builtin::MathAtan2 => {
                if !V8_FLAGS.wasm_math_intrinsics.to_value() {
                    return generic;
                }
                let builtin_sig: Ptr<FunctionSig> = SIG_D_DD.p();
                rt::dcheck!(!builtin_sig.is_null());
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Atan2;
                }
            }
            builtin::MathCos => {
                if !V8_FLAGS.wasm_math_intrinsics.to_value() {
                    return generic;
                }
                let builtin_sig: Ptr<FunctionSig> = SIG_D_D.p();
                rt::dcheck!(!builtin_sig.is_null());
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Cos;
                }
            }
            builtin::MathSin => {
                if !V8_FLAGS.wasm_math_intrinsics.to_value() {
                    return generic;
                }
                let builtin_sig: Ptr<FunctionSig> = SIG_D_D.p();
                rt::dcheck!(!builtin_sig.is_null());
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Sin;
                }
            }
            builtin::MathTan => {
                if !V8_FLAGS.wasm_math_intrinsics.to_value() {
                    return generic;
                }
                let builtin_sig: Ptr<FunctionSig> = SIG_D_D.p();
                rt::dcheck!(!builtin_sig.is_null());
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Tan;
                }
            }
            builtin::MathExp => {
                if !V8_FLAGS.wasm_math_intrinsics.to_value() {
                    return generic;
                }
                let builtin_sig: Ptr<FunctionSig> = SIG_D_D.p();
                rt::dcheck!(!builtin_sig.is_null());
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Exp;
                }
            }
            builtin::MathLog => {
                if !V8_FLAGS.wasm_math_intrinsics.to_value() {
                    return generic;
                }
                let builtin_sig: Ptr<FunctionSig> = SIG_D_D.p();
                rt::dcheck!(!builtin_sig.is_null());
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Log;
                }
            }
            builtin::MathPow => {
                if !V8_FLAGS.wasm_math_intrinsics.to_value() {
                    return generic;
                }
                let builtin_sig: Ptr<FunctionSig> = SIG_D_DD.p();
                rt::dcheck!(!builtin_sig.is_null());
                if equivalent_numeric_sig(sig, builtin_sig) {
                    return WellKnownImport::MathF64Pow;
                }
            }
            builtin::MathSqrt => {
                if !V8_FLAGS.wasm_math_intrinsics.to_value() {
                    return generic;
                }
                let builtin_sig: Ptr<FunctionSig> = SIG_D_D.p();
                rt::dcheck!(!builtin_sig.is_null());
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
    let bound = cast::<JSBoundFunction, JSReceiver, _, DirectHandle<JSBoundFunction>>(callable);
    if *Ptr::to(&mut bound.bound_arguments().ulength()).value_move() != 0 {
        return generic;
    }
    if !is_js_function_heap_object(bound.bound_target_function().base) {
        return generic;
    }
    let mut sfi = cast::<JSFunction, JSCallable, _, Tagged<JSFunction>>(bound.bound_target_function()).shared();
    if !sfi.has_builtin_id() {
        return generic;
    }
    if sfi.builtin_id() != builtin::FunctionPrototypeCall {
        return generic;
    }
    // Second part: check if the bound receiver is one of the builtins for which
    // we have special-cased support.
    let bound_this = bound.bound_this().base;
    if !is_js_function(bound_this) {
        return generic;
    }
    sfi = cast::<JSFunction, Object, _, Tagged<JSFunction>>(bound_this).shared();
    let isolate = Isolate::Current();
    if V8_FLAGS.wasm_fast_api.to_value() && sfi.is_api_function() {
        let api_func_data = sfi.api_func_data();
        let c_function = find_supported_wasm_fast_api_function(
            isolate,
            sig,
            sfi,
            api_func_data,
            ReceiverKind::FirstParamIsReceiver,
            /* only_first_allowed= */ false,
        );
        if c_function.to_bool() {
            let native_module = trusted_instance_data.native_module();
            if !native_module.try_set_fast_api_call_target(func_index, c_function.arrow_mut().address) {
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
            if !native_module.has_fast_api_signature(func_index) {
                let _lock = rt::scoped(MutexGuard::new(native_module.module().signature_storage_mutex.p()));
                native_module.set_fast_api_signature(
                    func_index,
                    get_function_sig_for_fast_api_import(
                        native_module.module().signature_storage.p(),
                        c_function.arrow_mut().signature,
                    ),
                );
            }
            let js_signature =
                <DirectHandle<HeapObject>>::with_object_heap_object(api_func_data.signature().base, isolate);
            let callback_data = DirectHandle::<Object, Handle<Object>>::with_object_object(
                api_func_data.callback_data(ACQUIRE_LOAD),
                isolate,
            );
            let fast_api_call_data = isolate.factory().new_wasm_fast_api_call_data(js_signature, callback_data);
            trusted_instance_data.well_known_imports().set_value(
                func_index as u32,
                TaggedObject::from_tagged_impl(fast_api_call_data.deref().base.base),
                DEFAULT_MODE,
            );
            return WellKnownImport::FastAPICall;
        }
    }
    if !sfi.has_builtin_id() {
        return generic;
    }
    match sfi.builtin_id() {
        builtin::StringPrototypeToLocaleLowerCase => {
            if sig.parameter_count() == 2
                && sig.return_count() == 1
                && is_string_ref(sig.get_param(0))
                && is_string_ref(sig.get_param(1))
                && is_string_ref(sig.get_return(0))
            {
                rt::dcheck!(func_index >= 0);
                trusted_instance_data.well_known_imports().set_value(func_index as u32, bound_this, DEFAULT_MODE);
                return WellKnownImport::StringToLocaleLowerCaseStringref;
            }
        }
        builtin::StringPrototypeToLowerCaseIntl => {
            if sig.parameter_count() == 1
                && sig.return_count() == 1
                && is_string_ref(sig.get_param(0))
                && is_string_ref(sig.get_return(0))
            {
                return WellKnownImport::StringToLowerCaseStringref;
            } else if sig.parameter_count() == 1
                && sig.return_count() == 1
                && WASM_EXTERN_REF.eq_canonical_value_type(sig.get_param(0))
                && WASM_EXTERN_REF.eq_canonical_value_type(sig.get_return(0))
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
            if sig.parameter_count() == 2
                && sig.return_count() == 1
                && WASM_EXTERN_REF.eq_canonical_value_type(sig.get_param(0))
                && WASM_I32.eq_canonical_value_type(sig.get_param(1))
                && WASM_I32.eq_canonical_value_type(sig.get_return(0))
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
            if sig.parameter_count() == 2
                && sig.return_count() == 1
                && WASM_EXTERN_REF.eq_canonical_value_type(sig.get_param(0))
                && WASM_I32.eq_canonical_value_type(sig.get_param(1))
                && WASM_I32.eq_canonical_value_type(sig.get_return(0))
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
            if sig.parameter_count() == 3
                && sig.return_count() == 0
                && WASM_EXTERN_REF.eq_canonical_value_type(sig.get_param(0))
                && WASM_I32.eq_canonical_value_type(sig.get_param(1))
                && WASM_I32.eq_canonical_value_type(sig.get_param(2))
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
            if sig.parameter_count() == 3
                && sig.return_count() == 0
                && WASM_EXTERN_REF.eq_canonical_value_type(sig.get_param(0))
                && WASM_I32.eq_canonical_value_type(sig.get_param(1))
                && WASM_I32.eq_canonical_value_type(sig.get_param(2))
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
            if sig.parameter_count() == 1
                && sig.return_count() == 1
                && WASM_EXTERN_REF.eq_canonical_value_type(sig.get_param(0))
                && WASM_F64.eq_canonical_value_type(sig.get_return(0))
            {
                return WellKnownImport::DataViewByteLength;
            }
        }
        builtin::NumberPrototypeToString => {
            if sig.parameter_count() == 2
                && sig.return_count() == 1
                && WASM_I32.eq_canonical_value_type(sig.get_param(0))
                && WASM_I32.eq_canonical_value_type(sig.get_param(1))
                && is_string_or_extern_ref(sig.get_return(0))
            {
                return WellKnownImport::IntToString;
            }
            if sig.parameter_count() == 1
                && sig.return_count() == 1
                && WASM_F64.eq_canonical_value_type(sig.get_param(0))
                && is_string_or_extern_ref(sig.get_return(0))
            {
                return WellKnownImport::DoubleToString;
            }
        }
        builtin::StringPrototypeIndexOf => {
            // (string, string, i32) -> (i32).
            if sig.parameter_count() == 3
                && sig.return_count() == 1
                && is_string_ref(sig.get_param(0))
                && is_string_ref(sig.get_param(1))
                && WASM_I32.eq_canonical_value_type(sig.get_param(2))
                && WASM_I32.eq_canonical_value_type(sig.get_return(0))
            {
                return WellKnownImport::StringIndexOf;
            } else if sig.parameter_count() == 3
                && sig.return_count() == 1
                && WASM_EXTERN_REF.eq_canonical_value_type(sig.get_param(0))
                && WASM_EXTERN_REF.eq_canonical_value_type(sig.get_param(1))
                && WASM_I32.eq_canonical_value_type(sig.get_param(2))
                && WASM_I32.eq_canonical_value_type(sig.get_return(0))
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
        &self,
        trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
        func_index: i32,
        callable: DirectHandle<JSReceiver>,
        expected_type: CanonicalValueType,
        expected_sig: Ptr<CanonicalSig>,
        preknown_import: WellKnownImport,
    ) {
        self.m().well_known_status = WellKnownImport::Generic;
        self.m().suspend = Suspend::NoSuspend;
        self.m().callable = <DirectHandle<JSReceiver>>::new();
        self.m().trusted_function_data = <DirectHandle<WasmFunctionData>>::new();
        self.set_callable_direct_handle(Isolate::Current(), callable);
        self.m().kind =
            self.compute_kind(trusted_instance_data, func_index, expected_type, expected_sig, preknown_import);
        // When the import is a WasmSuspendingObject, the inner callable should be a
        // JS callable, which is checked by the constructor. But it can be corrupted
        // later and replaced with a wasm function. This leads to an invalid state
        // where we 1) have an import of kind WasmToWasm but 2) we did not cache the
        // original WasmFuncRef in the instance. This breaks the logic of
        // {get_or_create_func_ref} and we end up with a function signature confusion if
        // we try to re-export that function.
        // This should also be caught by an SBXCHECK in {get_or_create_func_ref} which
        // protects against a more general version of this issue.
        check!(!(matches!(self.suspend, Suspend::Suspend) && matches!(self.kind, ImportCallKind::WasmToWasm | ImportCallKind::ReexportedJSFunction)), c"!(suspend_ == kSuspend && (kind_ == ImportCallKind::kWasmToWasm || kind_ == ImportCallKind::kReexportedJSFunction))");
    }

    pub unsafe fn set_callable(&self, isolate: Ptr<Isolate>, callable: Tagged<JSReceiver>) {
        self.set_callable_direct_handle(isolate, direct_handle_tagged(callable, isolate));
    }

    pub unsafe fn set_callable_direct_handle(&self, isolate: Ptr<Isolate>, callable: DirectHandle<JSReceiver>) {
        self.m().callable = callable;
        self.m().trusted_function_data = <DirectHandle<WasmFunctionData>>::new();
        if !is_js_function_heap_object(callable.deref().base) {
            return;
        }
        let sfi = cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(self.callable.deref()).shared();
        let mut function_data = <Tagged<WasmFunctionData>>::new();
        if try_cast_tagged_union::<WasmFunctionData, _, _, _, CastTraitsWasmFunctionData, _>(
            sfi.get_trusted_data(IsolateForSandbox::from_isolate(isolate)),
            function_data.p(),
        ) {
            let mut exported_data = <Tagged<WasmExportedFunctionData>>::new();
            if try_cast_tagged::<WasmExportedFunctionData, _, _, _, CastTraitsWasmExportedFunctionData, _>(
                function_data,
                exported_data.p(),
            ) && exported_data.is_promising()
            {
                // `WebAssembly.promising()` wrappers are plain JS functions, not Wasm
                // exported functions.
                return;
            }
            self.m().trusted_function_data =
                direct_handle_tagged::<WasmFunctionData, _, Handle_2<WasmFunctionData>>(function_data, isolate);
        }
    }

    pub unsafe fn compute_kind(
        &self,
        trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
        func_index: i32,
        expected_type: CanonicalValueType,
        expected_sig: Ptr<CanonicalSig>,
        preknown_import: WellKnownImport,
    ) -> ImportCallKind {
        // If we already have a compile-time import, simply pass that through.
        if is_compile_time_import(preknown_import) {
            self.m().well_known_status = preknown_import;
            // DCHECK(is_js_function(*callable));
            // DCHECK_EQ(Cast<JSFunction>(*callable) ->shared() ->internal_formal_parameter_count_without_receiver(),
            //     expected_sig->parameter_count());
            if matches!(preknown_import, WellKnownImport::ConfigureAllPrototypes) {
                // Note: this relies on no other WKI storing the same Smi in the
                // FixedArray. If that ever becomes a problem, we could switch to some
                // unique symbol (in read-only space). As of this writing, there are only
                // two other users of this array, and they both store HeapObjects.
                trusted_instance_data
                    .well_known_imports()
                    .set(func_index as u32, Smi::from_int(WellKnownImport::ConfigureAllPrototypes as i32));
            }
            return ImportCallKind::JSFunction;
        }
        let isolate = Isolate::Current();
        if is_wasm_suspending_object_heap_object(self.callable.deref().base) {
            self.m().suspend = Suspend::Suspend;
            self.m().callable = <DirectHandle<JSReceiver>>::from_handle(handle::<_, Handle_2<JSReceiver>>(
                cast::<WasmSuspendingObject, JSReceiver, _, Tagged<WasmSuspendingObject>>(self.callable.deref())
                    .callable(),
                isolate,
            ));
        }
        if !self.trusted_function_data.is_null() {
            let mut data = <Tagged<WasmExportedFunctionData>>::new();
            if try_cast_tagged::<WasmExportedFunctionData, _, _, _, CastTraitsWasmExportedFunctionData, _>(
                self.trusted_function_data.deref(),
                data.p(),
            ) {
                // DCHECK(!data->is_promising());
                if !get_type_canonicalizer().is_canonical_subtype(data.internal().sig().index(), expected_type) {
                    return ImportCallKind::LinkError;
                }
                let function_index = data.function_index() as u32;
                if function_index >= data.instance_data().module().num_imported_functions {
                    return ImportCallKind::WasmToWasm;
                }
                let entry = ImportedFunctionEntry::new(
                    direct_handle_tagged(data.instance_data(), isolate),
                    function_index as i32,
                );
                let import_data =
                    trusted_cast::<WasmImportData, Object, _, Tagged<WasmImportData>>(entry.implicit_arg());
                if data.internal().sig() != expected_sig
                    || import_data.native_context().base.base.ne(isolate.raw_native_context().base.base)
                {
                    if !FlagValues::WASM_JITLESS.to_value() {
                        return ImportCallKind::ReexportedJSFunction;
                    }
                    // In jitless mode, fall through without unwrapping so direct
                    // JS-compatible calls invoke the exported function's JS-to-Wasm
                    // interpreter wrapper, preserving its signature checks.
                } else {
                    // Resolve the shortcut to the underlying callable and continue.
                    self.m().suspend = import_data.suspend();
                    self.set_callable(isolate, entry.callable());
                }
            }
        }
        if WasmCapiFunction::is_wasm_capi_function(TaggedObject::from_tagged_impl(self.callable.deref().base.base)) {
            // TODO(jkummerow): Update this to follow the style of the other kinds of
            // functions.
            let capi_function = cast::<WasmCapiFunction, JSReceiver, _, DirectHandle<WasmCapiFunction>>(self.callable);
            if !capi_function.matches_signature(expected_sig.index()) {
                return ImportCallKind::LinkError;
            }
            return ImportCallKind::WasmToCapi;
        }
        // Assuming we are calling to JS, check whether this would be a runtime error.
        if !is_js_compatible_signature(expected_sig) {
            return ImportCallKind::RuntimeTypeError;
        }
        // Check if this can be a JS fast API call.
        if V8_FLAGS.turbo_fast_api_calls.to_value() && resolve_bound_js_fast_api_function(expected_sig, self.callable) {
            return ImportCallKind::WasmToJSFastApi;
        }
        self.m().well_known_status =
            check_for_well_known_import(trusted_instance_data, func_index, self.callable, expected_sig);
        if matches!(self.well_known_status, WellKnownImport::LinkError) {
            return ImportCallKind::LinkError;
        }
        // TODO(jkummerow): It would be nice to return {kJSFunction} here
        // whenever {well_known_status != kGeneric}, so that the generic wrapper
        // can be used instead of a compiled wrapper; but that requires adding
        // support for calling bound functions to the generic wrapper first.

        if is_js_function_heap_object(self.callable.deref().base) {
            let function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(self.callable);
            let shared = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), isolate);
            if is_class_constructor(shared.kind()) {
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
    pub isolate: Ptr<Isolate>,
    pub context_id: RecorderContextId,
    pub native_module: shared_ptr<NativeModule>,
    pub wire_bytes: Vector<u8>,
    pub enabled: WasmEnabledFeatures,
    pub module: Ptr<WasmModule>,
    pub thrower: Ptr<ErrorThrower>,
    pub untrusted_module_object: DirectHandle<WasmModuleObject>,
    pub trusted_data: DirectHandle<WasmTrustedInstanceData>,
    pub ffi: MaybeDirectHandle<JSReceiver>,
    pub maybe_instance_map: MaybeDirectHandle<Map>,
    pub untagged_globals: DirectHandle<ByteArray>,
    pub tagged_globals: DirectHandle<FixedArray>,
    pub tags_wrappers: DirectHandleVector<WasmTagObject>,
    pub start_function: DirectHandle<JSFunction>,
    pub sanitized_imports: DirectHandleVector<Object, Handle<Object>>,
    pub well_known_imports: vector<WellKnownImport, allocator<WellKnownImport>>,
    /// We pass this {Zone} to the temporary {WasmFullDecoder} we allocate during
    /// each call to {evaluate_constant_expression}, and reset it after each such
    /// call. This has been found to improve performance a bit over allocating a
    /// new {Zone} each time.
    pub init_expr_zone: Zone,
}

impl InstanceBuilder {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.init_expr_zone.destroy();
        self.well_known_imports.destroy();
        self.sanitized_imports.destroy();
        self.tags_wrappers.destroy();
        self.native_module.destroy();
    }

    #[inline]
    pub unsafe fn import_name(&self, ret: Ptr<string>, index: u32) {
        let import = self.module.import_table.index(index as usize);
        let wire_bytes_start = self.wire_bytes.data().cast::<i8>();
        rt::object!(oss = ostringstream::construct());
        print_str(print_str(oss.cast(), c"Import #".p()).shl_u32(index), c" \"".p());
        oss.cast::<ostream>()
            .write(wire_bytes_start.offset(import.module_name.offset() as isize), import.module_name.length() as isize);
        print_str(oss.cast(), c"\" \"".p());
        oss.cast::<ostream>()
            .write(wire_bytes_start.offset(import.field_name.offset() as isize), import.field_name.length() as isize);
        print_str(oss.cast(), c"\"".p());
        oss.str(ret);
    }

    #[inline]
    pub unsafe fn import_name_with_module_name(&self, ret: Ptr<string>, index: u32, module_name: DirectHandle<String>) {
        rt::object!(oss = ostringstream::construct());
        print_str(
            print_str(
                print_str(print_str(oss.cast(), c"Import #".p()).shl_u32(index), c" \"".p()),
                rt::scoped(module_name.to_c_string(Ptr::null())).0.get(),
            ),
            c"\"".p(),
        );
        oss.str(ret);
    }
}

impl rt::Destroy for InstanceBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstanceBuilder) { InstanceBuilder::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteOutPGOTask {
    pub base: Task,
    pub native_module: weak_ptr<NativeModule>,
}

rt::derives!(WriteOutPGOTask, base: Task);

impl WriteOutPGOTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<WriteOutPGOTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WRITE_OUT_PGO_TASK_VTABLE));
        self.native_module.destroy();
        Task::destroy(self);
    }

    #[inline]
    pub unsafe fn new(mut native_module: weak_ptr<NativeModule>) -> Self {
        let _native_module = rt::guard(native_module.p());
        let mut this = Self { base: Task::new(), native_module: weak_ptr::new_move(native_module.p()) };
        this.vptr = Ptr::new(rt::table!(WRITE_OUT_PGO_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::scoped!(shared_ptr<NativeModule>, native_module = self.native_module.lock());
        if !native_module.to_bool() {
            return;
        }
        dump_profile_to_file(native_module.module(), native_module.wire_bytes(), native_module.tiering_budget_array());
        Self::schedule(weak_ptr::new_copy(self.native_module));
    }

    #[inline]
    pub unsafe fn schedule(mut native_module: weak_ptr<NativeModule>) {
        let _native_module = rt::guard(native_module.p());
        // Write out PGO info every 10 seconds.
        V8::get_current_platform().post_delayed_task_on_worker_thread(
            TaskPriority::UserVisible,
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_2::<Self, _, _>(native_module.p())).0,
            )),
            10.0,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_656_VALUE.p() }),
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
    type_info: ptr::null(),
    slots: WriteOutPGOTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
    },
},));

rt::forward!(WriteOutPGOTask as NewWithNativeModule<weak_ptr<NativeModule>>: new(native_module: weak_ptr<NativeModule>) -> Self = Self::new);

pub unsafe fn instantiate_to_instance_object(
    isolate: Ptr<Isolate>,
    thrower: Ptr<ErrorThrower>,
    module_object: DirectHandle<WasmModuleObject>,
    imports: MaybeDirectHandle<JSReceiver>,
    maybe_instance_map: MaybeDirectHandle<Map>,
) -> MaybeDirectHandle<WasmInstanceObject> {
    let context_id = isolate.get_or_register_recorder_context_id(DirectHandle::from_handle(isolate.native_context()));
    rt::object!(
        builder = InstanceBuilder::construct(isolate, context_id, thrower, module_object, imports, maybe_instance_map)
    );
    let instance_object = builder.build();
    if !instance_object.is_null() {
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = module_object.native_module());
        if V8_FLAGS.wasm_pgo_to_file.to_value()
            && native_module.arrow_mut().should_pgo_data_be_written()
            && native_module.arrow_mut().module().num_declared_functions > 0
        {
            WriteOutPGOTask::schedule(weak_ptr::from_shared_ptr(rt::scoped(native_module.as_shared_ptr_move()).0));
        }
        if builder.execute_start_function() {
            return instance_object;
        }
    }
    rt::dcheck!(isolate.has_exception() || thrower.error());
    MaybeDirectHandle::new()
}

impl InstanceBuilder {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        context_id: RecorderContextId,
        thrower: Ptr<ErrorThrower>,
        module_object: DirectHandle<WasmModuleObject>,
        ffi: MaybeDirectHandle<JSReceiver>,
        maybe_instance_map: MaybeDirectHandle<Map>,
    ) {
        self.m().isolate = isolate;
        self.m().context_id = context_id;
        self.m().native_module = { Ptr::to(&mut rt::scoped(module_object.native_module()).0).as_shared_ptr_move() };
        self.m().wire_bytes = self.native_module.wire_bytes();
        self.m().enabled = self.native_module.enabled_features();
        self.m().module = self.native_module.module();
        self.m().thrower = thrower;
        self.m().untrusted_module_object = module_object;
        self.m().trusted_data = <DirectHandle<WasmTrustedInstanceData>>::new();
        self.m().ffi = ffi;
        self.m().maybe_instance_map = maybe_instance_map;
        self.m().untagged_globals = <DirectHandle<ByteArray>>::new();
        self.m().tagged_globals = <DirectHandle<FixedArray>>::new();
        self.m().tags_wrappers = <DirectHandleVector<WasmTagObject>>::new(isolate);
        self.m().start_function = <DirectHandle<JSFunction>>::new();
        self.m().sanitized_imports = DirectHandleVector::<Object, Handle<Object>>::new(isolate);
        self.m().well_known_imports = vector::<WellKnownImport, allocator<WellKnownImport>>::new();
        self.init_expr_zone.construct(self.isolate.allocator(), c"constant expression zone".p());
        self.sanitized_imports.reserve(self.module.import_table.size());
        self.well_known_imports.reserve(self.module.num_imported_functions as usize);
    }

    /// Build an instance, in all of its glory.
    pub unsafe fn build(&self) -> MaybeDirectHandle<WasmInstanceObject> {
        // Will check whether {ffi} is available.
        self.sanitize_imports();
        if self.thrower.error() {
            return MaybeDirectHandle::new();
        }
        // From here on, we expect the build pipeline to run without exiting to JS.
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(self.isolate));
        // Remember the start of instantiation, if we have a high resolution timer.
        let mut start = TimeTicks::new();
        if TimeTicks::is_high_resolution() {
            start = TimeTicks::now();
        }
        // Phase 1: uses a {TrustedPointerPublishingScope} to make the new,
        // partially-initialized instance inaccessible in case of failure.
        if self.build_phase1(no_js).is_nothing() {
            return MaybeDirectHandle::new();
        }
        // Phase 2: assumes that the new instance is already sufficiently
        // consistently initialized to be exposed to user code.
        if self.build_phase2().is_nothing() {
            return MaybeDirectHandle::new();
        }
        let mut module_instantiated = WasmModuleInstantiated {
            async_: false,
            success: true,
            imported_function_count: self.module.num_imported_functions as usize,
            wall_clock_duration_in_us: -1,
        };
        if !start.is_null() {
            let duration = TimeTicks::now().sub(start);
            module_instantiated.wall_clock_duration_in_us = duration.in_microseconds();
            self.isolate.counters().wasm_instantiate_wasm_module_time().add_timed_sample(duration);
        }
        self.isolate.metrics_recorder().delay_main_thread_event(module_instantiated.p(), self.context_id);
        // Publish any delayed counter updates.
        self.native_module.counter_updates().publish(self.isolate);
        get_wasm_import_wrapper_cache().publish_counter_updates(self.isolate);
        get_wasm_stack_entry_wrapper_cache().publish_counter_updates(self.isolate);
        MaybeDirectHandle::from_direct_handle(
            direct_handle_tagged::<WasmInstanceObject, _, Handle_2<WasmInstanceObject>>(
                self.trusted_data.instance_object(),
                self.isolate,
            ),
        )
    }

    /// Creation of a Wasm instance with {Build()} is split into several phases:
    ///
    /// First phase: initializes (trusted) objects, so if it fails halfway
    /// through (when validation errors are encountered), it must not leave
    /// pointers to half-initialized objects elsewhere in memory (e.g. it
    /// must not register the instance in "uses" lists, nor write active
    /// element segments into imported tables).
    pub unsafe fn build_phase1(&self, no_js: Ptr<DisallowJavascriptExecution>) -> Maybe<bool> {
        // Any trusted pointers created here will be zapped unless instantiation
        // successfully runs to completion, to prevent trusted objects that violate
        // their own internal invariants because they're only partially-initialized
        // from becoming accessible to untrusted code.
        // We assume failure for now, and will update to success later.
        rt::object!(publish_trusted_objects = TrustedPointerPublishingScope::construct(self.isolate, no_js));
        publish_trusted_objects.mark_failure();
        // --------------------------------------------------------------------------
        // Create the WebAssembly.Instance object.
        // --------------------------------------------------------------------------
        if FlagValues::TRACE_WASM_INSTANCES.to_value() {
            printf(c"New module instantiation for %p\n".p(), rt::va!(self.native_module.get()));
        }
        self.m().trusted_data = WasmTrustedInstanceData::make(
            self.isolate,
            self.untrusted_module_object,
            shared_ptr::new_copy(self.native_module),
            self.maybe_instance_map,
        );
        // --------------------------------------------------------------------------
        // Set up the memory buffers and memory objects and attach them to the
        // instance.
        // --------------------------------------------------------------------------
        let memory_objects = <DirectHandle<FixedArray>>::with_object(self.trusted_data.memory_objects(), self.isolate);
        // First process all imported memories, then allocate non-imported ones.
        if !self.process_imported_memories(memory_objects) {
            return Maybe::<bool>::new_bool();
        }
        const { assert!(V8_MAX_WASM_MEMORIES <= MAX_UINT32 as usize) };
        let num_memories = self.module.memories.size() as u32;
        for memory_index in 0..num_memories {
            if !is_undefined_object(memory_objects.get(memory_index)) {
                continue;
            }
            let mut memory_object = <DirectHandle<WasmMemoryObject>>::new();
            if self.allocate_memory(memory_index).to_handle(memory_object.p()) {
                memory_objects.set_value(
                    memory_index,
                    TaggedObject::from_tagged_impl(memory_object.deref().base.base),
                    DEFAULT_MODE,
                );
            } else {
                rt::dcheck!(self.isolate.has_exception() || self.thrower.error());
                return Maybe::<bool>::new_bool();
            }
        }
        // --------------------------------------------------------------------------
        // Set up the globals for the new instance.
        // --------------------------------------------------------------------------
        let untagged_globals_buffer_size = self.module.untagged_globals_buffer_size;
        if untagged_globals_buffer_size > 0 {
            self.m().untagged_globals = <DirectHandle<ByteArray>>::from_handle(self.isolate.factory().new_byte_array(
                untagged_globals_buffer_size,
                AllocationType::Old,
                AllocationAlignment::TaggedAligned,
            ));
            fill_u8(self.untagged_globals.begin(), self.untagged_globals.end(), Ptr::to(&mut 0));
            self.trusted_data
                .set_untagged_globals_buffer(self.untagged_globals.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        let tagged_globals_buffer_size = self.module.tagged_globals_buffer_size;
        if tagged_globals_buffer_size > 0 {
            self.m().tagged_globals = <DirectHandle<FixedArray>>::from_handle(self.isolate.factory().new_fixed_array(
                tagged_globals_buffer_size,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            self.trusted_data
                .set_tagged_globals_buffer(self.tagged_globals.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        // --------------------------------------------------------------------------
        // Set up the array of references to imported globals' array buffers.
        // --------------------------------------------------------------------------
        if self.module.num_imported_mutable_globals > 0 {
            // TODO(binji): This allocates one slot for each mutable global, which is
            // more than required if multiple globals are imported from the same
            // module.
            let buffers_array = <DirectHandle<FixedArray>>::from_handle(self.isolate.factory().new_fixed_array(
                self.module.num_imported_mutable_globals,
                AllocationType::Old,
                AllocationHint::new(),
            ));
            self.trusted_data
                .set_imported_mutable_globals_buffers(buffers_array.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        // --------------------------------------------------------------------------
        // Set up the tag table used for exception tag checks.
        // --------------------------------------------------------------------------
        let tags_count = self.module.tags.size() as i32;
        if tags_count > 0 {
            let tag_table = <DirectHandle<TrustedFixedArray>>::from_handle(
                self.isolate.factory().new_trusted_fixed_array(tags_count as u32, AllocationType::Trusted),
            );
            self.trusted_data.set_tags_table(tag_table.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            self.tags_wrappers.resize(tags_count as usize);
        }
        // --------------------------------------------------------------------------
        // Set up table storage space, and initialize it for non-imported tables.
        // --------------------------------------------------------------------------
        let table_count = self.module.tables.size() as u32;
        if table_count > 0 {
            let tables = <DirectHandle<FixedArray>>::from_handle(self.isolate.factory().new_fixed_array(
                table_count,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            let dispatch_tables = <DirectHandle<ProtectedFixedArray>>::from_handle(
                self.isolate.factory().new_protected_fixed_array(table_count),
            );
            self.trusted_data.set_tables(tables.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            self.trusted_data.set_dispatch_tables(dispatch_tables.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            for i in self.module.num_imported_tables..table_count {
                let table = self.module.tables.index(i as usize);
                let canonical_type = self.module.canonical_type(table.type_);
                // Initialize tables with null for now. We will initialize non-defaultable
                // tables later, in {set_table_initial_values}.
                let mut dispatch_table = <DirectHandle<WasmDispatchTable>>::new();
                let table_obj = WasmTableObject::make(
                    self.isolate,
                    self.trusted_data,
                    table.type_,
                    canonical_type,
                    table.initial_size,
                    table.has_maximum_size,
                    table.maximum_size,
                    DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(
                        if table.type_.use_wasm_null() {
                            <DirectHandle<HeapObject>>::from_handle_wasm_null(self.isolate.factory().wasm_null())
                        } else {
                            <DirectHandle<HeapObject>>::from_handle_null(self.isolate.factory().null_value())
                        },
                    ),
                    table.address_type,
                    dispatch_table.p(),
                    MaybeDirectHandle::new(),
                );
                tables.set_value(i, TaggedObject::from_tagged_impl(table_obj.deref().base.base), DEFAULT_MODE);
                dispatch_tables.set_value(i, TaggedUnion::from_tagged(dispatch_table.deref()), DEFAULT_MODE);
                if i == 0 {
                    self.trusted_data
                        .set_dispatch_table0(dispatch_table.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                }
            }
        }
        // --------------------------------------------------------------------------
        // Process the imports for the module.
        // --------------------------------------------------------------------------
        if !self.module.import_table.empty() {
            if !self.process_imports() {
                return Maybe::<bool>::new_bool();
            }
        }
        // --------------------------------------------------------------------------
        // Create maps for managed objects (GC proposal).
        // Must happen before {init_globals} because globals can refer to these maps.
        // --------------------------------------------------------------------------
        if !self.module.isorecursive_canonical_type_ids.empty() {
            // Make sure all canonical indices have been set.
            rt::dcheck!(self.module.max_canonical_type_index().base.valid());
            TypeCanonicalizer::prepare_for_canonical_type_id(
                self.isolate,
                self.module.max_canonical_type_index(),
                SharedFlag::from_copy(self.module.has_shared_part),
            );
        }
        let managed_object_maps = <DirectHandle<FixedArray>>::from_handle(self.isolate.factory().new_fixed_array(
            self.module.types.size() as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut index: u32 = 0;
        while (index as usize) < self.module.types.size() {
            create_map_for_type(
                self.isolate,
                self.module,
                ModuleTypeIndex { base: TypeIndex { index } },
                managed_object_maps,
            );
            index = index.wrapping_add(1);
        }
        self.trusted_data.set_managed_object_maps(managed_object_maps.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // --------------------------------------------------------------------------
        // Allocate the array that will hold type feedback vectors.
        // --------------------------------------------------------------------------
        if V8_FLAGS.wasm_inlining.to_value() {
            let num_functions = self.module.num_declared_functions as i32;
            // Zero-fill the array so we can do a quick Smi-check to test if a given
            // slot was initialized.
            let vectors = self
                .isolate
                .factory()
                .new_fixed_array_with_zeroes::<Isolate>(num_functions as u32, AllocationType::Old);
            self.trusted_data.set_feedback_vectors(vectors.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        // --------------------------------------------------------------------------
        // Process the initialization for the module's globals.
        // --------------------------------------------------------------------------
        self.init_globals();
        if self.thrower.error() {
            return Maybe::<bool>::new_bool();
        }
        // --------------------------------------------------------------------------
        // Initialize non-defaultable tables.
        // --------------------------------------------------------------------------
        self.set_table_initial_values();
        if self.thrower.error() {
            return Maybe::<bool>::new_bool();
        }
        // --------------------------------------------------------------------------
        // Initialize the tags table.
        // --------------------------------------------------------------------------
        if tags_count > 0 {
            self.initialize_tags();
        }
        // --------------------------------------------------------------------------
        // Set up uninitialized element segments.
        // --------------------------------------------------------------------------
        if !self.module.elem_segments.empty() {
            let elements = <DirectHandle<FixedArray>>::from_handle(self.isolate.factory().new_fixed_array(
                self.module.elem_segments.size() as u32,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            let mut i: u32 = 0;
            while (i as usize) < self.module.elem_segments.size() {
                // Initialize declarative segments as empty. The rest remain
                // uninitialized.
                let is_declarative = matches!(
                    self.module.elem_segments.index(i as usize).status,
                    WasmElemSegmentStatus::StatusDeclarative
                );
                elements.set_value(
                    i,
                    if is_declarative {
                        cast::<Object, FixedArray, _, TaggedObject>(self.isolate.factory().empty_fixed_array().deref())
                    } else {
                        TaggedObject::from_tagged_impl(self.isolate.factory().undefined_value().deref().base.base)
                    },
                    DEFAULT_MODE,
                );
                i = i.wrapping_add(1);
            }
            self.trusted_data.set_element_segments(elements.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        // --------------------------------------------------------------------------
        // Create a wrapper for the start function.
        // --------------------------------------------------------------------------
        if self.module.start_function_index >= 0 {
            let start_index = self.module.start_function_index;
            let function = self.module.functions.index(start_index as usize);
            // DCHECK(start_function.is_null());
            if function.imported {
                let entry = ImportedFunctionEntry::new(self.trusted_data, self.module.start_function_index);
                let callable = entry.maybe_callable();
                if is_js_function(callable) {
                    // If the start function was imported and calls into Blink, we have
                    // to pretend that the V8 API was used to enter its correct context.
                    // In order to simplify entering the context in {execute_start_function}
                    // below, we just record the callable as the start function.
                    self.m().start_function = direct_handle_tagged::<JSFunction, _, Handle_2<JSFunction>>(
                        cast::<JSFunction, Object, _, Tagged<JSFunction>>(callable),
                        self.isolate,
                    );
                }
            }
            if self.start_function.is_null() {
                // TODO(clemensb): Don't generate an exported function for the start
                // function. Use CWasmEntry instead.
                let func_ref = WasmTrustedInstanceData::get_or_create_func_ref(
                    self.isolate,
                    self.trusted_data,
                    start_index,
                    PrecreateExternal::PrecreateExternal,
                );
                let internal = <DirectHandle<WasmInternalFunction>>::with_object(
                    func_ref.internal(IsolateForSandbox::from_isolate(self.isolate)),
                    self.isolate,
                );
                self.m().start_function = WasmInternalFunction::get_or_create_external(internal);
            }
        }
        rt::dcheck!(!self.isolate.has_exception());
        if FlagValues::TRACE_WASM_INSTANCES.to_value() {
            printf(c"Successfully built instance for module %p\n".p(), rt::va!(self.native_module.get()));
        }
        // Skip this event because not (yet) supported by Chromium.

        // v8::metrics::WasmInterpreterJitStatus jit_status;
        // jit_status.jitless = v8_flags.wasm_jitless;
        // isolate->metrics_recorder()->delay_main_thread_event(jit_status,
        // context_id);
        publish_trusted_objects.mark_success();
        self.build_phase1_infallible();
        just(true)
    }

    /// The last part of the first phase finalizes initialization of trusted
    /// objects and creates pointers from elsewhere to them. This sub-phase
    /// can never fail, but should still happen under the lifetime of the
    /// TrustedPointerPublishingScope.
    /// When reaching the end of this phase, all created objects (for the
    /// instance, tables, globals, etc) must be in fully initialized and
    /// self-consistent state, ready to execute user code (such as the "start"
    /// function, or fallible user-provided initializers).
    pub unsafe fn build_phase1_infallible(&self) {
        // --------------------------------------------------------------------------
        // Register with memories.
        // --------------------------------------------------------------------------
        let num_memories = self.module.memories.size();
        let memory_objects = <DirectHandle<FixedArray>>::with_object(self.trusted_data.memory_objects(), self.isolate);
        let mut i: u32 = 0;
        while (i as usize) < num_memories {
            let memory = <DirectHandle<WasmMemoryObject>>::with_object(
                cast::<WasmMemoryObject, Object, _, Tagged<WasmMemoryObject>>(memory_objects.get(i)),
                self.isolate,
            );
            WasmMemoryObject::use_in_instance(self.isolate, memory, self.trusted_data, i);
            i = i.wrapping_add(1);
        }
        // --------------------------------------------------------------------------
        // Register with tables.
        // --------------------------------------------------------------------------
        let num_tables = self.module.tables.size();
        let mut i: u32 = 0;
        while (i as usize) < num_tables {
            'next: {
                let mut dispatch_table = <Tagged<WasmDispatchTable>>::new();
                if !try_cast_tagged::<WasmDispatchTable, _, _, _, CastTraitsWasmDispatchTable, _>(
                    self.trusted_data.dispatch_table(i),
                    dispatch_table.p(),
                ) {
                    // Not a function table.
                    break 'next;
                }
                let dispatch_table_handle =
                    <DirectHandle<WasmDispatchTable>>::with_object(dispatch_table, self.isolate);
                WasmDispatchTable::add_use(self.isolate, dispatch_table_handle, self.trusted_data, i as i32);
            }
            i = i.wrapping_add(1);
        }
        // --------------------------------------------------------------------------
        // Insert the new instance into the script's weak list of instances. This
        // list is used for breakpoints affecting all instances belonging to the
        // script.
        // --------------------------------------------------------------------------
        // DCHECK_EQ(untrusted_module_object->script()->type(), Script::Type::Wasm);
        let mut weak_instance_list = <DirectHandle<WeakArrayList>>::with_object(
            self.untrusted_module_object.script().wasm_weak_instance_list(),
            self.isolate,
        );
        let instance_object =
            <DirectHandle<WasmInstanceObject>>::with_object(self.trusted_data.instance_object(), self.isolate);
        weak_instance_list = WeakArrayList::append(
            self.isolate,
            weak_instance_list,
            MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_wasm_instance_object(instance_object)),
            AllocationType::Young,
        );
        self.untrusted_module_object
            .script()
            .set_wasm_weak_instance_list(weak_instance_list.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// Second phase: runs module-provided initializers and as such can fail,
    /// but may assume that just-created objects have been initialized to a
    /// consistent state, and *must* assume that these objects are already
    /// reachable from elsewhere (so must no longer be made inaccessible on
    /// failure).
    pub unsafe fn build_phase2(&self) -> Maybe<bool> {
        // --------------------------------------------------------------------------
        // Set up the exports object for the new instance.
        // --------------------------------------------------------------------------
        self.process_exports();
        if self.thrower.error() {
            return Maybe::<bool>::new_bool();
        }
        // --------------------------------------------------------------------------
        // Load element segments into tables.
        // --------------------------------------------------------------------------
        if self.module.tables.size() > 0 {
            self.load_table_segments();
            if self.thrower.error() {
                return Maybe::<bool>::new_bool();
            }
        }
        // --------------------------------------------------------------------------
        // Initialize the memory by loading data segments.
        // --------------------------------------------------------------------------
        if !self.module.data_segments.empty() {
            self.load_data_segments();
            if self.thrower.error() {
                return Maybe::<bool>::new_bool();
            }
        }
        just(true)
    }

    /// Run the start function, if any.
    pub unsafe fn execute_start_function(&self) -> bool {
        if self.start_function.is_null() {
            // No start function.
            return true;
        }
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        // In case the start function calls out to Blink, we have to make sure that
        // the correct "entered context" is available. This is the equivalent of
        // v8::Context::enter() and must happen in addition to the function call
        // sequence doing the compiled version of "isolate->set_context(...)".
        let hsi = self.isolate.handle_scope_implementer();
        hsi.enter_context(self.start_function.native_context());
        // Call the JS function.
        let undefined =
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(self.isolate.factory().undefined_value());
        let retval = MaybeDirectHandle::from_maybe_handle(Execution::call(
            self.isolate,
            DirectHandle::from_direct_handle_js_function(self.start_function),
            undefined,
            Vector::new(),
        ));
        hsi.leave_context();
        // {start_function} has to be called only once.
        self.m().start_function = <DirectHandle<JSFunction>>::new();
        if retval.is_null() {
            rt::dcheck!(self.isolate.has_exception());
            return false;
        }
        true
    }

    /// Look up an import value in the {ffi} object.
    pub unsafe fn lookup_import(
        &self,
        index: u32,
        module_name: DirectHandle<String>,
        import_name: DirectHandle<String>,
    ) -> MaybeDirectHandle<Object> {
        // The caller checked that the ffi object is present; and we checked in
        // the JS-API layer that the ffi object, if present, is a JSObject.
        // DCHECK(!ffi.is_null());
        // Look up the module first.
        let mut module = DirectHandle::<Object, Handle<Object>>::new();
        let mut module_recv = <DirectHandle<JSReceiver>>::new();
        if !Object::get_property_or_element(
            self.isolate,
            DirectHandle::from_direct_handle_js_receiver(self.ffi.to_handle_checked()),
            DirectHandle::from_direct_handle(module_name),
        )
        .to_handle_direct_handle_direct_handle_ptr(module.p())
            || !try_cast_direct_handle::<
                _,
                _,
                _,
                _,
                TaggedObject,
                CastTraitsImpl<JSReceiver>,
                CastTraitsJSReceiver,
                CastTraitsJSReceiver,
                (),
                _,
                _,
            >(module, module_recv.p())
        {
            let error: Ptr<i8> =
                if module.is_null() { c"module not found".p() } else { c"module is not an object or function".p() };
            {
                rt::temp!(t, string);
                self.thrower.type_error(
                    c"%s: %s".p(),
                    rt::va!(
                        ({
                            self.import_name_with_module_name(t.p(), index, module_name);
                            t.live()
                        })
                        .c_str(),
                        error
                    ),
                );
            }
            return MaybeDirectHandle::new();
        }
        let value = MaybeDirectHandle::from_maybe_handle(Object::get_property_or_element(
            self.isolate,
            DirectHandle::from_direct_handle_js_receiver(module_recv),
            DirectHandle::from_direct_handle(import_name),
        ));
        if value.is_null() {
            {
                rt::temp!(t, string);
                self.thrower.link_error(
                    c"%s: import not found".p(),
                    rt::va!(
                        ({
                            self.import_name(t.p(), index);
                            t.live()
                        })
                        .c_str()
                    ),
                );
            }
            return MaybeDirectHandle::new();
        }
        value
    }
}

pub unsafe fn maybe_mark_error(
    value: variant_3<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate>,
    thrower: Ptr<ErrorThrower>,
) -> bool {
    if is_error(value) {
        thrower.runtime_error(c"%s".p(), rt::va!(MessageFormatter::template_string(to_error(value))));
        return true;
    }
    false
}

impl InstanceBuilder {
    /// Load data segments into the memory.
    pub unsafe fn load_data_segments(&self) {
        for segment in rt::each(self.module.data_segments.begin().__i, self.module.data_segments.end().__i) {
            let size = segment.source.length();
            // Passive segments are not copied during instantiation.
            if !segment.active {
                continue;
            }
            let dst_memory = self.module.memories.index(segment.memory_index as usize);
            let result = evaluate_constant_expression(
                self.init_expr_zone.p(),
                segment.dest_addr,
                (if dst_memory.is_memory64() { WASM_I64 } else { WASM_I32 }).to_value_type(),
                self.module,
                self.isolate,
                self.trusted_data,
            );
            if maybe_mark_error(result, self.thrower) {
                return;
            }
            let dest_offset: usize = if dst_memory.is_memory64() {
                let dest_offset_64 = to_value(result).to_u64();
                // Clamp to {std::numeric_limits<size_t>::max()}, which is always an
                // invalid offset, so we always fail the bounds check below.
                rt::dcheck!(usize::MAX > dst_memory.max_memory_size);
                dest_offset_64.min(usize::MAX)
            } else {
                to_value(result).to_u32() as usize
            };
            let memory_size = self.trusted_data.memory_size(segment.memory_index);
            if !is_in_bounds_usize(dest_offset, size as usize, memory_size) {
                let segment_index = rt::ptr_diff(segment, self.module.data_segments.data()) as usize;
                self.thrower.runtime_error(
                    c"data segment %zu is out of bounds (offset %zu, length %u, memory size %zu)".p(),
                    rt::va!(segment_index, dest_offset, size, memory_size),
                );
                return;
            }
            let memory_base = self.trusted_data.memory_base(segment.memory_index);
            rt::memcpy(
                memory_base.add(dest_offset).cast::<rt::c_void>(),
                self.wire_bytes.begin().offset(segment.source.offset() as isize).cast::<rt::c_void>(),
                size as usize,
            );
        }
    }

    pub unsafe fn write_global_value(&self, global: Ptr<WasmGlobal>, value: Ptr<WasmValue>) {
        if FlagValues::TRACE_WASM_INSTANCES.to_value() {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            printf(
                c"init [globals_start=%p + %u] = %s, type = %s\n".p(),
                rt::va!(
                    Ptr::new(if global.type_.is_ref() {
                        HeapObject::address(&self.tagged_globals)
                    } else {
                        HeapObject::address(&self.untagged_globals)
                    } as *mut u8),
                    *global.index_in_buffer(),
                    ({
                        value.to_string(t.p());
                        t.live()
                    })
                    .c_str(),
                    ({
                        global.type_.name(t_2.p());
                        t_2.live()
                    })
                    .c_str()
                ),
            );
        }
        rt::dcheck!(if global.mutability {
            value.type_().eq(self.module.canonical_type(global.type_))
        } else {
            is_subtype_of(value.type_(), self.module.canonical_type(global.type_))
        });
        if global.type_.is_numeric() {
            value.copy_to(self.get_raw_untagged_global_ptr(global));
        } else {
            self.tagged_globals.set_value(*global.index_in_buffer(), value.to_ref().deref_object(), DEFAULT_MODE);
        }
    }
}

/// Returns the name, Builtin ID, and "length" (in the JSFunction sense, i.e.
/// number of parameters) for the function representing the given import.
pub unsafe fn name_builtin_length(wki: WellKnownImport) -> tuple<Ptr<i8>, Builtin, i32> {
    match wki {
        WellKnownImport::ConfigureAllPrototypes => make_tuple_builtin::<13>(
            Ptr::new(rt::literal(b"configureAll\0")),
            builtin::WebAssemblyConfigureAllPrototypes,
            4,
        ),
        WellKnownImport::StringCast => {
            make_tuple_builtin::<5>(Ptr::new(rt::literal(b"cast\0")), builtin::WebAssemblyStringCast, 1)
        }
        WellKnownImport::StringCastShared => {
            make_tuple_builtin::<5>(Ptr::new(rt::literal(b"cast\0")), builtin::WebAssemblyStringCast, 1)
        }
        WellKnownImport::StringCharCodeAt => {
            make_tuple_builtin::<11>(Ptr::new(rt::literal(b"charCodeAt\0")), builtin::WebAssemblyStringCharCodeAt, 2)
        }
        WellKnownImport::StringCharCodeAtShared => {
            make_tuple_builtin::<11>(Ptr::new(rt::literal(b"charCodeAt\0")), builtin::WebAssemblyStringCharCodeAt, 2)
        }
        WellKnownImport::StringCodePointAt => {
            make_tuple_builtin::<12>(Ptr::new(rt::literal(b"codePointAt\0")), builtin::WebAssemblyStringCodePointAt, 2)
        }
        WellKnownImport::StringCodePointAtShared => {
            make_tuple_builtin::<12>(Ptr::new(rt::literal(b"codePointAt\0")), builtin::WebAssemblyStringCodePointAt, 2)
        }
        WellKnownImport::StringCompare => {
            make_tuple_builtin::<8>(Ptr::new(rt::literal(b"compare\0")), builtin::WebAssemblyStringCompare, 2)
        }
        WellKnownImport::StringCompareShared => {
            make_tuple_builtin::<8>(Ptr::new(rt::literal(b"compare\0")), builtin::WebAssemblyStringCompare, 2)
        }
        WellKnownImport::StringConcat => {
            make_tuple_builtin::<7>(Ptr::new(rt::literal(b"concat\0")), builtin::WebAssemblyStringConcat, 2)
        }
        WellKnownImport::StringConcatShared => {
            make_tuple_builtin::<7>(Ptr::new(rt::literal(b"concat\0")), builtin::WebAssemblyStringConcat, 2)
        }
        WellKnownImport::StringEquals => {
            make_tuple_builtin::<7>(Ptr::new(rt::literal(b"equals\0")), builtin::WebAssemblyStringEquals, 2)
        }
        WellKnownImport::StringEqualsShared => {
            make_tuple_builtin::<7>(Ptr::new(rt::literal(b"equals\0")), builtin::WebAssemblyStringEquals, 2)
        }
        WellKnownImport::StringFromCharCode => make_tuple_builtin::<13>(
            Ptr::new(rt::literal(b"fromCharCode\0")),
            builtin::WebAssemblyStringFromCharCode,
            1,
        ),
        WellKnownImport::StringFromCharCodeShared => make_tuple_builtin::<13>(
            Ptr::new(rt::literal(b"fromCharCode\0")),
            builtin::WebAssemblyStringFromCharCodeShared,
            1,
        ),
        WellKnownImport::StringFromCodePoint => make_tuple_builtin::<14>(
            Ptr::new(rt::literal(b"fromCodePoint\0")),
            builtin::WebAssemblyStringFromCodePoint,
            1,
        ),
        WellKnownImport::StringFromCodePointShared => make_tuple_builtin::<14>(
            Ptr::new(rt::literal(b"fromCodePoint\0")),
            builtin::WebAssemblyStringFromCodePointShared,
            1,
        ),
        WellKnownImport::StringFromUtf8Array => make_tuple_builtin::<26>(
            Ptr::new(rt::literal(b"decodeStringFromUTF8Array\0")),
            builtin::WebAssemblyStringFromUtf8Array,
            3,
        ),
        WellKnownImport::StringFromUtf8ArrayShared => make_tuple_builtin::<26>(
            Ptr::new(rt::literal(b"decodeStringFromUTF8Array\0")),
            builtin::WebAssemblyStringFromUtf8ArrayShared,
            3,
        ),
        WellKnownImport::StringFromWtf16Array => make_tuple_builtin::<18>(
            Ptr::new(rt::literal(b"fromCharCodeArray\0")),
            builtin::WebAssemblyStringFromWtf16Array,
            3,
        ),
        WellKnownImport::StringFromWtf16ArrayShared => make_tuple_builtin::<18>(
            Ptr::new(rt::literal(b"fromCharCodeArray\0")),
            builtin::WebAssemblyStringFromWtf16ArrayShared,
            3,
        ),
        WellKnownImport::StringIntoUtf8Array => make_tuple_builtin::<26>(
            Ptr::new(rt::literal(b"encodeStringIntoUTF8Array\0")),
            builtin::WebAssemblyStringIntoUtf8Array,
            3,
        ),
        WellKnownImport::StringIntoUtf8ArrayShared => make_tuple_builtin::<26>(
            Ptr::new(rt::literal(b"encodeStringIntoUTF8Array\0")),
            builtin::WebAssemblyStringIntoUtf8ArrayShared,
            3,
        ),
        WellKnownImport::StringLength => {
            make_tuple_builtin::<7>(Ptr::new(rt::literal(b"length\0")), builtin::WebAssemblyStringLength, 1)
        }
        WellKnownImport::StringLengthShared => {
            make_tuple_builtin::<7>(Ptr::new(rt::literal(b"length\0")), builtin::WebAssemblyStringLength, 1)
        }
        WellKnownImport::StringMeasureUtf8 => make_tuple_builtin::<20>(
            Ptr::new(rt::literal(b"measureStringAsUTF8\0")),
            builtin::WebAssemblyStringMeasureUtf8,
            1,
        ),
        WellKnownImport::StringMeasureUtf8Shared => make_tuple_builtin::<20>(
            Ptr::new(rt::literal(b"measureStringAsUTF8\0")),
            builtin::WebAssemblyStringMeasureUtf8,
            1,
        ),
        WellKnownImport::StringSubstring => {
            make_tuple_builtin::<10>(Ptr::new(rt::literal(b"substring\0")), builtin::WebAssemblyStringSubstring, 3)
        }
        WellKnownImport::StringSubstringShared => {
            make_tuple_builtin::<10>(Ptr::new(rt::literal(b"substring\0")), builtin::WebAssemblyStringSubstring, 3)
        }
        WellKnownImport::StringTest => {
            make_tuple_builtin::<5>(Ptr::new(rt::literal(b"test\0")), builtin::WebAssemblyStringTest, 1)
        }
        WellKnownImport::StringTestShared => {
            make_tuple_builtin::<5>(Ptr::new(rt::literal(b"test\0")), builtin::WebAssemblyStringTest, 1)
        }
        WellKnownImport::StringToUtf8Array => make_tuple_builtin::<24>(
            Ptr::new(rt::literal(b"encodeStringToUTF8Array\0")),
            builtin::WebAssemblyStringToUtf8Array,
            1,
        ),
        WellKnownImport::StringToUtf8ArrayShared => make_tuple_builtin::<24>(
            Ptr::new(rt::literal(b"encodeStringToUTF8Array\0")),
            builtin::WebAssemblyStringToUtf8ArrayShared,
            1,
        ),
        WellKnownImport::StringToWtf16Array => make_tuple_builtin::<18>(
            Ptr::new(rt::literal(b"intoCharCodeArray\0")),
            builtin::WebAssemblyStringToWtf16Array,
            3,
        ),
        WellKnownImport::StringToWtf16ArrayShared => make_tuple_builtin::<18>(
            Ptr::new(rt::literal(b"intoCharCodeArray\0")),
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
    isolate: Ptr<Isolate>,
    wki: WellKnownImport,
) -> DirectHandle<JSFunction> {
    let (name, builtin, length) = name_builtin_length(wki).parts();
    let factory = isolate.factory();
    let context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
    let map = <DirectHandle<Map>>::from_handle(isolate.function_without_prototype_map());
    let name_str = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::from_value(name)));
    let info = <DirectHandle<SharedFunctionInfo>>::from_handle(factory.new_shared_function_info_for_builtin(
        MaybeDirectHandle::from_direct_handle(name_str),
        builtin,
        length,
        ADAPT,
        FunctionKind::NormalFunction,
    ));
    info.set_native(true);
    info.set_language_mode(LanguageMode::Strict);
    let fun: DirectHandle<JSFunction> = {
        rt::local!(
            t_2 = JSFunctionBuilder::construct(isolate, info, DirectHandle::from_direct_handle_native_context(context))
        );
        <DirectHandle<JSFunction>>::from_handle(t_2.set_map(map).build())
    };
    fun
}

impl InstanceBuilder {
    pub unsafe fn sanitize_imports(&self) {
        let well_known_imports = self.module.type_feedback.well_known_imports.p();
        let magic_string_constants = self.native_module.compile_imports().constants_module();
        let has_magic_string_constants =
            self.native_module.compile_imports().contains(CompileTimeImport::StringConstants);
        let import_table = self.module.import_table.p();
        self.sanitized_imports.resize(import_table.size());
        let mut index: u32 = 0;
        while (index as usize) < import_table.size() {
            'next: {
                if !(*self.sanitized_imports.index_mut(index as usize)).is_null() {
                    break 'next;
                }
                let import = import_table.index(index as usize);
                if import.kind == EXTERNAL_GLOBAL
                    && has_magic_string_constants
                    && import.module_name.length() as usize == magic_string_constants.size()
                    && equal_str(
                        magic_string_constants.begin(),
                        magic_string_constants.end(),
                        self.wire_bytes.begin().offset(import.module_name.offset() as isize),
                    )
                {
                    let shared = self.module.globals.index(import.index as usize).type_.is_shared();
                    let value = WasmModuleObject::extract_utf8_string_from_module_bytes(
                        self.isolate,
                        self.wire_bytes,
                        import.field_name,
                        InternalizeString::NoInternalize,
                        shared,
                    );
                    *self.sanitized_imports.index_mut(index as usize).m() = DirectHandle::from_direct_handle(value);
                    break 'next;
                }
                if import.kind == EXTERNAL_FUNCTION || import.kind == EXTERNAL_EXACT_FUNCTION {
                    let wki = well_known_imports.get(import.index as i32);
                    if is_compile_time_import(wki) {
                        let fun = create_function_for_compile_time_import(self.isolate, wki);
                        *self.sanitized_imports.index_mut(index as usize).m() =
                            DirectHandle::from_direct_handle_js_function(fun);
                        break 'next;
                    }
                }
                if self.ffi.is_null() {
                    // No point in continuing if we don't have an imports object.
                    self.thrower.type_error(c"Imports argument must be present and must be an object".p(), rt::va!());
                    return;
                }
                let module_name = WasmModuleObject::extract_utf8_string_from_module_bytes(
                    self.isolate,
                    self.wire_bytes,
                    import.module_name,
                    InternalizeString::Internalize,
                    SharedFlag::new(false),
                );
                let import_name = WasmModuleObject::extract_utf8_string_from_module_bytes(
                    self.isolate,
                    self.wire_bytes,
                    import.field_name,
                    InternalizeString::Internalize,
                    SharedFlag::new(false),
                );
                let result = self.lookup_import(index, module_name, import_name);
                if self.thrower.error() {
                    return;
                }
                let value = result.to_handle_checked_2();
                *self.sanitized_imports.index_mut(index as usize).m() = value;
            }
            index = index.wrapping_add(1);
        }
    }

    /// Processes a single imported function.
    pub unsafe fn process_imported_function(
        &self,
        import_index: i32,
        value: DirectHandle<Object, Handle<Object>>,
        preknown_import: WellKnownImport,
    ) -> bool {
        let import = self.module.import_table.index(import_index as usize);
        let func_index = import.index;
        let wasm_func = self.module.functions.index(func_index as usize);
        let function_is_shared = self.module.type_(wasm_func.sig_index).is_shared;
        // Function imports must be callable.
        if !is_callable(value.deref_object()) {
            if !is_wasm_suspending_object(value.deref_object()) {
                {
                    rt::temp!(t, string);
                    self.thrower.link_error(
                        c"%s: function import requires a callable".p(),
                        rt::va!(
                            ({
                                self.import_name(t.p(), import_index as u32);
                                t.live()
                            })
                            .c_str()
                        ),
                    );
                }
                return false;
            }
            // DCHECK(is_callable(Cast<WasmSuspendingObject>(*value)->callable()));
        }
        // Store any {WasmExternalFunction} callable in the instance before the call
        // is resolved to preserve its identity. This handles exported functions as
        // well as functions constructed via other means (e.g. WebAssembly.Function).
        if WasmExternalFunction::is_wasm_external_function(value.deref_object()) {
            self.trusted_data.func_refs().set_value(
                func_index,
                TaggedObject::from_tagged_impl(
                    cast::<WasmExternalFunction, Object, _, Tagged<WasmExternalFunction>>(value.deref_object())
                        .func_ref()
                        .base
                        .base,
                ),
                DEFAULT_MODE,
            );
        }
        let mut callable = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(value);
        let sig_index = self.module.canonical_sig_id(wasm_func.sig_index);
        let expected_sig = get_type_canonicalizer().lookup_function_signature(sig_index);
        let mut expected_type = CanonicalValueType::ref_(sig_index, function_is_shared, RefTypeKind::Function);
        if wasm_func.exact {
            expected_type = expected_type.as_exact(Exactness::Exact);
        }
        rt::local!(
            resolved = ResolvedWasmImport::construct(
                self.trusted_data,
                func_index as i32,
                callable,
                expected_type,
                expected_sig,
                preknown_import
            )
        );
        if !matches!(resolved.well_known_status(), WellKnownImport::Generic) && V8_FLAGS.trace_wasm_inlining.to_value()
        {
            printf(
                c"[import %d is well-known built-in %s]\n".p(),
                rt::va!(import_index, well_known_import_name(resolved.well_known_status())),
            );
        }
        self.well_known_imports.push_back_move(resolved.well_known_status());
        let kind = resolved.kind();
        callable = resolved.callable();
        let trusted_function_data = resolved.trusted_function_data();
        let imported_entry = ImportedFunctionEntry::new(self.trusted_data, func_index as i32);
        match kind {
            ImportCallKind::LinkError => {
                {
                    rt::temp!(t, string);
                    self.thrower.link_error(
                        c"%s: imported function does not match the expected type".p(),
                        rt::va!(
                            ({
                                self.import_name(t.p(), import_index as u32);
                                t.live()
                            })
                            .c_str()
                        ),
                    );
                }
                return false;
            }
            ImportCallKind::WasmToWasm => {
                // The imported function is a Wasm function from another instance.
                let function_data = trusted_cast::<
                    WasmExportedFunctionData,
                    WasmFunctionData,
                    _,
                    DirectHandle<WasmExportedFunctionData>,
                >(trusted_function_data);
                // The import reference is the trusted instance data itself.
                let instance_data = function_data.instance_data();
                let _cmp =
                    cmp_ge_impl_i32(function_data.function_index(), instance_data.module().num_imported_functions);
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"function_data->function_index() >= instance_data->module()->num_imported_functions"
                );
                let imported_target = instance_data.get_call_target(function_data.function_index() as u32);
                // V8_ENABLE_DRUMBRAKE
                imported_entry.set_wasm_to_wasm(instance_data, imported_target);
                return true;
            }
            ImportCallKind::ReexportedJSFunction => {
                let function_data = trusted_cast::<
                    WasmExportedFunctionData,
                    WasmFunctionData,
                    _,
                    DirectHandle<WasmExportedFunctionData>,
                >(trusted_function_data);
                let instance_data = function_data.instance_data();
                let imported_func_index = function_data.function_index();
                let _cmp = cmp_lt_impl_i32_u32(imported_func_index, instance_data.module().num_imported_functions);
                rt::check!(_cmp, v8_fatal, c"imported_func_index < instance_data->module()->num_imported_functions");
                let import_data = trusted_cast::<WasmImportData, Object, _, Tagged<WasmImportData>>(
                    instance_data.dispatch_table_for_imports().implicit_arg(imported_func_index),
                );
                // DCHECK_EQ(import_data->sig()->signature_hash(), expected_sig->signature_hash());
                rt::object!(
                    optional<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle>,
                    wrapper_handle =
                        instance_data.dispatch_table_for_imports().maybe_get_wrapper_handle(imported_func_index)
                );
                // DCHECK(!v8_flags.wasm_jitless);
                check!(
                    OptionalStorageBaseWasmWrapperHandle::has_value(&wrapper_handle.base),
                    c"wrapper_handle.has_value()"
                );
                imported_entry
                    .set_reexported_js_function(import_data, shared_ptr::new_move((*wrapper_handle).deref_move()));
                return true;
            }
            ImportCallKind::WasmToJSFastApi => {
                // DCHECK(is_js_function(*callable) || is_js_bound_function(*callable));
                rt::scoped!(
                    shared_ptr<WasmWrapperHandle>,
                    wrapper_handle = get_wasm_import_wrapper_cache().compile_wasm_js_fast_call_wrapper(
                        self.isolate,
                        callable,
                        expected_sig
                    )
                );
                imported_entry.set_wasm_to_wrapper(
                    self.isolate,
                    callable,
                    shared_ptr::new_move(wrapper_handle.p()),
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
        if FlagValues::WASM_JITLESS.to_value() {
            imported_entry.set_wasm_to_wrapper(
                self.isolate,
                callable,
                shared_ptr::new(),
                Suspend::NoSuspend,
                expected_sig,
            );
            return true;
        }
        let mut expected_arity = expected_sig.parameter_count() as i32;
        if matches!(kind, ImportCallKind::JSFunction) {
            let function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(callable);
            let shared = function.shared();
            expected_arity = shared.internal_formal_parameter_count_without_receiver() as i32;
        }
        let cache = get_wasm_import_wrapper_cache();
        rt::scoped!(
            shared_ptr<WasmWrapperHandle>,
            wrapper_handle = cache.get(
                self.isolate,
                Ptr::to(&mut ImportWrapperCacheKey::new(kind, expected_sig, expected_arity, resolved.suspend()))
            )
        );
        imported_entry.set_wasm_to_wrapper(
            self.isolate,
            callable,
            shared_ptr::new_move(wrapper_handle.p()),
            resolved.suspend(),
            expected_sig,
        );
        true
    }

    /// Process a single imported table.
    pub unsafe fn process_imported_table(
        &self,
        import_index: i32,
        table_index: i32,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> bool {
        let table = self.module.tables.index(table_index as usize);
        if !is_wasm_table_object(value.deref_object()) {
            {
                rt::temp!(t, string);
                self.thrower.link_error(
                    c"%s: table import requires a WebAssembly.Table".p(),
                    rt::va!(
                        ({
                            self.import_name(t.p(), import_index as u32);
                            t.live()
                        })
                        .c_str()
                    ),
                );
            }
            return false;
        }
        let table_object = cast::<WasmTableObject, Object, _, DirectHandle<WasmTableObject>>(value);
        let imported_table_size = table_object.current_length() as u32;
        if imported_table_size < table.initial_size {
            self.thrower.link_error(
                c"table import %d is smaller than initial %u, got %u".p(),
                rt::va!(import_index, table.initial_size, imported_table_size),
            );
            return false;
        }
        if table.has_maximum_size {
            let max_size = table_object.maximum_length_u64();
            if !max_size.to_bool() {
                self.thrower.link_error(
                    c"table import %d has no maximum length; required: %lu".p(),
                    rt::va!(import_index, table.maximum_size),
                );
                return false;
            }
            if *max_size.deref_mut() > table.maximum_size {
                self.thrower.link_error(
                    c"table import %d has a larger maximum size %lx than the module's declared maximum %lu".p(),
                    rt::va!(import_index, *max_size.deref_mut(), table.maximum_size),
                );
                return false;
            }
        }
        if table.address_type != table_object.address_type() {
            self.thrower.link_error(
                c"cannot import %s table as %s".p(),
                rt::va!(address_type_to_str(table_object.address_type()), address_type_to_str(table.address_type)),
            );
            return false;
        }
        let table_type_module: Ptr<WasmModule> = if table_object.has_trusted_data() {
            table_object.trusted_data(IsolateForSandbox::from_isolate(self.isolate)).module()
        } else {
            Ptr::null()
        };
        // We need to check type equivalence (rather than subtyping) because tables
        // are mutable: we cannot allow the importing module to write supertyped
        // values into a subtyped table.
        if !equivalent_types_with_module2(
            table.type_,
            table_object.type_(table_type_module),
            self.module,
            table_type_module,
        ) {
            {
                rt::temp!(t, string);
                self.thrower.link_error(
                    c"%s: imported table does not match the expected type".p(),
                    rt::va!(
                        ({
                            self.import_name(t.p(), import_index as u32);
                            t.live()
                        })
                        .c_str()
                    ),
                );
            }
            return false;
        }
        // Note: {trusted_instance_data} is selected by the caller to be the
        // shared or non-shared part, depending on {table.shared}.
        self.trusted_data.tables().set_value(
            table_index as u32,
            TaggedObject::from_tagged_impl(table_object.deref().base.base),
            DEFAULT_MODE,
        );
        let dispatch_table = table_object.trusted_dispatch_table(IsolateForSandbox::from_isolate(self.isolate));
        if is_subtype_of_value_type(table.type_, WASM_FUNC_REF.to_value_type(), self.module) {
            sbxcheck!(
                dispatch_table.base.base.ne(self.isolate.factory().empty_wasm_dispatch_table().deref().base.base),
                c"dispatch_table != *isolate_->factory()->empty_wasm_dispatch_table()"
            );
            let _cmp = cmp_eq_impl_lhs_canonical_value_type(
                dispatch_table.table_type(),
                self.module.canonical_type(table.type_),
            );
            rt::check!(_cmp, v8_fatal, c"dispatch_table->table_type() == module_->canonical_type(table.type)");
            let _cmp = cmp_ge_impl_i32(dispatch_table.length(), table.initial_size);
            rt::check!(_cmp, v8_fatal, c"dispatch_table->length() >= table.initial_size");
        } else {
            // Hardening: for non-funcref tables, the dispatch table must be empty.
            // This is not strictly necessary for sandbox safety as these tables are
            // not sensitive to CFI, but it prevents an attacker from placing a wrongly
            // typed trusted_dispatch_table in trusted memory.
            let _cmp = cmp_eq_impl_5(dispatch_table, self.isolate.factory().empty_wasm_dispatch_table().deref());
            rt::check!(_cmp, v8_fatal, c"dispatch_table == *isolate_->factory()->empty_wasm_dispatch_table()");
        }
        self.trusted_data.dispatch_tables().set_value(
            table_index as u32,
            TaggedUnion::from_tagged(dispatch_table),
            DEFAULT_MODE,
        );
        if table_index == 0 {
            self.trusted_data.set_dispatch_table0(dispatch_table, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        true
    }

    /// Process a single imported WasmGlobalObject.
    pub unsafe fn process_imported_wasm_global_object(
        &self,
        import_index: i32,
        global: Ptr<WasmGlobal>,
        global_object: DirectHandle<WasmGlobalObject>,
    ) -> bool {
        if (global_object.is_mutable() != 0) != global.mutability {
            {
                rt::temp!(t, string);
                self.thrower.link_error(
                    c"%s: imported global does not match the expected mutability".p(),
                    rt::va!(
                        ({
                            self.import_name(t.p(), import_index as u32);
                            t.live()
                        })
                        .c_str()
                    ),
                );
            }
            return false;
        }
        let actual_type = global_object.unsafe_type();
        sbxcheck!(actual_type.is_valid(), c"actual_type.is_valid()");
        let mut source_module: Ptr<WasmModule> = Ptr::null();
        if global_object.has_trusted_data() {
            source_module = global_object.trusted_data(IsolateForSandbox::from_isolate(self.isolate)).module();
            sbxcheck!(
                !actual_type.has_index() || source_module.has_type(actual_type.ref_index()),
                c"!actual_type.has_index() || source_module->has_type(actual_type.ref_index())"
            );
        } else {
            // We don't have a module, so we wouldn't know what to do with a
            // module-relative type index.
            // Note: since we just read a type from the untrusted heap, this can't
            // be a real security boundary; we just use SBXCHECK to make it obvious
            // to fuzzers that crashing here due to corruption is safe.
            sbxcheck!(!actual_type.has_index(), c"!actual_type.has_index()");
        }
        let valid_type: bool = if global.mutability {
            equivalent_types_with_module2(actual_type, global.type_, source_module, self.module)
        } else {
            is_subtype_of_value_type_with_super_module(actual_type, global.type_, source_module, self.module)
        };
        if !valid_type {
            {
                rt::temp!(t, string);
                self.thrower.link_error(
                    c"%s: imported global does not match the expected type".p(),
                    rt::va!(
                        ({
                            self.import_name(t.p(), import_index as u32);
                            t.live()
                        })
                        .c_str()
                    ),
                );
            }
            return false;
        }
        if global.mutability {
            rt::dcheck!(global.mutable_imported_global_index < self.module.num_imported_mutable_globals);
            self.trusted_data.imported_mutable_globals_buffers().set_value(
                global.mutable_imported_global_index,
                TaggedObject::from_tagged_impl(global_object.buffer().base.base),
                DEFAULT_MODE,
            );
            self.trusted_data
                .imported_mutable_globals_offsets()
                .set(global.mutable_imported_global_index, (*global_object.arrow().arrow().arrow()).offset() as u32);
            return true;
        }
        let value: WasmValue = match global.type_.kind() {
            ValueKind::I32 => {
                rt::local!(t = WasmValue::construct_from_i32(global_object.get_i32()));
                *t
            }
            ValueKind::I64 => {
                rt::local!(t = WasmValue::construct_from_isize(global_object.get_i64()));
                *t
            }
            ValueKind::F32 => {
                rt::local!(t = WasmValue::construct_from_f32(global_object.get_f32()));
                *t
            }
            ValueKind::F64 => {
                rt::local!(t = WasmValue::construct_from_f64(global_object.get_f64()));
                *t
            }
            ValueKind::S128 => {
                WasmValue::with_raw_bytes(global_object.get_s128_raw_bytes(), WASM_S128.to_canonical_value_type())
            }
            ValueKind::Ref | ValueKind::RefNull => {
                rt::local!(
                    t = WasmValue::construct_with_ref(
                        global_object.get_ref(),
                        self.module.canonical_type(global.type_)
                    )
                );
                *t
            }
            ValueKind::Void | ValueKind::Top | ValueKind::Bottom | ValueKind::I8 | ValueKind::I16 | ValueKind::F16 => {
                unreachable!()
            }
        };
        self.write_global_value(global, value.p());
        true
    }

    /// Process a single imported global.
    pub unsafe fn process_imported_global(
        &self,
        import_index: i32,
        global_index: i32,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> bool {
        // Immutable global imports are converted to numbers and written into
        // the {untagged_globals} array buffer.
        //
        // Mutable global imports instead have their backing array buffers
        // referenced by this instance, and store the address of the imported
        // global in the {imported_mutable_globals} array.
        let global = self.module.globals.index(global_index as usize);
        // SIMD proposal allows modules to define an imported v128 global, and only
        // supports importing a WebAssembly.Global object for this global, but also
        // defines constructing a WebAssembly.Global of v128 to be a type_error.
        // We *should* never hit this case in the JS API, but the module should should
        // be allowed to declare such a global (no validation error).
        if WASM_S128.eq(global.type_) && !is_wasm_global_object(value.deref_object()) {
            {
                rt::temp!(t, string);
                self.thrower.link_error(
                    c"%s: global import of type v128 must be a WebAssembly.Global".p(),
                    rt::va!(
                        ({
                            self.import_name(t.p(), import_index as u32);
                            t.live()
                        })
                        .c_str()
                    ),
                );
            }
            return false;
        }
        if is_wasm_global_object(value.deref_object()) {
            let global_object = cast::<WasmGlobalObject, Object, _, DirectHandle<WasmGlobalObject>>(value);
            return self.process_imported_wasm_global_object(import_index, global, global_object);
        }
        if global.mutability {
            {
                rt::temp!(t, string);
                self.thrower.link_error(
                    c"%s: imported mutable global must be a WebAssembly.Global object".p(),
                    rt::va!(
                        ({
                            self.import_name(t.p(), import_index as u32);
                            t.live()
                        })
                        .c_str()
                    ),
                );
            }
            return false;
        }
        if global.type_.is_ref() {
            let mut error_message = Ptr::<i8>::null();
            let mut wasm_value = DirectHandle::<Object, Handle<Object>>::new();
            if !js_to_wasm_object_wasm_module(self.isolate, self.module, value, global.type_, error_message.p())
                .to_handle_direct_handle_ptr(wasm_value.p())
            {
                {
                    rt::temp!(t, string);
                    self.thrower.link_error(
                        c"%s: %s".p(),
                        rt::va!(
                            ({
                                self.import_name(t.p(), import_index as u32);
                                t.live()
                            })
                            .c_str(),
                            error_message
                        ),
                    );
                }
                return false;
            }
            {
                rt::local!(t, WasmValue);
                self.write_global_value(global, {
                    t.construct_with_ref(wasm_value, self.module.canonical_type(global.type_));
                    t
                });
            }
            return true;
        }
        if is_number(value.deref_object()) && !WASM_I64.eq(global.type_) {
            let number_value = Object::number_value_object(value.deref_object());
            // The Wasm-BigInt proposal currently says that i64 globals may
            // only be initialized with BigInts. See:
            // https://github.com/WebAssembly/JS-BigInt-integration/issues/12
            rt::local!(wasm_value, WasmValue);
            if WASM_I32.eq(global.type_) {
                wasm_value.construct_from_i32(double_to_int32(number_value));
            } else if WASM_F32.eq(global.type_) {
                wasm_value.construct_from_f32(double_to_float32(number_value));
            } else {
                wasm_value.construct_from_f64(number_value);
            }
            self.write_global_value(global, wasm_value);
            return true;
        }
        if WASM_I64.eq(global.type_) && is_bigint(value.deref_object()) {
            {
                rt::local!(t, WasmValue);
                self.write_global_value(global, {
                    t.construct_from_isize(
                        cast::<BigInt, Object, _, Tagged<BigInt>>(value.deref_object()).as_int64(Ptr::null()),
                    );
                    t
                });
            }
            return true;
        }
        {
            rt::temp!(t, string);
            self.thrower.link_error(
                c"%s: global import must be a number, valid Wasm reference, or WebAssembly.Global object".p(),
                rt::va!(
                    ({
                        self.import_name(t.p(), import_index as u32);
                        t.live()
                    })
                    .c_str()
                ),
            );
        }
        false
    }

    /// Process the imports, including functions, tables, and globals, in
    /// order, loading them from the {ffi} object. Returns true on success.
    pub unsafe fn process_imports(&self) -> bool {
        // DCHECK_EQ(module->import_table.size(), sanitized_imports.size());
        let preknown_imports = self.module.type_feedback.well_known_imports.p();
        let num_imports = self.module.import_table.size() as i32;
        for index in 0..num_imports {
            let import = self.module.import_table.index(index as usize);
            let value = *self.sanitized_imports.index_mut(index as usize);
            match import.kind {
                EXTERNAL_FUNCTION | EXTERNAL_EXACT_FUNCTION => {
                    let func_index = import.index;
                    if !self.process_imported_function(index, value, preknown_imports.get(func_index as i32)) {
                        return false;
                    }
                }
                EXTERNAL_TABLE => {
                    let table_index = import.index;
                    if !self.process_imported_table(index, table_index as i32, value) {
                        return false;
                    }
                }
                EXTERNAL_MEMORY => {
                    // Imported memories are already handled earlier via
                    // {process_imported_memories}.
                }
                EXTERNAL_GLOBAL => {
                    if !self.process_imported_global(index, import.index as i32, value) {
                        return false;
                    }
                }
                EXTERNAL_TAG => {
                    // TODO(14616): Implement shared tags.
                    if !is_wasm_tag_object(value.deref_object()) {
                        {
                            rt::temp!(t, string);
                            self.thrower.link_error(
                                c"%s: tag import requires a WebAssembly.Tag".p(),
                                rt::va!(
                                    ({
                                        self.import_name(t.p(), index as u32);
                                        t.live()
                                    })
                                    .c_str()
                                ),
                            );
                        }
                        return false;
                    }
                    let imported_tag = cast::<WasmTagObject, Object, _, DirectHandle<WasmTagObject>>(value);
                    if !imported_tag.matches_signature(
                        self.module.canonical_sig_id(self.module.tags.index(import.index as usize).sig_index),
                    ) {
                        {
                            rt::temp!(t, string);
                            self.thrower.link_error(
                                c"%s: imported tag does not match the expected type".p(),
                                rt::va!(
                                    ({
                                        self.import_name(t.p(), index as u32);
                                        t.live()
                                    })
                                    .c_str()
                                ),
                            );
                        }
                        return false;
                    }
                    let tag = TaggedObject::from_tagged_impl(imported_tag.tag().base);
                    // DCHECK_EQ(trusted_data->tags_table()->get(import.index), Smi::zero());
                    self.trusted_data.tags_table().set_value(import.index, tag, DEFAULT_MODE);
                    *self.tags_wrappers.index_mut(import.index as usize).m() = imported_tag;
                }
                _ => {
                    unreachable!();
                }
            }
        }
        if !self.well_known_imports.empty() {
            self.native_module.update_well_known_imports(vector_of(self.well_known_imports.p()));
        }
        true
    }

    /// Process all imported memories, placing the WasmMemoryObjects in the
    /// supplied {FixedArray}.
    pub unsafe fn process_imported_memories(&self, imported_memory_objects: DirectHandle<FixedArray>) -> bool {
        // DCHECK_EQ(module->import_table.size(), sanitized_imports.size());
        let num_imports = self.module.import_table.size() as i32;
        for import_index in 0..num_imports {
            let import = self.module.import_table.index(import_index as usize);
            if import.kind != EXTERNAL_MEMORY {
                continue;
            }
            let value = *self.sanitized_imports.index_mut(import_index as usize);
            if !is_wasm_memory_object(value.deref_object()) {
                {
                    rt::temp!(t, string);
                    self.thrower.link_error(
                        c"%s: memory import must be a WebAssembly.Memory object".p(),
                        rt::va!(
                            ({
                                self.import_name(t.p(), import_index as u32);
                                t.live()
                            })
                            .c_str()
                        ),
                    );
                }
                return false;
            }
            let memory_index = import.index;
            let memory_object = cast::<WasmMemoryObject, Object, _, DirectHandle<WasmMemoryObject>>(value);
            rt::scoped!(CppGCManagedPtr<BackingStore>, backing_store = memory_object.backing_store());
            let imported_cur_pages =
                (backing_store.arrow_mut().byte_length(MEMORY_ORDER_RELAXED) / WASM_PAGE_SIZE) as u32;
            let memory = self.module.memories.index(memory_index as usize);
            if memory.address_type != memory_object.address_type() {
                self.thrower.link_error(
                    c"cannot import %s memory as %s".p(),
                    rt::va!(
                        address_type_to_str(memory_object.address_type()),
                        address_type_to_str(memory.address_type)
                    ),
                );
                return false;
            }
            if imported_cur_pages < memory.initial_pages {
                {
                    rt::temp!(t, string);
                    self.thrower.link_error(
                        c"%s: memory import has %u pages which is smaller than the declared initial of %u".p(),
                        rt::va!(
                            ({
                                self.import_name(t.p(), import_index as u32);
                                t.live()
                            })
                            .c_str(),
                            imported_cur_pages,
                            memory.initial_pages
                        ),
                    );
                }
                return false;
            }
            let imported_maximum_pages = memory_object.maximum_pages();
            if memory.has_maximum_pages {
                if imported_maximum_pages < 0 {
                    {
                        rt::temp!(t, string);
                        self.thrower.link_error(
                            c"%s: memory import has no maximum limit, expected at most %u".p(),
                            rt::va!(
                                ({
                                    self.import_name(t.p(), import_index as u32);
                                    t.live()
                                })
                                .c_str(),
                                imported_maximum_pages
                            ),
                        );
                    }
                    return false;
                }
                if imported_maximum_pages as usize > memory.maximum_pages {
                    {
                        rt::temp!(t, string);
                        self.thrower.link_error(
                            c"%s: memory import has a larger maximum size %u than the module's declared maximum %lu"
                                .p(),
                            rt::va!(
                                ({
                                    self.import_name(t.p(), import_index as u32);
                                    t.live()
                                })
                                .c_str(),
                                imported_maximum_pages,
                                memory.maximum_pages
                            ),
                        );
                    }
                    return false;
                }
            }
            let p = memory.is_shared.p();
            let a = backing_store.arrow_mut().is_shared();
            if !eq(*p, a) {
                {
                    rt::temp!(t, string);
                    self.thrower.link_error(
                        c"%s: mismatch in shared state of memory, declared = %d, imported = %d".p(),
                        rt::va!(
                            ({
                                self.import_name(t.p(), import_index as u32);
                                t.live()
                            })
                            .c_str(),
                            *memory.is_shared.value() as i32,
                            *Ptr::to(&mut backing_store.arrow_mut().is_shared()).value_move() as i32
                        ),
                    );
                }
                return false;
            }
            // DCHECK_EQ(ReadOnlyRoots{isolate}.undefined_value(), imported_memory_objects->get(memory_index));
            imported_memory_objects.set_value(
                memory_index,
                TaggedObject::from_tagged_impl(memory_object.deref().base.base),
                DEFAULT_MODE,
            );
        }
        true
    }

    // DCHECK(!global.type.is_ref());
    pub unsafe fn get_raw_untagged_global_ptr(&self, global: Ptr<WasmGlobal>) -> Ptr<u8> {
        Ptr::new(HeapObject::address(&self.untagged_globals).wrapping_add(
            <PrimitiveArrayBase<ByteArray, u8>>::offset_of_element_at(*global.index_in_buffer() as i32) as usize,
        ) as *mut u8)
    }

    /// Process initialization of globals.
    pub unsafe fn init_globals(&self) {
        for global in rt::each(self.module.globals.begin().__i, self.module.globals.end().__i) {
            rt::dcheck!(!global.imported || !global.init.is_set());
            if !global.init.is_set() {
                continue;
            }
            let result = evaluate_constant_expression(
                self.init_expr_zone.p(),
                global.init,
                global.type_,
                self.module,
                self.isolate,
                self.trusted_data,
            );
            if maybe_mark_error(result, self.thrower) {
                return;
            }
            if global.type_.is_ref() {
                self.tagged_globals.set_value(
                    *global.index_in_buffer(),
                    to_value(result).to_ref().deref_object(),
                    DEFAULT_MODE,
                );
            } else {
                to_value(result).copy_to(self.get_raw_untagged_global_ptr(global));
            }
        }
    }

    /// Allocate the memory.
    /// Allocate memory for a module instance as a new JSArrayBuffer.
    pub unsafe fn allocate_memory(&self, memory_index: u32) -> MaybeDirectHandle<WasmMemoryObject> {
        let memory = self.module.memories.index(memory_index as usize);
        let initial_pages = memory.initial_pages as i32;
        let maximum_pages: i32 =
            if memory.has_maximum_pages { memory.maximum_pages as i32 } else { WasmMemoryObject::NO_MAXIMUM };
        let maybe_memory_object = WasmMemoryObject::make_i32(
            self.isolate,
            initial_pages,
            maximum_pages,
            memory.is_shared,
            memory.address_type,
            MaybeDirectHandle::new(),
        );
        if maybe_memory_object.is_null() {
            self.thrower.range_error(c"Out of memory: Cannot allocate Wasm memory for new instance".p(), rt::va!());
            return MaybeDirectHandle::new();
        }
        maybe_memory_object
    }

    /// Process the exports, creating wrappers for functions, tables, memories,
    /// and globals.
    /// Process the exports, creating wrappers for functions, tables, memories,
    /// globals, and exceptions.
    pub unsafe fn process_exports(&self) {
        rt::scoped!(UnorderedMapObjectI32, imported_globals = UnorderedMapObjectI32::new());
        // If an imported WebAssembly global gets exported, the export has to be
        // identical to to import. Therefore we cache all re-exported globals
        // in a map here.
        // Note: re-exported functions must also preserve their identity; they
        // have already been cached in the instance by {process_imported_function}.
        let mut index: usize = 0;
        let end = self.module.import_table.size();
        while index < end {
            let import = self.module.import_table.index(index);
            if import.kind == EXTERNAL_GLOBAL && self.module.globals.index(import.index as usize).exported {
                let mut value = *self.sanitized_imports.index_mut(index);
                if is_wasm_global_object(value.deref_object()) {
                    *imported_globals.index_move_2(Ptr::to(&mut (import.index as i32))).m() =
                        indirect_handle_with_isolate(value, self.isolate);
                }
            }
            index += 1;
        }
        let exports_object =
            <DirectHandle<JSObject>>::from_handle(self.isolate.factory().new_js_object_with_null_proto());
        self.trusted_data
            .instance_object()
            .set_exports_object(exports_object.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // Switch the exports object to dictionary mode and allocate enough storage
        // for the expected number of exports.
        rt::dcheck!(JSReceiver::has_fast_properties(&exports_object));
        JSObject::normalize_properties(
            self.isolate,
            exports_object,
            PropertyNormalizationMode::KEEP_INOBJECT_PROPERTIES,
            self.module.export_table.size() as i32,
            c"WasmExportsObject".p(),
        );
        let desc = PropertyDescriptor::new();
        desc.set_writable(false);
        desc.set_enumerable(true);
        desc.set_configurable(false);
        let details = PropertyDetails::with_kind_and_constness(
            PropertyKind::Data,
            desc.to_attributes(),
            PropertyConstness::Mutable,
            0,
        );
        // Process each export in the export table.
        for exp in rt::each(self.module.export_table.begin().__i, self.module.export_table.end().__i) {
            let name = WasmModuleObject::extract_utf8_string_from_module_bytes(
                self.isolate,
                self.wire_bytes,
                exp.name,
                InternalizeString::Internalize,
                SharedFlag::new(false),
            );
            let mut value = DirectHandle::<JSAny, Handle<JSAny>>::new();
            match exp.kind {
                EXTERNAL_FUNCTION => {
                    // Wrap and export the code as a JSFunction.
                    let func_ref = WasmTrustedInstanceData::get_or_create_func_ref(
                        self.isolate,
                        self.trusted_data,
                        exp.index as i32,
                        PrecreateExternal::PrecreateExternal,
                    );
                    let internal_function = <DirectHandle<WasmInternalFunction>>::with_object(
                        func_ref.internal(IsolateForSandbox::from_isolate(self.isolate)),
                        self.isolate,
                    );
                    let wasm_external_function = WasmInternalFunction::get_or_create_external(internal_function);
                    value =
                        DirectHandle::<JSAny, Handle<JSAny>>::from_direct_handle_js_function(wasm_external_function);
                }
                EXTERNAL_TABLE => {
                    value = direct_handle_tagged::<JSAny, _, Handle<JSAny>>(
                        cast::<JSAny, Object, _, TaggedUnion<JSAny, TaggedObject>>(
                            self.trusted_data.tables().get(exp.index),
                        ),
                        self.isolate,
                    );
                }
                EXTERNAL_MEMORY => {
                    // Export the memory as a WebAssembly.Memory object. A WasmMemoryObject
                    // should already be available if the module has memory, since we always
                    // create or import it when building an WasmInstanceObject.
                    value = DirectHandle::<JSAny, Handle<JSAny>>::from_direct_handle_wasm_memory_object(
                        direct_handle_tagged(self.trusted_data.memory_object(exp.index as i32), self.isolate),
                    );
                }
                EXTERNAL_GLOBAL => 'switch: {
                    let global = self.module.globals.index(exp.index as usize);
                    if global.imported {
                        let cached_global = imported_globals.find_mut_2(Ptr::to(&mut (exp.index as i32)));
                        if !unordered_map::eq(cached_global, imported_globals.end_mut()) {
                            value = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(cast::<
                                JSAny,
                                Object,
                                _,
                                Handle<JSAny>,
                            >(
                                cached_global.second
                            ));
                            break 'switch;
                        }
                    }
                    let mut buffer = <TaggedUnion<Union<ByteArray, FixedArray>>>::new();
                    let mut offset: u32 = if global.mutability && global.imported {
                        buffer =
                            cast::<Union<ByteArray, FixedArray>, Object, _, TaggedUnion<Union<ByteArray, FixedArray>>>(
                                self.trusted_data
                                    .imported_mutable_globals_buffers()
                                    .get(global.mutable_imported_global_index),
                            );
                        self.trusted_data.imported_mutable_globals_offsets().get(global.mutable_imported_global_index)
                    } else if global.type_.is_ref() {
                        buffer.assign::<FixedArray, _>(self.trusted_data.tagged_globals_buffer());
                        <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(*global.index_in_buffer() as i32)
                            as u32
                    } else {
                        buffer.assign::<ByteArray, _>(self.trusted_data.untagged_globals_buffer());
                        <PrimitiveArrayBase<ByteArray, u8>>::offset_of_element_at(*global.index_in_buffer() as i32)
                            as u32
                    };
                    // Note: For mutable imported globals we store the offset adjusted for
                    // `HEAP_OBJECT_TAG` (so it's an offset from the tagged address). This
                    // avoids having to subtract that on every access, making generated code
                    // smaller.
                    offset = offset.wrapping_sub(HEAP_OBJECT_TAG as u32);
                    // Since the global's buffer is always provided, allocation should never
                    // fail.
                    value = DirectHandle::<JSAny, Handle<JSAny>>::from_direct_handle_wasm_global_object(
                        WasmGlobalObject::make(
                            self.isolate,
                            self.trusted_data,
                            MaybeDirectHandle::from_direct_handle_2(direct_handle_tagged::<
                                Union<ByteArray, FixedArray>,
                                _,
                                Handle<Union<ByteArray, FixedArray>>,
                            >(buffer, self.isolate)),
                            global.type_,
                            offset as i32,
                            global.mutability,
                            MaybeDirectHandle::new(),
                        )
                        .to_handle_checked(),
                    );
                }
                EXTERNAL_TAG => {
                    let tag = self.module.tags.index(exp.index as usize);
                    let mut wrapper = *self.tags_wrappers.index_mut(exp.index as usize);
                    if wrapper.is_null() {
                        let tag_object = <DirectHandle<HeapObject>>::with_object_heap_object(
                            cast::<HeapObject, Object, _, _>(self.trusted_data.tags_table().get(exp.index)),
                            self.isolate,
                        );
                        let sig_index = self.module.canonical_sig_id(tag.sig_index);
                        // TODO(42204563): Support shared tags.
                        wrapper = WasmTagObject::make(
                            self.isolate,
                            tag.sig,
                            sig_index,
                            tag_object,
                            self.trusted_data,
                            MaybeDirectHandle::new(),
                        );
                        *self.tags_wrappers.index_mut(exp.index as usize).m() = wrapper;
                    }
                    value = DirectHandle::<JSAny, Handle<JSAny>>::from_direct_handle_wasm_tag_object(wrapper);
                }
                _ => {
                    unreachable!();
                }
            }
            let mut index: u32 = 0;
            if name.as_array_index(index.p()) {
                // Add a data element.
                JSObject::add_data_element(
                    self.isolate,
                    exports_object,
                    index,
                    DirectHandle::from_direct_handle_js_any(value),
                    details.attributes(),
                );
            } else {
                // Add a property to the dictionary.
                JSObject::set_normalized_property(
                    exports_object,
                    DirectHandle::from_direct_handle(name),
                    DirectHandle::from_direct_handle_js_any(value),
                    details,
                )
                .check();
            }
        }
        // Switch back to fast properties if possible.
        JSObject::migrate_slow_to_fast(exports_object, 0, c"WasmExportsObjectFinished".p());
        // A well-timed concurrent mutation attack might manage to achieve
        // execution of user code here; that's why process_exports() runs as
        // part of build_phase2().
        check!(
            JSReceiver::set_integrity_level(
                self.isolate,
                DirectHandle::from_direct_handle_js_object(exports_object),
                FROZEN,
                ShouldThrow::DontThrow
            )
            .from_maybe(Ptr::to(&mut false)),
            c"JSReceiver::SetIntegrityLevel(isolate_, exports_object, FROZEN, kDontThrow) .FromMaybe(false)"
        );
    }
}

#[inline(always)]
pub unsafe fn set_function_table_placeholder(
    isolate: Ptr<Isolate>,
    trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    table_object: DirectHandle<WasmTableObject>,
    dispatch_table: DirectHandle<WasmDispatchTable>,
    entry_index: u32,
    func_index: u32,
) {
    let mut func_ref = <Tagged<WasmFuncRef>>::new();
    if trusted_instance_data.try_get_func_ref(func_index as i32, func_ref.p()) {
        // Imported functions from another instance have a pre-populated `func_ref`
        // whose canonical signature may be a proper subtype of this module's import
        // signature. Populate both the table entry and the dispatch table from
        // `func_ref` so they stay consistent and preserve the original signature.
        WasmTableObject::set_function_table_entry(
            isolate,
            table_object,
            dispatch_table,
            entry_index as i32,
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_func_ref(direct_handle_tagged(
                func_ref, isolate,
            )),
        );
        return;
    }
    let module = trusted_instance_data.module();
    let function = module.functions.index(func_index as usize);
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
    isolate: Ptr<Isolate>,
    table_object: DirectHandle<WasmTableObject>,
    dispatch_table: DirectHandle<WasmDispatchTable>,
    entry_index: u32,
) {
    table_object.entries().set_value(
        entry_index,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).wasm_null().base.base.base),
        DEFAULT_MODE,
    );
    dispatch_table.clear(entry_index as i32, NewOrExistingEntry::ExistingEntry);
}

impl InstanceBuilder {
    pub unsafe fn set_table_initial_values(&self) {
        let mut table_index: i32 = 0;
        while table_index < self.module.tables.size() as i32 {
            'next: {
                let table = self.module.tables.index(table_index as usize);
                // We must not modify imported tables yet when this is run, because
                // we can't know yet whether the new instance can be successfully
                // initialized.
                rt::dcheck!(!table.imported || !table.initial_value.is_set());
                if !table.initial_value.is_set() {
                    break 'next;
                }
                let table_object = <DirectHandle<WasmTableObject>>::with_object(
                    cast::<WasmTableObject, Object, _, Tagged<WasmTableObject>>(
                        self.trusted_data.tables().get(table_index as u32),
                    ),
                    self.isolate,
                );
                let is_function_table =
                    is_subtype_of_value_type(table.type_, WASM_FUNC_REF.to_value_type(), self.module);
                let dispatch_table = <DirectHandle<WasmDispatchTable>>::with_object(
                    self.trusted_data.dispatch_table(table_index as u32),
                    self.isolate,
                );
                if is_function_table && matches!(table.initial_value.kind(), ConstantExpressionKind::RefFunc) {
                    let mut entry_index: u32 = 0;
                    while entry_index < table.initial_size {
                        set_function_table_placeholder(
                            self.isolate,
                            self.trusted_data,
                            table_object,
                            dispatch_table,
                            entry_index,
                            table.initial_value.index(),
                        );
                        entry_index += 1;
                    }
                } else if is_function_table && matches!(table.initial_value.kind(), ConstantExpressionKind::RefNull) {
                    let mut entry_index: u32 = 0;
                    while entry_index < table.initial_size {
                        set_function_table_null_entry(self.isolate, table_object, dispatch_table, entry_index);
                        entry_index += 1;
                    }
                } else {
                    let result = evaluate_constant_expression(
                        self.init_expr_zone.p(),
                        table.initial_value,
                        table.type_,
                        self.module,
                        self.isolate,
                        self.trusted_data,
                    );
                    if maybe_mark_error(result, self.thrower) {
                        return;
                    }
                    let mut entry_index: u32 = 0;
                    while entry_index < table.initial_size {
                        WasmTableObject::set(
                            self.isolate,
                            table_object,
                            dispatch_table,
                            entry_index,
                            to_value(result).to_ref(),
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
    zone: Ptr<Zone>,
    mut isolate: Ptr<Isolate>,
    mut trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    segment: Ptr<WasmElemSegment>,
    decoder: Ptr<Decoder>,
    function_mode: FunctionComputationMode,
) -> variant_3<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate> {
    let module = trusted_instance_data.module();
    if matches!(segment.element_type, ElementType::FunctionIndexElements) {
        let function_index = decoder.consume_u32v(c"var_uint32".p());
        rt::local!(t, WasmValue);
        return if matches!(function_mode, FunctionComputationMode::StrictFunctionsAndNull) {
            evaluate_constant_expression(
                zone,
                ConstantExpression::ref_func(function_index),
                segment.type_,
                module,
                isolate,
                trusted_instance_data,
            )
        } else {
            t.construct_from_u32(function_index);
            variant_3::<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate>::from_wasm_value(t)
        };
    }
    match *decoder.pc() as WasmOpcode {
        EXPR_REF_FUNC => {
            let pair { first: function_index, second: length } =
                decoder.read_u32v::<FullValidationTag, Ptr<i8>>(decoder.pc().add(1), c"ref.func".p());
            if decoder.lookahead(1u32.wrapping_add(length) as i32, EXPR_END as u8) {
                decoder.consume_bytes(length.wrapping_add(2), c"skip".p());
                rt::local!(t_2, WasmValue);
                return if matches!(function_mode, FunctionComputationMode::StrictFunctionsAndNull) {
                    evaluate_constant_expression(
                        zone,
                        ConstantExpression::ref_func(function_index),
                        segment.type_,
                        module,
                        isolate,
                        trusted_instance_data,
                    )
                } else {
                    t_2.construct_from_u32(function_index);
                    variant_3::<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate>::from_wasm_value(
                        t_2,
                    )
                };
            }
        }
        EXPR_REF_NULL => {
            let mut detected = WasmDetectedFeatures::new();
            let pair { first: mut heap_type, second: length } = read_heap_type_full_validation_tag(
                decoder,
                decoder.pc().add(1),
                WasmEnabledFeatures::all(),
                detected.p(),
            );
            populate(heap_type.p(), module);
            if decoder.lookahead(1u32.wrapping_add(length) as i32, EXPR_END as u8) {
                decoder.consume_bytes(length.wrapping_add(2), c"skip".p());
                rt::local!(t_2, WasmValue);
                return if matches!(function_mode, FunctionComputationMode::StrictFunctionsAndNull) {
                    evaluate_constant_expression(
                        zone,
                        ConstantExpression::ref_null(heap_type),
                        segment.type_,
                        module,
                        isolate,
                        trusted_instance_data,
                    )
                } else {
                    t_2.construct_from_i32(-1);
                    variant_3::<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate>::from_wasm_value(
                        t_2,
                    )
                };
            }
        }
        _ => {}
    }
    rt::local!(FixedSizeSignature<ValueType, 1, 0, 1>, mut sig = FixedSizeSignature0::<ValueType>::returns(segment.type_));
    // TODO(14616): Consider shared element segments.
    let body = FunctionBody::new(sig.p().cast(), decoder.pc_offset(), decoder.pc(), decoder.end());
    let mut detected = WasmDetectedFeatures::new();
    let result: variant_3<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate> = {
        // We need a scope for the decoder because its destructor resets some Zone
        // elements, which has to be done before we reset the Zone afterwards.
        // We use FullValidationTag so we do not have to create another template
        // instance of WasmFullDecoder, which would cost us >50Kb binary code
        // size.
        rt::object!(WasmFullDecoder<FullValidationTag, ConstantExpressionInterface, { DecodingMode::ConstantExpression as u32 }, ConstantExpressionInterfaceValue>, full_decoder = <WasmFullDecoder<FullValidationTag, ConstantExpressionInterface, { DecodingMode::ConstantExpression as u32 }, ConstantExpressionInterfaceValue>>::construct(zone, trusted_instance_data.module(), WasmEnabledFeatures::all(), detected.p(), body.p(), Ptr::to(&mut trusted_instance_data.module()), isolate.p(), trusted_instance_data.p()));
        full_decoder.decode_function_body();
        decoder.consume_bytes(rt::ptr_diff(full_decoder.pc(), decoder.pc()) as u32, c"skip".p());
        if full_decoder.interface().has_error() {
            variant_3::<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate>::new::<_, MessageTemplate>(
                full_decoder.interface().error(),
            )
        } else {
            variant_3::<__traits_2<WasmValue, MessageTemplate>, UnionWasmValueMessageTemplate>::from_wasm_value(
                Ptr::to(&mut full_decoder.interface().computed_value()),
            )
        }
    };
    zone.reset();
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
    isolate: Ptr<Isolate>,
    trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    segment_index: u32,
    precreate_external_functions: PrecreateExternal,
) -> optional_2<MessageTemplate> {
    if !is_undefined_object(trusted_instance_data.element_segments().get(segment_index)) {
        return optional_2::new();
    }
    let native_module = trusted_instance_data.native_module();
    let module = native_module.module();
    let elem_segment = module.elem_segments.index(segment_index as usize);
    let segment_bytes = native_module.wire_bytes().add(elem_segment.elements_wire_bytes_offset as usize);
    rt::scoped!(Decoder, decoder = Decoder::new(segment_bytes, 0));
    let result = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        elem_segment.element_count,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    if matches!(elem_segment.element_type, ElementType::FunctionIndexElements) {
        // Streamlining this path saves about 20ns per function.
        // {precreate_external_functions}, when applicable, saves another 80ns
        // per function.
        // For very large segments (thousands of functions), the macro
        // FOR_WITH_HANDLE_SCOPE saves another 50ns per function.
        let elem_count = elem_segment.element_count as usize;
        let mut pc = decoder.pc();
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
                        decoder.read_u32v::<NoValidationTag, _>(pc, DecoderNoName::new(c"function index".p()));
                    pc = pc.offset(length as isize);
                    let value = WasmTrustedInstanceData::get_or_create_func_ref(
                        isolate,
                        trusted_instance_data,
                        function_index as i32,
                        precreate_external_functions,
                    );
                    result.set_value(i as u32, TaggedObject::from_tagged_impl(value.deref().base.base), DEFAULT_MODE);
                    i += 1;
                }
            }
            for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
        }
    } else {
        rt::object!(temp_zone = Zone::construct(isolate.allocator(), c"InitializeElementSegment".p()));
        let mut i: usize = 0;
        while i < elem_segment.element_count as usize {
            let value = consume_element_segment_entry(
                temp_zone,
                isolate,
                trusted_instance_data,
                elem_segment,
                decoder.p(),
                FunctionComputationMode::StrictFunctionsAndNull,
            );
            if is_error(value) {
                return optional_2::from_value(to_error(value));
            }
            result.set_value(i as u32, to_value(value).to_ref().deref_object(), DEFAULT_MODE);
            i += 1;
        }
    }
    trusted_instance_data.element_segments().set_value(
        segment_index,
        TaggedObject::from_tagged_impl(result.deref().base.base),
        DEFAULT_MODE,
    );
    optional_2::new()
}

impl InstanceBuilder {
    pub unsafe fn load_table_segments(&self) {
        let mut segment_index: u32 = 0;
        while (segment_index as usize) < self.module.elem_segments.size() {
            'next: {
                let elem_segment = self.module.elem_segments.index(segment_index as usize);
                // Passive segments are not copied during instantiation.
                if !matches!(elem_segment.status, WasmElemSegmentStatus::StatusActive) {
                    break 'next;
                }
                let table_index = elem_segment.table_index;
                let table = self.module.tables.index(table_index as usize);
                let result = evaluate_constant_expression(
                    self.init_expr_zone.p(),
                    elem_segment.offset,
                    (if table.is_table64() { WASM_I64 } else { WASM_I32 }).to_value_type(),
                    self.module,
                    self.isolate,
                    self.trusted_data,
                );
                if maybe_mark_error(result, self.thrower) {
                    return;
                }
                let dest_offset: usize = if table.is_table64() {
                    let dest_offset_64 = to_value(result).to_u64();
                    // Clamp to {std::numeric_limits<size_t>::max()}, which is always an
                    // invalid offset, so we always fail the bounds check below.
                    rt::dcheck!(usize::MAX > max_table_size() as usize);
                    dest_offset_64.min(usize::MAX)
                } else {
                    to_value(result).to_u32() as usize
                };
                let count = elem_segment.element_count as usize;
                let table_object = <DirectHandle<WasmTableObject>>::with_object(
                    cast::<WasmTableObject, Object, _, Tagged<WasmTableObject>>(
                        self.trusted_data.tables().get(table_index),
                    ),
                    self.isolate,
                );
                if !is_in_bounds_usize(dest_offset, count, table_object.current_length() as usize) {
                    self.thrower.runtime_error(
                        c"%s".p(),
                        rt::va!(MessageFormatter::template_string(MessageTemplate::WasmTrapTableOutOfBounds)),
                    );
                    return;
                }
                rt::scoped!(
                    Decoder,
                    decoder = Decoder::new(self.wire_bytes.add(elem_segment.elements_wire_bytes_offset as usize), 0)
                );
                let is_function_table = is_subtype_of_value_type(
                    self.module.tables.index(table_index as usize).type_,
                    WASM_FUNC_REF.to_value_type(),
                    self.module,
                );
                let dispatch_table = <DirectHandle<WasmDispatchTable>>::with_object(
                    self.trusted_data.dispatch_table(table_index),
                    self.isolate,
                );
                if is_function_table {
                    for i in 0..count {
                        let entry_index = dest_offset.wrapping_add(i) as i32;
                        let computed_element = consume_element_segment_entry(
                            self.init_expr_zone.p(),
                            self.isolate,
                            self.trusted_data,
                            elem_segment,
                            decoder.p(),
                            FunctionComputationMode::LazyFunctionsAndNull,
                        );
                        if maybe_mark_error(computed_element, self.thrower) {
                            return;
                        }
                        let computed_value = to_value(computed_element);
                        if WASM_I32.eq_canonical_value_type(computed_value.type_()) {
                            if computed_value.to_i32() >= 0 {
                                // TODO(42204563): Should this use trusted_data(table->shared)?
                                set_function_table_placeholder(
                                    self.isolate,
                                    self.trusted_data,
                                    table_object,
                                    dispatch_table,
                                    entry_index as u32,
                                    computed_value.to_i32() as u32,
                                );
                            } else {
                                set_function_table_null_entry(
                                    self.isolate,
                                    table_object,
                                    dispatch_table,
                                    entry_index as u32,
                                );
                            }
                        } else {
                            WasmTableObject::set(
                                self.isolate,
                                table_object,
                                dispatch_table,
                                entry_index as u32,
                                computed_value.to_ref(),
                            );
                        }
                    }
                } else {
                    for i in 0..count {
                        let entry_index = dest_offset.wrapping_add(i) as i32;
                        let computed_element = consume_element_segment_entry(
                            self.init_expr_zone.p(),
                            self.isolate,
                            self.trusted_data,
                            elem_segment,
                            decoder.p(),
                            FunctionComputationMode::StrictFunctionsAndNull,
                        );
                        if maybe_mark_error(computed_element, self.thrower) {
                            return;
                        }
                        WasmTableObject::set(
                            self.isolate,
                            table_object,
                            dispatch_table,
                            entry_index as u32,
                            to_value(computed_element).to_ref(),
                        );
                    }
                }
                // Active segment have to be set to empty after instance initialization
                // (much like passive segments after dropping).
                self.trusted_data.element_segments().set_value(
                    segment_index,
                    TaggedObject::from_tagged_impl(self.isolate.factory().empty_fixed_array().deref().base.base),
                    DEFAULT_MODE,
                );
            }
            segment_index = segment_index.wrapping_add(1);
        }
    }

    /// Creates new tags. Note that some tags might already exist if they were
    /// imported, those tags will be reused.
    pub unsafe fn initialize_tags(&self) {
        let tags_table = <DirectHandle<TrustedFixedArray>>::with_object(self.trusted_data.tags_table(), self.isolate);
        let tags_table_len = *Ptr::to(&mut tags_table.length()).value_move();
        for index in 0..tags_table_len {
            if tags_table.get(index).ne(Smi::zero().base) {
                continue;
            }
            let tag = WasmExceptionTag::make(self.isolate, index as i32);
            tags_table.set_value(index, TaggedObject::from_tagged_impl(tag.deref().base.base), DEFAULT_MODE);
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/module_instantiate.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
