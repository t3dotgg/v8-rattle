// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-interface.cc, src/debug/debug-interface.h

use crate::builtin_definitions::builtin;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function_callback::FunctionCallbackInfo_Value;
use crate::include::v8_inspector::V8Inspector;
use crate::include::v8_local_handle::{
    LocalVector_Value, Local_BigInt, Local_Context, Local_Data, Local_Date, Local_EphemeronTable, Local_Function,
    Local_GeneratorObject, Local_Message, Local_Name, Local_Object, Local_Promise, Local_ScriptSource, Local_String_,
    Local_Value, MaybeLocal_Array, MaybeLocal_Context, MaybeLocal_Message, MaybeLocal_String_,
    MaybeLocal_UnboundScript, MaybeLocal_Value, v8_Local_Script_dacc5, v8_MaybeLocal_Script_4e315,
};
use crate::include::v8_maybe::{
    Just_Type_148, Just_bool_148, Just_i32, Just_i32_148, Just_span_const_u8, Just_vector_u8, Maybe_PropertyAttribute,
    Maybe_PropertyDescriptor, Maybe_bool, Maybe_i32, Maybe_span_const_u8, Maybe_vector_u8, Nothing_i32,
    v8_Maybe_Type_d86c1,
};
use crate::include::v8_message::{ScriptOrigin, ScriptOriginOptions};
use crate::include::v8_object::Object;
use crate::include::v8_platform::Platform;
use crate::include::v8_script::{ScriptCompiler, ScriptCompiler_CompilationDetails};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__algorithm::sort::sort___wrap_iter_BreakLocation_ptr_fn;
use crate::lib::__memory::shared_ptr::shared_ptr_Coverage;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__utility::pair::pair_i32_i32;
use crate::lib::string_view::string_view;
use crate::src::api::api::{
    CallDepthScope_0, EnterV8BasicScope, EnterV8NoScriptNoExceptionScope, Function_kLineOffsetNotFound,
    PrepareForDebugInterfaceExecutionScope, ToApiHandle_EphemeronTable, ToApiHandle_GeneratorObject,
    ToApiHandle_Message, ToApiHandle_String_, ToApiHandle_UnboundScript, Utils,
    v8_ToApiHandle_Script_DirectHandle_Object_315_a5df6,
};
use crate::src::base::enum_set::BreakReasons;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::SmallVector_i8_128;
use crate::src::base::strong_alias::{AllowAllocation, SafeHeapObjectSize};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{Vector_Local_Value, Vector_const_DirectHandle_Object, Vector_const_u8};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::compiler::Compiler;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::assert_scope::DisallowGarbageCollectionInRelease;
use crate::src::common::globals::{
    INSPECTOR_CODE, IsPrivateAccessorVariableMode, IsPrivateMethodOrAccessorVariableMode, IsPrivateMethodVariableMode,
    IsStaticFlag, NOT_NATIVES_CODE, REPLMode, USE_DEFAULT_MINIMUM_CAPACITY, VariableMode, allocation_type,
    is_static_flag, kAcquireLoad, kAdapt, kDontThrow, kTaggedSize, kThrowOnError, language_mode, repl_mode,
};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::logging::CmpEQImpl_Builtin_Builtin;
use crate::src::copies::lib::__functional::function::{
    __Cr_function_fn_0a5e4, __Cr_function_fn_b63eb, __Cr_function_fn_ecf85,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_DisableBreak_Debug_ptr_0, unique_ptr_DisableBreak, unique_ptr_PostponeInterruptsScope,
    unique_ptr_PropertyIterator, unique_ptr_ScopeIterator,
};
use crate::src::copies::lib::__optional::optional::{optional_ScriptOrigin, optional_Tagged_DebugInfo, optional_bool};
use crate::src::copies::lib::__utility::pair::make_pair_i32_i32;
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_BreakLocation_10815, __Cr_vector_BreakLocation_dc3ae, vector_CoverageBlock, vector_CoverageFunction,
    vector_CoverageScript, vector_DebugSymbols, vector_Global_Script, vector_Global_String_, vector_WasmFunction,
    vector_i32, vector_u8,
};
use crate::src::copies::lib::array::array_WasmDebugSymbols_3;
use crate::src::copies::lib::map::map_i32_unordered_set_i32;
use crate::src::copies::lib::span::{span_const_i8, span_const_u8};
use crate::src::date::date::{ToDateString, to_date_string_mode};
use crate::src::debug::debug::{
    BreakCaughtException, BreakLocation, BreakUncaughtException, Debug, DisableBreak, kIgnoreIfAllFramesBlackboxed,
};
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageFunction, CoverageScript};
use crate::src::debug::debug_evaluate::DebugEvaluate;
use crate::src::debug::debug_property_iterator::DebugPropertyIterator;
use crate::src::debug::debug_stack_trace_iterator::DebugStackTraceIterator;
use crate::src::debug::debug_wasm_objects::GetWasmFunctionDebugName;
use crate::src::debug::interface_types::{
    ConsoleCallArguments, ConsoleDelegate, CoverageMode, DebugAsyncActionType, Location,
};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_BigInt, DirectHandle_Context, DirectHandle_EphemeronHashTable, DirectHandle_FixedArray,
    DirectHandle_JSAny, DirectHandle_JSArray, DirectHandle_JSBoundFunction, DirectHandle_JSFunction,
    DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Name, DirectHandle_NativeContext, DirectHandle_Object,
    DirectHandle_PrimitiveHeapObject, DirectHandle_ScopeInfo, DirectHandle_Script, DirectHandle_ScriptContextTable,
    DirectHandle_SharedFunctionInfo, DirectHandle_String_, DirectHandle_Symbol, DirectHandle_WasmExportedFunctionData,
    DirectHandle_WasmTrustedInstanceData, HandleScope, Handle_JSFunction, Handle_Object, Handle_String_,
    direct_handle_JSFunction, direct_handle_NativeContext,
    direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140, direct_handle_String_,
    direct_handle_Union_Smi_FixedArray, handle_SharedFunctionInfo,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_String_;
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::{EmbedderStackStateScope, embedder_stack_state_origin};
use crate::src::init::v8::V8;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    Cast_3c7b, Cast_Context_Object_Tagged, Cast_FixedArray_a0ff, Cast_HeapObject_Object_DirectHandle,
    Cast_JSBoundFunction_1e8e, Cast_JSDate_JSReceiver_DirectHandle, Cast_JSFunction_JSReceiver_Handle,
    Cast_JSFunction_JSReceiver_Tagged, Cast_JSFunction_d281, Cast_JSMessageObject_673a, Cast_Script_Object_Tagged,
    Cast_String__8577, Cast_String__HeapObject_DirectHandle, Cast_String__Object_DirectHandle, Cast_String__c240,
    Cast_Symbol_Object_Tagged, Cast_Symbol_Symbol_Tagged, Cast_WasmValueObject_22a1, Cast_a5cc, Cast_d258, Is_b868,
};
use crate::src::objects::contexts::{Context, ScriptContextTable};
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::function_kind;
use crate::src::objects::hash_table::{HashTable_0777, ObjectHashTableBase_9f5f};
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorPair, IsJSBoundFunction_Tagged_HeapObject, IsJSFunction_Tagged_HeapObject,
    IsJSGlobalProxy_Tagged_HeapObject, IsJSMessageObject, IsScript, IsString, IsString_Tagged_HeapObject,
    IsWasmValueObject,
};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSDate, JSReceiver};
use crate::src::objects::keys::{KeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::managed::{CppGCManaged_NativeModule, CppGCManaged_NativeModule_Ptr};
use crate::src::objects::name::Symbol;
use crate::src::objects::object_predicates::{IsHeapObject, IsSmi_Tagged_Object};
use crate::src::objects::oddball_predicates::IsTheHole;
use crate::src::objects::property_details::{PRIVATE_NAMES_ONLY, PropertyFilter};
use crate::src::objects::scope_info::{
    ScopeInfo, ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo,
    ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_, internal_op_ne_Iterator__ref_Iterator__ref_0e936,
};
use crate::src::objects::script::{
    Script_Iterator_, Script_PositionInfo, script_compilation_state, script_offset_flag, script_type,
};
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfo_ScriptIterator};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_Object, Tagged_PrimitiveHeapObject, Tagged_Union_Smi_Undefined};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::snapshot::code_serializer::AlignedCachedData;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_disassembler::Disassemble_WasmModule_ptr;
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_module::{
    GetContainingWasmFunction, ModuleWireBytes, WasmDebugSymbols, WasmDebugSymbols_Type, WasmFunction, WireBytesRef,
};
use crate::src::wasm::wasm_objects::WasmExportedFunctionData;

pub unsafe fn SetContextId(context: Local_Context, id: i32) {
    let v8_context = Utils::OpenDirectHandle_Context_ptr(Local_Context::op_deref(&raw const context), false);
    let i_isolate = Isolate::Current();
    Utils::ApiCheck(
        !Isolate::serializer_enabled(i_isolate),
        c"v8::debug::SetContextId".as_ptr(),
        c"Cannot set debug context ID while creating a snapshot".as_ptr(),
    );
    Context::set_debug_context_id(
        v8_context.op_arrow().op_arrow().op_arrow() as *mut Context,
        Tagged_Union_Smi_Undefined::new_Smi(Smi::FromInt(id)),
    );
}

pub unsafe fn GetContextId(context: Local_Context) -> i32 {
    let v8_context = Utils::OpenDirectHandle_Context_ptr(Local_Context::op_deref(&raw const context), false);
    let i_isolate = Isolate::Current();
    let value = Context::debug_context_id(v8_context.op_arrow().op_arrow().op_arrow() as *const Context).base;
    if IsSmi_Tagged_Object(value) { Smi::ToInt(value) } else { 0 }
}

pub unsafe fn SetInspector(isolate: *mut crate::include::v8_isolate::Isolate, inspector: *mut V8Inspector) {
    let i_isolate = isolate as *mut Isolate;
    // Setting a passive V8Inspector pointer is allowed during snapshot creation
    // (e.g. Blink's v8_context_snapshot_generator creates MainThreadDebugger).
    // It does not allocate global/eternal handles or activate Debug.
    if inspector.is_null() {
        Isolate::set_inspector(i_isolate, std::ptr::null_mut::<V8Inspector>());
    } else {
        Isolate::set_inspector(i_isolate, inspector);
    }
}

pub unsafe fn GetInspector(isolate: *mut crate::include::v8_isolate::Isolate) -> *mut V8Inspector {
    let i_isolate = isolate as *mut Isolate;
    Isolate::inspector(i_isolate)
}

pub unsafe fn GetBigIntStringPresentationHandle(
    i_isolate: *mut Isolate,
    i_bigint: DirectHandle_BigInt,
) -> Handle_String_ {
    // For large BigInts computing the decimal string representation
    // can take a long time, so we go with hexadecimal in that case.
    let mut radix: i32 =
        if BigInt::Words64Count(i_bigint.op_arrow().op_arrow().op_arrow()) > (100i32 * 1000) as u32 { 16 } else { 10 };
    let mut string_value = Handle_String_::new();
    {
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, i_isolate as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        if !BigInt::ToString(i_isolate, i_bigint, radix, kDontThrow).ToHandle_String_(&raw mut string_value) {
            // If ToString was interrupted by a termination request, clear the
            // internal termination exception from V8 so subsequent allocations do
            // not fail, but re-arm the stack guard so that termination will be
            // delivered at the next interrupt check. Reset the local TryCatch so
            // its destructor does not propagate the cleared termination to an
            // enclosing TryCatch handler.
            if Isolate::is_execution_terminating(i_isolate) {
                Isolate::clear_internal_exception(i_isolate);
                StackGuard::RequestTerminateExecution(Isolate::stack_guard(i_isolate));
            }
            TryCatch::Reset(&raw mut try_catch);
            // Retry with radix 16. Power-of-two radix conversion in the bigint
            // processor uses the linear base-case algorithm which does not check
            // InterruptRequested() and therefore cannot be interrupted.
            radix = 16;
            if !BigInt::ToString(i_isolate, i_bigint, radix, kDontThrow).ToHandle_String_(&raw mut string_value) {
                return Handle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(Isolate::factory(
                    i_isolate,
                )
                    as *mut FactoryBase_Factory));
            }
        }
    }
    if radix == 16 {
        if BigInt::IsNegative(i_bigint.op_arrow().op_arrow().op_arrow()) {
            string_value = FactoryBase_Factory::NewConsString_Handle(
                Isolate::factory(i_isolate) as *mut FactoryBase_Factory,
                FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(i_isolate) as *mut FactoryBase_Factory,
                    c"-0x".as_ptr(),
                    allocation_type::kYoung,
                ),
                Factory::NewProperSubString(
                    Isolate::factory(i_isolate),
                    DirectHandle_String_::new_String_(string_value),
                    1,
                    String_::length(string_value.op_arrow().op_arrow()),
                ),
                allocation_type::kYoung,
            )
            .ToHandleChecked();
        } else {
            string_value = FactoryBase_Factory::NewConsString_Handle(
                Isolate::factory(i_isolate) as *mut FactoryBase_Factory,
                FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(i_isolate) as *mut FactoryBase_Factory,
                    c"0x".as_ptr(),
                    allocation_type::kYoung,
                ),
                string_value,
                allocation_type::kYoung,
            )
            .ToHandleChecked();
        }
    }
    string_value
}

pub unsafe fn GetBigIntStringValue(
    isolate: *mut crate::include::v8_isolate::Isolate,
    bigint: Local_BigInt,
) -> Local_String_ {
    let i_isolate = isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
    let i_bigint = Utils::OpenDirectHandle_BigInt_ptr(Local_BigInt::op_deref(&raw const bigint), false);
    let string_value = DirectHandle_String_::new_String_(GetBigIntStringPresentationHandle(i_isolate, i_bigint));
    Utils::ToLocal_DirectHandle_String_(string_value)
}

pub unsafe fn GetBigIntDescription(
    isolate: *mut crate::include::v8_isolate::Isolate,
    bigint: Local_BigInt,
) -> Local_String_ {
    let i_isolate = isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
    let i_bigint = Utils::OpenDirectHandle_BigInt_ptr(Local_BigInt::op_deref(&raw const bigint), false);
    let string_value = GetBigIntStringPresentationHandle(i_isolate, i_bigint);
    let description = DirectHandle_String_::new_String_(
        FactoryBase_Factory::NewConsString_Handle_String__6b13(
            Isolate::factory(i_isolate) as *mut FactoryBase_Factory,
            string_value,
            FactoryBase_Factory::n_string(Isolate::factory(i_isolate) as *mut FactoryBase_Factory),
            allocation_type::kYoung,
        )
        .ToHandleChecked(),
    );
    Utils::ToLocal_DirectHandle_String_(description)
}

pub unsafe fn GetDateDescription(date: Local_Date) -> Local_String_ {
    let receiver = Utils::OpenDirectHandle_Object_ptr(Local_Date::op_deref(&raw const date) as *const Object, false);
    let jsdate = Cast_JSDate_JSReceiver_DirectHandle(receiver, SourceLocation::CurrentIfDebug());
    let i_isolate = Isolate::Current();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
    rt::large!(buffer, SmallVector_i8_128);
    ToDateString(
        buffer,
        JSDate::value(jsdate.op_arrow().op_arrow().op_arrow()),
        Isolate::date_cache(i_isolate),
        to_date_string_mode::kLocalDateAndTime,
    );
    let _buffer = rt::guard(buffer);
    Utils::ToLocal_Handle_String_(
        Factory::NewStringFromUtf8(
            Isolate::factory(i_isolate),
            string_view::new_i8_ptr_usize(SmallVector_i8_128::data(buffer), SmallVector_i8_128::size(buffer)),
            allocation_type::kYoung,
        )
        .ToHandleChecked(),
    )
}

