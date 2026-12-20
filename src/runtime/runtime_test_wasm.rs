// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-test-wasm.cc

use crate::builtin_definitions::builtin;
use crate::experimental::redline::fast::scope::New;
use crate::include::v8_isolate;
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, ArrayBufferView};
use crate::include::v8_context::Context;
use crate::include::v8_exception::Exception;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{CompiledWasmModule, WasmModuleObject};
use crate::lib::atomic::{AtomicBaseI32, MEMORY_ORDER_SEQ_CST};
use crate::lib::map::MapWasmCompileControls;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_map::{
    UnorderedMapFunctionTypeFeedback, UnorderedMapU32U32, UnorderedMapU32Vector, eq, eq_hash_const_iterator,
};
use crate::lib::unordered_set::UnorderedSetU32;
use crate::lib::vector::{
    VectorExportData, VectorGlobalTraceEntry, VectorMemoryTraceEntry, VectorU32Allocator, VectorWasmFunction,
    VectorWasmGlobal,
};
use crate::opaque::{HeapObjectSizeTag, SharedFlagTag};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::lazy_instance::{LazyInstanceImplMutex, LeakyObject};
use crate::src::base::logging::{check, check_3, cmp_eq_impl_13, cmp_ge_impl_i32_usize, fatal, v8_fatal};
use crate::src::base::memory::{read_unaligned_value, write_unaligned_value};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{ConstVector, vector_of, vector_of_array_2};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::machine_type::{MachineRepresentation, element_size_in_bytes};
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::{AllocationHint, AllocationType, ArgumentsType, DOUBLE_SIZE, INT_SIZE, ShouldThrow};
use crate::src::copies::base::logging::{cmp_eq_impl_value_type, cmp_ge_impl_usize};
use crate::src::execution::arguments::Arguments;
use crate::src::execution::frames::{DebuggableStackFrameIterator, StackFrame, WasmFrame, WasmFrameVtable};
use crate::src::execution::isolate::{Isolate, maybe_return};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{
    DEFAULT_MODE, FixedArray, TaggedArrayBase, TaggedArrayBaseProtectedFixedArray, TaggedArrayBaseTrustedFixedArray,
    TrustedFixedArray, WeakArrayList,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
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
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedSmiUnionTrustedObject};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::Union;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime_test::print_indentation;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::trap_handler::handler_outside::get_recovered_trap_count;
use crate::src::trap_handler::trap_handler::is_trap_handler_enabled;
use crate::src::utils::utils::print_f;
use crate::src::wasm::wasm_objects;
use crate::src::wasm::compilation_hints_generation::{emit_compilation_hints_to_buffer, write_compilation_hints_to_file};
use crate::src::wasm::function_body_decoder::check_hardware_supports_simd;
use crate::src::wasm::fuzzing::random_module_generation::{
    WasmModuleGenerationOption, WasmModuleGenerationOptions, generate_random_wasm_module,
};
use crate::src::wasm::module_compiler::{TransitiveTypeFeedbackProcessor, tier_up_now_for_testing, trigger_tier_up};
use crate::src::wasm::struct_types::{StructType, StructTypeBase};
use crate::src::wasm::value_type::{ModuleTypeIndex, RefTypeKind, TypeIndex, ValueKind, ValueType, ValueTypeBase, WASM_I64};
use crate::src::wasm::wasm_code_manager::{INVALID_WASM_CODE_POINTER, NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_code_pointer_table::{WasmCodePointerTable, get_process_wide_wasm_code_pointer_table};
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{
    CallSiteFeedback, FunctionTypeFeedback, LazilyGeneratedNames, ModuleWireBytes, TypeFeedbackStorage, WasmModule,
};
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::wasm::wasm_objects::{
    UnshareStringsMode, WasmDispatchTable, WasmDispatchTableForImports, WasmExceptionPackage, WasmExportedFunction,
    WasmExportedFunctionData, WasmFunctionData, WasmInstanceObject, WasmInternalFunction, WasmMemoryObject,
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

pub unsafe fn crash_unless_fuzzing(isolate: *mut Isolate) -> TaggedObject {
    check_3!((*V8_FLAGS.p()).fuzzing, c"v8_flags.fuzzing");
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

impl New for WasmCompileControls {
    #[inline(always)]
    unsafe fn new() -> Self { WasmCompileControls::new() }
}

pub unsafe fn get_per_isolate_wasm_controls() -> *mut MapWasmCompileControls {
    // We need per-isolate controls, because we sometimes run tests in multiple
    // isolates concurrently. Methods need to hold the accompanying mutex on access.
    // To avoid upsetting the static initializer count, we lazy initialize this.
    if GET_PER_ISOLATE_WASM_CONTROLS_OBJECT_GUARD.begin() {
        LeakyObject::<MapWasmCompileControls>::construct_3(GET_PER_ISOLATE_WASM_CONTROLS_OBJECT.p());
        GET_PER_ISOLATE_WASM_CONTROLS_OBJECT_GUARD.end();
    }
    LeakyObject::<MapWasmCompileControls>::get(GET_PER_ISOLATE_WASM_CONTROLS_OBJECT.p())
}

/// We need per-isolate controls, because we sometimes run tests in multiple
/// isolates concurrently. Methods need to hold the accompanying mutex on access.
/// To avoid upsetting the static initializer count, we lazy initialize this.
pub static GET_PER_ISOLATE_WASM_CONTROLS_OBJECT: rt::Global<LeakyObject<MapWasmCompileControls>> = rt::Global::zeroed();

pub static GET_PER_ISOLATE_WASM_CONTROLS_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static G_PER_ISOLATE_WASM_CONTROLS_MUTEX: rt::Global<LazyInstanceImplMutex> = rt::Global::zeroed();

pub unsafe fn is_wasm_compile_allowed(isolate: *mut v8_isolate::Isolate, value: Local<Value>, is_async: bool) -> bool {
    let _guard =
        rt::scoped(LockGuard::<Mutex>::new(LazyInstanceImplMutex::pointer::<8>(G_PER_ISOLATE_WASM_CONTROLS_MUTEX.p())));
    let ctrls =
        MapWasmCompileControls::at_k(get_per_isolate_wasm_controls(), &raw const isolate) as *const WasmCompileControls;
    (is_async && (*ctrls).allow_any_size_for_async)
        || (Value::is_array_buffer(Local::<Value>::arrow(&raw const value))
            && ArrayBufferBase::byte_length(
                Local::<ArrayBuffer>::arrow(&value.as_array_buffer()) as *const ArrayBufferBase
            ) <= (*ctrls).max_wasm_buffer_size as usize)
        || (Value::is_array_buffer_view(Local::<Value>::arrow(&raw const value))
            && ArrayBufferView::byte_length(Local::<ArrayBufferView>::arrow(&value.as_array_buffer_view()))
                <= (*ctrls).max_wasm_buffer_size as usize)
}

/// Use the compile controls for instantiation, too
pub unsafe fn is_wasm_instantiate_allowed(
    isolate: *mut v8_isolate::Isolate,
    module_or_bytes: Local<Value>,
    is_async: bool,
) -> bool {
    let _guard =
        rt::scoped(LockGuard::<Mutex>::new(LazyInstanceImplMutex::pointer::<8>(G_PER_ISOLATE_WASM_CONTROLS_MUTEX.p())));
    let ctrls =
        MapWasmCompileControls::at_k(get_per_isolate_wasm_controls(), &raw const isolate) as *const WasmCompileControls;
    if is_async && (*ctrls).allow_any_size_for_async {
        return true;
    }
    if !Value::is_wasm_module_object(Local::<Value>::arrow(&raw const module_or_bytes)) {
        return is_wasm_compile_allowed(isolate, module_or_bytes, is_async);
    }
    let module = Local::<WasmModuleObject>::cast(module_or_bytes);
    {
        rt::temp!(t, CompiledWasmModule);
        WasmModuleObject::get_compiled_module(t.p(), Local::<WasmModuleObject>::arrow(&raw const module));
        CompiledWasmModule::get_wire_bytes_ref(t.live()).size() as u32 <= (*ctrls).max_wasm_buffer_size
    }
}

pub unsafe fn new_range_exception(isolate: *mut v8_isolate::Isolate, message: *const i8) -> Local<Value> {
    Exception::range_error(
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_one_byte(
            isolate,
            message as *const u8,
            NewStringType::Normal,
            -1,
        )),
        Local::<Value>::new(),
    )
}

pub unsafe fn throw_range_exception(isolate: *mut v8_isolate::Isolate, message: *const i8) {
    v8_isolate::Isolate::throw_exception(isolate, new_range_exception(isolate, message));
}

pub unsafe fn wasm_module_override(isolate: *mut v8_isolate::Isolate, source: Local<Value>) -> bool {
    if is_wasm_compile_allowed(isolate, source, false) {
        return false;
    }
    throw_range_exception(isolate, c"Sync compile not allowed".as_ptr());
    true
}

pub unsafe fn wasm_module_override_plain(p0: *mut v8_isolate::Isolate, p1: usize) -> bool {
    wasm_module_override(p0, rt::same_bytes(p1))
}

pub unsafe fn wasm_instance_override(isolate: *mut v8_isolate::Isolate, source: Local<Value>) -> bool {
    if is_wasm_instantiate_allowed(isolate, source, false) {
        return false;
    }
    throw_range_exception(isolate, c"Sync instantiate not allowed".as_ptr());
    true
}

pub unsafe fn wasm_instance_override_plain(p0: *mut v8_isolate::Isolate, p1: usize) -> bool {
    wasm_instance_override(p0, rt::same_bytes(p1))
}

/// Returns a callable object. The object returns the difference of its two
/// parameters when it is called.
pub unsafe fn runtime_set_wasm_compile_controls(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Returns a callable object. The object returns the difference of its two
    // parameters when it is called.
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_set_wasm_compile_controls_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_wasm_compile_controls_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    if args.length() != 2 || !is_smi_object(args.index(0)) || !is_boolean(args.index(1)) {
        return crash_unless_fuzzing(isolate);
    }
    let v8_isolate = isolate as *mut v8_isolate::Isolate;
    let block_size = args.smi_value_at(0);
    let allow_async =
        Boolean::to_bool(cast::<TaggedObject, Tagged<Boolean>, Boolean, Object>(args.index(1)).arrow(), isolate);
    let _guard =
        rt::scoped(LockGuard::<Mutex>::new(LazyInstanceImplMutex::pointer::<8>(G_PER_ISOLATE_WASM_CONTROLS_MUTEX.p())));
    let ctrl = MapWasmCompileControls::index_4(get_per_isolate_wasm_controls(), &raw const v8_isolate);
    (*ctrl).allow_any_size_for_async = allow_async;
    (*ctrl).max_wasm_buffer_size = block_size as u32;
    v8_isolate::Isolate::set_wasm_module_callback(v8_isolate, Some(wasm_module_override_plain));
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_set_wasm_instantiate_controls(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_set_wasm_instantiate_controls_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_wasm_instantiate_controls_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let v8_isolate = isolate as *mut v8_isolate::Isolate;
    v8_isolate::Isolate::set_wasm_instance_callback(v8_isolate, Some(wasm_instance_override_plain));
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn wasm_stack_size(isolate: *mut Isolate) -> i32 {
    // TODO(wasm): Fix this for mixed JS/Wasm stacks with both --trace and
    // --trace-wasm.
    let mut n: i32 = 0;
    {
        rt::local!(it = DebuggableStackFrameIterator::construct(isolate));
        while !DebuggableStackFrameIterator::done(it) {
            if DebuggableStackFrameIterator::is_wasm(it) {
                n = n.wrapping_add(1);
            }
            DebuggableStackFrameIterator::advance(it);
        }
    }
    n
}

/// TODO(jkummerow): I think this should just iterate the WasmCodePointerTable
/// directly, not individual dispatch tables.
pub unsafe fn runtime_count_unoptimized_wasm_to_js_wrapper(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // TODO(jkummerow): I think this should just iterate the WasmCodePointerTable
    // directly, not individual dispatch tables.
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_count_unoptimized_wasm_to_js_wrapper_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_count_unoptimized_wasm_to_js_wrapper_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    if args.length() != 1 || !is_wasm_instance_object(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let instance_object = cast::<TaggedObject, Tagged<WasmInstanceObject>, WasmInstanceObject, Object>(args.index(0));
    let trusted_data =
        WasmInstanceObject::trusted_data(instance_object.arrow(), IsolateForSandbox::new::<Isolate>(isolate));
    let wrapper_entry = Builtins::EmbeddedEntryOf(builtin::WasmToJsWrapperAsm);
    let mut result: i32 = 0;
    let dispatch_table = WasmTrustedInstanceData::dispatch_table_for_imports(trusted_data.arrow());
    let import_count = WasmDispatchTableForImports::length(dispatch_table.arrow());
    let cpt = get_process_wide_wasm_code_pointer_table();
    for i in 0..import_count {
        if WasmCodePointerTable::entrypoint_equal_to(
            cpt,
            WasmDispatchTableForImports::target(dispatch_table.arrow(), i),
            wrapper_entry,
        ) {
            result = result.wrapping_add(1);
        }
    }
    let dispatch_tables = WasmTrustedInstanceData::dispatch_tables(trusted_data.arrow());
    let table_count = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::ulength(
        dispatch_tables.arrow() as *const TrustedFixedArrayBase,
    ));
    for table_index in 0..table_count {
        if TaggedArrayBaseProtectedFixedArray::get_protected_fixed_array(
            dispatch_tables.arrow() as *const TaggedArrayBaseProtectedFixedArray,
            table_index,
        )
        .base
        .base
        .eq(Smi::zero().base)
        {
            continue;
        }
        let table = trusted_cast::<
            TaggedSmiUnionTrustedObject,
            Tagged<WasmDispatchTable>,
            WasmDispatchTable,
            Union<Smi, TrustedObject>,
        >(TaggedArrayBaseProtectedFixedArray::get_protected_fixed_array(
            dispatch_tables.arrow() as *const TaggedArrayBaseProtectedFixedArray,
            table_index,
        ));
        let table_size = WasmDispatchTable::length(table.arrow());
        for entry_index in 0..table_size {
            let target = WasmDispatchTable::target(table.arrow(), entry_index);
            if target.ne(INVALID_WASM_CODE_POINTER)
                && WasmCodePointerTable::entrypoint_equal_to(cpt, target, wrapper_entry)
            {
                result = result.wrapping_add(1);
            }
        }
    }
    TaggedObject::from_tagged_impl(Smi::from_int(result).base)
}

pub unsafe fn runtime_has_unoptimized_wasm_to_js_wrapper(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_has_unoptimized_wasm_to_js_wrapper_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_unoptimized_wasm_to_js_wrapper_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    if args.length() != 1 || !is_js_function(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let function = cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(args.index(0));
    let sfi = JSFunction::shared(function.arrow());
    if !SharedFunctionInfo::has_wasm_function_data(sfi.arrow(), IsolateForSandbox::new::<Isolate>(isolate)) {
        return TaggedObject::from_tagged_impl(Heap::to_boolean(Isolate::heap(isolate), false).base.base);
    }
    let func_data = SharedFunctionInfo::wasm_function_data(sfi.arrow());
    let call_target = WasmInternalFunction::call_target(WasmFunctionData::internal(func_data.arrow()).arrow());
    let wrapper_entry = Builtins::EmbeddedEntryOf(builtin::WasmToJsWrapperAsm);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(
            Isolate::heap(isolate),
            WasmCodePointerTable::entrypoint_equal_to(
                get_process_wide_wasm_code_pointer_table(),
                call_target,
                wrapper_entry,
            ),
        )
        .base
        .base,
    )
}

pub unsafe fn runtime_wasm_trace_enter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_wasm_trace_enter_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_trace_enter_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    // This isn't exposed to fuzzers so doesn't need to handle invalid arguments.
    print_indentation(wasm_stack_size(isolate));
    // Find the caller wasm frame.
    rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
    rt::local!(it = DebuggableStackFrameIterator::construct(isolate));
    let frame = WasmFrame::cast(DebuggableStackFrameIterator::frame(it) as *mut StackFrame);
    // Find the function name.
    let func_index = WasmFrame::get_innermost_function_index(frame);
    let module = WasmTrustedInstanceData::module(
        ((**(frame as *const *const WasmFrameVtable)).trusted_instance_data)(frame).arrow(),
    );
    let wire_bytes = ModuleWireBytes::new(NativeModule::wire_bytes(WasmFrame::native_module(frame)));
    let name_ref = LazilyGeneratedNames::lookup_function_name(
        &raw mut (*(module as *mut WasmModule)).lazily_generated_names,
        wire_bytes,
        func_index as u32,
    );
    let name = ModuleWireBytes::get_name_or_null(&raw const wire_bytes, name_ref);
    let code: *mut WasmCode = WasmFrame::wasm_code(frame);
    print_f(if WasmCode::is_liftoff(code) { rt::literal(b"~\0") } else { rt::literal(b"*\0") } as *const i8, rt::va!());
    if name.empty() {
        print_f(c"wasm-function[%d] {\n".as_ptr(), rt::va!(func_index));
    } else {
        print_f(c"wasm-function[%d] \"%.*s\" {\n".as_ptr(), rt::va!(func_index, name.length(), name.begin()));
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_trace_exit(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_wasm_trace_exit_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_trace_exit_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    // This isn't exposed to fuzzers so doesn't need to handle invalid arguments.
    let return_addr_smi = cast::<TaggedObject, TaggedSmi, Smi, Object>(args.index(0));
    print_indentation(wasm_stack_size(isolate));
    print_f(c"}".as_ptr(), rt::va!());
    // Find the caller wasm frame.
    rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
    rt::local!(it = DebuggableStackFrameIterator::construct(isolate));
    let frame = WasmFrame::cast(DebuggableStackFrameIterator::frame(it) as *mut StackFrame);
    let func_index = WasmFrame::get_innermost_function_index(frame);
    let module = WasmTrustedInstanceData::module(
        ((**(frame as *const *const WasmFrameVtable)).trusted_instance_data)(frame).arrow(),
    );
    let sig = (*VectorWasmFunction::index_const(&raw const (*module).functions, func_index as usize)).sig;
    let num_returns = Signature::<ValueType>::return_count(sig);
    // If we have no returns, we should have passed {Smi::zero()}.
    if num_returns == 1 {
        let return_type = Signature::<ValueType>::get_return(sig, 0);
        match return_type.base.kind() {
            ValueKind::I32 => {
                let value = read_unaligned_value::<i32>(return_addr_smi.base.ptr());
                print_f(c" -> %d\n".as_ptr(), rt::va!(value));
            }
            ValueKind::I64 => {
                let value = read_unaligned_value::<isize>(return_addr_smi.base.ptr());
                print_f(c" -> %ld\n".as_ptr(), rt::va!(value));
            }
            ValueKind::F32 => {
                let value = read_unaligned_value::<f32>(return_addr_smi.base.ptr());
                print_f(c" -> %f\n".as_ptr(), rt::va!(value as f64));
            }
            ValueKind::F64 => {
                let value = read_unaligned_value::<f64>(return_addr_smi.base.ptr());
                print_f(c" -> %f\n".as_ptr(), rt::va!(value));
            }
            _ => {
                print_f(c" -> Unsupported type\n".as_ptr(), rt::va!());
            }
        }
    } else {
        // TODO(wasm) Handle multiple return values.
        print_f(c"\n".as_ptr(), rt::va!());
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn disallow_wasm_codegen_from_strings_callback(context: Local<Context>, source: Local<String>) -> bool {
    false
}

pub unsafe fn disallow_wasm_codegen_from_strings_callback_plain(p0: usize, p1: usize) -> bool {
    disallow_wasm_codegen_from_strings_callback(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn runtime_disallow_wasm_codegen(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_disallow_wasm_codegen_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_disallow_wasm_codegen_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    if args.length() != 1 || !is_boolean(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let flag = Boolean::to_bool(cast::<TaggedObject, Tagged<Boolean>, Boolean, Object>(args.index(0)).arrow(), isolate);
    let v8_isolate = isolate as *mut v8_isolate::Isolate;
    v8_isolate::Isolate::set_allow_wasm_code_generation_callback(
        v8_isolate,
        if flag { Some(disallow_wasm_codegen_from_strings_callback_plain) } else { None },
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_is_wasm_code(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_is_wasm_code_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_wasm_code_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    if args.length() != 1 || !is_js_function(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let function = cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(args.index(0));
    let code = JSFunction::code(function.arrow(), IsolateForSandbox::new::<Isolate>(isolate));
    let is_js_to_wasm = matches!(Code::kind(code.arrow()), CodeKind::JS_TO_WASM_FUNCTION)
        || Code::builtin_id(code.arrow()) == builtin::JSToWasmWrapper;
    TaggedObject::from_tagged_impl(Heap::to_boolean(Isolate::heap(isolate), is_js_to_wasm).base.base)
}

pub unsafe fn runtime_is_wasm_trap_handler_enabled(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_is_wasm_trap_handler_enabled_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_wasm_trap_handler_enabled_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    TaggedObject::from_tagged_impl(Heap::to_boolean(Isolate::heap(isolate), is_trap_handler_enabled()).base.base)
}

pub unsafe fn runtime_is_wasm_partial_oob_write_noop(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_is_wasm_partial_oob_write_noop_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_wasm_partial_oob_write_noop_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap(isolate), (*V8_FLAGS.p()).wasm_partial_oob_writes_are_noops.to_bool()).base.base,
    )
}

pub unsafe fn runtime_generate_wasm_compilation_hints(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_generate_wasm_compilation_hints_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_generate_wasm_compilation_hints_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    if !(*V8_FLAGS.p()).wasm_generate_compilation_hints.to_bool()
        && !(*V8_FLAGS.p()).trace_wasm_generate_compilation_hints.to_bool()
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    if args.length() != 1 || !is_wasm_instance_object(args.index(0)) {
        print_f(c"Pass a Wasm instance as the first and only argument!\n".as_ptr(), rt::va!());
        return crash_unless_fuzzing(isolate);
    }
    let instance = cast::<TaggedObject, Tagged<WasmInstanceObject>, WasmInstanceObject, Object>(args.index(0));
    let native_module = WasmTrustedInstanceData::native_module(
        WasmInstanceObject::trusted_data(instance.arrow(), IsolateForSandbox::new::<Isolate>(isolate)).arrow(),
    );
    let module = NativeModule::module(native_module);
    TransitiveTypeFeedbackProcessor::process_all(
        isolate,
        WasmInstanceObject::trusted_data(instance.arrow(), IsolateForSandbox::new::<Isolate>(isolate)),
    );
    if (*V8_FLAGS.p()).trace_wasm_generate_compilation_hints.to_bool() {
        let _compilation_hints_mutex_guard =
            rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(module as *mut WasmModule)).compilation_hints_mutex));
        let _mutex = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(module as *mut WasmModule)).type_feedback.mutex));
        let num_imported_functions = (*module).num_imported_functions as i32;
        let num_total_functions = VectorWasmFunction::size(&raw const (*module).functions) as i32;
        for i in num_imported_functions..num_total_functions {
            rt::object!(code_ref_scope = WasmCodeRefScope::construct());
            let code = NativeModule::get_code(native_module, i as u32);
            if !code.is_null() {
                if !WasmCode::is_liftoff(code) {
                    print_f(c"You're holding it wrong! Don't call %%GenerateWasmCompilationHints after triggering tier-up!\n".as_ptr(), rt::va!());
                    return crash_unless_fuzzing(isolate);
                }
                if UnorderedSetU32::contains(&raw const (*(module as *mut WasmModule)).marked_for_tierup, &(i as u32)) {
                    print_f(c"%d: optimized\n".as_ptr(), rt::va!(i));
                } else {
                    print_f(c"%d: compiled\n".as_ptr(), rt::va!(i));
                }
            } else {
                print_f(c"%d: uncompiled\n".as_ptr(), rt::va!(i));
            }
        }
        let feedback = &raw mut (*(module as *mut WasmModule)).type_feedback.feedback_for_function;
        for func_index in num_imported_functions..num_total_functions {
            print_f(c"%d".as_ptr(), rt::va!(func_index));
            let it = UnorderedMapFunctionTypeFeedback::find_u32(feedback, &(func_index as u32));
            if eq::<u32, FunctionTypeFeedback>(it, UnorderedMapFunctionTypeFeedback::end(feedback)) {
                print_f(c" no feedback\n".as_ptr(), rt::va!());
                continue;
            }
            print_f(c"\n".as_ptr(), rt::va!());
            let feedback_for_function = &raw mut (*it.arrow()).second;
            let mut num_slot: usize = 0;
            while num_slot < <UniqueArray<CallSiteFeedback>>::size(&raw const (*feedback_for_function).feedback_vector)
            {
                let slot = <UniqueArray<CallSiteFeedback>>::index_3(
                    &raw const (*feedback_for_function).feedback_vector,
                    num_slot,
                );
                let mut total_count_at_slot: i32 = 0;
                for call in 0..CallSiteFeedback::num_cases(slot) {
                    total_count_at_slot = total_count_at_slot.wrapping_add(CallSiteFeedback::call_count(slot, call));
                }
                print_f(
                    c"  slot %d, offset %d: total relative call count %lf\n".as_ptr(),
                    rt::va!(
                        num_slot as i32,
                        *VectorU32Allocator::index(
                            UnorderedMapU32Vector::index_move(
                                &raw mut (*(module as *mut WasmModule)).feedback_slots_to_wire_byte_offsets,
                                &mut (func_index as u32)
                            ),
                            num_slot
                        ),
                        total_count_at_slot as f64 / (*feedback_for_function).num_invocations as f64
                    ),
                );
                if *<UniqueArray<u32>>::index(&raw const (*feedback_for_function).call_targets, num_slot)
                    != FunctionTypeFeedback::CALL_INDIRECT
                    && *<UniqueArray<u32>>::index(&raw const (*feedback_for_function).call_targets, num_slot)
                        != FunctionTypeFeedback::CALL_REF
                {
                    print_f(c"    direct call to %d\n".as_ptr(), rt::va!(CallSiteFeedback::function_index(slot, 0)));
                } else {
                    let mut call: i32 = 0;
                    while call < CallSiteFeedback::num_cases(slot) {
                        // We floor the percentage so we do not end up with a sum of over
                        // 100.
                        print_f(
                            c"    call to %d, percentage %d\n".as_ptr(),
                            rt::va!(
                                CallSiteFeedback::function_index(slot, call),
                                rt::f64_to_i32(rt::math::floor(
                                    CallSiteFeedback::call_count(slot, call) as f64 * 1e02 / total_count_at_slot as f64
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
    if (*V8_FLAGS.p()).wasm_generate_compilation_hints.to_bool() {
        rt::object!(
            zone = Zone::construct(Isolate::allocator(isolate), c"wasm::EmitCompilationHintsToBuffer".as_ptr())
        );
        let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
        emit_compilation_hints_to_buffer(&raw mut buffer, native_module);
        write_compilation_hints_to_file(&raw mut buffer, native_module);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_get_wasm_recovered_trap_count(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_get_wasm_recovered_trap_count_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_wasm_recovered_trap_count_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let trap_count = get_recovered_trap_count();
    FactoryBase::<Factory>::new_number_from_size(Isolate::factory(isolate) as *mut FactoryBase<Factory>, trap_count)
        .deref_3()
        .base
}

pub unsafe fn runtime_get_wasm_exception_tag_id(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_get_wasm_exception_tag_id_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_wasm_exception_tag_id_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 2
        || !is_wasm_exception_package(args.index(0))
        || !is_wasm_instance_object(args.index(1))
        || !WasmTrustedInstanceData::has_tags_table(
            WasmInstanceObject::trusted_data(
                args.at::<WasmInstanceObject>(1).arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(isolate),
            )
            .arrow(),
        )
    {
        return crash_unless_fuzzing(isolate);
    }
    let exception = DirectHandle::<WasmExceptionPackage>::from_handle(args.at::<WasmExceptionPackage>(0));
    let instance_object = DirectHandle::<WasmInstanceObject>::from_handle(args.at::<WasmInstanceObject>(1));
    let trusted_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
        WasmInstanceObject::trusted_data(
            instance_object.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(isolate),
        ),
        isolate,
    );
    let tag = WasmExceptionPackage::get_exception_tag(isolate, exception);
    check!(is_wasm_exception_tag(tag.deref_object()), c"IsWasmExceptionTag(*tag)");
    let tags_table = DirectHandle::<TrustedFixedArray>::with_object(
        WasmTrustedInstanceData::tags_table(trusted_data.arrow().arrow().arrow()),
        isolate,
    );
    let tags_table_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
        tags_table.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
    ));
    for index in 0..tags_table_len {
        if TaggedArrayBaseTrustedFixedArray::get(
            tags_table.arrow().arrow().arrow() as *const TaggedArrayBaseTrustedFixedArray,
            index,
        )
        .base
        .eq(tag.deref_object().base)
        {
            return TaggedObject::from_tagged_impl(Smi::from_uint(index).base);
        }
    }
    crash_unless_fuzzing(isolate)
}

pub unsafe fn runtime_get_wasm_exception_values(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_get_wasm_exception_values_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_wasm_exception_values_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 || !is_wasm_exception_package(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let exception = DirectHandle::<WasmExceptionPackage>::from_handle(args.at::<WasmExceptionPackage>(0));
    let values_obj = WasmExceptionPackage::get_exception_values(isolate, exception);
    if !is_fixed_array(values_obj.deref_object()) {
        // Only called with correct input (unless fuzzing).
        return crash_unless_fuzzing(isolate);
    }
    let values = cast::<DirectHandle<Object>, DirectHandle<FixedArray>, FixedArray, Object>(values_obj);
    let values_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
        values.arrow().arrow().arrow() as *const FixedArrayBase,
    ));
    let externalized_values = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        values_len,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    for i in 0..values_len {
        let mut value = DirectHandle::<Object>::with_object_object(
            <TaggedArrayBase<FixedArray, Object>>::get(
                values.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ),
            isolate,
        );
        if is_wasm_null(value.deref_object()) {
            value = DirectHandle::<Object>::from_handle_null(FactoryBase::<Factory>::null_value(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase<Factory>));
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
        }
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            externalized_values.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            i,
            value.deref_object(),
            DEFAULT_MODE,
        );
    }
    TaggedObject::from_tagged_impl(
        Factory::new_js_array_with_elements(
            Isolate::factory(isolate),
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(externalized_values),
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_wasm_get_number_of_instances_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_get_number_of_instances_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    if args.length() != 1 || !is_wasm_module_object(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let module_obj = cast::<TaggedObject, Tagged<wasm_objects::WasmModuleObject>, wasm_objects::WasmModuleObject, Object>(
        args.index(0),
    );
    let mut instance_count: u32 = 0;
    let weak_instance_list =
        Script::wasm_weak_instance_list(wasm_objects::WasmModuleObject::script(module_obj.arrow()).arrow());
    let weak_instance_len =
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(weak_instance_list.arrow()));
    for i in 0..weak_instance_len {
        if WeakArrayList::get(weak_instance_list.arrow(), i).base.is_weak() {
            instance_count = instance_count.wrapping_add(1);
        }
    }
    TaggedObject::from_tagged_impl(Smi::from_uint(instance_count).base)
}

pub unsafe fn runtime_wasm_num_code_spaces(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_wasm_num_code_spaces_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_num_code_spaces_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 || !is_js_object(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let argument = DirectHandle::<JSObject>::from_handle(args.at::<JSObject>(0));
    let num_spaces: usize = if is_wasm_instance_object_heap_object(argument.deref().base) {
        NativeModule::get_number_of_code_spaces_for_testing(WasmTrustedInstanceData::native_module(
            WasmInstanceObject::trusted_data(
                cast::<Tagged<JSObject>, Tagged<WasmInstanceObject>, WasmInstanceObject, JSObject>(argument.deref())
                    .arrow(),
                IsolateForSandbox::new::<Isolate>(isolate),
            )
            .arrow(),
        ))
    } else if is_wasm_module_object_heap_object(argument.deref().base) {
        NativeModule::get_number_of_code_spaces_for_testing(CppGCManagedPtr::<NativeModule>::arrow(
            &mut rt::scoped(wasm_objects::WasmModuleObject::native_module(
                cast::<
                    Tagged<JSObject>,
                    Tagged<wasm_objects::WasmModuleObject>,
                    wasm_objects::WasmModuleObject,
                    JSObject,
                >(argument.deref())
                .arrow(),
            ))
            .0,
        ))
    } else {
        return crash_unless_fuzzing(isolate);
    };
    FactoryBase::<Factory>::new_number_from_size(Isolate::factory(isolate) as *mut FactoryBase<Factory>, num_spaces)
        .deref_3()
        .base
}

pub unsafe fn runtime_wasm_trace_global(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_wasm_trace_global_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_trace_global_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    check_3!((*V8_FLAGS.p()).trace_wasm_globals, c"v8_flags.trace_wasm_globals");
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    if args.length() != 1 || !is_smi_object(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let info_addr = cast::<TaggedObject, TaggedSmi, Smi, Object>(args.index(0));
    let info = info_addr.base.ptr() as *mut GlobalTracingInfo;
    rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
    rt::local!(it = DebuggableStackFrameIterator::construct(isolate));
    let frame = WasmFrame::cast(DebuggableStackFrameIterator::frame(it) as *mut StackFrame);
    let module = WasmTrustedInstanceData::module(
        ((**(frame as *const *const WasmFrameVtable)).trusted_instance_data)(frame).arrow(),
    );
    let global = VectorWasmGlobal::index_const(&raw const (*module).globals, (*info).global_index as usize);
    let tier = WasmCode::tier(WasmFrame::wasm_code(frame));
    let value = WasmTrustedInstanceData::get_global_value(
        ((**(frame as *const *const WasmFrameVtable)).trusted_instance_data)(frame).arrow(),
        isolate,
        global,
    );
    let mut trace_entry = GlobalTraceEntry {
        function_index: WasmFrame::get_innermost_function_index(frame),
        global_index: (*info).global_index,
        frame_position: ((**(frame as *const *const WasmFrameVtable)).position)(frame),
        tier,
        kind: (*global).type_.base.kind(),
        is_store: (*info).is_store != 0,
        value_bytes: [0; 16],
    };
    let _cmp = cmp_ge_impl_usize(size_of::<[u8; 16]>(), WasmValue::type_(&raw const value).base.value_kind_size());
    rt::check!(_cmp, v8_fatal, c"sizeof(trace_entry.value_bytes) >= value.type().value_kind_size()");
    if WasmValue::type_(&raw const value).base.is_numeric() {
        WasmValue::copy_to(&raw const value, &raw mut trace_entry.value_bytes as *mut u8);
    } else {
        let ref_handle = WasmValue::to_ref(&raw const value);
        write_unaligned_value::<usize>(
            &raw mut trace_entry.value_bytes as *mut u8 as usize,
            ref_handle.deref_object().base.ptr(),
        );
    }
    let traces = get_wasm_traces_for_testing();
    if (*traces).should_store_trace {
        VectorGlobalTraceEntry::push_back_5(&raw mut (*traces).global_trace, &raw const trace_entry);
    } else {
        rt::object!(ss = basic_ostringstream::construct());
        print_global_trace_string(&raw const trace_entry, WasmFrame::native_module(frame), ss as *mut basic_ostream);
        print_str(ss as *mut basic_ostream, c"\n".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            print_f(
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_ostringstream::str(t.p(), ss);
                    t.live()
                })),
            );
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_trace_memory(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_wasm_trace_memory_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_trace_memory_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    if args.length() != 1 || !is_smi_object(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let info_addr = cast::<TaggedObject, TaggedSmi, Smi, Object>(args.index(0));
    let info = info_addr.base.ptr() as *mut MemoryTracingInfo;
    // Find the caller wasm frame.
    rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
    rt::local!(it = DebuggableStackFrameIterator::construct(isolate));
    check!(!DebuggableStackFrameIterator::done(it), c"!it.done()");
    check!(DebuggableStackFrameIterator::is_wasm(it), c"it.is_wasm()");
    let frame = WasmFrame::cast(DebuggableStackFrameIterator::frame(it) as *mut StackFrame);
    let tier = WasmCode::tier(WasmFrame::wasm_code(frame));
    let mem_rep = MachineRepresentation::machine_representation((*info).mem_rep);
    let address = (BackingStore::buffer_start(CppGCManagedPtr::<BackingStore>::arrow(
        &mut rt::scoped(WasmMemoryObject::backing_store(
            WasmTrustedInstanceData::memory_object(
                ((**(frame as *const *const WasmFrameVtable)).trusted_instance_data)(frame).arrow(),
                (*info).mem_index as i32,
            )
            .arrow(),
        ))
        .0,
    )) as usize)
        .wrapping_add((*info).offset);
    let mut trace_entry = MemoryTraceEntry {
        offset: (*info).offset,
        function_index: WasmFrame::get_innermost_function_index(frame),
        mem_index: (*info).mem_index,
        frame_position: ((**(frame as *const *const WasmFrameVtable)).position)(frame),
        tier,
        representation: mem_rep,
        is_store: (*info).is_store != 0,
        value_bytes: [0; 16],
    };
    let mem_rep_size = element_size_in_bytes(mem_rep);
    let _cmp = cmp_ge_impl_i32_usize(size_of::<[u8; 16]>(), mem_rep_size);
    rt::check!(_cmp, v8_fatal, c"sizeof(trace_entry.value_bytes) >= mem_rep_size");
    rt::memcpy(&raw mut trace_entry.value_bytes as *mut rt::c_void, address as *mut rt::c_void, mem_rep_size as usize);
    let traces = get_wasm_traces_for_testing();
    if (*traces).should_store_trace {
        VectorMemoryTraceEntry::push_back_5(&raw mut (*traces).memory_trace, &raw const trace_entry);
    } else {
        rt::object!(ss = basic_ostringstream::construct());
        print_memory_trace_string(&raw const trace_entry, WasmFrame::native_module(frame), ss as *mut basic_ostream);
        print_str(ss as *mut basic_ostream, c"\n".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            print_f(
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_ostringstream::str(t.p(), ss);
                    t.live()
                })),
            );
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_tier_up_function(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_wasm_tier_up_function_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_tier_up_function_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    if (*V8_FLAGS.p()).wasm_generate_compilation_hints.to_bool()
        || (*V8_FLAGS.p()).trace_wasm_generate_compilation_hints.to_bool()
    {
        // These flags expect functions to remain compiled with Liftoff.
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    if args.length() != 1 || !WasmExportedFunction::is_wasm_exported_function(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let exp_fun = cast::<TaggedObject, Tagged<WasmExportedFunction>, WasmExportedFunction, Object>(args.index(0));
    let func_data = SharedFunctionInfo::wasm_exported_function_data(
        JSFunction::shared(exp_fun.arrow() as *const JSFunction).arrow(),
    );
    let trusted_data = WasmExportedFunctionData::instance_data(func_data.arrow());
    let func_index = WasmExportedFunctionData::function_index(func_data.arrow());
    let native_module = WasmTrustedInstanceData::native_module(trusted_data.arrow());
    let module = NativeModule::module(native_module);
    if (func_index as u32) < (*module).num_imported_functions
        || func_index as u32 as usize >= VectorWasmFunction::size(&raw const (*module).functions)
    {
        return crash_unless_fuzzing(isolate);
    }
    tier_up_now_for_testing(isolate, trusted_data, func_index);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_trigger_tier_up_for_testing(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_wasm_trigger_tier_up_for_testing_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_trigger_tier_up_for_testing_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    if (*V8_FLAGS.p()).wasm_generate_compilation_hints.to_bool()
        || (*V8_FLAGS.p()).trace_wasm_generate_compilation_hints.to_bool()
    {
        // These flags expect functions to remain compiled with Liftoff.
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    if args.length() != 1 || !WasmExportedFunction::is_wasm_exported_function(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let exp_fun = cast::<TaggedObject, Tagged<WasmExportedFunction>, WasmExportedFunction, Object>(args.index(0));
    let func_data = SharedFunctionInfo::wasm_exported_function_data(
        JSFunction::shared(exp_fun.arrow() as *const JSFunction).arrow(),
    );
    let trusted_data = WasmExportedFunctionData::instance_data(func_data.arrow());
    let func_index = WasmExportedFunctionData::function_index(func_data.arrow());
    let native_module = WasmTrustedInstanceData::native_module(trusted_data.arrow());
    let module = NativeModule::module(native_module);
    if (func_index as u32) < (*module).num_imported_functions
        || func_index as u32 as usize >= VectorWasmFunction::size(&raw const (*module).functions)
    {
        return crash_unless_fuzzing(isolate);
    }
    trigger_tier_up(isolate, trusted_data, func_index);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn create_wasm_object(
    isolate: *mut Isolate,
    module_bytes: ConstVector<u8>,
    is_struct: bool,
) -> TaggedObject {
    if module_bytes.size() > (*V8_FLAGS.p()).wasm_max_module_size.to_usize() {
        return crash_unless_fuzzing(isolate);
    }
    // Create and compile the wasm module.
    rt::object!(thrower = ErrorThrower::construct(isolate, c"CreateWasmObject".as_ptr()));
    rt::local!(bytes, UniqueArray<u8, *const u8>);
    {
        rt::temp!(t, UniqueArray<u8>);
        unique_copy_of::<u8, ConstVector<u8>, ConstVector<u8>>(t.p(), module_bytes);
        UniqueArray::<u8, *const u8>::construct_2(bytes, t.live());
    }
    let _bytes = rt::guard(bytes);
    let engine = get_wasm_engine();
    let maybe_module_object: MaybeDirectHandle<wasm_objects::WasmModuleObject> = {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_2, UniqueArray<u8, *const u8>);
        WasmEngine::sync_compile(
            engine,
            isolate,
            WasmEnabledFeatures::new(),
            {
                CompileTimeImports::construct(t.p());
                t.live()
            },
            thrower,
            {
                UniqueArray::<u8, *const u8>::construct(t_2.p(), bytes);
                t_2.live()
            },
            basic_string_view::<i8, CharTraitsI8>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
    };
    check!(!ErrorThrower::error(thrower), c"!thrower.error()");
    let mut module_object = DirectHandle::<wasm_objects::WasmModuleObject>::new();
    if !maybe_module_object.to_handle(&raw mut module_object) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // Instantiate the module.
    let maybe_instance = WasmEngine::sync_instantiate(
        engine,
        isolate,
        thrower,
        module_object,
        MaybeDirectHandle::<JSReceiver>::from_handle::<JSReceiver>(Handle::<JSReceiver>::null()),
        MaybeDirectHandle::<Map>::new(),
    );
    check!(!ErrorThrower::error(thrower), c"!thrower.error()");
    let mut instance = DirectHandle::<WasmInstanceObject>::new();
    if !maybe_instance.to_handle(&raw mut instance) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::scoped!(
        CppGCManagedPtr<NativeModule>,
        native_module = wasm_objects::WasmModuleObject::native_module(module_object.arrow().arrow().arrow())
    );
    let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module));
    rt::local!(value = WasmValue::construct_from_isize(0x7AADF00DBAADF00D));
    let type_index = ModuleTypeIndex { base: TypeIndex { index: 0 } };
    let map = cast::<TaggedObject, Tagged<Map>, Map, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
        WasmTrustedInstanceData::managed_object_maps(
            WasmInstanceObject::trusted_data(
                instance.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(isolate),
            )
            .arrow(),
        )
        .arrow() as *const TaggedArrayBase<FixedArray, Object>,
        type_index.base.index,
    ));
    if is_struct {
        let struct_type = WasmModule::struct_type(module, type_index);
        let _cmp = cmp_eq_impl_13::<u32, i32>(StructTypeBase::field_count(struct_type as *const StructTypeBase), 1);
        rt::check!(_cmp, v8_fatal, c"struct_type->field_count() == 1");
        let _cmp = cmp_eq_impl_value_type(StructType::field(struct_type, 0), WASM_I64);
        rt::check!(_cmp, v8_fatal, c"struct_type->field(0) == wasm::kWasmI64");
        TaggedObject::from_tagged_impl(
            Factory::new_wasm_struct(
                Isolate::factory(isolate),
                struct_type,
                value,
                direct_handle_tagged::<Tagged<Map>, Map>(map, isolate),
            )
            .deref()
            .base
            .base,
        )
    } else {
        let _cmp = cmp_eq_impl_value_type((*WasmModule::array_type(module, type_index)).element_type(), WASM_I64);
        rt::check!(_cmp, v8_fatal, c"module->array_type(type_index)->element_type() == wasm::kWasmI64");
        TaggedObject::from_tagged_impl(
            Factory::new_wasm_array(
                Isolate::factory(isolate),
                WASM_I64.to_value_type(),
                1,
                *value,
                direct_handle_tagged::<Tagged<Map>, Map>(map, isolate),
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
pub unsafe fn create_dummy_wasm_look_alike_for_fuzzing(isolate: *mut Isolate) -> TaggedObject {
    let obj = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(Isolate::factory(isolate)));
    check!(is_js_receiver_heap_object(obj.deref().base), c"IsJSReceiver(*obj)");
    maybe_return!(
        JSReceiver::set_integrity_level(
            isolate,
            cast::<DirectHandle<JSObject>, DirectHandle<JSReceiver>, JSReceiver, JSObject>(obj),
            FROZEN,
            ShouldThrow::ThrowOnError
        ),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(obj.deref().base.base)
}

/// Creates a new wasm struct with one i64 (value 0x7AADF00DBAADF00D).
pub unsafe fn runtime_wasm_struct(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Creates a new wasm struct with one i64 (value 0x7AADF00DBAADF00D).
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_wasm_struct_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_struct_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if (*V8_FLAGS.p()).jitless.to_bool() && !FlagValues::WASM_JITLESS.to_bool() {
        return create_dummy_wasm_look_alike_for_fuzzing(isolate);
    }
    // Recreate with:
    // d8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');
    // let builder = new WasmModuleBuilder();
    // let struct = builder.addStruct([makeField(WASM_I64, false)]);
    // builder.instantiate();
    create_wasm_object(isolate, vector_of_array_2::<u8, 17>(WASM_MODULE_BYTES.p()), true)
}

/// Recreate with:
/// d8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');
/// let builder = new WasmModuleBuilder();
/// let struct = builder.addStruct([makeField(WASM_I64, false)]);
/// builder.instantiate();
pub static WASM_MODULE_BYTES: rt::Const<[u8; 17]> =
    rt::Const::new([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 7, 1, 0x50, 0, 0x5f, 1, 0x7e, 0]);

/// Creates a new wasm array of type i64 with one element (0x7AADF00DBAADF00D).
pub unsafe fn runtime_wasm_array(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // Creates a new wasm array of type i64 with one element (0x7AADF00DBAADF00D).
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_wasm_array_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_array_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if (*V8_FLAGS.p()).jitless.to_bool() && !FlagValues::WASM_JITLESS.to_bool() {
        return create_dummy_wasm_look_alike_for_fuzzing(isolate);
    }
    // Recreate with:
    // d8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');
    // let builder = new WasmModuleBuilder();
    // let array = builder.addArray(WASM_I64, false);
    // builder.instantiate();
    create_wasm_object(isolate, vector_of_array_2::<u8, 16>(RUNTIME_WASM_ARRAY_IMPL_WASM_MODULE_BYTES.p()), false)
}

/// Recreate with:
/// d8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');
/// let builder = new WasmModuleBuilder();
/// let array = builder.addArray(WASM_I64, false);
/// builder.instantiate();
pub static RUNTIME_WASM_ARRAY_IMPL_WASM_MODULE_BYTES: rt::Const<[u8; 16]> =
    rt::Const::new([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 6, 1, 0x50, 0, 0x5e, 0x7e, 0]);

pub unsafe fn runtime_wasm_enter_debugging(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_wasm_enter_debugging_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_enter_debugging_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    WasmEngine::enter_debugging_for_isolate(get_wasm_engine(), isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_leave_debugging(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_wasm_leave_debugging_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_leave_debugging_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    WasmEngine::leave_debugging_for_isolate(get_wasm_engine(), isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_is_wasm_debug_function(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_is_wasm_debug_function_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_wasm_debug_function_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    if args.length() != 1 || !WasmExportedFunction::is_wasm_exported_function(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let exp_fun = cast::<TaggedObject, Tagged<WasmExportedFunction>, WasmExportedFunction, Object>(args.index(0));
    let data = SharedFunctionInfo::wasm_exported_function_data(
        JSFunction::shared(exp_fun.arrow() as *const JSFunction).arrow(),
    );
    let native_module =
        WasmTrustedInstanceData::native_module(WasmExportedFunctionData::instance_data(data.arrow()).arrow());
    let module = NativeModule::module(native_module);
    let func_index = WasmExportedFunctionData::function_index(data.arrow()) as u32;
    if func_index < (*module).num_imported_functions
        || func_index as usize >= VectorWasmFunction::size(&raw const (*module).functions)
    {
        return crash_unless_fuzzing(isolate);
    }
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    let code = NativeModule::get_code(native_module, func_index);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(
            Isolate::heap(isolate),
            !code.is_null()
                && WasmCode::is_liftoff(code)
                && !matches!(WasmCode::for_debugging(code), ForDebugging::NotForDebugging),
        )
        .base
        .base,
    )
}

pub unsafe fn runtime_is_liftoff_function(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_is_liftoff_function_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_liftoff_function_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    if args.length() != 1 || !WasmExportedFunction::is_wasm_exported_function(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let exp_fun = cast::<TaggedObject, Tagged<WasmExportedFunction>, WasmExportedFunction, Object>(args.index(0));
    let data = SharedFunctionInfo::wasm_exported_function_data(
        JSFunction::shared(exp_fun.arrow() as *const JSFunction).arrow(),
    );
    let native_module =
        WasmTrustedInstanceData::native_module(WasmExportedFunctionData::instance_data(data.arrow()).arrow());
    let module = NativeModule::module(native_module);
    let func_index = WasmExportedFunctionData::function_index(data.arrow()) as u32;
    if func_index < (*module).num_imported_functions
        || func_index as usize >= VectorWasmFunction::size(&raw const (*module).functions)
    {
        return crash_unless_fuzzing(isolate);
    }
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    let code = NativeModule::get_code(native_module, func_index);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap(isolate), !code.is_null() && WasmCode::is_liftoff(code)).base.base,
    )
}

pub unsafe fn runtime_is_turbo_fan_function(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_is_turbo_fan_function_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_turbo_fan_function_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    if args.length() != 1 || !WasmExportedFunction::is_wasm_exported_function(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let exp_fun = cast::<TaggedObject, Tagged<WasmExportedFunction>, WasmExportedFunction, Object>(args.index(0));
    let data = SharedFunctionInfo::wasm_exported_function_data(
        JSFunction::shared(exp_fun.arrow() as *const JSFunction).arrow(),
    );
    let native_module =
        WasmTrustedInstanceData::native_module(WasmExportedFunctionData::instance_data(data.arrow()).arrow());
    let module = NativeModule::module(native_module);
    let func_index = WasmExportedFunctionData::function_index(data.arrow()) as u32;
    if func_index < (*module).num_imported_functions
        || func_index as usize >= VectorWasmFunction::size(&raw const (*module).functions)
    {
        return crash_unless_fuzzing(isolate);
    }
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    let code = NativeModule::get_code(native_module, func_index);
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap(isolate), !code.is_null() && WasmCode::is_turbofan(code)).base.base,
    )
}

pub unsafe fn runtime_is_uncompiled_wasm_function(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_is_uncompiled_wasm_function_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_uncompiled_wasm_function_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    if args.length() != 1 || !WasmExportedFunction::is_wasm_exported_function(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let exp_fun = cast::<TaggedObject, Tagged<WasmExportedFunction>, WasmExportedFunction, Object>(args.index(0));
    let data = SharedFunctionInfo::wasm_exported_function_data(
        JSFunction::shared(exp_fun.arrow() as *const JSFunction).arrow(),
    );
    let native_module =
        WasmTrustedInstanceData::native_module(WasmExportedFunctionData::instance_data(data.arrow()).arrow());
    let module = NativeModule::module(native_module);
    let func_index = WasmExportedFunctionData::function_index(data.arrow()) as u32;
    if func_index < (*module).num_imported_functions
        || func_index as usize >= VectorWasmFunction::size(&raw const (*module).functions)
    {
        return crash_unless_fuzzing(isolate);
    }
    TaggedObject::from_tagged_impl(
        Heap::to_boolean(Isolate::heap(isolate), !NativeModule::has_code(native_module, func_index)).base.base,
    )
}

pub unsafe fn runtime_freeze_wasm_lazy_compilation(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_freeze_wasm_lazy_compilation_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_freeze_wasm_lazy_compilation_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    // This isn't exposed to fuzzers so doesn't need to handle invalid arguments.
    let instance_object = cast::<TaggedObject, Tagged<WasmInstanceObject>, WasmInstanceObject, Object>(args.index(0));
    NativeModule::set_lazy_compile_frozen(
        CppGCManagedPtr::<NativeModule>::arrow(
            &mut rt::scoped(wasm_objects::WasmModuleObject::native_module(
                WasmInstanceObject::module_object(instance_object.arrow()).arrow(),
            ))
            .0,
        ),
        true,
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_flush_liftoff_code(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_flush_liftoff_code_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_flush_liftoff_code_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    if !(*V8_FLAGS.p()).flush_liftoff_code.to_bool() {
        return crash_unless_fuzzing(isolate);
    }
    WasmEngine::flush_liftoff_code(get_wasm_engine());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_wasm_trigger_code_gc(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_wasm_trigger_code_gc_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_trigger_code_gc_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    WasmEngine::trigger_code_gc_for_testing(get_wasm_engine());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_estimate_current_memory_consumption(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_estimate_current_memory_consumption_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_estimate_current_memory_consumption_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _shs = rt::scoped(HandleScope::new(isolate));
    let result = WasmEngine::estimate_current_memory_consumption(get_wasm_engine());
    FactoryBase::<Factory>::new_number_from_size(Isolate::factory(isolate) as *mut FactoryBase<Factory>, result)
        .deref_3()
        .base
}

pub unsafe fn runtime_wasm_compiled_export_wrappers_count(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_wasm_compiled_export_wrappers_count_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_compiled_export_wrappers_count_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let count = AtomicBaseI32::load(
        &raw const (*StatsCounter::get_internal_pointer(Counters::wasm_compiled_export_wrapper(Isolate::counters(
            isolate,
        ))))
        .base
        .base,
        MEMORY_ORDER_SEQ_CST,
    );
    TaggedObject::from_tagged_impl(Smi::from_int(count).base)
}

pub unsafe fn runtime_wasm_deopts_executed_count(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_wasm_deopts_executed_count_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_deopts_executed_count_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let count = WasmEngine::get_deopts_executed_count(get_wasm_engine());
    TaggedObject::from_tagged_impl(Smi::from_int(count).base)
}

pub unsafe fn runtime_wasm_deopts_executed_for_function(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_wasm_deopts_executed_for_function_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_deopts_executed_for_function_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    if args.length() != 1 || !WasmExportedFunction::is_wasm_exported_function(args.index(0)) {
        return crash_unless_fuzzing(isolate);
    }
    let exp_fun = cast::<TaggedObject, Tagged<WasmExportedFunction>, WasmExportedFunction, Object>(args.index(0));
    let func_data = SharedFunctionInfo::wasm_exported_function_data(
        JSFunction::shared(exp_fun.arrow() as *const JSFunction).arrow(),
    );
    let module = NativeModule::module(WasmTrustedInstanceData::native_module(
        WasmExportedFunctionData::instance_data(func_data.arrow()).arrow(),
    ));
    let func_index = WasmExportedFunctionData::function_index(func_data.arrow()) as u32;
    if func_index < (*module).num_imported_functions
        || func_index as usize >= VectorWasmFunction::size(&raw const (*module).functions)
    {
        return crash_unless_fuzzing(isolate);
    }
    let feedback = &raw const (*(module as *mut WasmModule)).type_feedback;
    let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(feedback as *mut TypeFeedbackStorage)).mutex));
    let entry = UnorderedMapU32U32::find_const(&raw const (*feedback).deopt_count_for_function, &raw const func_index);
    if eq_hash_const_iterator::<u32, u32>(
        entry,
        UnorderedMapU32U32::end_const(&raw const (*feedback).deopt_count_for_function),
    ) {
        return TaggedObject::from_tagged_impl(Smi::from_int(0).base);
    }
    TaggedObject::from_tagged_impl(Smi::from_int((*entry.arrow()).second as i32).base)
}

pub unsafe fn runtime_wasm_switch_to_the_central_stack_count(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_wasm_switch_to_the_central_stack_count_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_switch_to_the_central_stack_count_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let count = Isolate::wasm_switch_to_the_central_stack_counter(isolate) as i32;
    TaggedObject::from_tagged_impl(Smi::from_int(count).base)
}

pub unsafe fn runtime_check_is_on_central_stack(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_check_is_on_central_stack_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_check_is_on_central_stack_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    // This function verifies that itself, and therefore the JS function that
    // called it, is running on the central stack. This is used to check that wasm
    // switches to the central stack to run JS imports.
    check!(Isolate::is_on_central_stack(isolate), c"isolate->IsOnCentralStack()");
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

/// Takes a type index, creates a ValueType for (ref $index) and returns its
/// raw bit field. Useful for sandbox tests.
pub unsafe fn runtime_build_ref_type_bitfield(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Takes a type index, creates a ValueType for (ref $index) and returns its
    // raw bit field. Useful for sandbox tests.
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_build_ref_type_bitfield_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_build_ref_type_bitfield_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    if args.length() != 2 || !is_smi_object(args.index(0)) || !is_wasm_instance_object(args.index(1)) {
        return crash_unless_fuzzing(isolate);
    }
    // Allow fuzzers to generate invalid types, but avoid running into the
    // DCHECK in base::BitField::encode().
    let type_index = ModuleTypeIndex {
        base: TypeIndex {
            index: cast::<TaggedObject, TaggedSmi, Smi, Object>(args.index(0)).value() as u32
                & RUNTIME_BUILD_REF_TYPE_BITFIELD_IMPL_MASK,
        },
    };
    let module = WasmTrustedInstanceData::module(
        WasmInstanceObject::trusted_data(
            cast::<TaggedObject, Tagged<WasmInstanceObject>, WasmInstanceObject, Object>(args.index(1)).arrow(),
            IsolateForSandbox::new::<Isolate>(isolate),
        )
        .arrow(),
    );
    // If we get an invalid type index, make up the additional data; the result
    // may still be useful for fuzzers for causing interesting confusion.
    let t: ValueType = if WasmModule::has_type(module, type_index) {
        ValueType::ref_(WasmModule::heap_type(module, type_index))
    } else {
        ValueType::ref_module_type_index(
            type_index,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
            RefTypeKind::Struct,
        )
    };
    TaggedObject::from_tagged_impl(Smi::from_int(t.base.raw_bit_field() as i32).base)
}

/// Allow fuzzers to generate invalid types, but avoid running into the
/// DCHECK in base::BitField::encode().
pub const RUNTIME_BUILD_REF_TYPE_BITFIELD_IMPL_MASK: u32 = (1 << ValueTypeBase::NUM_INDEX_BITS) - 1;

// The generate_random_wasm_module function is only implemented in non-official
// builds (to save binary size). Hence also skip the runtime function in
// official builds.

pub unsafe fn runtime_wasm_generate_random_module(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // The generate_random_wasm_module function is only implemented in non-official
    // builds (to save binary size). Hence also skip the runtime function in
    // official builds.

    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_wasm_generate_random_module_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_wasm_generate_random_module_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    if (*V8_FLAGS.p()).jitless.to_bool() {
        return crash_unless_fuzzing(isolate);
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(temporary_zone = Zone::construct(Isolate::allocator(isolate), c"WasmGenerateRandomModule".as_ptr()));
    let max_input_bytes: usize = 512;
    let mut input_bytes = ZoneVector::<u8>::new(temporary_zone);
    let add_input_bytes = RuntimeWasmGenerateRandomModuleImplClosure { input_bytes: &raw mut input_bytes };
    if args.length() == 0 {
        // If we are called without any arguments, use the RNG from the isolate to
        // generate between 1 and kMaxInputBytes random bytes.
        let num_bytes: i32 = 1i32.wrapping_add(RandomNumberGenerator::next_int_with_max(
            Isolate::random_number_generator(isolate),
            max_input_bytes as i32,
        ));
        ZoneVector::<u8>::resize_u8(&raw mut input_bytes, num_bytes as usize);
        RandomNumberGenerator::next_bytes(
            Isolate::random_number_generator(isolate),
            ZoneVector::<u8>::data(&raw mut input_bytes) as *mut rt::c_void,
            num_bytes as usize,
        );
    } else {
        for i in 0..args.length() {
            if is_js_typed_array(args.index(i)) {
                let typed_array = cast::<TaggedObject, Tagged<JSTypedArray>, JSTypedArray, Object>(args.index(i));
                RuntimeWasmGenerateRandomModuleImplClosure::call(
                    &raw const add_input_bytes,
                    JSTypedArray::data_ptr(typed_array.arrow()),
                    JSTypedArray::get_byte_length(typed_array.arrow()),
                );
            } else if is_js_array_buffer(args.index(i)) {
                let array_buffer = cast::<TaggedObject, Tagged<JSArrayBuffer>, JSArrayBuffer, Object>(args.index(i));
                RuntimeWasmGenerateRandomModuleImplClosure::call(
                    &raw const add_input_bytes,
                    JSArrayBuffer::backing_store(array_buffer.arrow()),
                    JSArrayBuffer::get_byte_length(array_buffer.arrow()),
                );
            } else if is_smi_object(args.index(i)) {
                let mut smi_value = cast::<TaggedObject, TaggedSmi, Smi, Object>(args.index(i)).value();
                RuntimeWasmGenerateRandomModuleImplClosure::call(
                    &raw const add_input_bytes,
                    &raw mut smi_value as *mut rt::c_void,
                    INT_SIZE as usize,
                );
            } else if is_heap_number(args.index(i)) {
                let mut value = HeapNumber::value(
                    cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(args.index(i)).arrow(),
                );
                RuntimeWasmGenerateRandomModuleImplClosure::call(
                    &raw const add_input_bytes,
                    &raw mut value as *mut rt::c_void,
                    DOUBLE_SIZE as usize,
                );
            } else {
                // TODO(14637): Extract bytes from more types.
            }
        }
    }
    // Avoid generating SIMD if the CPU does not support it, or it's disabled via
    // flags. Otherwise, do not limit the generated expressions and types.
    let all_options = WasmModuleGenerationOptions {
        base: EnumSet::<WasmModuleGenerationOption, i32> { bits: 3, _of: std::marker::PhantomData },
    };
    let no_simd_options = WasmModuleGenerationOptions {
        base: EnumSet::<WasmModuleGenerationOption, i32> { bits: 2, _of: std::marker::PhantomData },
    };
    let options: WasmModuleGenerationOptions =
        if check_hardware_supports_simd() { all_options } else { no_simd_options };
    let module_bytes = generate_random_wasm_module(
        temporary_zone,
        options,
        vector_of::<ZoneVector<u8>, u8>(&raw mut input_bytes).to_u8_vector(),
        std::ptr::null_mut::<VectorExportData>(),
        std::ptr::null_mut::<VectorExportData>(),
    )
    .to_u8_vector();
    // Fuzzers can set `--wasm-max-module-size` to small values and then call
    // %WasmGenerateRandomModule() (see https://crbug.com/382816108).
    if module_bytes.size() > (*V8_FLAGS.p()).wasm_max_module_size.to_usize() {
        return crash_unless_fuzzing(isolate);
    }
    rt::object!(thrower = ErrorThrower::construct(isolate, c"WasmGenerateRandomModule".as_ptr()));
    let maybe_module_object: MaybeDirectHandle<wasm_objects::WasmModuleObject> = {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_3, UniqueArray<u8>);
        rt::temp!(t_2, UniqueArray<u8, *const u8>);
        WasmEngine::sync_compile(
            get_wasm_engine(),
            isolate,
            WasmEnabledFeatures::from_flags(),
            {
                CompileTimeImports::construct(t.p());
                t.live()
            },
            thrower,
            {
                UniqueArray::<u8, *const u8>::construct_2(t_2.p(), {
                    unique_copy_of::<u8, ConstVector<u8>, ConstVector<u8>>(t_3.p(), module_bytes);
                    t_3.live()
                });
                t_2.live()
            },
            basic_string_view::<i8, CharTraitsI8>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
    };
    if ErrorThrower::error(thrower) {
        fatal!(
            c"wasm::GenerateRandomWasmModule produced a module which did not compile: %s".as_ptr(),
            ErrorThrower::error_msg(thrower)
        );
    }
    TaggedObject::from_tagged_impl(maybe_module_object.to_handle_checked().deref().base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeWasmGenerateRandomModuleImplClosure {
    pub input_bytes: *mut ZoneVector<u8>,
}

impl RuntimeWasmGenerateRandomModuleImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, bytes: *mut rt::c_void, max_bytes: usize) {
        let num_bytes: usize = 512usize.wrapping_sub(ZoneVector::<u8>::size((*this).input_bytes)).min(max_bytes);
        ZoneVector::<u8>::resize_u8(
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
