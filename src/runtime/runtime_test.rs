// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-test.cc

use crate::builtin_definitions::builtin;
use crate::imports::{fflush, fileno, stderr, stdout};
use crate::include::v8_callbacks::{ModifyCodeGenerationFromStringsResult, kNoGCCallbackFlags};
use crate::include::v8_context::Context;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo_Value, ReturnValue_Value};
use crate::include::v8_internal::{
    ExternalPointerTag, ManagedTypeId, kFirstExternalPointerTag, kLastExternalPointerTag, managed_type_id,
};
use crate::include::v8_isolate::isolate_priority;
use crate::include::v8_local_handle::{
    LocalVector_Value, Local_Context, Local_Data, Local_Function, Local_FunctionTemplate, Local_Object,
    Local_ObjectTemplate, Local_Signature, Local_String_, Local_Value, MaybeLocal_Function, MaybeLocal_Object,
    MaybeLocal_String_, MaybeLocal_Value,
};
use crate::include::v8_maybe::{Just_i32, Maybe_i32, Nothing_i32};
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_primitive::String__Utf8Value;
use crate::include::v8_sandbox::{CppHeapPointerTag, cpp_heap_pointer_tag};
use crate::include::v8_script::{ScriptCompiler, ScriptCompiler_CompilationDetails};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__math::traits::{isnan, isnan_f64};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::{make_shared_CodeCacheForTesting_0, shared_ptr_CodeCacheForTesting};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__ostream::basic_ostream::{flush_i8_char_traits_i8, op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::iomanip::__Cr_setprecision_i32_62ece;
use crate::lib::ios::{dec, hex, ios_base};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::api::api::Utils;
use crate::src::base::abort_mode::ControlledCrashesAreHarmless;
use crate::src::base::bounds::IsInRange_i32_i32;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::bit_cast_f64_usize;
use crate::src::base::numbers::double::uint64_to_double;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::{
    AllowAllocation, InitializedFlag, PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck, SafeHeapObjectSize,
};
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::vector::{VectorOf_vector_u16_ref, VectorOf_vector_u8_ref, Vector_const_i8, Vector_const_u8};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::bailout_reason::{AbortReason, GetAbortReason, bailout_reason};
use crate::src::codegen::compiler::{Compiler, IsMaglevEnabled, IsMaglevOsrEnabled};
use crate::src::codegen::pending_optimization_table::ManualOptimizationTable;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationHint, ConcurrencyMode, DeoptimizeKind, NOT_NATIVES_CODE, OLD_SPACE, ShouldThrow, allocation_type,
    blocking_behavior, concurrency_mode, garbage_collection_reason, kAcquireLoad, kDontThrow, kHoleNanInt64,
    kHoleNanLower32, kHoleNanUpper32, kSystemPointerSize, kTaggedSize, kThrowOnError, kUndefinedNanInt64,
    new_js_object_type, repl_mode,
};
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::base::flags::Flags;
use crate::src::copies::base::iterator::Reversed_vector_Tagged_SharedFunctionInfo;
use crate::src::copies::base::lazy_instance::LeakyObject_NoopListener;
use crate::src::copies::base::logging::CmpNEImpl_3cd4;
use crate::src::copies::base::macros::bit_cast_f32_u32;
use crate::src::copies::lib::__iterator::reverse_iterator::{op_ne_3708, reverse_iterator_a57e};
use crate::src::copies::lib::__memory::unique_ptr::{unique_ptr_CachedData, unique_ptr_ostream};
use crate::src::copies::lib::__optional::comparison::{op_eq_CodeKind_CodeKind_0, op_ne_CodeKind_CodeKind_0};
use crate::src::copies::lib::__optional::optional::{
    __Cr_optional_function_fn_d5052, optional_CodeKind, optional_Flags_Flag_u32,
};
use crate::src::copies::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_Tagged_SharedFunctionInfo, vector_u8};
use crate::src::copies::lib::iomanip::op_shl_i8_char_traits_i8;
use crate::src::debug::debug_evaluate::DebugEvaluate;
use crate::src::debug::debug_interface::evaluate_global_mode;
use crate::src::deoptimizer::deoptimize_reason::lazy_deoptimize_reason;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::diagnostics::code_tracer::CodeTracer_Scope;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{
    JavaScriptFrame, JavaScriptFrame_vtable, JavaScriptStackFrameIterator, MaglevFrame, StackFrame, UnoptimizedJSFrame,
    UnoptimizedJSFrame_vtable,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::protectors::Protectors;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::tiering_manager::{TieringManager, TraceManualRecompile};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_AbstractCode, DirectHandle_BytecodeArray, DirectHandle_Code, DirectHandle_Context,
    DirectHandle_CppGCManaged_CodeCacheForTesting, DirectHandle_FixedArray, DirectHandle_HeapObject,
    DirectHandle_JSAny, DirectHandle_JSArrayBuffer, DirectHandle_JSFunction, DirectHandle_JSObject,
    DirectHandle_JSReceiver, DirectHandle_JSRegExp, DirectHandle_JSWeakCollection, DirectHandle_Name,
    DirectHandle_Number, DirectHandle_Object, DirectHandle_SharedFunctionInfo, DirectHandle_String_,
    DirectHandle_TrustedByteArray, DirectHandle_TrustedFixedArray, HandleScope, Handle_BytecodeArray,
    Handle_JSArrayBuffer, Handle_JSObject, Handle_Object, direct_handle_JSFunction,
    direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140, handle_Object,
    handle_SharedFunctionInfo,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_Object, MaybeDirectHandle_Script, MaybeDirectHandle_SharedFunctionInfo,
};
use crate::src::heap::allocation_observer::PauseAllocationObserversScope;
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::{AlwaysAllocateScopeForTesting, Heap};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::large_spaces::LargeObjectSpace;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::new_spaces::{PagedNewSpace, PagedSpaceForNewSpace, SemiSpaceNewSpace};
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::ic::stub_cache::StubCache;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::bytecode;
use crate::src::logging::code_events::{LogEventListener, LogEventListener_CodeTag, Logger};
use crate::src::maglev::maglev::Maglev;
use crate::src::maglev::maglev_concurrent_dispatcher::MaglevConcurrentDispatcher;
use crate::src::numbers::conversions::NumberToUint32;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bigint::BigIntBase;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_6751, Cast_Boolean_Object_Tagged, Cast_EphemeronHashTable_Object_Tagged, Cast_HeapObject_Object_Tagged,
    Cast_JSArrayBuffer_Object_Handle, Cast_JSArray_Object_Handle, Cast_JSArray_Object_Tagged,
    Cast_JSFunction_Object_DirectHandle, Cast_JSFunction_Object_Handle, Cast_JSObject_Object_Tagged,
    Cast_JSRegExp_Object_Tagged, Cast_Smi_Object_Tagged, Cast_String__HeapObject_DirectHandle,
    Cast_String__HeapObject_Tagged, Cast_String__Object_DirectHandle, Cast_String__Object_Tagged,
    Cast_ThinString_String__Tagged, TrustedCast_IrRegExpData_RegExpData_Tagged, TryCast_Smi_Object_Tagged,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind};
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_bb52};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBase_TrustedByteArray_4388;
use crate::src::objects::hash_table::HashTableBase;
use crate::src::objects::heap_object::{
    HeapObject, IsConsString, IsCppGCManagedBase, IsInternalizedString_Tagged_HeapObject, IsJSArray, IsJSArrayBuffer,
    IsJSFunction, IsJSFunction_Tagged_HeapObject, IsJSObject, IsJSRegExp, IsJSWeakCollection, IsMap_Tagged_HeapObject,
    IsSlicedString_Tagged_HeapObject, IsString, IsString_Tagged_HeapObject, IsThinString_Tagged_HeapObject,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_collection::JSWeakCollection;
use crate::src::objects::js_function::{JSFunction, budget_modification};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_regexp::{IrRegExpData, JSRegExp, RegExpData, reg_exp_data_type};
use crate::src::objects::managed::{CppGCManaged_CodeCacheForTesting, CppGCManaged_CodeCacheForTesting_Ptr};
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::object_predicates::{IsHeapObject, IsNumber, IsObject_1_usize, IsSmi_Tagged_Object};
use crate::src::objects::objects::{Brief, ShortPrint__IO_FILE_ptr, UPDATE_WRITE_BARRIER, op_shl};
use crate::src::objects::oddball::{Boolean, IsBoolean};
use crate::src::objects::oddball_predicates::{IsTrue, IsUndefined};
use crate::src::objects::property_details::NONE;
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, StringCharacterStream, String_, String__FlatContent, ThinString};
use crate::src::objects::tagged::{
    Tagged_BytecodeArray, Tagged_Code, Tagged_InstructionStream, Tagged_JSFunction, Tagged_MaybeObject, Tagged_Object,
    Tagged_SharedFunctionInfo, Tagged_Smi, Tagged_a326,
};
use crate::src::objects::tagged_impl::ShortPrint_1_usize__IO_FILE_ptr;
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::regexp::regexp::RegExp;
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};
use crate::src::runtime::runtime::{
    DebugPrintValueType, debug_print_value_type, g_num_isolates_for_testing, optimization_status,
};
use crate::src::sandbox::bytecode_verifier::BytecodeVerifier;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::snapshot::code_serializer::{AlignedCachedData, CodeSerializer, GuardedCodeCacheForTesting};
use crate::src::snapshot::snapshot::Snapshot;
use crate::src::utils::ostreams::{OFStream, StderrStream, StdoutStream};
use crate::src::utils::utils::{BytecodeOffset, PrintF, PrintF__IO_FILE_ptr};
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::zone::zone::Zone;

pub unsafe fn CheckMarkedForManualOptimization(isolate: *mut Isolate, function: Tagged_JSFunction) -> bool {
    if !ManualOptimizationTable::IsMarkedForManualOptimization(isolate, function) {
        PrintF(c"Error: Function ".as_ptr(), rt::va!());
        ShortPrint_1_usize__IO_FILE_ptr(function.base.base, *stdout.p());
        PrintF(c" should be prepared for optimization with %%PrepareFunctionForOptimization before  %%OptimizeFunctionOnNextCall / %%OptimizeMaglevOnNextCall".as_ptr(), rt::va!());
        return false;
    }
    true
}

pub unsafe fn Runtime_ClearMegamorphicStubCache(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ClearMegamorphicStubCache(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ClearMegamorphicStubCache(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    StubCache::Clear(Isolate::load_stub_cache(isolate));
    StubCache::Clear(Isolate::store_stub_cache(isolate));
    StubCache::Clear(Isolate::define_own_stub_cache(isolate));
    StubCache::Clear(Isolate::has_stub_cache(isolate));
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_ConstructDouble(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ConstructDouble(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ConstructDouble(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let hi = NumberToUint32(RuntimeArguments::op_index(&raw const args, 0));
    let lo = NumberToUint32(RuntimeArguments::op_index(&raw const args, 1));
    let result: usize = ((hi as usize) << 32) | lo as usize;
    FactoryBase_Factory::NewNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, uint64_to_double(result))
        .op_deref()
        .base
}

pub unsafe fn Runtime_StringIsFlat(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringIsFlat(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringIsFlat(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let s = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), String_::IsFlat(s.op_arrow().op_arrow().op_arrow())).base.base,
    )
}

pub unsafe fn Runtime_StringIsOneByteRepresentation(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringIsOneByteRepresentation(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringIsOneByteRepresentation(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsString(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsString(args[0])".as_ptr()));
        }
    }
    let s = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), String_::IsOneByteRepresentation(s.op_arrow().op_arrow().op_arrow()))
            .base
            .base,
    )
}

pub unsafe fn Runtime_ConstructConsString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ConstructConsString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ConstructConsString(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 2 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 2".as_ptr()));
        }
    }
    if !IsString(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsString(args[0])".as_ptr()));
        }
    }
    if !IsString(RuntimeArguments::op_index(&raw const args, 1)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsString(args[1])".as_ptr()));
        }
    }
    let left = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let right = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 1));
    if String_::length(left.op_arrow().op_arrow().op_arrow())
        .wrapping_add(String_::length(right.op_arrow().op_arrow().op_arrow()))
        < ConsString::kMinLength
    {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(
                c"Check failed: %s.".as_ptr(),
                rt::va!(c"left->length() + right->length() >= ConsString::kMinLength".as_ptr()),
            );
        }
    }
    if String_::length(left.op_arrow().op_arrow().op_arrow())
        .wrapping_add(String_::length(right.op_arrow().op_arrow().op_arrow()))
        > String_::kMaxLength
    {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(
                c"Check failed: %s.".as_ptr(),
                rt::va!(c"left->length() + right->length() <= String::kMaxLength".as_ptr()),
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::NewConsString_DirectHandle(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            left,
            right,
            allocation_type::kYoung,
        )
        .ToHandleChecked()
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_ConstructSlicedString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ConstructSlicedString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ConstructSlicedString(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 2 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 2".as_ptr()));
        }
    }
    if !IsString(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsString(args[0])".as_ptr()));
        }
    }
    if !IsSmi_Tagged_Object(RuntimeArguments::op_index(&raw const args, 1)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsSmi(args[1])".as_ptr()));
        }
    }
    let string = RuntimeArguments::at_String_(&raw const args, 0);
    let index = RuntimeArguments::smi_value_at(&raw const args, 1) as u32;
    if index >= String_::length(string.op_arrow().op_arrow()) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"index < string->length()".as_ptr()));
        }
    }
    let sliced_string = DirectHandle_String_::new_String_(Factory::NewSubString_String__Handle(
        Isolate::factory(isolate),
        string,
        index,
        String_::length(string.op_arrow().op_arrow()),
    ));
    if !IsSlicedString_Tagged_HeapObject(sliced_string.op_deref().base) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsSlicedString(*sliced_string)".as_ptr()));
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(sliced_string.op_deref().base.base)
}

pub unsafe fn Runtime_ConstructInternalizedString(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ConstructInternalizedString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ConstructInternalizedString(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsString(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsString(args[0])".as_ptr()));
        }
    }
    let string = RuntimeArguments::at_String_(&raw const args, 0);
    let internalized =
        DirectHandle_String_::new_String_(Factory::InternalizeString_String_(Isolate::factory(isolate), string));
    rt::check!(IsInternalizedString_Tagged_HeapObject(string.op_deref().base) || (IsThinString_Tagged_HeapObject(string.op_deref().base) && IsInternalizedString_Tagged_HeapObject(ThinString::actual(Cast_ThinString_String__Tagged(string.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow()).base)) || HeapLayout::InAnySharedSpace(string.op_deref().base) || Isolate::is_executing_api_interrupt(isolate), V8_Fatal, c"IsInternalizedString(*string) || (IsThinString(*string) && IsInternalizedString(Cast<ThinString>(*string)->actual())) || HeapLayout::InAnySharedSpace(*string) || isolate->is_executing_api_interrupt()");
    rt::check!(
        IsInternalizedString_Tagged_HeapObject(internalized.op_deref().base),
        V8_Fatal,
        c"IsInternalizedString(*internalized)"
    );
    Tagged_Object::new_TaggedImpl_1_usize(internalized.op_deref().base.base)
}

pub unsafe fn Runtime_ConstructThinString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ConstructThinString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ConstructThinString(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsString(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsString(args[0])".as_ptr()));
        }
    }
    let mut string = RuntimeArguments::at_String_(&raw const args, 0);
    if IsThinString_Tagged_HeapObject(string.op_deref().base) {
        return Tagged_Object::new_TaggedImpl_1_usize(string.op_deref().base.base);
    }
    if Isolate::is_executing_api_interrupt(isolate) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"!isolate->is_executing_api_interrupt()".as_ptr()));
        }
    }
    if !IsConsString(string.op_deref().base) {
        if String_::length(string.op_arrow().op_arrow()) < ConsString::kMinLength {
            if (*v8_flags.p()).fuzzing.to_bool() {
                return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
            } else {
                V8_Fatal(
                    c"Check failed: %s.".as_ptr(),
                    rt::va!(c"string->length() >= ConsString::kMinLength".as_ptr()),
                );
            }
        }
        string = FactoryBase_Factory::NewConsString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            DirectHandle_String_::new_String_(string),
            String_::length(string.op_arrow().op_arrow()) as i32,
            String_::IsOneByteRepresentation(string.op_arrow().op_arrow()),
            allocation_type::kOld,
        );
    }
    rt::check!(IsConsString(string.op_deref().base), V8_Fatal, c"IsConsString(*string)");
    let internalized =
        DirectHandle_String_::new_String_(Factory::InternalizeString_String_(Isolate::factory(isolate), string));
    let _cmp = CmpNEImpl_3cd4(internalized.op_deref(), string.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*internalized != *string");
    rt::check!(IsThinString_Tagged_HeapObject(string.op_deref().base), V8_Fatal, c"IsThinString(*string)");
    Tagged_Object::new_TaggedImpl_1_usize(string.op_deref().base.base)
}

pub unsafe fn Runtime_DeoptimizeFunction(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DeoptimizeFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DeoptimizeFunction(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    let function_object = RuntimeArguments::at_Object(&raw const args, 0);
    if !IsJSFunction(function_object.op_deref()) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSFunction(*function_object)".as_ptr()));
        }
    }
    let function = Cast_JSFunction_Object_Handle(function_object, SourceLocation::CurrentIfDebug());
    if JSFunction::IsTieringRequestedOrInProgress(function.op_arrow().op_arrow(), isolate) {
        if JSFunction::tiering_in_progress(function.op_arrow().op_arrow()) {
            // Abort optimization so that calling DeoptimizeFunction on a function
            // currently being optimized ends up with a non-optimized function.
            Isolate::AbortConcurrentOptimization(isolate, blocking_behavior::kBlock);
        }
        JSFunction::ResetTieringRequests(function.op_arrow().op_arrow(), isolate);
    }
    if JSFunction::HasAttachedOptimizedCode(function.op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)) {
        Deoptimizer::DeoptimizeFunction(
            function.op_deref(),
            lazy_deoptimize_reason::kTesting,
            JSFunction::code(function.op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)),
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_DeoptimizeNow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DeoptimizeNow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DeoptimizeNow(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut function = DirectHandle_JSFunction::new();
    // Find the JavaScript function on the top of the stack.
    let mut it = rt::room!(JavaScriptStackFrameIterator);
    JavaScriptStackFrameIterator::ctor(&raw mut it, isolate);
    if !JavaScriptStackFrameIterator::done(&raw const it) {
        let this_1 = JavaScriptStackFrameIterator::frame(&raw const it) as *const JavaScriptFrame;
        function = direct_handle_JSFunction(JavaScriptFrame::function(this_1), isolate);
    }
    if function.is_null() {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"!function.is_null()".as_ptr()));
        }
    }
    if JavaScriptFrame::is_optimized(JavaScriptStackFrameIterator::frame(&raw const it)) {
        Deoptimizer::DeoptimizeFunction(
            function.op_deref(),
            lazy_deoptimize_reason::kTesting,
            StackFrame::LookupCode(JavaScriptStackFrameIterator::frame(&raw const it) as *const StackFrame),
        );
    }
    if JSFunction::HasAttachedOptimizedCode(
        function.op_arrow().op_arrow().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
    ) {
        Deoptimizer::DeoptimizeFunction(
            function.op_deref(),
            lazy_deoptimize_reason::kTesting,
            JSFunction::code(function.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)),
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_LeakHole(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_LeakHole(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LeakHole(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(chromium:1445008): once we have multiple different hole values, we
    // could make this function take a number as argument and return the nth hole
    // value, or a random hole if the argument is undefined.
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base)
}

pub unsafe fn Runtime_RunningInSimulator(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_RunningInSimulator(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RunningInSimulator(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base)
}

pub unsafe fn Runtime_RuntimeEvaluateREPL(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_RuntimeEvaluateREPL(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RuntimeEvaluateREPL(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsString(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsString(args[0])".as_ptr()));
        }
    }
    let source = RuntimeArguments::at_String_(&raw const args, 0);
    let mut result = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !DebugEvaluate::Global(isolate, source, evaluate_global_mode::kDefault, repl_mode::kYes)
        .To_Object(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result.op_deref()
}

pub unsafe fn Runtime_ICsAreEnabled(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ICsAreEnabled(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ICsAreEnabled(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), (*v8_flags.p()).use_ic.to_bool()).base.base,
    )
}

pub unsafe fn Runtime_IsConcurrentRecompilationSupported(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsConcurrentRecompilationSupported(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsConcurrentRecompilationSupported(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), Isolate::concurrent_recompilation_enabled(isolate)).base.base,
    )
}

pub unsafe fn Runtime_IsAtomicsWaitAllowed(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsAtomicsWaitAllowed(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsAtomicsWaitAllowed(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), Isolate::allow_atomics_wait(isolate)).base.base,
    )
}

pub unsafe fn CanOptimizeFunction(
    target_kind: CodeKind,
    function: DirectHandle_JSFunction,
    isolate: *mut Isolate,
    is_compiled_scope: *mut IsCompiledScope,
) -> bool {
    if !((*is_compiled_scope).is_compiled()
        || Compiler::Compile(isolate, function, Compiler::CLEAR_EXCEPTION, is_compiled_scope))
    {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return false;
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"is_compiled_scope->is_compiled() || Compiler::Compile(isolate, function, Compiler::CLEAR_EXCEPTION, is_compiled_scope)".as_ptr()));
        }
    }
    if target_kind == code_kind::TURBOFAN_JS && !(*v8_flags.p()).turbofan.to_bool() {
        return false;
    }
    if target_kind == code_kind::MAGLEV && !IsMaglevEnabled() {
        return false;
    }
    if SharedFunctionInfo::optimization_disabled(
        JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        target_kind,
    ) {
        return false;
    }
    // If we're fuzzing, allow having not marked the function for manual
    // optimization (if the steps below succeed).
    if !(*v8_flags.p()).fuzzing.to_bool() {
        rt::check!(
            CheckMarkedForManualOptimization(isolate, function.op_deref()),
            V8_Fatal,
            c"CheckMarkedForManualOptimization(isolate, *function)"
        );
    }
    if !(!JSFunction::is_compiled(function.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate))
        || JSFunction::HasAvailableCodeKind(
            function.op_arrow().op_arrow().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
            code_kind::INTERPRETED_FUNCTION,
        ))
    {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return false;
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"!function->is_compiled(isolate) || function->HasAvailableCodeKind(isolate, CodeKind::INTERPRETED_FUNCTION)".as_ptr()));
        }
    }
    if JSFunction::HasAvailableCodeKind(
        function.op_arrow().op_arrow().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
        target_kind,
    ) || JSFunction::HasAvailableHigherTierCodeThan(
        function.op_arrow().op_arrow().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
        target_kind,
    ) {
        return false;
    }
    true
}