pub unsafe fn GetFunctionDescription(function: Local_Function) -> Local_String_ {
    let receiver = Utils::OpenHandle_Function_ptr(Local_Function::op_deref(&raw const function), false);
    let i_isolate = Isolate::Current();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
    if IsJSBoundFunction_Tagged_HeapObject(receiver.op_deref().base) {
        return Utils::ToLocal_DirectHandle_String_(JSBoundFunction::ToString(
            i_isolate,
            DirectHandle_JSBoundFunction::new_JSBoundFunction(Cast_JSBoundFunction_1e8e(
                receiver,
                SourceLocation::CurrentIfDebug(),
            )),
        ));
    }
    if IsJSFunction_Tagged_HeapObject(receiver.op_deref().base) {
        let js_function = Cast_JSFunction_JSReceiver_Handle(receiver, SourceLocation::CurrentIfDebug());
        if SharedFunctionInfo::HasWasmExportedFunctionData(
            JSFunction::shared(js_function.op_arrow().op_arrow()).op_arrow(),
            IsolateForSandbox::new_Isolate(i_isolate),
        ) {
            let function_data = DirectHandle_WasmExportedFunctionData::new(
                SharedFunctionInfo::wasm_exported_function_data(
                    JSFunction::shared(js_function.op_arrow().op_arrow()).op_arrow(),
                ),
                i_isolate,
            );
            let func_index = WasmExportedFunctionData::function_index(function_data.op_arrow().op_arrow().op_arrow());
            let instance_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
                WasmExportedFunctionData::instance_data(function_data.op_arrow().op_arrow().op_arrow()),
                i_isolate,
            );
            let debug_name = GetWasmFunctionDebugName(i_isolate, instance_data, func_index as u32);
            let mut builder = rt::room!(IncrementalStringBuilder);
            IncrementalStringBuilder::ctor(&raw mut builder, i_isolate);
            IncrementalStringBuilder::AppendCStringLiteral_10(
                &raw mut builder,
                c"function ".as_ptr() as *const [i8; 10],
            );
            IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut builder, debug_name);
            IncrementalStringBuilder::AppendCStringLiteral_21(
                &raw mut builder,
                c"() { [native code] }".as_ptr() as *const [i8; 21],
            );
            return Utils::ToLocal_DirectHandle_String_(
                IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).ToHandleChecked(),
            );
        }
        let mut fun_str = DirectHandle_String_::new();
        if JSFunction::ToString(i_isolate, DirectHandle_JSFunction::new_JSFunction(js_function), kDontThrow)
            .ToHandle_String_(&raw mut fun_str)
        {
            return Utils::ToLocal_DirectHandle_String_(fun_str);
        }
    }
    Utils::ToLocal_Handle_InternalizedString(FactoryBase_Factory::function_native_code_string(Isolate::factory(
        i_isolate,
    )
        as *mut FactoryBase_Factory))
}

pub unsafe fn SetBreakOnNextFunctionCall(isolate: *mut crate::include::v8_isolate::Isolate) {
    let i_isolate = isolate as *mut Isolate;
    Debug::SetBreakOnNextFunctionCall(Isolate::debug(i_isolate));
}

pub unsafe fn ClearBreakOnNextFunctionCall(isolate: *mut crate::include::v8_isolate::Isolate) {
    let i_isolate = isolate as *mut Isolate;
    Debug::ClearBreakOnNextFunctionCall(Isolate::debug(i_isolate));
}

pub unsafe fn GetInternalProperties(
    v8_isolate: *mut crate::include::v8_isolate::Isolate,
    value: Local_Value,
) -> MaybeLocal_Array {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    let val = Utils::OpenDirectHandle_Data_ptr(Local_Value::op_deref(&raw const value) as *const Data, false);
    let mut result = DirectHandle_JSArray::new();
    if !Runtime::GetInternalProperties(isolate, val).ToHandle_JSArray(&raw mut result) {
        return MaybeLocal_Array::new();
    }
    MaybeLocal_Array::new_Array(Utils::ToLocal_DirectHandle_JSArray(result))
}

