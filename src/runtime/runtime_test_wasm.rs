// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-test-wasm.cc

use std::marker::PhantomData;
use crate::builtin_definitions::builtin;
use crate::include::v8_isolate;
use crate::include::v8_context::Context;
use crate::include::v8_exception::Exception;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::New;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{CompiledWasmModule, WasmModuleObject};
use crate::lib::atomic::MEMORY_ORDER_SEQ_CST;
use crate::lib::map::WasmCompileControlsMap;
use crate::lib::ostream::print_str;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::unordered_map::{eq, eq_hash_const_iterator};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::lazy_instance::{LazyMutex, LeakyObject};
use crate::src::base::logging::{check, check_3, check_ge_2, cmp_eq_impl_i32_lhs, fatal, v8_fatal};
use crate::src::base::memory::{read_unaligned_value, write_unaligned_value};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::{Vector, vector_of, vector_of_2};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::machine_type::{MachineRepresentation, element_size_in_bytes};
use crate::src::common::globals::{AllocationHint, AllocationType, DOUBLE_SIZE, INT_SIZE, ShouldThrow};
use crate::src::copies::base::logging::cmp_eq_impl_lhs_value_type;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::frames::{DebuggableStackFrameIterator, WasmFrame};
use crate::src::execution::isolate::{Isolate, maybe_return};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TrustedFixedArray};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    is_byte_array, is_fixed_array, is_foreign, is_heap_number, is_js_array_buffer, is_js_function, is_js_object,
    is_js_receiver_heap_object, is_js_typed_array, is_wasm_continuation_object, is_wasm_exception_package,
    is_wasm_exception_tag, is_wasm_instance_object, is_wasm_instance_object_heap_object, is_wasm_module_object,
    is_wasm_module_object_heap_object, is_wasm_string_view_iter,
};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSTypedArray};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, is_boolean};
use crate::src::objects::oddball_predicates::is_wasm_null;
use crate::src::objects::property_details::FROZEN;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::Union;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime_test::print_indentation;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::trap_handler::handler_outside::get_recovered_trap_count;
use crate::src::trap_handler::trap_handler::is_trap_handler_enabled;
use crate::src::utils::utils::printf;
use crate::src::wasm::wasm_objects;
use crate::src::wasm::compilation_hints_generation::{emit_compilation_hints_to_buffer, write_compilation_hints_to_file};
use crate::src::wasm::function_body_decoder::check_hardware_supports_simd;
use crate::src::wasm::fuzzing::random_module_generation::{
    WasmModuleGenerationOption, WasmModuleGenerationOptions, generate_random_wasm_module,
};
use crate::src::wasm::module_compiler::{TransitiveTypeFeedbackProcessor, tier_up_now_for_testing, trigger_tier_up};
use crate::src::wasm::value_type::{ModuleTypeIndex, RefTypeKind, TypeIndex, ValueKind, ValueType, ValueTypeBase, WASM_I64};
use crate::src::wasm::wasm_code_manager::{INVALID_WASM_CODE_POINTER, NativeModule, WasmCodeRefScope};
use crate::src::wasm::wasm_code_pointer_table::get_process_wide_wasm_code_pointer_table;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{FunctionTypeFeedback, ModuleWireBytes};
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::wasm::wasm_objects::{
    UnshareStringsMode, WasmDispatchTable, WasmExceptionPackage, WasmExportedFunction, WasmInstanceObject,
    WasmTrustedInstanceData, wasm_to_js_object,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_tier::ForDebugging;
use crate::src::wasm::wasm_tracing::{
    GlobalTraceEntry, GlobalTracingInfo, MemoryTraceEntry, MemoryTracingInfo, get_wasm_traces_for_testing,
    print_global_trace_string, print_memory_trace_string,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object, src::objects::object_predicates::is_zero};

pub unsafe fn crash_unless_fuzzing(isolate: Ptr<Isolate>) -> TaggedObject {
    check_3!(V8_FLAGS.fuzzing, c"v8_flags.fuzzing");
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileControls {
    pub max_wasm_buffer_size: u32,
    pub allow_any_size_for_async: bool,
}

impl WasmCompileControls {
    #[inline]
    pub unsafe fn new() -> Self { Self { max_wasm_buffer_size: u32::MAX, allow_any_size_for_async: true } }
}

rt::forward!(WasmCompileControls as New: new() -> Self = Self::new);

pub unsafe fn get_per_isolate_wasm_controls() -> Ptr<WasmCompileControlsMap> {
    // We need per-isolate controls, because we sometimes run tests in multiple
    // isolates concurrently. Methods need to hold the accompanying mutex on access.
    // To avoid upsetting the static initializer count, we lazy initialize this.
    if GET_PER_ISOLATE_WASM_CONTROLS_OBJECT_GUARD.begin() {
        GET_PER_ISOLATE_WASM_CONTROLS_OBJECT.p().construct_wasm_compile_controls_map();
        GET_PER_ISOLATE_WASM_CONTROLS_OBJECT_GUARD.end();
    }
    GET_PER_ISOLATE_WASM_CONTROLS_OBJECT.p().get()
}

/// We need per-isolate controls, because we sometimes run tests in multiple
/// isolates concurrently. Methods need to hold the accompanying mutex on access.
/// To avoid upsetting the static initializer count, we lazy initialize this.
pub static GET_PER_ISOLATE_WASM_CONTROLS_OBJECT: rt::Global<LeakyObject<WasmCompileControlsMap>> = rt::Global::zeroed();

pub static GET_PER_ISOLATE_WASM_CONTROLS_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static G_PER_ISOLATE_WASM_CONTROLS_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

pub unsafe fn is_wasm_compile_allowed(isolate: Ptr<v8_isolate::Isolate>, value: Local<Value>, is_async: bool) -> bool {
    let _guard = rt::scoped(MutexGuard::new(G_PER_ISOLATE_WASM_CONTROLS_MUTEX.p().pointer::<8>()));
    // DCHECK_GT(get_per_isolate_wasm_controls()->count(isolate), 0);
    let ctrls = get_per_isolate_wasm_controls().at_value(isolate.p());
    (is_async && ctrls.allow_any_size_for_async)
        || (value.is_array_buffer() && value.as_array_buffer().byte_length() <= ctrls.max_wasm_buffer_size as usize)
        || (value.is_array_buffer_view()
            && value.as_array_buffer_view().byte_length() <= ctrls.max_wasm_buffer_size as usize)
}

/// Use the compile controls for instantiation, too
pub unsafe fn is_wasm_instantiate_allowed(
    isolate: Ptr<v8_isolate::Isolate>,
    module_or_bytes: Local<Value>,
    is_async: bool,
) -> bool {
    let _guard = rt::scoped(MutexGuard::new(G_PER_ISOLATE_WASM_CONTROLS_MUTEX.p().pointer::<8>()));
    // DCHECK_GT(get_per_isolate_wasm_controls()->count(isolate), 0);
    let ctrls = get_per_isolate_wasm_controls().at_value(isolate.p());
    if is_async && ctrls.allow_any_size_for_async {
        return true;
    }
    if !module_or_bytes.is_wasm_module_object() {
        return is_wasm_compile_allowed(isolate, module_or_bytes, is_async);
    }
    let module = Local::<WasmModuleObject>::cast(module_or_bytes);
    rt::object!(CompiledWasmModule, t = module.get_compiled_module());
    t.get_wire_bytes_ref().size() as u32 <= ctrls.max_wasm_buffer_size
}

pub unsafe fn new_range_exception(isolate: Ptr<v8_isolate::Isolate>, message: Ptr<i8>) -> Local<Value> {
    Exception::range_error(
        Ptr::to(&mut String::new_from_one_byte(isolate, message.cast(), NewStringType::Normal, -1)).to_local_checked(),
        Local::new(),
    )
}

pub unsafe fn throw_range_exception(isolate: Ptr<v8_isolate::Isolate>, message: Ptr<i8>) {
    isolate.throw_exception(new_range_exception(isolate, message));
}

pub unsafe fn wasm_module_override(isolate: Ptr<v8_isolate::Isolate>, source: Local<Value>) -> bool {
    if is_wasm_compile_allowed(isolate, source, false) {
        return false;
    }
    throw_range_exception(isolate, c"Sync compile not allowed".p());
    true
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_module_override_plain(p0: *mut v8_isolate::Isolate, p1: usize) -> bool {
    wasm_module_override(Ptr::new(p0), rt::same_bytes(p1))
}

pub unsafe fn wasm_instance_override(isolate: Ptr<v8_isolate::Isolate>, source: Local<Value>) -> bool {
    if is_wasm_instantiate_allowed(isolate, source, false) {
        return false;
    }
    throw_range_exception(isolate, c"Sync instantiate not allowed".p());
    true
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn wasm_instance_override_plain(p0: *mut v8_isolate::Isolate, p1: usize) -> bool {
    wasm_instance_override(Ptr::new(p0), rt::same_bytes(p1))
}

/// Returns a callable object. The object returns the difference of its two
/// parameters when it is called.
pub unsafe fn runtime_set_wasm_compile_controls(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // Returns a callable object. The object returns the difference of its two
    // parameters when it is called.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_wasm_compile_controls_impl(args, isolate).ptr()
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn runtime_set_wasm_compile_controls_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 2 || !is_smi_object(args.index(0)) || !is_boolean(args.index(1)) {
        return crash_unless_fuzzing(isolate);
    }
    let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
    let block_size = args.smi_value_at(0);
    let allow_async = cast::<Boolean, Object, _, Tagged<Boolean>>(args.index(1)).to_bool(isolate);
    let _guard = rt::scoped(MutexGuard::new(G_PER_ISOLATE_WASM_CONTROLS_MUTEX.p().pointer::<8>()));
    let ctrl = get_per_isolate_wasm_controls().index_copy_3(v8_isolate.p());
    ctrl.m().allow_any_size_for_async = allow_async;
    ctrl.m().max_wasm_buffer_size = block_size as u32;
    v8_isolate.set_wasm_module_callback(Some(wasm_module_override_plain));
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_set_wasm_instantiate_controls(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_wasm_instantiate_controls_impl(args, isolate).ptr()
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn runtime_set_wasm_instantiate_controls_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
    v8_isolate.set_wasm_instance_callback(Some(wasm_instance_override_plain));
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn wasm_stack_size(isolate: Ptr<Isolate>) -> i32 {
    // TODO(wasm): Fix this for mixed JS/Wasm stacks with both --trace and
    // --trace-wasm.
    let mut n: i32 = 0;
    {
        rt::local!(it = DebuggableStackFrameIterator::construct(isolate));
        while !it.done() {
            if it.is_wasm() {
                n = n.wrapping_add(1);
            }
            it.advance();
        }
    }
    n
}

/// TODO(jkummerow): I think this should just iterate the WasmCodePointerTable
/// directly, not individual dispatch tables.
pub unsafe fn runtime_count_unoptimized_wasm_to_js_wrapper(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // TODO(jkummerow): I think this should just iterate the WasmCodePointerTable
    // directly, not individual dispatch tables.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_count_unoptimized_wasm_to_js_wrapper_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_count_unoptimized_wasm_to_js_wrapper_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    if args.length() != 1 || !is_wasm_instance_object(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let instance_object = cast::<WasmInstanceObject, Object, _, Tagged<WasmInstanceObject>>(args.index(0));
    let trusted_data = instance_object.trusted_data(IsolateForSandbox::from_isolate(isolate));
    let wrapper_entry = Builtins::EmbeddedEntryOf(builtin::WasmToJsWrapperAsm);
    let mut result: i32 = 0;
    let dispatch_table = trusted_data.dispatch_table_for_imports();
    let import_count = dispatch_table.length();
    let cpt = get_process_wide_wasm_code_pointer_table();
    for i in 0..import_count {
        if cpt.entrypoint_equal_to(dispatch_table.target(i), wrapper_entry) {
            result = result.wrapping_add(1);
        }
    }
    let dispatch_tables = trusted_data.dispatch_tables();
    let table_count = *Ptr::to(&mut TrustedFixedArrayBase::ulength(&dispatch_tables)).value_move();
    for table_index in 0..table_count {
        if dispatch_tables.get(table_index).eq(Smi::zero().base) {
            continue;
        }
        let table = trusted_cast::<WasmDispatchTable, Union<Smi, TrustedObject>, _, Tagged<WasmDispatchTable>>(
            dispatch_tables.get(table_index),
        );
        let table_size = table.length();
        for entry_index in 0..table_size {
            let target = table.target(entry_index);
            if target.ne(INVALID_WASM_CODE_POINTER) && cpt.entrypoint_equal_to(target, wrapper_entry) {
                result = result.wrapping_add(1);
            }
        }
    }
    TaggedObject::from_tagged_impl(Smi::from_int(result).base)
}

pub unsafe fn runtime_has_unoptimized_wasm_to_js_wrapper(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_unoptimized_wasm_to_js_wrapper_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_unoptimized_wasm_to_js_wrapper_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    if args.length() != 1 || !is_js_function(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let function = cast::<JSFunction, Object, _, Tagged<JSFunction>>(args.index(0));
    let sfi = function.shared();
    if !sfi.has_wasm_function_data(IsolateForSandbox::from_isolate(isolate)) {
        return TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(false).base.base);
    }
    let func_data = sfi.wasm_function_data();
    let call_target = func_data.internal().call_target();
    let wrapper_entry = Builtins::EmbeddedEntryOf(builtin::WasmToJsWrapperAsm);
    TaggedObject::from_tagged_impl(
        isolate
            .heap_mut()
            .to_boolean(get_process_wide_wasm_code_pointer_table().entrypoint_equal_to(call_target, wrapper_entry))
            .base
            .base,
    )
}

pub unsafe fn runtime_wasm_trace_enter(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wasm_trace_enter_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_trace_enter_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // This isn't exposed to fuzzers so doesn't need to handle invalid arguments.
    // DCHECK_EQ(0, args.length());
    print_indentation(wasm_stack_size(isolate));
    // Find the caller wasm frame.
    rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
    rt::local!(it = DebuggableStackFrameIterator::construct(isolate));
    rt::dcheck!(!it.done());
    rt::dcheck!(it.is_wasm());
    let frame = WasmFrame::cast(it.frame().cast());
    // Find the function name.
    let func_index = frame.get_innermost_function_index();
    let module = frame.dyn_trusted_instance_data().module();
    let wire_bytes = ModuleWireBytes::new(frame.native_module().wire_bytes());
    let name_ref = module.lazily_generated_names.lookup_function_name(wire_bytes, func_index as u32);
    let name = wire_bytes.get_name_or_null(name_ref);
    let code = frame.wasm_code();
    printf(
        (if code.is_liftoff() { Ptr::new(rt::literal(b"~\0")) } else { Ptr::new(rt::literal(b"*\0")) }).cast(),
        rt::va!(),
    );
    if name.empty() {
        printf(c"wasm-function[%d] {\n".p(), rt::va!(func_index));
    } else {
        printf(c"wasm-function[%d] \"%.*s\" {\n".p(), rt::va!(func_index, name.length(), name.begin()));
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_trace_exit(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wasm_trace_exit_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_trace_exit_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // This isn't exposed to fuzzers so doesn't need to handle invalid arguments.
    // DCHECK_EQ(1, args.length());
    let return_addr_smi = cast::<Smi, Object, _, TaggedSmi>(args.index(0));
    print_indentation(wasm_stack_size(isolate));
    printf(c"}".p(), rt::va!());
    // Find the caller wasm frame.
    rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
    rt::local!(it = DebuggableStackFrameIterator::construct(isolate));
    rt::dcheck!(!it.done());
    rt::dcheck!(it.is_wasm());
    let frame = WasmFrame::cast(it.frame().cast());
    let func_index = frame.get_innermost_function_index();
    let module = frame.dyn_trusted_instance_data().module();
    let sig = module.functions.index(func_index as usize).sig;
    let num_returns = sig.return_count();
    // If we have no returns, we should have passed {Smi::zero()}.
    rt::dcheck!(!(num_returns == 0) || is_zero(TaggedObject::from_tagged_impl(return_addr_smi.base)));
    if num_returns == 1 {
        let return_type = sig.get_return(0);
        match return_type.kind() {
            ValueKind::I32 => {
                let value = read_unaligned_value::<i32>(return_addr_smi.ptr());
                printf(c" -> %d\n".p(), rt::va!(value));
            }
            ValueKind::I64 => {
                let value = read_unaligned_value::<isize>(return_addr_smi.ptr());
                printf(c" -> %ld\n".p(), rt::va!(value));
            }
            ValueKind::F32 => {
                let value = read_unaligned_value::<f32>(return_addr_smi.ptr());
                printf(c" -> %f\n".p(), rt::va!(value as f64));
            }
            ValueKind::F64 => {
                let value = read_unaligned_value::<f64>(return_addr_smi.ptr());
                printf(c" -> %f\n".p(), rt::va!(value));
            }
            _ => {
                printf(c" -> Unsupported type\n".p(), rt::va!());
            }
        }
    } else {
        // TODO(wasm) Handle multiple return values.
        printf(c"\n".p(), rt::va!());
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn disallow_wasm_codegen_from_strings_callback(context: Local<Context>, source: Local<String>) -> bool {
    false
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn disallow_wasm_codegen_from_strings_callback_plain(p0: usize, p1: usize) -> bool {
    disallow_wasm_codegen_from_strings_callback(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn runtime_disallow_wasm_codegen(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_disallow_wasm_codegen_impl(args, isolate).ptr()
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn runtime_disallow_wasm_codegen_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 || !is_boolean(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let flag = cast::<Boolean, Object, _, Tagged<Boolean>>(args.index(0)).to_bool(isolate);
    let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
    v8_isolate.set_allow_wasm_code_generation_callback(if flag {
        Some(disallow_wasm_codegen_from_strings_callback_plain)
    } else {
        None
    });
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_is_wasm_code(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_wasm_code_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_wasm_code_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 || !is_js_function(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let function = cast::<JSFunction, Object, _, Tagged<JSFunction>>(args.index(0));
    let code = function.code(IsolateForSandbox::from_isolate(isolate));
    let is_js_to_wasm =
        matches!(code.kind(), CodeKind::JS_TO_WASM_FUNCTION) || code.builtin_id() == builtin::JSToWasmWrapper;
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(is_js_to_wasm).base.base)
}

pub unsafe fn runtime_is_wasm_trap_handler_enabled(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_wasm_trap_handler_enabled_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_wasm_trap_handler_enabled_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(is_trap_handler_enabled()).base.base)
}

pub unsafe fn runtime_is_wasm_partial_oob_write_noop(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_wasm_partial_oob_write_noop_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_wasm_partial_oob_write_noop_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        isolate.heap_mut().to_boolean(V8_FLAGS.wasm_partial_oob_writes_are_noops.to_value()).base.base,
    )
}

pub unsafe fn runtime_generate_wasm_compilation_hints(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_generate_wasm_compilation_hints_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_generate_wasm_compilation_hints_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    if !V8_FLAGS.wasm_generate_compilation_hints.to_value()
        && !V8_FLAGS.trace_wasm_generate_compilation_hints.to_value()
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    if args.length() != 1 || !is_wasm_instance_object(args.index(0)) {
        printf(c"Pass a Wasm instance as the first and only argument!\n".p(), rt::va!());
        return crash_unless_fuzzing(isolate);
    }
    let instance = cast::<WasmInstanceObject, Object, _, Tagged<WasmInstanceObject>>(args.index(0));
    let native_module = instance.trusted_data(IsolateForSandbox::from_isolate(isolate)).native_module();
    let module = native_module.module();
    TransitiveTypeFeedbackProcessor::process_all(
        isolate,
        instance.trusted_data(IsolateForSandbox::from_isolate(isolate)),
    );
    if V8_FLAGS.trace_wasm_generate_compilation_hints.to_value() {
        let _compilation_hints_mutex_guard = rt::scoped(MutexGuard::new(module.compilation_hints_mutex.p()));
        let _mutex = rt::scoped(MutexGuard::new(module.type_feedback.mutex.p()));
        let num_imported_functions = module.num_imported_functions as i32;
        let num_total_functions = module.functions.size() as i32;
        for i in num_imported_functions..num_total_functions {
            rt::object!(code_ref_scope = WasmCodeRefScope::construct());
            let code = native_module.get_code(i as u32);
            if !code.is_null() {
                if !code.is_liftoff() {
                    printf(c"You're holding it wrong! Don't call %%GenerateWasmCompilationHints after triggering tier-up!\n".p(), rt::va!());
                    return crash_unless_fuzzing(isolate);
                }
                if module.marked_for_tierup.contains(Ptr::to(&mut (i as u32))) {
                    printf(c"%d: optimized\n".p(), rt::va!(i));
                } else {
                    printf(c"%d: compiled\n".p(), rt::va!(i));
                }
            } else {
                printf(c"%d: uncompiled\n".p(), rt::va!(i));
            }
        }
        let feedback = module.type_feedback.feedback_for_function.p();
        for func_index in num_imported_functions..num_total_functions {
            printf(c"%d".p(), rt::va!(func_index));
            let it = feedback.find_mut_3(Ptr::to(&mut (func_index as u32)));
            if eq(it, feedback.end_mut()) {
                printf(c" no feedback\n".p(), rt::va!());
                continue;
            }
            printf(c"\n".p(), rt::va!());
            let feedback_for_function = it.second.p();
            let mut num_slot: usize = 0;
            while num_slot < feedback_for_function.feedback_vector.size() {
                let slot = feedback_for_function.feedback_vector.index_2(num_slot);
                let mut total_count_at_slot: i32 = 0;
                for call in 0..slot.num_cases() {
                    total_count_at_slot = total_count_at_slot.wrapping_add(slot.call_count(call));
                }
                printf(
                    c"  slot %d, offset %d: total relative call count %lf\n".p(),
                    rt::va!(
                        num_slot as i32,
                        *module
                            .feedback_slots_to_wire_byte_offsets
                            .index(Ptr::to(&mut (func_index as u32)))
                            .index_mut(num_slot),
                        total_count_at_slot as f64 / feedback_for_function.num_invocations as f64
                    ),
                );
                if *feedback_for_function.call_targets.index(num_slot) != FunctionTypeFeedback::CALL_INDIRECT
                    && *feedback_for_function.call_targets.index(num_slot) != FunctionTypeFeedback::CALL_REF
                {
                    printf(c"    direct call to %d\n".p(), rt::va!(slot.function_index(0)));
                } else {
                    let mut call: i32 = 0;
                    while call < slot.num_cases() {
                        // We floor the percentage so we do not end up with a sum of over
                        // 100.
                        printf(
                            c"    call to %d, percentage %d\n".p(),
                            rt::va!(
                                slot.function_index(call),
                                rt::f64_to_i32(rt::math::floor(
                                    slot.call_count(call) as f64 * 1e02 / total_count_at_slot as f64
                                ))
                            ),
                        );
                        call += 1;
                    }
                }
                num_slot += 1;
            }
        }
    }
    if V8_FLAGS.wasm_generate_compilation_hints.to_value() {
        rt::object!(zone = Zone::construct(isolate.allocator(), c"wasm::EmitCompilationHintsToBuffer".p()));
        let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
        emit_compilation_hints_to_buffer(buffer.p(), native_module);
        write_compilation_hints_to_file(buffer.p(), native_module);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_get_wasm_recovered_trap_count(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_wasm_recovered_trap_count_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_wasm_recovered_trap_count_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trap_count = get_recovered_trap_count();
    isolate.factory().new_number_from_size(trap_count).deref().base
}

pub unsafe fn runtime_get_wasm_exception_tag_id(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_wasm_exception_tag_id_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_wasm_exception_tag_id_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 2
        || !is_wasm_exception_package(args.index(0))
        || !is_wasm_instance_object(args.index(1))
        || !args
            .at::<WasmInstanceObject, Handle_2<WasmInstanceObject>>(1)
            .trusted_data(IsolateForSandbox::from_isolate(isolate))
            .has_tags_table()
    {
        return crash_unless_fuzzing(isolate);
    }
    let exception = <DirectHandle<WasmExceptionPackage>>::from_handle(
        args.at::<WasmExceptionPackage, Handle_2<WasmExceptionPackage>>(0),
    );
    let instance_object =
        <DirectHandle<WasmInstanceObject>>::from_handle(args.at::<WasmInstanceObject, Handle_2<WasmInstanceObject>>(1));
    let trusted_data = <DirectHandle<WasmTrustedInstanceData>>::with_object(
        instance_object.trusted_data(IsolateForSandbox::from_isolate(isolate)),
        isolate,
    );
    let tag = WasmExceptionPackage::get_exception_tag(isolate, exception);
    check!(is_wasm_exception_tag(tag.deref_object()), c"IsWasmExceptionTag(*tag)");
    let tags_table = <DirectHandle<TrustedFixedArray>>::with_object(trusted_data.tags_table(), isolate);
    let tags_table_len = *Ptr::to(&mut tags_table.length()).value_move();
    for index in 0..tags_table_len {
        if tags_table.get(index).eq(tag.deref_object().base) {
            return TaggedObject::from_tagged_impl(Smi::from_uint(index).base);
        }
    }
    crash_unless_fuzzing(isolate)
}

pub unsafe fn runtime_get_wasm_exception_values(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_wasm_exception_values_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_wasm_exception_values_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 || !is_wasm_exception_package(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let exception = <DirectHandle<WasmExceptionPackage>>::from_handle(
        args.at::<WasmExceptionPackage, Handle_2<WasmExceptionPackage>>(0),
    );
    let values_obj = WasmExceptionPackage::get_exception_values(isolate, exception);
    if !is_fixed_array(values_obj.deref_object()) {
        // Only called with correct input (unless fuzzing).
        return crash_unless_fuzzing(isolate);
    }
    let values = cast::<FixedArray, Object, _, DirectHandle<FixedArray>>(values_obj);
    let values_len = *Ptr::to(&mut values.length()).value_move();
    let externalized_values = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        values_len,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    for i in 0..values_len {
        let mut value = DirectHandle::<Object, Handle<Object>>::with_object_object(values.get(i), isolate);
        if is_wasm_null(value.deref_object()) {
            value = DirectHandle::<Object, Handle<Object>>::from_handle_null(isolate.factory().null_value());
        } else if !is_smi_object(value.deref_object()) {
            // When fuzzers use this function, don't leak anything that the JS side
            // can't handle.
            // Probably a stringview_wtf8.
            if is_byte_array(value.deref_object())
                || is_wasm_continuation_object(value.deref_object())
                || is_wasm_exception_package(value.deref_object())
                || is_wasm_string_view_iter(value.deref_object())
                || is_foreign(value.deref_object())
            {
                return crash_unless_fuzzing(isolate);
            }
            value = wasm_to_js_object(isolate, value, UnshareStringsMode::UnshareStrings);
            // DCHECK(is_primitive_heap_object(*value) || is_js_receiver(*value));
        }
        externalized_values.set_value(i, value.deref_object(), DEFAULT_MODE);
    }
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .new_js_array_with_elements(
                DirectHandle::from_direct_handle_fixed_array(externalized_values),
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            )
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_wasm_get_number_of_instances(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wasm_get_number_of_instances_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_get_number_of_instances_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 || !is_wasm_module_object(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let module_obj =
        cast::<wasm_objects::WasmModuleObject, Object, _, Tagged<wasm_objects::WasmModuleObject>>(args.index(0));
    let mut instance_count: u32 = 0;
    let weak_instance_list = module_obj.script().wasm_weak_instance_list();
    let weak_instance_len = *Ptr::to(&mut weak_instance_list.length()).value_move();
    for i in 0..weak_instance_len {
        if weak_instance_list.get(i).is_weak_weak() {
            instance_count = instance_count.wrapping_add(1);
        }
    }
    TaggedObject::from_tagged_impl(Smi::from_uint(instance_count).base)
}

pub unsafe fn runtime_wasm_num_code_spaces(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wasm_num_code_spaces_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_num_code_spaces_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 || !is_js_object(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let argument = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(0));
    let num_spaces: usize = if is_wasm_instance_object_heap_object(argument.deref().base) {
        cast::<WasmInstanceObject, JSObject, _, Tagged<WasmInstanceObject>>(argument.deref())
            .trusted_data(IsolateForSandbox::from_isolate(isolate))
            .native_module()
            .get_number_of_code_spaces_for_testing()
    } else if is_wasm_module_object_heap_object(argument.deref().base) {
        Ptr::to(
            &mut rt::scoped(
                cast::<wasm_objects::WasmModuleObject, JSObject, _, Tagged<wasm_objects::WasmModuleObject>>(
                    argument.deref(),
                )
                .native_module(),
            )
            .0,
        )
        .arrow_mut()
        .get_number_of_code_spaces_for_testing()
    } else {
        return crash_unless_fuzzing(isolate);
    };
    isolate.factory().new_number_from_size(num_spaces).deref().base
}

pub unsafe fn runtime_wasm_trace_global(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wasm_trace_global_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_trace_global_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    check_3!(V8_FLAGS.trace_wasm_globals, c"v8_flags.trace_wasm_globals");
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 || !is_smi_object(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let info_addr = cast::<Smi, Object, _, TaggedSmi>(args.index(0));
    let info = Ptr::new(info_addr.ptr() as *mut GlobalTracingInfo);
    rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
    rt::local!(it = DebuggableStackFrameIterator::construct(isolate));
    rt::dcheck!(!it.done());
    rt::dcheck!(it.is_wasm());
    let frame = WasmFrame::cast(it.frame().cast());
    let module = frame.dyn_trusted_instance_data().module();
    let global = module.globals.index(info.global_index as usize);
    let tier = frame.wasm_code().tier();
    let value = frame.dyn_trusted_instance_data().get_global_value(isolate, global);
    let mut trace_entry = GlobalTraceEntry {
        function_index: frame.get_innermost_function_index(),
        global_index: info.global_index,
        frame_position: frame.dyn_position(),
        tier,
        kind: global.type_.kind(),
        is_store: info.is_store != 0,
        value_bytes: [0; 16],
    };
    let _cmp = rt::len(trace_entry.value_bytes.p()) >= value.type_().value_kind_size() as usize;
    rt::check!(_cmp, v8_fatal, c"sizeof(trace_entry.value_bytes) >= value.type().value_kind_size()");
    if value.type_().is_numeric() {
        value.copy_to(trace_entry.value_bytes.p().cast());
    } else {
        let ref_handle = value.to_ref();
        write_unaligned_value(trace_entry.value_bytes.p().cast::<u8>().raw() as usize, ref_handle.deref_object().ptr());
    }
    let traces = get_wasm_traces_for_testing();
    if traces.should_store_trace {
        traces.global_trace.push_back_copy_3(trace_entry.p());
    } else {
        rt::object!(ss = ostringstream::construct());
        print_global_trace_string(trace_entry.p(), frame.native_module(), ss.cast());
        print_str(ss.cast(), c"\n".p());
        rt::object!(string, t = ss.str());
        printf(c"%s".p(), rt::va!(t.c_str()));
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_trace_memory(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wasm_trace_memory_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_trace_memory_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 || !is_smi_object(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let info_addr = cast::<Smi, Object, _, TaggedSmi>(args.index(0));
    let info = Ptr::new(info_addr.ptr() as *mut MemoryTracingInfo);
    // Find the caller wasm frame.
    rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
    rt::local!(it = DebuggableStackFrameIterator::construct(isolate));
    check!(!it.done(), c"!it.done()");
    check!(it.is_wasm(), c"it.is_wasm()");
    let frame = WasmFrame::cast(it.frame().cast());
    let tier = frame.wasm_code().tier();
    let mem_rep = MachineRepresentation::from_raw(info.mem_rep);
    let address = (Ptr::to(
        &mut rt::scoped(frame.dyn_trusted_instance_data().memory_object(info.mem_index as i32).backing_store()).0,
    )
    .arrow_mut()
    .buffer_start()
    .raw() as usize)
        .wrapping_add(info.offset);
    let mut trace_entry = MemoryTraceEntry {
        offset: info.offset,
        function_index: frame.get_innermost_function_index(),
        mem_index: info.mem_index,
        frame_position: frame.dyn_position(),
        tier,
        representation: mem_rep,
        is_store: info.is_store != 0,
        value_bytes: [0; 16],
    };
    let mem_rep_size = element_size_in_bytes(mem_rep);
    check_ge_2!(rt::len(trace_entry.value_bytes.p()), mem_rep_size, c"sizeof(trace_entry.value_bytes) >= mem_rep_size");
    rt::memcpy(
        trace_entry.value_bytes.p().cast::<rt::c_void>(),
        Ptr::new(address as *mut rt::c_void),
        mem_rep_size as usize,
    );
    let traces = get_wasm_traces_for_testing();
    if traces.should_store_trace {
        traces.memory_trace.push_back_copy_3(trace_entry.p());
    } else {
        rt::object!(ss = ostringstream::construct());
        print_memory_trace_string(trace_entry.p(), frame.native_module(), ss.cast());
        print_str(ss.cast(), c"\n".p());
        rt::object!(string, t = ss.str());
        printf(c"%s".p(), rt::va!(t.c_str()));
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_tier_up_function(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wasm_tier_up_function_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_tier_up_function_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK(!v8_flags.wasm_jitless);
    if V8_FLAGS.wasm_generate_compilation_hints.to_value() || V8_FLAGS.trace_wasm_generate_compilation_hints.to_value()
    {
        // These flags expect functions to remain compiled with Liftoff.
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    if args.length() != 1 || !WasmExportedFunction::is_wasm_exported_function(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let exp_fun = cast::<WasmExportedFunction, Object, _, Tagged<WasmExportedFunction>>(args.index(0));
    let func_data = exp_fun.shared().wasm_exported_function_data();
    let trusted_data = func_data.instance_data();
    let func_index = func_data.function_index();
    let native_module = trusted_data.native_module();
    let module = native_module.module();
    if (func_index as u32) < module.num_imported_functions || func_index as u32 as usize >= module.functions.size() {
        return crash_unless_fuzzing(isolate);
    }
    tier_up_now_for_testing(isolate, trusted_data, func_index);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_trigger_tier_up_for_testing(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wasm_trigger_tier_up_for_testing_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_trigger_tier_up_for_testing_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // DCHECK(!v8_flags.wasm_jitless);
    if V8_FLAGS.wasm_generate_compilation_hints.to_value() || V8_FLAGS.trace_wasm_generate_compilation_hints.to_value()
    {
        // These flags expect functions to remain compiled with Liftoff.
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    if args.length() != 1 || !WasmExportedFunction::is_wasm_exported_function(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let exp_fun = cast::<WasmExportedFunction, Object, _, Tagged<WasmExportedFunction>>(args.index(0));
    let func_data = exp_fun.shared().wasm_exported_function_data();
    let trusted_data = func_data.instance_data();
    let func_index = func_data.function_index();
    let native_module = trusted_data.native_module();
    let module = native_module.module();
    if (func_index as u32) < module.num_imported_functions || func_index as u32 as usize >= module.functions.size() {
        return crash_unless_fuzzing(isolate);
    }
    trigger_tier_up(isolate, trusted_data, func_index);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn create_wasm_object(isolate: Ptr<Isolate>, module_bytes: Vector<u8>, is_struct: bool) -> TaggedObject {
    if module_bytes.size() > V8_FLAGS.wasm_max_module_size.to_value() {
        return crash_unless_fuzzing(isolate);
    }
    // Create and compile the wasm module.
    rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"CreateWasmObject".p()));
    rt::local!(bytes, UniqueArray<u8>);
    {
        rt::object!(UniqueArray<u8>, t = unique_copy_of::<Vector<u8>, u8, Vector<u8>>(module_bytes));
        bytes.construct_2(t);
    }
    let _bytes = rt::guard(bytes);
    let engine = get_wasm_engine();
    let maybe_module_object: MaybeDirectHandle<wasm_objects::WasmModuleObject> = {
        let a = WasmEnabledFeatures::new();
        rt::scoped!(CompileTimeImports, t = CompileTimeImports::new());
        rt::object!(t_2 = UniqueArray::<u8>::construct(bytes));
        engine.sync_compile(isolate, a, t.p(), thrower.p(), t_2, string_view::new(), MaybeDirectHandle::new())
    };
    check!(!thrower.error(), c"!thrower.error()");
    let mut module_object = <DirectHandle<wasm_objects::WasmModuleObject>>::new();
    if !maybe_module_object.to_handle(module_object.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // Instantiate the module.
    let maybe_instance = engine.sync_instantiate(
        isolate,
        thrower.p(),
        module_object,
        MaybeDirectHandle::from_handle::<JSReceiver, _>(Handle_2::<JSReceiver>::null()),
        MaybeDirectHandle::new(),
    );
    check!(!thrower.error(), c"!thrower.error()");
    let mut instance = <DirectHandle<WasmInstanceObject>>::new();
    if !maybe_instance.to_handle(instance.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = module_object.native_module());
    let module = native_module.arrow_mut().module();
    rt::local!(value = WasmValue::construct_from_isize(0x7AADF00DBAADF00D));
    let type_index = ModuleTypeIndex { base: TypeIndex { index: 0 } };
    let map = cast::<Map, Object, _, Tagged<Map>>(
        instance.trusted_data(IsolateForSandbox::from_isolate(isolate)).managed_object_maps().get(type_index.index),
    );
    if is_struct {
        let struct_type = module.struct_type(type_index);
        let _cmp = cmp_eq_impl_i32_lhs(struct_type.field_count(), 1);
        rt::check!(_cmp, v8_fatal, c"struct_type->field_count() == 1");
        let _cmp = cmp_eq_impl_lhs_value_type(struct_type.field(0), WASM_I64);
        rt::check!(_cmp, v8_fatal, c"struct_type->field(0) == wasm::kWasmI64");
        TaggedObject::from_tagged_impl(
            isolate.factory().new_wasm_struct(struct_type, value, direct_handle_tagged(map, isolate)).deref().base.base,
        )
    } else {
        let _cmp = cmp_eq_impl_lhs_value_type(module.array_type(type_index).element_type(), WASM_I64);
        rt::check!(_cmp, v8_fatal, c"module->array_type(type_index)->element_type() == wasm::kWasmI64");
        TaggedObject::from_tagged_impl(
            isolate
                .factory()
                .new_wasm_array(
                    WASM_I64.to_value_type(),
                    1,
                    *value,
                    direct_handle_tagged(map, isolate),
                    AllocationType::Young,
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                )
                .deref()
                .base
                .base,
        )
    }
}

/// In jitless mode we don't support creation of real wasm objects (they require
/// a NativeModule and instantiating that is not supported in jitless), so this
/// function creates a frozen JS object that should behave the same as a wasm
/// object within JS.
pub unsafe fn create_dummy_wasm_look_alike_for_fuzzing(isolate: Ptr<Isolate>) -> TaggedObject {
    let obj = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object_with_null_proto());
    check!(is_js_receiver_heap_object(obj.deref().base), c"IsJSReceiver(*obj)");
    maybe_return!(
        JSReceiver::set_integrity_level(
            isolate,
            cast::<JSReceiver, JSObject, _, _>(obj),
            FROZEN,
            ShouldThrow::ThrowOnError
        ),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(obj.deref().base.base)
}

/// Creates a new wasm struct with one i64 (value 0x7AADF00DBAADF00D).
pub unsafe fn runtime_wasm_struct(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // Creates a new wasm struct with one i64 (value 0x7AADF00DBAADF00D).
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wasm_struct_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_struct_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if V8_FLAGS.jitless.to_value() && !FlagValues::WASM_JITLESS.to_value() {
        return create_dummy_wasm_look_alike_for_fuzzing(isolate);
    }
    // Recreate with:
    // d8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');
    // let builder = new WasmModuleBuilder();
    // let struct = builder.addStruct([makeField(WASM_I64, false)]);
    // builder.instantiate();
    create_wasm_object(isolate, vector_of_2::<_, 17>(WASM_MODULE_BYTES.p()), true)
}

/// Recreate with:
/// d8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');
/// let builder = new WasmModuleBuilder();
/// let struct = builder.addStruct([makeField(WASM_I64, false)]);
/// builder.instantiate();
pub static WASM_MODULE_BYTES: rt::Const<[u8; 17]> =
    rt::Const::new([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 7, 1, 0x50, 0, 0x5f, 1, 0x7e, 0]);

/// Creates a new wasm array of type i64 with one element (0x7AADF00DBAADF00D).
pub unsafe fn runtime_wasm_array(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // Creates a new wasm array of type i64 with one element (0x7AADF00DBAADF00D).
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wasm_array_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_array_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if V8_FLAGS.jitless.to_value() && !FlagValues::WASM_JITLESS.to_value() {
        return create_dummy_wasm_look_alike_for_fuzzing(isolate);
    }
    // Recreate with:
    // d8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');
    // let builder = new WasmModuleBuilder();
    // let array = builder.addArray(WASM_I64, false);
    // builder.instantiate();
    create_wasm_object(isolate, vector_of_2::<_, 16>(RUNTIME_WASM_ARRAY_IMPL_WASM_MODULE_BYTES.p()), false)
}

/// Recreate with:
/// d8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');
/// let builder = new WasmModuleBuilder();
/// let array = builder.addArray(WASM_I64, false);
/// builder.instantiate();
pub static RUNTIME_WASM_ARRAY_IMPL_WASM_MODULE_BYTES: rt::Const<[u8; 16]> =
    rt::Const::new([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 6, 1, 0x50, 0, 0x5e, 0x7e, 0]);

pub unsafe fn runtime_wasm_enter_debugging(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wasm_enter_debugging_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_enter_debugging_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    get_wasm_engine().enter_debugging_for_isolate(isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_leave_debugging(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wasm_leave_debugging_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_leave_debugging_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    get_wasm_engine().leave_debugging_for_isolate(isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_is_wasm_debug_function(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_wasm_debug_function_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_wasm_debug_function_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 || !WasmExportedFunction::is_wasm_exported_function(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let exp_fun = cast::<WasmExportedFunction, Object, _, Tagged<WasmExportedFunction>>(args.index(0));
    let data = exp_fun.shared().wasm_exported_function_data();
    let native_module = data.instance_data().native_module();
    let module = native_module.module();
    let func_index = data.function_index() as u32;
    if func_index < module.num_imported_functions || func_index as usize >= module.functions.size() {
        return crash_unless_fuzzing(isolate);
    }
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    let code = native_module.get_code(func_index);
    TaggedObject::from_tagged_impl(
        isolate
            .heap_mut()
            .to_boolean(
                !code.is_null() && code.is_liftoff() && !matches!(code.for_debugging(), ForDebugging::NotForDebugging),
            )
            .base
            .base,
    )
}

pub unsafe fn runtime_is_liftoff_function(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_liftoff_function_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_liftoff_function_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 || !WasmExportedFunction::is_wasm_exported_function(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let exp_fun = cast::<WasmExportedFunction, Object, _, Tagged<WasmExportedFunction>>(args.index(0));
    let data = exp_fun.shared().wasm_exported_function_data();
    let native_module = data.instance_data().native_module();
    let module = native_module.module();
    let func_index = data.function_index() as u32;
    if func_index < module.num_imported_functions || func_index as usize >= module.functions.size() {
        return crash_unless_fuzzing(isolate);
    }
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    let code = native_module.get_code(func_index);
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(!code.is_null() && code.is_liftoff()).base.base)
}

pub unsafe fn runtime_is_turbo_fan_function(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_turbo_fan_function_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_turbo_fan_function_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 || !WasmExportedFunction::is_wasm_exported_function(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let exp_fun = cast::<WasmExportedFunction, Object, _, Tagged<WasmExportedFunction>>(args.index(0));
    let data = exp_fun.shared().wasm_exported_function_data();
    let native_module = data.instance_data().native_module();
    let module = native_module.module();
    let func_index = data.function_index() as u32;
    if func_index < module.num_imported_functions || func_index as usize >= module.functions.size() {
        return crash_unless_fuzzing(isolate);
    }
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    let code = native_module.get_code(func_index);
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(!code.is_null() && code.is_turbofan()).base.base)
}

pub unsafe fn runtime_is_uncompiled_wasm_function(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_uncompiled_wasm_function_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_uncompiled_wasm_function_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 1 || !WasmExportedFunction::is_wasm_exported_function(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let exp_fun = cast::<WasmExportedFunction, Object, _, Tagged<WasmExportedFunction>>(args.index(0));
    let data = exp_fun.shared().wasm_exported_function_data();
    let native_module = data.instance_data().native_module();
    let module = native_module.module();
    let func_index = data.function_index() as u32;
    if func_index < module.num_imported_functions || func_index as usize >= module.functions.size() {
        return crash_unless_fuzzing(isolate);
    }
    TaggedObject::from_tagged_impl(isolate.heap_mut().to_boolean(!native_module.has_code(func_index)).base.base)
}

pub unsafe fn runtime_freeze_wasm_lazy_compilation(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_freeze_wasm_lazy_compilation_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_freeze_wasm_lazy_compilation_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // This isn't exposed to fuzzers so doesn't need to handle invalid arguments.
    // DCHECK_EQ(args.length(), 1);
    // DCHECK(is_wasm_instance_object(args[0]));
    let instance_object = cast::<WasmInstanceObject, Object, _, Tagged<WasmInstanceObject>>(args.index(0));
    Ptr::to(&mut rt::scoped(instance_object.module_object().native_module()).0)
        .arrow_mut()
        .set_lazy_compile_frozen(true);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_flush_liftoff_code(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_flush_liftoff_code_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_flush_liftoff_code_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if !V8_FLAGS.flush_liftoff_code.to_value() {
        return crash_unless_fuzzing(isolate);
    }
    get_wasm_engine().flush_liftoff_code();
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_trigger_code_gc(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wasm_trigger_code_gc_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_trigger_code_gc_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    get_wasm_engine().trigger_code_gc_for_testing();
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_estimate_current_memory_consumption(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_estimate_current_memory_consumption_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_estimate_current_memory_consumption_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _shs = rt::scoped(HandleScope::new(isolate));
    let result = get_wasm_engine().estimate_current_memory_consumption();
    isolate.factory().new_number_from_size(result).deref().base
}

pub unsafe fn runtime_wasm_compiled_export_wrappers_count(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wasm_compiled_export_wrappers_count_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_compiled_export_wrappers_count_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let count = isolate.counters().wasm_compiled_export_wrapper().get_internal_pointer().load(MEMORY_ORDER_SEQ_CST);
    TaggedObject::from_tagged_impl(Smi::from_int(count).base)
}

pub unsafe fn runtime_wasm_deopts_executed_count(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wasm_deopts_executed_count_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_deopts_executed_count_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let count = get_wasm_engine().get_deopts_executed_count();
    TaggedObject::from_tagged_impl(Smi::from_int(count).base)
}

pub unsafe fn runtime_wasm_deopts_executed_for_function(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wasm_deopts_executed_for_function_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_deopts_executed_for_function_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    if args.length() != 1 || !WasmExportedFunction::is_wasm_exported_function(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let exp_fun = cast::<WasmExportedFunction, Object, _, Tagged<WasmExportedFunction>>(args.index(0));
    let func_data = exp_fun.shared().wasm_exported_function_data();
    let module = func_data.instance_data().native_module().module();
    let func_index = func_data.function_index() as u32;
    if func_index < module.num_imported_functions || func_index as usize >= module.functions.size() {
        return crash_unless_fuzzing(isolate);
    }
    let feedback = module.type_feedback.p();
    let _mutex_guard = rt::scoped(MutexGuard::new(feedback.mutex.p()));
    let entry = feedback.deopt_count_for_function.find(func_index.p());
    if eq_hash_const_iterator(entry, feedback.deopt_count_for_function.end()) {
        return TaggedObject::from_tagged_impl(Smi::from_int(0).base);
    }
    TaggedObject::from_tagged_impl(Smi::from_int(entry.second as i32).base)
}

pub unsafe fn runtime_wasm_switch_to_the_central_stack_count(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wasm_switch_to_the_central_stack_count_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_switch_to_the_central_stack_count_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let count = isolate.wasm_switch_to_the_central_stack_counter() as i32;
    TaggedObject::from_tagged_impl(Smi::from_int(count).base)
}

pub unsafe fn runtime_check_is_on_central_stack(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_check_is_on_central_stack_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_check_is_on_central_stack_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // This function verifies that itself, and therefore the JS function that
    // called it, is running on the central stack. This is used to check that wasm
    // switches to the central stack to run JS imports.
    check!(isolate.is_on_central_stack(), c"isolate->IsOnCentralStack()");
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

/// Takes a type index, creates a ValueType for (ref $index) and returns its
/// raw bit field. Useful for sandbox tests.
pub unsafe fn runtime_build_ref_type_bitfield(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // Takes a type index, creates a ValueType for (ref $index) and returns its
    // raw bit field. Useful for sandbox tests.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_build_ref_type_bitfield_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_build_ref_type_bitfield_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if args.length() != 2 || !is_smi_object(args.index(0)) || !is_wasm_instance_object(args.index(1)) {
        return crash_unless_fuzzing(isolate);
    }
    // Allow fuzzers to generate invalid types, but avoid running into the
    // DCHECK in base::BitField::encode().
    let type_index = ModuleTypeIndex {
        base: TypeIndex {
            index: cast::<Smi, Object, _, TaggedSmi>(args.index(0)).value() as u32
                & RUNTIME_BUILD_REF_TYPE_BITFIELD_IMPL_MASK,
        },
    };
    let module = cast::<WasmInstanceObject, Object, _, Tagged<WasmInstanceObject>>(args.index(1))
        .trusted_data(IsolateForSandbox::from_isolate(isolate))
        .module();
    // If we get an invalid type index, make up the additional data; the result
    // may still be useful for fuzzers for causing interesting confusion.
    let t: ValueType = if module.has_type(type_index) {
        ValueType::ref_(module.heap_type(type_index))
    } else {
        ValueType::ref_module_type_index(type_index, SharedFlag::new(false), RefTypeKind::Struct)
    };
    TaggedObject::from_tagged_impl(Smi::from_int(t.raw_bit_field() as i32).base)
}

/// Allow fuzzers to generate invalid types, but avoid running into the
/// DCHECK in base::BitField::encode().
pub const RUNTIME_BUILD_REF_TYPE_BITFIELD_IMPL_MASK: u32 = (1 << ValueTypeBase::NUM_INDEX_BITS) - 1;

// The generate_random_wasm_module function is only implemented in non-official
// builds (to save binary size). Hence also skip the runtime function in
// official builds.

pub unsafe fn runtime_wasm_generate_random_module(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // The generate_random_wasm_module function is only implemented in non-official
    // builds (to save binary size). Hence also skip the runtime function in
    // official builds.

    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_wasm_generate_random_module_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_generate_random_module_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if V8_FLAGS.jitless.to_value() {
        return crash_unless_fuzzing(isolate);
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(temporary_zone = Zone::construct(isolate.allocator(), c"WasmGenerateRandomModule".p()));
    let max_input_bytes: usize = 512;
    let mut input_bytes = ZoneVector::<u8>::new(temporary_zone);
    let add_input_bytes = {
        let input_bytes = input_bytes.p();
        move |bytes: Ptr<rt::c_void>, max_bytes: usize| {
            let num_bytes = max_input_bytes.wrapping_sub(input_bytes.size()).min(max_bytes);
            input_bytes.resize_u8(input_bytes.size().wrapping_add(num_bytes));
            rt::memcpy(
                input_bytes.end_mut().offset((num_bytes as isize).wrapping_neg()).cast::<rt::c_void>(),
                bytes,
                num_bytes,
            );
        }
    };
    if args.length() == 0 {
        // If we are called without any arguments, use the RNG from the isolate to
        // generate between 1 and kMaxInputBytes random bytes.
        let num_bytes: i32 =
            1i32.wrapping_add(isolate.random_number_generator().next_int_with_max(max_input_bytes as i32));
        input_bytes.resize_u8(num_bytes as usize);
        isolate.random_number_generator().next_bytes(input_bytes.data_mut().cast(), num_bytes as usize);
    } else {
        for i in 0..args.length() {
            if is_js_typed_array(args.index(i)) {
                let typed_array = cast::<JSTypedArray, Object, _, Tagged<JSTypedArray>>(args.index(i));
                add_input_bytes(typed_array.data_ptr(), typed_array.get_byte_length());
            } else if is_js_array_buffer(args.index(i)) {
                let array_buffer = cast::<JSArrayBuffer, Object, _, Tagged<JSArrayBuffer>>(args.index(i));
                add_input_bytes(array_buffer.backing_store(), array_buffer.get_byte_length());
            } else if is_smi_object(args.index(i)) {
                let mut smi_value = cast::<Smi, Object, _, TaggedSmi>(args.index(i)).value();
                add_input_bytes(smi_value.p().cast(), INT_SIZE as usize);
            } else if is_heap_number(args.index(i)) {
                let mut value = cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(args.index(i)).value();
                add_input_bytes(value.p().cast(), DOUBLE_SIZE as usize);
            } else {
                // TODO(14637): Extract bytes from more types.
            }
        }
    }
    // Avoid generating SIMD if the CPU does not support it, or it's disabled via
    // flags. Otherwise, do not limit the generated expressions and types.
    let all_options =
        WasmModuleGenerationOptions { base: EnumSet::<WasmModuleGenerationOption, i32> { bits: 3, _of: PhantomData } };
    let no_simd_options =
        WasmModuleGenerationOptions { base: EnumSet::<WasmModuleGenerationOption, i32> { bits: 2, _of: PhantomData } };
    let options: WasmModuleGenerationOptions =
        if check_hardware_supports_simd() { all_options } else { no_simd_options };
    let module_bytes = generate_random_wasm_module(
        temporary_zone,
        options,
        vector_of(input_bytes.p()).to_vector(),
        Ptr::null(),
        Ptr::null(),
    )
    .to_vector();
    // Fuzzers can set `--wasm-max-module-size` to small values and then call
    // %WasmGenerateRandomModule() (see https://crbug.com/382816108).
    if module_bytes.size() > V8_FLAGS.wasm_max_module_size.to_value() {
        return crash_unless_fuzzing(isolate);
    }
    rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"WasmGenerateRandomModule".p()));
    let maybe_module_object: MaybeDirectHandle<wasm_objects::WasmModuleObject> = {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_2, UniqueArray<u8>);
        rt::temp!(t_3, UniqueArray<u8>);
        get_wasm_engine().sync_compile(
            isolate,
            WasmEnabledFeatures::from_flags(),
            {
                *t.p().m() = CompileTimeImports::new();
                t.live()
            },
            thrower.p(),
            {
                unique_copy_of(t_2.p(), module_bytes);
                t_3.p().construct_2(t_2.live());
                t_3.live()
            },
            string_view::new(),
            MaybeDirectHandle::new(),
        )
    };
    if thrower.error() {
        fatal!(c"wasm::GenerateRandomWasmModule produced a module which did not compile: %s".p(), thrower.error_msg());
    }
    TaggedObject::from_tagged_impl(maybe_module_object.to_handle_checked().deref().base.base)
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/runtime/runtime_test_wasm.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