pub unsafe fn OptimizeFunctionOnNextCall(
    args: *mut RuntimeArguments,
    isolate: *mut Isolate,
    target_kind: CodeKind,
) -> Tagged_Object {
    if !((*args).length() == 1 || (*args).length() == 2) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1 || args.length() == 2".as_ptr()));
        }
    }
    let function_object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(args, 0));
    if !IsJSFunction(function_object.op_deref()) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSFunction(*function_object)".as_ptr()));
        }
    }
    let function = Cast_JSFunction_Object_DirectHandle(function_object, SourceLocation::CurrentIfDebug());
    let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
        JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        isolate,
    );
    if !CanOptimizeFunction(target_kind, function, isolate, &raw mut is_compiled_scope) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    let mut concurrency_mode: ConcurrencyMode = concurrency_mode::kSynchronous;
    if (*args).length() == 2 {
        let type_ = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(args, 1));
        if !IsString(type_.op_deref()) {
            if (*v8_flags.p()).fuzzing.to_bool() {
                return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
            } else {
                V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsString(*type)".as_ptr()));
            }
        }
        if String_::IsOneByteEqualTo(
            Cast_String__Object_DirectHandle(type_, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
            string_view { __data_: c"concurrent".as_ptr(), __size_: 10 },
        ) && Isolate::concurrent_recompilation_enabled(isolate)
        {
            concurrency_mode = concurrency_mode::kConcurrent;
        }
    }
    // This function may not have been lazily compiled yet, even though its shared
    // function has.
    if !JSFunction::is_compiled(function.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)) {
        let mut code: Tagged_Code =
            Builtins::code_handle(Isolate::builtins(isolate), builtin::InterpreterEntryTrampoline).op_deref();
        if SharedFunctionInfo::HasBaselineCode(JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow())
        {
            code = SharedFunctionInfo::baseline_code(
                JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                kAcquireLoad,
            );
        }
        JSFunction::UpdateCode(function.op_arrow().op_arrow().op_arrow(), isolate, code, UPDATE_WRITE_BARRIER);
    }
    TraceManualRecompile(function.op_deref(), target_kind, concurrency_mode);
    JSFunction::EnsureFeedbackVector(isolate, function, &raw mut is_compiled_scope);
    if op_ne_CodeKind_CodeKind_0(
        &JSFunction::GetActiveTier(function.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)),
        &raw const target_kind,
    ) {
        JSFunction::RequestOptimization(
            function.op_arrow().op_arrow().op_arrow(),
            isolate,
            target_kind,
            concurrency_mode,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn EnsureCompiledAndFeedbackVector(
    isolate: *mut Isolate,
    function: DirectHandle_JSFunction,
    is_compiled_scope: *mut IsCompiledScope,
) -> bool {
    IsCompiledScope::op_assign(
        is_compiled_scope,
        &mut SharedFunctionInfo::is_compiled_scope_Isolate(
            JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
            isolate,
        ),
    );
    // If function isn't compiled, compile it now.
    if !(*is_compiled_scope).is_compiled() {
        if !Compiler::Compile(isolate, function, Compiler::CLEAR_EXCEPTION, is_compiled_scope) {
            return false;
        }
    }
    // Ensure function has a feedback vector to hold type feedback for
    // optimization.
    if !SharedFunctionInfo::HasFeedbackMetadata(
        JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
    ) {
        return false;
    }
    JSFunction::EnsureFeedbackVector(isolate, function, is_compiled_scope);
    true
}

pub unsafe fn Runtime_CompileBaseline(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CompileBaseline(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CompileBaseline(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    let function_object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    if !IsJSFunction(function_object.op_deref()) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSFunction(*function_object)".as_ptr()));
        }
    }
    let function = Cast_JSFunction_Object_DirectHandle(function_object, SourceLocation::CurrentIfDebug());
    let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
        JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        isolate,
    );
    if !SharedFunctionInfo::IsUserJavaScript(JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow()) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"function->shared()->IsUserJavaScript()".as_ptr()));
        }
    }
    if !(is_compiled_scope.is_compiled()
        || Compiler::Compile(isolate, function, Compiler::CLEAR_EXCEPTION, &raw mut is_compiled_scope))
    {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"is_compiled_scope.is_compiled() || Compiler::Compile(isolate, function, Compiler::CLEAR_EXCEPTION, &is_compiled_scope)".as_ptr()));
        }
    }
    if !Compiler::CompileBaseline(isolate, function, Compiler::CLEAR_EXCEPTION, &raw mut is_compiled_scope) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(
                c"Check failed: %s.".as_ptr(),
                rt::va!(
                    c"Compiler::CompileBaseline( isolate, function, Compiler::CLEAR_EXCEPTION, &is_compiled_scope)"
                        .as_ptr()
                ),
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_BenchMaglev(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_BenchMaglev(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BenchMaglev(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = RuntimeArguments::at_JSFunction(&raw const args, 0);
    let count = RuntimeArguments::smi_value_at(&raw const args, 1);
    let mut code = DirectHandle_Code::new();
    let mut timer = ElapsedTimer::new();
    ElapsedTimer::Start(&raw mut timer);
    code = DirectHandle_Code::new_Code(Maglev::Compile(isolate, function, BytecodeOffset::None_()).ToHandleChecked());
    for _ in 1..count {
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        Maglev::Compile(isolate, function, BytecodeOffset::None_());
    }
    PrintF(
        c"Maglev compile time: %g ms!\n".as_ptr(),
        rt::va!(TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer)) / count as f64),
    );
    JSFunction::UpdateOptimizedCode(function.op_arrow().op_arrow(), isolate, code.op_deref(), UPDATE_WRITE_BARRIER);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_BenchTurbofan(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_BenchTurbofan(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BenchTurbofan(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    let count = RuntimeArguments::smi_value_at(&raw const args, 1);
    let mut timer = ElapsedTimer::new();
    ElapsedTimer::Start(&raw mut timer);
    Compiler::CompileOptimized(isolate, function, concurrency_mode::kSynchronous, code_kind::TURBOFAN_JS);
    for _ in 1..count {
        Compiler::CompileOptimized(isolate, function, concurrency_mode::kSynchronous, code_kind::TURBOFAN_JS);
    }
    let compile_time: f64 = TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer)) / count as f64;
    FactoryBase_Factory::NewNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, compile_time)
        .op_deref()
        .base
}

pub unsafe fn Runtime_ActiveTierIsIgnition(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ActiveTierIsIgnition(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ActiveTierIsIgnition(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSFunction(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSFunction(args[0])".as_ptr()));
        }
    }
    let function = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(
            Isolate::heap(isolate),
            JSFunction::ActiveTierIsIgnition(
                function.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
        )
        .base
        .base,
    )
}

pub unsafe fn Runtime_ActiveTierIsSparkplug(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ActiveTierIsSparkplug(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ActiveTierIsSparkplug(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSFunction(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSFunction(args[0])".as_ptr()));
        }
    }
    let function = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(
            Isolate::heap(isolate),
            JSFunction::ActiveTierIsBaseline(
                function.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
        )
        .base
        .base,
    )
}

pub unsafe fn Runtime_ActiveTierIsMaglev(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ActiveTierIsMaglev(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ActiveTierIsMaglev(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSFunction(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSFunction(args[0])".as_ptr()));
        }
    }
    let function = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(
            Isolate::heap(isolate),
            JSFunction::ActiveTierIsMaglev(
                function.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
        )
        .base
        .base,
    )
}

pub unsafe fn Runtime_ActiveTierIsTurbofan(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ActiveTierIsTurbofan(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ActiveTierIsTurbofan(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSFunction(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSFunction(args[0])".as_ptr()));
        }
    }
    let function = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(
            Isolate::heap(isolate),
            JSFunction::ActiveTierIsTurbofan(
                function.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
        )
        .base
        .base,
    )
}

pub unsafe fn Runtime_IsSparkplugEnabled(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsSparkplugEnabled(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsSparkplugEnabled(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), (*v8_flags.p()).sparkplug.to_bool()).base.base,
    )
}

pub unsafe fn Runtime_IsMaglevEnabled(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsMaglevEnabled(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsMaglevEnabled(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(Heap::ToBoolean(Isolate::heap(isolate), IsMaglevEnabled()).base.base)
}

pub unsafe fn Runtime_IsTurbofanEnabled(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsTurbofanEnabled(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsTurbofanEnabled(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), (*v8_flags.p()).turbofan.to_bool()).base.base,
    )
}

pub unsafe fn Runtime_CurrentFrameIsTurbofan(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CurrentFrameIsTurbofan(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CurrentFrameIsTurbofan(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut it = rt::room!(JavaScriptStackFrameIterator);
    JavaScriptStackFrameIterator::ctor(&raw mut it, isolate);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(
            Isolate::heap(isolate),
            JavaScriptFrame::is_turbofan(JavaScriptStackFrameIterator::frame(&raw const it)),
        )
        .base
        .base,
    )
}

pub unsafe fn Runtime_OptimizeMaglevOnNextCall(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_OptimizeMaglevOnNextCall(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_OptimizeMaglevOnNextCall(
    mut args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    OptimizeFunctionOnNextCall(
        &raw mut args,
        isolate,
        if (*v8_flags.p()).optimize_maglev_optimizes_to_turbofan.to_bool() {
            code_kind::TURBOFAN_JS
        } else {
            code_kind::MAGLEV
        },
    )
}

pub unsafe fn Runtime_OptimizeFunctionOnNextCall(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_OptimizeFunctionOnNextCall(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_OptimizeFunctionOnNextCall(
    mut args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    OptimizeFunctionOnNextCall(
        &raw mut args,
        isolate,
        if (*v8_flags.p()).optimize_on_next_call_optimizes_to_maglev.to_bool() {
            code_kind::MAGLEV
        } else {
            code_kind::TURBOFAN_JS
        },
    )
}

pub unsafe fn Runtime_ExhaustInterruptBudget(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ExhaustInterruptBudget(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ExhaustInterruptBudget(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSFunction(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSFunction(args[0])".as_ptr()));
        }
    }
    let function = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    if !JSFunction::has_feedback_vector(function.op_arrow().op_arrow().op_arrow()) {
        let mut is_compiled_scope = IsCompiledScope::new();
        if !EnsureCompiledAndFeedbackVector(isolate, function, &raw mut is_compiled_scope) {
            if (*v8_flags.p()).fuzzing.to_bool() {
                return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
            } else {
                V8_Fatal(
                    c"Check failed: %s.".as_ptr(),
                    rt::va!(c"EnsureCompiledAndFeedbackVector(isolate, function, &is_compiled_scope)".as_ptr()),
                );
            }
        }
    }
    if !JSFunction::has_feedback_vector(function.op_arrow().op_arrow().op_arrow()) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"function->has_feedback_vector()".as_ptr()));
        }
    }
    if !SharedFunctionInfo::HasBytecodeArray(JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow()) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"function->shared()->HasBytecodeArray()".as_ptr()));
        }
    }
    JSFunction::SetInterruptBudget(
        function.op_arrow().op_arrow().op_arrow(),
        isolate,
        budget_modification::kReset,
        optional_CodeKind::new(),
    );
    FeedbackCell::set_interrupt_budget(
        JSFunction::raw_feedback_cell(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        0,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_EnsureFeedbackVectorForFunction(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_EnsureFeedbackVectorForFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_EnsureFeedbackVectorForFunction(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSFunction(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSFunction(args[0])".as_ptr()));
        }
    }
    let function = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    if JSFunction::has_feedback_vector(function.op_arrow().op_arrow().op_arrow()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    let mut is_compiled_scope = IsCompiledScope::new();
    EnsureCompiledAndFeedbackVector(isolate, function, &raw mut is_compiled_scope);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_PrepareFunctionForOptimization(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_PrepareFunctionForOptimization(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PrepareFunctionForOptimization(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !(args.length() == 1 || args.length() == 2) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1 || args.length() == 2".as_ptr()));
        }
    }
    if !IsJSFunction(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSFunction(args[0])".as_ptr()));
        }
    }
    let function = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    let mut is_compiled_scope = IsCompiledScope::new();
    if !EnsureCompiledAndFeedbackVector(isolate, function, &raw mut is_compiled_scope) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(
                c"Check failed: %s.".as_ptr(),
                rt::va!(c"EnsureCompiledAndFeedbackVector(isolate, function, &is_compiled_scope)".as_ptr()),
            );
        }
    }
    // If optimization is disabled for the function, return without marking it for
    // manual optimization
    if SharedFunctionInfo::all_optimization_disabled(
        JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
    ) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    // Hold onto the bytecode array between marking and optimization to ensure
    // it's not flushed.
    ManualOptimizationTable::MarkFunctionForManualOptimization(isolate, function, &raw mut is_compiled_scope);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn FinalizeOptimization(isolate: *mut Isolate) {
    Isolate::WaitForConcurrentOptimizationJobs(isolate);
    OptimizingCompileDispatcher::InstallOptimizedFunctions(Isolate::optimizing_compile_dispatcher(isolate));
    OptimizingCompileDispatcher::set_finalize(Isolate::optimizing_compile_dispatcher(isolate), true);
    if MaglevConcurrentDispatcher::is_enabled(Isolate::maglev_concurrent_dispatcher(isolate)) {
        MaglevConcurrentDispatcher::FinalizeFinishedJobs(Isolate::maglev_concurrent_dispatcher(isolate));
    }
}

pub unsafe fn OffsetOfNextJumpLoop(
    isolate: *mut Isolate,
    bytecode_array: Handle_BytecodeArray,
    current_offset: i32,
) -> BytecodeOffset {
    let mut it = rt::room!(BytecodeArrayIterator);
    BytecodeArrayIterator::ctor(&raw mut it, bytecode_array, current_offset);
    let _it = rt::guard(&raw mut it);
    // First, look for a loop that contains the current bytecode offset.
    while !BytecodeArrayIterator::done(&raw const it) {
        'next: {
            if BytecodeArrayIterator::current_bytecode(&raw const it) != bytecode::kJumpLoop {
                break 'next;
            }
            if !IsInRange_i32_i32(
                current_offset,
                BytecodeArrayIterator::GetJumpTargetOffset(&raw const it),
                BytecodeArrayIterator::current_offset(&raw const it),
            ) {
                break 'next;
            }
            return BytecodeOffset::new(BytecodeArrayIterator::current_offset(&raw const it));
        }
        BytecodeArrayIterator::Advance(&raw mut it);
    }
    // Fall back to any loop after the current offset.
    BytecodeArrayIterator::SetOffset(&raw mut it, current_offset);
    while !BytecodeArrayIterator::done(&raw const it) {
        if BytecodeArrayIterator::current_bytecode(&raw const it) == bytecode::kJumpLoop {
            return BytecodeOffset::new(BytecodeArrayIterator::current_offset(&raw const it));
        }
        BytecodeArrayIterator::Advance(&raw mut it);
    }
    BytecodeOffset::None_()
}

pub unsafe fn Runtime_OptimizeOsr(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_OptimizeOsr(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_OptimizeOsr(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut function = DirectHandle_JSFunction::new();
    // The optional parameter determines the frame being targeted.
    let mut stack_depth: i32 = 0;
    if args.length() == 1 {
        if !IsSmi_Tagged_Object(RuntimeArguments::op_index(&raw const args, 0)) {
            if (*v8_flags.p()).fuzzing.to_bool() {
                return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
            } else {
                V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsSmi(args[0])".as_ptr()));
            }
        }
        stack_depth = RuntimeArguments::smi_value_at(&raw const args, 0);
    }
    // Find the JavaScript function on the top of the stack.
    let mut it = rt::room!(JavaScriptStackFrameIterator);
    JavaScriptStackFrameIterator::ctor(&raw mut it, isolate);
    while !JavaScriptStackFrameIterator::done(&raw const it) && {
        let v_1 = stack_depth;
        stack_depth = v_1.wrapping_sub(1);
        v_1
    } != 0
    {
        JavaScriptStackFrameIterator::Advance(&raw mut it);
    }
    if !JavaScriptStackFrameIterator::done(&raw const it) {
        if JavaScriptFrame::is_turbofan(JavaScriptStackFrameIterator::frame(&raw const it)) {
            if (*v8_flags.p()).trace_osr.to_bool() {
                let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
                let _scope = rt::guard(&raw mut scope);
                PrintF__IO_FILE_ptr(
                    CodeTracer_Scope::file(&raw const scope),
                    c"[OSR - %%OptimizeOsr failed because the current function could not be found.]\n".as_ptr(),
                    rt::va!(),
                );
            }
            // This can happen if %OptimizeOsr is in inlined function.
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
            );
        } else if StackFrame::is_maglev(JavaScriptStackFrameIterator::frame(&raw const it) as *const StackFrame) {
            function = MaglevFrame::GetInnermostFunction(MaglevFrame::cast(JavaScriptStackFrameIterator::frame(
                &raw const it,
            ) as *mut StackFrame));
        } else {
            let this_2 = JavaScriptStackFrameIterator::frame(&raw const it) as *const JavaScriptFrame;
            function = direct_handle_JSFunction(JavaScriptFrame::function(this_2), isolate);
        }
    }
    if function.is_null() {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"!function.is_null()".as_ptr()));
        }
    }
    if (!(*v8_flags.p()).turbofan.to_bool() && !IsMaglevEnabled())
        || (!(*v8_flags.p()).use_osr.to_bool() && !IsMaglevOsrEnabled())
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    if !SharedFunctionInfo::allows_lazy_compilation(
        JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
    ) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"function->shared()->allows_lazy_compilation()".as_ptr()));
        }
    }
    if SharedFunctionInfo::all_optimization_disabled(
        JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
    ) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(
                c"Check failed: %s.".as_ptr(),
                rt::va!(c"!function->shared()->all_optimization_disabled()".as_ptr()),
            );
        }
    }
    if !(*v8_flags.p()).fuzzing.to_bool()
        && !ManualOptimizationTable::IsMarkedForManualOptimization(isolate, function.op_deref())
    {
        PrintF(c"Warning: Function ".as_ptr(), rt::va!());
        ShortPrint_1_usize__IO_FILE_ptr(function.op_deref().base.base, *stdout.p());
        PrintF(
            c" might have to be prepared for optimization with %%PrepareFunctionForOptimization before  %%OptimizeOsr"
                .as_ptr(),
            rt::va!(),
        );
    }
    if JSFunction::HasAvailableOptimizedCode(
        function.op_arrow().op_arrow().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
    ) && (!Code::is_maglevved(
        JSFunction::code(function.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)).op_arrow(),
    ) || (*v8_flags.p()).osr_from_maglev.to_i32() == 0)
    {
        // If function is already optimized, return.
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    if !JavaScriptFrame::is_unoptimized(JavaScriptStackFrameIterator::frame(&raw const it))
        && (!StackFrame::is_maglev(JavaScriptStackFrameIterator::frame(&raw const it) as *const StackFrame)
            || (*v8_flags.p()).osr_from_maglev.to_i32() == 0)
    {
        // Nothing to be done.
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
        JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        isolate,
    );
    JSFunction::EnsureFeedbackVector(isolate, function, &raw mut is_compiled_scope);
    TieringManager::RequestOsrAtNextOpportunity(Isolate::tiering_manager(isolate), function.op_deref());
    // If concurrent OSR is enabled, the testing workflow is a bit tricky. We
    // must guarantee that the next JumpLoop installs the finished OSR'd code
    // object, but we still want to exercise concurrent code paths. To do so,
    // we attempt to find the next JumpLoop, start an OSR job for it now, and
    // immediately force finalization.
    // If this succeeds and we correctly match up the next JumpLoop, once we
    // reach the JumpLoop we'll hit the OSR cache and install the generated code.
    // If not (e.g. because we enter a nested loop first), the next JumpLoop will
    // see the cached OSR code with a mismatched offset, and trigger
    // non-concurrent OSR compilation and installation.
    // To tier up from Maglev to TF we always do this, because the non-concurrent
    // recompilation in `CompileOptimizedOSRFromMaglev` is broken. See the comment
    // in `runtime-compiler.cc`.
    let concurrent_osr: bool =
        Isolate::concurrent_recompilation_enabled(isolate) && (*v8_flags.p()).concurrent_osr.to_bool();
    let mut is_maglev: bool = false;
    if StackFrame::is_maglev(JavaScriptStackFrameIterator::frame(&raw const it) as *const StackFrame) || concurrent_osr
    {
        let mut osr_offset = BytecodeOffset::None_();
        if JavaScriptFrame::is_unoptimized(JavaScriptStackFrameIterator::frame(&raw const it)) {
            let frame = UnoptimizedJSFrame::internal_cast_StackFrame_ptr_dbdd3(JavaScriptStackFrameIterator::frame(
                &raw const it,
            ) as *mut StackFrame);
            let bytecode_array = Handle_BytecodeArray::new_Tagged_BytecodeArray_Isolate_ptr(
                UnoptimizedJSFrame::GetBytecodeArray(frame),
                isolate,
            );
            let current_offset: i32 = ((**(frame as *const *const UnoptimizedJSFrame_vtable)).GetBytecodeOffset)(frame);
            osr_offset = OffsetOfNextJumpLoop(isolate, bytecode_array, current_offset);
        } else {
            let frame = MaglevFrame::cast(JavaScriptStackFrameIterator::frame(&raw const it) as *mut StackFrame);
            let bytecode_array = Handle_BytecodeArray::new_Tagged_BytecodeArray_Isolate_ptr(
                SharedFunctionInfo::GetBytecodeArray_Isolate(
                    JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                    isolate,
                ),
                isolate,
            );
            let current_offset = MaglevFrame::GetBytecodeOffsetForOSR(frame);
            osr_offset = OffsetOfNextJumpLoop(
                isolate,
                bytecode_array,
                if current_offset.IsNone() { 0 } else { current_offset.ToInt() },
            );
            is_maglev = true;
        }
        if osr_offset.IsNone() {
            // The loop may have been elided by bytecode generation (e.g. for
            // patterns such as `do { ... } while (false);` or we are in an inlined
            // constructor stub.
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
            );
        }
        // Finalize first to ensure all pending tasks are done (since we can't
        // queue more than one OSR job for each function).
        if concurrent_osr {
            FinalizeOptimization(isolate);
        }
        // Queue the job.
        let unused_result = Compiler::CompileOptimizedOSR(
            isolate,
            function,
            osr_offset,
            if concurrent_osr { concurrency_mode::kConcurrent } else { concurrency_mode::kSynchronous },
            if IsMaglevOsrEnabled()
                && !StackFrame::is_maglev(JavaScriptStackFrameIterator::frame(&raw const it) as *const StackFrame)
            {
                code_kind::MAGLEV
            } else {
                code_kind::TURBOFAN_JS
            },
        );
        // Finalize again to finish the queued job. The next call into
        // Runtime::kCompileOptimizedOSR will pick up the cached InstructionStream
        // object.
        if concurrent_osr {
            FinalizeOptimization(isolate);
        }
        if is_maglev {
            // Maglev ignores the maybe_has_optimized_osr_code flag, thus we also need
            // to set a maximum urgency.
            FeedbackVector::set_osr_urgency(
                JSFunction::feedback_vector(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
                FeedbackVector::kMaxOsrUrgency,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_BaselineOsr(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_BaselineOsr(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BaselineOsr(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Find the JavaScript function on the top of the stack.
    let mut it = rt::room!(JavaScriptStackFrameIterator);
    JavaScriptStackFrameIterator::ctor(&raw mut it, isolate);
    let this_1 = JavaScriptStackFrameIterator::frame(&raw const it) as *const JavaScriptFrame;
    let function = DirectHandle_JSFunction::new_Tagged_JSFunction(JavaScriptFrame::function(this_1), isolate);
    if function.is_null() {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"!function.is_null()".as_ptr()));
        }
    }
    if !(*v8_flags.p()).sparkplug.to_bool() || !(*v8_flags.p()).use_osr.to_bool() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    if !JavaScriptFrame::is_unoptimized(JavaScriptStackFrameIterator::frame(&raw const it)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
        JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        isolate,
    );
    Compiler::CompileBaseline(isolate, function, Compiler::CLEAR_EXCEPTION, &raw mut is_compiled_scope);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_DisableEagerInlining(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DisableEagerInlining(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DisableEagerInlining(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    let function_object = RuntimeArguments::at_Object(&raw const args, 0);
    if !IsJSFunction(function_object.op_deref()) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSFunction(*function_object)".as_ptr()));
        }
    }
    let function = Cast_JSFunction_Object_Handle(function_object, SourceLocation::CurrentIfDebug());
    ManualOptimizationTable::MarkFunctionForDisabledEagerInlining(
        isolate,
        DirectHandle_JSFunction::new_JSFunction(function),
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_NeverOptimizeFunction(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_NeverOptimizeFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NeverOptimizeFunction(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    let function_object = RuntimeArguments::at_Object(&raw const args, 0);
    if !IsJSFunction(function_object.op_deref()) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSFunction(*function_object)".as_ptr()));
        }
    }
    let function = Cast_JSFunction_Object_Handle(function_object, SourceLocation::CurrentIfDebug());
    let sfi = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
        JSFunction::shared(function.op_arrow().op_arrow()),
        isolate,
    );
    if SharedFunctionInfo::HasWasmFunctionData(
        sfi.op_arrow().op_arrow().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
    ) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"!sfi->HasWasmFunctionData(isolate)".as_ptr()));
        }
    }
    let code_kind =
        AbstractCode::kind(SharedFunctionInfo::abstract_code(sfi.op_arrow().op_arrow().op_arrow(), isolate).op_arrow());
    match code_kind {
        code_kind::INTERPRETED_FUNCTION => {}
        code_kind::BUILTIN => {
            if HeapLayout::InReadOnlySpace(sfi.op_deref().base) {
                if (*v8_flags.p()).fuzzing.to_bool() {
                    return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
                } else {
                    V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"!HeapLayout::InReadOnlySpace(*sfi)".as_ptr()));
                }
            }
        }
        _ => {
            if (*v8_flags.p()).fuzzing.to_bool() {
                return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
            } else {
                V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"false".as_ptr()));
            }
        }
    }
    // Make sure to finish compilation if there is a parallel lazy compilation in
    // progress, to make sure that the compilation finalization doesn't clobber
    // the SharedFunctionInfo's disable_optimization field.
    if !Isolate::lazy_compile_dispatcher(isolate).is_null()
        && LazyCompileDispatcher::IsEnqueued(Isolate::lazy_compile_dispatcher(isolate), sfi)
    {
        LazyCompileDispatcher::FinishNow(Isolate::lazy_compile_dispatcher(isolate), sfi);
    }
    SharedFunctionInfo::DisableOptimization(
        sfi.op_arrow().op_arrow().op_arrow(),
        isolate,
        bailout_reason::kNeverOptimize,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_GetOptimizationStatus(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetOptimizationStatus(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetOptimizationStatus(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut status: i32 = 0;
    if (*v8_flags.p()).lite_mode.to_bool() || (*v8_flags.p()).jitless.to_bool() {
        // These modes cannot optimize. Unit tests should handle these the same
        // way.
        status |= optimization_status::kLiteMode;
    }
    if !Isolate::use_optimizer(isolate) {
        status |= optimization_status::kNeverOptimize;
    }
    if (*v8_flags.p()).deopt_every_n_times.to_i32() != 0
        || (*v8_flags.p()).stress_flush_code.to_bool()
        || (*v8_flags.p()).gc_interval.to_i32() > 0
        || (*v8_flags.p()).random_gc_interval.to_i32() > 0
    {
        status |= optimization_status::kMaybeDeopted;
    }
    if (*v8_flags.p()).optimize_on_next_call_optimizes_to_maglev.to_bool() {
        status |= optimization_status::kOptimizeOnNextCallOptimizesToMaglev;
    }
    if (*v8_flags.p()).optimize_maglev_optimizes_to_turbofan.to_bool() {
        status |= optimization_status::kOptimizeMaglevOptimizesToTurbofan;
    }
    let function_object = RuntimeArguments::at_Object(&raw const args, 0);
    if IsUndefined(function_object.op_deref()) {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(status).base);
    }
    if !IsJSFunction(function_object.op_deref()) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSFunction(*function_object)".as_ptr()));
        }
    }
    let function = Cast_JSFunction_Object_Handle(function_object, SourceLocation::CurrentIfDebug());
    status |= optimization_status::kIsFunction;
    if JSFunction::has_feedback_vector(function.op_arrow().op_arrow()) {
        if JSFunction::tiering_in_progress(function.op_arrow().op_arrow()) {
            status |= optimization_status::kOptimizingConcurrently;
        } else if op_eq_CodeKind_CodeKind_0(
            &JSFunction::GetRequestedOptimizationIfAny(
                function.op_arrow().op_arrow(),
                isolate,
                concurrency_mode::kConcurrent,
            ),
            &code_kind::MAGLEV,
        ) {
            status |= optimization_status::kMarkedForConcurrentMaglevOptimization;
        } else if op_eq_CodeKind_CodeKind_0(
            &JSFunction::GetRequestedOptimizationIfAny(
                function.op_arrow().op_arrow(),
                isolate,
                concurrency_mode::kSynchronous,
            ),
            &code_kind::MAGLEV,
        ) {
            status |= optimization_status::kMarkedForMaglevOptimization;
        } else if op_eq_CodeKind_CodeKind_0(
            &JSFunction::GetRequestedOptimizationIfAny(
                function.op_arrow().op_arrow(),
                isolate,
                concurrency_mode::kConcurrent,
            ),
            &code_kind::TURBOFAN_JS,
        ) {
            status |= optimization_status::kMarkedForConcurrentOptimization;
        } else if op_eq_CodeKind_CodeKind_0(
            &JSFunction::GetRequestedOptimizationIfAny(
                function.op_arrow().op_arrow(),
                isolate,
                concurrency_mode::kSynchronous,
            ),
            &code_kind::TURBOFAN_JS,
        ) {
            status |= optimization_status::kMarkedForOptimization;
        }
    }
    if JSFunction::HasAttachedOptimizedCode(function.op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)) {
        let code = JSFunction::code(function.op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate));
        if Code::marked_for_deoptimization(code.op_arrow()) {
            status |= optimization_status::kMarkedForDeoptimization;
        } else {
            status |= optimization_status::kOptimized;
        }
        if Code::is_maglevved(code.op_arrow()) {
            status |= optimization_status::kMaglevved;
        } else if Code::is_turbofanned(code.op_arrow()) {
            status |= optimization_status::kTurboFanned;
        }
    }
    if JSFunction::HasAttachedCodeKind(
        function.op_arrow().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
        code_kind::BASELINE,
    ) {
        status |= optimization_status::kBaseline;
    }
    if JSFunction::ActiveTierIsIgnition(function.op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)) {
        status |= optimization_status::kInterpreted;
    }
    if !JSFunction::is_compiled(function.op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)) {
        status |= optimization_status::kIsLazy;
    }
    // Additionally, detect activations of this frame on the stack, and report the
    // status of the topmost frame.
    let mut frame: *mut JavaScriptFrame = std::ptr::null_mut::<JavaScriptFrame>();
    let mut it = rt::room!(JavaScriptStackFrameIterator);
    JavaScriptStackFrameIterator::ctor(&raw mut it, isolate);
    while !JavaScriptStackFrameIterator::done(&raw const it) {
        let this_1 = JavaScriptStackFrameIterator::frame(&raw const it) as *const JavaScriptFrame;
        if JavaScriptFrame::function(this_1).base.base.op_eq_1_usize(function.op_deref().base.base) {
            frame = JavaScriptStackFrameIterator::frame(&raw const it);
            break;
        }
        JavaScriptStackFrameIterator::Advance(&raw mut it);
    }
    if !frame.is_null() {
        status |= optimization_status::kIsExecuting;
        if JavaScriptFrame::is_turbofan(frame) {
            status |= optimization_status::kTopmostFrameIsTurboFanned;
        } else if StackFrame::is_interpreted(frame as *const StackFrame) {
            status |= optimization_status::kTopmostFrameIsInterpreted;
        } else if StackFrame::is_baseline(frame as *const StackFrame) {
            status |= optimization_status::kTopmostFrameIsBaseline;
        } else if StackFrame::is_maglev(frame as *const StackFrame) {
            status |= optimization_status::kTopmostFrameIsMaglev;
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(status).base)
}