pub unsafe fn ForEachContextLocal(
    isolate: *mut Isolate,
    context: DirectHandle_Context,
    var_mode_filter: *const __Cr_function_fn_0a5e4,
    flag_filter: *const __Cr_function_fn_b63eb,
    context_local_it: *const __Cr_function_fn_ecf85,
) {
    let scope_info = DirectHandle_ScopeInfo::new_Tagged_ScopeInfo_Isolate_ptr(
        Context::scope_info(context.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    let range_1 = ScopeInfo::IterateLocalNames(scope_info);
    let mut begin_1 = ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo::begin(&raw const range_1);
    let end_1 = ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo::end(&raw const range_1);
    while internal_op_ne_Iterator__ref_Iterator__ref_0e936(begin_1, end_1) {
        'next: {
            let it = ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_::op_deref(&raw const begin_1);
            let name = Handle_String_::new_Tagged_String__Isolate_ptr(
                ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_::name(it),
                isolate,
            );
            let mode = ScopeInfo::ContextLocalMode(
                scope_info.op_arrow().op_arrow().op_arrow(),
                ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_::index(it),
            );
            if !__Cr_function_fn_0a5e4::call(var_mode_filter, mode) {
                break 'next;
            }
            let flag = ScopeInfo::ContextLocalIsStaticFlag(
                scope_info.op_arrow().op_arrow().op_arrow(),
                ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_::index(it),
            );
            if !__Cr_function_fn_b63eb::call(flag_filter, flag) {
                break 'next;
            }
            let context_index: i32 = ScopeInfo::ContextHeaderLength(scope_info.op_arrow().op_arrow().op_arrow())
                .wrapping_add(ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_::index(it));
            let slot_value = Handle_Object::new_Tagged_Object_Isolate_ptr(
                Context::GetNoCell(context.op_arrow().op_arrow().op_arrow(), context_index),
                isolate,
            );
            __Cr_function_fn_ecf85::call(context_local_it, mode, name, slot_value);
        }
        ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn GetPrivateMembers(
    context: Local_Context,
    object: Local_Object,
    filter: i32,
    mut names_out: *mut LocalVector_Value,
    mut values_out: *mut LocalVector_Value,
) -> bool {
    let isolate = Isolate::Current();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    let include_methods: bool = (filter & private_member_filter::kPrivateMethods) != 0;
    let include_fields: bool = (filter & private_member_filter::kPrivateFields) != 0;
    let include_accessors: bool = (filter & private_member_filter::kPrivateAccessors) != 0;
    let include_methods_or_accessors: bool = include_methods || include_accessors;
    let var_mode_filter: Option<unsafe fn(VariableMode) -> bool> = if include_methods {
        if include_accessors { Some(IsPrivateMethodOrAccessorVariableMode) } else { Some(IsPrivateMethodVariableMode) }
    } else {
        Some(IsPrivateAccessorVariableMode)
    };
    let instance_filter = GetPrivateMembers_Lambda_292 { _empty: 0 };
    let static_filter = GetPrivateMembers_Lambda_295 { _empty: 0 };
    let receiver = Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const object), false);
    let key_filter: PropertyFilter = PRIVATE_NAMES_ONLY;
    let mut keys = DirectHandle_FixedArray::new();
    if !KeyAccumulator::GetKeys_Isolate_ptr(
        isolate,
        receiver,
        key_collection_mode::kOwnOnly,
        key_filter,
        get_keys_conversion::kConvertToString,
        false,
        false,
    )
    .To_FixedArray_DirectHandle_FixedArray_ptr(&raw mut keys)
    {
        return false;
    }
    // Estimate number of private fields and private instance methods/accessors.
    let mut private_entries_count: i32 = 0;
    let count_private_entry = GetPrivateMembers_Lambda_314 { private_entries_count: &raw mut private_entries_count };
    let keys_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*keys.op_arrow().op_arrow().op_arrow()).base.base,
    ));
    for i in 0..keys_len {
        // Exclude the private brand symbols.
        let key = DirectHandle_Symbol::new_Tagged_Symbol(
            Cast_Symbol_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    keys.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        if Symbol::is_private_brand(key.op_arrow().op_arrow().op_arrow()) {
            if include_methods_or_accessors {
                let mut value = DirectHandle_Object::new();
                if !crate::src::objects::objects::Object::GetProperty_Isolate_ptr(
                    isolate,
                    DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
                    DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key),
                )
                .To_Object_DirectHandle_Object_ptr(&raw mut value)
                {
                    return false;
                }
                let value_context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
                    Cast_Context_Object_Tagged(value.op_deref(), SourceLocation::CurrentIfDebug()),
                    isolate,
                );
                {
                    rt::large_temp!(t_1, __Cr_function_fn_0a5e4);
                    rt::large_temp!(t_2, __Cr_function_fn_b63eb);
                    rt::large_temp!(t_3, __Cr_function_fn_ecf85);
                    __Cr_function_fn_0a5e4::ctor_fn_void(t_1.p(), var_mode_filter);
                    ForEachContextLocal(
                        isolate,
                        value_context,
                        t_1.live(),
                        {
                            __Cr_function_fn_b63eb::__Cr_ctor_Lambda_void_Lambda_647_d3a0c(t_2.p(), instance_filter);
                            t_2.live()
                        },
                        {
                            __Cr_function_fn_ecf85::__Cr_ctor_Lambda_void_Lambda_647_9863b(
                                t_3.p(),
                                count_private_entry,
                            );
                            t_3.live()
                        },
                    );
                }
            }
        } else if include_fields {
            private_entries_count = private_entries_count.wrapping_add(1);
        }
    }
    // Estimate number of static private methods/accessors for classes.
    let mut has_static_private_methods_or_accessors: bool = false;
    if include_methods_or_accessors {
        if IsJSFunction_Tagged_HeapObject(receiver.op_deref().base) {
            let func = DirectHandle_JSFunction::new_Tagged_JSFunction(
                Cast_JSFunction_JSReceiver_Tagged(receiver.op_deref(), SourceLocation::CurrentIfDebug()),
                isolate,
            );
            let shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
                JSFunction::shared(func.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            if SharedFunctionInfo::is_class_constructor(shared.op_arrow().op_arrow().op_arrow())
                && SharedFunctionInfo::has_static_private_methods_or_accessors(shared.op_arrow().op_arrow().op_arrow())
            {
                has_static_private_methods_or_accessors = true;
                let func_context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
                    JSFunction::context(func.op_arrow().op_arrow().op_arrow()),
                    isolate,
                );
                {
                    rt::large_temp!(t_4, __Cr_function_fn_0a5e4);
                    rt::large_temp!(t_5, __Cr_function_fn_b63eb);
                    rt::large_temp!(t_6, __Cr_function_fn_ecf85);
                    __Cr_function_fn_0a5e4::ctor_fn_void(t_4.p(), var_mode_filter);
                    ForEachContextLocal(
                        isolate,
                        func_context,
                        t_4.live(),
                        {
                            __Cr_function_fn_b63eb::__Cr_ctor_Lambda_void_Lambda_647_aa9e1(t_5.p(), static_filter);
                            t_5.live()
                        },
                        {
                            __Cr_function_fn_ecf85::__Cr_ctor_Lambda_void_Lambda_647_9863b(
                                t_6.p(),
                                count_private_entry,
                            );
                            t_6.live()
                        },
                    );
                }
            }
        }
    }
    LocalVector_Value::reserve(names_out, private_entries_count as usize);
    LocalVector_Value::reserve(values_out, private_entries_count as usize);
    let add_private_entry =
        GetPrivateMembers_Lambda_359 { names_out: &raw mut names_out, values_out: &raw mut values_out };
    if has_static_private_methods_or_accessors {
        let receiver_context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
            JSFunction::context(
                Cast_JSFunction_JSReceiver_Tagged(receiver.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            ),
            isolate,
        );
        {
            rt::large_temp!(t_7, __Cr_function_fn_0a5e4);
            rt::large_temp!(t_8, __Cr_function_fn_b63eb);
            rt::large_temp!(t_9, __Cr_function_fn_ecf85);
            __Cr_function_fn_0a5e4::ctor_fn_void(t_7.p(), var_mode_filter);
            ForEachContextLocal(
                isolate,
                receiver_context,
                t_7.live(),
                {
                    __Cr_function_fn_b63eb::__Cr_ctor_Lambda_void_Lambda_647_aa9e1(t_8.p(), static_filter);
                    t_8.live()
                },
                {
                    __Cr_function_fn_ecf85::__Cr_ctor_Lambda_void_Lambda_647_f9563(t_9.p(), add_private_entry);
                    t_9.live()
                },
            );
        }
    }
    for i in 0..keys_len {
        let obj_key = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::get(
                keys.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            isolate,
        );
        let key = DirectHandle_Symbol::new_Tagged_Symbol(
            Cast_Symbol_Object_Tagged(obj_key.op_deref(), SourceLocation::CurrentIfDebug()),
            isolate,
        );
        rt::check!(
            Symbol::is_any_private_name(key.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"key->is_any_private_name()"
        );
        let mut value = DirectHandle_Object::new();
        if !crate::src::objects::objects::Object::GetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut value)
        {
            return false;
        }
        if Symbol::is_private_brand(key.op_arrow().op_arrow().op_arrow()) {
            if include_methods_or_accessors {
                let value_context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
                    Cast_Context_Object_Tagged(value.op_deref(), SourceLocation::CurrentIfDebug()),
                    isolate,
                );
                {
                    rt::large_temp!(t_10, __Cr_function_fn_0a5e4);
                    rt::large_temp!(t_11, __Cr_function_fn_b63eb);
                    rt::large_temp!(t_12, __Cr_function_fn_ecf85);
                    __Cr_function_fn_0a5e4::ctor_fn_void(t_10.p(), var_mode_filter);
                    ForEachContextLocal(
                        isolate,
                        value_context,
                        t_10.live(),
                        {
                            __Cr_function_fn_b63eb::__Cr_ctor_Lambda_void_Lambda_647_d3a0c(t_11.p(), instance_filter);
                            t_11.live()
                        },
                        {
                            __Cr_function_fn_ecf85::__Cr_ctor_Lambda_void_Lambda_647_f9563(t_12.p(), add_private_entry);
                            t_12.live()
                        },
                    );
                }
            }
        } else if include_fields {
            let name = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
                Cast_String__c240(
                    Symbol::description(
                        Cast_Symbol_Symbol_Tagged(key.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            LocalVector_Value::push_back(
                names_out,
                Local_Value::new_String_(Utils::ToLocal_DirectHandle_String_(name)),
            );
            LocalVector_Value::push_back(values_out, Utils::ToLocal_DirectHandle_Object(value));
        }
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPrivateMembers_Lambda_292 {
    pub _empty: u8,
}

impl GetPrivateMembers_Lambda_292 {
    #[inline]
    pub unsafe fn call(this: *const Self, flag: IsStaticFlag) -> bool { flag == is_static_flag::kNotStatic }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPrivateMembers_Lambda_295 {
    pub _empty: u8,
}

impl GetPrivateMembers_Lambda_295 {
    #[inline]
    pub unsafe fn call(this: *const Self, flag: IsStaticFlag) -> bool { flag == is_static_flag::kStatic }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPrivateMembers_Lambda_314 {
    pub private_entries_count: *mut i32,
}

impl GetPrivateMembers_Lambda_314 {
    #[inline]
    pub unsafe fn call(this: *const Self, mode: VariableMode, p2: DirectHandle_String_, p3: DirectHandle_Object) {
        *(*this).private_entries_count = (*(*this).private_entries_count).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPrivateMembers_Lambda_359 {
    pub names_out: *mut *mut LocalVector_Value,
    pub values_out: *mut *mut LocalVector_Value,
}

impl GetPrivateMembers_Lambda_359 {
    #[inline]
    pub unsafe fn call(this: *const Self, mode: VariableMode, name: DirectHandle_String_, value: DirectHandle_Object) {
        LocalVector_Value::push_back(
            *(*this).names_out,
            Local_Value::new_String_(Utils::ToLocal_DirectHandle_String_(name)),
        );
        LocalVector_Value::push_back(*(*this).values_out, Utils::ToLocal_DirectHandle_Object(value));
    }
}

pub unsafe fn GetCreationContext(value: Local_Object) -> MaybeLocal_Context {
    if IsJSGlobalProxy_Tagged_HeapObject(
        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const value), false).op_deref().base,
    ) {
        return MaybeLocal_Context::new();
    }
    Object::GetCreationContext(Local_Object::op_arrow(&raw const value))
}

pub unsafe fn ChangeBreakOnException(isolate: *mut crate::include::v8_isolate::Isolate, type_: ExceptionBreakState) {
    let i_isolate = isolate as *mut Isolate;
    Debug::ChangeBreakOnException(
        Isolate::debug(i_isolate),
        BreakCaughtException,
        type_ as i32 == BreakOnCaughtException as i32 || type_ as i32 == BreakOnAnyException as i32,
    );
    Debug::ChangeBreakOnException(
        Isolate::debug(i_isolate),
        BreakUncaughtException,
        type_ as i32 == BreakOnUncaughtException as i32 || type_ as i32 == BreakOnAnyException as i32,
    );
}

pub unsafe fn SetBreakPointsActive(v8_isolate: *mut crate::include::v8_isolate::Isolate, is_active: bool) {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    Debug::set_break_points_active(Isolate::debug(isolate), is_active);
}

pub unsafe fn PrepareStep(
    v8_isolate: *mut crate::include::v8_isolate::Isolate,
    action: StepAction,
    enter_functions: bool,
) {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8BasicScope::new(isolate));
    rt::check!(
        Debug::CheckExecutionState(Isolate::debug(isolate)),
        V8_Fatal,
        c"isolate->debug()->CheckExecutionState()"
    );
    // Clear all current stepping setup.
    Debug::ClearStepping(Isolate::debug(isolate));
    // Prepare step.
    Debug::set_step_over_enters_functions(Isolate::debug(isolate), action as i32 == StepOver as i32 && enter_functions);
    Debug::PrepareStep(Isolate::debug(isolate), action as crate::src::debug::debug::StepAction);
}

pub unsafe fn PrepareRestartFrame(v8_isolate: *mut crate::include::v8_isolate::Isolate, callFrameOrdinal: i32) -> bool {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8BasicScope::new(isolate));
    rt::check!(
        Debug::CheckExecutionState(Isolate::debug(isolate)),
        V8_Fatal,
        c"isolate->debug()->CheckExecutionState()"
    );
    rt::large!(it, DebugStackTraceIterator);
    DebugStackTraceIterator::ctor(it, isolate, callFrameOrdinal);
    let _it = rt::guard(it);
    if DebugStackTraceIterator::Done(it) || !DebugStackTraceIterator::CanBeRestarted(it) {
        return false;
    }
    // Clear all current stepping setup.
    Debug::ClearStepping(Isolate::debug(isolate));
    Debug::set_step_over_enters_functions(Isolate::debug(isolate), false);
    DebugStackTraceIterator::PrepareRestart(it);
    true
}

pub unsafe fn ClearStepping(v8_isolate: *mut crate::include::v8_isolate::Isolate) {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    // Clear all current stepping setup.
    Debug::ClearStepping(Isolate::debug(isolate));
    Debug::set_step_over_enters_functions(Isolate::debug(isolate), false);
}

pub unsafe fn BreakRightNow(v8_isolate: *mut crate::include::v8_isolate::Isolate, break_reasons: BreakReasons) -> bool {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8BasicScope::new(isolate));
    let delivered = Debug::HandleDebugBreak(Isolate::debug(isolate), kIgnoreIfAllFramesBlackboxed, break_reasons);
    if Debug::IsRestartFrameScheduled(Isolate::debug(isolate)) {
        Isolate::TerminateExecution(isolate);
    }
    delivered
}

pub unsafe fn SetTerminateOnResume(v8_isolate: *mut crate::include::v8_isolate::Isolate) {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    Debug::SetTerminateOnResume(Isolate::debug(isolate));
}

pub unsafe fn CanBreakProgram(v8_isolate: *mut crate::include::v8_isolate::Isolate) -> bool {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8BasicScope::new(isolate));
    !Debug::AllFramesOnStackAreBlackboxed(Isolate::debug(isolate))
}

impl ScriptSource {
    pub unsafe fn Length(this: *const Self) -> usize {
        let source = Utils::OpenDirectHandle_ScriptSource_ptr(this, false);
        if IsString_Tagged_HeapObject(source.op_deref()) {
            return String_::length(
                Cast_String__HeapObject_DirectHandle(source, SourceLocation::CurrentIfDebug())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
            ) as usize;
        }
        Self::Size(this)
    }

    pub unsafe fn Size(this: *const Self) -> usize {
        let source = Utils::OpenDirectHandle_ScriptSource_ptr(this, false);
        if Is_b868(source.op_deref()) {
            return NativeModule::wire_bytes(CppGCManaged_NativeModule_Ptr::op_arrow(
                &mut rt::scoped(CppGCManaged_NativeModule::ptr(
                    Cast_3c7b(source.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                ))
                .0,
            ))
            .size();
        }
        if !IsString_Tagged_HeapObject(source.op_deref()) {
            return 0;
        }
        let string = Cast_String__HeapObject_DirectHandle(source, SourceLocation::CurrentIfDebug());
        String_::length(string.op_arrow().op_arrow().op_arrow()).wrapping_mul(if String_::IsTwoByteRepresentation(
            string.op_arrow().op_arrow().op_arrow(),
        ) {
            2i32
        } else {
            1i32
        } as u32) as usize
    }

    pub unsafe fn JavaScriptCode(this: *const Self) -> MaybeLocal_String_ {
        let source = Utils::OpenDirectHandle_ScriptSource_ptr(this, false);
        if !IsString_Tagged_HeapObject(source.op_deref()) {
            return MaybeLocal_String_::new();
        }
        MaybeLocal_String_::new_String_(Utils::ToLocal_DirectHandle_String_(Cast_String__HeapObject_DirectHandle(
            source,
            SourceLocation::CurrentIfDebug(),
        )))
    }

    pub unsafe fn GetWasmBytecode(ret: *mut Maybe_vector_u8, this: *const Self, max_size: usize) {
        let source = Utils::OpenDirectHandle_ScriptSource_ptr(this, false);
        if !Is_b868(source.op_deref()) {
            *ret = Maybe_vector_u8::new();
            return;
        }
        let mut ptr =
            CppGCManaged_NativeModule::ptr(Cast_3c7b(source.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow());
        let _ptr = rt::guard(&raw mut ptr);
        let wire_bytes = NativeModule::wire_bytes(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut ptr));
        if wire_bytes.size() > max_size {
            Just_vector_u8(ret, &mut rt::scoped(vector_u8::new()).0);
            return;
        }
        {
            rt::temp!(t_1, vector_u8);
            vector_u8::ctor_const_u8_ptr_0(t_1.p(), wire_bytes.begin(), wire_bytes.end());
            Just_vector_u8(ret, t_1.live());
        }
    }
}

impl Script {
    pub unsafe fn OriginOptions(this: *const Self) -> ScriptOriginOptions {
        crate::src::objects::script::Script::origin_options(
            Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this, false).op_arrow().op_arrow().op_arrow(),
        )
    }

    pub unsafe fn WasCompiled(this: *const Self) -> bool {
        crate::src::objects::script::Script::compilation_state(
            Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this, false).op_arrow().op_arrow().op_arrow(),
        ) == script_compilation_state::kCompiled
    }

    pub unsafe fn IsEmbedded(this: *const Self) -> bool {
        crate::src::objects::script::Script::is_embedded(
            Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this, false).op_arrow().op_arrow().op_arrow(),
        )
    }

    pub unsafe fn Id(this: *const Self) -> i32 {
        crate::src::objects::script::Script::id(
            Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this, false).op_arrow().op_arrow().op_arrow(),
        )
    }

    pub unsafe fn StartLine(this: *const Self) -> i32 {
        crate::src::objects::script::Script::line_offset(
            Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this, false).op_arrow().op_arrow().op_arrow(),
        )
    }

    pub unsafe fn StartColumn(this: *const Self) -> i32 {
        crate::src::objects::script::Script::column_offset(
            Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this, false).op_arrow().op_arrow().op_arrow(),
        )
    }

    pub unsafe fn EndLine(this: *const Self) -> i32 {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this, false);
        if crate::src::objects::script::Script::type_(script.op_arrow().op_arrow().op_arrow()) == script_type::kWasm {
            return 0;
        }
        if !IsString_Tagged_HeapObject(
            crate::src::objects::script::Script::source(script.op_arrow().op_arrow().op_arrow()).base,
        ) {
            return crate::src::objects::script::Script::line_offset(script.op_arrow().op_arrow().op_arrow());
        }
        let isolate = Isolate::Current();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut info = Script_PositionInfo::new();
        crate::src::objects::script::Script::GetPositionInfo_DirectHandle_Script(
            script,
            String_::length(
                Cast_String__c240(
                    crate::src::objects::script::Script::source(script.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ) as i32,
            &raw mut info,
            script_offset_flag::kWithOffset,
        );
        info.line
    }

    pub unsafe fn EndColumn(this: *const Self) -> i32 {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this, false);
        if crate::src::objects::script::Script::type_(script.op_arrow().op_arrow().op_arrow()) == script_type::kWasm {
            return NativeModule::wire_bytes(CppGCManaged_NativeModule_Ptr::op_arrow(
                &mut rt::scoped(crate::src::objects::script::Script::wasm_native_module(
                    script.op_arrow().op_arrow().op_arrow(),
                ))
                .0,
            ))
            .length();
        }
        if !IsString_Tagged_HeapObject(
            crate::src::objects::script::Script::source(script.op_arrow().op_arrow().op_arrow()).base,
        ) {
            return crate::src::objects::script::Script::column_offset(script.op_arrow().op_arrow().op_arrow());
        }
        let isolate = Isolate::Current();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut info = Script_PositionInfo::new();
        crate::src::objects::script::Script::GetPositionInfo_DirectHandle_Script(
            script,
            String_::length(
                Cast_String__c240(
                    crate::src::objects::script::Script::source(script.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ) as i32,
            &raw mut info,
            script_offset_flag::kWithOffset,
        );
        info.column
    }

    pub unsafe fn Name(this: *const Self) -> MaybeLocal_String_ {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this, false);
        let isolate = Isolate::Current();
        let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            crate::src::objects::script::Script::name(script.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        if !IsString(value.op_deref()) {
            return MaybeLocal_String_::new();
        }
        MaybeLocal_String_::new_String_(Utils::ToLocal_DirectHandle_String_(Cast_String__Object_DirectHandle(
            value,
            SourceLocation::CurrentIfDebug(),
        )))
    }

    pub unsafe fn SourceURL(this: *const Self) -> MaybeLocal_String_ {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this, false);
        let isolate = Isolate::Current();
        let value = DirectHandle_PrimitiveHeapObject::new_Tagged_PrimitiveHeapObject(
            Tagged_PrimitiveHeapObject::new_Union_String__Undefined(crate::src::objects::script::Script::source_url(
                script.op_arrow().op_arrow().op_arrow(),
            )),
            isolate,
        );
        if !IsString_Tagged_HeapObject(value.op_deref().base) {
            return MaybeLocal_String_::new();
        }
        MaybeLocal_String_::new_String_(Utils::ToLocal_DirectHandle_String_(Cast_String__8577(
            value,
            SourceLocation::CurrentIfDebug(),
        )))
    }

    pub unsafe fn SourceMappingURL(this: *const Self) -> MaybeLocal_String_ {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this, false);
        let isolate = Isolate::Current();
        let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            crate::src::objects::script::Script::source_mapping_url(script.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        if !IsString(value.op_deref()) {
            return MaybeLocal_String_::new();
        }
        MaybeLocal_String_::new_String_(Utils::ToLocal_DirectHandle_String_(Cast_String__Object_DirectHandle(
            value,
            SourceLocation::CurrentIfDebug(),
        )))
    }

    pub unsafe fn DebugId(this: *const Self) -> MaybeLocal_String_ {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this, false);
        let isolate = Isolate::Current();
        let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                crate::src::objects::script::Script::debug_id(script.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            isolate,
        );
        if !IsString(value.op_deref()) {
            return MaybeLocal_String_::new();
        }
        MaybeLocal_String_::new_String_(Utils::ToLocal_DirectHandle_String_(Cast_String__Object_DirectHandle(
            value,
            SourceLocation::CurrentIfDebug(),
        )))
    }

    pub unsafe fn GetSha256Hash(this: *const Self) -> MaybeLocal_String_ {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this, false);
        let isolate = Isolate::Current();
        let value = crate::src::objects::script::Script::GetScriptHash(isolate, script, true);
        MaybeLocal_String_::new_String_(Utils::ToLocal_DirectHandle_String_(value))
    }

    pub unsafe fn Source(this: *const Self) -> Local_ScriptSource {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this, false);
        let isolate = Isolate::Current();
        if crate::src::objects::script::Script::type_(script.op_arrow().op_arrow().op_arrow()) == script_type::kWasm {
            let wasm_native_module = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                crate::src::objects::script::Script::wasm_managed_native_module(
                    script.op_arrow().op_arrow().op_arrow(),
                ),
                isolate,
            );
            return Utils::Convert_Object_ScriptSource(wasm_native_module);
        }
        let source = DirectHandle_PrimitiveHeapObject::new_Tagged_PrimitiveHeapObject(
            Tagged_PrimitiveHeapObject::new_Union_String__Undefined(crate::src::objects::script::Script::source(
                script.op_arrow().op_arrow().op_arrow(),
            )),
            isolate,
        );
        Utils::Convert_PrimitiveHeapObject_ScriptSource(source)
    }

    pub unsafe fn IsWasm(this: *const Self) -> bool {
        crate::src::objects::script::Script::type_(
            Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this, false).op_arrow().op_arrow().op_arrow(),
        ) == script_type::kWasm
    }

    pub unsafe fn IsModule(this: *const Self) -> bool {
        crate::src::objects::script::Script::origin_options(
            Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this, false).op_arrow().op_arrow().op_arrow(),
        )
        .IsModule()
    }
}

pub unsafe fn GetSmiValue(array: DirectHandle_FixedArray, index: i32) -> i32 {
    Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
        array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
        index as u32,
    ))
}

pub unsafe fn CompareBreakLocation(loc1: *const BreakLocation, loc2: *const BreakLocation) -> bool {
    BreakLocation::position(loc1) < BreakLocation::position(loc2)
}

