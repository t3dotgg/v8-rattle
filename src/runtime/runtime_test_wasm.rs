// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-test-wasm.cc

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, ArrayBufferView};
use crate::include::v8_context::Context;
use crate::include::v8_exception::Exception;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{CompiledWasmModule, WasmModuleObject};
use crate::lib::__atomic::atomic::__atomic_base_i32_0;
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    GlobalTrace, MemoryTrace, vector_BigO, vector_ExportData, vector_WasmFunction, vector_WasmGlobal,
};
use crate::lib::map::WasmCompileControlsMap;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_7a4cb, __Cr_op_eq_T_T_95895, unordered_map_u32_FunctionTypeFeedback, unordered_map_u32_u32,
    unordered_map_u32_vector_u32,
};
use crate::lib::unordered_set::unordered_set_u32;
use crate::opaque::{HeapObjectSizeTag, SharedFlagTag};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::lazy_instance::{LazyMutex, LeakyObject};
use crate::src::base::logging::{CmpGEImpl_usize_i32, V8_Fatal, base_CmpEQImpl_T_i32_455_c5fa3};
use crate::src::base::memory::{base_ReadUnalignedValue_usize_28_77a81, base_WriteUnalignedValue_usize_T_53_e5471};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::{UniqueArray, base_UniqueCopyOf_T_189_36b79};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{base_VectorOf_T_256_28c37, base_VectorOf_T_256_de741, base_Vector_d161b};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::machine_type::ElementSizeInBytes;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::{AllocationHint, allocation_type, kDoubleSize, kIntSize, kThrowOnError};
use crate::src::copies::base::logging::{CmpEQImpl_ValueType_ref_fe50, CmpGEImpl_usize_u8};
use crate::src::execution::arguments::Arguments;
use crate::src::execution::frames::{DebuggableStackFrameIterator, StackFrame, WasmFrame, WasmFrame_vtable};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::casting::{
    Cast_Smi_Object_Tagged, internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_TrustedCast_T_SourceLocation_390_44d53,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::{
    FixedArray, TaggedArrayBase_FixedArray_Object, TaggedArrayBase_a8fc, TaggedArrayBase_bb52, TrustedFixedArray,
    WeakArrayList, kDefaultMode,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    IsByteArray, IsFixedArray, IsForeign, IsHeapNumber, IsJSArrayBuffer, IsJSFunction, IsJSObject,
    IsJSReceiver_Tagged_HeapObject, IsJSTypedArray, IsWasmContinuationObject, IsWasmExceptionPackage,
    IsWasmExceptionTag, IsWasmInstanceObject, IsWasmInstanceObject_Tagged_HeapObject, IsWasmModuleObject,
    IsWasmModuleObject_Tagged_HeapObject, IsWasmStringViewIter,
};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSTypedArray};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER};
use crate::src::objects::oddball::{Boolean, IsBoolean, Null};
use crate::src::objects::oddball_predicates::IsWasmNull;
use crate::src::objects::property_details::FROZEN;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime_test::PrintIndentation;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::trap_handler::handler_outside::GetRecoveredTrapCount;
use crate::src::trap_handler::trap_handler::IsTrapHandlerEnabled;
use crate::src::utils::utils::PrintF;
use crate::src::wasm::compilation_hints_generation::{EmitCompilationHintsToBuffer, WriteCompilationHintsToFile};
use crate::src::wasm::function_body_decoder::CheckHardwareSupportsSimd;
use crate::src::wasm::fuzzing::random_module_generation::{GenerateRandomWasmModule, WasmModuleGenerationOptions};
use crate::src::wasm::module_compiler::{TierUpNowForTesting, TransitiveTypeFeedbackProcessor, TriggerTierUp};
use crate::src::wasm::struct_types::{StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    ModuleTypeIndex, TypeIndex, ValueType, ValueTypeBase, kF32, kF64, kI32, kI64, kWasmI64, ref_type_kind,
};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope, kInvalidWasmCodePointer};
use crate::src::wasm::wasm_code_pointer_table::{GetProcessWideWasmCodePointerTable, WasmCodePointerTable};
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{
    CallSiteFeedback, FunctionTypeFeedback, LazilyGeneratedNames, ModuleWireBytes, TypeFeedbackStorage, WasmModule,
};
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::wasm::wasm_objects::{
    WasmDispatchTable, WasmDispatchTableForImports, WasmExceptionPackage, WasmExportedFunction,
    WasmExportedFunctionData, WasmFunctionData, WasmInstanceObject, WasmInternalFunction, WasmMemoryObject,
    WasmToJSObject, WasmTrustedInstanceData, kUnshareStrings,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_tracing::{
    GetWasmTracesForTesting, GlobalTraceEntry, GlobalTracingInfo, MemoryTraceEntry, MemoryTracingInfo,
    PrintGlobalTraceString, PrintMemoryTraceString,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

pub unsafe fn CrashUnlessFuzzing(isolate: *mut Isolate) -> Tagged_Object {
    rt::check!((*v8_flags.p()).fuzzing.to_bool(), V8_Fatal, c"v8_flags.fuzzing");
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileControls {
    pub MaxWasmBufferSize: u32,
    pub AllowAnySizeForAsync: bool,
}

impl WasmCompileControls {
    #[inline]
    pub unsafe fn new() -> Self { Self { MaxWasmBufferSize: u32::MAX, AllowAnySizeForAsync: true } }
}

/// We need per-isolate controls, because we sometimes run tests in multiple
/// isolates concurrently. Methods need to hold the accompanying mutex on access.
/// To avoid upsetting the static initializer count, we lazy initialize this.
pub static GetPerIsolateWasmControls_object: rt::Global<LeakyObject<WasmCompileControlsMap, 24>> = rt::Global::zeroed();

pub static GetPerIsolateWasmControls_object_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn GetPerIsolateWasmControls() -> *mut WasmCompileControlsMap {
    // We need per-isolate controls, because we sometimes run tests in multiple
    // isolates concurrently. Methods need to hold the accompanying mutex on access.
    // To avoid upsetting the static initializer count, we lazy initialize this.
    if GetPerIsolateWasmControls_object_guard.begin() {
        LeakyObject::<WasmCompileControlsMap, 24>::base_ctor_233_05fa0(GetPerIsolateWasmControls_object.p());
        GetPerIsolateWasmControls_object_guard.end();
    }
    LeakyObject::<WasmCompileControlsMap, 24>::base_get_79fc9(GetPerIsolateWasmControls_object.p())
}

pub static g_PerIsolateWasmControlsMutex: rt::Global<LazyMutex> = rt::Global::zeroed();

pub unsafe fn IsWasmCompileAllowed(
    isolate: *mut crate::include::v8_isolate::Isolate,
    value: Local<Value>,
    is_async: bool,
) -> bool {
    let _guard = rt::scoped(LockGuard::<Mutex>::new(LazyMutex::base_Pointer_929a2(g_PerIsolateWasmControlsMutex.p())));
    let ctrls = WasmCompileControlsMap::at_Isolate_ptr_ref(GetPerIsolateWasmControls(), &raw const isolate)
        as *const WasmCompileControls;
    (is_async && (*ctrls).AllowAnySizeForAsync)
        || (Value::IsArrayBuffer(Local::<Value>::op_arrow(&raw const value))
            && ArrayBufferBase::ByteLength(
                Local::<ArrayBuffer>::op_arrow(&value.v8_As_const_432_fa655::<ArrayBuffer>()) as *const ArrayBufferBase,
            ) <= (*ctrls).MaxWasmBufferSize as usize)
        || (Value::IsArrayBufferView(Local::<Value>::op_arrow(&raw const value))
            && ArrayBufferView::ByteLength(Local::<ArrayBufferView>::op_arrow(
                &value.v8_As_const_432_fa655::<ArrayBufferView>(),
            )) <= (*ctrls).MaxWasmBufferSize as usize)
}

/// Use the compile controls for instantiation, too
pub unsafe fn IsWasmInstantiateAllowed(
    isolate: *mut crate::include::v8_isolate::Isolate,
    module_or_bytes: Local<Value>,
    is_async: bool,
) -> bool {
    let _guard = rt::scoped(LockGuard::<Mutex>::new(LazyMutex::base_Pointer_929a2(g_PerIsolateWasmControlsMutex.p())));
    let ctrls = WasmCompileControlsMap::at_Isolate_ptr_ref(GetPerIsolateWasmControls(), &raw const isolate)
        as *const WasmCompileControls;
    if is_async && (*ctrls).AllowAnySizeForAsync {
        return true;
    }
    if !Value::IsWasmModuleObject(Local::<Value>::op_arrow(&raw const module_or_bytes)) {
        return IsWasmCompileAllowed(isolate, module_or_bytes, is_async);
    }
    let module = Local::<WasmModuleObject>::v8_Cast_T_416_d5435::<Value>(module_or_bytes);
    {
        rt::temp!(t_1, CompiledWasmModule);
        WasmModuleObject::GetCompiledModule(t_1.p(), Local::<WasmModuleObject>::op_arrow(&raw const module));
        CompiledWasmModule::GetWireBytesRef(t_1.live()).size() as u32 <= (*ctrls).MaxWasmBufferSize
    }
}

pub unsafe fn NewRangeException(isolate: *mut crate::include::v8_isolate::Isolate, message: *const i8) -> Local<Value> {
    Exception::RangeError(
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromOneByte(
            isolate,
            message as *const u8,
            new_string_type::kNormal,
            -1,
        )),
        Local::<Value>::new(),
    )
}

pub unsafe fn ThrowRangeException(isolate: *mut crate::include::v8_isolate::Isolate, message: *const i8) {
    crate::include::v8_isolate::Isolate::ThrowException(isolate, NewRangeException(isolate, message));
}

pub unsafe fn WasmModuleOverride(isolate: *mut crate::include::v8_isolate::Isolate, source: Local<Value>) -> bool {
    if IsWasmCompileAllowed(isolate, source, false) {
        return false;
    }
    ThrowRangeException(isolate, c"Sync compile not allowed".as_ptr());
    true
}

pub unsafe fn WasmModuleOverride_plain(p0: *mut crate::include::v8_isolate::Isolate, p1: usize) -> bool {
    WasmModuleOverride(p0, rt::same_bytes(p1))
}

pub unsafe fn WasmInstanceOverride(isolate: *mut crate::include::v8_isolate::Isolate, source: Local<Value>) -> bool {
    if IsWasmInstantiateAllowed(isolate, source, false) {
        return false;
    }
    ThrowRangeException(isolate, c"Sync instantiate not allowed".as_ptr());
    true
}

pub unsafe fn WasmInstanceOverride_plain(p0: *mut crate::include::v8_isolate::Isolate, p1: usize) -> bool {
    WasmInstanceOverride(p0, rt::same_bytes(p1))
}

/// Returns a callable object. The object returns the difference of its two
/// parameters when it is called.
pub unsafe fn Runtime_SetWasmCompileControls(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Returns a callable object. The object returns the difference of its two
    // parameters when it is called.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SetWasmCompileControls(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetWasmCompileControls(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 2 || !IsSmi_Tagged_Object(args.op_index(0)) || !IsBoolean(args.op_index(1)) {
        return CrashUnlessFuzzing(isolate);
    }
    let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
    let block_size = args.smi_value_at(0);
    let allow_async = Boolean::ToBool(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Boolean>(
            args.op_index(1),
            SourceLocation::CurrentIfDebug(),
        )
        .op_arrow(),
        isolate,
    );
    let _guard = rt::scoped(LockGuard::<Mutex>::new(LazyMutex::base_Pointer_929a2(g_PerIsolateWasmControlsMutex.p())));
    let ctrl =
        WasmCompileControlsMap::__Cr_op_index_Isolate_ptr_ref_97dfa(GetPerIsolateWasmControls(), &raw const v8_isolate);
    (*ctrl).AllowAnySizeForAsync = allow_async;
    (*ctrl).MaxWasmBufferSize = block_size as u32;
    crate::include::v8_isolate::Isolate::v8_SetWasmModuleCallback_fn_bfcea(v8_isolate, Some(WasmModuleOverride_plain));
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_SetWasmInstantiateControls(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SetWasmInstantiateControls(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetWasmInstantiateControls(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
    crate::include::v8_isolate::Isolate::v8_SetWasmInstanceCallback_fn_2ccf9(
        v8_isolate,
        Some(WasmInstanceOverride_plain),
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn WasmStackSize(isolate: *mut Isolate) -> i32 {
    // TODO(wasm): Fix this for mixed JS/Wasm stacks with both --trace and
    // --trace-wasm.
    let mut n: i32 = 0;
    {
        rt::local!(it, DebuggableStackFrameIterator);
        DebuggableStackFrameIterator::ctor(it, isolate);
        while !DebuggableStackFrameIterator::done(it) {
            if DebuggableStackFrameIterator::is_wasm(it) {
                n = n.wrapping_add(1);
            }
            DebuggableStackFrameIterator::Advance(it);
        }
    }
    n
}

/// TODO(jkummerow): I think this should just iterate the WasmCodePointerTable
/// directly, not individual dispatch tables.
pub unsafe fn Runtime_CountUnoptimizedWasmToJSWrapper(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // TODO(jkummerow): I think this should just iterate the WasmCodePointerTable
    // directly, not individual dispatch tables.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CountUnoptimizedWasmToJSWrapper(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CountUnoptimizedWasmToJSWrapper(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    if args.length() != 1 || !IsWasmInstanceObject(args.op_index(0)) {
        return CrashUnlessFuzzing(isolate);
    }
    let instance_object = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmInstanceObject>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    let trusted_data =
        WasmInstanceObject::trusted_data(instance_object.op_arrow(), IsolateForSandbox::new_Isolate(isolate));
    let wrapper_entry = Builtins::EmbeddedEntryOf(builtin::WasmToJsWrapperAsm);
    let mut result: i32 = 0;
    let dispatch_table = WasmTrustedInstanceData::dispatch_table_for_imports(trusted_data.op_arrow());
    let import_count = WasmDispatchTableForImports::length(dispatch_table.op_arrow());
    let cpt = GetProcessWideWasmCodePointerTable();
    for i in 0..import_count {
        if WasmCodePointerTable::EntrypointEqualTo(
            cpt,
            WasmDispatchTableForImports::target(dispatch_table.op_arrow(), i),
            wrapper_entry,
        ) {
            result = result.wrapping_add(1);
        }
    }
    let dispatch_tables = WasmTrustedInstanceData::dispatch_tables(trusted_data.op_arrow());
    let table_count = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
        dispatch_tables.op_arrow() as *const TrustedFixedArrayBase,
    ));
    for table_index in 0..table_count {
        if TaggedArrayBase_a8fc::internal_get_u32_const_c2ed7(
            dispatch_tables.op_arrow() as *const TaggedArrayBase_a8fc,
            table_index,
        )
        .base
        .base
        .op_eq::<1>(Smi::zero().base)
        {
            continue;
        }
        let table = internal_TrustedCast_T_SourceLocation_390_44d53::<TrustedObject, WasmDispatchTable>(
            TaggedArrayBase_a8fc::internal_get_u32_const_c2ed7(
                dispatch_tables.op_arrow() as *const TaggedArrayBase_a8fc,
                table_index,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let table_size = WasmDispatchTable::length(table.op_arrow());
        for entry_index in 0..table_size {
            let target = WasmDispatchTable::target(table.op_arrow(), entry_index);
            if target.op_ne(kInvalidWasmCodePointer)
                && WasmCodePointerTable::EntrypointEqualTo(cpt, target, wrapper_entry)
            {
                result = result.wrapping_add(1);
            }
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(result).base)
}

pub unsafe fn Runtime_HasUnoptimizedWasmToJSWrapper(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_HasUnoptimizedWasmToJSWrapper(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasUnoptimizedWasmToJSWrapper(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    if args.length() != 1 || !IsJSFunction(args.op_index(0)) {
        return CrashUnlessFuzzing(isolate);
    }
    let function = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    let sfi = JSFunction::shared(function.op_arrow());
    if !SharedFunctionInfo::HasWasmFunctionData(sfi.op_arrow(), IsolateForSandbox::new_Isolate(isolate)) {
        return Tagged_Object::new_TaggedImpl_1_usize(Heap::ToBoolean(Isolate::heap(isolate), false).base.base);
    }
    let func_data = SharedFunctionInfo::wasm_function_data(sfi.op_arrow());
    let call_target = WasmInternalFunction::call_target(WasmFunctionData::internal(func_data.op_arrow()).op_arrow());
    let wrapper_entry = Builtins::EmbeddedEntryOf(builtin::WasmToJsWrapperAsm);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(
            Isolate::heap(isolate),
            WasmCodePointerTable::EntrypointEqualTo(GetProcessWideWasmCodePointerTable(), call_target, wrapper_entry),
        )
        .base
        .base,
    )
}

pub unsafe fn Runtime_WasmTraceEnter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_WasmTraceEnter(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmTraceEnter(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // This isn't exposed to fuzzers so doesn't need to handle invalid arguments.
    PrintIndentation(WasmStackSize(isolate));
    // Find the caller wasm frame.
    rt::local!(wasm_code_ref_scope, WasmCodeRefScope);
    WasmCodeRefScope::ctor(wasm_code_ref_scope);
    let _wasm_code_ref_scope = rt::guard(wasm_code_ref_scope);
    rt::local!(it, DebuggableStackFrameIterator);
    DebuggableStackFrameIterator::ctor(it, isolate);
    let frame = WasmFrame::cast(DebuggableStackFrameIterator::frame(it) as *mut StackFrame);
    // Find the function name.
    let func_index = WasmFrame::GetInnermostFunctionIndex(frame);
    let module = WasmTrustedInstanceData::module(
        ((**(frame as *const *const WasmFrame_vtable)).trusted_instance_data)(frame).op_arrow(),
    );
    let wire_bytes = ModuleWireBytes::new(NativeModule::wire_bytes(WasmFrame::native_module(frame)));
    let name_ref = LazilyGeneratedNames::LookupFunctionName(
        &raw mut (*(module as *mut WasmModule)).lazily_generated_names,
        wire_bytes,
        func_index as u32,
    );
    let name = ModuleWireBytes::GetNameOrNull(&raw const wire_bytes, name_ref);
    let code: *mut WasmCode = WasmFrame::wasm_code(frame);
    PrintF(
        if WasmCode::is_liftoff(code) { c"~".as_ptr() as *const [i8; 2] } else { c"*".as_ptr() as *const [i8; 2] }
            as *const i8,
        rt::va!(),
    );
    if name.empty() {
        PrintF(c"wasm-function[%d] {\n".as_ptr(), rt::va!(func_index));
    } else {
        PrintF(c"wasm-function[%d] \"%.*s\" {\n".as_ptr(), rt::va!(func_index, name.length(), name.begin()));
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_WasmTraceExit(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_WasmTraceExit(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmTraceExit(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // This isn't exposed to fuzzers so doesn't need to handle invalid arguments.
    let return_addr_smi = Cast_Smi_Object_Tagged(args.op_index(0), SourceLocation::CurrentIfDebug());
    PrintIndentation(WasmStackSize(isolate));
    PrintF(c"}".as_ptr(), rt::va!());
    // Find the caller wasm frame.
    rt::local!(wasm_code_ref_scope, WasmCodeRefScope);
    WasmCodeRefScope::ctor(wasm_code_ref_scope);
    let _wasm_code_ref_scope = rt::guard(wasm_code_ref_scope);
    rt::local!(it, DebuggableStackFrameIterator);
    DebuggableStackFrameIterator::ctor(it, isolate);
    let frame = WasmFrame::cast(DebuggableStackFrameIterator::frame(it) as *mut StackFrame);
    let func_index = WasmFrame::GetInnermostFunctionIndex(frame);
    let module = WasmTrustedInstanceData::module(
        ((**(frame as *const *const WasmFrame_vtable)).trusted_instance_data)(frame).op_arrow(),
    );
    let sig = (*vector_WasmFunction::op_index_const(&raw const (*module).functions, func_index as usize)).sig;
    let num_returns = Signature::<ValueType>::return_count(sig);
    // If we have no returns, we should have passed {Smi::zero()}.
    if num_returns == 1 {
        let return_type = Signature::<ValueType>::GetReturn(sig, 0);
        match return_type.base.kind() {
            kI32 => {
                let value = base_ReadUnalignedValue_usize_28_77a81::<i32>(return_addr_smi.base.ptr());
                PrintF(c" -> %d\n".as_ptr(), rt::va!(value));
            }
            kI64 => {
                let value = base_ReadUnalignedValue_usize_28_77a81::<isize>(return_addr_smi.base.ptr());
                PrintF(c" -> %ld\n".as_ptr(), rt::va!(value));
            }
            kF32 => {
                let value = base_ReadUnalignedValue_usize_28_77a81::<f32>(return_addr_smi.base.ptr());
                PrintF(c" -> %f\n".as_ptr(), rt::va!(value as f64));
            }
            kF64 => {
                let value = base_ReadUnalignedValue_usize_28_77a81::<f64>(return_addr_smi.base.ptr());
                PrintF(c" -> %f\n".as_ptr(), rt::va!(value));
            }
            _ => {
                PrintF(c" -> Unsupported type\n".as_ptr(), rt::va!());
            }
        }
    } else {
        // TODO(wasm) Handle multiple return values.
        PrintF(c"\n".as_ptr(), rt::va!());
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn DisallowWasmCodegenFromStringsCallback(context: Local<Context>, source: Local<String_>) -> bool { false }

pub unsafe fn DisallowWasmCodegenFromStringsCallback_plain(p0: usize, p1: usize) -> bool {
    DisallowWasmCodegenFromStringsCallback(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn Runtime_DisallowWasmCodegen(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DisallowWasmCodegen(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DisallowWasmCodegen(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 || !IsBoolean(args.op_index(0)) {
        return CrashUnlessFuzzing(isolate);
    }
    let flag = Boolean::ToBool(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Boolean>(
            args.op_index(0),
            SourceLocation::CurrentIfDebug(),
        )
        .op_arrow(),
        isolate,
    );
    let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
    crate::include::v8_isolate::Isolate::SetAllowWasmCodeGenerationCallback(
        v8_isolate,
        if flag { Some(DisallowWasmCodegenFromStringsCallback_plain) } else { None },
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_IsWasmCode(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_IsWasmCode(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsWasmCode(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 || !IsJSFunction(args.op_index(0)) {
        return CrashUnlessFuzzing(isolate);
    }
    let function = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    let code = JSFunction::code(function.op_arrow(), IsolateForSandbox::new_Isolate(isolate));
    let is_js_to_wasm = Code::kind(code.op_arrow()) == code_kind::JS_TO_WASM_FUNCTION
        || Code::builtin_id(code.op_arrow()) == builtin::JSToWasmWrapper;
    Tagged_Object::new_TaggedImpl_1_usize(Heap::ToBoolean(Isolate::heap(isolate), is_js_to_wasm).base.base)
}

pub unsafe fn Runtime_IsWasmTrapHandlerEnabled(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_IsWasmTrapHandlerEnabled(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsWasmTrapHandlerEnabled(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(Heap::ToBoolean(Isolate::heap(isolate), IsTrapHandlerEnabled()).base.base)
}

pub unsafe fn Runtime_IsWasmPartialOOBWriteNoop(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_IsWasmPartialOOBWriteNoop(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsWasmPartialOOBWriteNoop(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), (*v8_flags.p()).wasm_partial_oob_writes_are_noops.to_bool()).base.base,
    )
}

pub unsafe fn Runtime_GenerateWasmCompilationHints(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GenerateWasmCompilationHints(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GenerateWasmCompilationHints(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    if !(*v8_flags.p()).wasm_generate_compilation_hints.to_bool()
        && !(*v8_flags.p()).trace_wasm_generate_compilation_hints.to_bool()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    if args.length() != 1 || !IsWasmInstanceObject(args.op_index(0)) {
        PrintF(c"Pass a Wasm instance as the first and only argument!\n".as_ptr(), rt::va!());
        return CrashUnlessFuzzing(isolate);
    }
    let instance = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmInstanceObject>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    let native_module = WasmTrustedInstanceData::native_module(
        WasmInstanceObject::trusted_data(instance.op_arrow(), IsolateForSandbox::new_Isolate(isolate)).op_arrow(),
    );
    let module = NativeModule::module(native_module);
    TransitiveTypeFeedbackProcessor::ProcessAll(
        isolate,
        WasmInstanceObject::trusted_data(instance.op_arrow(), IsolateForSandbox::new_Isolate(isolate)),
    );
    if (*v8_flags.p()).trace_wasm_generate_compilation_hints.to_bool() {
        let _compilation_hints_mutex_guard =
            rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(module as *mut WasmModule)).compilation_hints_mutex));
        let _mutex = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(module as *mut WasmModule)).type_feedback.mutex));
        let num_imported_functions = (*module).num_imported_functions as i32;
        let num_total_functions = vector_WasmFunction::size(&raw const (*module).functions) as i32;
        for i in num_imported_functions..num_total_functions {
            rt::local!(code_ref_scope, WasmCodeRefScope);
            WasmCodeRefScope::ctor(code_ref_scope);
            let _code_ref_scope = rt::guard(code_ref_scope);
            let code = NativeModule::GetCode(native_module, i as u32);
            if !code.is_null() {
                if !WasmCode::is_liftoff(code) {
                    PrintF(c"You're holding it wrong! Don't call %%GenerateWasmCompilationHints after triggering tier-up!\n".as_ptr(), rt::va!());
                    return CrashUnlessFuzzing(isolate);
                }
                if unordered_set_u32::contains(&raw const (*(module as *mut WasmModule)).marked_for_tierup, &(i as u32))
                {
                    PrintF(c"%d: optimized\n".as_ptr(), rt::va!(i));
                } else {
                    PrintF(c"%d: compiled\n".as_ptr(), rt::va!(i));
                }
            } else {
                PrintF(c"%d: uncompiled\n".as_ptr(), rt::va!(i));
            }
        }
        let feedback = &raw mut (*(module as *mut WasmModule)).type_feedback.feedback_for_function;
        for func_index in num_imported_functions..num_total_functions {
            PrintF(c"%d".as_ptr(), rt::va!(func_index));
            let it = unordered_map_u32_FunctionTypeFeedback::__Cr_find_u32_ref_b6466(feedback, &(func_index as u32));
            if __Cr_op_eq_T_T_95895::<u32, FunctionTypeFeedback>(
                it,
                unordered_map_u32_FunctionTypeFeedback::end(feedback),
            ) {
                PrintF(c" no feedback\n".as_ptr(), rt::va!());
                continue;
            }
            PrintF(c"\n".as_ptr(), rt::va!());
            let feedback_for_function = &raw mut (*it.op_arrow()).second;
            let mut num_slot: usize = 0;
            while num_slot
                < UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::size(
                    &raw const (*feedback_for_function).feedback_vector,
                )
            {
                let slot = UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::base_op_index_usize_const_a2667(
                    &raw const (*feedback_for_function).feedback_vector,
                    num_slot,
                );
                let mut total_count_at_slot: i32 = 0;
                for call in 0..CallSiteFeedback::num_cases(slot) {
                    total_count_at_slot = total_count_at_slot.wrapping_add(CallSiteFeedback::call_count(slot, call));
                }
                PrintF(
                    c"  slot %d, offset %d: total relative call count %lf\n".as_ptr(),
                    rt::va!(
                        num_slot as i32,
                        *vector_BigO::op_index(
                            unordered_map_u32_vector_u32::__Cr_op_index_u32_ref_ffdcb(
                                &raw mut (*(module as *mut WasmModule)).feedback_slots_to_wire_byte_offsets,
                                &mut (func_index as u32)
                            ),
                            num_slot
                        ),
                        total_count_at_slot as f64 / (*feedback_for_function).num_invocations as f64
                    ),
                );
                if *UniqueArray::<u32, *mut u32>::base_op_index_usize_const_9276d(
                    &raw const (*feedback_for_function).call_targets,
                    num_slot,
                ) != FunctionTypeFeedback::kCallIndirect
                    && *UniqueArray::<u32, *mut u32>::base_op_index_usize_const_9276d(
                        &raw const (*feedback_for_function).call_targets,
                        num_slot,
                    ) != FunctionTypeFeedback::kCallRef
                {
                    PrintF(c"    direct call to %d\n".as_ptr(), rt::va!(CallSiteFeedback::function_index(slot, 0)));
                } else {
                    let mut call: i32 = 0;
                    while call < CallSiteFeedback::num_cases(slot) {
                        // We floor the percentage so we do not end up with a sum of over
                        // 100.
                        PrintF(
                            c"    call to %d, percentage %d\n".as_ptr(),
                            rt::va!(
                                CallSiteFeedback::function_index(slot, call),
                                rt::f64_to_i32(rt::math::floor(
                                    CallSiteFeedback::call_count(slot, call) as f64 * 1e02 / total_count_at_slot as f64
                                ))
                            ),
                        );
                        call = call.wrapping_add(1);
                    }
                }
                num_slot = num_slot.wrapping_add(1);
            }
        }
    }
    if (*v8_flags.p()).wasm_generate_compilation_hints.to_bool() {
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator(isolate), c"wasm::EmitCompilationHintsToBuffer".as_ptr());
        let _zone = rt::guard(zone);
        let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
        EmitCompilationHintsToBuffer(&raw mut buffer, native_module);
        WriteCompilationHintsToFile(&raw mut buffer, native_module);
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_GetWasmRecoveredTrapCount(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetWasmRecoveredTrapCount(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetWasmRecoveredTrapCount(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trap_count = GetRecoveredTrapCount();
    FactoryBase::<Factory>::NewNumberFromSize_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, trap_count)
        .internal_op_deref_const_8c205()
        .base
}

pub unsafe fn Runtime_GetWasmExceptionTagId(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetWasmExceptionTagId(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetWasmExceptionTagId(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 2
        || !IsWasmExceptionPackage(args.op_index(0))
        || !IsWasmInstanceObject(args.op_index(1))
        || !WasmTrustedInstanceData::has_tags_table(
            WasmInstanceObject::trusted_data(
                args.at::<WasmInstanceObject>(1).internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            )
            .op_arrow(),
        )
    {
        return CrashUnlessFuzzing(isolate);
    }
    let exception = DirectHandle::<WasmExceptionPackage>::internal_new_T_674_f08ef(args.at::<WasmExceptionPackage>(0));
    let instance_object =
        DirectHandle::<WasmInstanceObject>::internal_new_T_674_f08ef(args.at::<WasmInstanceObject>(1));
    let trusted_data = DirectHandle::<WasmTrustedInstanceData>::internal_new_T_Isolate_ptr_439a9(
        WasmInstanceObject::trusted_data(
            instance_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ),
        isolate,
    );
    let tag = WasmExceptionPackage::GetExceptionTag(isolate, exception);
    rt::check!(IsWasmExceptionTag(tag.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsWasmExceptionTag(*tag)");
    let tags_table = DirectHandle::<TrustedFixedArray>::internal_new_T_Isolate_ptr_439a9(
        WasmTrustedInstanceData::tags_table(trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let tags_table_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::length(
        tags_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TrustedFixedArrayBase,
    ));
    for index in 0..tags_table_len {
        if TaggedArrayBase_bb52::internal_get_u32_const_83419(
            tags_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_bb52,
            index,
        )
        .base
        .op_eq::<1>(tag.internal_op_deref_const_1a7e3().base)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromUInt(index).base);
        }
    }
    CrashUnlessFuzzing(isolate)
}

pub unsafe fn Runtime_GetWasmExceptionValues(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetWasmExceptionValues(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetWasmExceptionValues(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 || !IsWasmExceptionPackage(args.op_index(0)) {
        return CrashUnlessFuzzing(isolate);
    }
    let exception = DirectHandle::<WasmExceptionPackage>::internal_new_T_674_f08ef(args.at::<WasmExceptionPackage>(0));
    let values_obj = WasmExceptionPackage::GetExceptionValues(isolate, exception);
    if !IsFixedArray(values_obj.internal_op_deref_const_1a7e3()) {
        // Only called with correct input (unless fuzzing).
        return CrashUnlessFuzzing(isolate);
    }
    let values =
        internal_Cast_T_SourceLocation_520_cef79::<Object, FixedArray>(values_obj, SourceLocation::CurrentIfDebug());
    let values_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
        values.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
    ));
    let externalized_values = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            values_len,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    for i in 0..values_len {
        let mut value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                values.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            isolate,
        );
        if IsWasmNull(value.internal_op_deref_const_1a7e3()) {
            value = DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(
                FactoryBase::<Factory>::internal_null_value_df4cf(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        } else if !IsSmi_Tagged_Object(value.internal_op_deref_const_1a7e3()) {
            // When fuzzers use this function, don't leak anything that the JS side
            // can't handle.
            // Probably a stringview_wtf8.
            if IsByteArray(value.internal_op_deref_const_1a7e3())
                || IsWasmContinuationObject(value.internal_op_deref_const_1a7e3())
                || IsWasmExceptionPackage(value.internal_op_deref_const_1a7e3())
                || IsWasmStringViewIter(value.internal_op_deref_const_1a7e3())
                || IsForeign(value.internal_op_deref_const_1a7e3())
            {
                return CrashUnlessFuzzing(isolate);
            }
            value = WasmToJSObject(isolate, value, kUnshareStrings);
        }
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            externalized_values.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase_FixedArray_Object,
            i,
            value.internal_op_deref_const_1a7e3(),
            kDefaultMode,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(externalized_values),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_WasmGetNumberOfInstances(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_WasmGetNumberOfInstances(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmGetNumberOfInstances(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 || !IsWasmModuleObject(args.op_index(0)) {
        return CrashUnlessFuzzing(isolate);
    }
    let module_obj = internal_Cast_Tagged_Object_SourceLocation_520_19179::<
        crate::src::wasm::wasm_objects::WasmModuleObject,
    >(args.op_index(0), SourceLocation::CurrentIfDebug());
    let mut instance_count: u32 = 0;
    let weak_instance_list = Script::wasm_weak_instance_list(
        crate::src::wasm::wasm_objects::WasmModuleObject::script(module_obj.op_arrow()).op_arrow(),
    );
    let weak_instance_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
        weak_instance_list.op_arrow(),
    ));
    for i in 0..weak_instance_len {
        if WeakArrayList::Get(weak_instance_list.op_arrow(), i)
            .base
            .IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
        {
            instance_count = instance_count.wrapping_add(1);
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromUInt(instance_count).base)
}

pub unsafe fn Runtime_WasmNumCodeSpaces(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_WasmNumCodeSpaces(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmNumCodeSpaces(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 || !IsJSObject(args.op_index(0)) {
        return CrashUnlessFuzzing(isolate);
    }
    let argument = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(0));
    let num_spaces: usize = if IsWasmInstanceObject_Tagged_HeapObject(argument.internal_op_deref_const_6bcd5().base) {
        NativeModule::GetNumberOfCodeSpacesForTesting(WasmTrustedInstanceData::native_module(
            WasmInstanceObject::trusted_data(
                internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, WasmInstanceObject>(
                    argument.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            )
            .op_arrow(),
        ))
    } else if IsWasmModuleObject_Tagged_HeapObject(argument.internal_op_deref_const_6bcd5().base) {
        NativeModule::GetNumberOfCodeSpacesForTesting(CppGCManaged_Ptr::<NativeModule>::op_arrow(
            &mut rt::scoped(crate::src::wasm::wasm_objects::WasmModuleObject::native_module(
                internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, crate::src::wasm::wasm_objects::WasmModuleObject>(
                    argument.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ))
            .0,
        ))
    } else {
        return CrashUnlessFuzzing(isolate);
    };
    FactoryBase::<Factory>::NewNumberFromSize_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, num_spaces)
        .internal_op_deref_const_8c205()
        .base
}

pub unsafe fn Runtime_WasmTraceGlobal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_WasmTraceGlobal(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmTraceGlobal(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    rt::check!((*v8_flags.p()).trace_wasm_globals.to_bool(), V8_Fatal, c"v8_flags.trace_wasm_globals");
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 || !IsSmi_Tagged_Object(args.op_index(0)) {
        return CrashUnlessFuzzing(isolate);
    }
    let info_addr = Cast_Smi_Object_Tagged(args.op_index(0), SourceLocation::CurrentIfDebug());
    let info = info_addr.base.ptr() as *mut GlobalTracingInfo;
    rt::local!(wasm_code_ref_scope, WasmCodeRefScope);
    WasmCodeRefScope::ctor(wasm_code_ref_scope);
    let _wasm_code_ref_scope = rt::guard(wasm_code_ref_scope);
    rt::local!(it, DebuggableStackFrameIterator);
    DebuggableStackFrameIterator::ctor(it, isolate);
    let frame = WasmFrame::cast(DebuggableStackFrameIterator::frame(it) as *mut StackFrame);
    let module = WasmTrustedInstanceData::module(
        ((**(frame as *const *const WasmFrame_vtable)).trusted_instance_data)(frame).op_arrow(),
    );
    let global = vector_WasmGlobal::op_index_const(&raw const (*module).globals, (*info).global_index as usize);
    let tier = WasmCode::tier(WasmFrame::wasm_code(frame));
    let value = WasmTrustedInstanceData::GetGlobalValue(
        ((**(frame as *const *const WasmFrame_vtable)).trusted_instance_data)(frame).op_arrow(),
        isolate,
        global,
    );
    let mut trace_entry = GlobalTraceEntry {
        function_index: WasmFrame::GetInnermostFunctionIndex(frame),
        global_index: (*info).global_index,
        frame_position: ((**(frame as *const *const WasmFrame_vtable)).position)(frame),
        tier,
        kind: (*global).type_.base.kind(),
        is_store: (*info).is_store != 0,
        value_bytes: [0; 16],
    };
    let _cmp = CmpGEImpl_usize_u8(size_of::<[u8; 16]>(), WasmValue::type_(&raw const value).base.value_kind_size());
    rt::check!(_cmp, V8_Fatal, c"sizeof(trace_entry.value_bytes) >= value.type().value_kind_size()");
    if WasmValue::type_(&raw const value).base.is_numeric() {
        WasmValue::CopyTo(&raw const value, &raw mut trace_entry.value_bytes as *mut u8);
    } else {
        let ref_handle = WasmValue::to_ref(&raw const value);
        base_WriteUnalignedValue_usize_T_53_e5471::<usize>(
            &raw mut trace_entry.value_bytes as *mut u8 as usize,
            ref_handle.internal_op_deref_const_1a7e3().base.ptr(),
        );
    }
    let traces = GetWasmTracesForTesting();
    if (*traces).should_store_trace {
        GlobalTrace::__Cr_push_back_T_e0fab(&raw mut (*traces).global_trace, &raw const trace_entry);
    } else {
        rt::local!(ss, ostringstream);
        ostringstream::ctor(ss);
        let _ss = rt::guard(ss);
        PrintGlobalTraceString(&raw const trace_entry, WasmFrame::native_module(frame), ss as *mut ostream);
        op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\n".as_ptr());
        {
            rt::temp!(t_1, string);
            PrintF(
                c"%s".as_ptr(),
                rt::va!(string::__Cr_c_str_const_e0295({
                    ostringstream::str__const(t_1.p(), ss);
                    t_1.live()
                })),
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_WasmTraceMemory(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_WasmTraceMemory(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmTraceMemory(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 || !IsSmi_Tagged_Object(args.op_index(0)) {
        return CrashUnlessFuzzing(isolate);
    }
    let info_addr = Cast_Smi_Object_Tagged(args.op_index(0), SourceLocation::CurrentIfDebug());
    let info = info_addr.base.ptr() as *mut MemoryTracingInfo;
    // Find the caller wasm frame.
    rt::local!(wasm_code_ref_scope, WasmCodeRefScope);
    WasmCodeRefScope::ctor(wasm_code_ref_scope);
    let _wasm_code_ref_scope = rt::guard(wasm_code_ref_scope);
    rt::local!(it, DebuggableStackFrameIterator);
    DebuggableStackFrameIterator::ctor(it, isolate);
    rt::check!(!DebuggableStackFrameIterator::done(it), V8_Fatal, c"!it.done()");
    rt::check!(DebuggableStackFrameIterator::is_wasm(it), V8_Fatal, c"it.is_wasm()");
    let frame = WasmFrame::cast(DebuggableStackFrameIterator::frame(it) as *mut StackFrame);
    let tier = WasmCode::tier(WasmFrame::wasm_code(frame));
    let mem_rep = (*info).mem_rep;
    let address = (BackingStore::buffer_start(CppGCManaged_Ptr::<BackingStore>::op_arrow(
        &mut rt::scoped(WasmMemoryObject::backing_store(
            WasmTrustedInstanceData::memory_object(
                ((**(frame as *const *const WasmFrame_vtable)).trusted_instance_data)(frame).op_arrow(),
                (*info).mem_index as i32,
            )
            .op_arrow(),
        ))
        .0,
    )) as usize)
        .wrapping_add((*info).offset);
    let mut trace_entry = MemoryTraceEntry {
        offset: (*info).offset,
        function_index: WasmFrame::GetInnermostFunctionIndex(frame),
        mem_index: (*info).mem_index,
        frame_position: ((**(frame as *const *const WasmFrame_vtable)).position)(frame),
        tier,
        representation: mem_rep,
        is_store: (*info).is_store != 0,
        value_bytes: [0; 16],
    };
    let mem_rep_size = ElementSizeInBytes(mem_rep);
    let _cmp = CmpGEImpl_usize_i32(size_of::<[u8; 16]>(), mem_rep_size);
    rt::check!(_cmp, V8_Fatal, c"sizeof(trace_entry.value_bytes) >= mem_rep_size");
    rt::memcpy(&raw mut trace_entry.value_bytes as *mut rt::c_void, address as *mut rt::c_void, mem_rep_size as usize);
    let traces = GetWasmTracesForTesting();
    if (*traces).should_store_trace {
        MemoryTrace::__Cr_push_back_T_e0fab(&raw mut (*traces).memory_trace, &raw const trace_entry);
    } else {
        rt::local!(ss, ostringstream);
        ostringstream::ctor(ss);
        let _ss = rt::guard(ss);
        PrintMemoryTraceString(&raw const trace_entry, WasmFrame::native_module(frame), ss as *mut ostream);
        op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\n".as_ptr());
        {
            rt::temp!(t_1, string);
            PrintF(
                c"%s".as_ptr(),
                rt::va!(string::__Cr_c_str_const_e0295({
                    ostringstream::str__const(t_1.p(), ss);
                    t_1.live()
                })),
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_WasmTierUpFunction(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_WasmTierUpFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmTierUpFunction(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    if (*v8_flags.p()).wasm_generate_compilation_hints.to_bool()
        || (*v8_flags.p()).trace_wasm_generate_compilation_hints.to_bool()
    {
        // These flags expect functions to remain compiled with Liftoff.
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    if args.length() != 1 || !WasmExportedFunction::IsWasmExportedFunction(args.op_index(0)) {
        return CrashUnlessFuzzing(isolate);
    }
    let exp_fun = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmExportedFunction>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    let func_data = SharedFunctionInfo::wasm_exported_function_data(
        JSFunction::shared(exp_fun.op_arrow() as *const JSFunction).op_arrow(),
    );
    let trusted_data = WasmExportedFunctionData::instance_data(func_data.op_arrow());
    let func_index = WasmExportedFunctionData::function_index(func_data.op_arrow());
    let native_module = WasmTrustedInstanceData::native_module(trusted_data.op_arrow());
    let module = NativeModule::module(native_module);
    if (func_index as u32) < (*module).num_imported_functions
        || func_index as u32 as usize >= vector_WasmFunction::size(&raw const (*module).functions)
    {
        return CrashUnlessFuzzing(isolate);
    }
    TierUpNowForTesting(isolate, trusted_data, func_index);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_WasmTriggerTierUpForTesting(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_WasmTriggerTierUpForTesting(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmTriggerTierUpForTesting(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    if (*v8_flags.p()).wasm_generate_compilation_hints.to_bool()
        || (*v8_flags.p()).trace_wasm_generate_compilation_hints.to_bool()
    {
        // These flags expect functions to remain compiled with Liftoff.
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    if args.length() != 1 || !WasmExportedFunction::IsWasmExportedFunction(args.op_index(0)) {
        return CrashUnlessFuzzing(isolate);
    }
    let exp_fun = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmExportedFunction>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    let func_data = SharedFunctionInfo::wasm_exported_function_data(
        JSFunction::shared(exp_fun.op_arrow() as *const JSFunction).op_arrow(),
    );
    let trusted_data = WasmExportedFunctionData::instance_data(func_data.op_arrow());
    let func_index = WasmExportedFunctionData::function_index(func_data.op_arrow());
    let native_module = WasmTrustedInstanceData::native_module(trusted_data.op_arrow());
    let module = NativeModule::module(native_module);
    if (func_index as u32) < (*module).num_imported_functions
        || func_index as u32 as usize >= vector_WasmFunction::size(&raw const (*module).functions)
    {
        return CrashUnlessFuzzing(isolate);
    }
    TriggerTierUp(isolate, trusted_data, func_index);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn CreateWasmObject(
    isolate: *mut Isolate,
    module_bytes: base_Vector_d161b<u8>,
    is_struct: bool,
) -> Tagged_Object {
    if module_bytes.size() > (*v8_flags.p()).wasm_max_module_size.to_usize() {
        return CrashUnlessFuzzing(isolate);
    }
    // Create and compile the wasm module.
    rt::local!(thrower, ErrorThrower);
    ErrorThrower::ctor(thrower, isolate, c"CreateWasmObject".as_ptr());
    let _thrower = rt::guard(thrower);
    rt::local!(bytes, UniqueArray<u8, *const u8>);
    {
        rt::temp!(t_1, UniqueArray<u8, *mut u8>);
        base_UniqueCopyOf_T_189_36b79::<u8>(t_1.p(), module_bytes);
        UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(bytes, t_1.live());
    }
    let _bytes = rt::guard(bytes);
    let engine = GetWasmEngine();
    let maybe_module_object: MaybeDirectHandle<crate::src::wasm::wasm_objects::WasmModuleObject> = {
        rt::temp!(t_2, CompileTimeImports);
        rt::temp!(t_3, UniqueArray<u8, *const u8>);
        WasmEngine::SyncCompile(
            engine,
            isolate,
            WasmEnabledFeatures::new(),
            {
                CompileTimeImports::ctor(t_2.p());
                t_2.live()
            },
            thrower,
            {
                UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(t_3.p(), bytes);
                t_3.live()
            },
            basic_string_view::<i8, char_traits_i8>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
    };
    rt::check!(!ErrorThrower::error(thrower), V8_Fatal, c"!thrower.error()");
    let mut module_object = DirectHandle::<crate::src::wasm::wasm_objects::WasmModuleObject>::new();
    if !maybe_module_object.internal_ToHandle_T_const_282_87837(&raw mut module_object) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    // Instantiate the module.
    let maybe_instance = WasmEngine::SyncInstantiate(
        engine,
        isolate,
        thrower,
        module_object,
        MaybeDirectHandle::<JSReceiver>::new_T_263::<JSReceiver>(Handle::<JSReceiver>::null()),
        MaybeDirectHandle::<Map>::new(),
    );
    rt::check!(!ErrorThrower::error(thrower), V8_Fatal, c"!thrower.error()");
    let mut instance = DirectHandle::<WasmInstanceObject>::new();
    if !maybe_instance.internal_ToHandle_T_const_282_87837(&raw mut instance) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let mut native_module = crate::src::wasm::wasm_objects::WasmModuleObject::native_module(
        module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    );
    let _native_module = rt::guard(&raw mut native_module);
    let module = NativeModule::module(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
    rt::local!(value, WasmValue);
    WasmValue::ctor_isize(value, 0x7AADF00DBAADF00D);
    let type_index = ModuleTypeIndex { base: TypeIndex { index: 0 } };
    let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
            WasmTrustedInstanceData::managed_object_maps(
                WasmInstanceObject::trusted_data(
                    instance.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
                .op_arrow(),
            )
            .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            type_index.base.index,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    if is_struct {
        let struct_type = WasmModule::struct_type(module, type_index);
        let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(StructTypeBase::field_count(struct_type as *const StructTypeBase), 1);
        rt::check!(_cmp, V8_Fatal, c"struct_type->field_count() == 1");
        let _cmp = CmpEQImpl_ValueType_ref_fe50(StructType::field(struct_type, 0), kWasmI64);
        rt::check!(_cmp, V8_Fatal, c"struct_type->field(0) == wasm::kWasmI64");
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewWasmStruct(
                Isolate::factory(isolate),
                struct_type,
                value,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(map, isolate),
            )
            .internal_op_deref_const_6bcd5()
            .base
            .base,
        )
    } else {
        let _cmp = CmpEQImpl_ValueType_ref_fe50((*WasmModule::array_type(module, type_index)).element_type(), kWasmI64);
        rt::check!(_cmp, V8_Fatal, c"module->array_type(type_index)->element_type() == wasm::kWasmI64");
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewWasmArray(
                Isolate::factory(isolate),
                kWasmI64.to_ValueType(),
                1,
                *value,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(map, isolate),
                allocation_type::kYoung,
                SKIP_WRITE_BARRIER,
            )
            .internal_op_deref_const_6bcd5()
            .base
            .base,
        )
    }
}

/// In jitless mode we don't support creation of real wasm objects (they require
/// a NativeModule and instantiating that is not supported in jitless), so this
/// function creates a frozen JS object that should behave the same as a wasm
/// object within JS.
pub unsafe fn CreateDummyWasmLookAlikeForFuzzing(isolate: *mut Isolate) -> Tagged_Object {
    let obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(Isolate::factory(
        isolate,
    )));
    rt::check!(
        IsJSReceiver_Tagged_HeapObject(obj.internal_op_deref_const_6bcd5().base),
        V8_Fatal,
        c"IsJSReceiver(*obj)"
    );
    if JSReceiver::SetIntegrityLevel(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<JSObject, JSReceiver>(obj, SourceLocation::CurrentIfDebug()),
        FROZEN,
        kThrowOnError,
    )
    .v8_IsEmpty_const_ccf13()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(obj.internal_op_deref_const_6bcd5().base.base)
}

/// Creates a new wasm struct with one i64 (value 0x7AADF00DBAADF00D).
pub unsafe fn Runtime_WasmStruct(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Creates a new wasm struct with one i64 (value 0x7AADF00DBAADF00D).
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_WasmStruct(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmStruct(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if (*v8_flags.p()).jitless.to_bool() && !FlagValues::wasm_jitless.to_bool() {
        return CreateDummyWasmLookAlikeForFuzzing(isolate);
    }
    // Recreate with:
    // d8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');
    // let builder = new WasmModuleBuilder();
    // let struct = builder.addStruct([makeField(kWasmI64, false)]);
    // builder.instantiate();
    CreateWasmObject(
        isolate,
        base_VectorOf_T_256_28c37::<u8, 17>(__RT_impl_Runtime_WasmStruct_wasm_module_bytes.p()),
        true,
    )
}

/// Recreate with:
/// d8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');
/// let builder = new WasmModuleBuilder();
/// let struct = builder.addStruct([makeField(kWasmI64, false)]);
/// builder.instantiate();
pub static __RT_impl_Runtime_WasmStruct_wasm_module_bytes: rt::Const<[u8; 17]> =
    rt::Const::new([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 7, 1, 0x50, 0, 0x5f, 1, 0x7e, 0]);

/// Creates a new wasm array of type i64 with one element (0x7AADF00DBAADF00D).
pub unsafe fn Runtime_WasmArray(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Creates a new wasm array of type i64 with one element (0x7AADF00DBAADF00D).
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_WasmArray(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmArray(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if (*v8_flags.p()).jitless.to_bool() && !FlagValues::wasm_jitless.to_bool() {
        return CreateDummyWasmLookAlikeForFuzzing(isolate);
    }
    // Recreate with:
    // d8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');
    // let builder = new WasmModuleBuilder();
    // let array = builder.addArray(kWasmI64, false);
    // builder.instantiate();
    CreateWasmObject(
        isolate,
        base_VectorOf_T_256_28c37::<u8, 16>(__RT_impl_Runtime_WasmArray_wasm_module_bytes.p()),
        false,
    )
}

/// Recreate with:
/// d8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');
/// let builder = new WasmModuleBuilder();
/// let array = builder.addArray(kWasmI64, false);
/// builder.instantiate();
pub static __RT_impl_Runtime_WasmArray_wasm_module_bytes: rt::Const<[u8; 16]> =
    rt::Const::new([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 6, 1, 0x50, 0, 0x5e, 0x7e, 0]);

pub unsafe fn Runtime_WasmEnterDebugging(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_WasmEnterDebugging(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmEnterDebugging(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    WasmEngine::EnterDebuggingForIsolate(GetWasmEngine(), isolate);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_WasmLeaveDebugging(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_WasmLeaveDebugging(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmLeaveDebugging(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    WasmEngine::LeaveDebuggingForIsolate(GetWasmEngine(), isolate);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_IsWasmDebugFunction(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_IsWasmDebugFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsWasmDebugFunction(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 || !WasmExportedFunction::IsWasmExportedFunction(args.op_index(0)) {
        return CrashUnlessFuzzing(isolate);
    }
    let exp_fun = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmExportedFunction>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    let data = SharedFunctionInfo::wasm_exported_function_data(
        JSFunction::shared(exp_fun.op_arrow() as *const JSFunction).op_arrow(),
    );
    let native_module =
        WasmTrustedInstanceData::native_module(WasmExportedFunctionData::instance_data(data.op_arrow()).op_arrow());
    let module = NativeModule::module(native_module);
    let func_index = WasmExportedFunctionData::function_index(data.op_arrow()) as u32;
    if func_index < (*module).num_imported_functions
        || func_index as usize >= vector_WasmFunction::size(&raw const (*module).functions)
    {
        return CrashUnlessFuzzing(isolate);
    }
    rt::local!(code_ref_scope, WasmCodeRefScope);
    WasmCodeRefScope::ctor(code_ref_scope);
    let _code_ref_scope = rt::guard(code_ref_scope);
    let code = NativeModule::GetCode(native_module, func_index);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(
            Isolate::heap(isolate),
            !code.is_null() && WasmCode::is_liftoff(code) && WasmCode::for_debugging(code) != 0,
        )
        .base
        .base,
    )
}

pub unsafe fn Runtime_IsLiftoffFunction(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_IsLiftoffFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsLiftoffFunction(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 || !WasmExportedFunction::IsWasmExportedFunction(args.op_index(0)) {
        return CrashUnlessFuzzing(isolate);
    }
    let exp_fun = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmExportedFunction>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    let data = SharedFunctionInfo::wasm_exported_function_data(
        JSFunction::shared(exp_fun.op_arrow() as *const JSFunction).op_arrow(),
    );
    let native_module =
        WasmTrustedInstanceData::native_module(WasmExportedFunctionData::instance_data(data.op_arrow()).op_arrow());
    let module = NativeModule::module(native_module);
    let func_index = WasmExportedFunctionData::function_index(data.op_arrow()) as u32;
    if func_index < (*module).num_imported_functions
        || func_index as usize >= vector_WasmFunction::size(&raw const (*module).functions)
    {
        return CrashUnlessFuzzing(isolate);
    }
    rt::local!(code_ref_scope, WasmCodeRefScope);
    WasmCodeRefScope::ctor(code_ref_scope);
    let _code_ref_scope = rt::guard(code_ref_scope);
    let code = NativeModule::GetCode(native_module, func_index);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), !code.is_null() && WasmCode::is_liftoff(code)).base.base,
    )
}

pub unsafe fn Runtime_IsTurboFanFunction(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_IsTurboFanFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsTurboFanFunction(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 || !WasmExportedFunction::IsWasmExportedFunction(args.op_index(0)) {
        return CrashUnlessFuzzing(isolate);
    }
    let exp_fun = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmExportedFunction>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    let data = SharedFunctionInfo::wasm_exported_function_data(
        JSFunction::shared(exp_fun.op_arrow() as *const JSFunction).op_arrow(),
    );
    let native_module =
        WasmTrustedInstanceData::native_module(WasmExportedFunctionData::instance_data(data.op_arrow()).op_arrow());
    let module = NativeModule::module(native_module);
    let func_index = WasmExportedFunctionData::function_index(data.op_arrow()) as u32;
    if func_index < (*module).num_imported_functions
        || func_index as usize >= vector_WasmFunction::size(&raw const (*module).functions)
    {
        return CrashUnlessFuzzing(isolate);
    }
    rt::local!(code_ref_scope, WasmCodeRefScope);
    WasmCodeRefScope::ctor(code_ref_scope);
    let _code_ref_scope = rt::guard(code_ref_scope);
    let code = NativeModule::GetCode(native_module, func_index);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), !code.is_null() && WasmCode::is_turbofan(code)).base.base,
    )
}

pub unsafe fn Runtime_IsUncompiledWasmFunction(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_IsUncompiledWasmFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsUncompiledWasmFunction(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 || !WasmExportedFunction::IsWasmExportedFunction(args.op_index(0)) {
        return CrashUnlessFuzzing(isolate);
    }
    let exp_fun = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmExportedFunction>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    let data = SharedFunctionInfo::wasm_exported_function_data(
        JSFunction::shared(exp_fun.op_arrow() as *const JSFunction).op_arrow(),
    );
    let native_module =
        WasmTrustedInstanceData::native_module(WasmExportedFunctionData::instance_data(data.op_arrow()).op_arrow());
    let module = NativeModule::module(native_module);
    let func_index = WasmExportedFunctionData::function_index(data.op_arrow()) as u32;
    if func_index < (*module).num_imported_functions
        || func_index as usize >= vector_WasmFunction::size(&raw const (*module).functions)
    {
        return CrashUnlessFuzzing(isolate);
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), !NativeModule::HasCode(native_module, func_index)).base.base,
    )
}

pub unsafe fn Runtime_FreezeWasmLazyCompilation(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_FreezeWasmLazyCompilation(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FreezeWasmLazyCompilation(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // This isn't exposed to fuzzers so doesn't need to handle invalid arguments.
    let instance_object = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmInstanceObject>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    NativeModule::set_lazy_compile_frozen(
        CppGCManaged_Ptr::<NativeModule>::op_arrow(
            &mut rt::scoped(crate::src::wasm::wasm_objects::WasmModuleObject::native_module(
                WasmInstanceObject::module_object(instance_object.op_arrow()).op_arrow(),
            ))
            .0,
        ),
        true,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_FlushLiftoffCode(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_FlushLiftoffCode(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FlushLiftoffCode(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    if !(*v8_flags.p()).flush_liftoff_code.to_bool() {
        return CrashUnlessFuzzing(isolate);
    }
    WasmEngine::FlushLiftoffCode(GetWasmEngine());
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_WasmTriggerCodeGC(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_WasmTriggerCodeGC(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmTriggerCodeGC(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    WasmEngine::TriggerCodeGCForTesting(GetWasmEngine());
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_EstimateCurrentMemoryConsumption(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_EstimateCurrentMemoryConsumption(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_EstimateCurrentMemoryConsumption(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _shs = rt::scoped(HandleScope::new(isolate));
    let result = WasmEngine::EstimateCurrentMemoryConsumption(GetWasmEngine());
    FactoryBase::<Factory>::NewNumberFromSize_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, result)
        .internal_op_deref_const_8c205()
        .base
}

pub unsafe fn Runtime_WasmCompiledExportWrappersCount(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_WasmCompiledExportWrappersCount(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmCompiledExportWrappersCount(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let count = __atomic_base_i32_0::__Cr_load_memory_order_const_a0a8f(
        &raw const (*StatsCounter::GetInternalPointer(Counters::wasm_compiled_export_wrapper(Isolate::counters(
            isolate,
        ))))
        .base
        .base,
        memory_order_seq_cst,
    );
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(count).base)
}

pub unsafe fn Runtime_WasmDeoptsExecutedCount(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_WasmDeoptsExecutedCount(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmDeoptsExecutedCount(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let count = WasmEngine::GetDeoptsExecutedCount(GetWasmEngine());
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(count).base)
}

pub unsafe fn Runtime_WasmDeoptsExecutedForFunction(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_WasmDeoptsExecutedForFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmDeoptsExecutedForFunction(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    if args.length() != 1 || !WasmExportedFunction::IsWasmExportedFunction(args.op_index(0)) {
        return CrashUnlessFuzzing(isolate);
    }
    let exp_fun = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmExportedFunction>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    let func_data = SharedFunctionInfo::wasm_exported_function_data(
        JSFunction::shared(exp_fun.op_arrow() as *const JSFunction).op_arrow(),
    );
    let module = NativeModule::module(WasmTrustedInstanceData::native_module(
        WasmExportedFunctionData::instance_data(func_data.op_arrow()).op_arrow(),
    ));
    let func_index = WasmExportedFunctionData::function_index(func_data.op_arrow()) as u32;
    if func_index < (*module).num_imported_functions
        || func_index as usize >= vector_WasmFunction::size(&raw const (*module).functions)
    {
        return CrashUnlessFuzzing(isolate);
    }
    let feedback = &raw const (*(module as *mut WasmModule)).type_feedback;
    let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(feedback as *mut TypeFeedbackStorage)).mutex));
    let entry = unordered_map_u32_u32::__Cr_find_u32_ref_const_0d91d(
        &raw const (*feedback).deopt_count_for_function,
        &raw const func_index,
    );
    if __Cr_op_eq_T_T_7a4cb::<u32, u32>(
        entry,
        unordered_map_u32_u32::end_const(&raw const (*feedback).deopt_count_for_function),
    ) {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(0).base);
    }
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt((*entry.op_arrow()).second as i32).base)
}

pub unsafe fn Runtime_WasmSwitchToTheCentralStackCount(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_WasmSwitchToTheCentralStackCount(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmSwitchToTheCentralStackCount(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let count = Isolate::wasm_switch_to_the_central_stack_counter(isolate) as i32;
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(count).base)
}

pub unsafe fn Runtime_CheckIsOnCentralStack(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CheckIsOnCentralStack(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CheckIsOnCentralStack(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // This function verifies that itself, and therefore the JS function that
    // called it, is running on the central stack. This is used to check that wasm
    // switches to the central stack to run JS imports.
    rt::check!(Isolate::IsOnCentralStack(isolate), V8_Fatal, c"isolate->IsOnCentralStack()");
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

/// Takes a type index, creates a ValueType for (ref $index) and returns its
/// raw bit field. Useful for sandbox tests.
pub unsafe fn Runtime_BuildRefTypeBitfield(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Takes a type index, creates a ValueType for (ref $index) and returns its
    // raw bit field. Useful for sandbox tests.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_BuildRefTypeBitfield(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BuildRefTypeBitfield(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 2 || !IsSmi_Tagged_Object(args.op_index(0)) || !IsWasmInstanceObject(args.op_index(1)) {
        return CrashUnlessFuzzing(isolate);
    }
    // Allow fuzzers to generate invalid types, but avoid running into the
    // DCHECK in base::BitField::encode().
    let type_index = ModuleTypeIndex {
        base: TypeIndex {
            index: Cast_Smi_Object_Tagged(args.op_index(0), SourceLocation::CurrentIfDebug()).value() as u32
                & __RT_impl_Runtime_BuildRefTypeBitfield_kMask,
        },
    };
    let module = WasmTrustedInstanceData::module(
        WasmInstanceObject::trusted_data(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmInstanceObject>(
                args.op_index(1),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        )
        .op_arrow(),
    );
    // If we get an invalid type index, make up the additional data; the result
    // may still be useful for fuzzers for causing interesting confusion.
    let t: ValueType = if WasmModule::has_type(module, type_index) {
        ValueType::Ref(WasmModule::heap_type(module, type_index))
    } else {
        ValueType::Ref_ModuleTypeIndex(
            type_index,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            ref_type_kind::kStruct,
        )
    };
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(t.base.raw_bit_field() as i32).base)
}

/// Allow fuzzers to generate invalid types, but avoid running into the
/// DCHECK in base::BitField::encode().
pub const __RT_impl_Runtime_BuildRefTypeBitfield_kMask: u32 = (1 << ValueTypeBase::kNumIndexBits) - 1;

// The GenerateRandomWasmModule function is only implemented in non-official
// builds (to save binary size). Hence also skip the runtime function in
// official builds.

pub unsafe fn Runtime_WasmGenerateRandomModule(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // The GenerateRandomWasmModule function is only implemented in non-official
    // builds (to save binary size). Hence also skip the runtime function in
    // official builds.

    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_WasmGenerateRandomModule(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WasmGenerateRandomModule(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    if (*v8_flags.p()).jitless.to_bool() {
        return CrashUnlessFuzzing(isolate);
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(temporary_zone, Zone);
    Zone::ctor(temporary_zone, Isolate::allocator(isolate), c"WasmGenerateRandomModule".as_ptr());
    let _temporary_zone = rt::guard(temporary_zone);
    let kMaxInputBytes: usize = 512;
    let mut input_bytes = ZoneVector::<u8>::new(temporary_zone);
    let add_input_bytes = __RT_impl_Runtime_WasmGenerateRandomModule_Lambda { input_bytes: &raw mut input_bytes };
    if args.length() == 0 {
        // If we are called without any arguments, use the RNG from the isolate to
        // generate between 1 and kMaxInputBytes random bytes.
        let num_bytes: i32 = 1i32.wrapping_add(RandomNumberGenerator::NextInt_i32(
            Isolate::random_number_generator(isolate),
            kMaxInputBytes as i32,
        ));
        ZoneVector::<u8>::internal_resize_usize_c794b(&raw mut input_bytes, num_bytes as usize);
        RandomNumberGenerator::NextBytes(
            Isolate::random_number_generator(isolate),
            ZoneVector::<u8>::data(&raw mut input_bytes) as *mut rt::c_void,
            num_bytes as usize,
        );
    } else {
        for i in 0..args.length() {
            if IsJSTypedArray(args.op_index(i)) {
                let typed_array = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSTypedArray>(
                    args.op_index(i),
                    SourceLocation::CurrentIfDebug(),
                );
                __RT_impl_Runtime_WasmGenerateRandomModule_Lambda::call(
                    &raw const add_input_bytes,
                    JSTypedArray::DataPtr(typed_array.op_arrow()),
                    JSTypedArray::GetByteLength(typed_array.op_arrow()),
                );
            } else if IsJSArrayBuffer(args.op_index(i)) {
                let array_buffer = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSArrayBuffer>(
                    args.op_index(i),
                    SourceLocation::CurrentIfDebug(),
                );
                __RT_impl_Runtime_WasmGenerateRandomModule_Lambda::call(
                    &raw const add_input_bytes,
                    JSArrayBuffer::backing_store(array_buffer.op_arrow()),
                    JSArrayBuffer::GetByteLength(array_buffer.op_arrow()),
                );
            } else if IsSmi_Tagged_Object(args.op_index(i)) {
                let mut smi_value = Cast_Smi_Object_Tagged(args.op_index(i), SourceLocation::CurrentIfDebug()).value();
                __RT_impl_Runtime_WasmGenerateRandomModule_Lambda::call(
                    &raw const add_input_bytes,
                    &raw mut smi_value as *mut rt::c_void,
                    kIntSize as usize,
                );
            } else if IsHeapNumber(args.op_index(i)) {
                let mut value = HeapNumber::value(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                        args.op_index(i),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                );
                __RT_impl_Runtime_WasmGenerateRandomModule_Lambda::call(
                    &raw const add_input_bytes,
                    &raw mut value as *mut rt::c_void,
                    kDoubleSize as usize,
                );
            } else {
                // TODO(14637): Extract bytes from more types.
            }
        }
    }
    // Avoid generating SIMD if the CPU does not support it, or it's disabled via
    // flags. Otherwise, do not limit the generated expressions and types.
    let kAllOptions =
        WasmModuleGenerationOptions { base: EnumSet::<u32, i32> { bits_: 3, _of: std::marker::PhantomData } };
    let kNoSimdOptions =
        WasmModuleGenerationOptions { base: EnumSet::<u32, i32> { bits_: 2, _of: std::marker::PhantomData } };
    let options: WasmModuleGenerationOptions = if CheckHardwareSupportsSimd() { kAllOptions } else { kNoSimdOptions };
    let module_bytes = GenerateRandomWasmModule(
        temporary_zone,
        options,
        base_VectorOf_T_256_de741::<u8>(&raw mut input_bytes).to_Vector_const_u8_u8(),
        std::ptr::null_mut::<vector_ExportData>(),
        std::ptr::null_mut::<vector_ExportData>(),
    )
    .to_Vector_const_u8_u8();
    // Fuzzers can set `--wasm-max-module-size` to small values and then call
    // %WasmGenerateRandomModule() (see https://crbug.com/382816108).
    if module_bytes.size() > (*v8_flags.p()).wasm_max_module_size.to_usize() {
        return CrashUnlessFuzzing(isolate);
    }
    rt::local!(thrower, ErrorThrower);
    ErrorThrower::ctor(thrower, isolate, c"WasmGenerateRandomModule".as_ptr());
    let _thrower = rt::guard(thrower);
    let maybe_module_object: MaybeDirectHandle<crate::src::wasm::wasm_objects::WasmModuleObject> = {
        rt::temp!(t_1, CompileTimeImports);
        rt::temp!(t_3, UniqueArray<u8, *mut u8>);
        rt::temp!(t_2, UniqueArray<u8, *const u8>);
        WasmEngine::SyncCompile(
            GetWasmEngine(),
            isolate,
            WasmEnabledFeatures::FromFlags(),
            {
                CompileTimeImports::ctor(t_1.p());
                t_1.live()
            },
            thrower,
            {
                UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(t_2.p(), {
                    base_UniqueCopyOf_T_189_36b79::<u8>(t_3.p(), module_bytes);
                    t_3.live()
                });
                t_2.live()
            },
            basic_string_view::<i8, char_traits_i8>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
    };
    if ErrorThrower::error(thrower) {
        V8_Fatal(
            c"wasm::GenerateRandomWasmModule produced a module which did not compile: %s".as_ptr(),
            rt::va!(ErrorThrower::error_msg(thrower)),
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        maybe_module_object.ToHandleChecked().internal_op_deref_const_6bcd5().base.base,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_WasmGenerateRandomModule_Lambda {
    pub input_bytes: *mut ZoneVector<u8>,
}

impl __RT_impl_Runtime_WasmGenerateRandomModule_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, bytes: *mut rt::c_void, max_bytes: usize) {
        let num_bytes: usize = 512usize.wrapping_sub(ZoneVector::<u8>::size((*this).input_bytes)).min(max_bytes);
        ZoneVector::<u8>::internal_resize_usize_c794b(
            (*this).input_bytes,
            ZoneVector::<u8>::size((*this).input_bytes).wrapping_add(num_bytes),
        );
        rt::memcpy(
            ZoneVector::<u8>::end((*this).input_bytes).offset((num_bytes as isize).wrapping_neg()) as *mut rt::c_void,
            bytes,
            num_bytes,
        );
    }
}