pub unsafe fn Runtime_GetFunctionForCurrentFrame(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetFunctionForCurrentFrame(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetFunctionForCurrentFrame(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut it = rt::room!(JavaScriptStackFrameIterator);
    JavaScriptStackFrameIterator::ctor(&raw mut it, isolate);
    let this_1 = JavaScriptStackFrameIterator::frame(&raw const it) as *const JavaScriptFrame;
    Tagged_Object::new_TaggedImpl_1_usize(JavaScriptFrame::function(this_1).base.base)
}

pub unsafe fn Runtime_DisableOptimizationFinalization(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DisableOptimizationFinalization(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DisableOptimizationFinalization(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    if Isolate::concurrent_recompilation_enabled(isolate) {
        OptimizingCompileDispatcher::WaitUntilCompilationJobsDone(Isolate::optimizing_compile_dispatcher(isolate));
        OptimizingCompileDispatcher::InstallOptimizedFunctions(Isolate::optimizing_compile_dispatcher(isolate));
        StackGuard::ClearInstallCode(Isolate::stack_guard(isolate));
        OptimizingCompileDispatcher::set_finalize(Isolate::optimizing_compile_dispatcher(isolate), false);
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_WaitForBackgroundOptimization(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_WaitForBackgroundOptimization(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WaitForBackgroundOptimization(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    Isolate::WaitForConcurrentOptimizationJobs(isolate);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_FinalizeOptimization(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_FinalizeOptimization(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FinalizeOptimization(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if Isolate::concurrent_recompilation_enabled(isolate) {
        FinalizeOptimization(isolate);
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_ForceFlush(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ForceFlush(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ForceFlush(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    let function_object = RuntimeArguments::at_Object(&raw const args, 0);
    if !IsJSFunction(function_object.op_deref()) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSFunction(*function_object)".as_ptr()));
        }
    }
    let function = Cast_JSFunction_Object_Handle(function_object, SourceLocation::CurrentIfDebug());
    let sfi = JSFunction::shared(function.op_arrow().op_arrow());
    if !SharedFunctionInfo::CanDiscardCompiled(sfi.op_arrow(), std::ptr::null_mut::<Tagged_a326>()) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"sfi->CanDiscardCompiled()".as_ptr()));
        }
    }
    // Don't flush functions that are active on the stack.
    {
        let mut frame_it = rt::room!(JavaScriptStackFrameIterator);
        JavaScriptStackFrameIterator::ctor(&raw mut frame_it, isolate);
        while !JavaScriptStackFrameIterator::done(&raw const frame_it) {
            {
                let mut infos = vector_Tagged_SharedFunctionInfo::new();
                let _infos = rt::guard(&raw mut infos);
                let this_1 = JavaScriptStackFrameIterator::frame(&raw const frame_it) as *const JavaScriptFrame;
                ((**(this_1 as *const *const JavaScriptFrame_vtable)).GetFunctions)(this_1, &raw mut infos);
                let range_1 = Reversed_vector_Tagged_SharedFunctionInfo(&raw mut infos);
                let mut begin_1: reverse_iterator_a57e = range_1.begin();
                let end_1: reverse_iterator_a57e = range_1.end();
                while op_ne_3708(begin_1, end_1) {
                    let info = *begin_1.op_deref();
                    if !info.base.base.op_ne_1_usize(sfi.base.base) {
                        if (*v8_flags.p()).fuzzing.to_bool() {
                            return Tagged_Object::new_TaggedImpl_1_usize(
                                GetReadOnlyRoots().undefined_value().base.base.base,
                            );
                        } else {
                            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"info != sfi".as_ptr()));
                        }
                    }
                    reverse_iterator_a57e::op_inc(&raw mut begin_1);
                }
            }
            JavaScriptStackFrameIterator::Advance(&raw mut frame_it);
        }
    }
    SharedFunctionInfo::DiscardCompiled(
        isolate,
        direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140(sfi, isolate),
    );
    JSFunction::ResetIfCodeFlushed(
        function.op_arrow().op_arrow(),
        isolate,
        &mut rt::scoped(__Cr_optional_function_fn_d5052::new(nullopt)).0,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn ReturnNull(info: *const FunctionCallbackInfo_Value) {
    ReturnValue_Value::SetNull(&mut FunctionCallbackInfo_Value::GetReturnValue(info));
}

pub unsafe fn Runtime_GetUndetectable(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetUndetectable(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetUndetectable(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
    let desc = ObjectTemplate::New(v8_isolate, Local_FunctionTemplate::new());
    ObjectTemplate::MarkAsUndetectable(Local_ObjectTemplate::op_arrow(&raw const desc));
    ObjectTemplate::SetCallAsFunctionHandler(
        Local_ObjectTemplate::op_arrow(&raw const desc),
        Some(ReturnNull),
        Local_Data::new(),
    );
    let obj = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local_ObjectTemplate::op_arrow(&raw const desc),
        crate::include::v8_isolate::Isolate::GetCurrentContext(v8_isolate),
    ));
    Tagged_Object::new_TaggedImpl_1_usize(
        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const obj), false).op_deref().base.base,
    )
}

// Does globalThis[target_function_name](...args).
pub unsafe fn call_as_function(info: *const FunctionCallbackInfo_Value) {
    let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
    let context = crate::include::v8_isolate::Isolate::GetCurrentContext(isolate);
    let global = Context::Global(Local_Context::op_arrow(&raw const context));
    let target_function_name: Local_String_ = FunctionCallbackInfo_Value::DataV2(info).As_Value().As_String_();
    let mut target = Local_Function::new();
    let mut result = Local_Value::new();
    if !MaybeLocal_Value::ToLocal_Value(
        &Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const global),
            context,
            Local_Value::new_String_(target_function_name),
        ),
        &raw mut result,
    ) {
        return;
    }
    if !Value::IsFunction(Local_Value::op_arrow(&raw const result)) {
        crate::include::v8_isolate::Isolate::ThrowError_32(
            isolate,
            c"Target function is not callable".as_ptr() as *const [i8; 32],
        );
        return;
    }
    target = result.As_Function();
    let argc = FunctionCallbackInfo_Value::Length(info);
    let mut args = rt::room!(LocalVector_Value);
    LocalVector_Value::ctor(&raw mut args, isolate, argc as usize);
    let _args = rt::guard(&raw mut args);
    for i in 0..argc {
        *LocalVector_Value::op_index(&raw mut args, i as usize) = FunctionCallbackInfo_Value::op_index(info, i);
    }
    let mut result = Local_Value::new();
    if !MaybeLocal_Value::ToLocal_Value(
        &Function::Call(
            Local_Function::op_arrow(&raw const target),
            context,
            Local_Value::new_Object(FunctionCallbackInfo_Value::This(info)),
            argc,
            LocalVector_Value::data(&raw mut args),
        ),
        &raw mut result,
    ) {
        return;
    }
    ReturnValue_Value::Set_Value(&mut FunctionCallbackInfo_Value::GetReturnValue(info), result);
}

pub unsafe fn Runtime_GetAbstractModuleSource(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetAbstractModuleSource(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetAbstractModuleSource(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // This isn't exposed to fuzzers. Crash if the native context is been
    // modified.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let abstract_module_source_function = crate::src::objects::contexts::Context::abstract_module_source_function(
        Isolate::native_context(isolate).op_arrow().op_arrow() as *const crate::src::objects::contexts::Context,
    );
    rt::check!(
        IsJSFunction_Tagged_HeapObject(abstract_module_source_function.base),
        V8_Fatal,
        c"IsJSFunction(abstract_module_source_function)"
    );
    Tagged_Object::new_TaggedImpl_1_usize(abstract_module_source_function.base.base)
}

pub unsafe fn Runtime_GetCallable(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetCallable(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetCallable(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    let target_function_name = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
    let t = FunctionTemplate::New(
        v8_isolate,
        None,
        Local_Data::new(),
        Local_Signature::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let instance_template = FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(&raw const t));
    ObjectTemplate::SetCallAsFunctionHandler(
        Local_ObjectTemplate::op_arrow(&raw const instance_template),
        Some(call_as_function),
        Local_Data::new_String_(Utils::ToLocal_DirectHandle_String_(target_function_name)),
    );
    crate::include::v8_isolate::Isolate::GetCurrentContext(v8_isolate);
    let instance = MaybeLocal_Object::ToLocalChecked(&mut Function::NewInstance(
        Local_Function::op_arrow(&MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local_FunctionTemplate::op_arrow(&raw const t),
            crate::include::v8_isolate::Isolate::GetCurrentContext(v8_isolate),
        ))),
        crate::include::v8_isolate::Isolate::GetCurrentContext(v8_isolate),
    ));
    Tagged_Object::new_TaggedImpl_1_usize(
        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const instance), false).op_deref().base.base,
    )
}

pub unsafe fn Runtime_ClearFunctionFeedback(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ClearFunctionFeedback(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ClearFunctionFeedback(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    JSFunction::ClearAllTypeFeedbackInfoForTesting(function.op_arrow().op_arrow().op_arrow(), isolate);
    // Typically tests use this function to start from scratch. Thus, we should
    // also clear tiering requests.
    JSFunction::ResetTieringRequests(function.op_arrow().op_arrow().op_arrow(), isolate);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_NotifyContextDisposed(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_NotifyContextDisposed(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NotifyContextDisposed(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Heap::NotifyContextDisposed(Isolate::heap(isolate), true);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_SetAllocationTimeout(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SetAllocationTimeout(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetAllocationTimeout(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if !(args.length() == 2 || args.length() == 3) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 2 || args.length() == 3".as_ptr()));
        }
    }
    if !IsNumber(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsNumber(args[0])".as_ptr()));
        }
    }
    let mut interval: i32 = 0;
    if !crate::src::objects::objects::Object::ToInt32(RuntimeArguments::op_index(&raw const args, 0), &raw mut interval)
    {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"Object::ToInt32(args[0], &interval)".as_ptr()));
        }
    }
    HeapAllocator::SetAllocationGcInterval(interval);
    if !IsNumber(RuntimeArguments::op_index(&raw const args, 1)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsNumber(args[1])".as_ptr()));
        }
    }
    let mut timeout: i32 = 0;
    if !crate::src::objects::objects::Object::ToInt32(RuntimeArguments::op_index(&raw const args, 1), &raw mut timeout)
    {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"Object::ToInt32(args[1], &timeout)".as_ptr()));
        }
    }
    Heap::set_allocation_timeout(Isolate::heap(isolate), timeout);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_SetDispatchTableGCInterval(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SetDispatchTableGCInterval(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetDispatchTableGCInterval(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsNumber(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsNumber(args[0])".as_ptr()));
        }
    }
    let mut interval: i32 = 0;
    if !crate::src::objects::objects::Object::ToInt32(RuntimeArguments::op_index(&raw const args, 0), &raw mut interval)
    {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"Object::ToInt32(args[0], &interval)".as_ptr()));
        }
    }
    Heap::set_dispatch_table_gc_interval(Isolate::heap(isolate), interval);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn FixedArrayLenFromSize(size: i32) -> i32 {
    (size.wrapping_sub(FixedArray::OffsetOfDataStart_FixedArray()) / kTaggedSize).min(FixedArray::kMaxRegularLength)
}

pub unsafe fn FillUpOneNewSpacePage(isolate: *mut Isolate, heap: *mut Heap, space: *mut SemiSpaceNewSpace) {
    Heap::FreeMainThreadLinearAllocationAreas(heap);
    let mut pause_observers = rt::room!(PauseAllocationObserversScope);
    PauseAllocationObserversScope::ctor(&raw mut pause_observers, heap);
    let _pause_observers = rt::guard(&raw mut pause_observers);
    while SemiSpaceNewSpace::GetSpaceRemainingOnCurrentPageForTesting(space) > 0 {
        let mut space_remaining = SemiSpaceNewSpace::GetSpaceRemainingOnCurrentPageForTesting(space);
        let length = FixedArrayLenFromSize(space_remaining);
        if length > 0 {
            let padding = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            space_remaining = space_remaining
                .wrapping_sub(HeapObject::Size(&raw const (*padding.op_arrow().op_arrow().op_arrow()).base.base.base));
        } else {
            // Not enough room to create another fixed array. Create a filler instead.
            SemiSpaceNewSpace::FillCurrentPageForTesting(space);
        }
        Heap::FreeMainThreadLinearAllocationAreas(heap);
    }
}

pub unsafe fn Runtime_SimulateNewspaceFull(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SimulateNewspaceFull(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SimulateNewspaceFull(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if FlagValues::single_generation.to_bool() {
        PrintF(c"Warning: %%SimulateNewspaceFull does nothing in single-generation mode\n".as_ptr(), rt::va!());
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap = Isolate::heap(isolate);
    Heap::FreeMainThreadLinearAllocationAreas(heap);
    let _always_allocate = rt::scoped(AlwaysAllocateScopeForTesting::new(heap));
    if (*v8_flags.p()).minor_ms.to_bool() {
        if Heap::minor_sweeping_in_progress(heap) {
            Heap::EnsureYoungSweepingCompleted(heap);
        }
        let space = PagedNewSpace::paged_space(Heap::paged_new_space(heap));
        PagedSpaceForNewSpace::AllocatePageUpToCapacityForTesting(space);
        PagedSpaceBase::ResetFreeList(space as *mut PagedSpaceBase);
    } else {
        let space = Heap::semi_space_new_space(heap);
        loop {
            FillUpOneNewSpacePage(isolate, heap, space);
            if !SemiSpaceNewSpace::AddFreshPage(space) {
                break;
            }
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_ScheduleGCInStackCheck(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ScheduleGCInStackCheck(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ScheduleGCInStackCheck(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Isolate::RequestInterrupt(
        isolate,
        __RT_impl_Runtime_ScheduleGCInStackCheck_Lambda::to_fn(&__RT_impl_Runtime_ScheduleGCInStackCheck_Lambda {
            _empty: 0,
        }),
        std::ptr::null_mut::<rt::c_void>(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_ScheduleGCInStackCheck_Lambda {
    pub _empty: u8,
}

impl __RT_impl_Runtime_ScheduleGCInStackCheck_Lambda {
    #[inline]
    pub unsafe fn __invoke(isolate: *mut crate::include::v8_isolate::Isolate, p2: *mut rt::c_void) {
        Self::call(std::ptr::null::<Self>(), isolate, p2);
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, *mut rt::c_void)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut crate::include::v8_isolate::Isolate, p2: *mut rt::c_void) {
        crate::include::v8_isolate::Isolate::RequestGarbageCollectionForTesting(
            isolate,
            crate::include::v8_isolate::Isolate::kFullGarbageCollection,
        );
    }
}

pub unsafe fn Runtime_TakeHeapSnapshot(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_TakeHeapSnapshot(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TakeHeapSnapshot(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if (*v8_flags.p()).fuzzing.to_bool() {
        // We don't want to create snapshots in fuzzers.
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    let mut filename = rt::room!(string);
    string::ctor_0(&raw mut filename, c"heap.heapsnapshot".as_ptr(), rt::zeroed!(allocator_i8));
    let _filename = rt::guard(&raw mut filename);
    if args.length() >= 1 {
        let _hs = rt::scoped(HandleScope::new(isolate));
        let filename_as_js_string = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
        let mut buffer =
            String_::ToCString(filename_as_js_string.op_arrow().op_arrow().op_arrow(), std::ptr::null_mut::<usize>());
        let _buffer = rt::guard(&raw mut buffer);
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), buffer.get(), rt::zeroed!(allocator_i8));
            string::__Cr_op_assign_string_ref_7549b(&raw mut filename, t_1.live())
        };
    }
    let heap_profiler = Heap::heap_profiler(Isolate::heap(isolate));
    {
        rt::temp!(t_2, string);
        HeapProfiler::TakeSnapshotToFile(
            heap_profiler,
            HeapProfiler::GetDefaultHeapSnapshotOptionsForTestingUsage(),
            {
                string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const filename);
                t_2.live()
            },
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn DebugPrintImpl(maybe_object: Tagged_MaybeObject, os: *mut ostream) {
    if maybe_object.base.IsCleared() {
        op_shl_char_traits_i8_i8_ptr(os, c"[weak cleared]".as_ptr());
    } else {
        let object: Tagged_Object = maybe_object.base.GetHeapObjectOrSmi();
        let weak: bool = maybe_object.base.IsWeak();
        if weak {
            op_shl_char_traits_i8_i8_ptr(os, c"[weak] ".as_ptr());
        }
        // ShortPrint is available in release mode. Print is not.
        op_shl(os, &Brief::new_1(object.base));
    }
    ostream::__Cr_op_shl_fn_54236(os, Some(endl_i8_char_traits_i8));
}

pub unsafe fn Runtime_DebugPrint(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugPrint(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugPrint(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() == 0 {
        // This runtime method has variable number of arguments, but if there is no
        // argument, undefined behavior may happen.
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    // This is exposed to tests / fuzzers; handle variable arguments gracefully.
    let p_1 = rt::operator_new(size_of::<StdoutStream>()) as *mut StdoutStream;
    StdoutStream::ctor(p_1);
    let mut output_stream = unique_ptr_ostream::new_default_delete_ostream_0(p_1 as *mut ostream);
    let _output_stream = rt::guard(&raw mut output_stream);
    if args.length() >= 2 {
        // Args: object, stream.
        if IsSmi_Tagged_Object(RuntimeArguments::op_index(&raw const args, 1)) {
            let output_int: i32 = Cast_Smi_Object_Tagged(
                RuntimeArguments::op_index(&raw const args, 1),
                SourceLocation::CurrentIfDebug(),
            )
            .value();
            if output_int == fileno(*stderr.p()) {
                let p_2 = rt::operator_new(size_of::<StderrStream>()) as *mut StderrStream;
                StderrStream::ctor(p_2);
                unique_ptr_ostream::reset(&raw mut output_stream, p_2 as *mut ostream);
            }
        }
    }
    let maybe_object = Tagged_MaybeObject::new_usize(*RuntimeArguments::address_of_arg_at(&raw const args, 0));
    DebugPrintImpl(maybe_object, output_stream.op_deref_ostream_ptr_0());
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_DebugPrintGeneric(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugPrintGeneric(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugPrintGeneric(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 2 + __RT_impl_Runtime_DebugPrintGeneric_kNum16BitChunks + 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 2 + kNum16BitChunks + 1".as_ptr()));
        }
    }
    if !IsSmi_Tagged_Object(RuntimeArguments::op_index(&raw const args, 1)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsSmi(args[1])".as_ptr()));
        }
    }
    let value_type = Cast_Smi_Object_Tagged(
        RuntimeArguments::op_index(&raw const args, 1),
        SourceLocation::CurrentIfDebug(),
    )
    .value() as DebugPrintValueType;
    if !IsSmi_Tagged_Object(RuntimeArguments::op_index(&raw const args, 6)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsSmi(args[6])".as_ptr()));
        }
    }
    let stream_int: i32 =
        Cast_Smi_Object_Tagged(RuntimeArguments::op_index(&raw const args, 6), SourceLocation::CurrentIfDebug())
            .value();
    let output_stream: *mut _IO_FILE = if stream_int == fileno(*stderr.p()) { *stderr.p() } else { *stdout.p() };
    if IsString(RuntimeArguments::op_index(&raw const args, 0)) {
        let prefix = Cast_String__Object_Tagged(
            RuntimeArguments::op_index(&raw const args, 0),
            SourceLocation::CurrentIfDebug(),
        );
        rt::large!(stream, StringCharacterStream);
        StringCharacterStream::ctor(stream, prefix, 0);
        let _stream = rt::guard(stream);
        while StringCharacterStream::HasMore(stream) {
            let character = StringCharacterStream::GetNext(stream);
            PrintF__IO_FILE_ptr(output_stream, c"%c".as_ptr(), rt::va!(character as i32));
        }
    }
    let mut value: usize = 0;
    if value_type != debug_print_value_type::kTagged {
        for i in 0..__RT_impl_Runtime_DebugPrintGeneric_kNum16BitChunks {
            value <<= 16;
            if !IsSmi_Tagged_Object(RuntimeArguments::op_index(&raw const args, 2i32.wrapping_add(i))) {
                if (*v8_flags.p()).fuzzing.to_bool() {
                    return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
                } else {
                    V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsSmi(args[2 + i])".as_ptr()));
                }
            }
            let chunk = Cast_Smi_Object_Tagged(
                RuntimeArguments::op_index(&raw const args, 2i32.wrapping_add(i)),
                SourceLocation::CurrentIfDebug(),
            )
            .value() as u32;
            if (chunk & 0xFFFF0000) != 0 {
                if (*v8_flags.p()).fuzzing.to_bool() {
                    return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
                } else {
                    V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"(chunk & 0xFFFF0000) == 0".as_ptr()));
                }
            }
            value |= chunk as usize;
        }
    }
    match value_type {
        debug_print_value_type::kWord32 => {
            PrintF__IO_FILE_ptr(output_stream, c"0x%x\n".as_ptr(), rt::va!(value as u32));
        }
        debug_print_value_type::kWord64 => {
            PrintF__IO_FILE_ptr(output_stream, c"0x%lx\n".as_ptr(), rt::va!(value));
        }
        debug_print_value_type::kFloat32 => {
            let f = bit_cast_f32_u32(&(value as u32));
            if isnan(f) {
                PrintF__IO_FILE_ptr(output_stream, c"%g (0x%x)\n".as_ptr(), rt::va!(f as f64, value as u32));
            } else {
                PrintF__IO_FILE_ptr(output_stream, c"%.20g\n".as_ptr(), rt::va!(f as f64));
            }
        }
        debug_print_value_type::kFloat64 => {
            let d = bit_cast_f64_usize(&raw const value);
            if isnan_f64(d) {
                PrintF__IO_FILE_ptr(output_stream, c"%g (0x%lx)\n".as_ptr(), rt::va!(d, value));
            } else {
                PrintF__IO_FILE_ptr(output_stream, c"%.20g\n".as_ptr(), rt::va!(d));
            }
        }
        debug_print_value_type::kTagged => {
            let tagged = RuntimeArguments::op_index(&raw const args, 5);
            if !IsHeapObject(tagged) {
                if (*v8_flags.p()).fuzzing.to_bool() {
                    return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
                } else {
                    V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsHeapObject(tagged)".as_ptr()));
                }
            }
            if IsString(tagged) && !IsString(RuntimeArguments::op_index(&raw const args, 0)) {
                // We don't have a prefix and just print a string. In this case we don't
                // print the full JS object but just the text.
                let text = Cast_String__Object_Tagged(tagged, SourceLocation::CurrentIfDebug());
                rt::large!(stream, StringCharacterStream);
                StringCharacterStream::ctor(stream, text, 0);
                let _stream_2 = rt::guard(stream);
                while StringCharacterStream::HasMore(stream) {
                    let character = StringCharacterStream::GetNext(stream);
                    PrintF__IO_FILE_ptr(output_stream, c"%c".as_ptr(), rt::va!(character as i32));
                }
                PrintF__IO_FILE_ptr(output_stream, c"\n".as_ptr(), rt::va!());
                fflush(output_stream);
            } else {
                let maybe_object = Tagged_MaybeObject::new_Object(tagged);
                rt::large!(fstream, OFStream);
                OFStream::ctor(fstream, output_stream);
                let _fstream = rt::guard(fstream);
                DebugPrintImpl(maybe_object, fstream as *mut ostream);
            }
        }
        _ => {}
    }
    fflush(output_stream);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub const __RT_impl_Runtime_DebugPrintGeneric_kNum16BitChunks: i32 = 4;

pub unsafe fn Runtime_DebugPrintPtr(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugPrintPtr(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugPrintPtr(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    rt::large!(os, StdoutStream);
    StdoutStream::ctor(os);
    let _os = rt::guard(os);
    let maybe_object = Tagged_MaybeObject::new_usize(*RuntimeArguments::address_of_arg_at(&raw const args, 0));
    if !maybe_object.base.IsCleared() {
        let object: Tagged_Object = maybe_object.base.GetHeapObjectOrSmi();
        let mut pointer: usize = 0;
        if crate::src::objects::objects::Object::ToIntegerIndex(object, &raw mut pointer) {
            let from_pointer = Tagged_MaybeObject::new_usize(pointer);
            DebugPrintImpl(from_pointer, os as *mut ostream);
        }
    }
    // We don't allow the converted pointer to leak out to JavaScript.
    RuntimeArguments::op_index(&raw const args, 0)
}

pub unsafe fn Runtime_DebugPrintWord(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugPrintWord(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugPrintWord(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != __RT_impl_Runtime_DebugPrintWord_kNum16BitChunks + 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == kNum16BitChunks + 1".as_ptr()));
        }
    }
    let mut value: usize = 0;
    for i in 0..__RT_impl_Runtime_DebugPrintWord_kNum16BitChunks {
        value <<= 16;
        if !IsSmi_Tagged_Object(RuntimeArguments::op_index(&raw const args, i)) {
            if (*v8_flags.p()).fuzzing.to_bool() {
                return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
            } else {
                V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsSmi(args[i])".as_ptr()));
            }
        }
        let chunk =
            Cast_Smi_Object_Tagged(RuntimeArguments::op_index(&raw const args, i), SourceLocation::CurrentIfDebug())
                .value() as u32;
        if (chunk & 0xFFFF0000) != 0 {
            if (*v8_flags.p()).fuzzing.to_bool() {
                return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
            } else {
                V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"(chunk & 0xFFFF0000) == 0".as_ptr()));
            }
        }
        value |= chunk as usize;
    }
    if !IsSmi_Tagged_Object(RuntimeArguments::op_index(&raw const args, 4))
        || Cast_Smi_Object_Tagged(RuntimeArguments::op_index(&raw const args, 4), SourceLocation::CurrentIfDebug())
            .value()
            == fileno(*stderr.p())
    {
        rt::large!(os, StderrStream);
        StderrStream::ctor(os);
        let _os = rt::guard(os);
        ostream::__Cr_op_shl_fn_54236(
            ostream::__Cr_op_shl_fn_912af(
                ostream::op_shl_usize(
                    ostream::__Cr_op_shl_fn_912af(
                        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"0x".as_ptr()),
                        Some(hex),
                    ),
                    value,
                ),
                Some(dec),
            ),
            Some(endl_i8_char_traits_i8),
        );
    } else {
        rt::large!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os_2 = rt::guard(os);
        ostream::__Cr_op_shl_fn_54236(
            ostream::__Cr_op_shl_fn_912af(
                ostream::op_shl_usize(
                    ostream::__Cr_op_shl_fn_912af(
                        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"0x".as_ptr()),
                        Some(hex),
                    ),
                    value,
                ),
                Some(dec),
            ),
            Some(endl_i8_char_traits_i8),
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub const __RT_impl_Runtime_DebugPrintWord_kNum16BitChunks: i32 = 4;

pub unsafe fn Runtime_DebugPrintFloat(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugPrintFloat(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugPrintFloat(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != __RT_impl_Runtime_DebugPrintFloat_kNum16BitChunks + 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == kNum16BitChunks + 1".as_ptr()));
        }
    }
    let mut value: usize = 0;
    for i in 0..__RT_impl_Runtime_DebugPrintFloat_kNum16BitChunks {
        value <<= 16;
        if !IsSmi_Tagged_Object(RuntimeArguments::op_index(&raw const args, i)) {
            if (*v8_flags.p()).fuzzing.to_bool() {
                return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
            } else {
                V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsSmi(args[i])".as_ptr()));
            }
        }
        let chunk =
            Cast_Smi_Object_Tagged(RuntimeArguments::op_index(&raw const args, i), SourceLocation::CurrentIfDebug())
                .value() as u32;
        if (chunk & 0xFFFF0000) != 0 {
            if (*v8_flags.p()).fuzzing.to_bool() {
                return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
            } else {
                V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"(chunk & 0xFFFF0000) == 0".as_ptr()));
            }
        }
        value |= chunk as usize;
    }
    if !IsSmi_Tagged_Object(RuntimeArguments::op_index(&raw const args, 4))
        || Cast_Smi_Object_Tagged(RuntimeArguments::op_index(&raw const args, 4), SourceLocation::CurrentIfDebug())
            .value()
            == fileno(*stderr.p())
    {
        rt::large!(os, StderrStream);
        StderrStream::ctor(os);
        let _os = rt::guard(os);
        let precision = ios_base::precision(rt::virtual_base_const::<StderrStream, ios_base>(os, -3));
        let d = bit_cast_f64_usize(&raw const value);
        ostream::op_shl_f64(op_shl_i8_char_traits_i8(os as *mut ostream, __Cr_setprecision_i32_62ece(20)), d);
        if isnan_f64(d) {
            op_shl_char_traits_i8_i8_ptr(
                ostream::__Cr_op_shl_fn_912af(
                    ostream::op_shl_usize(
                        ostream::__Cr_op_shl_fn_912af(
                            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c" (0x".as_ptr()),
                            Some(hex),
                        ),
                        value,
                    ),
                    Some(dec),
                ),
                c")".as_ptr(),
            );
        }
        ostream::__Cr_op_shl_fn_54236(os as *mut ostream, Some(endl_i8_char_traits_i8));
        ios_base::precision_isize(rt::virtual_base::<StderrStream, ios_base>(os, -3), precision);
    } else {
        rt::large!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os_2 = rt::guard(os);
        let precision = ios_base::precision(rt::virtual_base_const::<StdoutStream, ios_base>(os, -3));
        let d = bit_cast_f64_usize(&raw const value);
        ostream::op_shl_f64(op_shl_i8_char_traits_i8(os as *mut ostream, __Cr_setprecision_i32_62ece(20)), d);
        if isnan_f64(d) {
            op_shl_char_traits_i8_i8_ptr(
                ostream::__Cr_op_shl_fn_912af(
                    ostream::op_shl_usize(
                        ostream::__Cr_op_shl_fn_912af(
                            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c" (0x".as_ptr()),
                            Some(hex),
                        ),
                        value,
                    ),
                    Some(dec),
                ),
                c")".as_ptr(),
            );
        }
        ostream::__Cr_op_shl_fn_54236(os as *mut ostream, Some(endl_i8_char_traits_i8));
        ios_base::precision_isize(rt::virtual_base::<StdoutStream, ios_base>(os, -3), precision);
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub const __RT_impl_Runtime_DebugPrintFloat_kNum16BitChunks: i32 = 4;

pub unsafe fn Runtime_PrintWithNameForAssert(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_PrintWithNameForAssert(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PrintWithNameForAssert(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 2 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 2".as_ptr()));
        }
    }
    if !IsString(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsString(args[0])".as_ptr()));
        }
    }
    let name =
        Cast_String__Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    PrintF(c" * ".as_ptr(), rt::va!());
    rt::large!(stream, StringCharacterStream);
    StringCharacterStream::ctor(stream, name, 0);
    let _stream = rt::guard(stream);
    while StringCharacterStream::HasMore(stream) {
        let character = StringCharacterStream::GetNext(stream);
        PrintF(c"%c".as_ptr(), rt::va!(character as i32));
    }
    PrintF(c": ".as_ptr(), rt::va!());
    ShortPrint__IO_FILE_ptr(RuntimeArguments::op_index(&raw const args, 1), *stdout.p());
    PrintF(c"\n".as_ptr(), rt::va!());
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_DebugTrace(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugTrace(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugTrace(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Isolate::PrintStack(isolate, *stdout.p(), Isolate::kPrintStackVerbose, AllowAllocation::new(true));
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_DebugTraceMinimal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugTraceMinimal(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugTraceMinimal(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Isolate::PrintMinimalStack(isolate, *stdout.p());
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_GlobalPrint(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GlobalPrint(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GlobalPrint(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    // This is exposed to tests / fuzzers; handle variable arguments gracefully.
    let mut output_stream = *stdout.p();
    if args.length() >= 2 {
        // Args: object, stream.
        if IsSmi_Tagged_Object(RuntimeArguments::op_index(&raw const args, 1)) {
            let output_int: i32 = Cast_Smi_Object_Tagged(
                RuntimeArguments::op_index(&raw const args, 1),
                SourceLocation::CurrentIfDebug(),
            )
            .value();
            if output_int == fileno(*stderr.p()) {
                output_stream = *stderr.p();
            }
        }
    }
    if args.length() < 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() >= 1".as_ptr()));
        }
    }
    if !IsString(RuntimeArguments::op_index(&raw const args, 0)) {
        return RuntimeArguments::op_index(&raw const args, 0);
    }
    let string =
        Cast_String__Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    rt::large!(stream, StringCharacterStream);
    StringCharacterStream::ctor(stream, string, 0);
    let _stream = rt::guard(stream);
    while StringCharacterStream::HasMore(stream) {
        let character = StringCharacterStream::GetNext(stream);
        PrintF__IO_FILE_ptr(output_stream, c"%c".as_ptr(), rt::va!(character as i32));
    }
    fflush(output_stream);
    Tagged_Object::new_TaggedImpl_1_usize(string.base.base)
}

pub unsafe fn Runtime_SystemBreak(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SystemBreak(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SystemBreak(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    // The code below doesn't create handles, but when breaking here in GDB
    // having a handle scope might be useful.
    let _scope = rt::scoped(HandleScope::new(isolate));
    OS::DebugBreak();
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_SetForceSlowPath(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SetForceSlowPath(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetForceSlowPath(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    let arg = RuntimeArguments::op_index(&raw const args, 0);
    if IsTrue(arg) {
        Isolate::set_force_slow_path(isolate, true);
    } else {
        Isolate::set_force_slow_path(isolate, false);
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_Abort(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_Abort(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_Abort(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    let message_id = RuntimeArguments::smi_value_at(&raw const args, 0);
    let message = GetAbortReason(message_id as AbortReason);
    OS::PrintError(c"abort: %s\n".as_ptr(), rt::va!(message));
    Isolate::PrintStack(isolate, *stderr.p(), Isolate::kPrintStackVerbose, AllowAllocation::new(true));
    OS::Abort()
}

pub unsafe fn Runtime_AbortJS(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AbortJS(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AbortJS(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    let message = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    if (*v8_flags.p()).disable_abortjs.to_bool() {
        OS::PrintError(
            c"[disabled] abort: %s\n".as_ptr(),
            rt::va!(
                rt::scoped(String_::ToCString(message.op_arrow().op_arrow().op_arrow(), std::ptr::null_mut::<usize>()))
                    .0
                    .get()
            ),
        );
        return Tagged_Object::new();
    }
    OS::PrintError(
        c"abort: %s\n".as_ptr(),
        rt::va!(
            rt::scoped(String_::ToCString(message.op_arrow().op_arrow().op_arrow(), std::ptr::null_mut::<usize>()))
                .0
                .get()
        ),
    );
    Isolate::PrintStack(isolate, *stderr.p(), Isolate::kPrintStackVerbose, AllowAllocation::new(true));
    OS::Abort()
}

pub unsafe fn Runtime_AbortCSADcheck(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AbortCSADcheck(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AbortCSADcheck(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    let message = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    if ControlledCrashesAreHarmless() {
        OS::PrintError(c"Safely terminating process due to CSA check failure\n".as_ptr(), rt::va!());
        // Also prefix the error message (printed below). This has two purposes:
        // (1) it makes it clear that this error is deemed "safe" (2) it causes
        // fuzzers that pattern-match on stderr output to ignore these failures.
        OS::PrintError(
            c"The following harmless failure was encountered: %s\n".as_ptr(),
            rt::va!(
                rt::scoped(String_::ToCString(message.op_arrow().op_arrow().op_arrow(), std::ptr::null_mut::<usize>()))
                    .0
                    .get()
            ),
        );
    } else {
        let mut message_str =
            String_::ToCString(message.op_arrow().op_arrow().op_arrow(), std::ptr::null_mut::<usize>());
        let _message_str = rt::guard(&raw mut message_str);
        OS::PrintError(c"abort: CSA_DCHECK failed: %s\n\n".as_ptr(), rt::va!(message_str.get()));
        Isolate::PushStackTraceAndDie(
            isolate,
            message_str.get(),
            HeapObject::ptr(&raw const (*message.op_arrow().op_arrow().op_arrow()).base.base.base) as *mut rt::c_void,
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
    OS::Abort()
}

pub unsafe fn Runtime_DisassembleFunction(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DisassembleFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DisassembleFunction(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_VerifyGetJSBuiltinState(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_VerifyGetJSBuiltinState(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_VerifyGetJSBuiltinState(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn StackSize(isolate: *mut Isolate) -> i32 {
    let mut n: i32 = 0;
    {
        let mut it = rt::room!(JavaScriptStackFrameIterator);
        JavaScriptStackFrameIterator::ctor(&raw mut it, isolate);
        while !JavaScriptStackFrameIterator::done(&raw const it) {
            n = n.wrapping_add(1);
            JavaScriptStackFrameIterator::Advance(&raw mut it);
        }
    }
    n
}

pub unsafe fn PrintIndentation(stack_size: i32) {
    let max_display: i32 = 80;
    if stack_size <= max_display {
        PrintF(c"%4d:%*s".as_ptr(), rt::va!(stack_size, stack_size, rt::EMPTY.as_ptr()));
    } else {
        PrintF(c"%4d:%*s".as_ptr(), rt::va!(stack_size, max_display, c"...".as_ptr()));
    }
}

pub unsafe fn Runtime_TraceEnter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_TraceEnter(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TraceEnter(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    PrintIndentation(StackSize(isolate));
    JavaScriptFrame::PrintTop(isolate, *stdout.p(), true, false);
    PrintF(c" {\n".as_ptr(), rt::va!());
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_TraceExit(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_TraceExit(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TraceExit(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    let obj = RuntimeArguments::op_index(&raw const args, 0);
    PrintIndentation(StackSize(isolate));
    PrintF(c"} -> ".as_ptr(), rt::va!());
    ShortPrint__IO_FILE_ptr(obj, *stdout.p());
    PrintF(c"\n".as_ptr(), rt::va!());
    obj
}

pub unsafe fn Runtime_HaveSameMap(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HaveSameMap(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HaveSameMap(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 2 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 2".as_ptr()));
        }
    }
    if IsSmi_Tagged_Object(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"!IsSmi(args[0])".as_ptr()));
        }
    }
    if IsSmi_Tagged_Object(RuntimeArguments::op_index(&raw const args, 1)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"!IsSmi(args[1])".as_ptr()));
        }
    }
    let obj1 =
        Cast_HeapObject_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    let obj2 =
        Cast_HeapObject_Object_Tagged(RuntimeArguments::op_index(&raw const args, 1), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(
            Isolate::heap(isolate),
            HeapObject::map(obj1.op_arrow()).base.base.op_eq_1_usize(HeapObject::map(obj2.op_arrow()).base.base),
        )
        .base
        .base,
    )
}

pub unsafe fn Runtime_InLargeObjectSpace(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_InLargeObjectSpace(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_InLargeObjectSpace(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsHeapObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsHeapObject(args[0])".as_ptr()));
        }
    }
    let obj =
        Cast_HeapObject_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(
            Isolate::heap(isolate),
            (!Heap::new_lo_space(Isolate::heap(isolate)).is_null()
                && LargeObjectSpace::Contains(
                    Heap::new_lo_space(Isolate::heap(isolate)) as *const LargeObjectSpace,
                    obj,
                ))
                || LargeObjectSpace::Contains(
                    Heap::code_lo_space(Isolate::heap(isolate)) as *const LargeObjectSpace,
                    obj,
                )
                || LargeObjectSpace::Contains(Heap::lo_space(Isolate::heap(isolate)) as *const LargeObjectSpace, obj),
        )
        .base
        .base,
    )
}

pub unsafe fn Runtime_HasElementsInALargeObjectSpace(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasElementsInALargeObjectSpace(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasElementsInALargeObjectSpace(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSArray(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSArray(args[0])".as_ptr()));
        }
    }
    let array =
        Cast_JSArray_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    let elements = JSObject::elements(array.op_arrow() as *const JSObject);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(
            Isolate::heap(isolate),
            (!Heap::new_lo_space(Isolate::heap(isolate)).is_null()
                && LargeObjectSpace::Contains(
                    Heap::new_lo_space(Isolate::heap(isolate)) as *const LargeObjectSpace,
                    elements.base,
                ))
                || LargeObjectSpace::Contains(
                    Heap::lo_space(Isolate::heap(isolate)) as *const LargeObjectSpace,
                    elements.base,
                ),
        )
        .base
        .base,
    )
}

pub unsafe fn Runtime_HasCowElements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasCowElements(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasCowElements(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSArray(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSArray(args[0])".as_ptr()));
        }
    }
    let array =
        Cast_JSArray_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    let elements = JSObject::elements(array.op_arrow() as *const JSObject);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), FixedArrayBase::IsCowArray(elements.op_arrow())).base.base,
    )
}

pub unsafe fn Runtime_InYoungGeneration(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_InYoungGeneration(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_InYoungGeneration(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    let obj = RuntimeArguments::op_index(&raw const args, 0);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), HeapLayout::InYoungGeneration(obj)).base.base,
    )
}

pub unsafe fn DisallowCodegenFromStringsCallback(
    context: Local_Context,
    source: Local_Value,
    is_code_kind: bool,
) -> ModifyCodeGenerationFromStringsResult {
    ModifyCodeGenerationFromStringsResult { codegen_allowed: false, modified_source: MaybeLocal_String_::new() }
}

pub unsafe fn DisallowCodegenFromStringsCallback_plain(
    p0: usize,
    p1: usize,
    p2: bool,
) -> ModifyCodeGenerationFromStringsResult {
    DisallowCodegenFromStringsCallback(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn Runtime_DisallowCodegenFromStrings(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DisallowCodegenFromStrings(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DisallowCodegenFromStrings(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsBoolean(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsBoolean(args[0])".as_ptr()));
        }
    }
    let flag = Boolean::ToBool(
        Cast_Boolean_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug())
            .op_arrow(),
        isolate,
    );
    let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
    crate::include::v8_isolate::Isolate::SetModifyCodeGenerationFromStringsCallback(
        v8_isolate,
        if flag { Some(DisallowCodegenFromStringsCallback_plain) } else { None },
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_RegexpHasBytecode(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_RegexpHasBytecode(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegexpHasBytecode(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 2 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 2".as_ptr()));
        }
    }
    if !IsJSRegExp(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSRegExp(args[0])".as_ptr()));
        }
    }
    if !IsBoolean(RuntimeArguments::op_index(&raw const args, 1)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsBoolean(args[1])".as_ptr()));
        }
    }
    let regexp = RuntimeArguments::at_JSRegExp(&raw const args, 0);
    let is_latin1 = Boolean::ToBool(RuntimeArguments::at_Boolean(&raw const args, 1).op_arrow().op_arrow(), isolate);
    let mut result: bool = false;
    if JSRegExp::has_data(regexp.op_arrow().op_arrow()) {
        let data = JSRegExp::data(regexp.op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate));
        if RegExpData::type_tag(data.op_arrow()) == reg_exp_data_type::IRREGEXP {
            result = IrRegExpData::has_bytecode(
                TrustedCast_IrRegExpData_RegExpData_Tagged(data, SourceLocation::CurrentIfDebug()).op_arrow(),
                is_latin1,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(Heap::ToBoolean(Isolate::heap(isolate), result).base.base)
}

pub unsafe fn Runtime_RegexpHasNativeCode(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_RegexpHasNativeCode(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegexpHasNativeCode(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 2 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 2".as_ptr()));
        }
    }
    if !IsJSRegExp(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSRegExp(args[0])".as_ptr()));
        }
    }
    if !IsBoolean(RuntimeArguments::op_index(&raw const args, 1)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsBoolean(args[1])".as_ptr()));
        }
    }
    let regexp = RuntimeArguments::at_JSRegExp(&raw const args, 0);
    let is_latin1 = Boolean::ToBool(RuntimeArguments::at_Boolean(&raw const args, 1).op_arrow().op_arrow(), isolate);
    let mut result: bool = false;
    if JSRegExp::has_data(regexp.op_arrow().op_arrow()) {
        let data = JSRegExp::data(regexp.op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate));
        if RegExpData::type_tag(data.op_arrow()) == reg_exp_data_type::IRREGEXP {
            result = IrRegExpData::has_code(
                TrustedCast_IrRegExpData_RegExpData_Tagged(data, SourceLocation::CurrentIfDebug()).op_arrow(),
                is_latin1,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(Heap::ToBoolean(Isolate::heap(isolate), result).base.base)
}

pub unsafe fn Runtime_RegexpQuickCheckRejects(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_RegexpQuickCheckRejects(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegexpQuickCheckRejects(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    if args.length() != 2 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 2".as_ptr()));
        }
    }
    if !IsJSRegExp(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSRegExp(args[0])".as_ptr()));
        }
    }
    if !IsString(RuntimeArguments::op_index(&raw const args, 1)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsString(args[1])".as_ptr()));
        }
    }
    let regexp = RuntimeArguments::at_JSRegExp(&raw const args, 0);
    let string = RuntimeArguments::at_String_(&raw const args, 1);
    if String_::length(string.op_arrow().op_arrow()) != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"string->length() == 1".as_ptr()));
        }
    }
    if !JSRegExp::has_data(regexp.op_arrow().op_arrow()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    let no_gc = DisallowGarbageCollection::new();
    let mut content = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut content, string.op_arrow().op_arrow(), &raw const no_gc);
    if !String__FlatContent::IsOneByte(&raw const content) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(
            Isolate::heap(isolate),
            RegExpData::QuickCheckRejects(
                JSRegExp::data(regexp.op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)).op_arrow(),
                String__FlatContent::ToOneByteVector(&raw const content),
                0,
            ),
        )
        .base
        .base,
    )
}

pub unsafe fn Runtime_RegexpTypeTag(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_RegexpTypeTag(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegexpTypeTag(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _shs = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSRegExp(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSRegExp(args[0])".as_ptr()));
        }
    }
    let regexp =
        Cast_JSRegExp_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    let mut type_str = std::ptr::null::<i8>();
    if JSRegExp::has_data(regexp.op_arrow()) {
        match RegExpData::type_tag(
            JSRegExp::data(regexp.op_arrow(), IsolateForSandbox::new_Isolate(isolate)).op_arrow(),
        ) {
            reg_exp_data_type::ATOM => {
                type_str = c"ATOM".as_ptr();
            }
            reg_exp_data_type::IRREGEXP => {
                type_str = c"IRREGEXP".as_ptr();
            }
            reg_exp_data_type::EXPERIMENTAL => {
                type_str = c"EXPERIMENTAL".as_ptr();
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    } else {
        type_str = c"NOT_COMPILED".as_ptr();
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            type_str,
            allocation_type::kYoung,
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_RegexpIsUnmodified(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_RegexpIsUnmodified(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegexpIsUnmodified(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _shs = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSRegExp(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSRegExp(args[0])".as_ptr()));
        }
    }
    let regexp = DirectHandle_JSRegExp::new_JSRegExp(RuntimeArguments::at_JSRegExp(&raw const args, 0));
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), RegExp::IsUnmodifiedRegExp(isolate, regexp)).base.base,
    )
}

pub unsafe fn Runtime_HasFastElements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasFastElements(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasFastElements(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = RuntimeArguments::at_JSObject(&raw const args, 0);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasFastElements(obj.op_arrow().op_arrow())).base.base,
    )
}

pub unsafe fn Runtime_HasSmiElements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasSmiElements(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasSmiElements(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = RuntimeArguments::at_JSObject(&raw const args, 0);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasSmiElements(obj.op_arrow().op_arrow())).base.base,
    )
}

pub unsafe fn Runtime_HasObjectElements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasObjectElements(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasObjectElements(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = RuntimeArguments::at_JSObject(&raw const args, 0);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasObjectElements(obj.op_arrow().op_arrow())).base.base,
    )
}

pub unsafe fn Runtime_HasSmiOrObjectElements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasSmiOrObjectElements(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasSmiOrObjectElements(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = RuntimeArguments::at_JSObject(&raw const args, 0);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasSmiOrObjectElements(obj.op_arrow().op_arrow())).base.base,
    )
}

pub unsafe fn Runtime_HasDoubleElements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasDoubleElements(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasDoubleElements(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = RuntimeArguments::at_JSObject(&raw const args, 0);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasDoubleElements(obj.op_arrow().op_arrow())).base.base,
    )
}

pub unsafe fn Runtime_HasHoleyElements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasHoleyElements(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasHoleyElements(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = RuntimeArguments::at_JSObject(&raw const args, 0);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasHoleyElements(obj.op_arrow().op_arrow())).base.base,
    )
}

pub unsafe fn Runtime_HasDictionaryElements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasDictionaryElements(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasDictionaryElements(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = RuntimeArguments::at_JSObject(&raw const args, 0);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasDictionaryElements(obj.op_arrow().op_arrow())).base.base,
    )
}

pub unsafe fn Runtime_HasPackedElements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasPackedElements(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasPackedElements(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = RuntimeArguments::at_JSObject(&raw const args, 0);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasPackedElements(obj.op_arrow().op_arrow())).base.base,
    )
}

pub unsafe fn Runtime_HasSloppyArgumentsElements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasSloppyArgumentsElements(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasSloppyArgumentsElements(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = RuntimeArguments::at_JSObject(&raw const args, 0);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasSloppyArgumentsElements(obj.op_arrow().op_arrow()))
            .base
            .base,
    )
}

pub unsafe fn Runtime_HasFastProperties(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasFastProperties(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasFastProperties(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj = RuntimeArguments::at_JSObject(&raw const args, 0);
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(
            Isolate::heap(isolate),
            JSReceiver::HasFastProperties(obj.op_arrow().op_arrow() as *const JSReceiver),
        )
        .base
        .base,
    )
}

pub unsafe fn Runtime_HasFixedBigInt64Elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasFixedBigInt64Elements(args, isolate).base.ptr()
}

pub unsafe fn Runtime_HasFixedBigUint64Elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasFixedBigUint64Elements(args, isolate).base.ptr()
}

pub unsafe fn Runtime_HasFixedFloat16Elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasFixedFloat16Elements(args, isolate).base.ptr()
}

pub unsafe fn Runtime_HasFixedFloat32Elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasFixedFloat32Elements(args, isolate).base.ptr()
}

pub unsafe fn Runtime_HasFixedFloat64Elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasFixedFloat64Elements(args, isolate).base.ptr()
}

pub unsafe fn Runtime_HasFixedInt16Elements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasFixedInt16Elements(args, isolate).base.ptr()
}

pub unsafe fn Runtime_HasFixedInt32Elements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasFixedInt32Elements(args, isolate).base.ptr()
}

pub unsafe fn Runtime_HasFixedInt8Elements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasFixedInt8Elements(args, isolate).base.ptr()
}

pub unsafe fn Runtime_HasFixedUint16Elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasFixedUint16Elements(args, isolate).base.ptr()
}

pub unsafe fn Runtime_HasFixedUint32Elements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasFixedUint32Elements(args, isolate).base.ptr()
}

pub unsafe fn Runtime_HasFixedUint8ClampedElements(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasFixedUint8ClampedElements(args, isolate).base.ptr()
}

pub unsafe fn Runtime_HasFixedUint8Elements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasFixedUint8Elements(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasFixedBigInt64Elements(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj =
        Cast_JSObject_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasFixedBigInt64Elements(obj.op_arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasFixedBigUint64Elements(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj =
        Cast_JSObject_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasFixedBigUint64Elements(obj.op_arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasFixedFloat16Elements(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj =
        Cast_JSObject_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasFixedFloat16Elements(obj.op_arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasFixedFloat32Elements(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj =
        Cast_JSObject_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasFixedFloat32Elements(obj.op_arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasFixedFloat64Elements(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj =
        Cast_JSObject_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasFixedFloat64Elements(obj.op_arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasFixedInt16Elements(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj =
        Cast_JSObject_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasFixedInt16Elements(obj.op_arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasFixedInt32Elements(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj =
        Cast_JSObject_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasFixedInt32Elements(obj.op_arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasFixedInt8Elements(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj =
        Cast_JSObject_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasFixedInt8Elements(obj.op_arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasFixedUint16Elements(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj =
        Cast_JSObject_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasFixedUint16Elements(obj.op_arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasFixedUint32Elements(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj =
        Cast_JSObject_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasFixedUint32Elements(obj.op_arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasFixedUint8ClampedElements(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj =
        Cast_JSObject_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasFixedUint8ClampedElements(obj.op_arrow())).base.base,
    )
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasFixedUint8Elements(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let obj =
        Cast_JSObject_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), JSObject::HasFixedUint8Elements(obj.op_arrow())).base.base,
    )
}

pub unsafe fn Runtime_IsConcatSpreadableProtector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsConcatSpreadableProtector(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsConcatSpreadableProtector(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), Protectors::IsIsConcatSpreadableLookupChainIntact(isolate)).base.base,
    )
}

pub unsafe fn Runtime_TypedArraySpeciesProtector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_TypedArraySpeciesProtector(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TypedArraySpeciesProtector(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), Protectors::IsTypedArraySpeciesLookupChainIntact(isolate)).base.base,
    )
}

pub unsafe fn Runtime_RegExpSpeciesProtector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_RegExpSpeciesProtector(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_RegExpSpeciesProtector(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), Protectors::IsRegExpSpeciesLookupChainIntact(isolate)).base.base,
    )
}

pub unsafe fn Runtime_PromiseSpeciesProtector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_PromiseSpeciesProtector(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PromiseSpeciesProtector(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), Protectors::IsPromiseSpeciesLookupChainIntact(isolate)).base.base,
    )
}

pub unsafe fn Runtime_ArraySpeciesProtector(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ArraySpeciesProtector(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ArraySpeciesProtector(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), Protectors::IsArraySpeciesLookupChainIntact(isolate)).base.base,
    )
}

pub unsafe fn Runtime_MapIteratorProtector(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_MapIteratorProtector(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_MapIteratorProtector(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), Protectors::IsMapIteratorLookupChainIntact(isolate)).base.base,
    )
}

pub unsafe fn Runtime_SetIteratorProtector(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SetIteratorProtector(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetIteratorProtector(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), Protectors::IsSetIteratorLookupChainIntact(isolate)).base.base,
    )
}

pub unsafe fn Runtime_StringIteratorProtector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringIteratorProtector(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringIteratorProtector(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), Protectors::IsStringIteratorLookupChainIntact(isolate)).base.base,
    )
}

pub unsafe fn Runtime_ArrayIteratorProtector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ArrayIteratorProtector(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ArrayIteratorProtector(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), Protectors::IsArrayIteratorLookupChainIntact(isolate)).base.base,
    )
}

pub unsafe fn Runtime_NoElementsProtector(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_NoElementsProtector(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NoElementsProtector(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), Protectors::IsNoElementsIntact(isolate)).base.base,
    )
}

pub unsafe fn Runtime_StringWrapperToPrimitiveProtector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringWrapperToPrimitiveProtector(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringWrapperToPrimitiveProtector(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), Protectors::IsStringWrapperToPrimitiveIntact(isolate)).base.base,
    )
}

pub unsafe fn Runtime_SerializeDeserializeNow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SerializeDeserializeNow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SerializeDeserializeNow(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // TODO(353971258): This function is not currently exposed to fuzzers.
    // Investigate if it should be.
    let _scope = rt::scoped(HandleScope::new(isolate));
    Snapshot::SerializeDeserializeAndVerifyForTesting(
        isolate,
        DirectHandle_Context::new_NativeContext(Isolate::native_context(isolate)),
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_HeapObjectVerify(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HeapObjectVerify(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HeapObjectVerify(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _shs = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    let object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    rt::check!(IsObject_1_usize(object.op_deref().base), V8_Fatal, c"IsObject(*object)");
    if IsHeapObject(object.op_deref()) {
        rt::check!(
            IsMap_Tagged_HeapObject(
                HeapObject::map(
                    Cast_HeapObject_Object_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow()
                )
                .base
            ),
            V8_Fatal,
            c"IsMap(Cast<HeapObject>(*object)->map())"
        );
    } else {
        rt::check!(IsSmi_Tagged_Object(object.op_deref()), V8_Fatal, c"IsSmi(*object)");
    }
    Tagged_Object::new_TaggedImpl_1_usize(Heap::ToBoolean(Isolate::heap(isolate), true).base.base)
}

pub unsafe fn Runtime_CompleteInobjectSlackTracking(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CompleteInobjectSlackTracking(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CompleteInobjectSlackTracking(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // TODO(353928347): This function is not currently exposed to fuzzers.
    // Investigate if it should be.
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[0])".as_ptr()));
        }
    }
    let object = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 0));
    MapUpdater::CompleteInobjectSlackTracking(
        isolate,
        HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_MajorGCForCompilerTesting(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_MajorGCForCompilerTesting(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_MajorGCForCompilerTesting(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !((*v8_flags.p()).allow_natives_syntax.to_bool()
        || (*v8_flags.p()).allow_natives_for_differential_fuzzing.to_bool())
    {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(
                c"Check failed: %s.".as_ptr(),
                rt::va!(c"v8_flags.allow_natives_syntax || v8_flags.allow_natives_for_differential_fuzzing".as_ptr()),
            );
        }
    }
    if args.length() != 0 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 0".as_ptr()));
        }
    }
    Heap::CollectGarbage(
        Isolate::heap(isolate),
        OLD_SPACE,
        garbage_collection_reason::kTesting,
        kNoGCCallbackFlags,
        PerformHeapLimitCheck::new(true),
        PerformIneffectiveMarkCompactCheck::new(true),
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_TurbofanStaticAssert(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_TurbofanStaticAssert(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TurbofanStaticAssert(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    // Always lowered to StaticAssert node in Turbofan, so we never get here in
    // compiled code.
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_AssertPeeled(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AssertPeeled(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AssertPeeled(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    // In Turbolev this is lowered to an AssertPeeled node that the loop peeler
    // removes when it peels the surrounding loop, so we never reach this in
    // compiled code once peeling fires.
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_AssertNotPeeled(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AssertNotPeeled(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AssertNotPeeled(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    // In Turbolev this is lowered to an AssertPeeled node that fails compilation
    // if the loop peeler peels the surrounding loop, so we never reach this in
    // compiled code unless the loop was (correctly) left unpeeled.
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_AssertEscapeAnalysisElided(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AssertEscapeAnalysisElided(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AssertEscapeAnalysisElided(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // Always removed during escape analysis in Turbolev, so we never get here in
    // compiled code (if it was elided). If it wasn't elided, we crash during
    // compile. In interpreter, we just return undefined.
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_IsBeingInterpreted(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsBeingInterpreted(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsBeingInterpreted(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    // Always lowered to false in Turbofan, so we never get here in compiled code.
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base)
}

pub unsafe fn Runtime_EnableCodeLoggingForTesting(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_EnableCodeLoggingForTesting(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_EnableCodeLoggingForTesting(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // The {NoopListener} currently does nothing on any callback, but reports
    // {true} on {is_listening_to_code_events()}. Feel free to add assertions to
    // any method to further test the code logging callbacks.
    if __RT_impl_Runtime_EnableCodeLoggingForTesting_noop_listener_guard.begin() {
        LeakyObject_NoopListener::ctor(__RT_impl_Runtime_EnableCodeLoggingForTesting_noop_listener.p());
        __RT_impl_Runtime_EnableCodeLoggingForTesting_noop_listener_guard.end();
    }
    WasmEngine::EnableCodeLogging(GetWasmEngine(), isolate);
    Logger::AddListener(
        Isolate::logger(isolate),
        LeakyObject_NoopListener::get(__RT_impl_Runtime_EnableCodeLoggingForTesting_noop_listener.p())
            as *mut LogEventListener,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

// The {NoopListener} currently does nothing on any callback, but reports
// {true} on {is_listening_to_code_events()}. Feel free to add assertions to
// any method to further test the code logging callbacks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener {
    pub base: LogEventListener,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener_vtable {
    pub destroy: unsafe fn(*mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener),
    pub delete: unsafe fn(*mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener),
    pub CodeCreateEvent: unsafe fn(
        *mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener,
        LogEventListener_CodeTag,
        usize,
        *const i8,
    ),
    pub CodeCreateEvent_2: unsafe fn(
        *mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener,
        LogEventListener_CodeTag,
        usize,
        usize,
    ),
    pub CodeCreateEvent_3: unsafe fn(
        *mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener,
        LogEventListener_CodeTag,
        usize,
        usize,
        usize,
    ),
    pub CodeCreateEvent_4: unsafe fn(
        *mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener,
        LogEventListener_CodeTag,
        usize,
        usize,
        usize,
        i32,
        i32,
    ),
    pub CodeCreateEvent_5: unsafe fn(
        *mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener,
        LogEventListener_CodeTag,
        *const WasmCode,
        Vector_const_i8,
        string_view,
        i32,
        i32,
    ),
    pub CallbackEvent: unsafe fn(*mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener, usize, usize),
    pub GetterCallbackEvent: unsafe fn(*mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener, usize, usize),
    pub SetterCallbackEvent: unsafe fn(*mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener, usize, usize),
    pub RegExpCodeCreateEvent:
        unsafe fn(*mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener, usize, usize, u32),
    pub CodeMoveEvent: unsafe fn(*mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener, usize, usize),
    pub BytecodeMoveEvent: unsafe fn(*mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener, usize, usize),
    pub SharedFunctionInfoMoveEvent:
        unsafe fn(*mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener, usize, usize),
    pub NativeContextMoveEvent:
        unsafe fn(*mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener, usize, usize),
    pub CodeMovingGCEvent: unsafe fn(*mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener),
    pub CodeDisableOptEvent: unsafe fn(*mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener, usize, usize),
    pub CodeDeoptEvent:
        unsafe fn(*mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener, usize, DeoptimizeKind, usize, i32),
    pub CodeDependencyChangeEvent:
        unsafe fn(*mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener, usize, usize, *const i8),
    pub WeakCodeClearEvent: unsafe fn(*mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener),
    pub is_listening_to_code_events: unsafe fn(*mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener) -> bool,
    pub allows_code_compaction: unsafe fn(*mut __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener) -> bool,
}

pub static __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener_VTABLE: rt::Const<(
    rt::VTable<__RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener_vtable {
        destroy: __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::dtor,
        delete: |p0| unsafe {
            __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CodeCreateEvent: |p0, p1, p2, p3| unsafe {
            __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::CodeCreateEvent(p0, p1, rt::same_bytes(p2), p3)
        },
        CodeCreateEvent_2: |p0, p1, p2, p3| unsafe {
            __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::CodeCreateEvent_DirectHandle_Name(
                p0,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        CodeCreateEvent_3: |p0, p1, p2, p3, p4| unsafe {
            __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__c88b1(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
        },
        CodeCreateEvent_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__70860(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4), p5, p6)
        },
        CodeCreateEvent_5: __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::CodeCreateEvent_WasmCode_ptr,
        CallbackEvent: |p0, p1, p2| unsafe {
            __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::CallbackEvent(p0, rt::same_bytes(p1), p2)
        },
        GetterCallbackEvent: |p0, p1, p2| unsafe {
            __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::GetterCallbackEvent(p0, rt::same_bytes(p1), p2)
        },
        SetterCallbackEvent: |p0, p1, p2| unsafe {
            __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::SetterCallbackEvent(p0, rt::same_bytes(p1), p2)
        },
        RegExpCodeCreateEvent: |p0, p1, p2, p3| unsafe {
            __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::RegExpCodeCreateEvent(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        CodeMoveEvent: |p0, p1, p2| unsafe {
            __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::CodeMoveEvent(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        BytecodeMoveEvent: |p0, p1, p2| unsafe {
            __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::BytecodeMoveEvent(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        SharedFunctionInfoMoveEvent:
            __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::SharedFunctionInfoMoveEvent,
        NativeContextMoveEvent: __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::NativeContextMoveEvent,
        CodeMovingGCEvent: __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::CodeMovingGCEvent,
        CodeDisableOptEvent: |p0, p1, p2| unsafe {
            __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::CodeDisableOptEvent(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        CodeDeoptEvent: |p0, p1, p2, p3, p4| unsafe {
            __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::CodeDeoptEvent(
                p0,
                rt::same_bytes(p1),
                p2,
                p3,
                p4,
            )
        },
        CodeDependencyChangeEvent: |p0, p1, p2, p3| unsafe {
            __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::CodeDependencyChangeEvent(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                p3,
            )
        },
        WeakCodeClearEvent: __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::WeakCodeClearEvent,
        is_listening_to_code_events:
            __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener::is_listening_to_code_events,
        allows_code_compaction: |p0| unsafe { LogEventListener::allows_code_compaction(p0 as *mut LogEventListener) },
    },
},));

impl __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: LogEventListener::new() };
        this.base.vptr =
            &raw const __RT_impl_Runtime_EnableCodeLoggingForTesting_NoopListener_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LogEventListener::dtor(this as *mut LogEventListener); }

    #[inline]
    pub unsafe fn CodeCreateEvent(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle_AbstractCode,
        name: *const i8,
    ) {
    }

    #[inline]
    pub unsafe fn CodeCreateEvent_DirectHandle_Name(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle_AbstractCode,
        name: DirectHandle_Name,
    ) {
    }

    #[inline]
    pub unsafe fn internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__c88b1(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle_AbstractCode,
        shared: DirectHandle_SharedFunctionInfo,
        script_name: DirectHandle_Name,
    ) {
    }

    #[inline]
    pub unsafe fn internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__70860(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle_AbstractCode,
        shared: DirectHandle_SharedFunctionInfo,
        script_name: DirectHandle_Name,
        line: i32,
        column: i32,
    ) {
    }

    #[inline]
    pub unsafe fn CodeCreateEvent_WasmCode_ptr(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: *const WasmCode,
        name: Vector_const_i8,
        source_url: string_view,
        code_offset: i32,
        script_id: i32,
    ) {
    }

    #[inline]
    pub unsafe fn CallbackEvent(this: *mut Self, name: DirectHandle_Name, entry_point: usize) {}

    #[inline]
    pub unsafe fn GetterCallbackEvent(this: *mut Self, name: DirectHandle_Name, entry_point: usize) {}

    #[inline]
    pub unsafe fn SetterCallbackEvent(this: *mut Self, name: DirectHandle_Name, entry_point: usize) {}

    #[inline]
    pub unsafe fn RegExpCodeCreateEvent(
        this: *mut Self,
        code: DirectHandle_AbstractCode,
        source: DirectHandle_String_,
        flags: Flags,
    ) {
    }

    #[inline]
    pub unsafe fn CodeMoveEvent(this: *mut Self, from: Tagged_InstructionStream, to: Tagged_InstructionStream) {}

    #[inline]
    pub unsafe fn BytecodeMoveEvent(this: *mut Self, from: Tagged_BytecodeArray, to: Tagged_BytecodeArray) {}

    #[inline]
    pub unsafe fn SharedFunctionInfoMoveEvent(this: *mut Self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn NativeContextMoveEvent(this: *mut Self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn CodeMovingGCEvent(this: *mut Self) {}

    #[inline]
    pub unsafe fn CodeDisableOptEvent(
        this: *mut Self,
        code: DirectHandle_AbstractCode,
        shared: DirectHandle_SharedFunctionInfo,
    ) {
    }

    #[inline]
    pub unsafe fn CodeDeoptEvent(
        this: *mut Self,
        code: DirectHandle_Code,
        kind: DeoptimizeKind,
        pc: usize,
        fp_to_sp_delta: i32,
    ) {
    }

    #[inline]
    pub unsafe fn CodeDependencyChangeEvent(
        this: *mut Self,
        code: Tagged_Code,
        shared: Tagged_SharedFunctionInfo,
        reason: *const i8,
    ) {
    }

    #[inline]
    pub unsafe fn WeakCodeClearEvent(this: *mut Self) {}

    #[inline]
    pub unsafe fn is_listening_to_code_events(this: *mut Self) -> bool { true }
}

pub static __RT_impl_Runtime_EnableCodeLoggingForTesting_noop_listener: rt::Global<LeakyObject_NoopListener> =
    rt::Global::zeroed();

pub static __RT_impl_Runtime_EnableCodeLoggingForTesting_noop_listener_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn Runtime_NewRegExpWithBacktrackLimit(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_NewRegExpWithBacktrackLimit(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewRegExpWithBacktrackLimit(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 3 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 3".as_ptr()));
        }
    }
    if !IsString(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsString(args[0])".as_ptr()));
        }
    }
    if !IsString(RuntimeArguments::op_index(&raw const args, 1)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsString(args[1])".as_ptr()));
        }
    }
    if !IsSmi_Tagged_Object(RuntimeArguments::op_index(&raw const args, 2)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsSmi(args[2])".as_ptr()));
        }
    }
    let pattern = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let flags_string = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 1));
    let backtrack_limit = RuntimeArguments::smi_value_at(&raw const args, 2);
    if backtrack_limit < 0 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"backtrack_limit >= 0".as_ptr()));
        }
    }
    let mut maybe_flags = JSRegExp::FlagsFromString(isolate, flags_string);
    if !maybe_flags.base.base.base.base.base.has_value() {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"maybe_flags.has_value()".as_ptr()));
        }
    }
    let flags = *optional_Flags_Flag_u32::value(&raw mut maybe_flags);
    let mut result__ = DirectHandle_JSRegExp::new();
    let isolate__ = isolate;
    if !JSRegExp::New(isolate, pattern, flags, backtrack_limit as u32).To_JSRegExp(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn Runtime_Is64Bit(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_Is64Bit(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_Is64Bit(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(Heap::ToBoolean(Isolate::heap(isolate), kSystemPointerSize == 8).base.base)
}

pub unsafe fn Runtime_BigIntMaxBits(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_BigIntMaxBits(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BigIntMaxBits(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    FactoryBase_Factory::NewNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, BigIntBase::kMaxBits as f64)
        .op_deref()
        .base
}

pub unsafe fn Runtime_IsSameHeapObject(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsSameHeapObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsSameHeapObject(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 2 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 2".as_ptr()));
        }
    }
    if !IsHeapObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsHeapObject(args[0])".as_ptr()));
        }
    }
    if !IsHeapObject(RuntimeArguments::op_index(&raw const args, 1)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsHeapObject(args[1])".as_ptr()));
        }
    }
    let obj1 = DirectHandle_HeapObject::new_HeapObject(RuntimeArguments::at_HeapObject(&raw const args, 0));
    let obj2 = DirectHandle_HeapObject::new_HeapObject(RuntimeArguments::at_HeapObject(&raw const args, 1));
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(
            Isolate::heap(isolate),
            HeapObject::address(obj1.op_arrow().op_arrow().op_arrow())
                == HeapObject::address(obj2.op_arrow().op_arrow().op_arrow()),
        )
        .base
        .base,
    )
}

pub unsafe fn Runtime_IsSharedString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsSharedString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsSharedString(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsHeapObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsHeapObject(args[0])".as_ptr()));
        }
    }
    let obj = DirectHandle_HeapObject::new_HeapObject(RuntimeArguments::at_HeapObject(&raw const args, 0));
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(
            Isolate::heap(isolate),
            IsString_Tagged_HeapObject(obj.op_deref())
                && String_::IsShared(
                    Cast_String__HeapObject_DirectHandle(obj, SourceLocation::CurrentIfDebug())
                        .op_arrow()
                        .op_arrow()
                        .op_arrow(),
                ),
        )
        .base
        .base,
    )
}

pub unsafe fn Runtime_IsInWritableSharedSpace(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsInWritableSharedSpace(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsInWritableSharedSpace(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsHeapObject(RuntimeArguments::op_index(&raw const args, 0)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    let obj = DirectHandle_HeapObject::new_HeapObject(RuntimeArguments::at_HeapObject(&raw const args, 0));
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), HeapLayout::InWritableSharedSpace(obj.op_deref())).base.base,
    )
}

pub unsafe fn Runtime_ShareObject(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ShareObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ShareObject(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !(*v8_flags.p()).shared_heap.to_bool() {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"v8_flags.shared_heap".as_ptr()));
        }
    }
    if !(*v8_flags.p()).shared_strings.to_bool() {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"v8_flags.shared_strings".as_ptr()));
        }
    }
    if IsSmi_Tagged_Object(RuntimeArguments::op_index(&raw const args, 0)) {
        return RuntimeArguments::op_index(&raw const args, 0);
    }
    if !IsHeapObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsHeapObject(args[0])".as_ptr()));
        }
    }
    let obj = RuntimeArguments::at_HeapObject(&raw const args, 0);
    let should_throw: ShouldThrow = if (*v8_flags.p()).fuzzing.to_bool() { kDontThrow } else { kThrowOnError };
    let maybe_shared = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(
        crate::src::objects::objects::Object::Share_HeapObject_Handle(isolate, obj, should_throw),
    );
    let mut shared = DirectHandle_Object::new();
    if !maybe_shared.ToHandle_Object(&raw mut shared) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"maybe_shared.ToHandle(&shared)".as_ptr()));
        }
    }
    shared.op_deref()
}

pub unsafe fn Runtime_IsInPlaceInternalizableString(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsInPlaceInternalizableString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsInPlaceInternalizableString(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsHeapObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsHeapObject(args[0])".as_ptr()));
        }
    }
    let obj = DirectHandle_HeapObject::new_HeapObject(RuntimeArguments::at_HeapObject(&raw const args, 0));
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(
            Isolate::heap(isolate),
            IsString_Tagged_HeapObject(obj.op_deref())
                && String_::IsInPlaceInternalizable_Tagged_String_(Cast_String__HeapObject_Tagged(
                    obj.op_deref(),
                    SourceLocation::CurrentIfDebug(),
                )),
        )
        .base
        .base,
    )
}

pub unsafe fn Runtime_IsInternalizedString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsInternalizedString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsInternalizedString(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsHeapObject(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsHeapObject(args[0])".as_ptr()));
        }
    }
    let obj = DirectHandle_HeapObject::new_HeapObject(RuntimeArguments::at_HeapObject(&raw const args, 0));
    Tagged_Object::new_TaggedImpl_1_usize(
        Heap::ToBoolean(Isolate::heap(isolate), IsInternalizedString_Tagged_HeapObject(obj.op_deref())).base.base,
    )
}

pub unsafe fn Runtime_StringToCString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringToCString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringToCString(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsString(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsString(args[0])".as_ptr()));
        }
    }
    let string = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let mut output_length: usize = 0;
    let mut bytes = String_::ToCString(string.op_arrow().op_arrow().op_arrow(), &raw mut output_length);
    let _bytes = rt::guard(&raw mut bytes);
    let result = DirectHandle_JSArrayBuffer::new_JSArrayBuffer(
        Factory::NewJSArrayBufferAndBackingStore(
            Isolate::factory(isolate),
            output_length,
            InitializedFlag::new(false),
            allocation_type::kYoung,
        )
        .ToHandleChecked(),
    );
    rt::memcpy(
        JSArrayBuffer::backing_store(result.op_arrow().op_arrow().op_arrow()),
        bytes.get() as *const rt::c_void,
        output_length,
    );
    Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
}

pub unsafe fn Runtime_StringUtf8Value(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringUtf8Value(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringUtf8Value(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsString(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsString(args[0])".as_ptr()));
        }
    }
    let string = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
    let mut value = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(
        &raw mut value,
        v8_isolate,
        Local_Value::new_String_(Utils::ToLocal_DirectHandle_String_(string)),
    );
    let _value = rt::guard(&raw mut value);
    let result = DirectHandle_JSArrayBuffer::new_JSArrayBuffer(
        Factory::NewJSArrayBufferAndBackingStore(
            Isolate::factory(isolate),
            String__Utf8Value::length(&raw const value),
            InitializedFlag::new(false),
            allocation_type::kYoung,
        )
        .ToHandleChecked(),
    );
    rt::memcpy(
        JSArrayBuffer::backing_store(result.op_arrow().op_arrow().op_arrow()),
        String__Utf8Value::op_deref(&raw mut value) as *const rt::c_void,
        String__Utf8Value::length(&raw const value),
    );
    Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
}

pub unsafe fn Runtime_SharedGC(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SharedGC(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SharedGC(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if !Isolate::has_shared_space(isolate) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"isolate->has_shared_space()".as_ptr()));
        }
    }
    Heap::CollectGarbageShared(
        Isolate::heap(isolate),
        Isolate::main_thread_local_heap(isolate),
        garbage_collection_reason::kTesting,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_GetWeakCollectionSize(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetWeakCollectionSize(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetWeakCollectionSize(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSWeakCollection(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSWeakCollection(args[0])".as_ptr()));
        }
    }
    let collection =
        DirectHandle_JSWeakCollection::new_JSWeakCollection(RuntimeArguments::at_JSWeakCollection(&raw const args, 0));
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(HashTableBase::NumberOfElements(
            &raw const (*Cast_EphemeronHashTable_Object_Tagged(
                JSWeakCollection::table(collection.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow())
            .base
            .base
            .base,
        ) as i32)
        .base,
    )
}

pub unsafe fn Runtime_SetPriorityBestEffort(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SetPriorityBestEffort(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetPriorityBestEffort(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Isolate::SetPriority(isolate, isolate_priority::kBestEffort);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_SetPriorityUserVisible(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SetPriorityUserVisible(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetPriorityUserVisible(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Isolate::SetPriority(isolate, isolate_priority::kUserVisible);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_SetPriorityUserBlocking(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SetPriorityUserBlocking(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetPriorityUserBlocking(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    Isolate::SetPriority(isolate, isolate_priority::kUserBlocking);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_IsEfficiencyModeEnabled(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsEfficiencyModeEnabled(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsEfficiencyModeEnabled(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    if Isolate::EfficiencyModeEnabled(isolate) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base)
}

pub unsafe fn Runtime_IsUndefinedDoubleEnabled(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsUndefinedDoubleEnabled(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsUndefinedDoubleEnabled(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base)
}

pub unsafe fn Runtime_SetBatterySaverMode(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SetBatterySaverMode(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetBatterySaverMode(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if RuntimeArguments::at_Object(&raw const args, 0)
        .op_deref()
        .base
        .op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base)
    {
        Isolate::set_battery_saver_mode_enabled(isolate, true);
    } else {
        Isolate::set_battery_saver_mode_enabled(isolate, false);
    }
    // If the override flag is set changing the mode has no effect.
    if (*v8_flags.p()).battery_saver_mode.value().base.base.base.base.base.has_value() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base)
}

pub unsafe fn Runtime_IsWasmTieringPredictable(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsWasmTieringPredictable(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsWasmTieringPredictable(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let single_isolate: bool = *g_num_isolates_for_testing.p() == 1;
    let stress_deopt: bool = (*v8_flags.p()).deopt_every_n_times.to_i32() > 0;
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(single_isolate && !stress_deopt).base.base.base,
    )
}

pub unsafe fn Runtime_GetFeedback(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetFeedback(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetFeedback(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    let function_object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    if !IsJSFunction(function_object.op_deref()) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSFunction(*function_object)".as_ptr()));
        }
    }
    let function = Cast_JSFunction_Object_DirectHandle(function_object, SourceLocation::CurrentIfDebug());
    let has_feedback_vector = JSFunction::has_feedback_vector(function.op_arrow().op_arrow().op_arrow());
    let has_bytecode_array =
        SharedFunctionInfo::HasBytecodeArray(JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow());
    if !(has_feedback_vector || has_bytecode_array) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"has_feedback_vector || has_bytecode_array".as_ptr()));
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_ArrayBufferDetachForceWasm(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ArrayBufferDetachForceWasm(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ArrayBufferDetachForceWasm(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let array_buffer = Cast_JSArrayBuffer_Object_Handle(
        RuntimeArguments::at_Object(&raw const args, 0),
        SourceLocation::CurrentIfDebug(),
    );
    let kForceForWasmMemory: bool = true;
    if JSArrayBuffer::Detach(
        DirectHandle_JSArrayBuffer::new_JSArrayBuffer(array_buffer),
        kForceForWasmMemory,
        DirectHandle_Object::new_Object(RuntimeArguments::atOrUndefined(&raw const args, isolate, 1)),
    )
    .IsEmpty()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

// Parses one or two arguments from Smis into ArgType.
// Returns false if the arguments were not Smis and true otherwise.
pub unsafe fn ParseArgumentsForTablePrinter_u32(
    args: *const RuntimeArguments,
    isolate: *mut Isolate,
    arg1: *mut u32,
    arg2: *mut u32,
) -> bool {
    if (*args).length() > 2 {
        return false;
    }
    if (*args).length() == 1 {
        let mut smi = Tagged_Smi::new();
        if !TryCast_Smi_Object_Tagged(RuntimeArguments::op_index(args, 0), &raw mut smi) {
            return false;
        }
        *arg1 = Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(smi.base)) as u32;
        *arg2 = Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(smi.base)).wrapping_add(1) as u32;
    } else if (*args).length() == 2 {
        let mut smi = Tagged_Smi::new();
        if !TryCast_Smi_Object_Tagged(RuntimeArguments::op_index(args, 0), &raw mut smi) {
            return false;
        }
        *arg1 = Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(smi.base)) as u32;
        if !TryCast_Smi_Object_Tagged(RuntimeArguments::op_index(args, 1), &raw mut smi) {
            return false;
        }
        *arg2 = Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(smi.base)) as u32;
    }
    true
}

pub unsafe fn ParseArgumentsForTablePrinter_CppHeapPointerTag(
    args: *const RuntimeArguments,
    isolate: *mut Isolate,
    arg1: *mut CppHeapPointerTag,
    arg2: *mut CppHeapPointerTag,
) -> bool {
    if (*args).length() > 2 {
        return false;
    }
    if (*args).length() == 1 {
        let mut smi = Tagged_Smi::new();
        if !TryCast_Smi_Object_Tagged(RuntimeArguments::op_index(args, 0), &raw mut smi) {
            return false;
        }
        *arg1 = Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(smi.base)) as CppHeapPointerTag;
        *arg2 = Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(smi.base)).wrapping_add(1) as CppHeapPointerTag;
    } else if (*args).length() == 2 {
        let mut smi = Tagged_Smi::new();
        if !TryCast_Smi_Object_Tagged(RuntimeArguments::op_index(args, 0), &raw mut smi) {
            return false;
        }
        *arg1 = Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(smi.base)) as CppHeapPointerTag;
        if !TryCast_Smi_Object_Tagged(RuntimeArguments::op_index(args, 1), &raw mut smi) {
            return false;
        }
        *arg2 = Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(smi.base)) as CppHeapPointerTag;
    }
    true
}

pub unsafe fn ParseArgumentsForTablePrinter_ExternalPointerTag(
    args: *const RuntimeArguments,
    isolate: *mut Isolate,
    arg1: *mut ExternalPointerTag,
    arg2: *mut ExternalPointerTag,
) -> bool {
    if (*args).length() > 2 {
        return false;
    }
    if (*args).length() == 1 {
        let mut smi = Tagged_Smi::new();
        if !TryCast_Smi_Object_Tagged(RuntimeArguments::op_index(args, 0), &raw mut smi) {
            return false;
        }
        *arg1 = Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(smi.base)) as ExternalPointerTag;
        *arg2 = Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(smi.base)).wrapping_add(1) as ExternalPointerTag;
    } else if (*args).length() == 2 {
        let mut smi = Tagged_Smi::new();
        if !TryCast_Smi_Object_Tagged(RuntimeArguments::op_index(args, 0), &raw mut smi) {
            return false;
        }
        *arg1 = Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(smi.base)) as ExternalPointerTag;
        if !TryCast_Smi_Object_Tagged(RuntimeArguments::op_index(args, 1), &raw mut smi) {
            return false;
        }
        *arg2 = Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(smi.base)) as ExternalPointerTag;
    }
    true
}

pub unsafe fn local_PrintCppHeapPointerTableImpl_Lambda_Isolate_ptr_u32_u32_Lambda_2560_30f27(
    isolate: *mut Isolate,
    min_handle: u32,
    max_handle: u32,
    entry_filter: __RT_impl_Runtime_DebugPrintCppHeapPointerTable_Lambda,
) {
    PrintF(c"CppHeapPointerTable:\n".as_ptr(), rt::va!());
    PrintF(c"Object printing not enabled.\n".as_ptr(), rt::va!());
}

pub unsafe fn local_PrintCppHeapPointerTableImpl_Lambda_Isolate_ptr_u32_u32_Lambda_2560_08fc1(
    isolate: *mut Isolate,
    min_handle: u32,
    max_handle: u32,
    entry_filter: __RT_impl_Runtime_DebugPrintCppHeapPointerTableFilterTag_Lambda,
) {
    PrintF(c"CppHeapPointerTable:\n".as_ptr(), rt::va!());
    PrintF(c"Object printing not enabled.\n".as_ptr(), rt::va!());
}

pub unsafe fn local_PrintExternalPointerTableImpl_Lambda_Isolate_ptr_u32_u32_Lambda_2579_390fe(
    isolate: *mut Isolate,
    min_handle: u32,
    max_handle: u32,
    entry_filter: __RT_impl_Runtime_DebugPrintExternalPointerTable_Lambda,
) {
    PrintF(c"ExternalPointerTable:\n".as_ptr(), rt::va!());
    PrintF(c"Object printing not enabled.\n".as_ptr(), rt::va!());
}

pub unsafe fn local_PrintExternalPointerTableImpl_Lambda_Isolate_ptr_u32_u32_Lambda_2579_0e7d3(
    isolate: *mut Isolate,
    min_handle: u32,
    max_handle: u32,
    entry_filter: __RT_impl_Runtime_DebugPrintExternalPointerTableFilterTag_Lambda,
) {
    PrintF(c"ExternalPointerTable:\n".as_ptr(), rt::va!());
    PrintF(c"Object printing not enabled.\n".as_ptr(), rt::va!());
}

pub unsafe fn Runtime_DebugPrintCppHeapPointerTable(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugPrintCppHeapPointerTable(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugPrintCppHeapPointerTable(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let mut min_handle: u32 = u32::MIN;
    let mut max_handle: u32 = u32::MAX;
    if !ParseArgumentsForTablePrinter_u32(&raw const args, isolate, &raw mut min_handle, &raw mut max_handle) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    local_PrintCppHeapPointerTableImpl_Lambda_Isolate_ptr_u32_u32_Lambda_2560_30f27(
        isolate,
        min_handle,
        max_handle,
        __RT_impl_Runtime_DebugPrintCppHeapPointerTable_Lambda { _empty: 0 },
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_DebugPrintCppHeapPointerTable_Lambda {
    pub _empty: u8,
}

pub unsafe fn Runtime_DebugPrintCppHeapPointerTableFilterTag(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugPrintCppHeapPointerTableFilterTag(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugPrintCppHeapPointerTableFilterTag(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let min_handle: u32 = u32::MIN;
    let max_handle: u32 = u32::MAX;
    let mut min_tag: CppHeapPointerTag = cpp_heap_pointer_tag::kFirstTag;
    let mut max_tag: CppHeapPointerTag = cpp_heap_pointer_tag::kLastTag;
    if !ParseArgumentsForTablePrinter_CppHeapPointerTag(&raw const args, isolate, &raw mut min_tag, &raw mut max_tag) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    local_PrintCppHeapPointerTableImpl_Lambda_Isolate_ptr_u32_u32_Lambda_2560_08fc1(
        isolate,
        min_handle,
        max_handle,
        __RT_impl_Runtime_DebugPrintCppHeapPointerTableFilterTag_Lambda { min_tag, max_tag },
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_DebugPrintCppHeapPointerTableFilterTag_Lambda {
    pub min_tag: CppHeapPointerTag,
    pub max_tag: CppHeapPointerTag,
}

pub unsafe fn Runtime_DebugPrintExternalPointerTable(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugPrintExternalPointerTable(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugPrintExternalPointerTable(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let mut min_handle: u32 = u32::MIN;
    let mut max_handle: u32 = u32::MAX;
    if !ParseArgumentsForTablePrinter_u32(&raw const args, isolate, &raw mut min_handle, &raw mut max_handle) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    local_PrintExternalPointerTableImpl_Lambda_Isolate_ptr_u32_u32_Lambda_2579_390fe(
        isolate,
        min_handle,
        max_handle,
        __RT_impl_Runtime_DebugPrintExternalPointerTable_Lambda { _empty: 0 },
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_DebugPrintExternalPointerTable_Lambda {
    pub _empty: u8,
}

pub unsafe fn Runtime_DebugPrintExternalPointerTableFilterTag(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DebugPrintExternalPointerTableFilterTag(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DebugPrintExternalPointerTableFilterTag(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let min_handle: u32 = u32::MIN;
    let max_handle: u32 = u32::MAX;
    let mut min_tag: ExternalPointerTag = kFirstExternalPointerTag;
    let mut max_tag: ExternalPointerTag = kLastExternalPointerTag;
    if !ParseArgumentsForTablePrinter_ExternalPointerTag(&raw const args, isolate, &raw mut min_tag, &raw mut max_tag) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    local_PrintExternalPointerTableImpl_Lambda_Isolate_ptr_u32_u32_Lambda_2579_0e7d3(
        isolate,
        min_handle,
        max_handle,
        __RT_impl_Runtime_DebugPrintExternalPointerTableFilterTag_Lambda { min_tag, max_tag },
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_DebugPrintExternalPointerTableFilterTag_Lambda {
    pub min_tag: ExternalPointerTag,
    pub max_tag: ExternalPointerTag,
}

pub unsafe fn Runtime_GetHoleNaNUpper(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetHoleNaNUpper(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetHoleNaNUpper(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 0 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 0".as_ptr()));
        }
    }
    FactoryBase_Factory::NewNumberFromUint_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, kHoleNanUpper32)
        .op_deref()
        .base
}

pub unsafe fn Runtime_GetHoleNaNLower(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetHoleNaNLower(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetHoleNaNLower(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 0 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 0".as_ptr()));
        }
    }
    FactoryBase_Factory::NewNumberFromUint_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, kHoleNanLower32)
        .op_deref()
        .base
}

pub unsafe fn Runtime_GetHoleNaN(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetHoleNaN(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetHoleNaN(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 0 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 0".as_ptr()));
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::NewHeapNumberFromBits_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            kHoleNanInt64,
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_GetUndefinedNaN(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetUndefinedNaN(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetUndefinedNaN(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 0 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 0".as_ptr()));
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::NewHeapNumberFromBits_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            kUndefinedNanInt64,
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_GetBytecode(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetBytecode(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetBytecode(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsJSFunction(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSFunction(args[0])".as_ptr()));
        }
    }
    let function = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    let shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
        JSFunction::shared(function.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    if !SharedFunctionInfo::HasBytecodeArray(shared.op_arrow().op_arrow().op_arrow()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    let bytecode_array = DirectHandle_BytecodeArray::new_Tagged_BytecodeArray(
        SharedFunctionInfo::GetBytecodeArray_Isolate(shared.op_arrow().op_arrow().op_arrow(), isolate),
        isolate,
    );
    if (*v8_flags.p()).print_bytecode.to_bool() {
        PrintF(c"%%GetBytecode:\n".as_ptr(), rt::va!());
        rt::large!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os = rt::guard(os);
        BytecodeArray::Disassemble(bytecode_array.op_arrow().op_arrow().op_arrow(), os as *mut ostream);
        ostream::__Cr_op_shl_fn_54236(os as *mut ostream, Some(flush_i8_char_traits_i8));
    }
    let length = BytecodeArray::length(bytecode_array.op_arrow().op_arrow().op_arrow());
    let bytecode_buffer: Handle_JSArrayBuffer = Factory::NewJSArrayBufferAndBackingStore(
        Isolate::factory(isolate),
        length as usize,
        InitializedFlag::new(false),
        allocation_type::kYoung,
    )
    .ToHandleChecked();
    rt::memcpy(
        JSArrayBuffer::backing_store(bytecode_buffer.op_arrow().op_arrow()),
        BytecodeArray::GetFirstBytecodeAddress(bytecode_array.op_arrow().op_arrow().op_arrow()) as *const rt::c_void,
        length as usize,
    );
    let constant_pool = DirectHandle_TrustedFixedArray::new_Tagged_TrustedFixedArray(
        BytecodeArray::constant_pool(bytecode_array.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    let cp_length = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
        &raw const (*constant_pool.op_arrow().op_arrow().op_arrow()).base.base,
    ));
    let constant_pool_array = Factory::NewJSArray(
        Isolate::factory(isolate),
        cp_length as i32,
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    );
    for i in 0..cp_length {
        let value = Handle_Object::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_bb52::get(constant_pool.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_bb52, i),
            isolate,
        );
        let isolate__ = isolate;
        if crate::src::objects::objects::Object::SetElement(
            isolate,
            DirectHandle_JSAny::new_JSArray(constant_pool_array),
            i,
            DirectHandle_Object::new_Object(value),
            kThrowOnError,
        )
        .IsEmpty()
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
    }
    let handler_table = DirectHandle_TrustedByteArray::new_Tagged_TrustedByteArray(
        BytecodeArray::handler_table(bytecode_array.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    let ht_length = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
        &raw const (*handler_table.op_arrow().op_arrow().op_arrow()).base.base,
    )) as usize;
    let handler_table_buffer: Handle_JSArrayBuffer = Factory::NewJSArrayBufferAndBackingStore(
        Isolate::factory(isolate),
        ht_length,
        InitializedFlag::new(false),
        allocation_type::kYoung,
    )
    .ToHandleChecked();
    rt::memcpy(
        JSArrayBuffer::backing_store(handler_table_buffer.op_arrow().op_arrow()),
        PrimitiveArrayBase_TrustedByteArray_4388::begin(
            handler_table.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
        ) as *const rt::c_void,
        ht_length,
    );
    let result = Factory::NewJSObject(
        Isolate::factory(isolate),
        DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    JSObject::AddProperty(
        isolate,
        DirectHandle_JSObject::new_JSObject(result),
        c"bytecode".as_ptr(),
        DirectHandle_Object::new_JSArrayBuffer(bytecode_buffer),
        NONE,
    );
    JSObject::AddProperty(
        isolate,
        DirectHandle_JSObject::new_JSObject(result),
        c"constant_pool".as_ptr(),
        DirectHandle_Object::new_JSArray(constant_pool_array),
        NONE,
    );
    JSObject::AddProperty(
        isolate,
        DirectHandle_JSObject::new_JSObject(result),
        c"handler_table".as_ptr(),
        DirectHandle_Object::new_JSArrayBuffer(handler_table_buffer),
        NONE,
    );
    JSObject::AddProperty(
        isolate,
        DirectHandle_JSObject::new_JSObject(result),
        c"frame_size".as_ptr(),
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            BytecodeArray::frame_size(bytecode_array.op_arrow().op_arrow().op_arrow()),
        )),
        NONE,
    );
    JSObject::AddProperty(
        isolate,
        DirectHandle_JSObject::new_JSObject(result),
        c"parameter_count".as_ptr(),
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            BytecodeArray::parameter_count(bytecode_array.op_arrow().op_arrow().op_arrow()) as i32,
        )),
        NONE,
    );
    JSObject::AddProperty(
        isolate,
        DirectHandle_JSObject::new_JSObject(result),
        c"max_arguments".as_ptr(),
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            BytecodeArray::max_arguments(bytecode_array.op_arrow().op_arrow().op_arrow()) as i32,
        )),
        NONE,
    );
    JSObject::AddProperty(
        isolate,
        DirectHandle_JSObject::new_JSObject(result),
        c"incoming_new_target_or_generator_register".as_ptr(),
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            BytecodeArray::incoming_new_target_or_generator_register(bytecode_array.op_arrow().op_arrow().op_arrow())
                .index(),
        )),
        NONE,
    );
    Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
}

pub unsafe fn Runtime_InstallBytecode(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_InstallBytecode(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_InstallBytecode(args: RuntimeArguments, mut isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 2 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 2".as_ptr()));
        }
    }
    if !IsJSFunction(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSFunction(args[0])".as_ptr()));
        }
    }
    if !IsJSObject(RuntimeArguments::op_index(&raw const args, 1)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSObject(args[1])".as_ptr()));
        }
    }
    let function = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    let mut input = RuntimeArguments::at_JSObject(&raw const args, 1);
    let GetIntProperty = __RT_impl_Runtime_InstallBytecode_Lambda { isolate: &raw mut isolate, input: &raw mut input };
    let mut bytecode_obj = Handle_Object::new();
    let isolate__ = isolate;
    if !JSReceiver::GetProperty(isolate, DirectHandle_JSReceiver::new_JSObject(input), c"bytecode".as_ptr())
        .To_Object(&raw mut bytecode_obj)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    if !IsJSArrayBuffer(bytecode_obj.op_deref()) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSArrayBuffer(*bytecode_obj)".as_ptr()));
        }
    }
    let bytecode_buffer = Cast_JSArrayBuffer_Object_Handle(bytecode_obj, SourceLocation::CurrentIfDebug());
    let mut cp_obj = Handle_Object::new();
    let isolate___2 = isolate;
    if !JSReceiver::GetProperty(isolate, DirectHandle_JSReceiver::new_JSObject(input), c"constant_pool".as_ptr())
        .To_Object(&raw mut cp_obj)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    if !IsJSArray(cp_obj.op_deref()) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSArray(*cp_obj)".as_ptr()));
        }
    }
    let cp_array = Cast_JSArray_Object_Handle(cp_obj, SourceLocation::CurrentIfDebug());
    let cp_length = Smi::ToUInt(JSArray::length(cp_array.op_arrow().op_arrow()).base);
    let constant_pool =
        DirectHandle_TrustedFixedArray::new_TrustedFixedArray(FactoryBase_Factory::NewTrustedFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            cp_length,
            allocation_type::kTrusted,
        ));
    for i in 0..cp_length {
        let mut val = Handle_Object::new();
        let isolate___3 = isolate;
        if !JSReceiver::GetElement(isolate, DirectHandle_JSReceiver::new_JSArray(cp_array), i).To_Object(&raw mut val) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        TaggedArrayBase_bb52::set(
            constant_pool.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_bb52,
            i,
            val.op_deref(),
            TaggedArrayBase_bb52::kDefaultMode,
        );
    }
    let mut ht_obj = Handle_Object::new();
    let isolate___4 = isolate;
    if !JSReceiver::GetProperty(isolate, DirectHandle_JSReceiver::new_JSObject(input), c"handler_table".as_ptr())
        .To_Object(&raw mut ht_obj)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
        );
    }
    if !IsJSArrayBuffer(ht_obj.op_deref()) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSArrayBuffer(*ht_obj)".as_ptr()));
        }
    }
    let ht_buffer = Cast_JSArrayBuffer_Object_Handle(ht_obj, SourceLocation::CurrentIfDebug());
    let ht_length = JSArrayBuffer::byte_length(ht_buffer.op_arrow().op_arrow()) as u32;
    let ht_data = JSArrayBuffer::backing_store(ht_buffer.op_arrow().op_arrow()) as *mut u8;
    let handler_table = DirectHandle_TrustedByteArray::new_TrustedByteArray(FactoryBase_Factory::NewTrustedByteArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ht_length,
        allocation_type::kTrusted,
    ));
    rt::memcpy(
        PrimitiveArrayBase_TrustedByteArray_4388::begin(
            handler_table.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
        ) as *mut rt::c_void,
        ht_data as *const rt::c_void,
        ht_length as usize,
    );
    let mut frame_size: i32 = 0;
    let isolate___5 = isolate;
    if !Maybe_i32::To(
        &__RT_impl_Runtime_InstallBytecode_Lambda::call(&raw const GetIntProperty, c"frame_size".as_ptr()),
        &raw mut frame_size,
    ) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
        );
    }
    let mut parameter_count: i32 = 0;
    let isolate___6 = isolate;
    if !Maybe_i32::To(
        &__RT_impl_Runtime_InstallBytecode_Lambda::call(&raw const GetIntProperty, c"parameter_count".as_ptr()),
        &raw mut parameter_count,
    ) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___6).exception().base.base.base,
        );
    }
    let mut max_arguments: i32 = 0;
    let isolate___7 = isolate;
    if !Maybe_i32::To(
        &__RT_impl_Runtime_InstallBytecode_Lambda::call(&raw const GetIntProperty, c"max_arguments".as_ptr()),
        &raw mut max_arguments,
    ) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___7).exception().base.base.base,
        );
    }
    let mut incoming_reg_index: i32 = 0;
    let isolate___8 = isolate;
    if !Maybe_i32::To(
        &__RT_impl_Runtime_InstallBytecode_Lambda::call(
            &raw const GetIntProperty,
            c"incoming_new_target_or_generator_register".as_ptr(),
        ),
        &raw mut incoming_reg_index,
    ) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___8).exception().base.base.base,
        );
    }
    let length = JSArrayBuffer::byte_length(bytecode_buffer.op_arrow().op_arrow()) as i32;
    let raw_bytecodes = JSArrayBuffer::backing_store(bytecode_buffer.op_arrow().op_arrow()) as *const u8;
    let new_bytecode = FactoryBase_Factory::NewBytecodeArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        length,
        raw_bytecodes,
        frame_size,
        parameter_count as u16,
        max_arguments as u16,
        constant_pool,
        handler_table,
    );
    BytecodeArray::set_incoming_new_target_or_generator_register(
        new_bytecode.op_arrow().op_arrow(),
        Register::new(incoming_reg_index),
    );
    let mut zone = rt::room!(Zone);
    Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"Runtime_InstallBytecode".as_ptr());
    let _zone = rt::guard(&raw mut zone);
    BytecodeVerifier::Verify(IsolateForSandbox::new_Isolate(isolate), new_bytecode, &raw mut zone);
    if (*v8_flags.p()).print_bytecode.to_bool() {
        PrintF(c"%%InstallBytecode:\n".as_ptr(), rt::va!());
        rt::large!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os = rt::guard(os);
        BytecodeArray::Disassemble(new_bytecode.op_arrow().op_arrow(), os as *mut ostream);
        ostream::__Cr_op_shl_fn_54236(os as *mut ostream, Some(flush_i8_char_traits_i8));
    }
    let shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
        JSFunction::shared(function.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    if SharedFunctionInfo::is_compiled(shared.op_arrow().op_arrow().op_arrow()) {
        SharedFunctionInfo::DiscardCompiled(isolate, shared);
    }
    SharedFunctionInfo::set_bytecode_array(shared.op_arrow().op_arrow().op_arrow(), new_bytecode.op_deref());
    if JSFunction::HasAttachedOptimizedCode(
        function.op_arrow().op_arrow().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
    ) {
        Deoptimizer::DeoptimizeFunction(
            function.op_deref(),
            lazy_deoptimize_reason::kTesting,
            JSFunction::code(function.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)),
        );
    }
    JSFunction::UpdateCode(
        function.op_arrow().op_arrow().op_arrow(),
        isolate,
        Builtins::code_handle(Isolate::builtins(isolate), builtin::InterpreterEntryTrampoline).op_deref(),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_InstallBytecode_Lambda {
    pub isolate: *mut *mut Isolate,
    pub input: *mut Handle_JSObject,
}

impl __RT_impl_Runtime_InstallBytecode_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8) -> Maybe_i32 {
        let mut val = Handle_Object::new();
        if !JSReceiver::GetProperty(*(*this).isolate, DirectHandle_JSReceiver::new_JSObject(*(*this).input), name)
            .To_Object(&raw mut val)
        {
            return Nothing_i32();
        }
        let mut result_obj = Handle_Object::new();
        if !crate::src::objects::objects::Object::ToInt32_Object_Handle(*(*this).isolate, val)
            .To_Object(&raw mut result_obj)
        {
            return Nothing_i32();
        }
        let mut result: i32 = 0;
        rt::check!(
            crate::src::objects::objects::Object::ToInt32(result_obj.op_deref(), &raw mut result),
            V8_Fatal,
            c"Object::ToInt32(*result_obj, &result)"
        );
        Just_i32(result)
    }
}

// The header, trusted section and source of a code cache made by
// %GetCodeCache.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheForTesting {
    pub source: __Cr_vector_u16_afb8d,
    pub header_and_trusted_section: vector_u8,
}

impl CodeCacheForTesting {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { source: __Cr_vector_u16_afb8d::new(), header_and_trusted_section: vector_u8::new() }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_u8::dtor(&raw mut (*this).header_and_trusted_section);
        __Cr_vector_u16_afb8d::dtor(&raw mut (*this).source);
    }

    pub const kTypeID: ManagedTypeId = managed_type_id::kCodeCacheForTesting;
}

pub unsafe fn Runtime_GetCodeCache(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetCodeCache(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetCodeCache(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !FlagValues::code_cache_fuzzing.to_bool() {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"v8_flags.code_cache_fuzzing".as_ptr()));
        }
    }
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    if !IsString(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsString(args[0])".as_ptr()));
        }
    }
    let source = String_::Flatten_String__Handle(
        isolate,
        RuntimeArguments::at_String_(&raw const args, 0),
        allocation_type::kYoung,
    );
    let script_details = ScriptDetails::new();
    let mut compilation_details = ScriptCompiler_CompilationDetails::new();
    let mut shared = DirectHandle_SharedFunctionInfo::new();
    if !Compiler::GetSharedFunctionInfoForScript(
        isolate,
        source,
        &raw const script_details,
        ScriptCompiler::kNoCompileOptions,
        ScriptCompiler::kNoCacheNoReason,
        NOT_NATIVES_CODE,
        &raw mut compilation_details,
    )
    .ToHandle_SharedFunctionInfo(&raw mut shared)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let mut cached_data = unique_ptr_CachedData::new_default_delete_CachedData_0_CachedData_ptr(
        CodeSerializer::Serialize(isolate, handle_SharedFunctionInfo(shared.op_deref(), isolate)),
    );
    let _cached_data = rt::guard(&raw mut cached_data);
    if !cached_data.to_bool() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    let cache = Vector_const_u8::new_u8_ptr((*cached_data.op_arrow()).data, (*cached_data.op_arrow()).length as usize);
    let untrusted_payload = CodeSerializer::UntrustedPayloadForTesting(cache);
    let mut entry = make_shared_CodeCacheForTesting_0();
    let _entry = rt::guard(&raw mut entry);
    let source_length = String_::length(source.op_arrow().op_arrow());
    __Cr_vector_u16_afb8d::resize(&raw mut (*entry.op_arrow()).source, source_length as usize);
    String_::WriteToFlat_u16(
        source.op_deref(),
        __Cr_vector_u16_afb8d::data(&raw mut (*entry.op_arrow()).source),
        0,
        source_length,
    );
    vector_u8::assign_const_u8_ptr_0(
        &raw mut (*entry.op_arrow()).header_and_trusted_section,
        cache.begin(),
        untrusted_payload.begin(),
    );
    let estimated_size: usize = vector_u8::size(&raw const (*entry.op_arrow()).header_and_trusted_section)
        .wrapping_add(
            __Cr_vector_u16_afb8d::size(&raw const (*entry.op_arrow()).source).wrapping_mul(size_of::<u16>()),
        );
    let managed = DirectHandle_CppGCManaged_CodeCacheForTesting::new_CppGCManaged_CodeCacheForTesting(
        CppGCManaged_CodeCacheForTesting::Create(
            isolate,
            estimated_size,
            shared_ptr_CodeCacheForTesting::__Cr_new_shared_ptr_CodeCacheForTesting_ref_56142(&raw mut entry),
            allocation_type::kYoung,
        ),
    );
    let untrusted: Handle_JSArrayBuffer = Factory::NewJSArrayBufferAndBackingStore(
        Isolate::factory(isolate),
        untrusted_payload.size(),
        InitializedFlag::new(false),
        allocation_type::kYoung,
    )
    .ToHandleChecked();
    rt::memcpy(
        JSArrayBuffer::backing_store(untrusted.op_arrow().op_arrow()),
        untrusted_payload.begin() as *const rt::c_void,
        untrusted_payload.size(),
    );
    let result = Factory::NewJSObject(
        Isolate::factory(isolate),
        DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    JSObject::AddProperty(
        isolate,
        DirectHandle_JSObject::new_JSObject(result),
        c"cache".as_ptr(),
        DirectHandle_Object::new_CppGCManaged_CodeCacheForTesting(managed),
        NONE,
    );
    JSObject::AddProperty(
        isolate,
        DirectHandle_JSObject::new_JSObject(result),
        c"untrusted".as_ptr(),
        DirectHandle_Object::new_JSArrayBuffer(untrusted),
        NONE,
    );
    Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
}

pub unsafe fn Runtime_ConsumeCodeCache(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ConsumeCodeCache(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ConsumeCodeCache(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !FlagValues::code_cache_fuzzing.to_bool() {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"v8_flags.code_cache_fuzzing".as_ptr()));
        }
    }
    if args.length() != 2 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 2".as_ptr()));
        }
    }
    if !IsCppGCManagedBase(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsCppGCManagedBase(args[0])".as_ptr()));
        }
    }
    if !IsJSArrayBuffer(RuntimeArguments::op_index(&raw const args, 1)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsJSArrayBuffer(args[1])".as_ptr()));
        }
    }
    // Checks that the handle refers to a CodeCacheForTesting.
    let mut entry = CppGCManaged_CodeCacheForTesting::ptr(
        Cast_6751(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug()).op_arrow(),
    );
    let _entry = rt::guard(&raw mut entry);
    let buffer = DirectHandle_JSArrayBuffer::new_JSArrayBuffer(RuntimeArguments::at_JSArrayBuffer(&raw const args, 1));
    let source = DirectHandle_String_::new_String_(
        Factory::NewStringFromTwoByte(
            Isolate::factory(isolate),
            VectorOf_vector_u16_ref(&raw mut (*CppGCManaged_CodeCacheForTesting_Ptr::op_arrow(&raw mut entry)).source)
                .to_Vector_const_u16_u16(),
            allocation_type::kYoung,
        )
        .ToHandleChecked(),
    );
    // Copy the untrusted section out of the sandbox first.
    let mut cache = rt::room!(vector_u8);
    CodeSerializer::WithUntrustedPayloadForTesting(
        &raw mut cache,
        VectorOf_vector_u8_ref(
            &raw mut (*CppGCManaged_CodeCacheForTesting_Ptr::op_arrow(&raw mut entry)).header_and_trusted_section,
        )
        .to_Vector_const_u8_u8(),
        Vector_const_u8::new_u8_ptr(
            JSArrayBuffer::backing_store(buffer.op_arrow().op_arrow().op_arrow()) as *const u8,
            JSArrayBuffer::GetByteLength(buffer.op_arrow().op_arrow().op_arrow()),
        ),
    );
    let _cache = rt::guard(&raw mut cache);
    let mut maybe_shared = MaybeDirectHandle_SharedFunctionInfo::new();
    {
        let mut guarded_cache = rt::room!(GuardedCodeCacheForTesting);
        GuardedCodeCacheForTesting::ctor(
            &raw mut guarded_cache,
            vector_u8::data(&raw mut cache),
            vector_u8::size(&raw const cache) as i32,
        );
        let _guarded_cache = rt::guard(&raw mut guarded_cache);
        let mut cached_data = rt::room!(AlignedCachedData);
        AlignedCachedData::ctor(
            &raw mut cached_data,
            GuardedCodeCacheForTesting::data(&raw const guarded_cache),
            GuardedCodeCacheForTesting::length(&raw const guarded_cache),
        );
        let _cached_data = rt::guard(&raw mut cached_data);
        let script_details = ScriptDetails::new();
        maybe_shared = CodeSerializer::Deserialize(
            isolate,
            &raw mut cached_data,
            source,
            &raw const script_details,
            MaybeDirectHandle_Script::new(),
        );
    }
    let mut shared = DirectHandle_SharedFunctionInfo::new();
    if !maybe_shared.ToHandle_SharedFunctionInfo(&raw mut shared) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    // Run it like a script: calling the top-level function directly would skip
    // setting up the script context.
    let function: DirectHandle_JSFunction = {
        let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
        Factory_JSFunctionBuilder::ctor(
            &raw mut t_1,
            isolate,
            shared,
            DirectHandle_Context::new_NativeContext(Isolate::native_context(isolate)),
        );
        DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(&raw mut t_1))
    };
    let mut result__ = Handle_Object::new();
    let isolate__ = isolate;
    if !Execution::CallScript(
        isolate,
        function,
        DirectHandle_Object::new_JSGlobalProxy(Isolate::global_proxy(isolate)),
        DirectHandle_Object::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
    )
    .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_AllocateHeapNumberWithValue(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AllocateHeapNumberWithValue(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AllocateHeapNumberWithValue(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"args.length() == 1".as_ptr()));
        }
    }
    let result = crate::src::objects::objects::Object::ToNumber_Object_Handle(
        isolate,
        handle_Object(RuntimeArguments::op_index(&raw const args, 0), isolate),
    );
    let mut result_handle = DirectHandle_Number::new();
    if !result.ToHandle_Number(&raw mut result_handle) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    // Force HeapNumber, even if the value is representable as a Smi.
    if IsSmi_Tagged_Object(result_handle.op_deref().base) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase_Factory::NewHeapNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                Smi::ToInt(result_handle.op_deref().base) as f64,
            )
            .op_deref()
            .base
            .base,
        );
    }
    result_handle.op_deref().base
}