impl Script {
    pub unsafe fn GetPossibleBreakpoints(
        this: *const Self,
        start: *const Location,
        end: *const Location,
        restrict_to_function: bool,
        locations: *mut __Cr_vector_BreakLocation_10815,
    ) -> bool {
        rt::check!(!Location::IsEmpty(start), V8_Fatal, c"!start.IsEmpty()");
        let script = Utils::v8_OpenHandle_Script_ptr_bool_34e7b(this, false);
        if crate::src::objects::script::Script::type_(script.op_arrow().op_arrow()) == script_type::kWasm {
            let mut native_module =
                crate::src::objects::script::Script::wasm_native_module(script.op_arrow().op_arrow());
            let _native_module = rt::guard(&raw mut native_module);
            return crate::src::wasm::wasm_objects::WasmScript::GetPossibleBreakpoints(
                CppGCManaged_NativeModule_Ptr::raw(&raw mut native_module),
                start,
                end,
                locations,
            );
        }
        let isolate = Isolate::Current();
        let mut start_offset: i32 = 0;
        let mut end_offset: i32 = 0;
        if !Maybe_i32::To(
            &Self::GetSourceOffset(this, start, script_get_source_offset_mode::kClamp),
            &raw mut start_offset,
        ) {
            return false;
        }
        if Location::IsEmpty(end) {
            end_offset = i32::MAX;
        } else if !Maybe_i32::To(
            &Self::GetSourceOffset(this, end, script_get_source_offset_mode::kClamp),
            &raw mut end_offset,
        ) {
            return false;
        }
        if start_offset >= end_offset {
            return true;
        }
        let mut v8_locations = __Cr_vector_BreakLocation_dc3ae::new();
        let _v8_locations = rt::guard(&raw mut v8_locations);
        if !Debug::GetPossibleBreakpoints(
            Isolate::debug(isolate),
            script,
            start_offset,
            end_offset,
            restrict_to_function,
            &raw mut v8_locations,
        ) {
            return false;
        }
        sort___wrap_iter_BreakLocation_ptr_fn(
            __Cr_vector_BreakLocation_dc3ae::begin(&raw mut v8_locations),
            __Cr_vector_BreakLocation_dc3ae::end(&raw mut v8_locations),
            Some(CompareBreakLocation),
        );
        for v8_location in rt::each(
            __Cr_vector_BreakLocation_dc3ae::begin(&raw mut v8_locations).__i_,
            __Cr_vector_BreakLocation_dc3ae::end(&raw mut v8_locations).__i_,
        ) {
            let location = Self::GetSourceLocation(this, BreakLocation::position(v8_location));
            __Cr_vector_BreakLocation_10815::emplace_back_i32_i32_BreakLocationType(
                locations,
                &mut Location::GetLineNumber(&raw const location),
                &mut Location::GetColumnNumber(&raw const location),
                &mut BreakLocation::type_(v8_location),
            );
        }
        true
    }

    pub unsafe fn GetSourceOffset(
        this: *const Self,
        location: *const Location,
        mode: Script_GetSourceOffsetMode,
    ) -> Maybe_i32 {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this, false);
        if crate::src::objects::script::Script::type_(script.op_arrow().op_arrow().op_arrow()) == script_type::kWasm {
            return if Location::GetLineNumber(location) == 0 {
                Just_i32_148(Location::GetColumnNumber(location))
            } else {
                Nothing_i32()
            };
        }
        let mut line = Location::GetLineNumber(location);
        let mut column = Location::GetColumnNumber(location);
        if !crate::src::objects::script::Script::HasSourceURLComment(script.op_arrow().op_arrow().op_arrow()) {
            // Line/column number for inline <script>s with sourceURL annotation
            // are supposed to be related to the <script> tag, otherwise they
            // are relative to the parent file. Keep this in sync with the logic
            // in GetSourceLocation() below.
            line = line.wrapping_sub(crate::src::objects::script::Script::line_offset(
                script.op_arrow().op_arrow().op_arrow(),
            ));
            if line == 0 {
                column = column.wrapping_sub(crate::src::objects::script::Script::column_offset(
                    script.op_arrow().op_arrow().op_arrow(),
                ));
            }
        }
        let isolate = Isolate::Current();
        crate::src::objects::script::Script::InitLineEnds(isolate, script);
        let line_ends = Cast_FixedArray_a0ff(
            direct_handle_Union_Smi_FixedArray(
                crate::src::objects::script::Script::line_ends(script.op_arrow().op_arrow().op_arrow()),
                isolate,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if line < 0 {
            if mode == script_get_source_offset_mode::kClamp {
                return Just_i32_148(0);
            }
            return Maybe_i32::new();
        }
        let lines_end_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*line_ends.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        if line as u32 >= lines_end_len {
            if mode == script_get_source_offset_mode::kClamp {
                return Just_i32_148(GetSmiValue(line_ends, lines_end_len.wrapping_sub(1) as i32));
            }
            return Maybe_i32::new();
        }
        if column < 0 {
            if mode != script_get_source_offset_mode::kClamp {
                return Maybe_i32::new();
            }
            column = 0;
        }
        let mut offset = column;
        if line > 0 {
            let prev_line_end_offset = GetSmiValue(line_ends, line.wrapping_sub(1));
            offset = offset.wrapping_add(prev_line_end_offset.wrapping_add(1));
        }
        let line_end_offset = GetSmiValue(line_ends, line);
        if offset > line_end_offset {
            if (line as u32) < lines_end_len.wrapping_sub(1) || mode == script_get_source_offset_mode::kClamp {
                return Just_i32(line_end_offset);
            }
            return Maybe_i32::new();
        }
        Just_i32(offset)
    }

    pub unsafe fn GetSourceLocation(this: *const Self, offset: i32) -> Location {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this, false);
        let mut info = Script_PositionInfo::new();
        crate::src::objects::script::Script::GetPositionInfo_DirectHandle_Script(
            script,
            offset,
            &raw mut info,
            script_offset_flag::kWithOffset,
        );
        if crate::src::objects::script::Script::HasSourceURLComment(script.op_arrow().op_arrow().op_arrow()) {
            // Line/column number for inline <script>s with sourceURL annotation
            // are supposed to be related to the <script> tag, otherwise they
            // are relative to the parent file. Keep this in sync with the logic
            // in GetSourceOffset() above.
            info.line = info.line.wrapping_sub(crate::src::objects::script::Script::line_offset(
                script.op_arrow().op_arrow().op_arrow(),
            ));
            if info.line == 0 {
                info.column = info.column.wrapping_sub(crate::src::objects::script::Script::column_offset(
                    script.op_arrow().op_arrow().op_arrow(),
                ));
            }
        }
        {
            let mut v_1 = rt::room!(Location);
            Location::ctor_i32(&raw mut v_1, info.line, info.column);
            v_1
        }
    }

    pub unsafe fn SetBreakpoint(
        this: *const Self,
        condition: Local_String_,
        location: *mut Location,
        id: *mut i32,
    ) -> bool {
        let script = Utils::v8_OpenHandle_Script_ptr_bool_34e7b(this, false);
        let isolate = Isolate::Current();
        let mut offset: i32 = 0;
        if !Maybe_i32::To(
            &Self::GetSourceOffset(this, location, script_get_source_offset_mode::kStrict),
            &raw mut offset,
        ) {
            return false;
        }
        if !Debug::SetBreakPointForScript(
            Isolate::debug(isolate),
            script,
            Utils::OpenDirectHandle_String__ptr(Local_String_::op_deref(&raw const condition), false),
            &raw mut offset,
            id,
        ) {
            return false;
        }
        Location::op_assign(location, &mut Self::GetSourceLocation(this, offset));
        true
    }

    pub unsafe fn SetInstrumentationBreakpoint(this: *const Self, id: *mut i32) -> bool {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this, false);
        let isolate = Isolate::Current();
        if crate::src::objects::script::Script::type_(script.op_arrow().op_arrow().op_arrow()) == script_type::kWasm {
            Debug::SetInstrumentationBreakpointForWasmScript(Isolate::debug(isolate), script, id);
            return true;
        }
        let mut it = rt::room!(SharedFunctionInfo_ScriptIterator);
        SharedFunctionInfo_ScriptIterator::ctor_Isolate_ptr(&raw mut it, isolate, script.op_deref());
        let mut sfi = SharedFunctionInfo_ScriptIterator::Next(&raw mut it);
        while !sfi.base.is_null() {
            // Node.js compiles CJS modules via ScriptCompiler::CompileFunction so that
            // module-local bindings like __filename can be injected as function
            // parameters without leaking into the global scope. The resulting Script
            // carries two SFIs: a synthetic toplevel that just returns the wrapped
            // function, and the wrapped SFI that the embedder actually invokes. For
            // such scripts we should pick the wrapped SFI.
            if if crate::src::objects::script::Script::is_wrapped(script.op_arrow().op_arrow().op_arrow()) {
                SharedFunctionInfo::is_wrapped(sfi.op_arrow())
            } else {
                SharedFunctionInfo::is_toplevel(sfi.op_arrow())
            } {
                return Debug::SetBreakpointForFunction(
                    Isolate::debug(isolate),
                    handle_SharedFunctionInfo(sfi, isolate),
                    DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase_Factory)),
                    id,
                    Debug::kInstrumentation,
                );
            }
            sfi = SharedFunctionInfo_ScriptIterator::Next(&raw mut it);
        }
        false
    }

    pub unsafe fn RemoveWasmBreakpoint(this: *mut Self, id: i32) {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this, false);
        let isolate = Isolate::Current();
        Debug::RemoveBreakpointForWasmScript(Isolate::debug(isolate), script, id);
    }
}

pub unsafe fn RemoveBreakpoint(v8_isolate: *mut crate::include::v8_isolate::Isolate, id: i32) {
    let isolate = v8_isolate as *mut Isolate;
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    Debug::RemoveBreakpoint(Isolate::debug(isolate), id);
}

pub unsafe fn GetCurrentPlatform() -> *mut Platform { V8::GetCurrentPlatform() }

pub unsafe fn ForceGarbageCollection(
    isolate: *mut crate::include::v8_isolate::Isolate,
    embedder_stack_state: EmbedderStackState,
) {
    let mut stack_scope = rt::room!(EmbedderStackStateScope);
    EmbedderStackStateScope::ctor(
        &raw mut stack_scope,
        Isolate::heap(isolate as *mut Isolate),
        embedder_stack_state_origin::kImplicitThroughTask,
        embedder_stack_state,
    );
    let _stack_scope = rt::guard(&raw mut stack_scope);
    crate::include::v8_isolate::Isolate::LowMemoryNotification(isolate);
}

impl WasmScript {
    pub unsafe fn Cast(script: *mut Script) -> *mut Self {
        rt::check!(Script::IsWasm(script), V8_Fatal, c"script->IsWasm()");
        script as *mut Self
    }
}

pub unsafe fn GetDebugSymbolType(type_: WasmDebugSymbols_Type) -> v8_Maybe_Type_d86c1 {
    match type_ {
        WasmDebugSymbols::EmbeddedDWARF => return Just_Type_148(wasm_script_debug_symbols_type::EmbeddedDWARF),
        WasmDebugSymbols::ExternalDWARF => return Just_Type_148(wasm_script_debug_symbols_type::ExternalDWARF),
        WasmDebugSymbols::SourceMap => return Just_Type_148(wasm_script_debug_symbols_type::SourceMap),
        WasmDebugSymbols::None_ => return v8_Maybe_Type_d86c1::new(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl WasmScript {
    pub unsafe fn GetDebugSymbols(ret: *mut vector_DebugSymbols, this: *const Self) {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this as *const Script, false);
        *ret = vector_DebugSymbols::new();
        let _debug_symbols = rt::guard(ret);
        let mut native_module =
            crate::src::objects::script::Script::wasm_native_module(script.op_arrow().op_arrow().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let mut symbols =
            (*NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module))).debug_symbols;
        let mut i: usize = 0;
        while i < array_WasmDebugSymbols_3::size(&raw const symbols) {
            'next: {
                let symbol: *const WasmDebugSymbols = array_WasmDebugSymbols_3::op_index(&raw mut symbols, i);
                let type_ = GetDebugSymbolType((*symbol).type_);
                if type_.IsNothing() {
                    break 'next;
                }
                let wire_bytes = ModuleWireBytes::new(NativeModule::wire_bytes(
                    CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module),
                ));
                let external_url = ModuleWireBytes::GetNameOrNull(&raw const wire_bytes, (*symbol).external_url);
                vector_DebugSymbols::push_back(
                    ret,
                    &mut WasmScript_DebugSymbols {
                        type_: v8_Maybe_Type_d86c1::FromJust(&raw const type_),
                        external_url: span_const_i8::new_Vector_const_i8_ref(external_url),
                    },
                );
            }
            i = i.wrapping_add(1);
        }
        _debug_symbols.forget();
    }

    pub unsafe fn NumFunctions(this: *const Self) -> i32 {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this as *const Script, false);
        let mut native_module =
            crate::src::objects::script::Script::wasm_native_module(script.op_arrow().op_arrow().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let module = NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
        vector_WasmFunction::size(&raw const (*module).functions) as i32
    }

    pub unsafe fn NumImportedFunctions(this: *const Self) -> i32 {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this as *const Script, false);
        let mut native_module =
            crate::src::objects::script::Script::wasm_native_module(script.op_arrow().op_arrow().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let module = NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
        (*module).num_imported_functions as i32
    }

    pub unsafe fn GetFunctionRange(this: *const Self, function_index: i32) -> pair_i32_i32 {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this as *const Script, false);
        let mut native_module =
            crate::src::objects::script::Script::wasm_native_module(script.op_arrow().op_arrow().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let module = NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
        let func: *const WasmFunction =
            vector_WasmFunction::op_index_const(&raw const (*module).functions, function_index as usize);
        make_pair_i32_i32((*func).code.offset() as i32, (*func).code.end_offset() as i32)
    }

    pub unsafe fn GetContainingFunction(this: *const Self, byte_offset: i32) -> i32 {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this as *const Script, false);
        let mut native_module =
            crate::src::objects::script::Script::wasm_native_module(script.op_arrow().op_arrow().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let module = NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
        GetContainingWasmFunction(module, byte_offset as u32)
    }

    pub unsafe fn Disassemble(
        this: *mut Self,
        collector: *mut DisassemblyCollector,
        function_body_offsets: *mut vector_i32,
    ) {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this as *const Script, false);
        let mut native_module =
            crate::src::objects::script::Script::wasm_native_module(script.op_arrow().op_arrow().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let module = NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
        let wire_bytes = ModuleWireBytes::new(NativeModule::wire_bytes(CppGCManaged_NativeModule_Ptr::op_arrow(
            &raw mut native_module,
        )));
        Disassemble_WasmModule_ptr(
            module,
            wire_bytes,
            NativeModule::GetNamesProvider(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module)),
            collector,
            function_body_offsets,
        );
    }
}

pub unsafe fn Disassemble(
    wire_bytes: Vector_const_u8,
    collector: *mut DisassemblyCollector,
    function_body_offsets: *mut vector_i32,
) {
    crate::src::wasm::wasm_disassembler::Disassemble(wire_bytes, collector, function_body_offsets);
}

impl WasmScript {
    pub unsafe fn GetFunctionHash(this: *mut Self, function_index: i32) -> u32 {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this as *const Script, false);
        let mut native_module =
            crate::src::objects::script::Script::wasm_native_module(script.op_arrow().op_arrow().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let module = NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
        let func: *const WasmFunction =
            vector_WasmFunction::op_index_const(&raw const (*module).functions, function_index as usize);
        let wire_bytes = ModuleWireBytes::new(NativeModule::wire_bytes(CppGCManaged_NativeModule_Ptr::op_arrow(
            &raw mut native_module,
        )));
        let function_bytes: Vector_const_u8 = wire_bytes.GetFunctionBytes(func);
        // TODO(herhut): Maybe also take module, name and signature into account.
        StringHasher::HashSequentialString_u8(
            function_bytes.begin(),
            function_bytes.length() as u32,
            HashSeed::Default_(),
            std::ptr::null_mut::<optional_bool>(),
        )
    }

    pub unsafe fn GetModuleBuildId(this: *const Self) -> Maybe_span_const_u8 {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this as *const Script, false);
        let mut native_module =
            crate::src::objects::script::Script::wasm_native_module(script.op_arrow().op_arrow().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let wasm_module = NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
        let build_id: *const WireBytesRef = &raw const (*wasm_module).build_id;
        if (*build_id).is_empty() {
            return Maybe_span_const_u8::new();
        }
        Just_span_const_u8(span_const_u8::new_const_u8_ptr(
            NativeModule::wire_bytes(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module))
                .begin()
                .offset((*build_id).offset() as isize),
            (*build_id).length() as usize,
        ))
    }

    pub unsafe fn CodeOffset(this: *const Self) -> i32 {
        let script = Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(this as *const Script, false);
        let mut native_module =
            crate::src::objects::script::Script::wasm_native_module(script.op_arrow().op_arrow().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let module = NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
        (*module).code.offset() as i32
    }
}

impl Location {
    pub unsafe fn ctor_i32(this: *mut Self, line_number: i32, column_number: i32) {
        (*this).line_number_ = line_number;
        (*this).column_number_ = column_number;
        (*this).is_empty_ = false;
    }

    pub unsafe fn ctor(this: *mut Self) {
        (*this).line_number_ = *Function_kLineOffsetNotFound.p();
        (*this).column_number_ = *Function_kLineOffsetNotFound.p();
        (*this).is_empty_ = true;
    }

    pub unsafe fn GetLineNumber(this: *const Self) -> i32 { (*this).line_number_ }

    pub unsafe fn GetColumnNumber(this: *const Self) -> i32 { (*this).column_number_ }

    pub unsafe fn IsEmpty(this: *const Self) -> bool { (*this).is_empty_ }
}

pub unsafe fn GetLoadedScripts(
    mut v8_isolate: *mut crate::include::v8_isolate::Isolate,
    scripts: *mut vector_Global_Script,
) {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    {
        rt::large!(iterator, Script_Iterator_);
        Script_Iterator_::ctor(iterator, isolate);
        let mut script = Script_Iterator_::Next(iterator);
        while !script.base.is_null() {
            'next: {
                if crate::src::objects::script::Script::type_(script.op_arrow()) != script_type::kNormal
                    && crate::src::objects::script::Script::type_(script.op_arrow()) != script_type::kWasm
                {
                    break 'next;
                }
                if !crate::src::objects::script::Script::HasValidSource(script.op_arrow()) {
                    break 'next;
                }
                let _handle_scope = rt::scoped(HandleScope::new(isolate));
                let script_handle = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(script, isolate);
                vector_Global_Script::emplace_back_Isolate_ptr_ref_Local_Script(
                    scripts,
                    &raw mut v8_isolate,
                    &mut v8_ToApiHandle_Script_DirectHandle_Object_315_a5df6(
                        DirectHandle_Object::new_Script_DirectHandle_Script(script_handle),
                    ),
                );
            }
            script = Script_Iterator_::Next(iterator);
        }
    }
}

pub unsafe fn GetContextScripts(
    v8_isolate: *mut crate::include::v8_isolate::Isolate,
    context_scripts: *mut map_i32_unordered_set_i32,
) {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    Debug::GetContextScripts(Isolate::debug(isolate), context_scripts);
}

pub unsafe fn GetScriptOrigin(
    v8_isolate: *mut crate::include::v8_isolate::Isolate,
    script_id: i32,
) -> optional_ScriptOrigin {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    {
        rt::large!(iterator, Script_Iterator_);
        Script_Iterator_::ctor(iterator, isolate);
        let mut script = Script_Iterator_::Next(iterator);
        while !script.base.is_null() {
            if crate::src::objects::script::Script::id(script.op_arrow()) == script_id {
                let scriptName = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                    crate::src::objects::script::Script::GetNameOrSourceURL(script.op_arrow()),
                    isolate,
                );
                let source_map_url = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                    crate::src::objects::script::Script::source_mapping_url(script.op_arrow()),
                    isolate,
                );
                let host_defined_options = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                    Tagged_Object::new_TaggedImpl_1_usize(
                        crate::src::objects::script::Script::host_defined_options(script.op_arrow()).base.base,
                    ),
                    isolate,
                );
                let options = crate::src::objects::script::Script::origin_options(script.op_arrow());
                let is_wasm: bool = crate::src::objects::script::Script::type_(script.op_arrow()) == script_type::kWasm;
                let mut origin = rt::room!(ScriptOrigin);
                ScriptOrigin::ctor(
                    &raw mut origin,
                    Utils::ToLocal_DirectHandle_Object(scriptName),
                    crate::src::objects::script::Script::line_offset(script.op_arrow()),
                    crate::src::objects::script::Script::column_offset(script.op_arrow()),
                    options.IsSharedCrossOrigin(),
                    crate::src::objects::script::Script::id(script.op_arrow()),
                    Utils::ToLocal_DirectHandle_Object(source_map_url),
                    options.IsOpaque(),
                    is_wasm,
                    options.IsModule(),
                    Local_Data::new_Value(Utils::ToLocal_DirectHandle_Object(host_defined_options)),
                );
                return optional_ScriptOrigin::new_ScriptOrigin_0(&raw mut origin);
            }
            script = Script_Iterator_::Next(iterator);
        }
    }
    optional_ScriptOrigin::new(nullopt)
}

pub unsafe fn CompileInspectorScript(
    v8_isolate: *mut crate::include::v8_isolate::Isolate,
    source: Local_String_,
) -> MaybeLocal_UnboundScript {
    let isolate = v8_isolate as *mut Isolate;
    let context = Utils::ToLocal_Handle_NativeContext(Isolate::native_context(isolate));
    let mut api_scope = rt::room!(PrepareForDebugInterfaceExecutionScope);
    PrepareForDebugInterfaceExecutionScope::ctor(&raw mut api_scope, isolate, context);
    let _api_scope = rt::guard(&raw mut api_scope);
    let str_ = Utils::OpenHandle_String__ptr(Local_String_::op_deref(&raw const source), false);
    let mut result = DirectHandle_SharedFunctionInfo::new();
    let cached_data: *mut AlignedCachedData = std::ptr::null_mut::<AlignedCachedData>();
    let mut compilation_details = ScriptCompiler_CompilationDetails::new();
    let maybe_function_info = Compiler::GetSharedFunctionInfoForScriptWithCachedData(
        isolate,
        str_,
        &ScriptDetails::new(),
        cached_data,
        ScriptCompiler::kNoCompileOptions,
        ScriptCompiler::kNoCacheBecauseInspector,
        if (*v8_flags.p()).expose_inspector_scripts.to_bool() { NOT_NATIVES_CODE } else { INSPECTOR_CODE },
        &raw mut compilation_details,
    );
    let has_exception: bool = !maybe_function_info.ToHandle_SharedFunctionInfo(&raw mut result);
    if has_exception {
        return MaybeLocal_UnboundScript::new();
    }
    MaybeLocal_UnboundScript::new_UnboundScript(PrepareForDebugInterfaceExecutionScope::Escape_UnboundScript(
        &raw mut api_scope,
        ToApiHandle_UnboundScript(DirectHandle_Object::new_SharedFunctionInfo_DirectHandle_SharedFunctionInfo(result)),
    ))
}

pub unsafe fn EnterDebuggingForIsolate(v8_isolate: *mut crate::include::v8_isolate::Isolate) {
    let isolate = v8_isolate as *mut Isolate;
    WasmEngine::EnterDebuggingForIsolate(GetWasmEngine(), isolate);
}

pub unsafe fn LeaveDebuggingForIsolate(v8_isolate: *mut crate::include::v8_isolate::Isolate) {
    let isolate = v8_isolate as *mut Isolate;
    WasmEngine::LeaveDebuggingForIsolate(GetWasmEngine(), isolate);
}

pub unsafe fn SetDebugDelegate(v8_isolate: *mut crate::include::v8_isolate::Isolate, delegate: *mut DebugDelegate) {
    let isolate = v8_isolate as *mut Isolate;
    if !delegate.is_null() {
        Utils::ApiCheck(
            !Isolate::serializer_enabled(isolate),
            c"v8::debug::SetDebugDelegate".as_ptr(),
            c"Cannot set debug delegate while creating a snapshot".as_ptr(),
        );
    }
    Debug::SetDebugDelegate(Isolate::debug(isolate), delegate);
}

pub unsafe fn SetAsyncEventDelegate(
    v8_isolate: *mut crate::include::v8_isolate::Isolate,
    delegate: *mut AsyncEventDelegate,
) {
    Isolate::set_async_event_delegate(v8_isolate as *mut Isolate, delegate);
}

pub unsafe fn ResetBlackboxedStateCache(
    v8_isolate: *mut crate::include::v8_isolate::Isolate,
    script: v8_Local_Script_dacc5,
) {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    let mut iter = rt::room!(SharedFunctionInfo_ScriptIterator);
    SharedFunctionInfo_ScriptIterator::ctor_Isolate_ptr(
        &raw mut iter,
        isolate,
        Utils::v8_OpenDirectHandle_Script_ptr_bool_cd8f7(v8_Local_Script_dacc5::op_deref(&raw const script), false)
            .op_deref(),
    );
    let mut info = SharedFunctionInfo_ScriptIterator::Next(&raw mut iter);
    while !info.base.is_null() {
        let mut debug_info = Debug::TryGetDebugInfo(Isolate::debug(isolate), info);
        if debug_info.to_bool() {
            DebugInfo::set_computed_debug_is_blackboxed(
                (*optional_Tagged_DebugInfo::__Cr_value_da7f7(&raw mut debug_info)).op_arrow(),
                false,
            );
        }
        info = SharedFunctionInfo_ScriptIterator::Next(&raw mut iter);
    }
}

pub unsafe fn EstimatedValueSize(v8_isolate: *mut crate::include::v8_isolate::Isolate, value: Local_Value) -> i32 {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    let object = Utils::OpenDirectHandle_Data_ptr(Local_Value::op_deref(&raw const value) as *const Data, false);
    if IsSmi_Tagged_Object(object.op_deref()) {
        return kTaggedSize;
    }
    rt::check!(IsHeapObject(object.op_deref()), V8_Fatal, c"IsHeapObject(*object)");
    HeapObject::Size(
        Cast_HeapObject_Object_DirectHandle(object, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
    )
}

impl AccessorPair {
    pub unsafe fn CheckCast(that: *mut Value) {
        let obj = Utils::OpenDirectHandle_Data_ptr(that as *const Data, false);
        Utils::ApiCheck(
            IsAccessorPair(obj.op_deref()),
            c"v8::debug::AccessorPair::Cast".as_ptr(),
            c"Value is not a v8::debug::AccessorPair".as_ptr(),
        );
    }
}

impl WasmValueObject {
    pub unsafe fn CheckCast(that: *mut Value) {
        let obj = Utils::OpenDirectHandle_Data_ptr(that as *const Data, false);
        Utils::ApiCheck(
            IsWasmValueObject(obj.op_deref()),
            c"v8::debug::WasmValueObject::Cast".as_ptr(),
            c"Value is not a v8::debug::WasmValueObject".as_ptr(),
        );
    }

    pub unsafe fn IsWasmValueObject(that: Local_Value) -> bool {
        let obj = Utils::OpenDirectHandle_Data_ptr(Local_Value::op_deref(&raw const that) as *const Data, false);
        IsWasmValueObject(obj.op_deref())
    }

    pub unsafe fn type_(this: *const Self) -> Local_String_ {
        let object = Cast_WasmValueObject_22a1(
            Utils::OpenDirectHandle_Object_ptr(this as *const Object, false),
            SourceLocation::CurrentIfDebug(),
        );
        let isolate = Isolate::Current();
        let type_ = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
            crate::src::debug::debug_wasm_objects::WasmValueObject::type_(object.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        Utils::ToLocal_DirectHandle_String_(type_)
    }
}

pub unsafe fn GetBuiltin(
    v8_isolate: *mut crate::include::v8_isolate::Isolate,
    requested_builtin: Builtin,
) -> Local_Function {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    let mut handle_scope = HandleScope::new(isolate);
    let _handle_scope = rt::guard(&raw mut handle_scope);
    let _cmp = CmpEQImpl_Builtin_Builtin(requested_builtin, kStringToLowerCase);
    rt::check!(_cmp, V8_Fatal, c"requested_builtin == kStringToLowerCase");
    let builtin: crate::src::builtins::builtins::Builtin = builtin::StringPrototypeToLocaleLowerCase;
    let factory = Isolate::factory(isolate);
    let name = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
    ));
    let context = DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate));
    let info = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(Factory::NewSharedFunctionInfoForBuiltin(
        factory,
        MaybeDirectHandle_String_::new_String__DirectHandle_String_(name),
        builtin,
        0,
        kAdapt,
        function_kind::kNormalFunction,
    ));
    SharedFunctionInfo::set_language_mode(info.op_arrow().op_arrow().op_arrow(), language_mode::kStrict);
    let fun: Handle_JSFunction = {
        let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
        Factory_JSFunctionBuilder::ctor(
            &raw mut t_1,
            isolate,
            info,
            DirectHandle_Context::new_NativeContext_DirectHandle_NativeContext(context),
        );
        Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_map(
            &raw mut t_1,
            DirectHandle_Map::new_Map(Isolate::function_without_prototype_map(isolate)),
        ))
    };
    Utils::ToLocal_Handle_JSFunction(HandleScope::CloseAndEscape_JSFunction_Handle(&raw mut handle_scope, fun))
}

pub unsafe fn SetConsoleDelegate(v8_isolate: *mut crate::include::v8_isolate::Isolate, delegate: *mut ConsoleDelegate) {
    let isolate = v8_isolate as *mut Isolate;
    if delegate.is_null() {
        Isolate::set_console_delegate(isolate, std::ptr::null_mut::<ConsoleDelegate>());
    } else {
        Isolate::set_console_delegate(isolate, delegate);
    }
}

impl ConsoleCallArguments {
    pub unsafe fn ctor(this: *mut Self, info: *const FunctionCallbackInfo_Value) {
        (*this).isolate_ = FunctionCallbackInfo_Value::GetIsolate(info);
        (*this).values_ = FunctionCallbackInfo_Value::address_of_first_argument(info);
        (*this).length_ = FunctionCallbackInfo_Value::Length(info);
    }

    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate, args: *const BuiltinArguments) {
        (*this).isolate_ = isolate as *mut crate::include::v8_isolate::Isolate;
        (*this).values_ = if (*args).length() > 1 {
            BuiltinArguments::address_of_first_argument(args)
        } else {
            std::ptr::null_mut::<usize>()
        };
        (*this).length_ = (*args).length().wrapping_sub(1);
    }
}

pub unsafe fn CreateMessageFromException(
    v8_isolate: *mut crate::include::v8_isolate::Isolate,
    v8_error: Local_Value,
) -> Local_Message {
    let obj = Utils::OpenDirectHandle_Data_ptr(Local_Value::op_deref(&raw const v8_error) as *const Data, false);
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    let mut scope = HandleScope::new(isolate);
    let _scope = rt::guard(&raw mut scope);
    Utils::MessageToLocal_Handle_JSMessageObject(HandleScope::CloseAndEscape_JSMessageObject_Handle(
        &raw mut scope,
        Isolate::CreateMessageFromException(isolate, obj),
    ))
}