pub unsafe fn Runtime_BlockAt(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_BlockAt(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BlockAt(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !((*v8_flags.p()).allow_natives_syntax.to_bool()
        || (*v8_flags.p()).allow_natives_for_differential_fuzzing.to_bool())
    {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(
                c"Check failed: %s.".as_ptr(),
                rt::va!(c"v8_flags.allow_natives_syntax || v8_flags.allow_natives_for_differential_fuzzing".as_ptr()),
            );
        }
    }
    if !IsString(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsString(args[0])".as_ptr()));
        }
    }
    if !IsSmi_Tagged_Object(RuntimeArguments::op_index(&raw const args, 1)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsSmi(args[1])".as_ptr()));
        }
    }
    let phase_name = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let timeout = TimeDelta::FromMilliseconds(RuntimeArguments::smi_value_at(&raw const args, 1) as isize);
    {
        rt::temp!(t_1, string);
        SynchronizationPointSupport::RequestBlockAt(
            SynchronizationPointSupport::Get(),
            {
                String_::ToStdString(t_1.p(), phase_name.op_arrow().op_arrow().op_arrow());
                t_1.live()
            },
            timeout,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_Resume(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_Resume(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_Resume(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !((*v8_flags.p()).allow_natives_syntax.to_bool()
        || (*v8_flags.p()).allow_natives_for_differential_fuzzing.to_bool())
    {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(
                c"Check failed: %s.".as_ptr(),
                rt::va!(c"v8_flags.allow_natives_syntax || v8_flags.allow_natives_for_differential_fuzzing".as_ptr()),
            );
        }
    }
    if !IsString(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsString(args[0])".as_ptr()));
        }
    }
    let phase_name = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let success: bool = {
        rt::temp!(t_1, string);
        SynchronizationPointSupport::Resume(
            SynchronizationPointSupport::Get(),
            string::to_string_view({
                String_::ToStdString(t_1.p(), phase_name.op_arrow().op_arrow().op_arrow());
                t_1.live()
            }),
        )
    };
    Tagged_Object::new_TaggedImpl_1_usize(Heap::ToBoolean(Isolate::heap(isolate), success).base.base)
}

pub unsafe fn Runtime_WaitUntilBlocked(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_WaitUntilBlocked(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WaitUntilBlocked(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !((*v8_flags.p()).allow_natives_syntax.to_bool()
        || (*v8_flags.p()).allow_natives_for_differential_fuzzing.to_bool())
    {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(
                c"Check failed: %s.".as_ptr(),
                rt::va!(c"v8_flags.allow_natives_syntax || v8_flags.allow_natives_for_differential_fuzzing".as_ptr()),
            );
        }
    }
    if !IsString(RuntimeArguments::op_index(&raw const args, 0)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsString(args[0])".as_ptr()));
        }
    }
    if !IsSmi_Tagged_Object(RuntimeArguments::op_index(&raw const args, 1)) {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().undefined_value().base.base.base);
        } else {
            V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"IsSmi(args[1])".as_ptr()));
        }
    }
    let phase_name = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let mut timeout = TimeDelta::FromMilliseconds(RuntimeArguments::smi_value_at(&raw const args, 1) as isize);
    let mut phase_name_str = rt::room!(string);
    String_::ToStdString(&raw mut phase_name_str, phase_name.op_arrow().op_arrow().op_arrow());
    let _phase_name_str = rt::guard(&raw mut phase_name_str);
    let mut success: bool = false;
    LocalHeap::internal_ExecuteWhileParked_Lambda_Lambda_87_645a0(
        Isolate::main_thread_local_heap(isolate),
        __RT_impl_Runtime_WaitUntilBlocked_Lambda {
            success: &raw mut success,
            phase_name_str: &raw mut phase_name_str,
            timeout: &raw mut timeout,
        },
    );
    Tagged_Object::new_TaggedImpl_1_usize(Heap::ToBoolean(Isolate::heap(isolate), success).base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_WaitUntilBlocked_Lambda {
    pub success: *mut bool,
    pub phase_name_str: *mut string,
    pub timeout: *mut TimeDelta,
}

impl __RT_impl_Runtime_WaitUntilBlocked_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).success = SynchronizationPointSupport::WaitUntilBlocked(
            SynchronizationPointSupport::Get(),
            string::to_string_view((*this).phase_name_str),
            *(*this).timeout,
        );
    }
}