impl GeneratorObject {
    pub unsafe fn Script(this: *mut Self) -> v8_MaybeLocal_Script_4e315 {
        let obj = Utils::OpenDirectHandle_GeneratorObject_ptr(this, false);
        let maybe_script = Tagged_Object::new_TaggedImpl_1_usize(
            SharedFunctionInfo::script(
                JSFunction::shared(JSGeneratorObject::function(obj.op_arrow().op_arrow().op_arrow()).op_arrow())
                    .op_arrow(),
            )
            .base,
        );
        if !IsScript(maybe_script) {
            return v8_MaybeLocal_Script_4e315::new();
        }
        let isolate = Isolate::Current();
        let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
            Cast_Script_Object_Tagged(maybe_script, SourceLocation::CurrentIfDebug()),
            isolate,
        );
        v8_MaybeLocal_Script_4e315::new_Script(v8_ToApiHandle_Script_DirectHandle_Object_315_a5df6(
            DirectHandle_Object::new_Script_DirectHandle_Script(script),
        ))
    }

    pub unsafe fn Function(this: *mut Self) -> Local_Function {
        let obj = Utils::OpenDirectHandle_GeneratorObject_ptr(this, false);
        Utils::ToLocal_DirectHandle_JSFunction(direct_handle_JSFunction(
            JSGeneratorObject::function(obj.op_arrow().op_arrow().op_arrow()),
            Isolate::Current(),
        ))
    }

    pub unsafe fn SuspendedLocation(this: *mut Self) -> Location {
        let obj = Utils::OpenDirectHandle_GeneratorObject_ptr(this, false);
        rt::check!(
            JSGeneratorObject::is_suspended(obj.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"obj->is_suspended()"
        );
        let maybe_script = Tagged_Object::new_TaggedImpl_1_usize(
            SharedFunctionInfo::script(
                JSFunction::shared(JSGeneratorObject::function(obj.op_arrow().op_arrow().op_arrow()).op_arrow())
                    .op_arrow(),
            )
            .base,
        );
        if !IsScript(maybe_script) {
            return {
                let mut v_1 = rt::room!(Location);
                Location::ctor(&raw mut v_1);
                v_1
            };
        }
        let isolate = Isolate::Current();
        let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
            Cast_Script_Object_Tagged(maybe_script, SourceLocation::CurrentIfDebug()),
            isolate,
        );
        let mut info = Script_PositionInfo::new();
        SharedFunctionInfo::EnsureSourcePositionsAvailable(
            isolate,
            direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140(
                JSFunction::shared(JSGeneratorObject::function(obj.op_arrow().op_arrow().op_arrow()).op_arrow()),
                isolate,
            ),
        );
        crate::src::objects::script::Script::GetPositionInfo_DirectHandle_Script(
            script,
            JSGeneratorObject::source_position(obj.op_arrow().op_arrow().op_arrow()),
            &raw mut info,
            script_offset_flag::kWithOffset,
        );
        {
            let mut v_2 = rt::room!(Location);
            Location::ctor_i32(&raw mut v_2, info.line, info.column);
            v_2
        }
    }

    pub unsafe fn IsSuspended(this: *mut Self) -> bool {
        JSGeneratorObject::is_suspended(
            Utils::OpenDirectHandle_GeneratorObject_ptr(this, false).op_arrow().op_arrow().op_arrow(),
        )
    }

    pub unsafe fn Cast(value: Local_Value) -> Local_GeneratorObject {
        rt::check!(
            Value::IsGeneratorObject(Local_Value::op_arrow(&raw const value)),
            V8_Fatal,
            c"value->IsGeneratorObject()"
        );
        ToApiHandle_GeneratorObject(Utils::OpenDirectHandle_Data_ptr(
            Local_Value::op_deref(&raw const value) as *const Data,
            false,
        ))
    }
}

pub unsafe fn CallFunctionOn(
    context: Local_Context,
    function: Local_Function,
    recv: Local_Value,
    args: Vector_Local_Value,
    throw_on_side_effect: bool,
) -> MaybeLocal_Value {
    let isolate = Isolate::Current();
    let mut api_scope = rt::room!(PrepareForDebugInterfaceExecutionScope);
    PrepareForDebugInterfaceExecutionScope::ctor(&raw mut api_scope, isolate, context);
    let _api_scope = rt::guard(&raw mut api_scope);
    let self_ = Utils::OpenHandle_Function_ptr(Local_Function::op_deref(&raw const function), false);
    let recv_obj = Utils::OpenHandle_Data_ptr(Local_Value::op_deref(&raw const recv) as *const Data, false);
    let arguments = args.data() as *mut DirectHandle_Object;
    // Disable breaks in side-effect free mode.
    let _disable_break_scope = rt::scoped(DisableBreak::new(Isolate::debug(isolate), throw_on_side_effect));
    if throw_on_side_effect {
        Debug::StartSideEffectCheckMode(Isolate::debug(isolate));
    }
    let result = Utils::ToMaybeLocal_MaybeHandle_Object(Execution::Call(
        isolate,
        DirectHandle_Object::new_JSReceiver(self_),
        DirectHandle_Object::new_Object(recv_obj),
        Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(arguments, args.size()),
    ));
    if throw_on_side_effect {
        Debug::StopSideEffectCheckMode(Isolate::debug(isolate));
    }
    PrepareForDebugInterfaceExecutionScope::EscapeMaybe_Value(&raw mut api_scope, result)
}

pub unsafe fn ThrowSideEffectError(context: Local_Context) {
    let isolate = Isolate::Current();
    let mut api_scope = rt::room!(PrepareForDebugInterfaceExecutionScope);
    PrepareForDebugInterfaceExecutionScope::ctor(&raw mut api_scope, isolate, context);
    let _api_scope = rt::guard(&raw mut api_scope);
    let _disable_break_scope = rt::scoped(DisableBreak::new(Isolate::debug(isolate), true));
    Isolate::Throw(
        isolate,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewEvalError(Isolate::factory(isolate), message_template::kNoSideEffectDebugEvaluate)
                .op_deref()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
}

pub unsafe fn EvaluateGlobal(
    isolate: *mut crate::include::v8_isolate::Isolate,
    source: Local_String_,
    mode: EvaluateGlobalMode,
    repl: bool,
) -> MaybeLocal_Value {
    let i_isolate = isolate as *mut Isolate;
    let context = Utils::ToLocal_Handle_NativeContext(Isolate::native_context(i_isolate));
    let mut api_scope = rt::room!(PrepareForDebugInterfaceExecutionScope);
    PrepareForDebugInterfaceExecutionScope::ctor(&raw mut api_scope, i_isolate, context);
    let _api_scope = rt::guard(&raw mut api_scope);
    let repl_mode: REPLMode = if repl { repl_mode::kYes } else { repl_mode::kNo };
    let result = Utils::ToMaybeLocal_MaybeDirectHandle_Object(DebugEvaluate::Global(
        i_isolate,
        Utils::OpenHandle_String__ptr(Local_String_::op_deref(&raw const source), false),
        mode,
        repl_mode,
    ));
    PrepareForDebugInterfaceExecutionScope::EscapeMaybe_Value(&raw mut api_scope, result)
}

pub unsafe fn IsAPIFunctionWithSideEffects(value: Local_Value) -> bool {
    if !Value::IsFunction(Local_Value::op_arrow(&raw const value)) {
        return false;
    }
    let function = Utils::OpenDirectHandle_Function_ptr(Local_Function::op_deref(&value.As_Function()), false);
    if !IsJSFunction_Tagged_HeapObject(function.op_deref().base) {
        return false;
    }
    let js_function = Cast_JSFunction_d281(function, SourceLocation::CurrentIfDebug());
    if !SharedFunctionInfo::IsApiFunction(JSFunction::shared(js_function.op_arrow().op_arrow().op_arrow()).op_arrow()) {
        return false;
    }
    let info =
        SharedFunctionInfo::api_func_data(JSFunction::shared(js_function.op_arrow().op_arrow().op_arrow()).op_arrow());
    FunctionTemplateInfo::has_side_effects(info.op_arrow())
}

pub unsafe fn IsBuiltinOrApiFunction_Local_Function(function: Local_Function) -> bool {
    if function.base.base.IsEmpty() {
        return false;
    }
    let self_ = Utils::OpenDirectHandle_Function_ptr(Local_Function::op_deref(&raw const function), false);
    if !IsJSFunction_Tagged_HeapObject(self_.op_deref().base) {
        return false;
    }
    let js_function = Cast_JSFunction_d281(self_, SourceLocation::CurrentIfDebug());
    let shared = JSFunction::shared(js_function.op_arrow().op_arrow().op_arrow());
    (SharedFunctionInfo::HasBuiltinId(shared.op_arrow())
        && SharedFunctionInfo::builtin_id(shared.op_arrow()) != builtin::CompileLazy)
        || SharedFunctionInfo::IsApiFunction(shared.op_arrow())
}

pub unsafe fn IsBuiltinOrApiFunction(value: Local_Value) -> bool {
    if value.base.base.IsEmpty() || !Value::IsFunction(Local_Value::op_arrow(&raw const value)) {
        return false;
    }
    IsBuiltinOrApiFunction_Local_Function(value.As_Function())
}

pub unsafe fn GlobalLexicalScopeNames(v8_context: Local_Context, names: *mut vector_Global_String_) {
    let context = Utils::OpenDirectHandle_Context_ptr(Local_Context::op_deref(&raw const v8_context), false);
    let isolate = Isolate::Current();
    let table = DirectHandle_ScriptContextTable::new(
        Context::script_context_table(
            Context::native_context(context.op_arrow().op_arrow().op_arrow() as *const Context).op_arrow()
                as *const Context,
        ),
        isolate,
    );
    let len = *SafeHeapObjectSize::base_value_a903e(&mut ScriptContextTable::length(
        table.op_arrow().op_arrow().op_arrow(),
        kAcquireLoad,
    ));
    for i in 0..len {
        let script_context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
            ScriptContextTable::get(table.op_arrow().op_arrow().op_arrow(), i),
            isolate,
        );
        let scope_info = DirectHandle_ScopeInfo::new_Tagged_ScopeInfo_Isolate_ptr(
            Context::scope_info(script_context.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let range_1 = ScopeInfo::IterateLocalNames(scope_info);
        let mut begin_1 = ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo::begin(&raw const range_1);
        let end_1 = ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo::end(&raw const range_1);
        while internal_op_ne_Iterator__ref_Iterator__ref_0e936(begin_1, end_1) {
            'next: {
                let it = ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_::op_deref(&raw const begin_1);
                if ScopeInfo::VariableIsSynthetic(ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_::name(it))
                {
                    break 'next;
                }
                vector_Global_String_::emplace_back_Isolate_ptr_Local_String_(
                    names,
                    &mut (isolate as *mut crate::include::v8_isolate::Isolate),
                    &mut Utils::ToLocal_DirectHandle_String_(direct_handle_String_(
                        ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_::name(it),
                        isolate,
                    )),
                );
            }
            ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_::op_inc(&raw mut begin_1);
        }
    }
}

pub unsafe fn SetReturnValue(v8_isolate: *mut crate::include::v8_isolate::Isolate, value: Local_Value) {
    let isolate = v8_isolate as *mut Isolate;
    Debug::set_return_value(
        Isolate::debug(isolate),
        Utils::OpenDirectHandle_Data_ptr(Local_Value::op_deref(&raw const value) as *const Data, false).op_deref(),
    );
}

pub unsafe fn GetNextRandomInt64(v8_isolate: *mut crate::include::v8_isolate::Isolate) -> isize {
    RandomNumberGenerator::NextInt64(Isolate::random_number_generator(v8_isolate as *mut Isolate))
}

pub unsafe fn GetDebuggingId(function: Local_Function) -> i32 {
    let callable = Utils::OpenDirectHandle_Function_ptr(Local_Function::op_deref(&raw const function), false);
    if !IsJSFunction_Tagged_HeapObject(callable.op_deref().base) {
        return DebugInfo::kNoDebuggingId;
    }
    let func = Cast_JSFunction_d281(callable, SourceLocation::CurrentIfDebug());
    let id = Debug::GetFunctionDebuggingId(Isolate::debug(Isolate::Current()), func);
    id
}

pub unsafe fn SetFunctionBreakpoint(function: Local_Function, condition: Local_String_, id: *mut i32) -> bool {
    let callable = Utils::OpenDirectHandle_Function_ptr(Local_Function::op_deref(&raw const function), false);
    if !IsJSFunction_Tagged_HeapObject(callable.op_deref().base) {
        return false;
    }
    let jsfunction = Cast_JSFunction_d281(callable, SourceLocation::CurrentIfDebug());
    let isolate = Isolate::Current();
    let condition_string: DirectHandle_String_ = if condition.base.base.IsEmpty() {
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ))
    } else {
        Utils::OpenDirectHandle_String__ptr(Local_String_::op_deref(&raw const condition), false)
    };
    Debug::SetBreakpointForFunction(
        Isolate::debug(isolate),
        handle_SharedFunctionInfo(JSFunction::shared(jsfunction.op_arrow().op_arrow().op_arrow()), isolate),
        condition_string,
        id,
        Debug::kRegular,
    )
}

impl PostponeInterruptsScope {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut crate::include::v8_isolate::Isolate) {
        let p_1 = rt::operator_new(size_of::<crate::src::execution::interrupts_scope::PostponeInterruptsScope>())
            as *mut crate::src::execution::interrupts_scope::PostponeInterruptsScope;
        crate::src::execution::interrupts_scope::PostponeInterruptsScope::ctor(
            p_1,
            isolate as *mut Isolate,
            StackGuard::API_INTERRUPT,
        );
        (*this).scope_ = unique_ptr_PostponeInterruptsScope::new_64ab(p_1);
    }

    pub unsafe fn dtor(this: *mut Self) { unique_ptr_PostponeInterruptsScope::dtor(&raw mut (*this).scope_); }
}

impl DisallowGarbageCollectionScope {
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).internal_ as *mut DisallowGarbageCollectionInRelease;
        DisallowGarbageCollectionInRelease::ctor(p_1);
        p_1;
    }

    pub unsafe fn dtor(this: *mut Self) {
        DisallowGarbageCollectionInRelease::dtor(&raw mut (*this).internal_ as *mut DisallowGarbageCollectionInRelease);
    }
}

impl DisableBreakScope {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut crate::include::v8_isolate::Isolate) {
        (*this).scope_ = make_unique_DisableBreak_Debug_ptr_0(Isolate::debug(isolate as *const Isolate));
    }

    pub unsafe fn dtor(this: *mut Self) { unique_ptr_DisableBreak::dtor(&raw mut (*this).scope_); }
}

impl SideEffectCheckScope {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut crate::include::v8_isolate::Isolate) {
        (*this).isolate_ = isolate as *mut Isolate;
        (*this).disable_break_scope_ = make_unique_DisableBreak_Debug_ptr_0(Isolate::debug((*this).isolate_));
        Debug::StartSideEffectCheckMode(Isolate::debug((*this).isolate_));
    }

    pub unsafe fn dtor(this: *mut Self) {
        Debug::StopSideEffectCheckMode(Isolate::debug((*this).isolate_));
        unique_ptr_DisableBreak::dtor(&raw mut (*this).disable_break_scope_);
    }

    // static
    pub unsafe fn IsActive(isolate: *mut crate::include::v8_isolate::Isolate) -> bool {
        Isolate::should_check_side_effects(isolate as *const Isolate)
    }
}

impl Coverage_BlockData {
    pub unsafe fn StartOffset(this: *const Self) -> i32 { (*(*this).block_).start }

    pub unsafe fn EndOffset(this: *const Self) -> i32 { (*(*this).block_).end }

    pub unsafe fn Count(this: *const Self) -> u32 { (*(*this).block_).count }
}

impl Coverage_FunctionData {
    pub unsafe fn StartOffset(this: *const Self) -> i32 { (*(*this).function_).start }

    pub unsafe fn EndOffset(this: *const Self) -> i32 { (*(*this).function_).end }

    pub unsafe fn Count(this: *const Self) -> u32 { (*(*this).function_).count }

    pub unsafe fn Name(this: *const Self) -> MaybeLocal_String_ {
        MaybeLocal_String_::new_String_(ToApiHandle_String_(DirectHandle_Object::new_String_(
            (*(*this).function_).name,
        )))
    }

    pub unsafe fn BlockCount(this: *const Self) -> usize {
        vector_CoverageBlock::size(&raw const (*(*this).function_).blocks)
    }

    pub unsafe fn HasBlockCoverage(this: *const Self) -> bool { (*(*this).function_).has_block_coverage }

    pub unsafe fn GetBlockData(this: *const Self, i: usize) -> Coverage_BlockData {
        Coverage_BlockData::new(
            vector_CoverageBlock::at(&raw mut (*(*this).function_).blocks, i),
            shared_ptr_Coverage::__Cr_new_shared_ptr_Coverage_ref_0675e((*this).coverage_),
        )
    }
}

impl Coverage_ScriptData {
    pub unsafe fn GetScript(this: *const Self) -> v8_Local_Script_dacc5 {
        v8_ToApiHandle_Script_DirectHandle_Object_315_a5df6(DirectHandle_Object::new_Script((*(*this).script_).script))
    }

    pub unsafe fn FunctionCount(this: *const Self) -> usize {
        vector_CoverageFunction::size(&raw const (*(*this).script_).functions)
    }

    pub unsafe fn GetFunctionData(this: *const Self, i: usize) -> Coverage_FunctionData {
        Coverage_FunctionData::new(
            vector_CoverageFunction::at(&raw mut (*(*this).script_).functions, i),
            shared_ptr_Coverage::__Cr_new_shared_ptr_Coverage_ref_0675e((*this).coverage_),
        )
    }

    pub unsafe fn ctor(this: *mut Self, index: usize, mut coverage: shared_ptr_Coverage) {
        let _coverage = rt::guard(&raw mut coverage);
        (*this).script_ = vector_CoverageScript::at(coverage.op_arrow() as *mut vector_CoverageScript, index);
        (*this).coverage_ = shared_ptr_Coverage::__Cr_new_shared_ptr_Coverage_ref_27b0d(&raw mut coverage);
    }
}

impl Coverage {
    pub unsafe fn ScriptCount(this: *const Self) -> usize {
        vector_CoverageScript::size((*this).coverage_.op_arrow() as *const vector_CoverageScript)
    }

    pub unsafe fn GetScriptData(this: *const Self, i: usize) -> Coverage_ScriptData {
        let mut v_1 = rt::room!(Coverage_ScriptData);
        Coverage_ScriptData::ctor(
            &raw mut v_1,
            i,
            shared_ptr_Coverage::__Cr_new_shared_ptr_Coverage_ref_0675e((*this).coverage_),
        );
        v_1
    }

    pub unsafe fn CollectPrecise(isolate: *mut crate::include::v8_isolate::Isolate) -> Self {
        Self::new(shared_ptr_Coverage::new_Coverage_99e2(
            &mut rt::scoped(crate::src::debug::debug_coverage::Coverage::CollectPrecise(isolate as *mut Isolate)).0,
        ))
    }

    pub unsafe fn CollectBestEffort(isolate: *mut crate::include::v8_isolate::Isolate) -> Self {
        Self::new(shared_ptr_Coverage::new_Coverage_99e2(
            &mut rt::scoped(crate::src::debug::debug_coverage::Coverage::CollectBestEffort(isolate as *mut Isolate)).0,
        ))
    }

    pub unsafe fn CollectWasmData(isolate: *mut crate::include::v8_isolate::Isolate) -> Self {
        Self::new(shared_ptr_Coverage::new_Coverage_99e2(
            &mut rt::scoped(crate::src::debug::debug_coverage::Coverage::CollectWasmData(isolate as *mut Isolate)).0,
        ))
    }

    pub unsafe fn SelectMode(isolate: *mut crate::include::v8_isolate::Isolate, mode: CoverageMode) {
        crate::src::debug::debug_coverage::Coverage::SelectMode(isolate as *mut Isolate, mode);
    }
}

impl EphemeronTable {
    pub unsafe fn Get(
        this: *mut Self,
        isolate: *mut crate::include::v8_isolate::Isolate,
        key: Local_Value,
    ) -> MaybeLocal_Value {
        let i_isolate = isolate as *mut Isolate;
        let self_ =
            Cast_d258(Utils::OpenDirectHandle_EphemeronTable_ptr(this, false), SourceLocation::CurrentIfDebug());
        let internal_key =
            Utils::OpenDirectHandle_Data_ptr(Local_Value::op_deref(&raw const key) as *const Data, false);
        let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            ObjectHashTableBase_9f5f::Lookup(
                self_.op_arrow().op_arrow().op_arrow() as *mut ObjectHashTableBase_9f5f,
                internal_key,
            ),
            i_isolate,
        );
        if IsTheHole(value.op_deref()) {
            return MaybeLocal_Value::new();
        }
        MaybeLocal_Value::new_Value(Utils::ToLocal_DirectHandle_Object(value))
    }

    pub unsafe fn Set(
        this: *mut Self,
        isolate: *mut crate::include::v8_isolate::Isolate,
        key: Local_Value,
        value: Local_Value,
    ) -> Local_EphemeronTable {
        let self_ = Cast_a5cc(Utils::OpenHandle_EphemeronTable_ptr(this, false), SourceLocation::CurrentIfDebug());
        let internal_key =
            Utils::OpenDirectHandle_Data_ptr(Local_Value::op_deref(&raw const key) as *const Data, false);
        let internal_value =
            Utils::OpenDirectHandle_Data_ptr(Local_Value::op_deref(&raw const value) as *const Data, false);
        let result = DirectHandle_EphemeronHashTable::new_EphemeronHashTable(ObjectHashTableBase_9f5f::Put(
            isolate as *mut Isolate,
            self_,
            internal_key,
            internal_value,
        ));
        ToApiHandle_EphemeronTable(DirectHandle_Object::new_EphemeronHashTable(result))
    }

    pub unsafe fn New(isolate: *mut crate::include::v8_isolate::Isolate) -> Local_EphemeronTable {
        let i_isolate = isolate as *mut Isolate;
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let table = DirectHandle_EphemeronHashTable::new_EphemeronHashTable(HashTable_0777::New_Isolate(
            i_isolate,
            0,
            allocation_type::kYoung,
            USE_DEFAULT_MINIMUM_CAPACITY,
        ));
        ToApiHandle_EphemeronTable(DirectHandle_Object::new_EphemeronHashTable(table))
    }
}

impl AccessorPair {
    pub unsafe fn getter(this: *mut Self) -> Local_Value {
        let accessors = Utils::OpenDirectHandle_AccessorPair_ptr(this, false);
        let isolate = Isolate::Current();
        let getter = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            crate::src::objects::struct_::AccessorPair::getter(accessors.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        Utils::ToLocal_DirectHandle_Object(getter)
    }

    pub unsafe fn setter(this: *mut Self) -> Local_Value {
        let accessors = Utils::OpenDirectHandle_AccessorPair_ptr(this, false);
        let isolate = Isolate::Current();
        let setter = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            crate::src::objects::struct_::AccessorPair::setter(accessors.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        Utils::ToLocal_DirectHandle_Object(setter)
    }

    pub unsafe fn IsAccessorPair(that: Local_Value) -> bool {
        IsAccessorPair(
            Utils::OpenDirectHandle_Data_ptr(Local_Value::op_deref(&raw const that) as *const Data, false).op_deref(),
        )
    }
}

pub unsafe fn GetMessageFromPromise(p: Local_Promise) -> MaybeLocal_Message {
    let promise = Utils::OpenDirectHandle_Promise_ptr(Local_Promise::op_deref(&raw const p), false);
    let isolate = Isolate::Current();
    let key = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::promise_debug_message_symbol(Isolate::factory(
        isolate,
    )
        as *mut FactoryBase_Factory));
    let maybeMessage = DirectHandle_Object::new_Object(JSReceiver::GetDataProperty_Isolate_ptr(
        isolate,
        DirectHandle_JSReceiver::new_JSPromise(promise),
        DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key),
        AllowAllocation::new(true),
    ));
    if !IsJSMessageObject(maybeMessage.op_deref()) {
        return MaybeLocal_Message::new();
    }
    MaybeLocal_Message::new_Message(ToApiHandle_Message(DirectHandle_Object::new_JSMessageObject(
        Cast_JSMessageObject_673a(maybeMessage, SourceLocation::CurrentIfDebug()),
    )))
}

pub unsafe fn RecordAsyncStackTaggingCreateTaskCall(v8_isolate: *mut crate::include::v8_isolate::Isolate) {
    let isolate = v8_isolate as *mut Isolate;
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kAsyncStackTaggingCreateTaskCall);
}

pub unsafe fn GetIsolateId(v8_isolate: *mut crate::include::v8_isolate::Isolate) -> usize {
    let isolate = v8_isolate as *mut Isolate;
    Debug::IsolateId(Isolate::debug(isolate))
}

pub unsafe fn SetIsolateId(v8_isolate: *mut crate::include::v8_isolate::Isolate, id: usize) {
    let isolate = v8_isolate as *mut Isolate;
    Debug::SetIsolateId(Isolate::debug(isolate), id);
}

impl PropertyIterator {
    pub unsafe fn Create(
        context: Local_Context,
        object: Local_Object,
        skip_indices: bool,
    ) -> unique_ptr_PropertyIterator {
        let isolate = Isolate::Current();
        if Isolate::is_execution_terminating(isolate) {
            return unique_ptr_PropertyIterator::new_fb0b(std::ptr::null_mut::<rt::c_void>());
        }
        let mut call_depth_scope = rt::room!(CallDepthScope_0);
        CallDepthScope_0::ctor_Local_Context(&raw mut call_depth_scope, isolate, context);
        let _call_depth_scope = rt::guard(&raw mut call_depth_scope);
        unique_ptr_PropertyIterator::new_92b4(
            &mut rt::scoped(DebugPropertyIterator::Create(
                isolate,
                Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const object), false),
                skip_indices,
            ))
            .0,
        )
    }
}

impl DebugPropertyIterator {
    pub unsafe fn Advance(this: *mut Self) -> Maybe_bool {
        if Isolate::is_execution_terminating((*this).isolate_) {
            return Maybe_bool::new();
        }
        let context = Utils::ToLocal_DirectHandle_NativeContext(direct_handle_NativeContext(
            Context::native_context(Isolate::context((*this).isolate_).op_arrow()),
            (*this).isolate_,
        ));
        let mut call_depth_scope = rt::room!(CallDepthScope_0);
        CallDepthScope_0::ctor_Local_Context(&raw mut call_depth_scope, (*this).isolate_, context);
        let _call_depth_scope = rt::guard(&raw mut call_depth_scope);
        if !Self::AdvanceInternal(this) {
            return Maybe_bool::new();
        }
        Just_bool_148(true)
    }
}

pub type PrivateMemberFilter = i32;
pub mod private_member_filter {
    pub const kPrivateMethods: i32 = 1;
    pub const kPrivateFields: i32 = 1 << 1;
    pub const kPrivateAccessors: i32 = 1 << 2;
}

pub type ExceptionBreakState = u32;
pub const NoBreakOnException: ExceptionBreakState = 0;
pub const BreakOnCaughtException: ExceptionBreakState = 1;
pub const BreakOnUncaughtException: ExceptionBreakState = 2;
pub const BreakOnAnyException: ExceptionBreakState = 3;

pub type StepAction = u32;
pub const StepOut: StepAction = 0;
pub const StepOver: StepAction = 1;
pub const StepInto: StepAction = 2;

// Record the reason for why the debugger breaks.
pub type BreakReason = u8;
pub mod break_reason {
    pub const kAlreadyPaused: u8 = 0;
    pub const kStep: u8 = 1;
    pub const kAsyncStep: u8 = 2;
    pub const kException: u8 = 3;
    pub const kAssert: u8 = 4;
    pub const kDebuggerStatement: u8 = 5;
    pub const kOOM: u8 = 6;
    pub const kScheduled: u8 = 7;
    pub const kAgent: u8 = 8;
}

// *
// An internal representation of the source for a given
// `v8::debug::Script`, which can be a `v8::String`, in
// which case it represents JavaScript source, or it can
// be a managed pointer to a native Wasm module, or it
// can be undefined to indicate that source is unavailable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptSource {
    pub _empty: u8,
}

// *
// Native wrapper around v8::internal::Script object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Script {
    pub _empty: u8,
}

pub type Script_GetSourceOffsetMode = i32;
pub mod script_get_source_offset_mode {
    pub const kStrict: i32 = 0;
    pub const kClamp: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisassemblyCollector_vtable {
    pub ReserveLineCount: unsafe fn(*mut DisassemblyCollector, usize),
    pub AddLine: unsafe fn(*mut DisassemblyCollector, *const i8, usize, u32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisassemblyCollector {
    pub vptr: *const rt::Table,
}

pub static DisassemblyCollector_VTABLE: rt::Const<(rt::VTable<DisassemblyCollector_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DisassemblyCollector_vtable {
            ReserveLineCount: |p0, p1| rt::pure_virtual(),
            AddLine: |p0, p1, p2, p3| rt::pure_virtual(),
        },
    },));

impl DisassemblyCollector {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const DisassemblyCollector_VTABLE.0.0.slots as *const rt::Table } }
}

// Specialization for wasm Scripts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmScript {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmScript_DebugSymbols {
    pub type_: WasmScript_DebugSymbols_Type,
    pub external_url: span_const_i8,
}

pub type WasmScript_DebugSymbols_Type = i32;
pub mod wasm_script_debug_symbols_type {
    pub const SourceMap: i32 = 0;
    pub const EmbeddedDWARF: i32 = 1;
    pub const ExternalDWARF: i32 = 2;
}

pub type ExceptionType = u32;
pub const kException: ExceptionType = 0;
pub const kPromiseRejection: ExceptionType = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugDelegate_vtable {
    pub destroy: unsafe fn(*mut DebugDelegate),
    pub delete: unsafe fn(*mut DebugDelegate),
    pub ScriptCompiled: unsafe fn(*mut DebugDelegate, usize, bool),
    pub BreakProgramRequested: unsafe fn(*mut DebugDelegate, usize, *const vector_i32, u32),
    pub BreakOnInstrumentation: unsafe fn(*mut DebugDelegate, usize, i32) -> DebugDelegate_ActionAfterInstrumentation,
    pub ExceptionThrown: unsafe fn(*mut DebugDelegate, usize, usize, usize, bool, ExceptionType),
    pub IsFunctionBlackboxed: unsafe fn(*mut DebugDelegate, usize, *const Location, *const Location) -> bool,
    pub ShouldBeSkipped: unsafe fn(*mut DebugDelegate, usize, i32, i32) -> bool,
    pub ShouldEnterFunction: unsafe fn(*mut DebugDelegate, usize, *const Location, *const Location) -> bool,
    pub BreakpointConditionEvaluated: unsafe fn(*mut DebugDelegate, usize, i32, bool, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugDelegate {
    pub vptr: *const rt::Table,
}

pub static DebugDelegate_VTABLE: rt::Const<(rt::VTable<DebugDelegate_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugDelegate_vtable {
        destroy: DebugDelegate::dtor,
        delete: |p0| unsafe {
            DebugDelegate::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        ScriptCompiled: |p0, p1, p2| unsafe { DebugDelegate::ScriptCompiled(p0, rt::same_bytes(p1), p2) },
        BreakProgramRequested: |p0, p1, p2, p3| unsafe {
            DebugDelegate::BreakProgramRequested(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
        },
        BreakOnInstrumentation: |p0, p1, p2| unsafe {
            DebugDelegate::BreakOnInstrumentation(p0, rt::same_bytes(p1), p2)
        },
        ExceptionThrown: |p0, p1, p2, p3, p4, p5| unsafe {
            DebugDelegate::ExceptionThrown(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4, p5)
        },
        IsFunctionBlackboxed: |p0, p1, p2, p3| unsafe {
            DebugDelegate::IsFunctionBlackboxed(p0, rt::same_bytes(p1), p2, p3)
        },
        ShouldBeSkipped: |p0, p1, p2, p3| unsafe { DebugDelegate::ShouldBeSkipped(p0, rt::same_bytes(p1), p2, p3) },
        ShouldEnterFunction: |p0, p1, p2, p3| unsafe {
            DebugDelegate::ShouldEnterFunction(p0, rt::same_bytes(p1), p2, p3)
        },
        BreakpointConditionEvaluated: |p0, p1, p2, p3, p4| unsafe {
            DebugDelegate::BreakpointConditionEvaluated(p0, rt::same_bytes(p1), p2, p3, rt::same_bytes(p4))
        },
    },
},));

impl DebugDelegate {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const DebugDelegate_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn ScriptCompiled(this: *mut Self, script: v8_Local_Script_dacc5, has_compile_error: bool) {}

    // |inspector_break_points_hit| contains id of breakpoints installed with
    // debug::Script::SetBreakpoint API.
    #[inline]
    pub unsafe fn BreakProgramRequested(
        this: *mut Self,
        paused_context: Local_Context,
        inspector_break_points_hit: *const vector_i32,
        break_reasons: BreakReasons,
    ) {
    }
}

pub type DebugDelegate_ActionAfterInstrumentation = i32;
pub mod debug_delegate_action_after_instrumentation {
    pub const kPause: i32 = 0;
    pub const kPauseIfBreakpointsHit: i32 = 1;
    pub const kContinue: i32 = 2;
}

impl DebugDelegate {
    #[inline]
    pub unsafe fn BreakOnInstrumentation(
        this: *mut Self,
        paused_context: Local_Context,
        instrumentationId: i32,
    ) -> DebugDelegate_ActionAfterInstrumentation {
        debug_delegate_action_after_instrumentation::kPauseIfBreakpointsHit
    }

    #[inline]
    pub unsafe fn ExceptionThrown(
        this: *mut Self,
        paused_context: Local_Context,
        exception: Local_Value,
        promise: Local_Value,
        is_uncaught: bool,
        exception_type: ExceptionType,
    ) {
    }

    #[inline]
    pub unsafe fn IsFunctionBlackboxed(
        this: *mut Self,
        script: v8_Local_Script_dacc5,
        start: *const Location,
        end: *const Location,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn ShouldBeSkipped(this: *mut Self, script: v8_Local_Script_dacc5, line: i32, column: i32) -> bool {
        false
    }

    // Only called during a StepOver prepared with {enter_functions}. Returns
    // whether the step should enter the function spanning [start, end).
    #[inline]
    pub unsafe fn ShouldEnterFunction(
        this: *mut Self,
        script: v8_Local_Script_dacc5,
        start: *const Location,
        end: *const Location,
    ) -> bool {
        false
    }

    // Called every time a breakpoint condition is evaluated. This method is
    // called before `BreakProgramRequested` if the condition is truthy.
    #[inline]
    pub unsafe fn BreakpointConditionEvaluated(
        this: *mut Self,
        context: Local_Context,
        breakpoint_id: i32,
        exception_thrown: bool,
        exception: Local_Value,
    ) {
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncEventDelegate_vtable {
    pub destroy: unsafe fn(*mut AsyncEventDelegate),
    pub delete: unsafe fn(*mut AsyncEventDelegate),
    pub AsyncEventOccurred: unsafe fn(*mut AsyncEventDelegate, DebugAsyncActionType, i32, bool, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncEventDelegate {
    pub vptr: *const rt::Table,
}

pub static AsyncEventDelegate_VTABLE: rt::Const<(rt::VTable<AsyncEventDelegate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AsyncEventDelegate_vtable {
            destroy: AsyncEventDelegate::dtor,
            delete: |p0| unsafe {
                AsyncEventDelegate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            AsyncEventOccurred: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        },
    },));

impl AsyncEventDelegate {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const AsyncEventDelegate_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

pub type Builtin = u32;
pub const kStringToLowerCase: Builtin = 0;

// *
// Native wrapper around v8::internal::JSGeneratorObject object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorObject {
    pub _empty: u8,
}

// Provide API layer between inspector and code coverage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Coverage {
    pub coverage_: shared_ptr_Coverage,
}

impl rt::Destroy for Coverage {
    #[inline(always)]
    unsafe fn destroy(this: *mut Coverage) { Coverage::dtor(this) }
}

impl Coverage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_Coverage::dtor(&raw mut (*this).coverage_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Coverage_BlockData {
    pub block_: *mut CoverageBlock,
    pub coverage_: shared_ptr_Coverage,
}

impl rt::Destroy for Coverage_BlockData {
    #[inline(always)]
    unsafe fn destroy(this: *mut Coverage_BlockData) { Coverage_BlockData::dtor(this) }
}

impl Coverage_BlockData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_Coverage::dtor(&raw mut (*this).coverage_); }

    #[inline]
    pub unsafe fn new(block: *mut CoverageBlock, mut coverage: shared_ptr_Coverage) -> Self {
        let _coverage = rt::guard(&raw mut coverage);
        Self {
            block_: block,
            coverage_: shared_ptr_Coverage::__Cr_new_shared_ptr_Coverage_ref_27b0d(&raw mut coverage),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Coverage_FunctionData {
    pub function_: *mut CoverageFunction,
    pub coverage_: shared_ptr_Coverage,
}

impl rt::Destroy for Coverage_FunctionData {
    #[inline(always)]
    unsafe fn destroy(this: *mut Coverage_FunctionData) { Coverage_FunctionData::dtor(this) }
}

impl Coverage_FunctionData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_Coverage::dtor(&raw mut (*this).coverage_); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).function_ = (*p1).function_;
        shared_ptr_Coverage::op_assign(&raw mut (*this).coverage_, &raw mut (*p1).coverage_);
        this
    }

    #[inline]
    pub unsafe fn new(function: *mut CoverageFunction, mut coverage: shared_ptr_Coverage) -> Self {
        let _coverage = rt::guard(&raw mut coverage);
        Self {
            function_: function,
            coverage_: shared_ptr_Coverage::__Cr_new_shared_ptr_Coverage_ref_27b0d(&raw mut coverage),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Coverage_ScriptData {
    pub script_: *mut CoverageScript,
    pub coverage_: shared_ptr_Coverage,
}

impl rt::Destroy for Coverage_ScriptData {
    #[inline(always)]
    unsafe fn destroy(this: *mut Coverage_ScriptData) { Coverage_ScriptData::dtor(this) }
}

impl Coverage_ScriptData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_Coverage::dtor(&raw mut (*this).coverage_); }
}

impl Coverage {
    #[inline]
    pub unsafe fn new(mut coverage: shared_ptr_Coverage) -> Self {
        let _coverage = rt::guard(&raw mut coverage);
        Self { coverage_: shared_ptr_Coverage::__Cr_new_shared_ptr_Coverage_ref_27b0d(&raw mut coverage) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeIterator_vtable {
    pub destroy: unsafe fn(*mut ScopeIterator),
    pub delete: unsafe fn(*mut ScopeIterator),
    pub Done: unsafe fn(*mut ScopeIterator) -> bool,
    pub Advance: unsafe fn(*mut ScopeIterator),
    pub GetType: unsafe fn(*mut ScopeIterator) -> ScopeIterator_ScopeType,
    pub GetObject: unsafe fn(*mut ScopeIterator) -> Local_Object,
    pub GetFunctionDebugName: unsafe fn(*mut ScopeIterator) -> Local_Value,
    pub GetScriptId: unsafe fn(*mut ScopeIterator) -> i32,
    pub HasLocationInfo: unsafe fn(*mut ScopeIterator) -> bool,
    pub GetStartLocation: unsafe fn(*mut ScopeIterator) -> Location,
    pub GetEndLocation: unsafe fn(*mut ScopeIterator) -> Location,
    pub GetVariableInfo: unsafe fn(*mut ScopeIterator) -> ScopeIterator_VariableInfo,
    pub SetVariableValue: unsafe fn(*mut ScopeIterator, usize, usize) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeIterator {
    pub vptr: *const rt::Table,
}

pub static ScopeIterator_VTABLE: rt::Const<(rt::VTable<ScopeIterator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScopeIterator_vtable {
        destroy: ScopeIterator::dtor,
        delete: |p0| unsafe {
            ScopeIterator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Done: |p0| rt::pure_virtual(),
        Advance: |p0| rt::pure_virtual(),
        GetType: |p0| rt::pure_virtual(),
        GetObject: |p0| rt::pure_virtual(),
        GetFunctionDebugName: |p0| rt::pure_virtual(),
        GetScriptId: |p0| rt::pure_virtual(),
        HasLocationInfo: |p0| rt::pure_virtual(),
        GetStartLocation: |p0| rt::pure_virtual(),
        GetEndLocation: |p0| rt::pure_virtual(),
        GetVariableInfo: |p0| rt::pure_virtual(),
        SetVariableValue: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl ScopeIterator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const ScopeIterator_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

pub type ScopeIterator_ScopeType = u32;
impl ScopeIterator {
    pub const ScopeTypeGlobal: ScopeIterator_ScopeType = 0;
    pub const ScopeTypeLocal: ScopeIterator_ScopeType = 1;
    pub const ScopeTypeWith: ScopeIterator_ScopeType = 2;
    pub const ScopeTypeClosure: ScopeIterator_ScopeType = 3;
    pub const ScopeTypeCatch: ScopeIterator_ScopeType = 4;
    pub const ScopeTypeBlock: ScopeIterator_ScopeType = 5;
    pub const ScopeTypeScript: ScopeIterator_ScopeType = 6;
    pub const ScopeTypeEval: ScopeIterator_ScopeType = 7;
    pub const ScopeTypeModule: ScopeIterator_ScopeType = 8;
    pub const ScopeTypeWasmExpressionStack: ScopeIterator_ScopeType = 9;
}

pub type ScopeIterator_VariableInfo = i32;
pub mod scope_iterator_variable_info {
    pub const kEmpty: i32 = 0;
    pub const kAllUnavailable: i32 = 1;
    pub const kAvailable: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceIterator_vtable {
    pub destroy: unsafe fn(*mut StackTraceIterator),
    pub delete: unsafe fn(*mut StackTraceIterator),
    pub Done: unsafe fn(*const StackTraceIterator) -> bool,
    pub Advance: unsafe fn(*mut StackTraceIterator),
    pub GetContextId: unsafe fn(*const StackTraceIterator) -> i32,
    pub GetReceiver: unsafe fn(*const StackTraceIterator) -> MaybeLocal_Value,
    pub GetReturnValue: unsafe fn(*const StackTraceIterator) -> Local_Value,
    pub GetFunctionDebugName: unsafe fn(*const StackTraceIterator) -> Local_String_,
    pub GetScript: unsafe fn(*const StackTraceIterator) -> v8_Local_Script_dacc5,
    pub GetSourceLocation: unsafe fn(*const StackTraceIterator) -> Location,
    pub GetFunctionLocation: unsafe fn(*const StackTraceIterator) -> Location,
    pub GetFunction: unsafe fn(*const StackTraceIterator) -> Local_Function,
    pub GetScopeIterator: unsafe fn(*const StackTraceIterator) -> unique_ptr_ScopeIterator,
    pub CanBeRestarted: unsafe fn(*const StackTraceIterator) -> bool,
    pub Evaluate: unsafe fn(*mut StackTraceIterator, usize, bool, i32) -> MaybeLocal_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceIterator {
    pub vptr: *const rt::Table,
}

pub static StackTraceIterator_VTABLE: rt::Const<(rt::VTable<StackTraceIterator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StackTraceIterator_vtable {
            destroy: StackTraceIterator::dtor,
            delete: |p0| unsafe {
                StackTraceIterator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Done: |p0| rt::pure_virtual(),
            Advance: |p0| rt::pure_virtual(),
            GetContextId: |p0| rt::pure_virtual(),
            GetReceiver: |p0| rt::pure_virtual(),
            GetReturnValue: |p0| rt::pure_virtual(),
            GetFunctionDebugName: |p0| rt::pure_virtual(),
            GetScript: |p0| rt::pure_virtual(),
            GetSourceLocation: |p0| rt::pure_virtual(),
            GetFunctionLocation: |p0| rt::pure_virtual(),
            GetFunction: |p0| rt::pure_virtual(),
            GetScopeIterator: |p0| rt::pure_virtual(),
            CanBeRestarted: |p0| rt::pure_virtual(),
            Evaluate: |p0, p1, p2, p3| rt::pure_virtual(),
        },
    },));

impl StackTraceIterator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const StackTraceIterator_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

pub type NativeAccessorType = i32;
pub mod native_accessor_type {
    pub const None_: i32 = 0;
    pub const HasGetter: i32 = 1 << 0;
    pub const HasSetter: i32 = 1 << 1;
    pub const IsValueUnavailable: i32 = 1 << 2;
}

pub type EvaluateGlobalMode = i32;
pub mod evaluate_global_mode {
    pub const kDefault: i32 = 0;
    pub const kDisableBreaks: i32 = 1;
    pub const kDisableBreaksAndThrowOnSideEffect: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PostponeInterruptsScope {
    pub scope_: unique_ptr_PostponeInterruptsScope,
}

impl rt::Destroy for PostponeInterruptsScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PostponeInterruptsScope) { PostponeInterruptsScope::dtor(this) }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct DisallowGarbageCollectionScope {
    pub internal_: [i8; 4],
}

impl rt::Destroy for DisallowGarbageCollectionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisallowGarbageCollectionScope) { DisallowGarbageCollectionScope::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableBreakScope {
    pub scope_: unique_ptr_DisableBreak,
}

impl rt::Destroy for DisableBreakScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisableBreakScope) { DisableBreakScope::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SideEffectCheckScope {
    pub isolate_: *mut Isolate,
    pub disable_break_scope_: unique_ptr_DisableBreak,
}

impl rt::Destroy for SideEffectCheckScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SideEffectCheckScope) { SideEffectCheckScope::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronTable {
    pub _empty: u8,
}

// *
// Pairs of accessors.
//
// In the case of private accessors, getters and setters are either null or
// Functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorPair {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptor {
    pub bits: u8,
    pub value: Local_Value,
    pub get: Local_Value,
    pub set: Local_Value,
}

impl PropertyDescriptor {
    #[inline(always)]
    pub unsafe fn enumerable(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_enumerable(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn has_enumerable(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_enumerable(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 1, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn configurable(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_configurable(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 2, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn has_configurable(&self) -> bool { rt::bits_get(&raw const self.bits, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_configurable(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 3, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn writable(&self) -> bool { rt::bits_get(&raw const self.bits, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_writable(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 4, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn has_writable(&self) -> bool { rt::bits_get(&raw const self.bits, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_writable(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 5, 1, value as u8) }
}

impl PropertyDescriptor {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { bits: 0, value: Local_Value::new(), get: Local_Value::new(), set: Local_Value::new() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyIterator_vtable {
    pub destroy: unsafe fn(*mut PropertyIterator),
    pub delete: unsafe fn(*mut PropertyIterator),
    pub Done: unsafe fn(*const PropertyIterator) -> bool,
    pub Advance: unsafe fn(*mut PropertyIterator) -> Maybe_bool,
    pub name: unsafe fn(*const PropertyIterator) -> Local_Name,
    pub is_native_accessor: unsafe fn(*mut PropertyIterator) -> bool,
    pub has_native_getter: unsafe fn(*mut PropertyIterator) -> bool,
    pub has_native_setter: unsafe fn(*mut PropertyIterator) -> bool,
    pub attributes: unsafe fn(*mut PropertyIterator) -> Maybe_PropertyAttribute,
    pub descriptor: unsafe fn(*mut PropertyIterator) -> Maybe_PropertyDescriptor,
    pub is_own: unsafe fn(*mut PropertyIterator) -> bool,
    pub is_array_index: unsafe fn(*mut PropertyIterator) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyIterator {
    pub vptr: *const rt::Table,
}

pub static PropertyIterator_VTABLE: rt::Const<(rt::VTable<PropertyIterator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PropertyIterator_vtable {
        destroy: PropertyIterator::dtor,
        delete: |p0| unsafe {
            PropertyIterator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Done: |p0| rt::pure_virtual(),
        Advance: |p0| rt::pure_virtual(),
        name: |p0| rt::pure_virtual(),
        is_native_accessor: |p0| rt::pure_virtual(),
        has_native_getter: |p0| rt::pure_virtual(),
        has_native_setter: |p0| rt::pure_virtual(),
        attributes: |p0| rt::pure_virtual(),
        descriptor: |p0| rt::pure_virtual(),
        is_own: |p0| rt::pure_virtual(),
        is_array_index: |p0| rt::pure_virtual(),
    },
},));

impl PropertyIterator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const PropertyIterator_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmValueObject {
    pub _empty: u8,
}
